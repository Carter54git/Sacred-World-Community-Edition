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
use crate::set_bonuses::Special;
use crate::spawning::{Dice, SpawnValues};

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

/// The hero's experience, which its kills earn (`0x57D860`), its level by it (`0x57F8D0`), the
/// attribute and skill points its levels gave (`0x57E160`), which [`Base::raise_attribute`] and
/// [`Base::raise_skill`] spend, and the skills it may still learn ([`Base::learn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Experience {
    pub points: u64,
    pub level: u32,
    pub attribute_points: u32,
    pub skill_points: u32,
    to_learn: u32,
    /// The skills learnt, whose slots count in the skill points as they did open.
    learnt: u32,
}

impl Default for Experience {
    fn default() -> Self {
        Self {
            points: 0,
            level: HERO_LEVEL,
            attribute_points: 0,
            skill_points: 0,
            to_learn: 0,
            learnt: 0,
        }
    }
}

/// The skill slots a hero holds at the start (**hypothesis**, docs/re/character.md).
const HELD_SKILLS: u32 = 2;
/// The highest level (`0x57F8D0`).
const TOP_LEVEL: u32 = 216;

impl Experience {
    /// The experience of a hero carried from its file (`0x585260`; docs/02 §9, "The creature";
    /// #2362): its `points` at its `level`, the attribute and skill points and the skills to learn
    /// that the file leaves it, and the skills it learnt, those of its `held` slots past the two it
    /// started with.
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
            learnt: held.saturating_sub(HELD_SKILLS),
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
    /// levels it reaches: for each, an attribute point, and for each level `p` reached, half,
    /// rounded up, of the skill slots held and open (two held, one more open from each of the
    /// balance's `skilllearn` levels up to `p`); returns whether the level grew.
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
            let n = HELD_SKILLS + self.learnt + self.to_learn + u32::try_from(opened).unwrap_or(0);
            self.skill_points += n.div_ceil(2);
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
const FLYERS_HEALTH: [f32; 3] = [1.8, 2.8, 4.0];

/// The types whose boss's or champion's most health is [`THRICE_HEALTH`] times its rank's factor
/// (`0x5658F0`; docs/re/fight.md, "Bosses and champions").
const THRICE_HEALTHY: [u32; 3] = [701, 137, 53];
const THRICE_HEALTH: f32 = 3.0;

/// A boss's and a champion's kill's factors of the experience (`0x57D860`; docs/re/fight.md,
/// "Bosses and champions").
const BOSS_EXPERIENCE: f32 = 2.0;
const CHAMPION_EXPERIENCE: f32 = 1.5;

/// A creature's rank (docs/re/fight.md, "Bosses and champions"): a boss (`+0x1F4` bit
/// `0x80000`), a champion (`+0x2B8` bit `0x40`, with a champion's levelling, `+0xB0` bit
/// `0x400`), a champion's levelling alone, or neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Rank {
    #[default]
    Common,
    Boss,
    Champion,
    /// A champion's levelling without the champion's mark (#621): a fill's 343 or 212, made at
    /// the marker level 1 and levelled at its first fight as a champion is, with the champions'
    /// drops' bonus and none of the factors of the levels (#615); the factors of its health, its
    /// attack and defence and the drop's chance, which the mark gates, are a common creature's.
    Levelled,
}

impl Rank {
    /// The rank of a fill's creature of type `creature` (`FillSector`, `0x47E6B7`): the types
    /// 203, 342 and 349 champions; 343 and 212 a champion's levelling alone (`0x47E6F3`, after a
    /// roll of 5 for 343 that changes nothing); 37, 48, 55 and 84 a boss or a champion by a coin,
    /// 127 and 49 so in one case of two; else, `hostile` to the hero, a champion when a roll of 0
    /// to 1,000 is below `HarteSau`.
    pub fn of_fill<D: Dice>(creature: u32, hostile: bool, rng: &mut D, rules: &Rules) -> Self {
        let coin = |rng: &mut D| {
            if rng.below(2) == 1 {
                Self::Boss
            } else {
                Self::Champion
            }
        };
        match creature {
            203 | 342 | 349 => Self::Champion,
            343 | 212 => Self::Levelled,
            37 | 48 | 55 | 84 => coin(rng),
            127 | 49 if rng.below(2) == 0 => coin(rng),
            _ if hostile && to_f32(rng.below(1001)) < rules.ranks.champions => Self::Champion,
            _ => Self::Common,
        }
    }

    /// The rank of a `CreateNPC`'s creature of the level tag `0x1F`, `tag` (`0x4843C9`): a boss
    /// for [`BOSS_TAG`], else common.
    pub fn of_tag(tag: u32) -> Self {
        // The tag `0x72` makes a boss only of a running dynamic quest's target, which no game
        // of the release runs (docs/re/fight.md, "Bosses and champions").
        if tag == BOSS_TAG {
            Self::Boss
        } else {
            Self::Common
        }
    }

    /// Its level, made at the hero's level `hero` after the survival counter `played` (`0x550E50`):
    /// the hero's plus `LevelUpBoss` or `LevelUpChamp` (a champion's levelling alone too, which
    /// the strike levels as it does a champion, `0x56B682`), at least `OffLevel` plus the
    /// sector's lowest, and unless its type is big at most `LevelKap` plus the sector's highest
    /// plus the same; then through the difficulty's scaling of the levels with the survival counter
    /// (`0x5510C5`–`0x55122C`, [`played_level`]), which the original takes where its opponent is a
    /// player; a common creature's `level`.
    pub fn level(
        self,
        level: u32,
        (hero, played): (u32, Played),
        values: &SpawnValues,
        big: bool,
        rules: &Rules,
    ) -> u32 {
        let up = match self {
            Self::Common => return level,
            Self::Boss => rules.ranks.level_up[0],
            Self::Champion | Self::Levelled => rules.ranks.level_up[1],
        };
        let mut target = hero + up;
        // A sector without its record has no highest (`SpawnValues::default`): no top.
        let top = rules
            .ranks
            .cap
            .saturating_add(values.highest)
            .saturating_add(up);
        if !big && target > top {
            target = top;
        }
        played_level(
            target.max(rules.ranks.off + values.lowest).max(1),
            played,
            rules,
        )
    }

    /// The level that the level's setter gives a creature of this rank and of type `creature`,
    /// which is no horse, asked for `level` without the difficulty's raise (`0x564D60` with `a` 1
    /// and `b` 0, as `addExperience` calls it, #690), in a sector of `values`: a common creature's
    /// held as [`held_level`] holds it; a boss's or a champion's, marked, at `LevelUpBoss` or
    /// `LevelUpChamp` more, and not at all for a big type.
    pub fn held(
        self,
        level: u32,
        values: Option<&SpawnValues>,
        creature: u32,
        big: bool,
        rules: &Rules,
    ) -> u32 {
        let up = match self {
            Self::Common | Self::Levelled => {
                return held_level(level, values, creature, false, rules);
            }
            Self::Boss => rules.ranks.level_up[0],
            Self::Champion => rules.ranks.level_up[1],
        };
        if big {
            return level;
        }
        level.min(most_level(values, creature, rules) + up)
    }

    /// The factor of its most health (`0x5658F0`): `HPFakBoss` or `HPFakChamp`, times
    /// [`THRICE_HEALTH`] for the types [`THRICE_HEALTHY`], and for a creature of class 10 times
    /// its difficulty's factor ([`FLYERS_HEALTH`]).
    pub fn health(self, creature: u32, class: u8, rules: &Rules) -> f32 {
        let factor = match self {
            Self::Common | Self::Levelled => return 1.0,
            Self::Boss => rules.ranks.health[0],
            Self::Champion => rules.ranks.health[1],
        };
        match (creature, class) {
            _ if THRICE_HEALTHY.contains(&creature) => THRICE_HEALTH * factor,
            (_, 10) => FLYERS_HEALTH[rules.of.index().min(2)] * factor,
            _ => factor,
        }
    }

    /// Its attack's and its defence's factors (`0x56B9AC`): `AWFak…` and `VWFak…`, which the
    /// strike's resolution takes after the two's records and the defending clip, and the getters
    /// too ([`Rules::getters`]).
    pub fn fight(self, rules: &Rules) -> [f32; 2] {
        match self {
            Self::Common | Self::Levelled => [1.0, 1.0],
            Self::Boss => rules.ranks.fight[0],
            Self::Champion => rules.ranks.fight[1],
        }
    }

    /// Its kill's factor of the experience (`0x57D860`), which [`experience_with`] takes after
    /// the killer's bonuses and before the levels' weighing: [`BOSS_EXPERIENCE`] for a boss,
    /// [`CHAMPION_EXPERIENCE`] for a champion; a champion's levelling alone a common creature's
    /// (**hypothesis**: which bit gives the factor is not read, #621).
    pub fn experience(self) -> f32 {
        match self {
            Self::Common | Self::Levelled => 1.0,
            Self::Boss => BOSS_EXPERIENCE,
            Self::Champion => CHAMPION_EXPERIENCE,
        }
    }

    /// Whether it bears a boss's bit or a champion's mark, which a champion's levelling alone
    /// lacks.
    pub fn marked(self) -> bool {
        matches!(self, Self::Boss | Self::Champion)
    }
}

/// The balance's values of the bosses and the champions: the chance in 1,001 of a champion
/// (`HarteSau`), the levels above the hero's (`LevelUpBoss`, `LevelUpChamp`), the difficulty's
/// `OffLevel` and `LevelKap` by its column, and the factors of the health (`HPFak…`) and of the
/// attack and the defence (`AWFak…`, `VWFak…`), the boss's first.
#[derive(Clone, Debug, PartialEq)]
struct Ranks {
    champions: f32,
    level_up: [u32; 2],
    off: u32,
    cap: u32,
    health: [f32; 2],
    fight: [[f32; 2]; 2],
}

impl Default for Ranks {
    /// The original's values.
    fn default() -> Self {
        Self {
            champions: 20.0,
            level_up: [2, 2],
            off: 0,
            cap: 0,
            health: [2.5, 2.0],
            fight: [[1.5, 2.0], [1.3, 1.5]],
        }
    }
}

impl Ranks {
    fn of(b: &Balance, column: usize) -> Self {
        let default = Self::default();
        let f = |name: &str, or: f32| b.f32(name).unwrap_or(or);
        let u = |name: &str, or: u32| {
            b.i32(name)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(or)
        };
        let row = |name: &str, or: u32| {
            b.row_i32(name, column)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(or)
        };
        Self {
            champions: f("HarteSau", default.champions),
            level_up: [u("LevelUpBoss", 2), u("LevelUpChamp", 2)],
            off: row("OffLevel", default.off),
            cap: row("LevelKap", default.cap),
            health: [f("HPFakBoss", 2.5), f("HPFakChamp", 2.0)],
            fight: [
                [f("AWFakBoss", 1.5), f("VWFakBoss", 2.0)],
                [f("AWFakChamp", 1.3), f("VWFakChamp", 1.5)],
            ],
        }
    }
}

/// How many values a row of the bands of the levels holds (`0x56A890`).
const BANDS: usize = 5;

/// The balance's rows of the factor of a creature's strike at the hero by its level
/// (`0x56A890`): the factors (`WaffenAll`, five floats) and the levels that start the bands
/// (`AllOverLv`, five integers).
#[derive(Clone, Debug, PartialEq)]
struct Bands {
    factors: [f32; BANDS],
    levels: [i32; BANDS],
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
    fn magic() -> Self {
        Self {
            factors: [0.58, 0.63, 0.68, 0.76, 0.85],
            ..Self::default()
        }
    }

    /// The rows of `b`, the factors of its row `factors`, each value `default`'s where the
    /// balance lacks it.
    fn of(b: &Balance, factors: &str, default: &Self) -> Self {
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
    fn factor(&self, level: u32) -> f64 {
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
const HERO_KILL_SHARE: u64 = 3;
/// The hunted one's fixed amount's part (`0x57DA15`).
const HUNT_KILL_SHARE: u64 = 4;
/// The fixed amounts' least, added to their share of the span (`0x57D93D`–`0x57D9C5`,
/// `0x57D9C8`–`0x57DA27`).
const FIXED_KILL_LEAST: u64 = 500;
/// The marks of its flags word (`+0x1F4`) by which a killer, or its victim, gives no fixed amount
/// (`0x57D8A1`–`0x57D8C5`): a raised one's ([`crate::casts::RAISED`]) and a follower's
/// ([`crate::minds::FOLLOWS`], [`crate::minds::ESCORTED`]).
const UNPAID_MARKS: u32 = crate::casts::RAISED | crate::minds::FOLLOWS | crate::minds::ESCORTED;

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
fn paid(flags: u32, follows: bool) -> bool {
    flags & UNPAID_MARKS == 0 && !follows
}

/// A fixed amount of a killer of level `level`: its level's span of experience divided by
/// `share` in whole numbers, times the difficulty's index and 1, and [`FIXED_KILL_LEAST`].
fn fixed_amount(level: u32, share: u64, difficulty: Difficulty) -> u32 {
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

/// How long a health ring shows, in seconds of the world's ticks (the creature's `+0x20C`, run
/// down at each tick and held at 0, `0x537ECD`–`0x537F01`; #2486): the hero's while it fights, 4
/// (an attack's target, a strike, an art); while it stands in the fight ([`in_fight_within`]), 1,
/// though it held more; a creature's that the hero strikes, hit or missed, 7 (`0x56B610`); a
/// creature's under the cursor or, with Alt held, any hostile one's in view, at least 1
/// (`0x61258A`, `0x599ACC`).
pub const RING_FIGHTS: f32 = 4.0;
pub const RING_NEAR: f32 = 1.0;
pub const RING_STRUCK: f32 = 7.0;
/// A health ring's alpha of 255 at `timer` seconds left (`0x599D42`): whole from half a second,
/// `⌊512·t⌋` below it.
pub fn ring_alpha(timer: f32) -> u8 {
    if timer >= 0.5 {
        255
    } else {
        u8::try_from(whole_part(512.0 * timer).min(255)).unwrap_or(255)
    }
}

/// A health ring's half side, in world units, of a creature of the size `size` (`items.pak +0x14`,
/// 50 for 0, `0x428CE0`), `hero` the hero's (`0x599D08`–`0x599DA3`): half its size, whole; where
/// that is exactly 50, a third of its reach against itself ([`crate::minds::reach`]); the hero's
/// times 3/2, whole.
pub fn ring_half_side(size: u32, hero: bool) -> u32 {
    let half = size / 2;
    let half = if half == 50 {
        crate::minds::reach(size, size) / 3
    } else {
        half
    };
    if hero { half * 3 / 2 } else { half }
}

/// The colour of a hostile creature's health ring, of its level `level` on bronze's scale against
/// the hero's `hero` (`0x599B71`–`0x599E3C`): with `r` and `t` of [`levels_ratio`] and
/// `q = (r − t)/(UnterExpVoll − t)`: grey where `r` is not
/// above `t` or `q` not above 0.04, as the creatures that fight none (`takes_on`); from green to
/// yellow below `UnterExpVoll`; from yellow to red up to `ObereEXPVoll`, `s` the share of the way;
/// red above it; each part truncated.
pub fn ring_colour(level: u32, hero: u32, rules: &Rules) -> [u8; 3] {
    let [_, anteil, voll, upper] = rules.experience;
    let (r, t) = levels_ratio(level, hero, anteil);
    let byte = |value: f32| u8::try_from(whole_part(value).min(255)).unwrap_or(255);
    let q = (r - t) / (voll - t);
    if r <= t || q <= 0.04 {
        [128, 128, 128]
    } else if r < voll {
        [
            byte(43.0 + 177.0 * q),
            byte(221.0 + 19.0 * q),
            byte(15.0 + 23.0 * (1.0 - q)),
        ]
    } else if r <= upper {
        let s = (r - voll) / (upper - voll);
        [
            byte(220.0 + 35.0 * s),
            byte(240.0 * (1.0 - s)),
            byte(15.0 * (1.0 - s)),
        ]
    } else {
        [255, 0, 0]
    }
}

/// How far a champion's or a boss's symbol under it has turned about the upright at `ms`
/// milliseconds of the real clock, in radians (`0x4087E0`: the timer's counter in milliseconds,
/// its low 16 bits, times 2π/16,384): once round in 16.384 s, its turn starting again every
/// 65.536 s.
pub fn symbol_turn(ms: u64) -> f32 {
    let ms = u16::try_from(ms & 0xFFFF).unwrap_or(0);
    f32::from(ms) * std::f32::consts::TAU / 16_384.0
}

/// A champion's or a boss's symbol's half side, in world units, of a creature of the size `size`
/// (`items.pak +0x14`, 50 for 0; `0x59A025`–`0x59A033`, `0x4087E0`): twice half its size, whole.
pub fn symbol_half_side(size: u32) -> u32 {
    size / 2 * 2
}

/// The fan of a health ring's fill at the share `health` of its most, `r` its half side
/// (`0x4080C0`): its centre, then the square's edge from `(0, r)` toward `(r, r)` and round, up to
/// where the ray at `2π·health` from `+y` toward `+x` meets it; none for no health.
pub fn ring_pie(health: f32, r: f32) -> Vec<[f32; 2]> {
    let health = health.clamp(0.0, 1.0);
    let edge: [[f32; 2]; 9] = [
        [0.0, r],
        [r, r],
        [r, 0.0],
        [r, -r],
        [0.0, -r],
        [-r, -r],
        [-r, 0.0],
        [-r, r],
        [0.0, r],
    ];
    // The vertex `2 + ⌊8h⌋`, at most the ninth, takes the ray's point; the fan draws up to it.
    let last = usize::try_from(whole_part(8.0 * health))
        .unwrap_or(0)
        .min(7)
        + 1;
    let angle = std::f32::consts::TAU * health;
    let (x, y) = angle.sin_cos();
    let reach = x.abs().max(y.abs()).max(f32::EPSILON);
    let mut fan = vec![[0.0, 0.0]];
    fan.extend_from_slice(&edge[..last]);
    fan.push([x * r / reach, y * r / reach]);
    fan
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
fn fade(h: f32, start_levels: Option<[f32; 2]>) -> f32 {
    let Some([s1, s2]) = start_levels else {
        return 1.0;
    };
    if h <= s1 + 10.0 {
        return 1.0;
    }
    ((s2 + 1.0 - h) / (s2 - s1 - 9.0)).max(0.0)
}

/// The row `StartLevMulti` on file, which the fade reads where the balance lacks it.
const START_LEVELS: [f32; 5] = [20.0, 60.0, 100.0, 140.0, 180.0];
/// The fade's `S2` on platinum, a constant of the code where the other difficulties read the row
/// (`0x57DF94`: the float 207 at `0x8912DC` over `197 − S1`).
const PLATINUM_FADE_END: f32 = 206.0;

/// The fade's `S1` and `S2` on `difficulty` ([`fade`], `0x57DEB2`'s cases), of the row
/// `StartLevMulti` whose values `row` reads by their indices: the values `d + 1` and `d + 2` up
/// to gold, the fifth and [`PLATINUM_FADE_END`] on platinum, none on niobium.
fn start_levels(difficulty: Difficulty, row: impl Fn(usize) -> f32) -> Option<[f32; 2]> {
    match difficulty.index() {
        d @ 0..=2 => Some([row(d + 1), row(d + 2)]),
        3 => Some([row(4), PLATINUM_FADE_END]),
        _ => None,
    }
}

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

impl Rules {
    /// The level at which a creature that is no player's and lacks a spell makes it, as every
    /// creature's spells do (`0x580A10`, docs/re/ai.md, "The creatures' spells"): `⌊level / 5⌋ +
    /// 1`, times `SpellFakBoss` for a boss and `SpellFakChamp` for a champion, truncated.
    pub fn creature_spell_level(&self, level: u32, rank: Rank) -> u32 {
        let factor = match rank {
            Rank::Boss => self.spell_ranks[0],
            Rank::Champion => self.spell_ranks[1],
            Rank::Common | Rank::Levelled => 1.0,
        };
        whole_f64(f64::from(level / 5 + 1) * f64::from(factor))
    }

    /// The factor of the damage of a creature's spell of the level `level` (`0x56A800`):
    /// `MagieAll` at `5L − 2` by the bands of `AllOverLv`, with the quirk of the weapons' factor
    /// (`0x56A890`): 0.597 at the level 1, 0.79 at 5, toward 0.76 above.
    pub fn creature_spell_damage(&self, level: u32) -> f64 {
        self.magic.factor((5 * level).saturating_sub(2))
    }

    /// The rate of a creature's regeneration (`0x562730`): an NPC's `RegInFight`; the hero's
    /// `RegInFight` in the fight, the nearest hostile of its look (`hostile`, its distance, if one
    /// is found) within [`in_fight_within`] of whether it holds a `ranged` weapon, `RegEnemyNear`
    /// within 1,000, else `RegNoEnemy`.
    pub fn regeneration_rate(&self, hero: bool, hostile: Option<f32>, ranged: bool) -> f32 {
        let [fighting, near, alone] = self.regeneration;
        match hostile {
            _ if !hero => fighting,
            Some(distance) if distance < in_fight_within(ranged) => fighting,
            Some(distance) if distance <= ENEMY_NEAR => near,
            _ => alone,
        }
    }
}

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
    skill_levels: [u32; 6],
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
    /// `0x12B8`), and the life leech's factor of the distance (`Leechfactor`, `0x12BC`) and
    /// whether the distance counts (`LeechWithDist`, `0x12C8`).
    painkiller: f32,
    leech_factor: f32,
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
            skill_levels: [3, 6, 12, 20, 30, 50],
            ranks: Ranks::default(),
            range: [250.0, 1000.0, 0.25],
            bands: Bands::default(),
            magic: Bands::magic(),
            spell_ranks: [1.4, 1.2],
            multi_shot: 0.83,
            geschick: 200.0,
            daemon_damage: 2.0,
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
            leech_factor: 1_300.0,
            leech_with_distance: true,
            exchange: [100, 500, 2_000],
            riding: [67.0, 30.0, 100.0],
            stands_off: 20,
            guns: [(300.0, 2.0), (450.0, 1.5)],
            hardened: Hardened::No,
            of: Difficulty::Bronze,
        }
    }
}

/// How the difficulty hardens a creature hostile to the hero as its stats are recomputed
/// (`0x5796A0`, at `0x579B27`; docs/re/fight.md, "The difficulty"; #1125): on platinum and on
/// niobium its attribute 3 is 1.5 and 2 times its type's, its attack speed and its pace start from
/// 170 and 160, and 200 and 190, and its regeneration value is 1.5 and 1 times its attribute 3,
/// in place of twice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Hardened {
    #[default]
    No,
    Platinum,
    Niobium,
}

impl Hardened {
    /// How `difficulty` hardens a hostile creature.
    pub fn on(difficulty: Difficulty) -> Self {
        match difficulty {
            Difficulty::Platinum => Self::Platinum,
            Difficulty::Niobium => Self::Niobium,
            _ => Self::No,
        }
    }

