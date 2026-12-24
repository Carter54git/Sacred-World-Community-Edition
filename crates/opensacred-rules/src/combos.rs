//! A hero's combos (docs/re/arts.md, "A hero's combos"): the four that every hero has, their
//! steps (an art and its level each), their time, speed and regeneration, what each step of one
//! that runs is made on ([`step_target`]), and what a combat master asks for making one.
//! `opensacred-game` keeps them and runs them in play (`combos`, #1531) and
//! shows them (`combos_page`, `art_slots`).

use opensacred_data::tables::Arts as Tables;

use crate::arts;
use crate::minds::Spot;

/// The combos a hero has, made empty by its stats' constructor (`0x55E1B0`), and the first's id
/// (`0x200` and the index).
pub const COMBOS: usize = 4;
pub const FIRST: u16 = 0x200;
/// The steps of a combo.
pub const STEPS: usize = 4;
/// The least time of a combo (`0x5813D0`: below 0.001 it is held at 1.0).
const LEAST_TIME: f32 = 0.001;
/// What a step changed costs at a master by its level (`0x4D2770`).
const PRICE_PER_LEVEL: u32 = 100;

/// What a step changed to the level `level` costs at a master (`0x4D2770`): [`PRICE_PER_LEVEL`]
/// times its level.
pub fn step_price(level: u16) -> u32 {
    PRICE_PER_LEVEL * u32::from(level)
}
/// The Daemon's arts of the kind 2 that keep their step's creature (`0x4FE870`).
pub const KEEP_THEIR_CREATURE: [u16; 5] = [1094, 1097, 1098, 1099, 1100];
/// The class of `Creature.pak`'s animals, and a step's score's three parts (`0x4FE870`).
const ANIMALS: u8 = 6;
const SCORE: u32 = 5;
const LEVELS_WITHIN: u32 = 5;
/// The share of a step's clip in play below which the runner gives the next step (the double
/// `0x890F38`, `0x4FE9BE`).
const RUNNER_LEFT: f32 = 0.3;
/// The seconds of a cast's clip below which, once it acted, the cast calls the runner (the double
/// `0x890C58`, `0x51D61F`).
const CAST_LEFT: f32 = 0.5;
/// The Wood Elf's multi-shot, whose step the runner passes whatever its clip (`0x4FE9CD`).
const MULTI_SHOT: u16 = 1005;

/// A creature's score for a combo's step of the kind 1 whose own creature the hero may not strike
/// (`0x4FE870` at `0x4FEA68`–`0x4FEF73`; docs/re/arts.md, "A combo's run", #3433): 5 for one not
/// of `Creature.pak`'s class 6, the animals; 5 for one nearer the hero than the best so far, the
/// step's creature first, `nearer`; 5 for one whose level is within 5 of the hero's, 5 apart
/// counting (`0x4FEC58`).
pub fn step_score(class: u8, nearer: bool, (level, hero_level): (u32, u32)) -> u32 {
    let mut score = 0;
    if class != ANIMALS {
        score += SCORE;
    }
    if nearer {
        score += SCORE;
    }
    if level.abs_diff(hero_level) <= LEVELS_WITHIN {
        score += SCORE;
    }
    score
}

/// A creature of the hero's list of hostiles for a combo's step (`0xAD3CE0`, nearest first, 55 at
/// most, as his look's last pass left it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listed<T> {
    /// The creature.
    pub id: T,
    /// Its place on the ground's plane.
    pub at: Spot,
    /// Whether it is alive (`0x549080`): one that died since the look's last pass is not.
    pub alive: bool,
    /// Whether the hero may strike it, alive and hostile to him (`0x549000`).
    pub strikes: bool,
    /// Its `Creature.pak` class.
    pub class: u8,
    /// Its level.
    pub level: u32,
}

/// What a combo's step is made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim<T> {
    /// Its art on the creature, or on the hero himself, at the order's point where `true`.
    On(T, bool),
    /// Its order refused by the launch test, so that the next step is given at the next update
    /// (`0x4FD488`–`0x4FD4AB`).
    Refused,
}

