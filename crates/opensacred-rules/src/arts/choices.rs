//! The choices that the arts' making decides beside their values (docs/re/arts.md): what an order
//! aims at ([`aim`]); how far the cannon's shot reaches ([`cannon_reach`]) and whom the Dwarf's
//! guns and a thrown creature strike ([`line_strikes`], [`shell_strikes`], [`thrown_meets`]); the
//! backbreaker's throw ([`backbreaker_flight`]); the times an art's tooltip tells
//! ([`told_times`]); whom the Gladiator's glance strikes and how ([`glance_target`],
//! [`glance_damages`]); whom the Dark Elf's viper stings ([`viper_stung`]); a kick's roll
//! ([`knocks_back`]); the points of a `Rundum`'s look ([`rundum_points`]); and the hold of the
//! Gladiator's bare-handed `Attacke` ([`attacke_holds`]).

use opensacred_data::tables::Arts as Tables;

use super::knockback_chance;
use crate::arrows;
use crate::minds::Spot;
use crate::spawning::Dice;

/// The creature that a stroke of the Gladiator's glance strikes among `hostiles`, the local hero's
/// list of them, nearest first, each with its distance from the hero (`0x562730`): the first nearer
/// than `reach` ([`super::glance_reach`]), each later one so near taking its place by a roll of one
/// in three.
pub fn glance_target<T: Copy>(
    hostiles: &[(T, f32)],
    reach: f32,
    dice: &mut impl Dice,
) -> Option<T> {
    let mut target = None;
    for &(creature, distance) in hostiles {
        if distance < reach && (target.is_none() || dice.below(3) == 0) {
            target = Some(creature);
        }
    }
    target
}

/// The most damage that a stroke of the glance gives, its event's 16-bit word less one
/// (`0x562730` at `0x563310`).
const GLANCE_MOST: i32 = 65_534;

/// The damages of a stroke of the glance of the effect's whole value `whole` (`0x562730` at
/// `0x563310`): all of it of one of the four kinds by a roll, held within 0 and [`GLANCE_MOST`].
pub fn glance_damages(whole: i32, dice: &mut impl Dice) -> [f32; 4] {
    let mut damages = [0.0; 4];
    let kind = usize::try_from(dice.below(4)).unwrap_or(0);
    let whole = u16::try_from(whole.clamp(0, GLANCE_MOST)).unwrap_or(0);
    damages[kind] = f32::from(whole);
    damages
}

/// Whether a kick's roll of 0 to 99 knocks back a creature of the type `creature` at the level
/// `target`, a boss where `boss` and of a big type where `big`, at an art of the level in play
/// `level` (`0x4FC9D0`): the roll below its [`knockback_chance`].
pub fn knocks_back(
    level: u32,
    (creature, target): (u32, u32),
    (boss, big): (bool, bool),
    dice: &mut impl Dice,
) -> bool {
    let roll = f32::from(u16::try_from(dice.below(100)).unwrap_or(u16::MAX));
    roll < knockback_chance(level, (creature, target), boss, big)
}

/// A creature that the Dark Elf's viper may sting, as [`viper_stung`] weighs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sting<T> {
    /// The creature.
    pub id: T,
    /// Its whole distance from the viper's target.
    pub distance: f32,
    /// Whether it is hostile to the heroes.
    pub hostile: bool,
    /// Whether it lives.
    pub alive: bool,
    /// Its type and its level, as its knock-back's chance asks.
    pub kind: (u32, u32),
    /// Whether it is a boss and whether its type is big, as its knock-back's chance asks.
    pub rank: (bool, bool),
}