    /// The attribute 3 of the type's `b3`: 1.5 times it on platinum, truncated, twice on niobium.
    fn attribute(self, b3: u32) -> u32 {
        match self {
            Self::No => b3,
            Self::Platinum => whole_f64(f64::from(b3) * 1.5),
            Self::Niobium => 2 * b3,
        }
    }

    /// The attack speed and the pace that the recomputation starts from, where it sets them.
    fn speeds(self) -> Option<(f32, f32)> {
        match self {
            Self::No => None,
            Self::Platinum => Some((170.0, 160.0)),
            Self::Niobium => Some((200.0, 190.0)),
        }
    }

    /// The regeneration value of the grown attribute 3 `a3`: twice it, 1.5 times on platinum,
    /// truncated, once on niobium.
    fn regeneration(self, a3: u32) -> u32 {
        match self {
            Self::No => 2 * a3,
            Self::Platinum => 3 * a3 / 2,
            Self::Niobium => a3,
        }
    }
}

/// The factor of the eiterblume's spit's damages (the float `0x890820`, in `0x4E5C7A`).
const EITERBLUME_SPIT: f32 = 0.8;
/// The factor of its spinneling's spit's damages (the float `0x890670`, in `0x4E5C7A`).
const SPINNELING_SPIT: f32 = 0.5;

impl Rules {
    /// The rules of the balance `balance` on bronze, the original's values where it lacks them
    /// (the health's factors 1).
    pub fn of(balance: Option<&Balance>) -> Self {
        Self::at(balance, Difficulty::Bronze)
    }

    /// A sector's levels `values` raised by the difficulty's additions, as `CreateNPC` and
    /// `FillSector` take them (`0x48440E`, `0x47CEEF`, docs/re/spawning.md): the lowest by
    /// `OffLevel` and the highest by `LevelKap` of its column, both 0 on bronze; a bound of 0, which
    /// a sector without levels has, stays.
    pub fn raised(&self, values: &SpawnValues) -> SpawnValues {
        let raise = |bound: u32, by: u32| {
            if bound > 0 {
                bound.saturating_add(by)
            } else {
                0
            }
        };
        SpawnValues {
            lowest: raise(values.lowest, self.ranks.off),
            highest: raise(values.highest, self.ranks.cap),
            ..*values
        }
    }

    /// The level that a script's `CreateObj` makes an item at for a hero of level `hero` in a
    /// sector of the levels `values` (`0x487B8A`…`0x487CA6`, docs/re/netscript.md, "The items'
    /// levels"): the hero's level held at most at the sector's highest and then at least at its
    /// lowest, each raised by the difficulty's addition (`OffLevel` to the lowest, `LevelKap` to
    /// the highest, 0 on bronze) and then by its per cent `OffLevelProz`, truncated, so that the
    /// lowest prevails; the hero's level itself in a sector without levels or of a highest of 0.
    pub fn script_level(&self, hero: u32, values: Option<&SpawnValues>) -> u32 {
        let Some(values) = values.filter(|values| values.highest > 0) else {
            return hero;
        };
        let (lowest, highest) = self.item_bounds(values);
        let level = if hero == 0 {
            highest
        } else {
            hero.min(highest)
        };
        level.max(lowest)
    }

    /// A sector's levels `values` as the items that the scripts and the containers make take them
    /// (`0x487B8A`, `0x5D58A7`): the lowest raised by `OffLevel` and the highest by `LevelKap` of
    /// the difficulty's column (0 on bronze), each then by its per cent `OffLevelProz`, truncated.
    fn item_bounds(&self, values: &SpawnValues) -> (u32, u32) {
        let per_cent = whole(self.scale[1]);
        let scaled = |bound: u32| {
            bound.saturating_add(
                u32::try_from(u64::from(bound) * u64::from(per_cent) / 100).unwrap_or(u32::MAX),
            )
        };
        (
            scaled(values.lowest.saturating_add(self.ranks.off)),
            scaled(values.highest.saturating_add(self.ranks.cap)),
        )
    }

    /// The level that the item maker of a container's contents makes an item at for the hero of
    /// level `hero`, the container standing in a sector of the levels `values` (`0x5D57C0`,
    /// docs/re/containers.md, "The contents"): a roll `R(H, ⌊1.05·H⌋)`, the factor the float a
    /// little below 1.05, held at most at a bound. In a sector of levels the bound is the greater
    /// of its lowest and of the least of 1 and its highest, both raised as [`Self::item_bounds`]
    /// raises them, so that the lowest bounds the level (**confirmed** in the running original,
    /// #2858: a hero of level 30 made a chest's items at 1 in the sector 50,39 of the levels 1 to
    /// 4 and at 18 in the sector 97,10 of 18 to 31); in a sector without levels, or of a highest of
    /// 0, the bound is a roll of its own as the first, drawn before it.
    pub fn contained_level(
        &self,
        hero: u32,
        values: Option<&SpawnValues>,
        dice: &mut impl Dice,
    ) -> u32 {
        let roll = |dice: &mut _| {
            let most = truncated(f64::from(NEAR_HERO) * f64::from(hero));
            let level = crate::drops::between(i64::from(hero), most, dice);
            u32::try_from(level).unwrap_or(hero)
        };
        let bound = match values.filter(|values| values.highest > 0) {
            Some(values) => {
                let (lowest, highest) = self.item_bounds(values);
                highest.min(1).max(lowest)
            }
            None => roll(dice),
        };
        roll(dice).min(bound)
    }

    /// The level that a quest's reward (`Gewinn`) makes its item at for the hero of level `hero`
    /// standing in a sector of the levels `values` (`0x4AC940` at `0x4AD8CB`…`0x4ADA15`): the
    /// bound 1, or in a sector of levels the greater of its lowest and of the least of 1 and its
    /// highest, both raised as [`Self::item_bounds`] raises them, as a container's
    /// ([`Self::contained_level`]); the bound scaled by the difficulty with a survival counter of 0
    /// (`0x552230(b, 0)`); then the roll `R(H, ⌊1.05·H⌋)` held at most at it. So on bronze the item
    /// is at most at the sector's lowest, and at 1 in a sector without levels (#2872).
    pub fn reward_level(
        &self,
        hero: u32,
        values: Option<&SpawnValues>,
        dice: &mut impl Dice,
    ) -> u32 {
        let bound = values
            .filter(|values| values.highest > 0)
            .map_or(1, |values| {
                let (lowest, highest) = self.item_bounds(values);
                highest.min(1).max(lowest)
            });
        let bound = played_level(bound, Played::default(), self);
        let most = truncated(f64::from(NEAR_HERO) * f64::from(hero));
        let roll = crate::drops::between(i64::from(hero), most, dice);
        u32::try_from(roll).unwrap_or(hero).min(bound)
    }

    /// The level that a container's gold is made for, of the hero of level `hero` standing in a
    /// sector of the levels `values` (`0x4A0CE5`): the hero's level held at most at the sector's
    /// highest raised by `LevelKap` (not by `OffLevelProz`), the hero's own in a sector without
    /// levels or of a highest of 0.
    pub fn gold_level(&self, hero: u32, values: Option<&SpawnValues>) -> u32 {
        values
            .filter(|values| values.highest > 0)
            .map_or(hero, |values| {
                hero.min(values.highest.saturating_add(self.ranks.cap))
            })
    }

    /// The level of a horse that a trader's stock makes again (`0x537270`), for a hero of level
    /// `hero` in a sector of the levels `values`: the hero's level held at least at the sector's
    /// lowest raised by `OffLevel` and at most at its highest raised by `LevelKap`, else the
    /// hero's plus the roll `roll` (`rand() & 1`, 0 or 1); the hero's level itself in a sector
    /// of no lowest or no highest.
    pub fn restock_level(&self, hero: u32, values: Option<&SpawnValues>, roll: u32) -> u32 {
        let Some(values) = values.filter(|values| values.lowest > 0 && values.highest > 0) else {
            return hero;
        };
        let lowest = values.lowest.saturating_add(self.ranks.off);
        let highest = values.highest.saturating_add(self.ranks.cap);
        if hero < lowest {
            lowest
        } else if hero > highest {
            highest
        } else {
            hero + roll
        }
    }

    /// The difficulty's factor of a creature's attack and defence (`ProzAW`) as the getters of a
    /// creature not a hero give them (`0x56AA10`, `0x56AA90`), 0.65 on bronze.
    pub fn creatures_aw(&self) -> f32 {
        self.difficulty[0]
    }

    /// The factors by which the getters of a creature's attack and defence (`0x56AA10`,
    /// `0x56AA90`) give them, of the rank `rank`: [`Self::creatures_aw`] times its rank's
    /// ([`Rank::fight`]), which the creature's own values leave to the strike's resolution.
    pub fn getters(&self, rank: Rank) -> [f32; 2] {
        rank.fight(self).map(|factor| self.creatures_aw() * factor)
    }

    /// The most damage that a creature of level `level` deals a player in a strike (`0x56B130`
    /// at `0x56DA04`…`0x56DA9F`): `(6·(E + 9))^1.5 · 0.32258 · m`, `E` its level on bronze's scale
    /// ([`Rules::on_bronze`]) and `m` the difficulty's share ([`CAPS`]), on the x87 unit.
    pub fn player_cap(&self, level: u32) -> f64 {
        let e = f64::from(self.on_bronze(level));
        (CAP_LEVEL_TIMES * (e + CAP_LEVEL_PLUS)).powf(CAP_POWER)
            * f64::from(CAP_FACTOR)
            * f64::from(self.cap)
    }

    /// The level `E` of a creature of level `level` on bronze's scale ([`level_on_bronze`]) by
    /// the difficulty's `BaseOffLevel` and `OffLevelProz`; `L` itself on bronze.
    pub fn on_bronze(&self, level: u32) -> u32 {
        level_on_bronze(level, self.scale.map(f64::from))
    }