/// The order of the step's art `art` of the kind of target `launch`, the hero `hero` at `here` of
/// the level `level`, the run's creature `target` and whether its first step was `given`, of his
/// list `listed` and the bodies `dead` about him, nearest first, `reaches` a straight way from him
/// (docs/re/arts.md, "A hero's combos"). Each step on a creature takes the order's point.
///
/// The first step is the order's (`0x542B5B`), on its creature as the launch test takes it
/// (`0x51D840`): the kind 1 and the jumps on one he may strike, the kind 4 on a body, else
/// refused; the kind 0 on one he may strike, else at the point; the kind 3 at the point; a boon
/// and the kinds 2 and 5 on the hero, save the kind 2 on a friend alive (`0x5490B0`), as the next
/// ones (docs/decisions/arts.md, "Combo's self-boon after a kill").
///
/// The next ones take their creature anew by the art's kind (`0x4FE870`, from `0x4FEA68`):
///
/// - a boon, and the kinds 2 and 5, the hero himself, but the kind 2 on a friend alive
///   (`0x4FEF12`–`0x4FEF6D`) and the Daemon's arts that keep their creature
///   ([`KEEP_THEIR_CREATURE`]); the kind 3 the order's point (docs/decisions/arts.md, "Combo's
///   self-boon after a kill");
/// - a jump ([`arts::JUMPS`]), another always: the first of the list other than the step's
///   creature that he may strike and reaches;
/// - the kind 1 keeps a creature he may strike; else, of the list, the first of the highest score
///   among those he may strike ([`step_score`]), its nearness against the best so far, the step's
///   creature first (`0x4FEB85`–`0x4FEC8B`);
/// - the kind 4 keeps a body, else takes the first of the list not alive (`0x4FEABA`);
/// - the kind 0 keeps a creature he may strike, else the order's point.
///
/// None where a jump, the kind 1 or the kind 4 finds none: the combo ends.
pub fn step_target<T: Copy + PartialEq>(
    (art, launch): (u16, Option<u8>),
    (hero, here, level): (T, Spot, u32),
    (target, given): (Option<T>, bool),
    (listed, dead): (&[Listed<T>], &[(T, Spot)]),
    reaches: impl Fn(Spot) -> bool,
) -> Option<Aim<T>> {
    use arts::Style;
    let style = arts::style(art);
    let own = target.filter(|&target| target != hero);
    let strikes = |id: T| listed.iter().any(|l| l.id == id && l.strikes);
    let friend = |id: T| listed.iter().any(|l| l.id == id && l.alive && !l.strikes);
    let body =
        |id: T| dead.iter().any(|&(e, _)| e == id) || listed.iter().any(|l| l.id == id && !l.alive);
    let known = |id: T| {
        listed
            .iter()
            .map(|l| (l.id, l.at))
            .chain(dead.iter().copied())
            .find(|&(e, _)| e == id)
            .map(|(_, at)| at)
    };
    if matches!(
        style,
        Some(
            Style::Boon
                | Style::Frenzy
                | Style::Bolts
                | Style::Glance
                | Style::Changeling
                | Style::Dash
        )
    ) || matches!(launch, Some(2 | 5))
    {
        if launch == Some(2)
            && let Some(own) = own
            && (KEEP_THEIR_CREATURE.contains(&art) || friend(own))
        {
            return Some(Aim::On(own, true));
        }
        return Some(Aim::On(hero, style == Some(Style::Dash)));
    }
    if !given {
        return Some(match launch {
            Some(3) => Aim::On(hero, true),
            Some(4) => own
                .filter(|&own| body(own))
                .map_or(Aim::Refused, |own| Aim::On(own, true)),
            Some(1) => own
                .filter(|&own| strikes(own))
                .map_or(Aim::Refused, |own| Aim::On(own, true)),
            _ => Aim::On(own.filter(|&own| strikes(own)).unwrap_or(hero), true),
        });
    }
    if arts::JUMPS.contains(&art) {
        return listed
            .iter()
            .find(|l| Some(l.id) != own && l.strikes && reaches(l.at))
            .map(|l| Aim::On(l.id, true));
    }
    match launch {
        Some(3) => Some(Aim::On(hero, true)),
        Some(4) => match own.filter(|&own| body(own)) {
            Some(own) => Some(Aim::On(own, true)),
            None => listed
                .iter()
                .find(|l| Some(l.id) != own && !l.alive)
                .map(|l| Aim::On(l.id, true)),
        },
        Some(1) => match own.filter(|&own| strikes(own)) {
            Some(own) => Some(Aim::On(own, true)),
            None => {
                let from = |at: Spot| (at - here).length();
                // The best so far, its score from −1, the step's creature's place first: each
                // later one earns the nearness against it alone.
                let mut best: Option<(T, u32)> = None;
                let mut best_d = own.and_then(known).map_or(f32::INFINITY, from);
                for l in listed.iter().filter(|l| l.strikes) {
                    let d = from(l.at);
                    let score = step_score(l.class, d < best_d, (l.level, level));
                    if best.is_none_or(|(_, best)| score > best) {
                        best = Some((l.id, score));
                        best_d = d;
                    }
                }
                best.map(|(id, _)| Aim::On(id, true))
            }
        },
        _ => Some(Aim::On(
            own.filter(|&own| strikes(own)).unwrap_or(hero),
            true,
        )),
    }
}

