//! The split of a struck creature by its attacker's bonus 846 ([`SPLIT`]): who may be split
//! ([`may_split`]), its roll ([`splits`]), the points tried for the new creature ([`places`],
//! from [`screen_heading`]) and the two's health after it ([`halved`]) (`0x56F011`–`0x56F679`;
//! docs/re/fight.md, "The rare effects"; docs/decisions/fight.md, "The split places its new
//! creature beside the struck one").

use crate::minds::Spot;
use crate::spawning::Dice;

/// The items' bonus that splits the struck creature (`0x34E`).
pub const SPLIT: u32 = 846;

/// The size from which a struck creature is spared the split (`0x56F0A1`).
pub const SPARED_SIZE: u32 = 300;

/// How many angles from the heading the split tries, a degree apart
/// (`0x56F0B7`–`0x56F164`).
pub const TRIES: i32 = 360;

/// Whether the struck one of a strike may be split (`0x56F011`–`0x56F0A1`): the attacker a
/// player's hero (`by_hero`) and the struck one a creature, not split before (`+0x1FC` bit 2,
/// `split`), nor a boss, nor of the flags' bit `0x200` (`fled`: fled in its fight, or levelled
/// as a boss or a champion), nor of a size of [`SPARED_SIZE`] or more.
pub fn may_split(
    by_hero: bool,
    creature: bool,
    (split, boss, fled): (bool, bool, bool),
    size: u32,
) -> bool {
    by_hero && creature && !split && !boss && !fled && size < SPARED_SIZE
}

/// Whether the split comes of the attacker's bonus `value`, against no opponent: never at 0 or
/// below, else where a roll of `R(0, 100)` falls below it (`0x56F04A`–`0x56F082`).
pub fn splits(value: f32, dice: &mut impl Dice) -> bool {
    value > 0.0 && f64::from(dice.below(101)) < f64::from(value)
}

/// The heading in whole degrees of the direction `direction` on the grid, as an angle on the
/// screen (`0x450680`; docs/re/drawing.md, "The step"): the direction through the cells'
/// projection, `48 (x − y)` across and `24 (x + y)` down, then `atan2(−down, across)` in
/// degrees, 0° to the right and 90° up, cut toward 0.
pub fn screen_heading(direction: Spot) -> i32 {
    let across = 48.0 * (f64::from(direction.x) - f64::from(direction.y));
    let down = 24.0 * (f64::from(direction.x) + f64::from(direction.y));
    whole_degrees((-down).atan2(across).to_degrees())
}

/// An angle of `atan2` in degrees, within ±180, cut toward 0.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an angle within ±180 degrees, which an i32 holds whole"
)]
fn whole_degrees(degrees: f64) -> i32 {
    degrees as i32
}

/// The points the split tries for the new creature, in turn (`0x56F0B7`–`0x56F164`;
/// docs/decisions/fight.md, "The split places its new creature beside the struck one"): `reach`
/// from `from` (the struck creature's place in our game, where the original uses the attacker's)
/// in whole units along each of the angles `heading`, `heading + 1`, … in whole degrees,
/// [`TRIES`] of them, which the cosine and the sine take as radians, so that two tries lie some
/// 57° apart; each coordinate cut toward 0 to whole units.
pub fn places(from: Spot, heading: i32, reach: f32) -> impl Iterator<Item = Spot> {
    let (x, y) = (from.x.trunc(), from.y.trunc());
    (0..TRIES).map(move |step| {
        let angle = f64::from(heading + step);
        Spot::new(
            (x + reach * narrow(angle.cos())).trunc(),
            (y + reach * narrow(angle.sin())).trunc(),
        )
    })
}

/// The health that each of the two takes after the split, of the struck one's `health` before
/// the strike's fall: `⌊h/2⌋ + 1` (`0x56F200`–`0x56F230`), the strike's damage then falling on
/// the struck one's.
pub fn halved(health: u32) -> u32 {
    health / 2 + 1
}

/// A cosine or a sine, within ±1, as a float.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a cosine or a sine, within ±1, which a float holds"
)]
fn narrow(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawning::Script;

    #[test]
    fn only_a_players_hero_splits_a_creature_not_split_spared_nor_too_big() {
        let plain = (false, false, false);
        assert!(may_split(true, true, plain, 299));
        assert!(!may_split(false, true, plain, 130));
        assert!(!may_split(true, false, plain, 130));
        assert!(!may_split(true, true, (true, false, false), 130));
        assert!(!may_split(true, true, (false, true, false), 130));
        assert!(!may_split(true, true, (false, false, true), 130));
        assert!(!may_split(true, true, plain, SPARED_SIZE));
    }

    #[test]
    fn the_split_comes_where_its_roll_of_101_falls_below_the_bonus() {
        assert!(splits(5.0, &mut Script::new(vec![4])));
        assert!(!splits(5.0, &mut Script::new(vec![5])));
        assert!(splits(5.5, &mut Script::new(vec![5])));
        // At 0 or below nothing is rolled.
        for value in [0.0, -1.0] {
            let mut dice = Script::new(vec![0]);
            assert!(!splits(value, &mut dice));
            assert_eq!(dice.taken(), 0);
        }
    }

    #[test]
    fn the_heading_is_the_directions_angle_on_the_screen_in_whole_degrees() {
        // Along the grid's `x` the screen's right and down, along `y` its left and down.
        assert_eq!(screen_heading(Spot::new(1.0, 0.0)), -26);
        assert_eq!(screen_heading(Spot::new(0.0, 1.0)), -153);
        // Along `x` less `y` the screen's right, along `−x − y` its top.
        assert_eq!(screen_heading(Spot::new(1.0, -1.0)), 0);
        assert_eq!(screen_heading(Spot::new(-1.0, -1.0)), 90);
    }

    #[test]
    fn the_split_tries_360_angles_a_radian_apart_at_the_reach() {
        let tried: Vec<Spot> = places(Spot::new(100.0, 200.0), 0, 130.0).collect();
        assert_eq!(tried.len(), 360);
        assert_eq!(tried[0], Spot::new(230.0, 200.0));
        // 100 + 130 cos 1 = 170.24, 200 + 130 sin 1 = 309.39.
        assert_eq!(tried[1], Spot::new(170.0, 309.0));
        // 10 cos 2 = −4.16 and 10 sin 2 = 9.09, cut toward 0.
        let from_two: Vec<Spot> = places(Spot::default(), 2, 10.0).take(1).collect();
        assert_eq!(from_two[0], Spot::new(-4.0, 9.0));
    }

    #[test]
    fn the_split_tries_its_points_from_the_centre_in_whole_units() {
        // The place 100.9 cut to 100, then 100 + 26.9 = 126.9 cut to 126: not 127.
        let tried: Vec<Spot> = places(Spot::new(100.9, 200.9), 0, 26.9).take(1).collect();
        assert_eq!(tried[0], Spot::new(126.0, 200.0));
    }

    #[test]
    fn each_of_the_two_takes_half_the_health_and_one() {
        assert_eq!(halved(101), 51);
        assert_eq!(halved(100), 51);
        assert_eq!(halved(1), 1);
        assert_eq!(halved(0), 1);
    }
}