    /// The rules of the balance `balance` on `difficulty`: the values of its rows of six by the
    /// difficulty's column (`0x94E7C8`, docs/re/fight.md), the cap of the experience by the
    /// difficulty itself; the original's bronze values where the balance lacks them, but for the
    /// fade's start levels, which the difficulty picks out of the row on file.
    pub fn at(balance: Option<&Balance>, difficulty: Difficulty) -> Self {
        let default = Self::default();
        let Some(b) = balance else {
            return Self {
                hardened: Hardened::on(difficulty),
                of: difficulty,
                start_levels: start_levels(difficulty, |i| START_LEVELS[i]),
                ..default
            };
        };
        let column = difficulty.column();
        let hardened = Hardened::on(difficulty);
        let points = (1..=5)
            .map(|i| Some((b.f32(&format!("HP_s{i}"))?, b.f32(&format!("HP_w{i}"))?)))
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
        let named = |names: [&str; KINDS], or: [f32; KINDS]| {
            let mut values = or;
            for (value, name) in values.iter_mut().zip(names) {
                *value = b.f32(name).unwrap_or(*value);
            }
            values
        };
        Self {
            points,
            factor: b.row_f32("ProzHP", column).unwrap_or(1.0),
            stat_offset: b.f32("BalStatOff").unwrap_or(default.stat_offset),
            damage_divisors: named(
                ["BalCharPD", "BalCharFD", "BalCharMD", "BalCharGD"],
                default.damage_divisors,
            ),
            resistance_divisors: named(
                ["BalCharPR", "BalCharFR", "BalCharMR", "BalCharGR"],
                default.resistance_divisors,
            ),
            resistances: named(
                [
                    "BalanceResPh",
                    "BalanceResFe",
                    "BalanceResMa",
                    "BalanceResGi",
                ],
                default.resistances,
            ),
            balance: [
                b.f32("BalanceDmg").unwrap_or(1.0),
                b.f32("BalanceRes").unwrap_or(1.0),
            ],
            experience: [
                b.row_f32("ProzExp", column).unwrap_or(1.0),
                b.f32("UnterExpAnteil").unwrap_or(0.85),
                b.f32("UnterExpVoll").unwrap_or(1.0),
                b.f32("ObereEXPVoll").unwrap_or(1.1),
            ],
            difficulty: [
                b.row_f32("ProzAW", column).unwrap_or(0.65),
                b.row_f32("ProzDmg", column).unwrap_or(0.9),
                b.row_f32("ProzRes", column).unwrap_or(1.0),
            ],
            cap: CAPS[difficulty.index()],
            scale: ["BaseOffLevel", "OffLevelProz"].map(|name| {
                b.row_i32(name, column)
                    .and_then(|v| i16::try_from(v).ok())
                    .map_or(0.0, f32::from)
            }),
            regeneration: {
                let mut rates = default.regeneration;
                for (rate, name) in
                    rates
                        .iter_mut()
                        .zip(["RegInFight", "RegEnemyNear", "RegNoEnemy"])
                {
                    if let Some(value) = b.i32(name).and_then(|v| i16::try_from(v).ok()) {
                        *rate = f32::from(value);
                    }
                }
                rates
            },
            curves: Curves::of(b),
            effects: EffectCurves::of(b),
            // The cap by the difficulty itself, bronze's first, none above gold's (0).
            level_cap: match difficulty.index() {
                index @ 0..=2 => b
                    .row_i32("LevelKap", index)
                    .and_then(|v| i16::try_from(v).ok())
                    .map_or(default.level_cap, f32::from),
                _ => 0.0,
            },
            start_levels: start_levels(difficulty, |i| {
                b.row_i32("StartLevMulti", i)
                    .and_then(|v| i16::try_from(v).ok())
                    .map_or(START_LEVELS[i], f32::from)
            }),
            skill_levels: {
                let mut levels = default.skill_levels;
                for (i, level) in levels.iter_mut().enumerate() {
                    if let Some(value) = b
                        .i32(&format!("skilllearn{}", i + 1))
                        .and_then(|v| u32::try_from(v).ok())
                    {
                        *level = value;
                    }
                }
                levels
            },
            ranks: Ranks::of(b, column),
            range: {
                let [least, most, share] = default.range;
                let distance = |name, or| {
                    b.i32(name)
                        .and_then(|v| i16::try_from(v).ok())
                        .map_or(or, f32::from)
                };
                [
                    distance("FernAWMin", least),
                    distance("FernAWMax", most),
                    b.f32("FernAWProz").unwrap_or(share),
                ]
            },
            bands: Bands::of(b, "WaffenAll", &default.bands),
            magic: Bands::of(b, "MagieAll", &default.magic),
            spell_ranks: [
                b.f32("SpellFakBoss").unwrap_or(default.spell_ranks[0]),
                b.f32("SpellFakChamp").unwrap_or(default.spell_ranks[1]),
            ],
            multi_shot: b.f32("Multipfeil").unwrap_or(default.multi_shot),
            geschick: b.f32("BalanceGeschick").unwrap_or(default.geschick),
            daemon_damage: b.f32("DaemonDamageBonus").unwrap_or(default.daemon_damage),
            terror_base: b.i32("SchreckenBase").unwrap_or(default.terror_base),
            dragon_fire: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("dragonfire_dmg_{}", kinds[k]))
                        .unwrap_or(default.dragon_fire[k])
                })
            },
            dryad_ghost: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("dryadghost_dmg_{}", kinds[k]))
                        .unwrap_or(default.dryad_ghost[k])
                })
            },
            spit: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("spiderpuke_dmg_{}", kinds[k]))
                        .unwrap_or(default.spit[k])
                })
            },
            shaddar_slave: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("shaddar_slave_dmg_{}", kinds[k]))
                        .unwrap_or(default.shaddar_slave[k])
                })
            },
            shaddar_slave_speed: b
                .f32("shaddar_slave_speed")
                .unwrap_or(default.shaddar_slave_speed),
            spawn_weapon: [
                b.f32("SpawnWeaponMin").unwrap_or(default.spawn_weapon[0]),
                b.f32("SpawnWeaponMax").unwrap_or(default.spawn_weapon[1]),
            ],
            rare: b
                .effect_chances
                .iter()
                .map(|chance| (chance.effect, [chance.a, chance.b, chance.most]))
                .collect(),
            tollwut: b.f32("TollwutFactor").unwrap_or(default.tollwut),
            painkiller: b.f32("Painkiller").unwrap_or(default.painkiller),
            leech_factor: b.f32("Leechfactor").unwrap_or(default.leech_factor),
            leech_with_distance: b
                .i32("LeechWithDist")
                .map_or(default.leech_with_distance, |on| on != 0),
            exchange: {
                let mut prices = default.exchange;
                for (k, price) in prices.iter_mut().enumerate() {
                    if let Some(value) = b
                        .i32(&format!("lotto{}", k + 2))
                        .and_then(|v| u32::try_from(v).ok())
                    {
                        *price = value;
                    }
                }
                prices
            },
            riding: {
                let mut values = default.riding;
                for (value, name) in
                    values
                        .iter_mut()
                        .zip(["ReitenSkOff", "ReitenSKLev", "ReitenSKMW"])
                {
                    if let Some(read) = b.i32(name).and_then(|v| i16::try_from(v).ok()) {
                        *value = f32::from(read);
                    }
                }
                values
            },
            stands_off: b
                .i32("SleepIdleSetIdleChance")
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(default.stands_off),
            guns: {
                let [(pistols, pistols_falloff), (muskets, muskets_falloff)] = default.guns;
                [
                    (
                        b.f32("HandGunRange").unwrap_or(pistols),
                        b.f32("HandGunFalloff").unwrap_or(pistols_falloff),
                    ),
                    (
                        b.f32("RifleRange").unwrap_or(muskets),
                        b.f32("RifleFalloff").unwrap_or(muskets_falloff),
                    ),
                ]
            },
            hardened,
            of: difficulty,
        }
    }

    /// The chance in 1,000 at a tick that a creature of another type than the dash's stands off
    /// from its target, a player's hero held by a knock-back (`SleepIdleSetIdleChance`, 20 in
    /// GOG 2.28's balance; `0x4E066C`–`0x4E069B`, docs/re/ai.md, "A held creature", #4147).
    pub fn stands_off(&self) -> u32 {
        self.stands_off
    }

    /// The guns' fall-off of a strike at `distance` world units from its target, by the items'
    /// values `hands` of its attacker's left hand and its right ([`Holds::hands`];
    /// `0x56D219`–`0x56D47A`): the right hand's factor, then the left's, each
    /// `r/(max(d − r, 0)·f + r)` on the distance rounded to the nearest whole, `r` and `f` its
    /// family's range and fall-off, for a weapon of [`PISTOLS_FAMILY`] or [`MUSKETS_FAMILY`], 1
    /// for any other hand ([`Blow::falloff`]).
    pub fn gun_falloff(&self, hands: &[Option<ItemValues>; 2], distance: f32) -> [f64; 2] {
        let distance = f64::from(distance.round());
        [hands[1], hands[0]].map(|held| {
            let (range, falloff) = match held.map(|values| values.family) {
                Some(PISTOLS_FAMILY) => self.guns[0],
                Some(MUSKETS_FAMILY) => self.guns[1],
                _ => return 1.0,
            };
            let range = f64::from(range);
            range / ((distance - range).max(0.0) * f64::from(falloff) + range)
        })
    }

    /// The combat master's exchange's price of `runes` runes (`0xAD4B2C`'s word by the count): 0
    /// below two, which the button does not light for, the balance's `lotto2` to `lotto4` for two
    /// to four.
    pub fn exchange_price(&self, runes: usize) -> u32 {
        runes
            .checked_sub(2)
            .and_then(|k| self.exchange.get(k))
            .copied()
            .unwrap_or(0)
    }

    /// The parameters `[a, b, most]` of the rare effect `effect`: the balance's, else [`RARE`].
    pub fn rare(&self, effect: u32) -> [f32; 3] {
        self.rare
            .iter()
            .find(|&&(listed, _)| listed == effect)
            .map_or(RARE, |&(_, parameters)| parameters)
    }

    /// The difficulty the rules are of.
    pub fn difficulty(&self) -> Difficulty {
        self.of
    }

    /// How the difficulty hardens a creature, `hostile` to the hero or not: none that is not.
    pub fn hardened(&self, hostile: bool) -> Hardened {
        if hostile { self.hardened } else { Hardened::No }
    }

    /// The factor of the Dark Elf's traps' strikes, the bomb's, the pentagram's and the poison's
    /// (`0x5ABD80` at `0x5AC6E9` to `0x5AC7A3`), and of their tooltip (`0x589737`), of a creature
    /// of the skills `skills`, its third attribute `a2` and the points spent on it `spent`, which
    /// the attribute holds already and which the original adds again (`0x5A03B0`, the stats'
    /// byte `+0x1E`): the curves of its skills 2 and 26 summed times the float 0.01, stored as a
    /// float, plus `(spent + a2)` over `BalanceGeschick`, plus 1, stored as a float.
    pub fn trap_factor(&self, skills: &[(u8, u32)], (a2, spent): (f32, u8)) -> f32 {
        let level = |skill: u8| {
            skills
                .iter()
                .find(|&&(id, _)| id == skill)
                .map_or(0, |&(_, at)| at)
        };
        let curves = stored(
            (f64::from(curve(self.curves.damage, level(2)))
                + f64::from(curve(self.curves.traps, level(26))))
                * HUNDREDTH,
        );
        stored(
            (f64::from(spent) + f64::from(a2)) / f64::from(self.geschick) + f64::from(curves) + 1.0,
        )
    }

    /// The factor of the whole value of the Gladiator's 1016's effect, of a creature of the
    /// skills `skills` and the attribute `a0` `strength` (`0x4FF0B0` at `0x500203`): one plus a
    /// hundredth of the damage multipliers' curve at the level of its skill 2 plus `strength`
    /// over `BalanceGeschick`, at 53 bits (`opensacred_rules::arts::glance`).
    pub fn glance_factor(&self, skills: &[(u8, u32)], strength: f32) -> f64 {
        let level = skills
            .iter()
            .find(|&&(skill, _)| skill == 2)
            .map_or(0, |&(_, at)| at);
        f64::from(curve(self.curves.damage, level)) * HUNDREDTH
            + f64::from(strength) / f64::from(self.geschick)
            + 1.0
    }

    /// The element that a weapon of each kind's most damage `most` shows in hand
    /// (`crate::arrows::weapon_element`), by the balance's `SpawnWeaponMin` and `SpawnWeaponMax`.
    pub fn weapon_element(&self, most: [f32; 4]) -> Option<(crate::arrows::Element, f32)> {
        crate::arrows::weapon_element(most, self.spawn_weapon)
    }

    /// The damages that a skeleton warrior of the level `level` gives the head it throws off
    /// (`crate::undead::head_damage`), by the balance's `SpawnWeaponMin` and `SpawnWeaponMax`.
    pub fn head_damage(
        &self,
        level: u32,
        dice: &mut impl crate::spawning::Dice,
    ) -> [[f32; 2]; KINDS] {
        crate::undead::head_damage(level, self.spawn_weapon, dice)
    }

    /// The damages of the four kinds of a dragon's fire on the ground (923, `0x5AF75D`): each
    /// kind's `dragonfire_dmg_*` times one plus a hundredth of the damage multipliers' curve at the
    /// level `skill_2` of the dragon's skill 2, times its level `level` plus 9, truncated and held
    /// to 65,534, at 53 bits.
    pub fn ground_fire_damages(&self, level: u32, skill_2: u32) -> [f32; 4] {
        self.object_damages(self.dragon_fire, level, skill_2)
    }

    /// The damages of the four kinds of a dryad ghost's strike (1162, `0x5B17AB`): as a dragon's
    /// fire on the ground's ([`Self::ground_fire_damages`]) of `dryadghost_dmg_*`, at the level
    /// of its object's first word, 0 for a fill's ghost, and the skill 2 of its dummy 1249: 18
    /// physical and 22 fire at a skill of 0.
    pub fn dryad_ghost_damages(&self, skill_2: u32) -> [f32; 4] {
        self.object_damages(self.dryad_ghost, 0, skill_2)
    }

    /// The damages of the four kinds of a hunting slave's strike of the last fight (921,
    /// `0x5AF593`; #2919): each kind's `shaddar_slave_dmg_*` rounded down, 100 each.
    pub fn slave_damages(&self) -> [f32; 4] {
        self.shaddar_slave.map(f32::floor)
    }

    /// A slave's wandering speed in the flight's units a second (`shaddar_slave_speed` rounded
    /// down, `0x7AA6F0`), 85.
    pub fn slave_speed(&self) -> f32 {
        self.shaddar_slave_speed.floor()
    }

    /// The damages of the four kinds of a creature's spit (880, `0x4E5C7A`; #2099): each kind's
    /// `spiderpuke_dmg_*` times the spitter's level `level`, times one plus its dexterity
    /// `dexterity` over `BalanceGeschick`, times one plus a hundredth of the damage multipliers'
    /// curve at the level `skill_2` of its skill 2; the eiterblume's (186) times
    /// [`EITERBLUME_SPIT`] and its spinneling's (333) times [`SPINNELING_SPIT`]; truncated and held
    /// to 65,534 as the object's strike takes them (`0x5AE93E`).
    pub fn spit_damages(
        &self,
        creature: u32,
        level: u32,
        (dexterity, skill_2): (f32, u32),
    ) -> [f32; 4] {
        let lore = f64::from(curve(self.curves.damage, skill_2)) * HUNDREDTH + 1.0;
        let skill = f64::from(dexterity) / f64::from(self.geschick) + 1.0;
        let kind = match creature {
            186 => f64::from(EITERBLUME_SPIT),
            333 => f64::from(SPINNELING_SPIT),
            _ => 1.0,
        };
        self.spit.map(|base| {
            let value = f64::from(base) * f64::from(level) * skill * lore * kind;
            stored(value.trunc().clamp(0.0, 65_534.0))
        })
    }

    /// Each kind's `per_level` times one plus a hundredth of the damage multipliers' curve at the
    /// level `skill_2`, times `level` plus 9, truncated and held to 65,534, at 53 bits.
    fn object_damages(&self, per_level: [f32; 4], level: u32, skill_2: u32) -> [f32; 4] {
        let factor = f64::from(curve(self.curves.damage, skill_2)) * HUNDREDTH + 1.0;
        let reach = f64::from(level) + 9.0;
        per_level.map(|per_level| {
            let value = factor * reach * f64::from(per_level);
            stored(value.trunc().clamp(0.0, 65_534.0))
        })
    }

    /// The curve of the skill `skill` at `level` that the arts' tooltip reads (`0x5893B0`): the
    /// weapon lore's (2), the damage multipliers', and the magic lore's (14); none of another.
    pub fn lore_curve(&self, skill: u8, level: u32) -> Option<f32> {
        match skill {
            2 => Some(curve(self.curves.damage, level)),
            14 => Some(curve(self.curves.magic, level)),
            26 => Some(curve(self.curves.traps, level)),
            _ => None,
        }
    }

    /// The balance's `BalanceGeschick`, over which the attributes add to some arts' factors.
    pub fn geschick(&self) -> f32 {
        self.geschick
    }

    /// The terror's per cent that every hero's look has before its items' 852, as the list of
    /// the bonuses tells it (`0x55E5E0` at `0x55F1B6`, #3100): `SchreckenBase/D`, rounded, `D`
    /// the difficulty's factor of the sets ([`Self::terror_threshold`]).
    pub fn terror_base(&self) -> u32 {
        let factor = f64::from(crate::set_bonuses::factor(self.of));
        whole_f64(
            (f64::from(self.terror_base) / factor + 0.5)
                .trunc()
                .max(0.0),
        )
    }

    /// The level on bronze's scale at or below which the look of a hero of level `level`, its
    /// items' effect 852 of `value` ([`TERROR`]), kills a hostile creature at once ([`terrifies`],
    /// `0x5903F0`, read 2026-11-08 for #1125): none without the effect; else the per cent
    /// `⌊v + SchreckenBase/D + 0.5⌋` of its level, rounded, at most 100, `D` the difficulty's
    /// factor of the sets (`set_bonuses::factor`).
    pub fn terror_threshold(&self, value: f32, level: u32) -> u32 {
        if value == 0.0 {
            return 0;
        }
        let factor = f64::from(crate::set_bonuses::factor(self.of));
        let per_cent = (f64::from(self.terror_base) / factor + f64::from(value) + 0.5).trunc();
        let threshold = (per_cent * f64::from(0.01_f32) * f64::from(level) + 0.5).trunc();
        whole_f64(threshold.clamp(0.0, 100.0))
    }

    /// The multi-shot's factor of a shot of `arrows` arrows (`0x56D173`): `Multipfeil` to the
    /// power of the number, 1 for a single arrow.
    pub fn multi_shot(&self, arrows: u32) -> f32 {
        if arrows <= 1 {
            1.0
        } else {
            self.multi_shot
                .powi(i32::try_from(arrows).unwrap_or(i32::MAX))
        }
    }

    /// The factor `share` of a strike (the event's `+0x1C`) of an attacker under the multi-shot
    /// of the whole value `whole` with a ranged weapon in a hand, every strike of its, an arrow's
    /// or a spell's (`0x56D11E`–`0x56D184`; docs/re/fight.md, "The archers"): `share`, 0 or 1
    /// taken as 1, times [`Self::multi_shot`] of its arrows ([`crate::arrows::volley`]).
    pub fn multi_shot_share(&self, share: f32, whole: i32) -> f32 {
        let share = if share == 0.0 || share == 1.0 {
            1.0
        } else {
            share
        };
        share * self.multi_shot(crate::arrows::volley(Some(whole)))
    }

    /// The factor of a creature's level `level` (`0x5658F0`): the first pair of points whose
    /// levels hold it, else the last pair, which the original takes without its test, so that
    /// the factor goes on along the last segment's line above the last point (#418); the pair's
    /// first weight plus the level times its slope, the level taken whole rather than from the
    /// first point (the original's own). 1 without two points. As the client's FPU computes it
    /// (`0x565BF9` to `0x565C2E`): the slope first, then the level and the first weight, in
    /// double precision, the factor stored as a float; in floats throughout, 2.4400005 at level
    /// 216 took a most health of 109,259 to 266,592, where the original's 2.4400003 takes it to
    /// 266,591 (#1449).
    fn level_factor(&self, level: f32) -> f32 {
        let pairs = self.points.windows(2);
        let last = pairs.clone().last();
        pairs
            .take(self.points.len().saturating_sub(2))
            .find(|pair| pair[0].0 <= level && level <= pair[1].0)
            .or(last)
            .map_or(1.0, |pair| {
                let ((s0, w0), (s1, w1)) = (pair[0], pair[1]);
                let [s0, w0, s1, w1, level] = [s0, w0, s1, w1, level].map(f64::from);
                stored(w0 + level * ((w1 - w0) / (s1 - s0)))
            })
    }
}

/// Whether a creature of level `level` takes on a hero of level `hero` (`0x542B20`, docs/re/fight.md,
/// "Who fights"): its level on bronze's scale ([`Rules::on_bronze`]) against the hero's, `r` above
/// the threshold `t` ([`levels_ratio`]) by more than 0.04 of `voll − t`: when the hero would earn
/// more than the least experience from it.
pub fn takes_on(level: u32, hero: u32, (anteil, voll): (f32, f32)) -> bool {
    let (r, t) = levels_ratio(level, hero, anteil);
    r > t && (r - t) / (voll - t) > 0.04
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

/// The base attributes that the stats' maker `0x586C00` gives a type without a `Creature.pak`
/// record (docs/re/spawning.md, "A type without a record").
pub const RECORDLESS_BASE: [u8; 6] = [25, 15, 20, 20, 10, 5];
/// The walk and run speeds that `0x4F73C0` gives a type that its list of types leaves out, which
/// `0x4F75F0` takes where the type's record gives none.
pub const DEFAULT_SPEEDS: [u16; 2] = [100, 200];

/// The record that a type of `id` without one in `Creature.pak` is made as, the waters' crab 163
/// (`0x43AD80` gives it none; docs/re/spawning.md, "A type without a record"): of class 0, the
/// stats' maker's base attributes ([`RECORDLESS_BASE`]) with no skill, bonus or damping, the flags
/// 0 of the table's first record, which the shadow's test reads, and the default speeds
/// ([`DEFAULT_SPEEDS`], the crab's); no experience, its kill's not read.
pub fn recordless(id: u32) -> Creature {
    Creature {
        id,
        class: 0,
        flags: 0,
        experience: [0, 0],
        base: RECORDLESS_BASE,
        skills: [0; 2],
        skills_extra: [0; 16],
        speed: DEFAULT_SPEEDS,
        bonus: [[0; 2]; 6],
        bonus_value: [0; 6],
        bonus_class: [0; 6],
        damping: [[0; 5]; KINDS],
    }
}

/// A creature type's values of `Creature.pak` that its fight takes: its six base attributes
/// (`+0x0C`), its six bonuses (`+0x2A`: a kind and a target; their values `+0x36` and the
/// opponents' classes `+0x3C`), the per cent of each kind's damage that it takes off on each
/// difficulty (`+0x42`), and its experience (`+0x08`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Base {
    /// Its type, the record's id.
    pub id: u32,
    pub attributes: [u8; 6],
    pub bonus: [[u8; 2]; 6],
    pub bonus_value: [u8; 6],
    pub bonus_class: [u8; 6],
    pub damping: [[u8; 5]; KINDS],
    pub experience: [u16; 2],
    /// Its eight skill slots (`0x586C00`): `+0x14`, `+0x15` and, for a type not of class 1, the
    /// first six of `+0x16`; 0 for none. A hero learns into its empty slots ([`Base::learn`]).
    pub skills: [u8; 8],
    /// The hero's attribute points spent on each attribute (`e_i`, the stats' `+0x1C`…,
    /// `0x580E90`), which its attributes and its multipliers take; 0 for an NPC.
    pub extras: [u8; 6],
    /// The hero's skills' base levels by slot (the stats' `+0x2C`…, `0x5824A0`), 0 for a slot
    /// at its first level (1).
    pub levels: [u8; 8],
    /// The class's skills to learn, in their order (`Creature.pak +0x16`, `0x581070`).
    pub learnable: [u8; 16],
    /// Whether its creature is in the Vampiress's night form (`+0x14` bit `0x2000`), which takes
    /// [`NIGHT_SLOWS`] off its three speeds.
    pub night: bool,
    /// Whether its creature is a vision (`+0x14` bit `0x200000`), whose magic damage multiplier
    /// and resistances' factors [`combat_with`] changes ([`VISION_MAGIC_RISE`],
    /// [`VISION_RESISTANCE_TIMES`]). Not saved: an NPC's is made again with the NPC, and no hero
    /// is one.
    #[serde(skip)]
    pub vision: bool,
    /// How the difficulty hardens its creature, hostile to the hero ([`Rules::hardened`]).
    pub hardened: Hardened,
}

