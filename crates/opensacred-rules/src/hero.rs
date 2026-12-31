//! The rules' own table of the hero (docs/13 §2.2, "The rules' own tables"; §9): [`Hero`], read
//! from the assets' [`HERO`] where they hold it, else the game's defaults, and its [`Skills`],
//! the hero's skill slots, which [`crate::fight::Rules::with_hero`] takes. Each field has its
//! range, which [`Hero::check`] holds. A new hero chooses its starting skills
//! (docs/decisions/saves.md, "A new hero's starting skills chosen").

use serde::{Deserialize, Serialize};

use crate::fight::{SKILL_LEVELS, SLOTS, TOP_LEVEL};

/// The table's file under the assets' `rules/`.
pub const HERO: &str = "hero.ron";

/// The skills of a type's record that the original's new hero holds, its two (`0x586C00`;
/// docs/re/character.md, "The skills").
pub const HELD: u32 = 2;
/// The skills that the original's new hero learns at the start where its key `DEFAULT_SKILLS` is
/// 0, holding none (`0x60C8D7`–`0x60C8F9`; docs/re/character.md, "The setting `DEFAULT_SKILLS`").
pub const CHOSEN: u32 = 2;
/// The skills that a type's record names for a new hero (`Creature.pak +0x14`, `+0x15`), the most
/// that [`Skills::held`] takes.
pub const RECORD_SKILLS: u32 = 2;
/// The skill slots held and open that a level's skill point stands for (`0x57E160`;
/// docs/re/fight.md, "The hero's levels").
pub const SLOTS_A_POINT: u32 = 2;
/// The skills that the learning mode offers (`0x581070`; docs/re/character.md, "Spending the
/// points").
pub const OFFERED: u32 = 8;
/// The skills of a class's list (`Creature.pak +0x16`), the most that [`Skills::offered`] takes.
pub const LISTED: u32 = 16;

/// The rules' own table of the hero, every field the game's default where the file leaves it
/// out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hero {
    /// The hero's skill slots.
    pub skills: Skills,
}

/// The hero's skill slots: those a new hero holds and may learn, the levels that open more, the
/// skill points of a level reached and the skills the learning mode offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Skills {
    /// The skills of its type's record that a new hero holds, the first so many: 0 to
    /// [`RECORD_SKILLS`], none by default (the original's [`HELD`]).
    pub held: u32,
    /// The skills that a new hero may learn at the start, [`CHOSEN`] by default (the original's
    /// none).
    pub to_learn: u32,
    /// The levels that each open one more skill to learn, each 2 to [`TOP_LEVEL`]; the balance's
    /// `skilllearn1` to `skilllearn6` where none.
    pub opens_at: Option<Vec<u32>>,
    /// The skill slots held and open that a level's skill point stands for, the count of them
    /// divided by it and rounded up: 1 to [`SLOTS`], [`SLOTS_A_POINT`] by default.
    pub slots_a_point: u32,
    /// The most skill points that a level reached gives, none by default.
    pub most_points: Option<u32>,
    /// The skills that the learning mode offers: 0 to [`LISTED`], [`OFFERED`] by default.
    pub offered: u32,
}

impl Default for Skills {
    /// The original's values, but a new hero's starting skills left to its choice as the
    /// original's `DEFAULT_SKILLS` 0 leaves them (docs/decisions/saves.md, "A new hero's starting
    /// skills chosen").
    fn default() -> Self {
        Self {
            held: 0,
            to_learn: CHOSEN,
            opens_at: None,
            slots_a_point: SLOTS_A_POINT,
            most_points: None,
            offered: OFFERED,
        }
    }
}

impl Skills {
    /// The skill points that a level reached gives a hero of `n` skill slots held and open.
    pub fn points(&self, n: u32) -> u32 {
        let points = n.div_ceil(self.slots_a_point.max(1));
        self.most_points.map_or(points, |most| points.min(most))
    }
}

impl Hero {
    /// Whether each field is within its range, and the slots it opens within [`SLOTS`]; the field
    /// that is not, named, where one is not.
    pub fn check(&self) -> Result<(), String> {
        let skills = &self.skills;
        let opened = skills.opens_at.as_deref().unwrap_or_default();
        if skills.held > RECORD_SKILLS {
            return Err(format!(
                "skills.held: {} is above the record's {RECORD_SKILLS}",
                skills.held
            ));
        }
        if let Some(level) = opened.iter().find(|&&l| !(2..=TOP_LEVEL).contains(&l)) {
            return Err(format!(
                "skills.opens_at: the level {level} is not within 2 and {TOP_LEVEL}"
            ));
        }
        if !(1..=u32::try_from(SLOTS).unwrap_or(u32::MAX)).contains(&skills.slots_a_point) {
            return Err(format!(
                "skills.slots_a_point: {} is not within 1 and {SLOTS}",
                skills.slots_a_point
            ));
        }
        if skills.offered > LISTED {
            return Err(format!(
                "skills.offered: {} is above the class's list's {LISTED}",
                skills.offered
            ));
        }
        let opened_count = skills
            .opens_at
            .as_ref()
            .map_or(SKILL_LEVELS.len(), Vec::len);
        let slots = u64::from(skills.held)
            + u64::from(skills.to_learn)
            + u64::try_from(opened_count).unwrap_or(u64::MAX);
        if slots > u64::try_from(SLOTS).unwrap_or(u64::MAX) {
            return Err(format!(
                "skills: {slots} slots held, to learn and opened are above the {SLOTS} a hero holds"
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