/// The creatures that the Dark Elf's viper of the radius `radius` ([`super::viper`]) at the level
/// in play `level` stings, of `near` in their order, its target `target` first, then the local
/// hero's hostiles (`0x506770` at `0x508C3B`): the target, or one within the radius of it, hostile
/// and alive, that a kick's roll [`knocks_back`].
pub fn viper_stung<T: Copy + PartialEq>(
    target: T,
    near: &[Sting<T>],
    (radius, level): (f32, u32),
    dice: &mut impl Dice,
) -> Vec<T> {
    near.iter()
        .filter(|sting| {
            (sting.id == target || sting.distance < radius) && sting.hostile && sting.alive
        })
        .filter(|sting| knocks_back(level, sting.kind, sting.rank, dice))
        .map(|sting| sting.id)
        .collect()
}

/// The Dark Elf's `Rundum` (1065), whose left pass truncates its radius too and whose bare-handed
/// second pass looks about his right hand again (`0x5072A4`, `0x5075C9`, `0x507757`).
const DARK_ELFS_RUNDUM: u16 = 1065;

/// The points about which a `Rundum` looks for a creature in turn, and whether the radius of each
/// is truncated (docs/re/arts.md, "A `Rundum`'s run", #3120): the effects' bone of the item in the
/// right hand (`right`), else the hand's own (`hand`), else its place `here`, truncated; then the
/// bone of the item in the left hand (`left`), whole, where it has one.
/// For [`DARK_ELFS_RUNDUM`] (1065), both passes truncate their radius, and bare-handed (`class` 0
/// or none) the second pass looks about the right hand's bone again.
pub fn rundum_points<P: Clone>(
    (art, class): (u16, Option<u8>),
    (right, hand): (Option<P>, impl FnOnce() -> Option<P>),
    left: Option<P>,
    here: P,
) -> impl Iterator<Item = (P, bool)> {
    let dark_elf = art == DARK_ELFS_RUNDUM;
    let first = right.or_else(hand).unwrap_or(here);
    let second = if dark_elf && class.is_none_or(|class| class == 0) {
        Some((first.clone(), true))
    } else {
        left.map(|left| (left, dark_elf))
    };
    std::iter::once((first, true)).chain(second)
}

/// How long the Gladiator's bare-handed `Attacke` holds its creature at least, in seconds (the
/// float at `0x890768`, `0x502711`).
pub const BARE_ATTACKE_HOLD: f32 = 3.0;

/// How long the art `art` that holds its creature in the class `class` of what its maker holds
/// holds it at least as it strikes, if at all (the slot 210, `0x502711`): the Gladiator's `Attacke`
/// with bare hands (the class 0, or nothing held) [`BARE_ATTACKE_HOLD`], as a knock does, without
/// ending what the creature does.
pub fn attacke_holds(art: u16, class: Option<u8>) -> Option<f32> {
    (art == crate::casts::GLADIATORS_ATTACKE && class.is_none_or(|class| class == 0))
        .then_some(BARE_ATTACKE_HOLD)
}

/// What an order of an art aims at, as the launch test chooses its target (`0x51D840`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim<T> {
    /// The ground's point under the cursor, the maker its target.
    Ground,
    /// The maker where he stands, toward the ground's point.
    Toward,
    /// The maker where he stands, who keeps his facing (docs/decisions/arts.md, "Self-made arts
    /// keep the maker's facing").
    Itself,
    /// A creature, a corpse or a friend, its target, toward the ground's point.
    At(T),
    /// Refused: the art wants a dead creature under the cursor.
    WantsDead,
    /// Refused: the art wants a friend, or the maker himself, under the cursor.
    WantsFriend,
    /// Nothing made.
    Nothing,
}

impl<T> Aim<T> {
    /// Whether the launch test admits the order: every outcome that aims at a point, the maker or
    /// a creature, not a refusal or nothing.
    pub fn admitted(&self) -> bool {
        matches!(
            self,
            Self::Ground | Self::Toward | Self::Itself | Self::At(_)
        )
    }
}

/// What lies under the cursor as an order of an art is given, for its launch test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Under<T> {
    /// The maker himself.
    pub maker: bool,
    /// A creature alive hostile to the maker.
    pub hostile: Option<T>,
    /// A dead creature.
    pub dead: Option<T>,
    /// A creature alive other than the maker.
    pub alive: Option<T>,
    /// A follower of the maker's, alive, on his floor (`0x5490B0`).
    pub friend: Option<T>,
    /// A creature other than the maker, alive or dead.
    pub creature: bool,
}