/// The casts' speed `+0x3E` that a creature starts with but the Wood Elf ([`cast_speed`]; seen
/// 120 for the Mage and the Vampiress by day, #672, #792).
pub const CAST_SPEED: f32 = 120.0;

/// What a vision's mark adds to its magic damage multiplier `P_2` after the multipliers' 1
/// (`0x57B696`; docs/re/fight.md, "The multipliers' arithmetic").
pub const VISION_MAGIC_RISE: f32 = 0.5;

/// What a vision's mark multiplies its resistances' factors `R_k` by, kind by kind, before the
/// resistance skill's part (`0x57B6A8`–`0x57B6DE`; docs/re/fight.md, "The multipliers'
/// arithmetic").
pub const VISION_RESISTANCE_TIMES: [f32; KINDS] = [2.0, 2.0, 0.5, 2.0];

/// What the Vampiress's night form takes off the attack speed, `+0x3E` and the pace, after the
/// skills and before their limits (`0x5796A0` at `0x57CA23`, the creature's `+0x14` bit
/// `0x2000`; seen: 154, 120 and 130 by day, 139, 105 and 115 by night).
pub const NIGHT_SLOWS: f32 = 15.0;

impl Base {
    pub fn of(creature: &Creature) -> Self {
        Self {
            id: creature.id,
            attributes: creature.base,
            bonus: creature.bonus,
            bonus_value: creature.bonus_value,
            bonus_class: creature.bonus_class,
            damping: creature.damping,
            experience: creature.experience,
            skills: {
                let mut skills = [0; 8];
                skills[..2].copy_from_slice(&creature.skills);
                if creature.class != crate::minds::HEROES {
                    skills[2..].copy_from_slice(&creature.skills_extra[..6]);
                }
                skills
            },
            extras: [0; 6],
            levels: [0; 8],
            learnable: creature.skills_extra,
            night: false,
            vision: false,
            hardened: Hardened::No,
        }
    }

    /// Its base byte `i` as the recomputation takes it (`0x5796A0`): `b3` hardened on platinum
    /// and niobium for a creature hostile to the hero ([`Hardened::attribute`], `0x579B5B`,
    /// `0x579C04`), which its `a3`, its most health and its regeneration take; the others as they
    /// are.
    fn attribute(&self, i: usize) -> u32 {
        let b = u32::from(self.attributes[i]);
        if i == 3 {
            self.hardened.attribute(b)
        } else {
            b
        }
    }

    /// The skills that the hero may learn now (`0x581070`): its class's list, less the skills
    /// it holds, the first eight in order.
    pub fn learnable_now(&self) -> Vec<u8> {
        let mut held: Vec<u8> = self.skills.iter().copied().filter(|&s| s != 0).collect();
        self.learnable
            .iter()
            .copied()
            .filter(|&skill| {
                if skill == 0 {
                    return false;
                }
                // Each held skill takes out its first copy alone.
                match held.iter().position(|&h| h == skill) {
                    Some(at) => {
                        held.remove(at);
                        false
                    }
                    None => true,
                }
            })
            .take(8)
            .collect()
    }

    /// Spends an attribute point on the attribute `k` (`0x580E90`): whether it did.
    pub fn raise_attribute(&mut self, k: usize, experience: &mut Experience) -> bool {
        if experience.attribute_points == 0 || k >= 6 {
            return false;
        }
        experience.attribute_points -= 1;
        self.extras[k] = self.extras[k].saturating_add(1);
        true
    }

    /// Spends a skill point on the skill of the slot `slot` (`0x5824A0`) where its base level is
    /// below the hero's level `level`: whether it did.
    pub fn raise_skill(&mut self, slot: usize, level: u32, experience: &mut Experience) -> bool {
        let (Some(&skill), Some(&base)) = (self.skills.get(slot), self.levels.get(slot)) else {
            return false;
        };
        let base = base.max(1);
        if skill == 0 || experience.skill_points == 0 || u32::from(base) >= level {
            return false;
        }
        experience.skill_points -= 1;
        self.levels[slot] = base.saturating_add(1);
        true
    }

    /// Learns `skill` into the first empty slot at its first level (`0x581120`): whether it did.
    pub fn learn(&mut self, skill: u8, experience: &mut Experience) -> bool {
        if experience.to_learn == 0 || skill == 0 {
            return false;
        }
        let Some(slot) = self.skills.iter().position(|&s| s == 0) else {
            return false;
        };
        experience.to_learn -= 1;
        experience.learnt += 1;
        self.skills[slot] = skill;
        self.levels[slot] = 1;
        true
    }

    /// Gives the hero `skill` at the base level `base` whatever its points and level, as the
    /// original's driver gives it (#1925: `0x581120` and `0x5824A0` with the points they take
    /// added first): learnt into the first empty slot unless it holds it, then its base raised
    /// to `base`; whether it holds the skill now.
    pub fn give_skill(&mut self, skill: u8, base: u8, experience: &mut Experience) -> bool {
        if skill == 0 {
            return false;
        }
        let slot = match self.skills.iter().position(|&s| s == skill) {
            Some(slot) => slot,
            None => {
                let Some(slot) = self.skills.iter().position(|&s| s == 0) else {
                    return false;
                };
                experience.learnt += 1;
                self.skills[slot] = skill;
                slot
            }
        };
        self.levels[slot] = self.levels[slot].max(base).max(1);
        true
    }
}

/// What a creature holds, as its values take it: a weapon (`0x546F80`), a shield (`0x54A660`),
/// a ranged weapon (the kinds 7, 12, 13 and 14, `0x54A2A0`) and among them a gun (the kinds 13
/// and 14, `0x54A340`, by which the cursor shows a pistol over a foe), the values of the items it
/// holds and wears that have them (an NPC's in its hands, a hero's of its template too), the
/// weapons in its hands ([`Wielded`]), and what the sets of its pieces give it
/// ([`crate::set_bonuses::stats`], a hero's alone, #1727); the class of what it holds and whether
/// it strikes with two weapons, by which its strikes hit ([`Holds::share`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holds {
    pub weapon: bool,
    pub shield: bool,
    pub ranged: bool,
    pub gun: bool,
    pub items: Vec<ItemValues>,
    /// The values of the items in its left hand (slot 12) and its right (slot 13), of those that
    /// have some (`0x556F50`), which a shot's arrow takes its element from
    /// ([`crate::arrows::shot_element`]).
    pub hands: [Option<ItemValues>; 2],
    /// What its hands hold as its weapon skills test it ([`Holds::skill`], [`Holds::trains`]).
    pub wielded: Wielded,
    pub sets: crate::set_bonuses::Stats,
    /// Whether it sits on a mount (`0x552660`), which its riding skill's curve weighs its `A`
    /// multiplier by ([`combat_with`]).
    pub mounted: bool,
    /// The class of what it holds (`0x546F80`), [`TWO_WEAPONS_CLASS`] for a weapon in each hand,
    /// by which a strike of a clip of one hit point hits twice ([`crate::minds::hit_due`]).
    pub class: u8,
    /// Whether it strikes with two weapons, its class [`TWO_WEAPONS_CLASS`] or an item in each
    /// hand, the left no shield, which halves its hits' share ([`Holds::share`]).
    pub two: bool,
    /// The levels of its items by their places in [`Self::items`] as its game knows them, the
    /// levels their tooltips tell, each at least its sockets' items' highest (`0x5D3AB0`,
    /// `0x5C0810`), by which they lower its speeds ([`combat_with`], #3080); an item past its
    /// end, or of 0, takes the level its values work out ([`item_level`]).
    pub levels: Vec<u32>,
    /// The art of its bar's right selected slot, a hero's alone (`0x5D9BA0(1)`, `0x5D9460`;
    /// **hypothesis**: an NPC's id has no bar), whose arts' skills raise its casts' rate
    /// ([`arts::raises_casts`]).
    pub art: Option<u32>,
}

/// The class of what a creature holds with a weapon in each hand, the left no shield
/// (`0x546F80`).
pub const TWO_WEAPONS_CLASS: u8 = 8;

/// Whether the guns' fall-off ([`Rules::gun_falloff`]) weighs a strike of an attacker making
/// the art `art`, or, making none, a `shot` of its attack (the action 5; `0x56D219`): an art
/// that [`crate::arts::generic`] takes for a `Rundum`, a `Hardhit` or an `Attacke` (1000 to
/// 1002), the Dwarf's among them.
pub fn falls_off(art: Option<u16>, shot: bool) -> bool {
    art.map_or(shot, |art| {
        (1000..=1002).contains(&crate::arts::generic(art))
    })
}

/// The pistols' family (`Weapon.pak +0x85`), whose shots fall off beyond `HandGunRange`
/// ([`Rules::gun_falloff`]).
pub const PISTOLS_FAMILY: u8 = 30;

/// The muskets' family (`Weapon.pak +0x85`), whose shots fall off beyond `RifleRange`
/// ([`Rules::gun_falloff`]).
pub const MUSKETS_FAMILY: u8 = 31;

/// The class of what a creature holds that the skill 13 takes whatever its right hand's family
/// (`0x546F80`; `0x566F19`).
pub const STAFF_CLASS: u8 = 10;

/// The kinds of a ranged weapon (`0x54A2A0`), which the skill 7 takes.
pub const RANGED_KINDS: [u8; 4] = [7, 12, 13, 14];

/// The weapons in a creature's hands as its weapon skills test them (`0x566070`'s cases;
/// docs/re/fight.md, "The weapon skills").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wielded {
    /// The family of what its right hand holds (`Weapon.pak +0x85`), if it holds anything.
    pub right: Option<u8>,
    /// Its weapons' families and kinds (`Weapon.pak +0x85`, `+0x1E`), the left hand's first.
    pub weapons: Vec<(u8, u8)>,
}

impl Wielded {
    /// Whether one of its weapons is of a family that `test` passes.
    fn family(&self, test: fn(u8) -> bool) -> bool {
        self.weapons.iter().any(|&(family, _)| test(family))
    }
}

impl Holds {
    /// Its hits' share of a strike (the event 5's factor `+0x1C`, `0x4EA3F0`): a half with two
    /// weapons, so that the two hits of a strike deal the damage of both once, else whole.
    pub fn share(&self) -> f32 {
        if self.two { 0.5 } else { 1.0 }
    }

    /// The skill whose level lessens the shortfall of its weapon's level ([`weapon_skill`]).
    pub fn skill(&self) -> u8 {
        weapon_skill(self.class, &self.wielded)
    }

    /// Whether the weapon skill `skill` adds its parts to its `A`'s multiplier and its attack
    /// speed (`0x566070`'s cases; docs/re/fight.md, "The weapon skills"): each skill by a test
    /// of its own, so that two may hold at once: 3, 4 and 5 for a weapon of their families
    /// without two weapons, 6 for two weapons or the class 0 with an item in the right hand, 7
    /// for a ranged weapon whatever the other hand holds, 13 for the class [`STAFF_CLASS`] or a
    /// right hand's family 10, 24 for the class 0.
    pub fn trains(&self, skill: u8) -> bool {
        let two = self.class == TWO_WEAPONS_CLASS;
        let wielded = &self.wielded;
        match skill {
            3 => !two && wielded.family(|f| matches!(f, 21 | 23 | 24)),
            4 => !two && wielded.family(|f| f < 5 || f == 10),
            5 => !two && wielded.family(|f| matches!(f, 5 | 6 | 22)),
            6 => two || (self.class == 0 && wielded.right.is_some()),
            7 => wielded
                .weapons
                .iter()
                .any(|(_, kind)| RANGED_KINDS.contains(kind)),
            13 => self.class == STAFF_CLASS || wielded.right == Some(10),
            24 => self.class == 0,
            _ => false,
        }
    }
}

/// An item's values (its record, docs/re/items.md): each kind's least and most damage, its
/// resistances, its `A` and `D`.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ItemValues {
    pub damage: [[f32; 2]; KINDS],
    pub resistance: [f32; KINDS],
    pub attack: f32,
    pub defence: f32,
    /// Its bonus slots, where its record gives them (a fixed item's, a hero template's).
    pub bonuses: [Bonus; BONUSES],
    /// Its type's category (`items.pak +0x2E`, `0x426220`), by which its level lowers its
    /// holder's attack speed (5 and 27) or pace (6, 13, 17 to 19 and 21 to 25).
    pub class: u8,
    /// The scale of its template (`0x42CA70`, its word 6), 0 without one ([`item_level`]).
    pub scale: u32,
    /// Its record's family (`Weapon.pak +0x85`, the byte `+0x05` of its flags word), by which a
    /// weapon asks its skill ([`weapon_skill`]).
    pub family: u8,
    /// Its sockets' kinds (`+0x0C…+0x13`: 0 none, 1 bronze, 2 silver, 3 gold), which the item
    /// maker's quality pass rolls ([`crate::drops::Sockets`]).
    pub sockets: [u8; SOCKETS],
    /// Its class bits and the bit `0x40` (`+0x04`): its record's, or for a made item those that
    /// [`crate::drops::Catalogue::made_classes`] works out from its triples' (`0x5D5080`); 0
    /// for a value of an old save, which takes its type's record's.
    #[serde(default)]
    pub classes: u32,
    /// A skill that wearing it needs and that skill's level (`+0x1A`, `+0x1B`), its record's or
    /// what its maker's triples wrote; 0 for none.
    #[serde(default)]
    pub skill: [u8; 2],
    /// Its quality (`+0x04` bits 16–19): its record's, or what the item maker's quality pass
    /// gave it (`crate::drops::quality`, #2267), 15 a unique's.
    #[serde(default)]
    pub quality: u8,
    /// The difficulty that its maker made it on, plus one (`+0x04` bits 24–27, the top byte
    /// `0x11` to `0x15` that `0x5D5080` writes, #2807), by which its worth and its tooltip's icon
    /// go; 0 for an item of its type's record, which keeps the record's.
    #[serde(default)]
    pub difficulty: u8,
}

/// How many bonus slots an item's record has.
pub const BONUSES: usize = 8;

/// The balance's `LongivityCombatFactor`: the share of the survival bonus that the fight takes
/// (`0xAD56B0`; docs/re/character.md).
pub const LONGEVITY: f64 = 0.5;

/// The factor of the hero's level up to which a container's item maker rolls an item's level
/// (`0x890CA4`, [`Rules::contained_level`]), the float a little below 1.05.
const NEAR_HERO: f32 = 1.05;

/// The survival bonus of `minutes` played (`0x6AA062`, `0x565D70(0, m, 120, 50)`):
/// `100·(1 − 1/(1 + (m − 1)/120))`, 0 below a minute.
pub fn survival(minutes: u32) -> f64 {
    if minutes < 1 {
        return 0.0;
    }
    100.0 * (1.0 - 1.0 / (1.0 + (f64::from(minutes) - 1.0) / 120.0))
}

/// The factor by which the local hero's four damages, and its strikes' fixed ones, rise after
/// `minutes` played (the attack record `0x56A50F`–`0x56A63D`, the strike's resolution
/// `0x56C156`–`0x56C303`): `1 + (0.5·c + s)/100`, `c` the [`survival`] curve and `s` the sets'
/// part (`set_bonuses::Stats::survival`, set 28's `10·D`).
pub fn survival_raise(minutes: u32, set: f32) -> f64 {
    1.0 + (LONGEVITY * survival(minutes) + f64::from(set)) / 100.0
}

/// Whether an item's bonus of the effect `effect` marks its wearer by the stats' `+0x2B7` bit
/// `0x40` (the recomputation's switch, `0x57A5AC`), without which the getter of these effects
/// (`0x570ED0`) answers nothing: 840 to 843, 846, 852 to 859, 861 to 863, 865 to 867 and 869
/// (docs/re/items.md, "The bonus effects that the code reads"; 868, which the getter reads, is not
/// among them).
pub fn marks(effect: u32) -> bool {
    matches!(
        effect,
        840..=843 | 846 | 852..=859 | 861..=863 | 865..=867 | 869
    )
}

/// The items' bonus that makes their bearer and the animals foes (`0x360`, docs/re/fight.md,
/// "The animals' foe", #3395).
pub const ANIMALS_FOE: u32 = 864;

/// The low bytes of a bonus slot's condition that name no class of opponents, which the stats'
/// recomputation counts as it counts 0 (`0x5796A0`; docs/re/items.md, "The slots against a class
/// of opponents (`0x568D70`)").
pub const NO_OPPONENTS: [u8; 2] = [0, 13];

/// Whether a bonus slot of the condition `condition` names no class of opponents: its low byte
/// one of [`NO_OPPONENTS`].
pub fn of_no_opponents(condition: u16) -> bool {
    NO_OPPONENTS.contains(&condition.to_le_bytes()[0])
}

/// Whether the items `items` make their bearer a foe of the animals: one of their bonus slots of
/// no class of opponents carries [`ANIMALS_FOE`], whatever its value (the stats' recomputation,
/// `0x57A9AD`).
pub fn foes_of_animals(items: &[ItemValues]) -> bool {
    items
        .iter()
        .flat_map(|item| item.bonuses)
        .any(|bonus| bonus.effect & 0xFFFF == ANIMALS_FOE && of_no_opponents(bonus.condition))
}