/// Whether the combo's runner (`0x4FE870`) gives the next step at this run of a step's art `art`
/// in play: only once it has acted, its executor's runs after the act calling the runner, and
/// then where less than 0.3 of its clip's loop in play is left, `left`, or the art is the
/// multi-shot, or the standing slot is in play, `standing` (`0x4FE9BE` to `0x4FE9DF`).
/// A cast, `cast_left` the seconds of its clip left, calls the runner only below 0.5 s
/// (`0x51D61F`–`0x51D63F`; docs/re/arts.md, "A hero's combos").
pub fn next_step_due(
    acted: bool,
    left: f32,
    art: u16,
    standing: bool,
    cast_left: Option<f32>,
) -> bool {
    acted
        && cast_left.is_none_or(|seconds| seconds < CAST_LEFT)
        && (left < RUNNER_LEFT || art == MULTI_SHOT || standing)
}

/// A combo's step: its art and the level it makes it at, the art's with its bonus as the step took
/// it (`0x580A10`, `u16` up to 510).
pub type Step = Option<(u16, u16)>;

/// A hero's combo (the stats' list at `+0x10E`, entries of 38 bytes).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Combo {
    /// Its id, `0x200` and its index (`+0`).
    pub id: u16,
    /// Its four steps (`+2`, `+0x12`).
    pub steps: [Step; STEPS],
    /// Its time (`+0x1A`), its regeneration's speed (`+0x1E`) and the time regenerated, counting
    /// up (`+0x22`).
    pub time: f32,
    pub speed: f32,
    pub regenerated: f32,
}

impl Combo {
    /// The combo of the index `index` as a new hero has it (`0x55E1B0`): no steps, its time 1.0.
    pub fn empty(index: u16) -> Self {
        Self {
            id: FIRST + index,
            steps: [None; STEPS],
            time: 1.0,
            speed: 1.0,
            regenerated: 0.0,
        }
    }

    /// Sets its steps (`0x5813D0`): its time 1.0 plus each step's time at its level from the arts'
    /// tables (`0x4D1C00`, `0x4D25C0`), 1.0 where that comes below 0.001; its speed 1.0 and its
    /// regeneration from 0.
    pub fn set(&mut self, steps: [Step; STEPS], tables: &Tables) {
        self.steps = steps;
        let sum: f64 = steps
            .iter()
            .flatten()
            .map(|&(art, level)| arts::time(tables, art, u32::from(level)).unwrap_or(0.0))
            .sum();
        let time = narrow(1.0 + sum);
        self.time = if time < LEAST_TIME { 1.0 } else { time };
        self.speed = 1.0;
        self.regenerated = 0.0;
    }

    /// The steps that hold an art.
    pub fn held_steps(&self) -> usize {
        self.steps.iter().flatten().count()
    }