/// What the order of `art`, of the launch type `launch`, aims at with `under` under the cursor
/// (`0x51D840`), its launch test skipped by Ctrl (`skipped`, [`super::launch_skipped`]): the type 3
/// at a creature under the cursor (living or dead) else at the ground (`0x51D850`–`0x51D8B3`); the
/// type 4 at a corpse; a spell of the type 5 on its caster toward the point; the type 2 on the
/// maker picked, on a creature alive for the Daemon's forms ([`super::forms`],
/// [`super::mount_turn`]), on a friend, refused on another creature, and on the maker over the
/// ground (seen, #4046); the boons, frenzies, bolts and glance on the maker picked; the dash at the
/// ground (seen, #4124); an art of the type 5 on the maker over any creature (living or dead),
/// toward the point over empty ground; the type 0 at a creature under the cursor (living or dead)
/// else at the ground (`0x61762A`; seen, #4046); any other at the hostile creature; a skipped test
/// at the ground (docs/re/arts.md, "An art in a strike").
pub fn aim<T>(art: u16, launch: Option<u8>, skipped: bool, under: Under<T>) -> Aim<T> {
    use super::Style;
    let spell = art < 1000;
    match (launch, under.maker, under.hostile) {
        (Some(3), ..) => under.alive.or(under.dead).map_or(Aim::Ground, Aim::At),
        (Some(4), ..) => under.dead.map_or(Aim::WantsDead, Aim::At),
        (Some(5), ..) if spell => Aim::Toward,
        (Some(2), true, _) => Aim::Itself,
        (Some(2), false, _) => match (under.alive, under.friend) {
            (Some(creature), _) if super::forms(art) => Aim::At(creature),
            (_, Some(friend)) => Aim::At(friend),
            _ if under.creature => Aim::WantsFriend,
            _ => Aim::Itself,
        },
        (_, true, _)
            if matches!(
                super::style(art),
                Some(Style::Boon | Style::Frenzy | Style::Bolts | Style::Glance)
            ) =>
        {
            Aim::Itself
        }
        _ if super::style(art) == Some(Style::Dash) => Aim::Ground,
        (Some(5), _, _) if under.creature || under.dead.is_some() => Aim::Itself,
        (Some(5), _, _) => Aim::Toward,
        (Some(0), ..) => under.alive.or(under.dead).map_or(Aim::Ground, Aim::At),
        (_, _, Some(hostile)) => Aim::At(hostile),
        _ if skipped => Aim::Ground,
        _ => Aim::Nothing,
    }
}

/// How far the cannon's shot from `from` along the unit `direction` reaches: by steps of
/// [`super::CANNON_STEP`], at most [`super::CANNON_STEPS`], to the last before the first point
/// whose cell `passes` refuses, one that may be neither walked on nor flown over by an arrow
/// (`0x636A60`).
pub fn cannon_reach(from: Spot, direction: Spot, passes: impl Fn(Spot) -> bool) -> f32 {
    let mut reach = 0.0;
    for step in 1..=super::CANNON_STEPS {
        let along = super::CANNON_STEP * crate::fight::to_f32(step);
        if !passes(from + direction * along) {
            break;
        }
        reach = along;
    }
    reach
}

/// Whether the line of the Dwarf's flamethrower or cannon from `from` to `to` strikes a creature
/// at `at` of the size `size` (`0x5FFC70`), hostile to him and alive (`foe`): nearer the line than
/// its size and an arrow's ([`arrows::size`]).
pub fn line_strikes((at, size): (Spot, f32), foe: bool, (from, to): (Spot, Spot)) -> bool {
    foe && arrows::from_way(from, to, at) < arrows::size(0) + size
}