/// The items' effects that slow the clock (docs/re/daynight.md, "The clock", #3496): 850 its
/// night's rate, 851 its day's.
pub const NIGHT_SLOWER: u32 = 850;
pub const DAY_SLOWER: u32 = 851;

/// A clock's rate as its setters set it (`0x417640`, `0x417680`): `rate` itself from 0.2 to 5.0,
/// else 1.0.
pub fn clock_rate(rate: f32) -> f32 {
    if (0.2..=5.0).contains(&rate) {
        rate
    } else {
        1.0
    }
}

/// The clock's rates of the day and of the night that the local hero's items `items` of the
/// stored attributes `attributes` give (the stats' recomputation `0x5796A0`): each 1.0
/// (`0x579C58`–`0x579C6D`), then each of their bonus slots of no class of opponents of
/// [`DAY_SLOWER`] takes a tenth of its value off the day's and of [`NIGHT_SLOWER`] off the
/// night's, each through its setter ([`clock_rate`]; `0x57ABC4`, `0x57AB65`).
pub fn clock_rates(items: &[ItemValues], attributes: [f32; 6]) -> [f32; 2] {
    let a = attributes.map(whole);
    let rate = |effect: u32| {
        items
            .iter()
            .flat_map(|item| item.bonuses)
            .filter(|bonus| bonus.effect & 0xFFFF == effect && of_no_opponents(bonus.condition))
            .fold(1.0, |rate, bonus| clock_rate(rate - 0.1 * bonus.value(a)))
    };
    [rate(DAY_SLOWER), rate(NIGHT_SLOWER)]
}

/// The items' effect of the luck (`0x348`), added to a killer's 100 ([`items_luck`]).
pub const LUCK: u32 = 840;
/// The items' effect of the experience (`0x34B`), its value per cent of a kill's base that the
/// killer earns more ([`items_experience`]).
pub const EXPERIENCE: u32 = 843;

/// The luck of the wearer of the items `items` of the stored attributes `attributes` before its
/// sets raise it (`0x564A60`): 100 (the float at `0x890998`) plus their effect 840 of no
/// opponent, truncated toward zero.
pub fn items_luck(items: &[ItemValues], attributes: [f32; 6]) -> f32 {
    (100.0 + item_effect(items, LUCK, attributes, None)).trunc()
}

/// The share of a kill's base experience that the wearer of the items `items` of the stored
/// attributes `attributes` earns more: their effect 843 of no opponent times 0.01
/// (`0x57DBCE`–`0x57DBF3`, the float at `0x890CB0`), which [`experience_with`] takes among its
/// `bonus`.
pub fn items_experience(items: &[ItemValues], attributes: [f32; 6]) -> f32 {
    item_effect(items, EXPERIENCE, attributes, None) * 0.01
}

/// The rare effects of the strike: the critical hit and the wounds' damage (#1779).
pub const CRITICAL: u32 = 859;
pub const WOUNDS: u32 = 867;

/// The parameters `[a, b, most]` of a rare effect that the balance's table lacks, which the client
/// appends for it (`0x5F23A0`).
pub const RARE: [f32; 3] = [100.0, 100.0, 90.0];

/// The value of the effect `effect` of the items `items` of a holder of the stored attributes
/// `attributes` (`0x570ED0`; docs/re/items.md, "The bonus effects that the code reads", #3484):
/// its bonus slots' values summed, each by the attribute that its effect's byte 2 names
/// (`0x568C40`), a slot whose condition names a class of opponents counted only against an
/// opponent of that class (`against`: its side, `0x80` for one ranged or of the mark 8, `0x81`
/// for one mounted, the attack record's test with no test of the holder's type), every slot
/// without an opponent. The getter answers only while the holder is marked ([`marks`]), which an
/// item of one of the rare effects always makes it.
pub fn item_effect(
    items: &[ItemValues],
    effect: u32,
    attributes: [f32; 6],
    against: Option<HurledAt>,
) -> f32 {
    let a = attributes.map(whole);
    items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.effect & 0xFFFF == effect)
        .filter(|bonus| {
            let [class, _] = bonus.condition.to_le_bytes();
            of_no_opponents(bonus.condition) || against.is_none_or(|at| at.is_of(class))
        })
        .map(|bonus| bonus.value(a))
        .sum()
}

/// The chance in per cent of a rare effect of the value `value` and the parameters
/// `[a, b, c]` (`0x56EE3A`…): `(1 − a/(b + v))·100 + 0.5` on the x87 unit, 0 where the value is
/// not above `2⁻²³`, held at most at `c` and at least at 0.
pub fn rare_chance(value: f32, [a, b, c]: [f32; 3]) -> f64 {
    let p = if value > 2f32.powi(-23) {
        (1.0 - f64::from(a) / (f64::from(b) + f64::from(value))) * 100.0 + 0.5
    } else {
        0.0
    };
    p.min(f64::from(c)).max(0.0)
}

/// A strike's critical hit (the effect 859, `0x56E8CC`–`0x56F011`, #1779): of the value `value`
/// (none and no roll at 0), a roll of `R(0, 100)` below its chance ([`rare_chance`]) makes the
/// whole damage `damage` `⌊m·d/10⌋`, `m` of `R(15, 25)`, of `R(15, 30)` where `wider` (a
/// defender both a boss and of a champion's mark); none where the roll fails.
pub fn critical(
    damage: u32,
    value: f32,
    (parameters, wider): ([f32; 3], bool),
    dice: &mut impl Dice,
) -> Option<u32> {
    if value == 0.0 {
        return None;
    }
    let roll = dice.below(CRITICAL_FACES);
    if f64::from(roll) >= rare_chance(value, parameters) {
        return None;
    }
    let m = if wider {
        dice.below(16) + 15
    } else {
        dice.below(11) + 15
    };
    u32::try_from(u64::from(m) * u64::from(damage) / 10).ok()
}

/// How long a knocked-down hero lies (its timer held 5 s from firing, `+0x208` at `+0x204 − 5`,
/// `0x56E74A`), how far it is thrown back from its attacker (`+0x24D` 150 with `+0x200` bit
/// `0x20000`, `0x56E6C6`), and the slot it falls by, at the rate 1.0 (228, its `*_DYING_C`).
pub const KNOCKED_DOWN_SECONDS: f32 = 5.0;
pub const KNOCKED_BACK: f32 = 150.0;
pub const KNOCKED_DOWN_SLOT: u16 = 228;
/// How many knock-downs a hero takes until its marks are cleared (the stats' `+0x2B7` bits `0x80`
/// and `0x100`, the first and the second; with both set none knocks it down).
pub const KNOCK_DOWNS: u8 = 2;

/// Whether a blow knocks a player's hero down (`0x56B130` at `0x56E366`–`0x56E3FB`, #2311): its
/// attacker's level `attacker` above the struck one's `struck` by more than 4 and the roll `roll`
/// (`rand() & 1`, 0 or 1), its damage `damage` at least the struck one's health `health`, and the
/// struck one knocked down fewer than [`KNOCK_DOWNS`] times since its marks were cleared (`marks`);
/// no `+0x2B7` bit 8 spares it (docs/decisions/fight.md, "A knock-down's unconscious line and
/// `+0x2B7` bit 8").
pub fn knocks_down(
    (attacker, struck): (u32, u32),
    roll: u32,
    (damage, health): (u32, u32),
    marks: u8,
) -> bool {
    marks < KNOCK_DOWNS
        && i64::from(attacker) - i64::from(roll) - 4 > i64::from(struck)
        && health <= damage
}

/// The damage of a blow that knocks the hero down (`0x56E6F3`–`0x56E74A`): its health `health`
/// less a ninth of it, one less where that is all of it, at least 1; so that it keeps a ninth, and
/// a hero of 1 to 8 health keeps 1 but of 1 itself.
pub fn knocked_damage(health: u32) -> u32 {
    let damage = health - health / 9;
    let damage = if health <= damage {
        damage.saturating_sub(1)
    } else {
        damage
    };
    damage.max(1)
}

/// A strike's damage raised by its attacker's wounds (the effect 867, `0x56E15D`–`0x56E362`,
/// #1779): of the value `p`, a per cent, and the attacker's health `(current, most)`, the whole
/// damage `damage` becomes `⌊d·(1 + w·p·0.01·TollwutFactor)⌋`, `w` the share of its health lost;
/// as it was where `p` or `w` is 0.
pub fn wounded(damage: u32, p: f32, (current, most): (u32, u32), rules: &Rules) -> u32 {
    if p <= 0.0 || most == 0 {
        return damage;
    }
    let lost = to_f32(most.saturating_sub(current));
    let w = lost / to_f32(most);
    let x = w * p * 0.01;
    if x <= 0.0 {
        return damage;
    }
    let raised = f64::from(damage) * (1.0 + f64::from(x) * f64::from(rules.tollwut));
    whole_u32(raised)
}

/// The effect that raises its wearer's strikes by its own health (842, the text 1127).
pub const PAINKILLER: u32 = 842;
/// The life leech (841, the text 1125).
pub const LEECH: u32 = 841;

/// What the effect 842 of the value `v` adds to a strike's whole damage `damage`, which its
/// attacker pays of its own health (`0x5706F8`–`0x5707F1`, #1366):
/// `⌊⌊d·v·0.01⌋·Painkiller·0.01⌋`, each product on the x87 unit truncated; 0 where `v` is not
/// above 0.
pub fn painkiller(damage: u32, v: f32, rules: &Rules) -> u32 {
    if v <= 0.0 {
        return 0;
    }
    let first = whole_u32(f64::from(damage) * f64::from(v) * f64::from(0.01_f32));
    whole_u32(f64::from(first) * f64::from(rules.painkiller) * f64::from(0.01_f32))
}

/// The attacker's own health after it pays `cost` for its effect 842: at least 1
/// (`0x5707CA`–`0x5707F1`).
pub fn painkiller_paid(current: u32, cost: u32) -> u32 {
    current.saturating_sub(cost).max(1)
}

/// The life that the leech of the value `v` takes back from a strike of the whole damage `damage`
/// against a defender of the health `health` before it, `share` the difficulty's factor of its
/// value (1 on bronze, `crate::drops::Difficulty::leech`) and `distance` the two creatures' ground
/// distance (`0x5708D3`–`0x570A80`, #1366): `min(d, H)·v·share·0.01`, times
/// `Leechfactor/(distance + 1300)` where the distance counts (`LeechWithDist`), else
/// `Leechfactor/1300`, a factor below 0.01 making it 0 (the balance's `0x12C0` and `0x12C4`,
/// which its file does not name, 1300 and 0.01 by its constructor, `0x5E2093`, `0x5E21C8`); 0
/// where `v` is 0.
pub fn leech(
    (damage, health): (u32, u32),
    (v, share): (f32, f32),
    distance: f32,
    rules: &Rules,
) -> f32 {
    if v == 0.0 {
        return 0.0;
    }
    let taken = to_f32(damage.min(health)) * (v * share) * 0.01;
    let distance = if rules.leech_with_distance {
        distance
    } else {
        0.0
    };
    let factor = rules.leech_factor / (distance + LEECH_DISTANCE);
    if factor < LEECH_LEAST {
        return 0.0;
    }
    factor * taken
}

/// The life leech's distance at which its factor halves, and the least factor that takes
/// anything (the balance's `0x12C0` and `0x12C4`).
const LEECH_DISTANCE: f32 = 1_300.0;
const LEECH_LEAST: f32 = 0.01;

/// The attacker's health after its leech takes back `life`: raised by it, at most to its most,
/// truncated (`0x570A0A`–`0x570A80`).
pub fn leeched((current, most): (u32, u32), life: f32) -> u32 {
    let room = to_f32(most.saturating_sub(current));
    let life = if to_f32(current) + life > to_f32(most) {
        room
    } else {
        life
    };
    whole_u32(f64::from(to_f32(current) + life))
}

/// `x` truncated toward zero, held within a `u32`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a strike's damage, not negative, held within a u32"
)]
fn whole_u32(x: f64) -> u32 {
    x.clamp(0.0, f64::from(u32::MAX)) as u32
}

/// The modifier of the hero's sight on the maps' lens (the text 1130).
const FAR_SIGHT: u32 = 853;

/// The world units by which the sight on the maps' lens of a hero holding `holds` grows
/// (`0x6CE9B0`, `0x6CEA26`; docs/re/maps.md): 8 for each point of its items' modifier 853 over
/// its slots, and its sets' (`set_bonuses::Stats::sight`, #1727).
pub fn sight_bonus(holds: &Holds) -> f32 {
    let far: f32 = holds
        .items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.effect & 0xFFFF == FAR_SIGHT)
        .map(|bonus| f32::from(bonus.value))
        .sum();
    8.0 * far + holds.sets.sight()
}

/// How many sockets an item's record has.
pub const SOCKETS: usize = 8;

/// An entry of the hero's list of bonuses, which the column's "+" shows (#1698): a condition, an
/// effect word and the values of the items' slots of them summed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listed {
    pub condition: u16,
    pub effect: u32,
    pub value: f32,
}

/// The hero's list of bonuses of the items `items` (`0x5796A0` at `0x57A42D`, sorted by
/// `0x55E5E0`): each bonus slot's value added to the entry of its condition and effect word, else
/// a new entry, the conditions of the effects 801 to 804 without their bits 13 and 14; the entries
/// of the effect 0 left out, the rest by their effects, 800 to 999 first, then those from 1000,
/// 600 to 799 and those below 200 (the effect's key 1800 more below 600, then 800 more below 800).
pub fn listed_bonuses(items: &[ItemValues]) -> Vec<Listed> {
    let mut list: Vec<Listed> = Vec::new();
    for bonus in items.iter().flat_map(|item| item.bonuses) {
        let condition = if (801..=804).contains(&(bonus.effect & 0xFFFF)) {
            bonus.condition & !0x6000
        } else {
            bonus.condition
        };
        let value = f32::from(bonus.value);
        match list
            .iter_mut()
            .find(|listed| listed.condition == condition && listed.effect == bonus.effect)
        {
            Some(listed) => listed.value += value,
            None => list.push(Listed {
                condition,
                effect: bonus.effect,
                value,
            }),
        }
    }
    list.retain(|listed| listed.effect & 0xFFFF != 0);
    list.sort_by_key(|listed| {
        let mut key = listed.effect & 0xFFFF;
        if key < 600 {
            key += 1800;
        }
        if key < 800 {
            key += 800;
        }
        key
    });
    list
}

/// Whether the items `items` of a holder of the type `holder` mark an undead that it fights
/// (`+0x2B7` bit `0x80`; `0x568D70` at `0x569095`, `0x56ACD0` at `0x56AE38`; docs/re/fight.md,
/// "The undead that rise again", #3385): one of their bonus slots against the undead's class, its
/// condition's low byte [`crate::undead::CLASS`], whose bits 8 to 11 admit the holder, whatever
/// its effect.
pub fn marks_undead(items: &[ItemValues], holder: u32) -> bool {
    items.iter().flat_map(|item| item.bonuses).any(|bonus| {
        bonus.condition.to_le_bytes()[0] == crate::undead::CLASS && bonus.admits(holder)
    })
}

/// A bonus slot of an item's record (docs/re/items.md): its condition word (`+0x3A`), its effect
/// (`+0x4A`, the effect in the low 16 bits, the attribute that scales it in byte 2) and its value
/// (`+0x6A`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bonus {
    pub condition: u16,
    pub effect: u32,
    pub value: i16,
}

impl Bonus {
    /// Whether it counts in the values of a creature of type `holder` (`0x5796A0`): its
    /// condition's low byte 0 or 13, of no opponent's class, and its bits 8 to 11 0 or 7, or
    /// the holder's type (6 the Vampiress's both, 6 and 7; `0x568B30`).
    fn holds(self, holder: u32) -> bool {
        of_no_opponents(self.condition) && self.admits(holder)
    }

    /// Whether its condition's bits 8 to 11 admit a holder of the type `holder` (`0x568B30`): 0
    /// or 7, else the holder's type, 6 the Vampiress's both, 6 and 7; the Dwarf's 8 and the
    /// Daemon's 9 their own type alone, where the original admits every holder for 8 to 15
    /// (docs/decisions/items.md, "A class's bonus for its own type alone").
    fn admits(self, holder: u32) -> bool {
        let [_, kind] = self.condition.to_le_bytes();
        let kind = u32::from(kind & 0xF);
        kind == 0 || kind == 7 || kind == holder || (kind == 6 && holder == 7)
    }

    /// Its value, times one of the attributes `a` over 100 by the effect's byte 2 (`0x568C40`:
    /// 1 `a0`, 2 `a2`, 3 `a1`, 4 `a3`, 5 `a4`, 6 `a5`), the product whole before the hundredth.
    fn value(self, a: [u32; 6]) -> f32 {
        let scale = match (self.effect >> 16) & 0xFF {
            1 => a[0],
            2 => a[2],
            3 => a[1],
            4 => a[3],
            5 => a[4],
            6 => a[5],
            _ => return f32::from(self.value),
        };
        let product = i64::from(self.value) * i64::from(scale);
        #[expect(
            clippy::cast_precision_loss,
            reason = "the client's product of a value and an attribute, a few thousand at most"
        )]
        let product = product as f32;
        product * 0.01
    }
}

/// The class of opponents `0x80` of a bonus slot's condition: a creature with a ranged weapon in a
/// hand (`0x54A2A0`) or of the type's mark 8 (docs/re/arts.md, "The art lines by id").
const AGAINST_RANGED: u8 = 0x80;
/// The class of opponents `0x81`: a creature with another at its `+0x1EC`, its mount or its rider.
const AGAINST_MOUNTED: u8 = 0x81;

/// The creature that a hurled item strikes, as the hurl's resolution weighs the item's bonus
/// slots against it (`0x56ACD0` with an attacker, docs/re/arts.md, "The art lines by id", the
/// damages of a hurled item): the thrower's type, whose bits `0x568B30` tests, and of the struck
/// one its side (`+0x1F0`), whether it holds a ranged weapon or is of the type's mark 8, and
/// whether it rides or is ridden.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HurledAt {
    pub thrower: u32,
    pub side: u8,
    pub ranged: bool,
    pub mounted: bool,
}

impl HurledAt {
    /// Whether a slot against a class of opponents counts against it: its condition's low byte
    /// its side, `0x80` for one ranged, `0x81` for one mounted, where its bits 8 to 11 admit the
    /// thrower.
    fn counts(self, bonus: Bonus) -> bool {
        let [class, _] = bonus.condition.to_le_bytes();
        bonus.admits(self.thrower) && self.is_of(class)
    }

