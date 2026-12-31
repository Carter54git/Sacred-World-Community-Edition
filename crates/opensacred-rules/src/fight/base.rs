//! A creature type's values as its fight takes them (docs/re/fight.md, "An NPC's attack, defence
//! and damage"): its record's base ([`Base`], [`recordless`]) and what it holds ([`Holds`],
//! [`Wielded`]).

use super::*;

/// The base attributes that the stats' maker `0x586C00` gives a type without a `Creature.pak`
/// record (docs/re/spawning.md, "A type without a record").
pub const RECORDLESS_BASE: [u8; 6] = [25, 15, 20, 20, 10, 5];
/// The walk and run speeds that `0x4F73C0` gives a type that its list of types leaves out, which
/// `0x4F75F0` takes where the type's record gives none.
pub const DEFAULT_SPEEDS: [u16; 2] = [100, 200];

/// The default `Creature.pak` class (`0x43ADC0`) for a type absent from `Creature.pak`: `1` for
/// types `2`, `8`, and `9`, `0` for any other.
pub fn recordless_class(id: u32) -> u8 {
    match id {
        2 | 8 | 9 => 1,
        _ => 0,
    }
}

/// Substitutes [`DEFAULT_SPEEDS`] (`0x4F75F0`) for a zero walk or run speed from `Creature.pak`.
pub fn effective_speeds(speed: [u16; 2]) -> [u16; 2] {
    [
        if speed[0] == 0 {
            DEFAULT_SPEEDS[0]
        } else {
            speed[0]
        },
        if speed[1] == 0 {
            DEFAULT_SPEEDS[1]
        } else {
            speed[1]
        },
    ]
}