    /// Its speed from the hero's regenerations (docs/re/arts.md): 1 plus the mean over its arts of
    /// their attribute over 100, `magic` for a spell (an id below 1000) and `physical` for a
    /// weapon art; 1.0 without an art.
    pub fn speed_of(&self, magic: f32, physical: f32) -> f32 {
        let attributes: Vec<f32> = self
            .steps
            .iter()
            .flatten()
            .map(|&(art, _)| if art < 1000 { magic } else { physical })
            .collect();
        if attributes.is_empty() {
            return 1.0;
        }
        let count = f32::from(u16::try_from(attributes.len()).unwrap_or(u16::MAX));
        1.0 + attributes.iter().sum::<f32>() / count / 100.0
    }

    /// Whether it is ready (`0x581A60`): its time regenerated.
    pub fn ready(&self) -> bool {
        self.regenerated >= self.time
    }

    /// The share of its time regenerated (`0x581A20`), held at 1.
    pub fn share(&self) -> f32 {
        if self.time <= 0.0 {
            1.0
        } else {
            (self.regenerated / self.time).clamp(0.0, 1.0)
        }
    }

    /// Its regeneration on by `seconds` at its speed while it is below its time (`0x562730`),
    /// which its last tick may pass (**seen**: 24.01 s of 24).
    pub fn regenerate(&mut self, seconds: f32) {
        if self.regenerated < self.time {
            self.regenerated += seconds * self.speed;
        }
    }

    /// The time its tooltip gives (`0x581550`, the mode 3): its time over its speed, its time
    /// alone where its speed is 0.
    pub fn shown_time(&self) -> f32 {
        if self.speed == 0.0 {
            self.time
        } else {
            self.time / self.speed
        }
    }
}

/// A use of an art while a combo runs or its mark holds (`0x562470`, its combos' branch, the
/// art's time `time`): the running combo's regeneration, `running` its index, back to 0, then
/// every combo's less the time, held within 0 and its time; the arts' own regeneration does not
/// start (**seen**).
pub fn used(combos: &mut [Combo], running: Option<usize>, time: f32) {
    for (index, combo) in combos.iter_mut().enumerate() {
        if running == Some(index) {
            combo.regenerated = 0.0;
        }
        combo.regenerated = (combo.regenerated - time).max(0.0).min(combo.time);
    }
}

/// A yellow potion's cocktail (`0x562470` with the kind 3 and the time −40 times its per
/// cent): every combo's regeneration set to `factor` times its time, held at its time,
/// `factor` its size's cocktail of the balance over the difficulty's `PotionDiv`
/// ([`crate::potions::Drink::Refills`]); no share of 100 is taken, so that every cocktail of
/// the installation's balance, 120 at least over 5 at most, fills every combo.
pub fn refilled(combos: &mut [Combo], factor: f32) {
    for combo in combos {
        combo.regenerated = (factor * combo.time).min(combo.time);
    }
}

/// A hero's four combos as its stats' constructor makes them.
pub fn new_hero() -> [Combo; COMBOS] {
    std::array::from_fn(|index| Combo::empty(u16::try_from(index).unwrap_or(0)))
}

/// The index among a hero's combos of the combo `id`, none for another art.
pub fn index_of(id: u16) -> Option<usize> {
    id.checked_sub(FIRST)
        .map(usize::from)
        .filter(|&index| index < COMBOS)
}

/// What a combat master asks for making the steps `new` of a combo whose steps are `old`
/// (`0x6D23E0`): the steps that hold an art times the sum over the steps changed, by their art or
/// their level (`0x6D1F80`), of 100 times their level.
pub fn cost(old: &[Step; STEPS], new: &[Step; STEPS]) -> u32 {
    let held = u32::try_from(new.iter().flatten().count()).unwrap_or(0);
    let changed: u32 = old
        .iter()
        .zip(new)
        .filter(|(old, new)| old != new)
        .filter_map(|(_, new)| *new)
        .map(|(_, level)| step_price(level))
        .sum();
    held * changed
}