    /// Whether a slot's class of opponents `class` names it: its side, `0x80` for one ranged,
    /// `0x81` for one mounted.
    fn is_of(self, class: u8) -> bool {
        class == self.side
            || (class == AGAINST_RANGED && self.ranged)
            || (class == AGAINST_MOUNTED && self.mounted)
    }
}

/// What the bonus slots of a creature's items against a class of opponents add in a strike's
/// attack record (`0x568D70` with an opponent; docs/re/items.md, "The slots against a class of
/// opponents (`0x568D70`)", #3417): to each kind's ends (801 to 804) and resistance (with the
/// condition's bit 15), to its damage multipliers (805 to 808 of no bit or of the bit 14) and its
/// resistance's factor (of the bit 15), and to `A`'s (809) and `D`'s (810) multipliers; those of
/// the bit 13, the spells', count in no strike.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AgainstClass {
    pub ends: [f32; KINDS],
    pub resistance: [f32; KINDS],
    pub multipliers: [f32; KINDS],
    pub resistance_factors: [f32; KINDS],
    pub attack_factor: f32,
    pub defence_factor: f32,
    /// What an undead's damage multipliers and resistances' factors are multiplied by against a
    /// bearer of the purple potion ([`Self::with_potions`]), none otherwise.
    pub lowered: Option<f32>,
}

impl AgainstClass {
    /// These slots with the purple potions' part in the record (`0x569A29`–`0x569D72`;
    /// docs/re/items.md, "The slots against a class of opponents (`0x568D70`)", #3483): a holder
    /// that bears the potions of the values `own` against an undead, `opponent_undead`, takes
    /// their sum more on each damage multiplier and resistance's factor; an undead holder,
    /// `holder_undead`, against a bearer of the potions of the values `opponent` takes its
    /// multipliers and factors times their product, where the original divides them by each, a
    /// repair (docs/decisions/fight.md, "The purple potion lowers the undead").
    #[must_use]
    pub fn with_potions(
        mut self,
        own: &[f32],
        opponent_undead: bool,
        opponent: &[f32],
        holder_undead: bool,
    ) -> Self {
        if opponent_undead {
            let more: f32 = own.iter().sum();
            for kind in 0..KINDS {
                self.multipliers[kind] += more;
                self.resistance_factors[kind] += more;
            }
        }
        if holder_undead && !opponent.is_empty() {
            self.lowered = Some(opponent.iter().product());
        }
        self
    }
}

/// Whether a bonus slot of the condition `condition` and the effect word `effect` counts anywhere
/// (docs/re/items.md, "The slots against a class of opponents (`0x568D70`)", #3485): one of no
/// class of opponents, its condition's low byte 0 or 13, wherever its effect is read; one against
/// a class only in a strike's attack record, 801 to 810 but 805 to 808 of the spells' bit 13 alone
/// ([`against_class`]), and in the rare effects' getter, 840 to 869 ([`item_effect`]).
pub fn counts_against_class(condition: u16, effect: u32) -> bool {
    match effect & 0xFFFF {
        _ if of_no_opponents(condition) => true,
        801..=804 | 809 | 810 | 840..=869 => true,
        805..=808 => condition & 0x8000 != 0 || condition & 0x6000 != 0x2000,
        _ => false,
    }
}

/// What the slots against a class of the items `items` add against the opponent `at`
/// ([`AgainstClass`]): each slot whose condition's low byte is not 0 or 13 and that counts
/// against `at` ([`HurledAt`], its `thrower` the holder's type), its value by the holder's
/// stored attributes `attributes` (`0x568C40`), in the order of the items and their slots.
pub fn against_class(items: &[ItemValues], attributes: [f32; 6], at: HurledAt) -> AgainstClass {
    let a = attributes.map(whole);
    let mut add = AgainstClass::default();
    for bonus in items.iter().flat_map(|item| item.bonuses) {
        if of_no_opponents(bonus.condition) || !at.counts(bonus) {
            continue;
        }
        let value = bonus.value(a);
        let effect = bonus.effect & 0xFFFF;
        let kind = |first: u32| {
            effect
                .checked_sub(first)
                .and_then(|kind| usize::try_from(kind).ok())
        };
        match effect {
            801..=804 => {
                if let Some(kind) = kind(801) {
                    if bonus.condition & 0x8000 != 0 {
                        add.resistance[kind] += value;
                    } else {
                        add.ends[kind] += value;
                    }
                }
            }
            805..=808 => {
                if let Some(kind) = kind(805) {
                    // The first of the bits 15, 14 and 13 that it holds: the resistance's factor,
                    // the multipliers (as of no bit), or the spells' alone, which count in no strike.
                    let share = value * 0.01;
                    let condition = bonus.condition;
                    if condition & 0x8000 != 0 {
                        add.resistance_factors[kind] += share;
                    } else if condition & 0x6000 != 0x2000 {
                        add.multipliers[kind] += share;
                    }
                }
            }
            809 => add.attack_factor += value * 0.01,
            810 => add.defence_factor += value * 0.01,
            _ => {}
        }
    }
    add
}

impl ItemValues {
    /// Each kind's least and most damage of the item as a hurl deals it (`0x56ACD0`, #3372): its
    /// record's own, then its bonus slots in their order that count, their condition's low byte 0
    /// or 13 with no test of the thrower's type, and with the struck creature `at` those against
    /// its class that admit the thrower ([`HurledAt`], #3383; none without it, the tooltip's
    /// case): 801 to 804 without the condition's bit 15 add their value to both ends of their
    /// kind, 805 to 808 with its bit 14 multiply both by `(value + 100)·0.01`, each value by the
    /// thrower's attribute that its effect's byte 2 names, `attributes` the stats' words
    /// `+0x10`… ([`Combat::attributes`]).
    pub fn hurled_damage(&self, attributes: [f32; 6], at: Option<HurledAt>) -> [[f32; 2]; KINDS] {
        let a = attributes.map(whole);
        let mut damage = self.damage;
        for bonus in self.bonuses {
            let [class, _] = bonus.condition.to_le_bytes();
            if class != 0 && class != 13 && !at.is_some_and(|at| at.counts(bonus)) {
                continue;
            }
            let effect = bonus.effect & 0xFFFF;
            let Some(kind) = (match effect {
                801..=804 if bonus.condition & 0x8000 == 0 => effect.checked_sub(801),
                805..=808 if bonus.condition & 0x4000 != 0 => effect.checked_sub(805),
                _ => None,
            })
            .and_then(|kind| usize::try_from(kind).ok()) else {
                continue;
            };
            let value = bonus.value(a);
            let Some(ends) = damage.get_mut(kind) else {
                continue;
            };
            if effect <= 804 {
                ends[0] += value;
                ends[1] += value;
            } else {
                let times = (value + 100.0) * 0.01;
                ends[0] *= times;
                ends[1] *= times;
            }
        }
        damage
    }

    /// The values of an item's record, given as its `u16` words from its `+4`, as `Weapon.pak
    /// +0x84` holds a fixed item's and a hero template its items' (docs/re/items.md): each kind's
    /// least damage at `+0x1C`, its most at `+0x24`, `A` at `+0x2C`, `D` at `+0x2E` and the
    /// resistances at `+0x32`, its bonus slots ([`Bonus`]), its family (`+0x05`), its sockets
    /// (`+0x0C`), its classes, its skill, its quality and its difficulty (`+0x04` bits 24–27); a
    /// word past the end is 0. Its class and its template's scale are its type's,
    /// not its record's: none here.
    pub fn of_record(words: &[u16]) -> Self {
        let word = |offset: usize| words.get((offset - 4) / 2).copied().unwrap_or(0);
        let at = |offset: usize| f32::from(word(offset));
        let mut sockets = [0; SOCKETS];
        for (pair, offset) in sockets
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip((0x0C..).step_by(2))
        {
            *pair = word(offset).to_le_bytes();
        }
        Self {
            damage: std::array::from_fn(|kind| [at(0x1C + 2 * kind), at(0x24 + 2 * kind)]),
            resistance: std::array::from_fn(|kind| at(0x32 + 2 * kind)),
            attack: at(0x2C),
            defence: at(0x2E),
            bonuses: std::array::from_fn(|slot| Bonus {
                condition: word(0x3A + 2 * slot),
                effect: u32::from(word(0x4A + 4 * slot)) | (u32::from(word(0x4C + 4 * slot)) << 16),
                value: i16::from_le_bytes(word(0x6A + 2 * slot).to_le_bytes()),
            }),
            class: 0,
            scale: 0,
            family: u8::try_from(word(0x04) >> 8).unwrap_or(0),
            sockets,
            classes: (u32::from(word(0x04)) | (u32::from(word(0x06)) << 16))
                & (crate::equipment::CLASSES | crate::equipment::NO_CLASS),
            skill: word(0x1A).to_le_bytes(),
            quality: u8::try_from(word(0x06) & 0xF).unwrap_or(0),
            difficulty: u8::try_from((word(0x06) >> 8) & 0xF).unwrap_or(0),
        }
    }
}

/// The words of a template of the items' values (`wpmod.bin`, docs/re/items.md).
type TemplateWords = [u32; 53];

/// The templates of the items' values by the item types they serve, the first in the file's
/// order for a type (`0x42CA70`), and the types' parents (`Weapon.pak +0x24`).
#[derive(Clone, Debug, Default)]
pub struct Templates {
    by_type: HashMap<u32, TemplateWords>,
    /// The entries of the magic bonus of each type's template (`magic::bonus`).
    entries: HashMap<u32, Vec<[u32; 6]>>,
    parents: HashMap<u32, u32>,
    /// The types' families (`Weapon.pak +0x85`).
    families: HashMap<u32, u8>,
    /// The effects' records of the balance's image (`crate::drops::norms`), which hold a magic
    /// bonus's value; none without the balance.
    norms: Vec<[f32; 6]>,
    /// The types' records' words from `+4` (`Weapon.pak +0x84`), which an item that the maker
    /// leaves as it is keeps ([`Self::make_or_kept`]).
    records: HashMap<u32, Vec<u16>>,
    /// The level's factor's ends (`SpawnWeaponMin`, `SpawnWeaponMax`), which an item's own level
    /// takes ([`own_level`]).
    spawn: [f32; 2],
}

/// The constant 0.01 of the item maker and of the skills (`0x890CB0`), a single-precision float a
/// little below it.
pub(crate) const HUNDREDTH: f64 = 0.009_999_999_776_482_582;

/// A value stored as a single-precision float.
fn single(value: f64) -> f64 {
    f64::from(stored(value))
}

/// A double stored as a float, as the x87 unit stores a result: the nearest float.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the original stores the value as a float"
)]
pub(crate) fn stored(value: f64) -> f32 {
    value as f32
}

/// A per cent `value` added to a multiplier `times` as the world's x87 unit adds it, at 53 bits
/// (#589), and stored as a float (`0x566070`, `0x5796A0`): `value` times the float 0.01
/// (`0x890CB0`) plus `times` (#593).
fn raised(times: f32, value: f32) -> f32 {
    stored(f64::from(value) * HUNDREDTH + f64::from(times))
}

/// The whole part of a double, 0 below 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "an item's value, whole and positive, far below the integers' range"
)]
fn whole_f64(value: f64) -> u32 {
    value.max(0.0).floor() as u32
}

/// A word of a template read as signed.
fn signed(word: u32) -> i64 {
    i64::from(i32::from_ne_bytes(word.to_ne_bytes()))
}

/// The game's roll of a whole number between `least` and `most` ([`drops::between`]), as a float.
fn roll_between(least: i64, most: i64, rng: &mut impl Dice) -> f64 {
    f64::from(u32::try_from(drops::between(least, most, rng)).unwrap_or(0))
}

impl Templates {
    /// The templates of `modifiers` and the parents of `weapons`.
    pub fn new(modifiers: &[WeaponModifier], weapons: &[Weapon]) -> Self {
        let mut by_type = HashMap::new();
        let mut entries = HashMap::new();
        for modifier in modifiers {
            let Ok(words) = TemplateWords::try_from(modifier.words.as_slice()) else {
                continue;
            };
            let count = usize::try_from(words[5]).unwrap_or(0).min(5);
            for &item in &words[..count] {
                by_type.entry(item).or_insert(words);
                entries
                    .entry(item)
                    .or_insert_with(|| modifier.entries.clone());
            }
        }
        let parents = weapons
            .iter()
            .filter(|w| w.parent != 0)
            .map(|w| (w.id, w.parent))
            .collect();
        let families = weapons
            .iter()
            .filter_map(|w| Some((w.id, u8::try_from(w.words_84.first()? >> 8).ok()?)))
            .collect();
        let records = weapons.iter().map(|w| (w.id, w.words_84.clone())).collect();
        Self {
            by_type,
            entries,
            parents,
            families,
            norms: Vec::new(),
            records,
            spawn: [25.0, 275.0],
        }
    }

    /// The templates with the effects' records of `balance`, which the magic bonus holds its
    /// values by (#2265).
    #[must_use]
    pub fn with_balance(mut self, balance: Option<&Balance>) -> Self {
        self.norms = balance.map_or_else(Vec::new, |b| crate::drops::norms(&b.image));
        if let Some(b) = balance {
            self.spawn = [
                b.f32("SpawnWeaponMin").unwrap_or(self.spawn[0]),
                b.f32("SpawnWeaponMax").unwrap_or(self.spawn[1]),
            ];
        }
        self
    }

    /// The values of a unique's or a set piece's record `values` of the type `item` and its own
    /// level `own` raised to `level` on `difficulty` (`0x5C2210`, docs/re/items.md, "A pass:
    /// making the item"; #2268), with its new own level; none where the type itself has no
    /// template (no parent taken), which leaves the record as it stands.
    /// The level is held at its own at least; its damage, resistances, `A` and `D` are each
    /// rescaled by `r = (S·f·0.01)/V₀`, the template's budget at the level (its scale `S`,
    /// `f = 25 + 2.5·level`) over the record's own sum `V₀` (half the damage's ends and the
    /// resistances; 1 where it is 0), `⌊v·r + 0.5⌋`; what the new sum falls short of the budget by
    /// goes, rounded, to the first kind's most that has any, else to the first resistance; its
    /// own level is then worked out anew ([`own_level`]). A bonus of no effect, of an attribute's
    /// scaling or of a record's third float below `10⁻⁵` takes `⌊v·d + 0.5⌋` by the difficulty's
    /// `d` (1.0, 1.33, 1.66, 2.0, 2.33); another, by its record's third and fifth floats `f₃`
    /// and `f₅`, `min((ℓ₁ + 9)·f₃, (ℓ₁ + 9)·k·f₅)·d` of its steps `k = ⌊v/((ℓ₀ + 9)·f₅) + 0.5⌋`,
    /// at least 1, truncated, where that is more.
    pub fn raise(
        &self,
        item: u32,
        values: &ItemValues,
        (own, level, difficulty): (u32, u32, Difficulty),
    ) -> Option<(ItemValues, u32)> {
        let words = self.by_type.get(&item)?;
        let mut values = *values;
        let level = level.max(own);
        let scale = f64::from(words[6]);
        let sum = |values: &ItemValues| {
            let ends: f64 = values
                .damage
                .iter()
                .map(|[least, most]| f64::from(*least) + f64::from(*most))
                .sum();
            let resistances: f64 = values.resistance.iter().copied().map(f64::from).sum();
            (0.5 * ends, resistances)
        };
        let (half, resistances) = sum(&values);
        let before = half + resistances;
        let f = single(25.0 + 250.0 * f64::from(level) * HUNDREDTH);
        let budget = scale * f * HUNDREDTH;
        let r = if before > f64::from(2f32.powi(-23)) {
            budget / before
        } else {
            1.0
        };
        let rescaled = |v: f32| to_f32(whole_f64((f64::from(v) * r + 0.5).max(0.0)));
        for ends in &mut values.damage {
            *ends = ends.map(rescaled);
        }
        values.resistance = values.resistance.map(rescaled);
        values.attack = rescaled(values.attack);
        values.defence = rescaled(values.defence);
        let target = single(budget);
        let (half, resistances) = sum(&values);
        if half + resistances + 0.5 < target {
            let rest = to_f32(whole_f64(target - (half + resistances) + 0.5));
            if half != 0.0 {
                if let Some(ends) = values.damage.iter_mut().find(|ends| ends[1] != 0.0) {
                    ends[1] += rest;
                }
            } else if let Some(resistance) = values.resistance.iter_mut().find(|r| **r != 0.0) {
                *resistance += rest;
            }
        }
        values.scale = words[6];
        let raised = own_level(&values, self.spawn).max(1);
        let d = f64::from(match difficulty {
            Difficulty::Bronze => 1.0_f32,
            Difficulty::Silver => 1.33,
            Difficulty::Gold => 1.66,
            Difficulty::Platinum => 2.0,
            Difficulty::Niobium => 2.33,
        });
        let inverse = single(1.0 / d);
        for bonus in &mut values.bonuses {
            let v = f64::from(bonus.value);
            let record = crate::drops::norm(&self.norms, bonus.effect & 0xFFFF);
            let (f3, f5) = record.map_or((0.0, 0.0), |record| (record[2], record[4]));
            if bonus.effect & 0xFFFF == 0 || bonus.effect & 0xFF_0000 != 0 || f3 < 1e-5 {
                bonus.value = short((v * d + 0.5).trunc());
            } else {
                let steps = (v / ((f64::from(own) + 9.0) * f64::from(f5)) + 0.5).trunc();
                let span = f64::from(raised) + 9.0;
                let by_cap = single(span) * f64::from(f3);
                let by_steps = single(span * steps) * f64::from(f5);
                let x = by_cap.min(by_steps) / inverse;
                let new = whole_f64(x.max(1.0));
                let old = u32::from(u16::from_le_bytes(bonus.value.to_le_bytes()));
                if new > old {
                    bonus.value = short(f64::from(new));
                }
            }
        }
        Some((values, raised))
    }

    /// The effects' records of the balance's image, which the quality pass weighs the bonuses by.
    pub(crate) fn norms(&self) -> &[[f32; 6]] {
        &self.norms
    }

    /// The words 38 to 40 of the template of an item of type `item`, read as signed
    /// (docs/re/items.md, "The template"): a byte of the item's flags, 29 for "make nothing" and
    /// −1 for a type that the drops never make; the item's least level; and the least quality a
    /// drop takes the type at. The template is the maker's, by the chain of parents, which on
    /// file finds the same as the drops' own lookup `0x42CA70` (one parent) for every type they
    /// choose from (#414).
    pub fn limits(&self, item: u32) -> Option<[i64; 3]> {
        self.of(item)
            .map(|words| [38, 39, 40].map(|i| signed(words[i])))
    }

