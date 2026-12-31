//! Engine-free NetScript operand decoding, `IF` condition evaluation, timer stepping, region
//! entry ordering, and pure `quests::Scripts` opcode state transitions ([`Tags`], [`WorldFacts`],
//! [`Condition`], [`expanded_tags`], [`trigger_state`], [`has_due_timer`], [`step_timers`],
//! [`region_entries`], [`quest_compass`], [`auto_save_number`], [`apply_state_opcode`];
//! docs/re/netscript.md, "Variables and groups", "Base triggers";
//! docs/re/containers.md, "The triggers and the locks"; docs/decisions/netscript.md,
//! "Only a held item answers 0x3A", "Places' cells drawn by their records", "QuestBook reads tags
//! 0x01 and 0x0B alone", "SetVarBit and UnsetVarBit act at once without second-name queuing",
//! "ReplaceSpawn ignores tags 0x14, 0x04 and 0x19").

use std::collections::{BTreeMap, HashMap, HashSet};

use opensacred_data::luau::{self, Operand};
use opensacred_data::text::sacred_hash;

use super::{
    COMPASS_RADIUS, Compass, MapIcon, Positions, Replacement, SPAWN_WORD_TAGS, Scripts, Target,
    Timer, Timers, Variables, map_icon, spawn_word,
};
use crate::spawning::Dice;

/// The name that sets and clears the hero's quest bits in place of a variable's (`0x94F504`),
/// and the variable that kept them in a save of the version 98 or older.
pub const QUEST_BITS: &str = "HeroQBit";

/// The minutes of a day of the game's clock (`0x416F00`).
pub const DAY_MINUTES: u16 = 1_440;

/// The `IF`s' tags that hold on bronze to niobium (`0x4987B0`).
const DIFFICULTY_TESTS: [&str; 5] = ["_96", "_97", "_98", "_99", "_9A"];

/// The tags whose strings the engine expands as it reads them, wherever a string holds a `+`
/// ([`expand`]): the strings' handlers of `01 29 63 68 69 6A 9D` (`ConstructVar` `0x460720`) and
/// of the texts `1E` (#2468).
const EXPANDED: [&str; 8] = ["_01", "_1E", "_29", "_63", "_68", "_69", "_6A", "_9D"];

/// Strips a case-insensitive `res:` prefix from a script resource key (`res:17095` → `17095`).
pub fn resource(name: &str) -> &str {
    match name.get(..4) {
        Some(prefix) if prefix.eq_ignore_ascii_case("res:") => &name[4..],
        _ => name,
    }
}

/// A whole number of the scripts, if it is one an `i32` holds.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a number of the scripts is whole and within an i32, which the test before it checks"
)]
pub fn int(n: f64) -> Option<i32> {
    (n.fract() == 0.0 && n >= f64::from(i32::MIN) && n <= f64::from(i32::MAX)).then_some(n as i32)
}

/// A name as the engine expands it as it runs: each `+Var(NAME)` the value of `NAME` when set or
/// empty when unset (`0x460720`; docs/re/netscript.md, "Operand reader `FUN_00472BC0`").
pub fn expand(name: &str, variables: &Variables) -> String {
    luau::expand(name, |variable| variables.get(variable))
}

/// A record's tags `tags` with their strings of [`EXPANDED`] expanded by `variables`; `None`
/// where no such string holds a `+`, letting the caller reuse the original tags without cloning.
pub fn expanded_tags(
    tags: &BTreeMap<String, Operand>,
    variables: &Variables,
) -> Option<BTreeMap<String, Operand>> {
    fn holds(operand: &Operand) -> bool {
        match operand {
            Operand::Text(text) => text.contains('+'),
            Operand::List(items) => items.iter().any(holds),
            _ => false,
        }
    }
    fn expand_in(operand: &mut Operand, variables: &Variables) {
        match operand {
            Operand::Text(text) => *text = expand(text, variables),
            Operand::List(items) => {
                for item in items {
                    expand_in(item, variables);
                }
            }
            _ => {}
        }
    }
    if !EXPANDED.iter().any(|key| tags.get(*key).is_some_and(holds)) {
        return None;
    }
    let mut tags = tags.clone();
    for key in EXPANDED {
        if let Some(operand) = tags.get_mut(key) {
            expand_in(operand, variables);
        }
    }
    Some(tags)
}