/// The record that a type of `id` without one in `Creature.pak` is made as (`0x43AD80` gives it
/// none; docs/re/spawning.md, "A type without a record"): its default class
/// ([`recordless_class`], `0x43ADC0`), the stats' maker's base attributes ([`RECORDLESS_BASE`],
/// `0x586C00`) with no skill, bonus or damping, the flags 0 of the table's first record, which
/// the shadow's test reads, and the default speeds ([`DEFAULT_SPEEDS`], `0x4F75F0`); no
/// experience, its kill's not read.
pub fn recordless(id: u32) -> Creature {
    Creature {
        id,
        class: recordless_class(id),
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

/// The skill slots of a [`Base`]: every skill that its type's record names, its two (`+0x14`,
/// `+0x15`) and its class's list's sixteen (`+0x16`), the most that a hero can hold under any of
/// the hero's tables ([`hero::Skills`]).
pub const SLOTS: usize = 18;

/// The skill slots that the stats' maker fills for a creature that is no hero (`0x586C00`).
pub(super) const NPC_SLOTS: usize = 8;

/// A creature type's values of `Creature.pak` that its fight takes: its six base attributes
/// (`+0x0C`), its six bonuses (`+0x2A`: a kind and a target; their values `+0x36` and the
/// opponents' classes `+0x3C`), the per cent of each kind's damage that it takes off on each
/// difficulty (`+0x42`), and its experience (`+0x08`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Base {
    /// Its type, the record's id.
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub attributes: [u8; 6],
    #[serde(default)]
    pub bonus: [[u8; 2]; 6],
    #[serde(default)]
    pub bonus_value: [u8; 6],
    #[serde(default)]
    pub bonus_class: [u8; 6],
    #[serde(default)]
    pub damping: [[u8; 5]; KINDS],
    #[serde(default)]
    pub experience: [u16; 2],
    /// Its skill slots, 0 for none: of the original's eight (`0x586C00`), `+0x14`, `+0x15` and,
    /// for a type not of class 1, the first six of `+0x16`. A hero learns into its empty slots
    /// ([`Base::learn`]).
    #[serde(with = "slots")]
    pub skills: [u8; SLOTS],
    /// The hero's attribute points spent on each attribute (`e_i`, the stats' `+0x1C`…,
    /// `0x580E90`), which its attributes and its multipliers take; 0 for an NPC.
    pub extras: [u8; 6],
    /// The hero's skills' base levels by slot (the stats' `+0x2C`…, `0x5824A0`): 0 means level 1
    /// in the two starting slots (`0..2`) and an unraised slot in `2..SLOTS` (used by plain
    /// non-hero creatures' `0x586C00` extra skill slots).
    #[serde(with = "slots")]
    pub levels: [u8; SLOTS],
    /// The class's skills to learn, in their order (`Creature.pak +0x16`, `0x581070`).
    #[serde(default)]
    pub learnable: [u8; 16],
    /// Whether its creature is in the Vampiress's night form (`+0x14` bit `0x2000`), which takes
    /// [`NIGHT_SLOWS`] off its three speeds.
    #[serde(default)]
    pub night: bool,
    /// Whether its creature is a vision (`+0x14` bit `0x200000`), whose magic damage multiplier
    /// and resistances' factors [`combat_with`] changes ([`VISION_MAGIC_RISE`],
    /// [`VISION_RESISTANCE_TIMES`]). Not saved: an NPC's is made again with the NPC, and no hero
    /// is one.
    #[serde(skip)]
    pub vision: bool,
    /// For a horse (`Creature.pak` class 4, `0x579A31`–`0x579AD1`), its class's pace (`w0` of
    /// `Balance.bin`'s tail table 4, [`crate::horses::Row::pace`]), which seeds `+0x40` in
    /// [`combat_with`] and selects [`bounded_horse_pace`]. Not saved: a horse's base is built
    /// from the tables on spawn, and no hero is a horse.
    #[serde(skip)]
    pub horse_pace: Option<u32>,
    /// How the difficulty hardens its creature, hostile to the hero ([`Rules::hardened`]).
    #[serde(default)]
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
                let mut skills = [0; SLOTS];
                skills[..2].copy_from_slice(&creature.skills);
                if creature.class != crate::minds::HEROES {
                    skills[2..NPC_SLOTS].copy_from_slice(&creature.skills_extra[..NPC_SLOTS - 2]);
                }
                skills
            },
            extras: [0; 6],
            levels: [0; SLOTS],
            learnable: creature.skills_extra,
            night: false,
            vision: false,
            horse_pace: None,
            hardened: Hardened::No,
        }
    }

    /// Its base byte `i` as the recomputation takes it (`0x5796A0`): `b3` hardened on platinum
    /// and niobium for a creature hostile to the hero ([`Hardened::attribute`], `0x579B5B`,
    /// `0x579C04`), which its `a3`, its most health and its regeneration take; the others as they
    /// are.
    pub(super) fn attribute(&self, i: usize) -> u32 {
        let b = u32::from(self.attributes[i]);
        if i == 3 {
            self.hardened.attribute(b)
        } else {
            b
        }
    }

    /// The values of a new hero of `creature` under `skills`: those of [`Base::of`] with the
    /// first [`hero::Skills::held`] of its record's two skills alone.
    pub fn hero(creature: &Creature, skills: &hero::Skills) -> Self {
        let mut base = Self::of(creature);
        let held = usize::try_from(skills.held).unwrap_or(usize::MAX);
        for skill in base
            .skills
            .iter_mut()
            .take(creature.skills.len())
            .skip(held)
        {
            *skill = 0;
        }
        base
    }

    /// Applies a saved hero's mutable progression (`skills`, `extras`, `levels`, and `night` when
    /// `keep_night` holds on a save load) onto this active-table base, keeping every static
    /// `Creature.pak` field (`id`, `attributes`, `bonus`, `bonus_value`, `bonus_class`, `damping`,
    /// `experience`, `learnable`, `hardened`) from the active tables (docs/13-mods.md, §4).
    pub fn with_saved_progress(&self, saved: &Self, keep_night: bool) -> Self {
        Self {
            skills: saved.skills,
            extras: saved.extras,
            levels: saved.levels,
            night: keep_night && saved.night,
            ..*self
        }
    }

    /// The skill slots that hold a skill.
    pub fn held(&self) -> u32 {
        let held = self.skills.iter().filter(|&&skill| skill != 0).count();
        u32::try_from(held).unwrap_or(u32::MAX)
    }

    /// The skills that the hero may learn now (`0x581070`): its class's list, less the skills
    /// it holds, the first `offered` in order ([`Rules::offered`]).
    pub fn learnable_now(&self, offered: usize) -> Vec<u8> {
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
            .take(offered)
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
        experience.held += 1;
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
                experience.held += 1;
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
    pub(super) fn family(&self, test: fn(u8) -> bool) -> bool {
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
                .any(|(_, kind)| crate::equipment::RANGED.contains(kind)),
            13 => self.class == STAFF_CLASS || wielded.right == Some(10),
            24 => self.class == 0,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_saved_progress_hydrates_static_table_fields_and_keeps_mutable_progression() {
        let mut active = Base {
            id: 6,
            attributes: [18, 22, 14, 16, 12, 10],
            bonus: [[1, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12]],
            bonus_value: [10, 20, 30, 40, 50, 60],
            bonus_class: [1, 2, 3, 4, 5, 6],
            damping: [
                [1, 2, 3, 4, 5],
                [6, 7, 8, 9, 10],
                [11, 12, 13, 14, 15],
                [16, 17, 18, 19, 20],
            ],
            experience: [100, 200],
            skills: [1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            extras: [0; 6],
            levels: [0; SLOTS],
            learnable: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
            night: false,
            vision: false,
            horse_pace: None,
            hardened: Hardened::No,
        };
        let mut saved = Base {
            id: 99,
            attributes: [1, 1, 1, 1, 1, 1],
            bonus: [[99, 99]; 6],
            bonus_value: [99; 6],
            bonus_class: [99; 6],
            damping: [[99; 5]; KINDS],
            experience: [999, 999],
            skills: [12, 25, 4, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0],
            extras: [5, 6, 7, 8, 9, 10],
            levels: [3, 1, 2, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0],
            learnable: [99; 16],
            night: true,
            vision: false,
            horse_pace: None,
            hardened: Hardened::Platinum,
        };

        let on_load = active.with_saved_progress(&saved, true);
        assert_eq!(on_load.id, active.id);
        assert_eq!(on_load.attributes, active.attributes);
        assert_eq!(on_load.bonus, active.bonus);
        assert_eq!(on_load.bonus_value, active.bonus_value);
        assert_eq!(on_load.bonus_class, active.bonus_class);
        assert_eq!(on_load.damping, active.damping);
        assert_eq!(on_load.experience, active.experience);
        assert_eq!(on_load.learnable, active.learnable);
        assert_eq!(on_load.hardened, active.hardened);
        assert_eq!(on_load.skills, saved.skills);
        assert_eq!(on_load.extras, saved.extras);
        assert_eq!(on_load.levels, saved.levels);
        assert!(on_load.night);

        let on_import = active.with_saved_progress(&saved, false);
        assert_eq!(on_import.attributes, active.attributes);
        assert_eq!(on_import.skills, saved.skills);
        assert_eq!(on_import.extras, saved.extras);
        assert_eq!(on_import.levels, saved.levels);
        assert!(!on_import.night);

        // `saved.night == false` stays false even when `keep_night` is true.
        saved.night = false;
        active.night = true;
        assert!(!active.with_saved_progress(&saved, true).night);
    }

    #[test]
    fn recordless_defaults_apply_class_1_for_2_8_9_and_substitute_zero_speeds() {
        for id in [2, 8, 9] {
            assert_eq!(recordless_class(id), 1, "id {id}");
            let r = recordless(id);
            assert_eq!(r.id, id);
            assert_eq!(r.class, 1);
            assert_eq!(r.base, RECORDLESS_BASE);
            assert_eq!(r.speed, DEFAULT_SPEEDS);
            assert_eq!(r.flags, 0);
        }
        for id in [0, 1, 3, 7, 10, 163, 999] {
            assert_eq!(recordless_class(id), 0, "id {id}");
            let r = recordless(id);
            assert_eq!(r.id, id);
            assert_eq!(r.class, 0);
            assert_eq!(r.base, RECORDLESS_BASE);
            assert_eq!(r.speed, DEFAULT_SPEEDS);
        }
        assert_eq!(effective_speeds([0, 0]), [100, 200]);
        assert_eq!(effective_speeds([0, 250]), [100, 250]);
        assert_eq!(effective_speeds([80, 0]), [80, 200]);
        assert_eq!(effective_speeds([80, 250]), [80, 250]);
    }
}