    /// The type that the item maker's namer takes for an item of type `item` (`0x5C3130`): its
    /// parent's while the type lies within 2000–2999 or 6500–7999, at most six times; `None`
    /// where a type of the chain has no parent.
    pub fn root(&self, item: u32) -> Option<u32> {
        let mut item = item;
        for _ in 0..6 {
            if !matches!(item, 2000..=2999 | 6500..=7999) {
                break;
            }
            item = *self.parents.get(&item)?;
        }
        Some(item)
    }

    /// The word 38 of the template of type `item` itself (`0x42CA70`), read as signed: the byte
    /// of the made item's flags, which names its family, and its class for the namer.
    pub fn word_38(&self, item: u32) -> Option<i64> {
        self.by_type.get(&item).map(|words| signed(words[38]))
    }

    /// The word 40 of the template of type `item` itself (`0x42CA70`), read as signed: the
    /// quality of its family's items, 15 a unique's.
    pub fn word_40(&self, item: u32) -> Option<i64> {
        self.by_type.get(&item).map(|words| signed(words[40]))
    }

    /// The low byte of the word 38 of the template that the item maker takes for an item of type
    /// `item` (through its parents, as [`Self::make`]), the key of its family's list of sockets
    /// (`0x440470`); none without a template.
    pub fn made_family(&self, item: u32) -> Option<u8> {
        self.of(item).map(|words| words[38].to_le_bytes()[0])
    }

    /// The words 38 to 40 of the template that the drops' lookup `0x42CA70` finds for an item of
    /// type `item` (#596): its parent's, once, for a type within 2001–2998 or 6501–7998, none
    /// where that parent lies within 2000–2999 or 6500–7999 itself, else its own.
    pub fn looked_up(&self, item: u32) -> Option<[i64; 3]> {
        let item = if matches!(item, 2001..=2998 | 6501..=7998) {
            match self.parents.get(&item) {
                Some(2000..=2999 | 6500..=7999) => return None,
                Some(&parent) => parent,
                None => item,
            }
        } else {
            item
        };
        self.by_type
            .get(&item)
            .map(|words| [38, 39, 40].map(|i| signed(words[i])))
    }

    /// The scale of the template of an item of type `item` (its word 6), 0 without one: the
    /// level's estimate takes it ([`item_level`], `0x5D3AB0`).
    pub fn scale(&self, item: u32) -> u32 {
        self.of(item).map_or(0, |words| words[6])
    }

    /// The own level of the type `item` of the record's words `words` (`Weapon.pak +0x84`), of
    /// its values at its template's scale ([`own_level`]), as the client works it out for every
    /// type as it loads them (`0x5D3AB0` at `0x425AEB`, docs/re/items.md, "The level an item
    /// asks").
    pub fn loaded_level(&self, item: u32, words: &[u16]) -> u32 {
        let values = ItemValues {
            scale: self.scale(item),
            ..ItemValues::of_record(words)
        };
        own_level(&values, self.spawn)
    }

    /// The template of an item of type `item`, its parent's while the type lies within 2000–2999
    /// or 6500–7999, at most six times (`0x5D5080`).
    fn of(&self, item: u32) -> Option<&TemplateWords> {
        self.by_type.get(&self.resolved(item))
    }

    /// The type whose template an item of type `item` takes ([`Self::of`]).
    fn resolved(&self, item: u32) -> u32 {
        let mut item = item;
        for _ in 0..6 {
            if !matches!(item, 2000..=2999 | 6500..=7999) {
                break;
            }
            match self.parents.get(&item) {
                Some(&parent) => item = parent,
                None => break,
            }
        }
        item
    }

    /// The values of an item of type `item` made at `level` on `difficulty` (`0x5D5080`,
    /// docs/re/items.md), none without a template or for its word 38 of 29: the level's factor
    /// `f = 25 + 2.5·level`; the damage's budget `p = max(S·f/100 + 0.5, 1)` by the scale `S`,
    /// its kinds rolled by their chances, the elements' shares moved by the difficulty's term
    /// ([`Difficulty::term`]), normalised to `p` and split by the spread `w` into a least and a
    /// most; the resistances likewise, unsplit and without the term; `A` and `D` by their
    /// chances times `f`; then its three triples ([`triples`], #2266) and its magic bonus in its
    /// first slot (`magic::bonus`, #2265), its class byte for an item of every class: its
    /// record's class bits that the maker keeps, `kept` (0 for a weapon, a shield or a ring,
    /// [`crate::drops::Catalogue::kept_classes`]), with the triples'; and the difficulty plus one
    /// ([`ItemValues::difficulty`]).
    pub fn make<D: Dice>(
        &self,
        item: u32,
        level: u32,
        (difficulty, kept): (Difficulty, u32),
        rng: &mut D,
    ) -> Option<ItemValues> {
        let words = self.of(item)?;
        if words[38] == 29 {
            return None;
        }
        let w = |i: usize| signed(words[i]);
        let whole_level = level.min(270);
        let level = f64::from(whole_level);
        let f = single(25.0 + 250.0 * level * HUNDREDTH);
        let p = single((f64::from(words[6]) * f * HUNDREDTH + 0.5).max(1.0));
        let chance = |i: usize, rng: &mut D| i64::from(rng.below(100)) < w(i);
        // A triple's least and most, the most above the least.
        let rolled = |i: usize, rng: &mut D| {
            let (least, most) = (w(i + 1), w(i + 2));
            roll_between(least, most.max(least + 1), rng)
        };
        let mut values = ItemValues {
            scale: words[6],
            family: self.families.get(&item).copied().unwrap_or(0),
            difficulty: u8::try_from(difficulty.index() + 1).unwrap_or(0),
            ..ItemValues::default()
        };
        // The damage: fire, then magic and poison (unless both others) moved by the difficulty's
        // term `d`, each element adding `⌊a·d⌋` to a sum `s`, then physical less `s`.
        let d = f64::from(difficulty.term());
        if [8, 11, 14, 17].iter().any(|&i| w(i) > 0) {
            let mut a = [0_u32; KINDS];
            let mut s = 0_u32;
            for (kind, i) in [(1, 11), (2, 14), (3, 17)] {
                if kind == 3 && a[1] > 0 && a[2] > 0 {
                    continue;
                }
                if chance(i, rng) {
                    let moved = if kind == 1 { 1.0 } else { 1.0 + d };
                    a[kind] = whole_f64((moved * rolled(i, rng) * p * HUNDREDTH).max(1.0));
                    s += whole_f64(f64::from(a[kind]) * d);
                }
            }
            if chance(8, rng) {
                a[0] = if a[1..].iter().all(|&v| v == 0) {
                    whole_f64(p)
                } else {
                    whole_f64((rolled(8, rng) * p * HUNDREDTH - f64::from(s)).max(0.0))
                };
            }
            let n = normalised(a, p);
            let q = (f64::from(words[7]) * HUNDREDTH).min(100.0);
            for (ends, &n) in values.damage.iter_mut().zip(&n) {
                if n > 0 {
                    let n = f64::from(n);
                    *ends = [
                        to_f32(whole_f64((n - n * q).max(1.0))),
                        to_f32(whole_f64((q + 1.0) * n)),
                    ];
                }
            }
        }
        // The resistances: 1, 2, 3 (unless both others), then 0.
        if [20, 23, 26, 29].iter().any(|&i| w(i) > 0) {
            let mut a = [0_u32; KINDS];
            for (kind, i) in [(1, 23), (2, 26), (3, 29)] {
                if kind == 3 && a[1] > 0 && a[2] > 0 {
                    continue;
                }
                if chance(i, rng) {
                    a[kind] = whole_f64((rolled(i, rng) * p * HUNDREDTH).max(1.0));
                }
            }
            if chance(20, rng) {
                a[0] = if a[1..].iter().all(|&v| v == 0) {
                    whole_f64(p)
                } else {
                    whole_f64(rolled(20, rng) * p * HUNDREDTH)
                };
            }
            values.resistance = normalised(a, p).map(to_f32);
        }
        for (value, i) in [(&mut values.attack, 32), (&mut values.defence, 35)] {
            if chance(i, rng) {
                let (least, most) = (w(i + 1), w(i + 2));
                *value = to_f32(whole_f64(roll_between(least, most, rng) * f * HUNDREDTH));
            }
        }
        (values.classes, values.skill) = triples(words, whole_level, rng);
        let every =
            (kept | values.classes) & crate::equipment::CLASSES == crate::equipment::CLASSES;
        if let Some(entries) = self.entries.get(&self.resolved(item)) {
            values.bonuses[0] =
                magic::bonus(entries, &self.norms, (whole_level, difficulty, every), rng)
                    .unwrap_or_default();
        }
        Some(values)
    }

    /// The values of an item of type `item` made at `level` on `difficulty` ([`Self::make`]), or
    /// its own record's where the maker leaves the record as it is, of no template or of its
    /// word 38 of 29 (`0x5D5080`'s second step, [`ItemValues::of_record`]; docs/re/items.md,
    /// "The item maker `0x5D5080`"), as a creature's items are made (docs/re/spawning.md,
    /// "`MakeGroup`"); none for a type of no record.
    pub fn make_or_kept<D: Dice>(
        &self,
        item: u32,
        level: u32,
        (difficulty, kept): (Difficulty, u32),
        rng: &mut D,
    ) -> Option<ItemValues> {
        self.make(item, level, (difficulty, kept), rng).or_else(|| {
            self.records
                .get(&item)
                .map(|words| ItemValues::of_record(words))
        })
    }
}

/// The class bits of the triples' ids 10 to 17 (`0x5D5500`'s cases): the Gladiator's, the
/// Seraphim's, the Wood Elf's, the Dark Elf's, the Mage's, the Vampiress's, the Dwarf's and the
/// Daemon's.
const TRIPLE_CLASSES: [u32; 8] = [0x2, 0x1, 0x10, 0x8, 0x4, 0x20, 0x40_0000, 0x80_0000];

/// The three triples of a template's words 41 to 52 at `level` (`0x5D5080`, #2266): each of a
/// chance below 101 (its words `41 + 3i`) and an id not 0 (`50 + i`) holds by a roll
/// `rand() % 100` below its chance, drawn only then, its value the level over its divisor
/// (`42 + 3i`, 5 where 0), truncated; an id of 10 to 17 gives the item a class's bit
/// ([`TRIPLE_CLASSES`]), one above 100 the skill `id − 100` that wearing it needs at that value
/// (`+0x1A`, `+0x1B`). The class bits and the skill.
fn triples<D: Dice>(words: &TemplateWords, level: u32, rng: &mut D) -> (u32, [u8; 2]) {
    let mut classes = 0;
    let mut skill = [0; 2];
    for i in 0..3 {
        let (chance, divisor, id) = (words[41 + 3 * i], words[42 + 3 * i], words[50 + i]);
        if chance >= 101 || id == 0 || rng.below(100) >= chance {
            continue;
        }
        let value = u8::try_from(level / if divisor == 0 { 5 } else { divisor }).unwrap_or(u8::MAX);
        match id {
            10..=17 => {
                classes |= usize::try_from(id - 10)
                    .ok()
                    .and_then(|k| TRIPLE_CLASSES.get(k))
                    .copied()
                    .unwrap_or(0);
            }
            101.. => skill = [u8::try_from(id - 100).unwrap_or(u8::MAX), value],
            _ => {}
        }
    }
    (classes, skill)
}

/// The raw values `a` normalised to the budget `p` (`0x5D0280`): each `⌊a·p/T⌋` of their total
/// `T`, the physical `⌊p⌋` when the total is 0, the remainder `⌊p − Σ + 0.5⌋` to the first that
/// has any.
fn normalised(mut a: [u32; KINDS], p: f64) -> [u32; KINDS] {
    if a.iter().all(|&v| v == 0) {
        a[0] = whole_f64(p);
    }
    let total = f64::from(a.iter().sum::<u32>());
    if total <= 0.0 {
        return a;
    }
    let mut n = a.map(|v| whole_f64(f64::from(v) * p / total));
    let rest = whole_f64(p - f64::from(n.iter().sum::<u32>()) + 0.5);
    if let Some(first) = n.iter_mut().find(|v| **v > 0) {
        *first += rest;
    }
    n
}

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
fn npc_slots(level: u32) -> usize {
    match level {
        0..3 => 0,
        3..=6 => 1,
        7..=20 => 2,
        21..=35 => 3,
        _ => 8,
    }
}

/// A hero's skills: its first two slots and those it learnt, each at its base level.
fn hero_slots(base: &Base) -> Vec<(u8, u32)> {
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
pub fn skill_bonuses(base: &Base, level: u32, holds: &Holds) -> [u8; 8] {
    let items = &holds.items;
    let attributes = base.attributes.map(u32::from);
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(attributes[i], level) + u32::from(base.extras[i]));
    let mut sums = [0_i64; 8];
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
fn whole_signed(value: f32) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a bonus's value, far within the integers' range"
    )]
    let whole = value.trunc() as i32;
    whole
}

/// [`skills`] of a hero who holds and wears what `holds` holds, each skill at its base level and
/// its items' and sets' bonus ([`skill_bonuses`]), as the skills' parts of the recomputation and
/// the statistics window take them (`0x566070`, `0x582450`), at most 255.
pub fn hero_skills(base: &Base, level: u32, holds: &Holds) -> Vec<(u8, u32)> {
    skills_held(base, level, true, holds)
}

/// [`skills`] of a creature of `base` at level `level`, a hero or not (`hero`), that holds and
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
fn per_cent([off, steps, most]: [f32; 3], level: u32) -> f64 {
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
struct Curves {
    damage: [f32; 3],
    magic: [f32; 3],
    attack: [f32; 3],
    defence: [f32; 3],
    regeneration: [f32; 3],
    health: [f32; 3],
    parry: [f32; 3],
    parry_shield: [f32; 3],
    resistances: [[f32; 3]; KINDS],
    pace: [f32; 3],
    /// Each weapon skill's of `A`'s multiplier and of the attack speed (`…AW`, `…SP`),
    /// [`WEAPON_SKILLS`] in turn; the ranged combat's (7) set 48 takes too (#1727).
    weapons: [[[f32; 3]; 2]; 7],
    /// The skill 26's (`BA…`, at `0xAD45D8` to `0xAD45E0`), which the Dark Elf's traps take
    /// (#3135; **hypothesis**: the traps' lore).
    traps: [f32; 3],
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
const WEAPON_KEYS: [&str; 7] = ["STK", "SK", "AK", "BK", "FEK", "KK", "FK"];

/// The skill of ranged combat, whose curves set 48 takes ([`ranged_curves`]).
const RANGED_COMBAT: u8 = 7;

impl Curves {
    /// The weapon skill `skill`'s curves of `A`'s multiplier and of the attack speed, if it is
    /// one of [`WEAPON_SKILLS`].
    fn weapon(&self, skill: u8) -> Option<[[f32; 3]; 2]> {
        let at = WEAPON_SKILLS.iter().position(|&of| of == skill)?;
        self.weapons.get(at).copied()
    }

    /// The triples of `balance`, the original's where it lacks them.
    fn of(balance: &Balance) -> Self {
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
const EFFECT_TRIPLES: [([&str; 3], [f32; 3]); 39] = [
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
struct EffectCurves {
    triples: Vec<[f32; 3]>,
    riding: [f32; 3],
    horse_time: f32,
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
    fn of(balance: &Balance) -> Self {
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
    fn triple(&self, first: &str) -> [f32; 3] {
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
                // factor, where the original prints that factor as a per cent, 1.27 % for 127 %
                // (docs/decisions/interface.md, "Smithing's cost as a share of the price").
                EffectLine::Colon(
                    text("UI_TOOLTIP_SCHMIEDEN_COST"),
                    format!("{:5.2}%", 100.0 * crate::smith::dwarf_price_factor(level)),
                ),
            ]
        }
        _ => Vec::new(),
    }
}

/// A float truncated toward zero, as the client's `__ftol` stores a skill's per cent.
fn ftol(value: f32) -> i64 {
    truncated(f64::from(value))
}

/// A small whole number as a float.
fn to_f32_i64(value: i64) -> f32 {
    i16::try_from(value).map_or(0.0, f32::from)
}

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
    /// `A`'s multiplier and `D`'s (the stats' floats `+0xE6`, `+0xEA`), by which [`Self::attack`]
    /// and [`Self::defence`] were multiplied, which a strike's slots against a class raise
    /// ([`AgainstClass`], #3417).
    pub attack_factor: f32,
    pub defence_factor: f32,
}

impl Combat {
    /// These values as the attacker's record against its struck one takes the slots `add` of its
    /// items against that one's class ([`against_class`], `0x56B965`, #3417) and the purple
    /// potions' part ([`AgainstClass::with_potions`], #3483): each kind's ends raised before its
    /// damage multipliers and by its raised multipliers, `A` by its raised multiplier, truncated
    /// as the record truncates it; none raised below 0.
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
        if self.attack_factor > 0.0 {
            let own = f64::from(self.attack) / f64::from(self.attack_factor);
            let times = f64::from((self.attack_factor + add.attack_factor).max(0.0));
            self.attack = to_f32(whole_f64(own * times));
        }
        self
    }

    /// These values as the struck one's record against its attacker takes the slots `add` of its
    /// items against that one's class ([`against_class`], `0x56B6CC`, #3417) and the purple
    /// potions' part ([`AgainstClass::with_potions`], #3483): each kind's resistance raised
    /// before its factor and by its raised factor, `D` by its raised multiplier, truncated; none
    /// raised below 0.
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
        if self.defence_factor > 0.0 {
            let own = f64::from(self.defence) / f64::from(self.defence_factor);
            let times = f64::from((self.defence_factor + add.defence_factor).max(0.0));
            self.defence = to_f32(whole_f64(own * times));
        }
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
}

/// The effect whose value is an NPC's time's factor (`0x537160`, its float `+0x2C9`), which the
/// remover sets back to 1.0 (`0x586D80`).
pub const TIME: u32 = 15;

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
/// 5th's (the Wood Elf's), 120. A horse's comes from a table by its saddle (`0x4462B0`), not
/// from here: [`crate::horses::Row::pace`] is the pace of its class's row of the horse data; and
/// the hostile creatures' on the difficulties 3 and 4 are 160 and 190 ([`Hardened`]).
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
fn turn_damage(damage: &mut [[f32; 2]; KINDS], turns: &Effect) {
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
        f64::from(rules.daemon_damage) * f64::from(0.01_f32) * f64::from(effect.whole),
    ))
}

pub(crate) mod magic;
pub mod rare;
pub mod split;

/// The effects' ids that the recomputation follows (`0x5796A0`, its loop over the list after the
/// items and the record's bonuses, before the skills).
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
}