/// Whether the mortar's shell bursting at `shell` strikes a creature at `at` of the size `size`
/// on its level, hostile to its thrower and alive (`foe`): nearer than [`super::MORTAR_REACH`] and
/// its size (`0x5B05E3`).
pub fn shell_strikes((at, size): (Spot, f32), foe: bool, shell: Spot) -> bool {
    foe && (at - shell).length() < super::MORTAR_REACH + size
}

/// Whether a creature thrown at `here`, of the size `size`, meets another at `at` of the size
/// `other` (`0x44DFE0`'s blows, `0x600340`): one alive, not big, nearer than the two sizes.
pub fn thrown_meets(
    (here, size): (Spot, f32),
    (at, other): (Spot, f32),
    (big, alive): (bool, bool),
) -> bool {
    !big && alive && (at - here).length() < size + other
}

/// The flight of the backbreaker's target thrown from `from` toward `to`, where it stood as the art
/// began, at the speed `speed` ([`super::backbreaker_throw`]) and let go at the height `height`
/// over the ground: along the line from its maker (docs/decisions/arts.md, "Backbreaker's throw
/// away from him"), rising by [`super::BACKBREAKER_RISE`].
pub fn backbreaker_flight((from, to): (Spot, Spot), speed: f32, height: f32) -> super::Flight {
    let along = (to - from).unit() * speed;
    super::Flight {
        height,
        ..super::Flight::new([along.x, along.y], super::BACKBREAKER_RISE)
    }
}

impl super::Speeds {
    /// The speed that the art `art` regenerates at as its tooltip tells it (`0x582A20`): the
    /// spells', for a spell and the Seraphim's 1019, else the weapon arts'.
    pub fn of_art(self, art: u16) -> f32 {
        if art < 1000 || art == 1019 {
            self.spells
        } else {
            self.weapon_arts
        }
    }
}