/// Whether a master's button lights and its total shows as affordable: a step holds an art and
/// the master makes the combo at the gold ([`makes`]). The original's (`0x6D26D0`) lights them
/// with the gold equal to the cost too, where a press makes nothing (docs/decisions/arts.md,
/// "Combat master's button lit where a press makes the combo").
pub fn affordable(new: &[Step; STEPS], cost: u32, gold: u32) -> bool {
    new.iter().any(Option::is_some) && makes(cost, gold)
}

/// Whether the master makes the combo (`0x6D22A0`): the gold above the cost, strictly (**seen**);
/// the original's button lights at equal gold too, where a press makes nothing, and ours does not
/// ([`affordable`]).
pub fn makes(cost: u32, gold: u32) -> bool {
    gold > cost
}

/// A float of the original's stores to an `f32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a combo's time, a few hundred seconds, rounded to the f32 the original stores"
)]
fn narrow(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_first_step_takes_the_orders_creature_and_the_next_their_own_by_their_kind() {
        let (hero, foe, boar, far, body) = (1, 2, 3, 4, 5);
        let mut target = Some(foe);
        let mut given = false;
        let on = |id| Some(Aim::On(id, true));
        let listed = |id, x, alive: bool, class, level| Listed {
            id,
            at: Spot::new(x, 0.0),
            alive,
            strikes: alive,
            class,
            level,
        };
        // The hero of level 1: the goblin of the order, a boar nearer, a goblin farther.
        let list = [
            listed(boar, 20.0, true, 6, 2),
            listed(foe, 30.0, true, 2, 1),
            listed(far, 90.0, true, 2, 1),
        ];
        let dead = [(body, Spot::new(10.0, 0.0))];
        let here = (hero, Spot::new(0.0, 0.0), 1);
        let all = |_: Spot| true;
        let aim = |art, run: (Option<u32>, bool), list: &[Listed<u32>], dead: &[(u32, Spot)]| {
            step_target(art, here, run, (list, dead), all)
        };

        // The first step: the order's creature and point, as the launch test takes them; a jump
        // at the clicked goblin, the boar nearer.
        let run = (target, given);
        assert_eq!(aim((1003, Some(1)), run, &list, &dead), on(foe));
        assert_eq!(aim((1071, Some(1)), run, &list, &dead), on(foe));
        assert_eq!(aim((1034, Some(4)), run, &list, &dead), Some(Aim::Refused));
        assert_eq!(aim((1071, Some(0)), run, &list, &dead), on(foe));
        assert_eq!(
            aim((1082, Some(5)), run, &list, &dead),
            Some(Aim::On(hero, false))
        );
        target = Some(body);
        let run = (target, given);
        assert_eq!(aim((1071, Some(1)), run, &list, &dead), Some(Aim::Refused));
        assert_eq!(aim((1034, Some(4)), run, &list, &dead), on(body));
        assert_eq!(aim((1071, Some(0)), run, &list, &dead), on(hero));
        assert_eq!(
            aim((1003, Some(1)), (None, given), &list, &dead),
            Some(Aim::Refused)
        );

        // The next steps take theirs anew: the kind 1 keeps a creature it may strike, a boon
        // the hero.
        given = true;
        target = Some(foe);
        let run = (target, given);
        assert_eq!(aim((1071, Some(1)), run, &list, &dead), on(foe));
        assert_eq!(
            aim((1082, Some(5)), run, &list, &dead),
            Some(Aim::On(hero, false))
        );
        // The jumps take another always, the first reached of the list.
        assert_eq!(aim((1003, Some(1)), run, &list, &dead), on(boar));
        assert_eq!(
            step_target((1003, Some(1)), here, run, (&list, &dead), |at| at.x > 50.0),
            on(far)
        );
        assert_eq!(aim((1003, Some(1)), run, &list[1..2], &dead), None);
        // Its creature dead, 10 away: none nearer than it; the boar first, 5 (the level), then
        // the goblin 5 + 5 above it, and the farther goblin's tie keeps it.
        let run = (Some(body), given);
        assert_eq!(aim((1071, Some(1)), run, &list, &dead), on(foe));
        // The nearer goblin of level 20: the farther one's level wins it.
        let far_level = [list[0], listed(foe, 30.0, true, 2, 20), list[2]];
        assert_eq!(aim((1071, Some(1)), run, &far_level, &dead), on(far));
        // Its creature dead 95 away: the boar first, nearer than it, 5 + 5; the goblins after it
        // earn no nearness against the boar, 5 and 5 + 5, neither above.
        let dead_far = [(body, Spot::new(95.0, 0.0))];
        assert_eq!(aim((1071, Some(1)), run, &far_level, &dead_far), on(boar));
        // None to strike: the combo ends.
        assert_eq!(aim((1071, Some(1)), run, &[], &dead), None);
        // Its creature gone: a search, the boar first.
        assert_eq!(
            aim((1071, Some(1)), (Some(9), given), &list, &dead),
            on(boar)
        );
        // The kind 4 keeps a body, else takes the first of the list dead since its look.
        assert_eq!(aim((1034, Some(4)), run, &list, &dead), on(body));
        let run = (Some(foe), given);
        assert_eq!(aim((1034, Some(4)), run, &list, &dead), None);
        let died = [list[0], list[1], listed(far, 90.0, false, 2, 1)];
        assert_eq!(aim((1034, Some(4)), run, &died, &dead), on(far));
        // The kind 2 the hero, but the Daemon's 1094 keeps its creature.
        assert_eq!(
            aim((1071, Some(2)), run, &list, &dead),
            Some(Aim::On(hero, false))
        );
        assert_eq!(aim((1094, Some(2)), run, &list, &dead), on(foe));
        // The kind 0 keeps a creature it may strike, else the order's point.
        assert_eq!(aim((1071, Some(0)), run, &list, &dead), on(foe));
        assert_eq!(
            aim((1071, Some(0)), (Some(body), given), &list, &dead),
            on(hero)
        );
    }

    #[test]
    fn the_next_step_comes_after_the_act_with_less_than_0_3_left() {
        use super::next_step_due;
        assert!(!next_step_due(false, 0.2, 1059, false, None));
        assert!(!next_step_due(true, 0.31, 1059, false, None));
        assert!(!next_step_due(true, 0.3, 1059, false, None));
        assert!(next_step_due(true, 0.29, 1059, false, None));
        assert!(next_step_due(true, 0.9, 1005, false, None));
        assert!(next_step_due(true, 0.9, 1059, true, None));
        assert!(!next_step_due(false, 0.9, 1059, true, None));
        assert!(!next_step_due(true, 0.25, 7, false, Some(0.6)));
        assert!(next_step_due(true, 0.25, 7, false, Some(0.4)));
        assert!(!next_step_due(true, 0.35, 7, false, Some(0.4)));
        assert!(!next_step_due(true, 0.35, 7, false, Some(0.5)));
        assert!(!next_step_due(true, 0.2, 7, false, Some(0.5)));
    }

    #[test]
    fn a_steps_score_counts_a_non_animal_a_nearer_one_and_a_near_level() {
        use super::step_score;
        assert_eq!(step_score(2, true, (10, 12)), 15);
        assert_eq!(step_score(6, true, (10, 12)), 10);
        assert_eq!(step_score(2, false, (10, 12)), 10);
        assert_eq!(step_score(2, true, (10, 15)), 15);
        assert_eq!(step_score(2, true, (10, 16)), 10);
        assert_eq!(step_score(2, true, (16, 10)), 10);
        assert_eq!(step_score(6, false, (1, 30)), 0);
    }

    use opensacred_data::tables::WeaponArt;

    use super::*;

    fn tables() -> Tables {
        let art = |id: u16, base: f32, step: f32| WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [base, step],
            distance: 0,
            launch: 0,
            factor: [0.0; 2],
            value_58: [0.0; 2],
            value_60: [0; 2],
            value_68: [0; 2],
            classes: 0,
            flags: 0,
        };
        Tables {
            spells: Vec::new(),
            weapon_arts: vec![
                art(1070, 11.0, 1.0),
                art(1071, 30.0, 1.0),
                art(1072, 30.0, 1.0),
            ],
        }
    }

    #[test]
    fn a_new_heros_four_combos_are_empty() {
        let combos = new_hero();
        assert_eq!(combos.map(|combo| combo.id), [0x200, 0x201, 0x202, 0x203]);
        assert!(
            combos
                .iter()
                .all(|combo| combo.held_steps() == 0 && combo.time == 1.0)
        );
        assert_eq!(
            combos.map(|combo| index_of(combo.id)),
            [0, 1, 2, 3].map(Some)
        );
        assert_eq!((index_of(0x204), index_of(1071)), (None, None));
    }

    #[test]
    fn a_combos_time_is_one_and_its_steps_times() {
        let mut combo = Combo::empty(0);
        combo.set(
            [Some((1070, 3)), Some((1071, 2)), Some((1072, 2)), None],
            &tables(),
        );
        // 1 + (11 + 3) + (30 + 2) + (30 + 2).
        assert!((combo.time - 79.0).abs() < 1e-4);
        // Its regenerations of 37 each: 1.37, and the tooltip's 79 / 1.37.
        combo.speed = combo.speed_of(37.0, 37.0);
        assert!((combo.speed - 1.37).abs() < 1e-5);
        assert!((combo.shown_time() - 79.0 / 1.37).abs() < 1e-3);
        // Of no speed, its time alone (`0x581550`).
        let still = Combo {
            speed: 0.0,
            ..combo
        };
        assert!((still.shown_time() - 79.0).abs() < 1e-4);
        combo.regenerate(10.0);
        assert!((combo.regenerated - 13.7).abs() < 1e-4 && !combo.ready());
        combo.regenerate(100.0);
        assert!(combo.ready() && combo.share() == 1.0);
    }

    #[test]
    fn a_step_takes_its_time_from_every_combo_and_its_own_back_to_none() {
        let mut combos = new_hero();
        for (combo, regenerated) in combos.iter_mut().zip([24.0, 10.0, 3.0, 1.0]) {
            combo.time = 24.0;
            combo.regenerated = regenerated;
        }
        // The first combo runs, its step of 1071's 15 s: its own from 0, the others less 15.
        used(&mut combos, Some(0), 15.0);
        let after: Vec<f32> = combos.iter().map(|c| c.regenerated).collect();
        assert_eq!(after, [0.0, 0.0, 0.0, 0.0]);
        combos[1].regenerated = 20.0;
        // With the mark alone, none runs: each less the time.
        used(&mut combos, None, 8.0);
        assert_eq!(combos[1].regenerated, 12.0);
        // The regeneration passes its time by its last tick, as the original's (24.01 of 24), and
        // stops there.
        combos[1].regenerate(10.0);
        assert_eq!(combos[1].regenerated, 22.0);
        combos[1].regenerate(10.0);
        assert_eq!(combos[1].regenerated, 32.0);
        combos[1].regenerate(10.0);
        assert_eq!(combos[1].regenerated, 32.0);
    }

    #[test]
    fn a_cocktail_fills_every_combo() {
        let mut combos = new_hero();
        combos[0].time = 24.0;
        combos[2].time = 66.4;
        refilled(&mut combos, 120.0 / 5.0);
        assert!(combos.iter().all(Combo::ready));
        assert_eq!(combos[2].regenerated, 66.4);
    }

    #[test]
    fn a_master_asks_by_the_steps_held_and_changed() {
        let old = [None; STEPS];
        let new = [Some((1070, 3)), Some((1071, 2)), Some((20, 1)), None];
        // Three steps hold an art, each changed: 3 · (300 + 200 + 100) = 1,800 (seen).
        assert_eq!(cost(&old, &new), 1_800);
        // A fourth of the level 2 added: 4 · 200 = 800.
        let more = [new[0], new[1], new[2], Some((1072, 2))];
        assert_eq!(cost(&new, &more), 800);
        // The make strictly above the cost (seen), and the button lit only where a press makes
        // the combo (#1743), where the original's lights at the cost too.
        assert!(!makes(1_800, 1_800));
        assert!(makes(1_800, 1_801));
        assert!(!affordable(&new, 1_800, 1_800));
        assert!(affordable(&new, 1_800, 1_801));
        assert!(!affordable(&old, 0, 100));
    }

    #[test]
    fn a_steps_point_and_its_search_by_nearness_from_the_hero() {
        let (hero, foe, other) = (1, 2, 3);
        let listed = |id, x, class| Listed {
            id,
            at: Spot::new(x, 0.0),
            alive: true,
            strikes: true,
            class,
            level: 1,
        };
        let all = |_: Spot| true;
        let origin = (hero, Spot::new(0.0, 0.0), 1);
        let list = [listed(foe, 30.0, 2)];
        // The kind 3 at the order's point, its creature one he may strike, first or next.
        for given in [false, true] {
            assert_eq!(
                step_target(
                    (1071, Some(3)),
                    origin,
                    (Some(foe), given),
                    (&list, &[]),
                    all
                ),
                Some(Aim::On(hero, true))
            );
        }
        // The animal first, 100 from the hero, then one nearer, 50: it earns its nearness.
        let here = (hero, Spot::new(100.0, 0.0), 1);
        let list = [listed(foe, 0.0, 6), listed(other, 150.0, 2)];
        assert_eq!(
            step_target((1071, Some(1)), here, (None, true), (&list, &[]), all),
            Some(Aim::On(other, true))
        );
        // One as far as the best so far earns none.
        let list = [listed(foe, 100.0, 6), listed(other, -100.0, 2)];
        assert_eq!(
            step_target((1071, Some(1)), origin, (None, true), (&list, &[]), all),
            Some(Aim::On(foe, true))
        );
    }

    #[test]
    fn a_launch_type_2_step_on_a_living_friend_is_made_on_the_friend() {
        let (hero, friend, corpse, foe) = (1, 2, 3, 4);
        let origin = (hero, Spot::new(0.0, 0.0), 1);
        let entry = |id, alive, strikes| Listed {
            id,
            at: Spot::new(30.0, 0.0),
            alive,
            strikes,
            class: 2,
            level: 1,
        };
        let list = [
            entry(friend, true, false),
            entry(corpse, false, false),
            entry(foe, true, true),
        ];
        let all = |_: Spot| true;
        // Launch 2 on a living friend keeps the friend, at the first step and later, even for a
        // boon art.
        for (art, given) in [(1071, false), (1071, true), (20, false), (20, true)] {
            assert_eq!(
                step_target(
                    (art, Some(2)),
                    origin,
                    (Some(friend), given),
                    (&list, &[]),
                    all
                ),
                Some(Aim::On(friend, true))
            );
        }
        // Launch 2 on a dead friend or a living foe falls back to the hero; launch 5 on a living
        // friend also targets the hero.
        for (launch, target) in [
            (Some(2), Some(corpse)),
            (Some(2), Some(foe)),
            (Some(5), Some(friend)),
        ] {
            assert_eq!(
                step_target((1071, launch), origin, (target, true), (&list, &[]), all),
                Some(Aim::On(hero, false))
            );
        }
        // The Daemon's forms still keep their creature even when it is hostile.
        assert_eq!(
            step_target(
                (1094, Some(2)),
                origin,
                (Some(foe), true),
                (&list, &[]),
                all
            ),
            Some(Aim::On(foe, true))
        );
    }

    #[test]
    fn step_levels_above_255_are_stored_and_priced_in_16_bits() {
        // docs/re/arts.md, "A creature's arts" (`0x580A10`, `0x6D23E0` -> `0x4D2770`, #5886):
        // base `u8` + bonus `u8` reaches up to 510 and is carried as `u16`.
        assert_eq!(step_price(300), 30_000);
        assert_eq!(step_price(510), 51_000);
        let old = [None; STEPS];
        let new = [Some((1070, 300)), Some((1071, 260)), None, None];
        assert_eq!(cost(&old, &new), 2 * (30_000 + 26_000));
    }
}