/// The seconds that each pass of the stats' update leaves an effect [`effects::KNOCKOUT`]
/// (`0x562E84`–`0x562EE9`).
const KNOCKOUT_PASS_SECONDS: f32 = 0.005;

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
const KNOCKOUT_GLOWS_EVERY: i32 = 10;

/// Whether the pass that left an effect [`effects::KNOCKOUT`] so makes the poison's glow at its
/// bearer, the one pass that ends it included (`0x562EE9`–`0x562F0B`; docs/re/fight.md, "The
/// effect 31's glow"): its whole value a multiple of [`KNOCKOUT_GLOWS_EVERY`], 0 among them.
pub fn knockout_glows(effect: &Effect) -> bool {
    effect.whole % KNOCKOUT_GLOWS_EVERY == 0
}

/// The least and the most whole value of a struck one's effect [`effects::KNOCKOUT`] that
/// [`knockout_value`] takes (`0x56C3F4`–`0x56C611`).
const KNOCKOUT_VALUES: std::ops::RangeInclusive<i32> = 1..=120;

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
fn knockout_share(value: u32, rng: &mut impl Dice) -> f64 {
    let per_cent = drops::between(i64::from(value / 2), 2 * i64::from(value), rng);
    f64::from(i32::try_from(per_cent).unwrap_or(i32::MAX)) * HUNDREDTH
}

/// The least multiplier of `D` that the effect 2 leaves (the float `0x3C23D70A`).
const LEAST_DEFENCE_TIMES: f32 = 0.01;

/// A whole number of the stats (the speeds `+0x3C`, `+0x40`, the regeneration value `+0x138`)
/// times `by`, as the x87 unit multiplies them, truncated as `_ftol` does (`0x5796A0`, the effects
/// 12, 28 and 52).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a speed or a regeneration value, far below the integers' range"
)]
fn quickened(whole: f32, by: f64) -> f32 {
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

/// [`combat`] with the creature's effects `effects` (#651), which the recomputation adds after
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
    let mut speed_bonus = 0.0;
    let (start_speed, mut pace) = base
        .hardened
        .speeds()
        .unwrap_or((attack_speed(base.id), pace(base.id)));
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
                811 => speed_bonus += value,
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
    speed_bonus += sets.attack_speed;
    attack_times += sets.attack_times;
    defence_times += sets.defence_times;
    if let Some(times) = sets.pace_times {
        pace = (pace * times).trunc();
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
                for kind in 0..KINDS {
                    damage[kind] = [(a[0] / 2.0).trunc(), a[0]];
                    resistance[kind] = a[1];
                }
            }
            Special::StrengthPart(per_cent) => {
                let part = (a[0] * per_cent / 100.0).trunc();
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
                let (share, speed) = ranged_curves(rules, level);
                attack_times += share;
                speed_bonus += speed;
            }
            Special::RangedCurves => {}
        }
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
    let mut speed = start_speed + speed_bonus;
    let mut cast = cast_speed(base.id);
    let mut speeds_changed = false;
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
                speed = quickened(speed.trunc(), f64::from(effect.value));
                pace = quickened(pace, f64::from(effect.value));
                if effect.id == effects::SPEEDS {
                    cast = quickened(cast, f64::from(effect.value));
                }
                speeds_changed = true;
            }
            effects::SLOWS => {
                let whole = effect.whole as f32;
                speed = speed.trunc() - whole;
                pace -= whole;
                cast -= whole;
                speeds_changed = true;
            }
            effects::SHIELDS if effect.value > f32::EPSILON => {
                defence_times = stored(100.0 / f64::from(effect.value) * f64::from(defence_times));
            }
            effects::KEPT if effect.art == crate::set_bonuses::KEPT_ART => {
                attack_times += effect.value;
                defence_times += effect.value;
            }
            effects::FIRE => {
                let whole = effect.whole as f32;
                damage[1][0] += whole;
                damage[1][1] += whole;
            }
            _ => {}
        }
    }
    if !speeds_changed {
        speed = start_speed + speed_bonus;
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
        .filter(|(_, item)| matches!(item.class, 5 | 27))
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
        .filter(|(_, item)| (1..1000).contains(&item.scale))
        .filter_map(|(index, item)| {
            let q = shortfall(level_of(index, item), v, skill_level(11))?;
            Some(stored(
                1.0 - (1.0 - q) * f64::from(item.scale) * PACE_PER_CENT,
            ))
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
        attack_factor: attack_times,
        defence_factor: defence_times,
    }
}

/// The most of a creature's stored speeds, the attack speed, the casts' rate and the pace, and
/// the most with the set's flag [`crate::set_bonuses::FASTER`] (`0x57D14E`–`0x57D1AD`).
pub const SPEED_MOST: f32 = 220.0;
pub const SPEED_MOST_FASTER: f32 = 260.0;
/// The least of a creature's three speeds, and the Wood Elf's, the type 5's (`0x57D1B1`–`0x57D1DF`,
/// `0x57D299`–`0x57D2B6`).
pub const SPEED_LEAST: f32 = 100.0;
pub const SPEED_LEAST_WOOD_ELF: f32 = 80.0;

/// A creature of type `id`'s stored speed `value` held within its bounds at the end of the
/// recomputation (`0x57D148`–`0x57D2B6`; docs/re/fight.md, "The speeds' bounds"): above
/// [`SPEED_MOST`] it becomes that, or with the set's flag (`faster`) above [`SPEED_MOST_FASTER`]
/// that, a `pace` above [`SPEED_MOST`] becoming [`SPEED_MOST_FASTER`] with the flag; then at
/// least [`SPEED_LEAST_WOOD_ELF`] for the type 5 and [`SPEED_LEAST`] for any other. A horse's
/// pace, held at 380 or 420 by the original, comes from its row (`crate::horses::Row::pace`).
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
const PACE_PER_CENT: f64 = 0.01;

/// The factor of an item's level `required` short of its holder's level `level` and its skill's
/// level `skill` (`0x57C6BB`, `0x579FBF`): `((s + v + 9)/(R + 9))²` on the x87 unit, none where
/// `R` is 0 or within `v + s`.
fn shortfall(required: u32, level: u32, skill: u32) -> Option<f64> {
    let has = level + skill;
    (required != 0 && required > has).then(|| {
        let ratio = (f64::from(has) + 9.0) / (f64::from(required) + 9.0);
        ratio.powf(2.0)
    })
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
fn short(x: f64) -> i16 {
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
/// for one of 21, 23 and 24, 7 for a ranged one ([`RANGED_KINDS`]), else none (0). A single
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
            .any(|(_, kind)| RANGED_KINDS.contains(kind)) =>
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
fn attribute_of(effect: u32) -> Option<usize> {
    let at = usize::try_from((effect & 0xFFFF).checked_sub(815)?).ok()?;
    [0, 2, 1, 3, 4, 5].get(at).copied()
}

/// The speeds that the arts of a creature of `base` at level `level` regenerate at, holding
/// `holds` (`0x5796A0`, [`arts::Speeds::of`]): its items' bonuses 813 and 814 (`0x32D`,
/// `0x32E`) and its attributes `MagicRegen` (4) and `PhysicalRegen` (3), grown by its level and
/// raised by its items' (as [`combat`]'s, held at 0 and above); without the effect `0xB`
/// ([`arts_speeds_with`]).
pub fn arts_speeds(base: &Base, level: u32, holds: &Holds) -> arts::Speeds {
    arts_speeds_with(base, level, holds, &[])
}

/// [`arts_speeds`] with the creature's effects `effects` (#651): each effect 11 adds its value to
/// both speeds before the attributes' factors.
pub fn arts_speeds_with(
    base: &Base,
    level: u32,
    holds: &Holds,
    effects: &[Effect],
) -> arts::Speeds {
    let (bonuses, a) = regeneration_values(base, level, holds);
    let effect = effects
        .iter()
        .filter(|e| e.id == effects::ARTS_SPEED)
        .map(|e| e.value)
        .sum();
    arts::Speeds::of(bonuses, effect, a[4], a[3], base.id)
}

/// The attributes `MagicRegen` (4) and `PhysicalRegen` (3) of a creature of `base` at level
/// `level` holding `holds`, as [`arts_speeds`] takes them: what a combo's speed is made of
/// (`combos::Combo::speed_of`).
pub fn regenerations(base: &Base, level: u32, holds: &Holds) -> (f32, f32) {
    let (_, a) = regeneration_values(base, level, holds);
    (a[4], a[3])
}

/// The items' bonuses 813 and 814, each a hundredth of its value, and the six attributes grown
/// by the level and raised by the items', held at 0 and above.
fn regeneration_values(base: &Base, level: u32, holds: &Holds) -> ([f32; 2], [f32; 6]) {
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(base.attribute(i), level) + u32::from(base.extras[i]));
    // The sets' spells' regeneration speed, added with the items' 813 (`0x571710`).
    let mut bonuses = [holds.sets.arts_speed, 0.0_f32];
    let mut attribute_bonuses = holds.sets.attributes;
    for item in &holds.items {
        for bonus in item.bonuses.iter().filter(|bonus| bonus.holds(base.id)) {
            let value = bonus.value(grown);
            match bonus.effect & 0xFFFF {
                813 => bonuses[0] += value * 0.01,
                814 => bonuses[1] += value * 0.01,
                effect if let Some(attribute) = attribute_of(effect) => {
                    attribute_bonuses[attribute] += value.trunc();
                }
                _ => {}
            }
        }
    }
    let a = std::array::from_fn(|i| (to_f32(grown[i]) + attribute_bonuses[i]).max(0.0));
    (bonuses, a)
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
fn ratio(x: f32, y: f32) -> f32 {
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
fn roll_damage(damage: &[[f32; 2]; KINDS], factor: f32, rng: &mut impl Dice) -> [f32; KINDS] {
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
fn comment_kind(landed: &Landed, total: u32, beats: [fn(f32, f32) -> bool; 2]) -> Option<u8> {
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
const HALVED_WORDS: f32 = 50.0;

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
const POISON: usize = 3;
/// The fire's place among the kinds of damage.
const FIRE_KIND: usize = 1;

/// A strike's damage once it lands: each kind's rolled and let through by its resistance, less
/// the damping, summed, and what the sum takes off the health ([`taken`]).
fn damage(attacker: &Combat, defender: &Combat, blow: Blow, rng: &mut impl Dice) -> Landed {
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
const POISON_SURE_ABOVE: f32 = 99.0;
const POISON_ROLL: u32 = 100;
const POISON_WHOLE: f64 = 5.0;
const POISON_VALUE_SHARE: f32 = 0.1;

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
/// Daemon's breath's fires spare (`0x26`, `0x5539D0`; docs/re/arts.md, "The Daemon's", #3438).
pub const SPARED_BY_FIRE: u32 = 38;
/// The most seconds of the effect 38 (`0x56E0B1`–`0x56E158`).
const SPARED_MOST: f32 = 20.0;

/// The seconds of the effect 38 that a strike which landed gives its defender from an attacker
/// that marks for the fires (`crate::set_bonuses::Stats::marks_for_fire`; `0x56E0A4`, the hits
/// of the kinds 17 and 18 the caller's to leave out): where the fire's damage as rolled `f` passes
/// the defender's fire resistance `r`, `f/r` seconds, at most 20 (**estimate**: the seen effects
/// lasted 3.7 to 4.3 s of a fire of 26 to 31 against 7.09, and 1.84 s of a burn's 13; the code's
/// share not read further), 20 against a resistance of 0; none where `f` does not pass `r`.
pub fn spared_by_fire(landed: &Landed) -> Option<f32> {
    let (fire, resistance) = (landed.rolled[FIRE_KIND], landed.resistance[FIRE_KIND]);
    if fire <= resistance {
        return None;
    }
    // A resistance of 0 or below makes the share infinite, held at the most.
    Some((fire / resistance.max(0.0)).min(SPARED_MOST))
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
const POISON_GATHERS: u32 = 100;
const POISON_TICK_ABOVE: f64 = 99.0;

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
fn taken(sum: f32, blow: Blow, rng: &mut impl Dice) -> (u32, u32, bool) {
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
const ITEMS_WOUND_SECONDS: f32 = 10.0;

/// The bound of a set's roll of the open wounds of the factor `c` on the difficulty's factor `d`
/// (`0x5351D1`): `⌊c·d⌋`, the product on the x87 unit truncated.
fn wound_bound(c: f32, d: f32) -> u32 {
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
const FILLS_MOST: u32 = 300;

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
fn averaged(n: u32, dice: &mut impl Dice) -> u32 {
    let first = dice.below(n);
    (first + dice.below(n)) / 2
}

/// The level that a fill's creature of type `creature`, a horse or not, takes from its run's,
/// `level` ([`fill_level`]; `0x47E7C0`): one or two more on a dungeon's sector, `dungeon`, by a
/// roll of its own (`rand() % 2`, #570), then as the level's setter holds it as the creature
/// maker sets it ([`held_level`]), at most the highest of its sector's levels, `values`. A boss's
/// or a champion's is its rank's instead ([`Rank::level`]), which rolls nothing here.
pub fn filled_level(
    level: u32,
    dungeon: bool,
    values: &SpawnValues,
    (creature, horse): (u32, bool),
    rules: &Rules,
    dice: &mut impl Dice,
) -> u32 {
    let level = if dungeon {
        level + 1 + dice.below(2)
    } else {
        level
    };
    held_level(level, Some(values), creature, horse, rules)
}

/// What raises the level of a creature that `CreateNPC` makes once its sector's levels hold it
/// (`0x482510`, at `0x484714`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raise {
    /// A horse (`Creature.pak` class 4, `0x4266F0`): by an eighth of the level of the hero's
    /// skill 22 (`0x582450`; **hypothesis**: riding).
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
const AT_MOST_300: u32 = 701;

/// The highest level the level's setter leaves a horse (`0x56550C`).
const HORSES_MOST: u32 = 250;

/// The level that the level's setter (`0x564D60`, docs/re/spawning.md, "The level's setter")
/// leaves a creature of type `creature`, a horse or not, set to `level` without its scaling, as
/// `CreateNPC` and the creature maker set it (`0x48475B`, `0x549500`), and with it on bronze,
/// where the scaling keeps it: a horse's at most 250 (`0x4266F0`); any other's at most the
/// highest level of its sector, `values`, plus the difficulty's `LevelKap` (0 on bronze), or
/// that addition alone where the sector has no highest, 300 for the type 701: 0 on bronze in a
/// sector without levels, as the original leaves it (#2870). A boss's or a champion's hold, raised
/// by `LevelUpBoss` or `LevelUpChamp` and
/// none for a big type, is [`Rank::level`]'s: the setter holds a creature before it is ranked.
pub fn held_level(
    level: u32,
    values: Option<&SpawnValues>,
    creature: u32,
    horse: bool,
    rules: &Rules,
) -> u32 {
    if horse {
        return level.min(HORSES_MOST);
    }
    level.min(most_level(values, creature, rules))
}

/// The highest level that the level's setter leaves a creature of type `creature` that is no
/// horse, of a sector of `values`, before its rank's raise ([`held_level`]).
fn most_level(values: Option<&SpawnValues>, creature: u32, rules: &Rules) -> u32 {
    if creature == AT_MOST_300 {
        300
    } else {
        values.map_or(0, |values| values.highest) + rules.ranks.cap
    }
}

/// The level that `CreateNPC` gives a creature of type `creature` of a record with the level tag
/// `0x1F`, `tag` (`0x482510`, from `0x4843C2`; docs/re/spawning.md, "`CreateNPC`'s level"), or none
/// for 0, a record without one, whose creature takes [`scripted_level`]'s. For [`BOSS_TAG`], a
/// boss's marker level 1 ([`Rank::of_tag`]), which [`Rank::level`] then levels as a fill's boss.
/// For any other, that level as the level's setter takes it, without the hero's, the sector's
/// lowest or the survival counter: raised by the difficulty's `OffLevel`, through its scaling of
/// the levels with a survival counter of 0, both of which keep it on bronze, then held
/// ([`held_level`], `0x564D60`).
pub fn tagged_level(
    tag: u32,
    values: Option<&SpawnValues>,
    creature: u32,
    horse: bool,
    rules: &Rules,
) -> Option<u32> {
    match tag {
        0 => None,
        BOSS_TAG => Some(1),
        level => Some(held_level(
            played_level(level + rules.ranks.off, Played::default(), rules),
            values,
            creature,
            horse,
            rules,
        )),
    }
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
/// docs/re/ spawning.md): `⌊L·(1 + (P + x)/100) + B + 0.5⌋`, at least 1, with `P` and `B` the
/// difficulty's `OffLevelProz` and `BaseOffLevel` (0 and 0 on bronze) and `x` the per cent of
/// `played` ([`Played::per_cent`]): one more per cent of the level from 15 minutes on, five from
/// 121 minutes, and the difficulty's factor truncated more where the hero wears six pieces of set
/// 28.
fn played_level(level: u32, played: Played, rules: &Rules) -> u32 {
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
fn health_factor(level: u32, class: u8, rules: &Rules) -> f64 {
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
fn health_points(base: &Base, level: u32, holds: &Holds) -> f64 {
    let (_, a) = regeneration_values(base, level, holds);
    let grown = |i: usize| grown_by(base.attribute(i), level);
    f64::from(a[0]) + f64::from(a[3]) - f64::from(grown(0) + grown(3))
}

/// The skill 10's per cent of the curve `HP…VW` for a most health (`0x5658F0`): of its first
/// slot, at its level, as the x87 unit computes it at 53 bits and keeps it, not stored as a
/// float ([`per_cent`], #598); none without the skill.
fn health_raise(skills: &[(u8, u32)], rules: &Rules) -> Option<f64> {
    skills
        .iter()
        .find(|&&(skill, _)| skill == 10)
        .map(|&(_, at)| per_cent(rules.curves.health, at))
}

/// The factor of the health's exponent by the base (the float at `0x891298`, a little under 0.004).
const HEALTH_EXPONENT: f32 = 0.003_996_323_3;

/// The most health of `base` at `level`, times `rank` and then `factor` (`0x5658F0`), in double
/// precision as the client's FPU computes it: the exponent's factor a float, the rest doubles.
fn health_of(base: [u8; 6], level: u32, raise: Option<f64>, rank: f32, factor: f64) -> u32 {
    let bases = (u32::from(base[0]), u32::from(base[3]));
    health_spent(bases, (0.0, false), level, raise, rank, factor)
}

/// [`health_of`] of the base bytes 0 and 3 `bases`, with `spent` points added to `a0 + a3`, and
/// [`SET_HEALTH`] per cent of it after the rank's factor where `healthier` (set 40's flag,
/// `set_bonuses::HEALTHIER`).
fn health_spent(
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
mod tests;