/// The regeneration times that the tooltip of the art `art` tells, shown as `id`'s (1061 or 1062
/// for a class's own with a bow; docs/re/arts.md, "The art's tooltip"), its hero holding it at the
/// level `held` (0 for none) and the spells page showing its next level (`next`): its time over
/// its kind's speed ([`super::Speeds::of_art`]), its entry's (`entry`), else its record's at 0, or
/// with `next` at 1 (`0x582A20`); the next level's, of a held art with `next`, that time scaled
/// by its record's growth from `(level, bonus)` to `(level + 1, bonus)` ([`super::time_with_bonus`]).
///
/// A class's own `Rundum` with a bow tells [`super::BOW_RUNDUM`]'s time, its entry's else its
/// record's at 0, which its shot starts whatever the class's own art's level, and no growth, and
/// its `Hardhit` with a bow its own (docs/decisions/arts.md, "Bow arts' tooltips tell the times
/// they start"); a weapon art that
/// casts a spell tells its own record's time and growth (docs/decisions/arts.md, "A casting art's
/// tooltip tells its own time").
pub fn told_times(
    tables: &Tables,
    (art, id): (u16, u16),
    ((level, bonus), next): ((u32, u32), bool),
    entry: impl Fn(u16) -> Option<f32>,
    speeds: super::Speeds,
) -> (f64, Option<f64>) {
    let bow_shot = id == super::BOW_RUNDUM && art != super::BOW_RUNDUM;
    let (timed, at) = if bow_shot {
        (super::BOW_RUNDUM, 0)
    } else {
        (art, u32::from(next))
    };
    let time = entry(timed)
        .map(f64::from)
        .or_else(|| super::time(tables, timed, at))
        .unwrap_or(0.0)
        / f64::from(speeds.of_art(id)).max(f64::EPSILON);
    let held = level + bonus;
    let next_time = (next && held != 0).then(|| {
        let growth = match (
            super::time_with_bonus(tables, timed, level, bonus),
            super::time_with_bonus(tables, timed, level + 1, bonus),
        ) {
            _ if bow_shot => 1.0,
            (Some(now), Some(then)) if now > f64::from(f32::EPSILON) => then / now,
            _ => 1.0,
        };
        time * growth
    });
    (time, next_time)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dice that answer their rolls in turn, 0 once they are spent.
    struct Rolls(Vec<u32>);

    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            if self.0.is_empty() {
                0
            } else {
                self.0.remove(0) % n.max(1)
            }
        }
    }

    #[test]
    fn the_cannon_reaches_to_the_last_step_before_a_stop_and_its_line_strikes_by_the_sizes() {
        let from = Spot::new(0.0, 0.0);
        let east = Spot::new(1.0, 0.0);
        let most = super::super::CANNON_STEP * crate::fight::to_f32(super::super::CANNON_STEPS);
        assert!((cannon_reach(from, east, |_| true) - most).abs() < 1e-3);
        let wall = super::super::CANNON_STEP * 3.5;
        let short = cannon_reach(from, east, |at| at.x < wall);
        assert!((short - super::super::CANNON_STEP * 3.0).abs() < 1e-3);
        assert!(cannon_reach(from, east, |_| false).abs() < 1e-3);
        // Beside the line by less than the two sizes, and a friend or the dead never.
        let to = Spot::new(500.0, 0.0);
        let near = arrows::size(0) + 9.0;
        assert!(line_strikes(
            (Spot::new(100.0, near), 10.0),
            true,
            (from, to)
        ));
        assert!(!line_strikes(
            (Spot::new(100.0, near), 8.0),
            true,
            (from, to)
        ));
        assert!(!line_strikes(
            (Spot::new(100.0, 0.0), 10.0),
            false,
            (from, to)
        ));
        // Past the line's end by the distance from its end.
        assert!(!line_strikes(
            (Spot::new(500.0 + near, 0.0), 8.0),
            true,
            (from, to)
        ));
    }

    #[test]
    fn a_shell_strikes_about_its_burst_and_a_thrown_one_meets_the_first_by_the_sizes() {
        let shell = Spot::new(0.0, 0.0);
        let reach = super::super::MORTAR_REACH;
        assert!(shell_strikes(
            (Spot::new(reach + 9.0, 0.0), 10.0),
            true,
            shell
        ));
        assert!(!shell_strikes(
            (Spot::new(reach + 11.0, 0.0), 10.0),
            true,
            shell
        ));
        assert!(!shell_strikes((shell, 10.0), false, shell));
        let near = Spot::new(60.0 + 29.0, 0.0);
        assert!(thrown_meets((shell, 30.0), (near, 60.0), (false, true)));
        assert!(!thrown_meets((shell, 28.0), (near, 60.0), (false, true)));
        assert!(!thrown_meets((shell, 30.0), (near, 58.0), (false, true)));
        assert!(!thrown_meets((shell, 30.0), (near, 60.0), (true, true)));
        assert!(!thrown_meets((shell, 30.0), (near, 60.0), (false, false)));
    }

    #[test]
    fn the_backbreaker_throws_along_the_line_from_its_maker_at_its_speed() {
        let flight = backbreaker_flight((Spot::new(0.0, 0.0), Spot::new(3.0, 4.0)), 50.0, 7.0);
        assert!((flight.velocity[0] - 30.0).abs() < 1e-4);
        assert!((flight.velocity[1] - 40.0).abs() < 1e-4);
        assert!((flight.rise - super::super::BACKBREAKER_RISE).abs() < f32::EPSILON);
        assert!((flight.height - 7.0).abs() < f32::EPSILON);
        // A target on its maker's point flies up alone.
        let here = Spot::new(2.0, 2.0);
        assert_eq!(
            backbreaker_flight((here, here), 50.0, 0.0).velocity,
            [0.0, 0.0]
        );
    }

    #[test]
    fn an_order_aims_by_its_launch_type_its_style_and_what_lies_under_the_cursor() {
        let ground = Under::<u32> {
            maker: false,
            hostile: None,
            dead: None,
            alive: None,
            friend: None,
            creature: false,
        };
        let maker = Under {
            maker: true,
            ..ground
        };
        let hostile = Under {
            hostile: Some(7),
            alive: Some(7),
            creature: true,
            ..ground
        };
        let stranger = Under {
            alive: Some(8),
            creature: true,
            ..ground
        };
        let friend = Under {
            friend: Some(9),
            alive: Some(9),
            creature: true,
            ..ground
        };
        // The point's type keeps a creature under the cursor (living or dead) else aims at the
        // ground; the dead's at a corpse or refused.
        assert_eq!(aim(1031, Some(3), false, hostile), Aim::At(7));
        assert_eq!(aim(1031, Some(3), false, ground), Aim::Ground);
        let corpse = Under {
            dead: Some(6),
            creature: true,
            ..ground
        };
        assert_eq!(aim(1031, Some(4), false, corpse), Aim::At(6));
        assert_eq!(aim(1031, Some(4), false, hostile), Aim::WantsDead);
        // A spell of the type 5 on its caster toward the point; an art of it on the maker over a
        // creature.
        assert_eq!(aim(5, Some(5), false, hostile), Aim::Toward);
        assert_eq!(aim(1030, Some(5), false, hostile), Aim::Itself);
        assert_eq!(aim(1030, Some(5), false, ground), Aim::Toward);
        // The friend's type: the maker, a friend, a form over any creature alive, refused on
        // another, the maker over the ground.
        assert_eq!(aim(1015, Some(2), false, maker), Aim::Itself);
        assert_eq!(aim(1015, Some(2), false, friend), Aim::At(9));
        assert_eq!(aim(crate::arts::FORM, Some(2), false, stranger), Aim::At(8));
        assert_eq!(aim(1015, Some(2), false, stranger), Aim::WantsFriend);
        assert_eq!(aim(1015, Some(2), false, ground), Aim::Itself);
        // The glance picked on the maker, the dash at the ground over a creature.
        assert_eq!(aim(1016, Some(1), false, maker), Aim::Itself);
        assert_eq!(aim(1028, Some(0), false, hostile), Aim::Ground);
        // The enemy's type at the hostile one, else nothing unless the test is skipped; the type
        // 0 at the ground.
        assert_eq!(aim(1031, Some(1), false, hostile), Aim::At(7));
        assert_eq!(aim(1031, Some(1), false, ground), Aim::Nothing);
        assert_eq!(aim(1031, Some(1), true, ground), Aim::Ground);
        assert_eq!(aim(1031, Some(0), false, ground), Aim::Ground);
        assert_eq!(aim(1031, None, false, maker), Aim::Nothing);
    }

    #[test]
    fn the_glance_strikes_the_first_within_its_reach_or_a_later_one_by_a_roll_of_three() {
        let hostiles = [(1, 50.0), (2, 90.0), (3, 120.0), (4, 99.9)];
        // The first within 100; the second takes its place on a roll of 0, the fourth not on 1.
        assert_eq!(
            glance_target(&hostiles, 100.0, &mut Rolls(vec![0, 1])),
            Some(2)
        );
        assert_eq!(
            glance_target(&hostiles, 100.0, &mut Rolls(vec![1, 0])),
            Some(4)
        );
        assert_eq!(glance_target(&hostiles, 50.0, &mut Rolls(vec![])), None);
        // Its damage, of one kind, within its word.
        assert_eq!(
            glance_damages(70_000, &mut Rolls(vec![2])),
            [0.0, 0.0, 65_534.0, 0.0]
        );
        assert_eq!(glance_damages(-5, &mut Rolls(vec![1])), [0.0; 4]);
        assert_eq!(
            glance_damages(17, &mut Rolls(vec![3])),
            [0.0, 0.0, 0.0, 17.0]
        );
    }

    #[test]
    fn the_viper_stings_its_target_and_the_hostiles_near_it_that_a_kick_knocks_back() {
        let sting = |id, distance, hostile, alive| Sting {
            id,
            distance,
            hostile,
            alive,
            kind: (76, 100),
            rank: (false, false),
        };
        let near = [
            sting(1, 500.0, true, true),
            sting(2, 50.0, true, true),
            sting(3, 50.0, false, true),
            sting(4, 50.0, true, false),
            sting(5, 150.0, true, true),
            sting(6, 99.0, true, true),
        ];
        // Every roll 0 knocks back: the target however far, those near, hostile and alive.
        assert_eq!(
            viper_stung(1, &near, (100.0, 10), &mut Rolls(vec![])),
            [1, 2, 6]
        );
        // A roll of 99 fails its chance: the second is not stung, the rolls taken in turn.
        assert_eq!(
            viper_stung(1, &near, (100.0, 10), &mut Rolls(vec![0, 99, 0])),
            [1, 6]
        );
        // A kick knocks back by the rolls below its chance alone.
        let knocks = |roll| knocks_back(10, (76, 100), (false, false), &mut Rolls(vec![roll]));
        let first_fail = (0..100).find(|&roll| !knocks(roll)).expect("a roll fails");
        assert!(first_fail > 0 && (first_fail..100).all(|roll| !knocks(roll)));
        let chance = knockback_chance(10, (76, 100), false, false);
        assert!(f32::from(u16::try_from(first_fail).unwrap_or(0)) >= chance);
    }

    #[test]
    fn a_rundum_looks_about_its_right_items_bone_else_its_hand_else_its_place_then_its_left() {
        let points: Vec<_> =
            rundum_points((1057, Some(1)), (Some(1), || Some(2)), Some(3), 4).collect();
        assert_eq!(points, [(1, true), (3, false)]);
        let points: Vec<_> = rundum_points((1057, None), (None, || Some(2)), None, 4).collect();
        assert_eq!(points, [(2, true)]);
        let points: Vec<_> = rundum_points((1057, Some(1)), (None, || None), Some(3), 4).collect();
        assert_eq!(points, [(4, true), (3, false)]);
        // The Dark Elf's 1065 truncates both passes, and bare-handed makes a second pass about
        // his right hand's bone again (#5362).
        let points: Vec<_> =
            rundum_points((1065, Some(1)), (Some(1), || Some(2)), Some(3), 4).collect();
        assert_eq!(points, [(1, true), (3, true)]);
        let points: Vec<_> =
            rundum_points((1065, Some(1)), (Some(1), || Some(2)), None, 4).collect();
        assert_eq!(points, [(1, true)]);
        let points: Vec<_> = rundum_points((1065, Some(0)), (None, || Some(2)), None, 4).collect();
        assert_eq!(points, [(2, true), (2, true)]);
        let points: Vec<_> = rundum_points((1065, None), (None, || Some(2)), None, 4).collect();
        assert_eq!(points, [(2, true), (2, true)]);
    }

    #[test]
    fn the_gladiators_bare_handed_attacke_alone_holds_its_creature() {
        let attacke = crate::casts::GLADIATORS_ATTACKE;
        assert_eq!(attacke_holds(attacke, None), Some(BARE_ATTACKE_HOLD));
        assert_eq!(attacke_holds(attacke, Some(0)), Some(BARE_ATTACKE_HOLD));
        assert_eq!(attacke_holds(attacke, Some(1)), None);
        assert_eq!(attacke_holds(attacke + 1, Some(0)), None);
    }

    #[test]
    fn the_choices_bounds_are_out_and_their_distances_from_their_own_points() {
        // A kick's roll at its chance exactly does not knock back: 5·1/10 of a hundred, 50.
        assert!(knocks_back(
            1,
            (76, 10),
            (false, false),
            &mut Rolls(vec![49])
        ));
        assert!(!knocks_back(
            1,
            (76, 10),
            (false, false),
            &mut Rolls(vec![50])
        ));
        // The viper's radius exactly is out of it.
        let sting = |id, distance| Sting {
            id,
            distance,
            hostile: true,
            alive: true,
            kind: (76, 1),
            rank: (false, false),
        };
        let near = [sting(1, 0.0), sting(2, 50.0)];
        assert_eq!(viper_stung(1, &near, (50.0, 10), &mut Rolls(vec![])), [1]);
        // The line's bound exactly, an arrow's size and its own.
        let (from, to) = (Spot::new(0.0, 0.0), Spot::new(500.0, 0.0));
        let beside = Spot::new(100.0, arrows::size(0) + 10.0);
        assert!(!line_strikes((beside, 10.0), true, (from, to)));
        // The shell's and the thrown one's from their own points, and their bounds out.
        let reach = super::super::MORTAR_REACH;
        let shell = Spot::new(1000.0, 0.0);
        assert!(shell_strikes((Spot::new(1100.0, 0.0), 10.0), true, shell));
        assert!(!shell_strikes(
            (Spot::new(1010.0 + reach, 0.0), 10.0),
            true,
            shell
        ));
        let origin = Spot::new(0.0, 0.0);
        assert!(!shell_strikes(
            (Spot::new(reach + 10.0, 0.0), 10.0),
            true,
            origin
        ));
        assert!(thrown_meets(
            (shell, 30.0),
            (Spot::new(1060.0, 0.0), 40.0),
            (false, true)
        ));
        let bound = Spot::new(30.0 + 60.0, 0.0);
        assert!(!thrown_meets((origin, 30.0), (bound, 60.0), (false, true)));
        // An id of 1000 is no spell: of the launch type 5 over a creature, on the maker.
        let hostile = Under {
            maker: false,
            hostile: Some(7),
            dead: None,
            alive: Some(7),
            friend: None,
            creature: true,
        };
        assert_eq!(aim(1000, Some(5), false, hostile), Aim::Itself);
        // The type 2 picked on the maker, of an art of none of the styles made on him.
        let maker = Under {
            maker: true,
            hostile: None,
            alive: None,
            creature: false,
            ..hostile
        };
        assert_eq!(aim(1031, Some(2), false, maker), Aim::Itself);
        // Launch type 3 keeps any creature (hostile, peaceful, or corpse) under the cursor, else
        // aims at the ground (#5366).
        let peaceful = Under {
            hostile: None,
            alive: Some(8),
            ..hostile
        };
        let corpse = Under {
            hostile: None,
            alive: None,
            dead: Some(9),
            ..hostile
        };
        let ground = Under::<u32> {
            maker: false,
            hostile: None,
            dead: None,
            alive: None,
            friend: None,
            creature: false,
        };
        assert_eq!(aim(1043, Some(3), false, hostile), Aim::At(7));
        assert_eq!(aim(1043, Some(3), false, peaceful), Aim::At(8));
        assert_eq!(aim(39, Some(3), false, corpse), Aim::At(9));
        assert_eq!(aim(1043, Some(3), false, maker), Aim::Ground);
        assert_eq!(aim(39, Some(3), false, ground), Aim::Ground);
        // Launch type 5 over any other creature (hostile, peaceful, follower, or corpse) targets
        // the maker itself with no turn, and over empty ground or the maker (dropped by 0x61762A
        // for arts outside Boon/Frenzy/Bolts/Glance) aims toward the point (#5367).
        let corpse_only = Under {
            creature: false,
            ..corpse
        };
        assert_eq!(aim(1000, Some(5), false, peaceful), Aim::Itself);
        assert_eq!(aim(1000, Some(5), false, corpse_only), Aim::Itself);
        assert_eq!(aim(1000, Some(5), false, maker), Aim::Toward);
        assert_eq!(aim(1000, Some(5), false, ground), Aim::Toward);
        // Launch type 0 keeps any living or dead creature under the cursor, else aims at the
        // ground (#5367).
        assert_eq!(aim(1085, Some(0), false, hostile), Aim::At(7));
        assert_eq!(aim(1085, Some(0), false, peaceful), Aim::At(8));
        assert_eq!(aim(1085, Some(0), false, corpse_only), Aim::At(9));
        assert_eq!(aim(1085, Some(0), false, maker), Aim::Ground);
        assert_eq!(aim(1085, Some(0), false, ground), Aim::Ground);
    }
}