/// Resolves one cell, `CPOS:<name>`, or `DefPos` operand to `(x, y, layer)`.
pub fn spot_of(
    operand: &Operand,
    positions: &Positions,
    spots: Option<&HashMap<String, (i32, i32, i32)>>,
) -> Option<(i32, i32, i32)> {
    match operand {
        Operand::Text(name) => {
            let lower = name.to_ascii_lowercase();
            if let Some(target) = lower.strip_prefix("cpos:") {
                return spots.and_then(|spots| spots.get(target).copied());
            }
            let place = positions.place(name)?;
            Some((place.cell.0, place.cell.1, place.level))
        }
        Operand::List(list) => {
            let numbers: Vec<i32> = list
                .iter()
                .map(|v| match v {
                    Operand::Number(n) => int(*n),
                    _ => None,
                })
                .collect::<Option<_>>()?;
            match numbers.as_slice() {
                [x, y] => Some((*x, *y, 0)),
                [x, y, layer, ..] => Some((*x, *y, *layer)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Live world queries supplied to [`Tags::test`] (`party`, `carried`, `locked` object names,
/// each lower-cased, and `gold` carried by the local hero; `None` during load-time script
/// execution before the world exists).
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldFacts<'a> {
    /// Lower-cased script names of creatures currently following the hero (or its horse).
    pub party: Option<&'a HashSet<String>>,
    /// Lower-cased script names of items currently carried in the hero's backpack/equipment.
    pub carried: Option<&'a HashSet<String>>,
    /// Lower-cased script names of world objects that exist and are locked or triggerless.
    pub locked: Option<&'a HashSet<String>>,
    /// Gold carried by the local hero (`cCreature + 0x3EE`, `0x498C3C`), for `IF` tag `0x93`.
    pub gold: Option<u32>,
}

/// Result of evaluating a NetScript `IF` condition (`0x4987B0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// All tests in the record held.
    Hold,
    /// At least one test in the record failed.
    Fail,
    /// The record carried an unsupported tag, malformed operand, or unavailable world query.
    Unknown,
}

/// A record's operands by their tags, none for a record of none.
#[derive(Clone, Copy, Debug)]
pub struct Tags<'a>(pub Option<&'a BTreeMap<String, Operand>>);

impl<'a> Tags<'a> {
    /// The values of the tag `key`: one, or each of a tag that repeats.
    pub fn values(&self, key: &str) -> Vec<&'a Operand> {
        match self.0.and_then(|tags| tags.get(key)) {
            Some(Operand::List(list))
                if list
                    .iter()
                    .all(|v| matches!(v, Operand::Number(_) | Operand::Text(_))) =>
            {
                list.iter().collect()
            }
            Some(one) => vec![one],
            None => Vec::new(),
        }
    }

    /// The whole numbers of the tag `key`.
    pub fn numbers(&self, key: &str) -> Vec<i32> {
        self.values(key)
            .into_iter()
            .filter_map(|v| match v {
                Operand::Number(n) => int(*n),
                _ => None,
            })
            .collect()
    }

    /// The numeric tuples of a tuple-valued tag `key` in record order, supporting both a single
    /// `{ a, b, … }` table and repeated `{ { a, b }, { c, d } }` lists (`0x48BB40`).
    pub fn tuples(&self, key: &str) -> Vec<Vec<i32>> {
        let Some(Operand::List(list)) = self.0.and_then(|tags| tags.get(key)) else {
            return Vec::new();
        };
        let nums = |items: &[Operand]| -> Option<Vec<i32>> {
            let out: Vec<i32> = items
                .iter()
                .filter_map(|v| match v {
                    Operand::Number(n) => int(*n),
                    _ => None,
                })
                .collect();
            (!out.is_empty() && out.len() == items.len()).then_some(out)
        };
        if let Some(one) = nums(list) {
            return vec![one];
        }
        list.iter()
            .filter_map(|item| match item {
                Operand::List(inner) => nums(inner),
                _ => None,
            })
            .collect()
    }

    /// The variables' names of the tag `key`, as the engine expands them ([`expand`]).
    pub fn names(&self, key: &str, variables: &Variables) -> Vec<String> {
        self.texts(key)
            .into_iter()
            .map(|name| expand(name, variables))
            .collect()
    }

    /// The first resolved cell, `CPOS:<name>`, or `DefPos` spot of `key` (`+0xA860`..`+0xA868`,
    /// docs/decisions/netscript.md, "Places' cells drawn by their records").
    pub fn spot(
        &self,
        key: &str,
        positions: &Positions,
        spots: Option<&HashMap<String, (i32, i32, i32)>>,
    ) -> Option<(i32, i32, i32)> {
        self.spots(key, positions, spots).into_iter().next()
    }

    /// Every cell, `CPOS:<name>`, or `DefPos` spot of `key` in record order, keeping `None` for
    /// unresolved names so callers walking `order` stay aligned.
    pub fn raw_spots(
        &self,
        key: &str,
        positions: &Positions,
        spots: Option<&HashMap<String, (i32, i32, i32)>>,
    ) -> Vec<Option<(i32, i32, i32)>> {
        let Some(operand) = self.0.and_then(|tags| tags.get(key)) else {
            return Vec::new();
        };
        if let Some(one) = spot_of(operand, positions, spots) {
            return vec![Some(one)];
        }
        match operand {
            Operand::List(list) => list
                .iter()
                .map(|item| spot_of(item, positions, spots))
                .collect(),
            _ => vec![None],
        }
    }

    /// Every resolved cell, `CPOS:<name>`, or `DefPos` spot of `key` in record order (#6005).
    pub fn spots(
        &self,
        key: &str,
        positions: &Positions,
        spots: Option<&HashMap<String, (i32, i32, i32)>>,
    ) -> Vec<(i32, i32, i32)> {
        self.raw_spots(key, positions, spots)
            .into_iter()
            .flatten()
            .collect()
    }

    /// A list of tag bytes stored under a metadata key such as `order` or `marks`.
    pub fn tag_list(&self, key: &str) -> Option<Vec<u8>> {
        let Operand::List(list) = self.0.and_then(|tags| tags.get(key))? else {
            return None;
        };
        list.iter()
            .map(|item| match item {
                Operand::Number(n) => u8::try_from(int(*n)?).ok(),
                _ => None,
            })
            .collect()
    }

    /// The texts of the tag `key`.
    pub fn texts(&self, key: &str) -> Vec<&'a str> {
        self.values(key)
            .into_iter()
            .filter_map(|v| match v {
                Operand::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Evaluates every test of a NetScript `IF` condition (`0x4987B0`; docs/re/netscript.md,
    /// "Variables and groups"; docs/re/containers.md, "The triggers and the locks";
    /// docs/decisions/netscript.md, "Only a held item answers 0x3A").
    pub fn test(&self, tree: &str, state: &Scripts, facts: WorldFacts<'_>) -> Condition {
        let Some(tags) = self.0 else {
            return Condition::Unknown;
        };
        let (variables, difficulty) = (&state.variables, state.difficulty);
        for (key, operand) in tags {
            if key == "_93" {
                let Some(gold) = facts.gold else {
                    return Condition::Unknown;
                };
                let items: &[Operand] = match operand {
                    Operand::List(list) if !list.is_empty() => list.as_slice(),
                    one => std::slice::from_ref(one),
                };
                for item in items {
                    let Operand::Number(n) = item else {
                        return Condition::Unknown;
                    };
                    let Some(threshold) = int(*n).and_then(|n| u32::try_from(n).ok()) else {
                        return Condition::Unknown;
                    };
                    if gold < threshold {
                        return Condition::Fail;
                    }
                }
                continue;
            }
            if key == "_81" {
                let Some(locked) = facts.locked else {
                    return Condition::Unknown;
                };
                let items: &[Operand] = match operand {
                    Operand::List(list) if !list.is_empty() => list.as_slice(),
                    one => std::slice::from_ref(one),
                };
                for item in items {
                    let Operand::Text(name) = item else {
                        return Condition::Unknown;
                    };
                    if !locked.contains(&name.to_ascii_lowercase()) {
                        return Condition::Fail;
                    }
                }
                continue;
            }
            if key == "_40" {
                let (Operand::Text(name), Some(party)) = (operand, facts.party) else {
                    return Condition::Unknown;
                };
                if !party.contains(&name.to_lowercase()) {
                    return Condition::Fail;
                }
                continue;
            }
            if key == "_3A" {
                let pairs: Vec<&Operand> = match operand {
                    Operand::List(list) if list.iter().all(|t| matches!(t, Operand::List(_))) => {
                        list.iter().collect()
                    }
                    one => vec![one],
                };
                for pair in pairs {
                    let Operand::List(pair) = pair else {
                        return Condition::Unknown;
                    };
                    let [Operand::Text(creature), Operand::Text(name)] = pair.as_slice() else {
                        return Condition::Unknown;
                    };
                    let holds = creature.eq_ignore_ascii_case("hero")
                        && (state.items.holds(name)
                            || facts
                                .carried
                                .is_some_and(|carried| carried.contains(&name.to_lowercase())));
                    if !holds {
                        return Condition::Fail;
                    }
                }
                continue;
            }
            if let Some(on) = DIFFICULTY_TESTS.iter().position(|&tag| tag == key) {
                if usize::from(difficulty) != on {
                    return Condition::Fail;
                }
                continue;
            }
            if let Some(wanted) = [("_9B", true), ("_9C", false)]
                .iter()
                .find(|&&(tag, _)| tag == key)
                .map(|&(_, set)| set)
            {
                let items: &[Operand] = match operand {
                    Operand::List(list) if !list.is_empty() => list.as_slice(),
                    one => std::slice::from_ref(one),
                };
                for item in items {
                    let Operand::Number(n) = item else {
                        return Condition::Unknown;
                    };
                    let Some(n) = int(*n) else {
                        return Condition::Unknown;
                    };
                    if state.quest_bits.holds(difficulty, n) != wanted {
                        return Condition::Fail;
                    }
                }
                continue;
            }
            if key == "_A0" {
                continue;
            }
            if key == "_91" {
                return Condition::Fail;
            }
            if key == "_52" {
                let hero = hero_type(tree);
                match operand {
                    Operand::Text(name) if name.eq_ignore_ascii_case(hero) => continue,
                    Operand::Text(_) => return Condition::Fail,
                    _ => return Condition::Unknown,
                }
            }
            let tests: Vec<&Operand> = match operand {
                Operand::List(list) if list.iter().all(|t| matches!(t, Operand::List(_))) => {
                    list.iter().collect()
                }
                one => vec![one],
            };
            for test in tests {
                let Operand::List(pair) = test else {
                    return Condition::Unknown;
                };
                let [Operand::Number(n), Operand::Text(name)] = pair.as_slice() else {
                    return Condition::Unknown;
                };
                let expanded = expand(name, variables);
                if key == "_48"
                    && expanded
                        .get(..6)
                        .is_some_and(|head| head.eq_ignore_ascii_case("loc_rg"))
                {
                    let Some(n) = int(*n) else {
                        return Condition::Fail;
                    };
                    if let Some(numbers) = state.positions.get(&expanded)
                        && numbers.first().copied() != Some(n)
                    {
                        return Condition::Fail;
                    }
                    continue;
                }
                let (Some(n), Some(value)) = (int(*n), variables.get(&expanded)) else {
                    return Condition::Fail;
                };
                let bits = u32::from_ne_bytes(value.to_ne_bytes());
                let bit = 1_u32 << n.rem_euclid(32);
                let holds = match key.as_str() {
                    "_48" => value == n,
                    "_6D" => value > n,
                    "_6E" => value < n,
                    "_49" => bits & bit != 0,
                    "_4A" => bits & bit == 0,
                    _ => return Condition::Unknown,
                };
                if !holds {
                    return Condition::Fail;
                }
            }
        }
        Condition::Hold
    }
}

/// The hero's creature-type name for `_52` tests (`0x43CED0`; docs/re/underworld.md, "The
/// engine's start"): strips the `"addon-"` prefix carried by Underworld's converted script trees.
fn hero_type(tree: &str) -> &str {
    const PREFIX: &str = "addon-";
    match tree.get(..PREFIX.len()) {
        Some(head) if head.eq_ignore_ascii_case(PREFIX) => &tree[PREFIX.len()..],
        _ => tree,
    }
}

/// Applies one `SetTriggerState` tag step in record order (`0x4968A0`).
fn trigger_state_step(word: Option<u16>, tag: u8, number: Option<i32>) -> Option<u16> {
    let current = word.unwrap_or(0);
    match tag {
        0x06 | 0x2C => Some((current & !1) | 0x8000),
        0x07 | 0x2D => Some(current & 0x7FFF),
        0x0F | 0x26 => Some(current | 1),
        0x10 | 0x27 => Some(current & !1),
        0x0B => number.and_then(|n| u16::try_from(n & 0xFFFF).ok()).or(word),
        _ => word,
    }
}

/// Evaluates `SetTriggerState` operands in record order (`0x4968A0`, #6006): honours `order` across
/// markers and `0x0B`, falls back to unsorted `marks`, and otherwise walks `BTreeMap` tag order.
pub fn trigger_state(tags: &Tags<'_>) -> Option<u16> {
    let tags_of = tags.0?;
    let mut numbers = tags.numbers("_0B").into_iter();
    if let Some(order) = tags.tag_list(luau::ORDER) {
        let mut word = None;
        for tag in order {
            let number = (tag == 0x0B).then(|| numbers.next()).flatten();
            word = trigger_state_step(word, tag, number);
        }
        return word;
    }
    if let Some(marks) = tags.tag_list(luau::MARKS)
        && !marks.is_sorted()
    {
        let mut word = None;
        for n in numbers {
            word = trigger_state_step(word, 0x0B, Some(n));
        }
        for tag in marks {
            word = trigger_state_step(word, tag, None);
        }
        return word;
    }
    let mut word = None;
    for key in tags_of.keys() {
        let Some(tag) = key
            .strip_prefix('_')
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        else {
            continue;
        };
        if tag == 0x0B {
            for n in numbers.by_ref() {
                word = trigger_state_step(word, 0x0B, Some(n));
            }
        } else {
            word = trigger_state_step(word, tag, None);
        }
    }
    word
}

/// Whether advancing the clock from `last` to `now` (in minutes of day `0..1440`) fires at least
/// one due timer (`0x416F00`), skipping midnight (`(last + minute) % 1440 == 0`).
pub fn has_due_timer(timers: &Timers, last: Option<u16>, now: u16) -> bool {
    let Some(last) = last else {
        return false;
    };
    let last_mod = last % DAY_MINUTES;
    let passed = (now + DAY_MINUTES - last_mod) % DAY_MINUTES;
    if passed == 0 {
        return false;
    }
    let Some(latest) = (1..=passed)
        .rev()
        .find(|&minute| (last + minute) % DAY_MINUTES != 0)
        .map(|minute| timers.minutes().saturating_add(u64::from(minute)))
    else {
        return false;
    };
    timers.list().iter().any(|timer| {
        u64::try_from(timer.time).is_ok_and(|time| timer.set.saturating_add(time) <= latest)
    })
}

/// Steps the game's timer clock from `*last` to `now` (`0x416F00`): ticks `timers` for each
/// elapsed minute, skips firing on the midnight minute (`(last + minute) % 1440 == 0`), and for
/// every other minute invokes `fire` with each due timer in order until none remain due.
pub fn step_timers(
    timers: &mut Timers,
    last: &mut Option<u16>,
    now: u16,
    mut fire: impl FnMut(&mut Timers, &Timer),
) {
    let Some(prev) = last.replace(now) else {
        return;
    };
    let prev_mod = prev % DAY_MINUTES;
    let passed = (now + DAY_MINUTES - prev_mod) % DAY_MINUTES;
    for minute in 1..=passed {
        timers.tick();
        if (prev + minute) % DAY_MINUTES == 0 {
            continue;
        }
        while let Some(timer) = timers.due().cloned() {
            fire(timers, &timer);
            timers.ran(timer.id);
        }
    }
}

/// Which of the functions of a region's `Init`, `Enter` or `Exit`, `entries` of one name, run, in
/// their order: of a name written again, the last and then the first (`0x46A5C3`).
pub fn region_entries(entries: usize) -> Vec<usize> {
    match entries {
        0 => Vec::new(),
        1 => vec![0],
        _ => vec![entries - 1, 0],
    }
}

/// Extracts the non-zero save-name number from an `AutoSave` record's tags (`121`, `0x4AC740`):
/// reads the last tag among `0x16`, `0x1D`, `0x1E` in stream order.
pub fn auto_save_number(tags: &Tags<'_>) -> Option<u32> {
    let last_tag = tags.tag_list(luau::ORDER).and_then(|order| {
        order
            .into_iter()
            .rfind(|tag| matches!(tag, 0x16 | 0x1D | 0x1E))
    });
    let number = match last_tag {
        Some(0x16) => tags.numbers("_16").last().copied(),
        Some(0x1D) => tags.numbers("_1D").last().copied(),
        Some(0x1E) => tags.numbers("_1E").last().copied(),
        _ => ["_16", "_1D", "_1E"]
            .into_iter()
            .filter_map(|tag| tags.numbers(tag).last().copied())
            .next_back(),
    };
    number
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n != 0)
}

/// Decodes a `QuestCompassPos` (`quest_compass_pos`) or `QuestCompassObj` (`quest_compass_obj`)
/// record's optional quest id and [`Compass`] target/radius (`0x49A4B0`, `0x49AC80`).
pub fn quest_compass(
    call: &str,
    tags: &Tags<'_>,
    state: &Scripts,
    running_quest: Option<u32>,
) -> Option<(Option<u32>, Compass)> {
    let texts = tags.texts("_01");
    let radius = texts
        .iter()
        .find_map(|text| {
            text.get(..4)
                .filter(|head| head.eq_ignore_ascii_case("rad:"))
                .and_then(|_| text[4..].trim().parse::<u32>().ok())
        })
        .unwrap_or(COMPASS_RADIUS);
    let mut names = texts.into_iter().filter(|text| {
        !text
            .get(..4)
            .is_some_and(|head| head.eq_ignore_ascii_case("rad:"))
    });
    let quest_of = |number: i32| u32::try_from(number).ok();
    if call == "quest_compass_obj" {
        let name = names.next()?.to_owned();
        let quest = match tags.numbers("_0B").first() {
            Some(&number) => quest_of(number),
            None => running_quest,
        };
        return Some((
            quest,
            Compass {
                target: Target::Named(name),
                radius,
            },
        ));
    }
    let mut numbers = tags.numbers("_0B").into_iter();
    let (x, y) = match (tags.numbers("_20").as_slice(), names.next()) {
        ([x, y, ..], _) => (*x, *y),
        (_, Some(name)) => match state.positions.get(name)? {
            [x, y, ..] => (*x, *y),
            _ => return None,
        },
        (_, None) => (numbers.next()?, numbers.next()?),
    };
    if x < 0 || y < 0 {
        return None;
    }
    let quest = match (names.next(), numbers.next()) {
        (Some(variable), _) => quest_of(state.variables.value(variable)),
        (None, Some(number)) => quest_of(number),
        (None, None) => running_quest,
    };
    Some((
        quest,
        Compass {
            target: Target::Cell(x, y),
            radius,
        },
    ))
}

/// Context passed into [`apply_state_opcode`] for pure `quests::Scripts` state transitions.
pub struct OpcodeContext<'a, D: Dice> {
    /// Creature item types (`items.pak` categories 2, 3, 32) used by `SetDrop` (`0x4AFFF0`).
    pub creatures: &'a HashSet<u32>,
    /// Live `CPOS:<name>` positions for base triggers and mouse events.
    pub spots: Option<&'a HashMap<String, (i32, i32, i32)>>,
    /// Currently running function's quest id, if any (`SetQuestInfo`, compass fallback).
    pub running_quest: Option<u32>,
    /// Script RNG for `RndVar` and `MachVersteck`.
    pub rng: &'a mut D,
}

/// Applies a pure `quests::Scripts` state-transition opcode (`set_var`, `set_var_bit`,
/// `unset_var_bit`, `inc_var`, `dec_var`, `rnd_var`, `un_trigger_quest`, `quest_book`,
/// `set_quest_info`, `def_pos`, `set_map_icon`, `add_pool_pos`, `make_hiding_place`,
/// `mouse_event`, `quest_compass_pos`, `quest_compass_obj`, `set_base_trigger`,
/// `del_base_trigger`, `set_timer`, `del_timer`, `set_on_kill`, `set_on_collect`,
/// `replace_spawn`, `set_drop`, `balance_spawn_item`). Returns `true` when `name` matched one
/// of these pure state opcodes.
pub fn apply_state_opcode<D: Dice>(
    name: &str,
    tags: &Tags<'_>,
    state: &mut Scripts,
    ctx: &mut OpcodeContext<'_, D>,
) -> bool {
    match name {
        "un_trigger_quest" => {
            if let Some(&quest) = tags.numbers("_0B").first()
                && let Ok(quest) = u32::try_from(quest)
            {
                state.quests.untrigger(quest);
            }
            true
        }
        "set_var" => {
            let names = tags.names("_01", &state.variables);
            let value = match (tags.numbers("_0B").last(), names.get(1)) {
                (Some(&value), _) => value,
                (None, Some(other)) => state.variables.value(other),
                (None, None) => return true,
            };
            if let Some(var_name) = names.first() {
                state.variables.set(var_name, value);
            }
            true
        }
        "set_var_bit" => {
            if let Some(var_name) = tags.names("_01", &state.variables).first() {
                if var_name.eq_ignore_ascii_case(QUEST_BITS) {
                    for &bit in &tags.numbers("_0B") {
                        state.quest_bits.set(state.difficulty, bit, true);
                    }
                    return true;
                }
                let mask = tags
                    .numbers("_0B")
                    .iter()
                    .fold(0_u32, |mask, &bit| mask | 1 << bit.rem_euclid(32));
                let old = u32::from_ne_bytes(state.variables.value(var_name).to_ne_bytes());
                state
                    .variables
                    .set(var_name, i32::from_ne_bytes((old | mask).to_ne_bytes()));
            }
            true
        }
        "unset_var_bit" => {
            if let (Some(var_name), Some(&bit)) = (
                tags.names("_01", &state.variables).first(),
                tags.numbers("_0B").last(),
            ) {
                if var_name.eq_ignore_ascii_case(QUEST_BITS) {
                    state.quest_bits.set(state.difficulty, bit, false);
                    return true;
                }
                let Some(old) = state.variables.get(var_name) else {
                    return true;
                };
                let old = u32::from_ne_bytes(old.to_ne_bytes());
                let new = old & !(1 << bit.rem_euclid(32));
                state
                    .variables
                    .set(var_name, i32::from_ne_bytes(new.to_ne_bytes()));
            }
            true
        }
        "inc_var" => {
            let names = tags.names("_01", &state.variables);
            let step = match (tags.numbers("_0B").last(), names.get(1)) {
                (Some(&step), _) => step,
                (None, Some(other)) => state.variables.value(other),
                (None, None) => return true,
            };
            if let Some(var_name) = names.first() {
                // The old value kept where the sum is smaller (`0x49C930`).
                let value = match state.variables.get(var_name) {
                    Some(old) => old
                        .checked_add(step)
                        .filter(|&sum| sum >= old)
                        .unwrap_or(old),
                    None => step,
                };
                state.variables.set(var_name, value);
            }
            true
        }
        "dec_var" => {
            let names = tags.names("_01", &state.variables);
            let step = match (tags.numbers("_0B").last(), names.get(1)) {
                (Some(&step), _) => step,
                (None, Some(other)) => state.variables.value(other),
                (None, None) => 1,
            };
            if let Some(var_name) = names.first() {
                let value = match state.variables.get(var_name) {
                    Some(old) => old.saturating_sub(step).max(0),
                    None => 0,
                };
                state.variables.set(var_name, value);
            }
            true
        }
        "rnd_var" => {
            if let (Some(var_name), [low, high, ..]) = (
                tags.names("_01", &state.variables).first(),
                tags.numbers("_0B").as_slice(),
            ) && let Ok(span) = u32::try_from(high - low + 1)
                && span > 0
            {
                let drawn = i32::try_from(ctx.rng.below(span)).unwrap_or(0);
                state.variables.set(var_name, low + drawn);
            }
            true
        }
        "quest_book" => {
            if let (Some(text), [quest, line, ..]) =
                (tags.texts("_01").first(), tags.numbers("_0B").as_slice())
                && let Ok(quest) = u32::try_from(*quest)
            {
                let id = sacred_hash(resource(text).as_bytes());
                state.quests.write(quest, *line, id);
            }
            true
        }
        "set_quest_info" => {
            if let (Some(&chapter), Some(quest)) = (tags.numbers("_0B").last(), ctx.running_quest) {
                state.quests.set_chapter(quest, chapter);
            }
            true
        }
        "def_pos" => {
            match tags.texts("_01").as_slice() {
                [place, like, ..] => state.positions.define_like(place, like),
                [place] => state.positions.define(place, &tags.numbers("_0B")),
                [] => {}
            }
            true
        }
        "set_map_icon" => {
            let texts = tags.texts("_01");
            match map_icon(texts.first().copied(), &tags.numbers("_0B")) {
                Some(MapIcon::Name(text, numbers)) => state.map_names.add(text, numbers),
                Some(MapIcon::Place(place)) => state.map_places.0.push(place),
                None => {}
            }
            true
        }
        "add_pool_pos" => {
            if let (Some(pool), [x, y, ..]) =
                (tags.texts("_01").first(), tags.numbers("_0B").as_slice())
            {
                state.pools.add(pool, (*x, *y));
            }
            true
        }
        "make_hiding_place" => {
            let to_name = |v: &Operand| match v {
                Operand::Text(text) => Some(text.clone()),
                Operand::Number(n) => int(*n).map(|v| v.to_string()),
                _ => None,
            };
            let mut names: Vec<String> = Vec::new();
            if let Some(order) = tags.tag_list(luau::ORDER) {
                let s01: Vec<String> = tags.values("_01").into_iter().filter_map(to_name).collect();
                let s1d: Vec<String> = tags.values("_1D").into_iter().filter_map(to_name).collect();
                let s1e: Vec<String> = tags.values("_1E").into_iter().filter_map(to_name).collect();
                let (mut i01, mut i1d, mut i1e) = (0, 0, 0);
                for tag in order {
                    let next = match tag {
                        0x01 => s01.get(i01).inspect(|_| i01 += 1),
                        0x1D => s1d.get(i1d).inspect(|_| i1d += 1),
                        0x1E => s1e.get(i1e).inspect(|_| i1e += 1),
                        _ => None,
                    };
                    if let Some(entry) = next {
                        names.push(entry.clone());
                    }
                }
            } else {
                for key in ["_01", "_1D", "_1E"] {
                    for entry in tags.values(key).into_iter().filter_map(to_name) {
                        names.push(entry);
                    }
                }
            }
            let mut name_count = names.len();
            let mut count = tags.numbers("_0B").last().copied().unwrap_or(-1);
            if count == -1 && name_count == 4 {
                count = state.variables.value(&names[3]);
                name_count = 3;
            }
            if let Ok(count) = u32::try_from(count)
                && name_count == 3
            {
                state.stashes.lay(
                    &mut state.pools,
                    (&names[0], &names[1], &names[2]),
                    count,
                    ctx.rng,
                );
            }
            true
        }
        "mouse_event" => {
            let has = |key: &str| matches!(tags.values(key).first(), Some(Operand::Bool(true)));
            let text = tags
                .texts("_1E")
                .last()
                .or(tags.texts("_1D").last())
                .copied();
            let flags = if has("_10") {
                Some(1)
            } else if has("_0F") {
                Some(2)
            } else {
                None
            };
            if let Some((x, y, floor)) = tags.spot("_04", &state.positions, ctx.spots) {
                let function = tags.texts("_41").first().copied().unwrap_or_default();
                let corner = |key: &str| {
                    let numbers = tags.numbers(key);
                    let word = |k: usize| {
                        numbers
                            .get(k)
                            .and_then(|&n| i16::try_from(n).ok())
                            .unwrap_or(0)
                    };
                    [word(0), word(1)]
                };
                let ([x0, y0], [x1, y1]) = (corner("_0C"), corner("_0D"));
                state.stashes.mouse_event(
                    (x, y, floor),
                    (function, text.unwrap_or_default()),
                    (flags, has("_66"), [x0, y0, x1, y1]),
                );
            }
            true
        }
        "quest_compass_pos" | "quest_compass_obj" => {
            if let Some((quest, compass)) = quest_compass(name, tags, state, ctx.running_quest) {
                state.quests.set_compass(quest, compass);
            }
            true
        }
        "set_base_trigger" => {
            let positions = &state.positions;
            let corners: Vec<(i32, i32, i32)> = if let Some(order) = tags.tag_list(luau::ORDER) {
                let mut c_spots = tags.raw_spots("_0C", positions, ctx.spots).into_iter();
                let mut p_spots = tags.raw_spots("_04", positions, ctx.spots).into_iter();
                let mut out = Vec::new();
                for tag in order {
                    let spot = match tag {
                        0x0C => c_spots.next().flatten(),
                        0x04 => p_spots.next().flatten(),
                        _ => None,
                    };
                    if let Some(spot) = spot {
                        out.push(spot);
                    }
                }
                out
            } else {
                tags.spots("_04", positions, ctx.spots)
                    .into_iter()
                    .chain(tags.spots("_0C", positions, ctx.spots))
                    .collect()
            };
            let first = corners.last().copied();
            let second = tags
                .spot("_0D", positions, ctx.spots)
                .or_else(|| corners.first().copied())
                .map(|(x, y, _)| (x, y));
            if let (Some(trig), Some(first)) = (tags.texts("_01").first(), first) {
                state.triggers.set(trig, first, second);
            }
            true
        }
        "del_base_trigger" => {
            let positions = &state.positions;
            let about = [
                tags.spot("_0C", positions, ctx.spots),
                tags.spot("_0D", positions, ctx.spots),
            ]
            .into_iter()
            .flatten()
            .map(|(x, y, _)| (x, y))
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)));
            if let Some(trig) = tags.texts("_01").first() {
                state.triggers.delete(trig, about);
            }
            true
        }
        "set_timer" => {
            if let (Some(function), Some(&id), Some(&time)) = (
                tags.texts("_01").first(),
                tags.numbers("_0B").last(),
                tags.numbers("_38").last(),
            ) {
                state.timers.set(id, function, time);
            }
            true
        }
        "del_timer" => {
            if let Some(&id) = tags.numbers("_0B").last() {
                state.timers.delete(id);
            }
            true
        }
        "set_on_kill" | "set_on_collect" => {
            let kind = tags
                .numbers("_02")
                .first()
                .and_then(|&k| u32::try_from(k).ok());
            let count = tags
                .numbers("_0B")
                .first()
                .and_then(|&c| u32::try_from(c).ok());
            let function = tags
                .texts("_05")
                .first()
                .or(tags.texts("_41").first())
                .copied();
            if let (Some(kind), Some(count)) = (kind, count) {
                let counts = if name == "set_on_kill" {
                    &mut state.kills
                } else {
                    &mut state.collecting
                };
                counts.set(kind, count, function);
            }
            true
        }
        "replace_spawn" => {
            if let ([from, to], Some(area)) = (
                tags.numbers("_02").as_slice(),
                tags.texts("_69")
                    .first()
                    .and_then(|area| area.trim().parse::<u8>().ok()),
            ) && tags.values("_19").is_empty()
                && let (Ok(from), Ok(to)) = (u32::try_from(*from), u32::try_from(*to))
            {
                let word = spawn_word(
                    SPAWN_WORD_TAGS
                        .into_iter()
                        .filter(|tag| !tags.values(&format!("_{tag:02X}")).is_empty()),
                );
                state.replacements.add(Replacement {
                    area,
                    pairs: vec![(from, to)],
                    hostile: !tags.values("_08").is_empty(),
                    word,
                });
            }
            true
        }
        "set_drop" => {
            if let ([a, b, ..], Some(&chance)) =
                (tags.numbers("_02").as_slice(), tags.numbers("_0B").first())
                && let (Ok(a), Ok(b)) = (u32::try_from(*a), u32::try_from(*b))
            {
                let (creature, item) = if ctx.creatures.contains(&b) && !ctx.creatures.contains(&a)
                {
                    (b, a)
                } else {
                    (a, b)
                };
                state
                    .drops
                    .set(creature, item, u32::try_from(chance).unwrap_or(0));
            }
            true
        }
        "balance_spawn_item" => {
            state.spawn_item.set(&tags.numbers("_0B"));
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawning::Rng;

    fn map(pairs: &[(&str, Operand)]) -> BTreeMap<String, Operand> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect()
    }

    fn num(v: i32) -> Operand {
        Operand::Number(f64::from(v))
    }

    fn txt(s: &str) -> Operand {
        Operand::Text(s.to_owned())
    }

    #[test]
    fn resource_int_expanded_tags_and_spot_of() {
        assert_eq!(resource("res:17095"), "17095");
        assert_eq!(resource("RES:abc"), "abc");
        assert_eq!(resource("plain"), "plain");
        assert_eq!(int(42.0), Some(42));
        assert_eq!(int(1.5), None);
        assert_eq!(int(f64::from(i32::MAX) + 1.0), None);
        assert_eq!(int(f64::from(i32::MIN) - 1.0), None);

        let mut vars = Variables::default();
        vars.set("N", 7);
        let plain = map(&[("_01", txt("plain"))]);
        assert!(expanded_tags(&plain, &vars).is_none());
        let with_var = map(&[
            ("_01", txt("grab_+Var(N)")),
            ("_1E", Operand::List(vec![txt("t_+Var(N)"), num(1)])),
            ("_0B", txt("untouched_+Var(N)")),
        ]);
        let expanded = expanded_tags(&with_var, &vars).unwrap();
        assert_eq!(expanded.get("_01"), Some(&txt("grab_7")));
        assert_eq!(
            expanded.get("_1E"),
            Some(&Operand::List(vec![txt("t_7"), num(1)]))
        );
        assert_eq!(expanded.get("_0B"), Some(&txt("untouched_+Var(N)")));

        let mut positions = Positions::default();
        positions.define("Town", &[10, 20, 0, 2]);
        let spots = HashMap::from([("hero".to_owned(), (5, 6, 1))]);
        assert_eq!(
            spot_of(&txt("CPOS:HERO"), &positions, Some(&spots)),
            Some((5, 6, 1))
        );
        assert_eq!(spot_of(&txt("Town"), &positions, None), Some((10, 20, 2)));
        assert_eq!(
            spot_of(&Operand::List(vec![num(3), num(4)]), &positions, None),
            Some((3, 4, 0))
        );
        assert_eq!(
            spot_of(
                &Operand::List(vec![num(3), num(4), num(2)]),
                &positions,
                None
            ),
            Some((3, 4, 2))
        );
        assert_eq!(
            spot_of(&Operand::List(vec![num(3)]), &positions, None),
            None
        );
        assert_eq!(spot_of(&Operand::Bool(true), &positions, None), None);

        // Tuples and raw_spots handle single and nested lists.
        let m = map(&[
            ("_84", Operand::List(vec![num(10), num(20)])),
            (
                "_4D",
                Operand::List(vec![
                    Operand::List(vec![num(1), num(2)]),
                    Operand::List(vec![num(3), num(4)]),
                ]),
            ),
            ("_04", Operand::List(vec![txt("Missing"), txt("Town")])),
        ]);
        let t = Tags(Some(&m));
        assert_eq!(t.tuples("_84"), vec![vec![10, 20]]);
        assert_eq!(t.tuples("_4D"), vec![vec![1, 2], vec![3, 4]]);
        assert_eq!(
            t.raw_spots("_04", &positions, None),
            vec![None, Some((10, 20, 2))]
        );
        assert_eq!(t.spots("_04", &positions, None), vec![(10, 20, 2)]);
        assert_eq!(t.spot("_04", &positions, None), Some((10, 20, 2)));
    }

    #[test]
    fn condition_evaluator_covers_all_if_tags() {
        let mut state = Scripts {
            difficulty: 2,
            ..Scripts::default()
        };
        state.variables.set("Score", 0b1010);
        state.quest_bits.set(2, 5, true);
        state.items.add(99, "KeyObj");
        state.positions.define("LOC_RG_1", &[3, 4]);

        let locked = HashSet::from(["door1".to_owned(), "door2".to_owned()]);
        let party = HashSet::from(["wolf".to_owned()]);
        let carried = HashSet::from(["ring".to_owned()]);
        let facts = WorldFacts {
            party: Some(&party),
            carried: Some(&carried),
            locked: Some(&locked),
            gold: Some(500),
        };

        assert_eq!(
            Tags(None).test("type_npc_gladiator", &state, facts),
            Condition::Unknown
        );
        // Single-player _A0 holds, network _91 fails.
        assert_eq!(
            Tags(Some(&map(&[("_A0", Operand::Bool(true))]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_91", Operand::Bool(true))]))).test("x", &state, facts),
            Condition::Fail
        );
        // Difficulty tags _96.._9A.
        assert_eq!(
            Tags(Some(&map(&[("_98", Operand::Bool(true))]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_96", Operand::Bool(true))]))).test("x", &state, facts),
            Condition::Fail
        );
        // Hero type _52 with and without addon- prefix.
        assert_eq!(
            Tags(Some(&map(&[("_52", txt("TYPE_NPC_ZWERG"))]))).test(
                "addon-type_npc_zwerg",
                &state,
                facts
            ),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_52", txt("TYPE_NPC_MAGIER"))]))).test(
                "addon-type_npc_zwerg",
                &state,
                facts
            ),
            Condition::Fail
        );
        // Locked _81 (single, list, missing world facts).
        assert_eq!(
            Tags(Some(&map(&[(
                "_81",
                Operand::List(vec![txt("Door1"), txt("Door2")])
            )])))
            .test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_81", txt("OpenDoor"))]))).test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[("_81", txt("Door1"))]))).test("x", &state, WorldFacts::default()),
            Condition::Unknown
        );
        // Party _40.
        assert_eq!(
            Tags(Some(&map(&[("_40", txt("Wolf"))]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_40", txt("Bear"))]))).test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[("_40", txt("Wolf"))]))).test("x", &state, WorldFacts::default()),
            Condition::Unknown
        );
        // Held item _3A (main quest item, carried item, non-hero).
        let pairs = Operand::List(vec![
            Operand::List(vec![txt("HERO"), txt("KeyObj")]),
            Operand::List(vec![txt("hero"), txt("Ring")]),
        ]);
        assert_eq!(
            Tags(Some(&map(&[("_3A", pairs)]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_3A",
                Operand::List(vec![txt("npc"), txt("KeyObj")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        // Quest bits _9B / _9C.
        assert_eq!(
            Tags(Some(&map(&[("_9B", num(5)), ("_9C", num(6))]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_9B", num(6))]))).test("x", &state, facts),
            Condition::Fail
        );
        // Hero gold _93 (`HasGold:`): boundary (`>=`), failure (`<`), repeated thresholds,
        // empty/malformed/negative operands, and missing world facts.
        assert_eq!(
            Tags(Some(&map(&[("_93", num(500))]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", num(499))]))).test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", num(501))]))).test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_93",
                Operand::List(vec![num(100), num(500)])
            )])))
            .test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_93",
                Operand::List(vec![num(100), num(501)])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", Operand::List(Vec::new()))]))).test("x", &state, facts),
            Condition::Unknown
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", txt("500"))]))).test("x", &state, facts),
            Condition::Unknown
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", num(-1))]))).test("x", &state, facts),
            Condition::Unknown
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", Operand::Number(1.5))]))).test("x", &state, facts),
            Condition::Unknown
        );
        assert_eq!(
            Tags(Some(&map(&[("_93", num(500))]))).test("x", &state, WorldFacts::default()),
            Condition::Unknown
        );
        // Variable comparisons _48, _6D, _6E, _49, _4A and LOC_RG* DefPos test.
        let cmp = map(&[
            ("_48", Operand::List(vec![num(10), txt("Score")])),
            ("_6D", Operand::List(vec![num(9), txt("Score")])),
            ("_6E", Operand::List(vec![num(11), txt("Score")])),
            ("_49", Operand::List(vec![num(1), txt("Score")])),
            ("_4A", Operand::List(vec![num(0), txt("Score")])),
        ]);
        assert_eq!(Tags(Some(&cmp)).test("x", &state, facts), Condition::Hold);
        assert_eq!(
            Tags(Some(&map(&[(
                "_48",
                Operand::List(vec![num(10), txt("Missing")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_6D",
                Operand::List(vec![num(10), txt("Score")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_6E",
                Operand::List(vec![num(10), txt("Score")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_49",
                Operand::List(vec![num(0), txt("Score")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_4A",
                Operand::List(vec![num(1), txt("Score")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_48",
                Operand::List(vec![num(3), txt("LOC_RG_1")])
            )])))
            .test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_48",
                Operand::List(vec![num(9), txt("LOC_RG_1")])
            )])))
            .test("x", &state, facts),
            Condition::Fail
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_48",
                Operand::List(vec![num(9), txt("LOC_RG_NEW")])
            )])))
            .test("x", &state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[(
                "_FF",
                Operand::List(vec![num(1), txt("Score")])
            )])))
            .test("x", &state, facts),
            Condition::Unknown
        );

        // `expanded_tags` recurses into `Operand::List` items.
        let list_tags = map(&[(
            "_01",
            Operand::List(vec![txt("A_+Var(Score)"), txt("Plain")]),
        )]);
        let expanded = expanded_tags(&list_tags, &state.variables).unwrap();
        assert_eq!(
            expanded.get("_01"),
            Some(&Operand::List(vec![txt("A_10"), txt("Plain")]))
        );
        // `Tags::values` keeps nested lists intact instead of unpacking them.
        let nested = map(&[(
            "_02",
            Operand::List(vec![
                Operand::List(vec![num(1)]),
                Operand::List(vec![num(2)]),
            ]),
        )]);
        assert_eq!(Tags(Some(&nested)).values("_02").len(), 1);
        // `Tags::tuples` rejects mixed non-numeric lists and empty lists (`&&` not `||`).
        let mixed = map(&[("_02", Operand::List(vec![num(1), txt("bad")]))]);
        assert!(Tags(Some(&mixed)).tuples("_02").is_empty());
        let empty_list = map(&[("_02", Operand::List(Vec::new()))]);
        assert!(Tags(Some(&empty_list)).tuples("_02").is_empty());
        // Empty `_81` and `_9B` lists return `Unknown`, and multi-bit `_9B` holds when all set.
        assert_eq!(
            Tags(Some(&map(&[("_81", Operand::List(Vec::new()))]))).test("x", &state, facts),
            Condition::Unknown
        );
        assert_eq!(
            Tags(Some(&map(&[("_9B", Operand::List(Vec::new()))]))).test("x", &state, facts),
            Condition::Unknown
        );
        let mut multi_bits = state.clone();
        multi_bits.quest_bits.set(multi_bits.difficulty, 1, true);
        multi_bits.quest_bits.set(multi_bits.difficulty, 2, true);
        assert_eq!(
            Tags(Some(&map(&[("_9B", Operand::List(vec![num(1), num(2)]))]))).test(
                "x",
                &multi_bits,
                facts
            ),
            Condition::Hold
        );
        // Repeated `_48` tests (nested list of pairs) and non-`addon-` long tree name (`_52`).
        let mut pair_state = state.clone();
        pair_state.variables.set("Score2", 7);
        assert_eq!(
            Tags(Some(&map(&[(
                "_48",
                Operand::List(vec![
                    Operand::List(vec![num(10), txt("Score")]),
                    Operand::List(vec![num(7), txt("Score2")]),
                ])
            )])))
            .test("x", &pair_state, facts),
            Condition::Hold
        );
        assert_eq!(
            Tags(Some(&map(&[("_52", txt("gladiator"))]))).test("gladiator", &state, facts),
            Condition::Hold
        );
    }

    #[test]
    fn trigger_state_timers_region_entries_and_auto_save() {
        // `order` honoured across 0x0B and markers, including clearing bit 0, idempotent `|`,
        // `0x10`, and `0x0B` overwriting an earlier marker.
        let ordered = map(&[
            ("_0B", num(0x0001)),
            ("_06", Operand::Bool(true)),
            ("_07", Operand::Bool(true)),
            ("_0F", Operand::Bool(true)),
            ("_10", Operand::Bool(true)),
            (
                luau::ORDER,
                Operand::List(vec![num(0x0B), num(0x06), num(0x07), num(0x0F)]),
            ),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&ordered))), Some(0x0001));
        let set_06 = map(&[
            ("_0B", num(0x0001)),
            ("_06", Operand::Bool(true)),
            (luau::ORDER, Operand::List(vec![num(0x0B), num(0x06)])),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&set_06))), Some(0x8000));
        let idem_06 = map(&[
            ("_0B", num(0x8000)),
            ("_06", Operand::Bool(true)),
            (luau::ORDER, Operand::List(vec![num(0x0B), num(0x06)])),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&idem_06))), Some(0x8000));
        let idem_0f = map(&[
            ("_0B", num(0x0001)),
            ("_0F", Operand::Bool(true)),
            (luau::ORDER, Operand::List(vec![num(0x0B), num(0x0F)])),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&idem_0f))), Some(0x0001));
        let clear_10 = map(&[
            ("_0B", num(0x8001)),
            ("_10", Operand::Bool(true)),
            (luau::ORDER, Operand::List(vec![num(0x0B), num(0x10)])),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&clear_10))), Some(0x8000));
        let overwrite_0b = map(&[
            ("_0B", num(0x0042)),
            ("_06", Operand::Bool(true)),
            (luau::ORDER, Operand::List(vec![num(0x06), num(0x0B)])),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&overwrite_0b))), Some(0x0042));
        // Unsorted `marks` applies 0x0B first, then marks in order.
        let marks = map(&[
            ("_0B", num(0x0001)),
            ("_10", Operand::Bool(true)),
            ("_06", Operand::Bool(true)),
            (luau::MARKS, Operand::List(vec![num(0x10), num(0x06)])),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&marks))), Some(0x8000));
        // Default BTreeMap order with 0x0B and 0x26.
        let plain = map(&[
            ("_0B", num(0x8000)),
            ("_2D", Operand::Bool(true)),
            ("_26", Operand::Bool(true)),
        ]);
        assert_eq!(trigger_state(&Tags(Some(&plain))), Some(0x0001));
        assert_eq!(trigger_state(&Tags(None)), None);

        // Timers: midnight skip, due firing, and wraparound/modulo on `last` and `passed`.
        let mut timers = Timers::default();
        timers.set(1, "FireAt1", 1);
        assert!(!has_due_timer(&timers, None, 10));
        assert!(!has_due_timer(&timers, Some(10), 10));
        // Passing ONLY through midnight (1439 -> 0) does NOT fire.
        assert!(!has_due_timer(&timers, Some(1439), 0));
        assert!(has_due_timer(&timers, Some(1439), 1));
        let mut t5 = Timers::default();
        t5.set(5, "FireAt5", 5);
        assert!(has_due_timer(&t5, Some(10), 15));
        assert!(!has_due_timer(&t5, Some(2890), 14));
        assert!(has_due_timer(&t5, Some(2890), 15));
        let mut t10 = Timers::default();
        t10.set(10, "FireAt10", 10);
        assert!(!has_due_timer(&t10, Some(2890), 15));
        let mut last = Some(1439);
        let mut fired = Vec::new();
        step_timers(&mut timers, &mut last, 0, |_, t| fired.push(t.id));
        assert!(fired.is_empty());
        assert_eq!(last, Some(0));
        step_timers(&mut timers, &mut last, 1, |_, t| fired.push(t.id));
        assert_eq!(fired, vec![1]);
        // `step_timers` with `prev = 2890` (`2 * 1440 + 10`) -> `15` advances exactly 5 minutes.
        let mut last_mod = Some(2890);
        let mut fired_mod = Vec::new();
        step_timers(&mut t10, &mut last_mod, 15, |_, t| fired_mod.push(t.id));
        assert!(fired_mod.is_empty());
        let mut last_5 = Some(10);
        let mut fired_5 = Vec::new();
        step_timers(&mut t5, &mut last_5, 15, |_, t| fired_5.push(t.id));
        assert_eq!(fired_5, vec![5]);

        assert_eq!(region_entries(0), Vec::<usize>::new());
        assert_eq!(region_entries(1), vec![0]);
        assert_eq!(region_entries(3), vec![2, 0]);

        // AutoSave picks last tag among 0x16/0x1D/0x1E in `order` and rejects 0.
        let auto = map(&[
            ("_16", num(10)),
            ("_1D", num(20)),
            ("_1E", num(30)),
            (luau::ORDER, Operand::List(vec![num(0x1E), num(0x16)])),
        ]);
        assert_eq!(auto_save_number(&Tags(Some(&auto))), Some(10));
        let auto_1d = map(&[
            ("_16", num(10)),
            ("_1D", num(20)),
            ("_1E", num(30)),
            (luau::ORDER, Operand::List(vec![num(0x1E), num(0x1D)])),
        ]);
        assert_eq!(auto_save_number(&Tags(Some(&auto_1d))), Some(20));
        let auto_1e = map(&[
            ("_16", num(10)),
            ("_1D", num(20)),
            ("_1E", num(30)),
            (luau::ORDER, Operand::List(vec![num(0x16), num(0x1E)])),
        ]);
        assert_eq!(auto_save_number(&Tags(Some(&auto_1e))), Some(30));
        // When the ordered last tag is `0x1E` without a number, do not fall back to `_16`.
        let auto_1e_missing = map(&[
            ("_16", num(10)),
            ("_1E", txt("none")),
            (luau::ORDER, Operand::List(vec![num(0x16), num(0x1E)])),
        ]);
        assert_eq!(auto_save_number(&Tags(Some(&auto_1e_missing))), None);
        assert_eq!(
            auto_save_number(&Tags(Some(&map(&[("_1D", num(42))])))),
            Some(42)
        );
        assert_eq!(
            auto_save_number(&Tags(Some(&map(&[("_1D", num(0))])))),
            None
        );

        // `quest_compass` covers obj/pos, rad: prefix, `_20` cell, named DefPos, and negative guard.
        let mut qstate = Scripts::default();
        qstate.positions.define("Spot", &[50, 60, 0, -1]);
        assert_eq!(
            quest_compass(
                "quest_compass_obj",
                &Tags(Some(&map(&[(
                    "_01",
                    Operand::List(vec![txt("rad:500"), txt("Goblin")])
                )]))),
                &qstate,
                Some(12)
            ),
            Some((
                Some(12),
                Compass {
                    target: Target::Named("Goblin".into()),
                    radius: 500,
                }
            ))
        );
        assert_eq!(
            quest_compass(
                "quest_compass_pos",
                &Tags(Some(&map(&[
                    ("_20", Operand::List(vec![num(10), num(20)])),
                    ("_0B", num(12)),
                ]))),
                &qstate,
                None
            ),
            Some((
                Some(12),
                Compass {
                    target: Target::Cell(10, 20),
                    radius: COMPASS_RADIUS,
                }
            ))
        );
        assert_eq!(
            quest_compass(
                "quest_compass_pos",
                &Tags(Some(&map(&[("_01", txt("Spot"))]))),
                &qstate,
                None
            ),
            Some((
                None,
                Compass {
                    target: Target::Cell(50, 60),
                    radius: COMPASS_RADIUS,
                }
            ))
        );
        assert!(
            quest_compass(
                "quest_compass_pos",
                &Tags(Some(&map(&[("_20", Operand::List(vec![num(0), num(0)]))]))),
                &qstate,
                None
            )
            .is_some()
        );
        assert_eq!(
            quest_compass(
                "quest_compass_pos",
                &Tags(Some(&map(&[("_20", Operand::List(vec![num(-1), num(5)]))]))),
                &qstate,
                None
            ),
            None
        );
        assert_eq!(
            quest_compass(
                "quest_compass_pos",
                &Tags(Some(&map(&[("_20", Operand::List(vec![num(5), num(-1)]))]))),
                &qstate,
                None
            ),
            None
        );
    }

    #[test]
    fn state_opcodes_mutate_scripts_state_accurately() {
        let mut state = Scripts {
            difficulty: 1,
            ..Scripts::default()
        };
        let creatures = HashSet::from([76_u32, 77]);
        let spots = HashMap::from([("hero".to_owned(), (20, 30, 1))]);
        let mut rng = Rng::of(1, 2, 3);

        let mut run = |state: &mut Scripts,
                       name: &str,
                       m: BTreeMap<String, Operand>,
                       running: Option<u32>| {
            let mut ctx = OpcodeContext {
                creatures: &creatures,
                spots: Some(&spots),
                running_quest: running,
                rng: &mut rng,
            };
            apply_state_opcode(name, &Tags(Some(&m)), state, &mut ctx)
        };

        assert!(!run(&mut state, "unknown_op", map(&[]), None));

        // Variables: set, copy, bit set/unset, HeroQBit, inc (with overflow/negative guard), dec, rnd.
        assert!(run(
            &mut state,
            "set_var",
            map(&[("_01", txt("A")), ("_0B", num(5))]),
            None
        ));
        assert_eq!(state.variables.get("A"), Some(5));
        assert!(run(
            &mut state,
            "set_var",
            map(&[("_01", Operand::List(vec![txt("B"), txt("A")]))]),
            None
        ));
        assert_eq!(state.variables.get("B"), Some(5));
        assert!(run(
            &mut state,
            "set_var_bit",
            map(&[
                ("_01", txt("Mask")),
                ("_0B", Operand::List(vec![num(2), num(2)]))
            ]),
            None
        ));
        assert_eq!(state.variables.get("Mask"), Some(4));
        // Setting an already-set bit keeps it set (`|` not `^`).
        assert!(run(
            &mut state,
            "set_var_bit",
            map(&[("_01", txt("Mask")), ("_0B", num(2))]),
            None
        ));
        assert_eq!(state.variables.get("Mask"), Some(4));
        assert!(run(
            &mut state,
            "unset_var_bit",
            map(&[("_01", txt("Mask")), ("_0B", num(2))]),
            None
        ));
        assert_eq!(state.variables.get("Mask"), Some(0));
        assert!(run(
            &mut state,
            "set_var_bit",
            map(&[("_01", txt("HeroQBit")), ("_0B", num(3))]),
            None
        ));
        assert!(state.quest_bits.holds(1, 3));
        assert!(run(
            &mut state,
            "unset_var_bit",
            map(&[("_01", txt("HeroQBit")), ("_0B", num(3))]),
            None
        ));
        assert!(!state.quest_bits.holds(1, 3));
        assert!(run(
            &mut state,
            "inc_var",
            map(&[("_01", txt("A")), ("_0B", num(3))]),
            None
        ));
        assert_eq!(state.variables.get("A"), Some(8));
        assert!(run(
            &mut state,
            "inc_var",
            map(&[("_01", txt("A")), ("_0B", num(-5))]),
            None
        ));
        assert_eq!(state.variables.get("A"), Some(8));
        assert!(run(
            &mut state,
            "dec_var",
            map(&[("_01", txt("A")), ("_0B", num(3))]),
            None
        ));
        assert_eq!(state.variables.get("A"), Some(5));
        assert!(run(&mut state, "dec_var", map(&[("_01", txt("A"))]), None));
        assert_eq!(state.variables.get("A"), Some(4));
        assert!(run(
            &mut state,
            "dec_var",
            map(&[("_01", txt("NewZero"))]),
            None
        ));
        assert_eq!(state.variables.get("NewZero"), Some(0));
        let mut saw_above_low = false;
        for _ in 0..16 {
            assert!(run(
                &mut state,
                "rnd_var",
                map(&[
                    ("_01", txt("Roll")),
                    ("_0B", Operand::List(vec![num(10), num(12)]))
                ]),
                None
            ));
            let val = state.variables.value("Roll");
            assert!((10..=12).contains(&val));
            saw_above_low |= val > 10;
        }
        assert!(saw_above_low);
        assert!(run(
            &mut state,
            "rnd_var",
            map(&[
                ("_01", txt("RollZero")),
                ("_0B", Operand::List(vec![num(0), num(0)]))
            ]),
            None
        ));
        assert_eq!(state.variables.get("RollZero"), Some(0));
        assert!(run(
            &mut state,
            "rnd_var",
            map(&[
                ("_01", txt("RollEmpty")),
                ("_0B", Operand::List(vec![num(5), num(4)]))
            ]),
            None
        ));
        assert_eq!(state.variables.get("RollEmpty"), None);

        // Quest book, chapter, untrigger, compasses.
        state.quests.trigger(12, &mut |_| true);
        assert!(run(
            &mut state,
            "quest_book",
            map(&[
                ("_01", txt("res:17095")),
                ("_0B", Operand::List(vec![num(12), num(0)]))
            ]),
            Some(12)
        ));
        assert!(run(
            &mut state,
            "set_quest_info",
            map(&[("_0B", num(4))]),
            Some(12)
        ));
        assert!(run(
            &mut state,
            "quest_compass_obj",
            map(&[("_01", Operand::List(vec![txt("rad:500"), txt("Goblin")]))]),
            Some(12)
        ));
        assert!(run(
            &mut state,
            "quest_compass_pos",
            map(&[("_0B", Operand::List(vec![num(100), num(200), num(12)]))]),
            None
        ));
        assert!(run(
            &mut state,
            "un_trigger_quest",
            map(&[("_0B", num(12))]),
            None
        ));

        // DefPos, map icon, pools, hiding places, mouse event.
        assert!(run(
            &mut state,
            "def_pos",
            map(&[
                ("_01", txt("P1")),
                ("_0B", Operand::List(vec![num(50), num(60), num(0)]))
            ]),
            None
        ));
        assert!(run(
            &mut state,
            "def_pos",
            map(&[("_01", Operand::List(vec![txt("P2"), txt("P1")]))]),
            None
        ));
        assert_eq!(state.positions.get("P2"), Some(&[50, 60, 0, -1][..]));
        assert!(run(
            &mut state,
            "set_map_icon",
            map(&[("_0B", Operand::List(vec![num(10), num(20), num(5)]))]),
            None
        ));
        assert_eq!(state.map_places.0.len(), 1);
        assert!(run(
            &mut state,
            "add_pool_pos",
            map(&[
                ("_01", txt("Pool")),
                ("_0B", Operand::List(vec![num(11), num(22)]))
            ]),
            None
        ));
        state.variables.set("StashCount", 1);
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_01", Operand::List(vec![txt("Cursor"), txt("Pool")])),
                ("_1D", txt("OnOpen")),
                ("_1E", txt("StashCount")),
                (
                    luau::ORDER,
                    Operand::List(vec![num(0x01), num(0x01), num(0x1D), num(0x1E)]),
                ),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 1);
        // Non-order `make_hiding_place` with numeric operand, explicit count, and count == 0 guard.
        assert!(run(
            &mut state,
            "add_pool_pos",
            map(&[
                ("_01", txt("Pool2")),
                ("_0B", Operand::List(vec![num(33), num(44)]))
            ]),
            None
        ));
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_01", Operand::List(vec![num(99), txt("Pool2")])),
                ("_1D", txt("Open2")),
                ("_0B", num(1)),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 2);
        assert_eq!(state.stashes.0[1].text, "99");
        // Multiple `_1D`/`_1E` entries in `order` exercise `i1d += 1` and `i1e += 1`.
        assert!(run(
            &mut state,
            "add_pool_pos",
            map(&[
                ("_01", txt("Pool3")),
                ("_0B", Operand::List(vec![num(55), num(66)]))
            ]),
            None
        ));
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_1D", Operand::List(vec![txt("Cur3"), txt("Pool3")])),
                ("_1E", Operand::List(vec![txt("Open3"), txt("StashCount")])),
                (
                    luau::ORDER,
                    Operand::List(vec![num(0x1D), num(0x1D), num(0x1E), num(0x1E)]),
                ),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 3);
        assert_eq!(state.stashes.0[2].text, "Cur3");
        // Count 0 or wrong name count lays no stash.
        assert!(run(
            &mut state,
            "add_pool_pos",
            map(&[
                ("_01", txt("Pool4")),
                ("_0B", Operand::List(vec![num(77), num(88)]))
            ]),
            None
        ));
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_01", Operand::List(vec![txt("Cur0"), txt("Pool4")])),
                ("_1D", txt("Open0")),
                ("_0B", num(0)),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 3);
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_01", Operand::List(vec![txt("CurBad"), txt("Pool4")])),
                ("_0B", num(1)),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 3);
        // Omitted `_0B` (`count == -1`) with only 3 names must not read `names[3]`, and explicit
        // `_0B` with 4 names must not overwrite count from the 4th name.
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_01", Operand::List(vec![txt("CurNoB"), txt("Pool4")])),
                ("_1D", txt("OpenNoB")),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 3);
        assert!(run(
            &mut state,
            "make_hiding_place",
            map(&[
                ("_01", Operand::List(vec![txt("Cur4"), txt("Pool4")])),
                ("_1D", txt("Open4")),
                ("_1E", txt("StashCount")),
                ("_0B", num(1)),
            ]),
            None
        ));
        assert_eq!(state.stashes.0.len(), 3);
        assert!(run(
            &mut state,
            "mouse_event",
            map(&[
                ("_04", txt("P1")),
                ("_41", txt("ClickFn")),
                ("_1E", txt("Label")),
                ("_10", Operand::Bool(true)),
                ("_66", Operand::Bool(true)),
                ("_0C", Operand::List(vec![num(1), num(2)])),
                ("_0D", Operand::List(vec![num(3), num(4)])),
            ]),
            None
        ));

        // Base triggers, timers, kill/collect counters, replace_spawn, set_drop, balance_spawn_item.
        assert!(run(
            &mut state,
            "set_base_trigger",
            map(&[
                ("_01", txt("Gate")),
                ("_0C", Operand::List(vec![num(10), num(10)])),
                ("_0D", Operand::List(vec![num(12), num(12)])),
            ]),
            None
        ));
        assert_eq!(state.triggers.at((11, 11), 0), Some("Gate"));
        // Ordered `set_base_trigger` with both `0x0C` and `0x04` spans both corners.
        assert!(run(
            &mut state,
            "set_base_trigger",
            map(&[
                ("_01", txt("OrdGate")),
                ("_0C", Operand::List(vec![num(40), num(40)])),
                ("_04", Operand::List(vec![num(44), num(44)])),
                (luau::ORDER, Operand::List(vec![num(0x0C), num(0x04)])),
            ]),
            None
        ));
        assert_eq!(state.triggers.at((42, 42), 0), Some("OrdGate"));
        assert!(run(
            &mut state,
            "del_base_trigger",
            map(&[
                ("_01", txt("Gate")),
                ("_0C", Operand::List(vec![num(10), num(10)])),
            ]),
            None
        ));
        assert_eq!(state.triggers.at((11, 11), 0), None);

        assert!(run(
            &mut state,
            "set_timer",
            map(&[("_01", txt("Tick")), ("_0B", num(7)), ("_38", num(5))]),
            None
        ));
        assert_eq!(state.timers.list().len(), 1);
        assert!(run(&mut state, "del_timer", map(&[("_0B", num(7))]), None));
        assert!(state.timers.list().is_empty());

        assert!(run(
            &mut state,
            "set_on_kill",
            map(&[("_02", num(76)), ("_0B", num(3)), ("_05", txt("Killed3"))]),
            None
        ));
        assert!(run(
            &mut state,
            "set_on_collect",
            map(&[("_02", num(1712)), ("_0B", num(2)), ("_41", txt("Got2"))]),
            None
        ));
        assert_eq!(state.kills.entries().collect::<Vec<_>>(), vec![(76, 3)]);
        assert_eq!(
            state.collecting.entries().collect::<Vec<_>>(),
            vec![(1712, 2)]
        );
        assert!(run(
            &mut state,
            "replace_spawn",
            map(&[
                ("_02", Operand::List(vec![num(76), num(77)])),
                ("_69", txt("5")),
                ("_08", Operand::Bool(true)),
                ("_12", Operand::Bool(true)),
            ]),
            None
        ));
        let replaced = state.replacements.fill(
            5,
            &crate::spawning::Fill {
                per_area: (1, 1, 100),
                entries: vec![crate::spawning::Entry {
                    creature: 76,
                    weight: 10,
                    hostile: false,
                }],
                hostile: false,
                word: 0,
            },
        );
        assert_eq!(replaced.entries[0].creature, 77);
        assert!(replaced.entries[0].hostile);
        assert_ne!(replaced.word, 0);
        // Without `_08` and spawn-word tags, `replace_spawn` produces non-hostile and word 0.
        assert!(run(
            &mut state,
            "replace_spawn",
            map(&[
                ("_02", Operand::List(vec![num(76), num(77)])),
                ("_69", txt("6")),
            ]),
            None
        ));
        let peaceful = state.replacements.fill(
            6,
            &crate::spawning::Fill {
                per_area: (1, 1, 100),
                entries: vec![crate::spawning::Entry {
                    creature: 76,
                    weight: 10,
                    hostile: true,
                }],
                hostile: true,
                word: 0x10,
            },
        );
        assert!(!peaceful.entries[0].hostile);
        assert_eq!(peaceful.word, 0);
        // SetDrop swaps when second id is a creature and first is an item, but keeps order when
        // both are creatures (`&&` not `||`).
        assert!(run(
            &mut state,
            "set_drop",
            map(&[
                ("_02", Operand::List(vec![num(1712), num(76)])),
                ("_0B", num(100))
            ]),
            None
        ));
        assert!(state.drops.of(76).any(|(item, _)| item == 1712));
        assert!(run(
            &mut state,
            "set_drop",
            map(&[
                ("_02", Operand::List(vec![num(76), num(77)])),
                ("_0B", num(50))
            ]),
            None
        ));
        assert!(state.drops.of(76).any(|(item, _)| item == 77));
        assert!(state.drops.of(77).next().is_none());
        assert!(run(
            &mut state,
            "balance_spawn_item",
            map(&[("_0B", Operand::List(vec![num(1), num(2), num(3)]))]),
            None
        ));
    }
}
