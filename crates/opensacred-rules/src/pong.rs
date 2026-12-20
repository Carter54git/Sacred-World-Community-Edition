//! The scripts' Pong (docs/re/effects.md, "The scripts' Pong", #2008): a court of two bats and a
//! ball that every tree's `Sector84080Enter` makes. The hero's bat follows the hero across the
//! court, the other bat follows the ball, the ball bounces off the court's walls and the bats and
//! goes back to its start once past a bat, and each ball that the hero's bat returns gives the
//! hero experience by the ball's speed.
//!
//! Places are the world's on the ground, in its units: `x` along the cells' columns and `y` along
//! their rows (the game's X and Z); a heading is a unit vector of that plane.

use crate::Cell;
use crate::spawning::Dice;

/// The court's columns within which a bat follows what it follows (`0x5ABD80`: above 5397 and
/// below 5420).
pub const COLUMNS: (i32, i32) = (5398, 5419);
/// The court's rows, outside which a ball that comes into a cell that does not stop it has passed
/// a bat (`0x5A9273`, `0x5A9289`: 5132 or less, 5162 or more).
pub const ROWS: (i32, i32) = (5133, 5161);
/// The ball's speed as it starts and at most, in the flight's units a second, and its rise
/// (`0x7BD7A0`, `0x7BD560`): 20 every 5 s, its first rise 10 s after a ball is lost.
pub const START_SPEED: f32 = 250.0;
pub const TOP_SPEED: f32 = 1000.0;
const SPEED_STEP: f32 = 20.0;
const SPEED_EVERY: f32 = 5.0;
const SPEED_AFTER_LOSS: f32 = 10.0;
/// The ball's wait before it flies, falling by a half a second from 1: 2 s.
const WAIT_FALLS: f32 = 0.5;
/// How near a bat a ball returns (`0x5ABD80`): within 30 world units of the bat's row on the
/// court's side and within 80 across.
pub const REACH_ALONG: f32 = 30.0;
pub const REACH_ACROSS: f32 = 80.0;
/// A bat's brightening at a return, falling by 1 a second (`0x7BCBC0`), and its sound, `PONG` at
/// a rate's factor of 0.5.
pub const BRIGHTENING: f32 = 1.0;
pub const SOUND: u32 = 16_303;
pub const SOUND_RATE: f32 = 0.5;

/// The experience that a ball of the speed `speed` gives the holder of the bat it returns off:
/// twice its speed less 400 (`0x5B1400`), 100 at its start's speed.
pub fn experience(speed: f32) -> u32 {
    let points = (2.0 * speed - 400.0).max(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a speed of 250 to 1,000, its experience a whole number of 0 to 1,600"
    )]
    let points = points as u32;
    points
}

/// Whether a bat follows what stands in the column `column` (`0x5ABD80`).
pub fn follows(column: i32) -> bool {
    (COLUMNS.0..=COLUMNS.1).contains(&column)
}

/// Whether the hero's bat at `bat` takes the hero at `hero` for its holder: nearer it than the sum
/// of `sizes`, the bat's type's and the hero's (`items.pak +0x14`; `0x5FF7C0` at `0x5B0B0D`).
pub fn holds(bat: [f32; 2], hero: [f32; 2], sizes: [f32; 2]) -> bool {
    let (x, y) = (hero[0] - bat[0], hero[1] - bat[1]);
    x.hypot(y) < sizes[0] + sizes[1]
}

/// Which bat: the hero's, at the court's end of the higher rows, whose ball comes back toward the
/// lower rows (its normal (1, −1) of the flight's frame), or the other, at the lower rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bat {
    Hero,
    Other,
}

impl Bat {
    /// The way along the rows from the bat into the court: −1 for the hero's, +1 for the other's.
    fn inward(self) -> f32 {
        match self {
            Bat::Hero => -1.0,
            Bat::Other => 1.0,
        }
    }
}

/// A ball of the court: its place and heading, its speed, its wait before it flies, its clock
/// to its next rise of speed, its start, where it goes back to, and its aim, which it turns from.
#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    /// Its place on the ground, in world units.
    pub place: [f32; 2],
    /// The unit vector it flies along.
    pub heading: [f32; 2],
    /// Its speed, in the flight's units a second.
    pub speed: f32,
    /// From 1 to 0 while it stands; it flies once it is 0 (`+0x20AC`).
    pub wait: f32,
    /// Whether it flies (`0x800000` of its flags).
    pub flying: bool,
    /// The seconds to its next rise of speed (`+0x20A8`).
    rise: f32,
    /// Where it starts and goes back to once lost (`+0xB8`).
    start: [f32; 2],
    /// The heading it turns from as it is made and once lost: the frame's +y.
    aim: [f32; 2],
}

impl Ball {
    /// A ball at `start` (`0x7BD7A0`), heading along `aim`, the frame's +y, until [`Ball::turn`]
    /// turns it.
    pub fn new(start: [f32; 2], aim: [f32; 2]) -> Self {
        Self {
            place: start,
            heading: aim,
            speed: START_SPEED,
            wait: 1.0,
            flying: false,
            rise: SPEED_EVERY,
            start,
            aim,
        }
    }

    /// Its heading its aim turned about the upright by `rand() / 32767 − 0.5` radians, whatever
    /// it was: as the FX event `0xA3` makes it (`0x5A5892`–`0x5A58F2`) and as it is lost
    /// (`0x5A92B4`, `0x529720`).
    pub fn turn(&mut self, dice: &mut impl Dice) {
        let roll = dice.unit();
        let (sin, cos) = (roll - 0.5).sin_cos();
        let [x, y] = self.aim;
        self.heading = [x * cos - y * sin, x * sin + y * cos];
    }

    /// A run of `dt` seconds of its class (`0x7BD560`): its speed rises by 20 every 5 s, to 1,000
    /// at most, and while it stands its wait falls by a half a second until it flies.
    pub fn tick(&mut self, dt: f32) {
        self.rise -= dt;
        if self.rise < 0.0 {
            self.rise = SPEED_EVERY;
            self.speed = (self.speed + SPEED_STEP).min(TOP_SPEED);
        }
        if !self.flying {
            self.wait -= dt * WAIT_FALLS;
            if self.wait < 0.0 {
                self.wait = 0.0;
                self.flying = true;
            }
        }
    }

    /// Its flight of `dt` seconds (`0x5A9152`), `scale` world units a unit of its speed along its
    /// heading. Where the cell it comes into `stops` it and its own does not, it stays and turns
    /// back along the axis of the step that crossed into it, off the court's walls (`0x5A9403`);
    /// where the cell it comes into does not stop it and lies outside the court's rows, past a
    /// bat (`0x5A9273`, `0x5A9289`), or where both cells stop it (`0x5A967E`), it is lost
    /// ([`Ball::lose`]). Whether it was lost. Its turns lie in the world's plane
    /// (docs/decisions/drawing.md, "Pong's turns in the world's plane").
    pub fn fly(
        &mut self,
        dt: f32,
        scale: f32,
        (stops, cell_of): (impl Fn(Cell) -> bool, impl Fn([f32; 2]) -> Cell),
        dice: &mut impl Dice,
    ) -> bool {
        if !self.flying {
            return false;
        }
        let step = self.speed * scale * dt;
        let next = [
            self.place[0] + self.heading[0] * step,
            self.place[1] + self.heading[1] * step,
        ];
        let (here, there) = (cell_of(self.place), cell_of(next));
        match (stops(here), stops(there)) {
            (_, false) if there.1 < ROWS.0 || there.1 > ROWS.1 => {
                self.lose(dice);
                true
            }
            (_, false) => {
                self.place = next;
                false
            }
            (true, true) => {
                self.lose(dice);
                true
            }
            (false, true) => {
                // Back along the axis whose step crossed into the stopping cell.
                let across = there.0 != here.0 && stops((there.0, here.1));
                let along = there.1 != here.1 && stops((here.0, there.1));
                if across || !along {
                    self.heading[0] = -self.heading[0];
                }
                if along || !across {
                    self.heading[1] = -self.heading[1];
                }
                false
            }
        }
    }

    /// Lost: back at its start, its heading its aim turned anew ([`Ball::turn`]), standing, its
    /// speed 250 and its next rise in 10 s (the ball's action 8, `0x7BD560`).
    fn lose(&mut self, dice: &mut impl Dice) {
        self.turn(dice);
        self.place = self.start;
        self.flying = false;
        self.wait = 1.0;
        self.speed = START_SPEED;
        self.rise = SPEED_AFTER_LOSS;
    }

    /// Whether it comes back off the bat of the side `bat` at `at` (`0x5ABD80`): near it and going
    /// toward it, it turns back along the rows; the experience it gives the bat's holder.
    pub fn returns(&mut self, bat: Bat, at: [f32; 2]) -> Option<u32> {
        if !self.flying {
            return None;
        }
        let inward = bat.inward();
        // Within 30 of the bat's row on the court's side, within 80 across, and coming at it.
        let near = (self.place[1] - at[1]) * inward < REACH_ALONG
            && (self.place[0] - at[0]).abs() < REACH_ACROSS;
        if !near || self.heading[1] * inward >= 0.0 {
            return None;
        }
        self.heading[1] = -self.heading[1];
        Some(experience(self.speed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawning::Rng;

    const CELL: f32 = 53.665_63;

    fn cell_of([x, y]: [f32; 2]) -> Cell {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a test's world point, whole cells"
        )]
        let cell = ((x / CELL).floor() as i32, (y / CELL).floor() as i32);
        cell
    }

    fn centre((x, y): Cell) -> [f32; 2] {
        #[expect(clippy::cast_precision_loss, reason = "a test's cell")]
        let point = [(x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL];
        point
    }

    #[test]
    fn the_heros_bat_holds_a_hero_nearer_than_their_sizes_together() {
        // docs/re/effects.md, "The scripts' Pong": the bat's 150 and a hero's 50.
        let bat = [1000.0, 2000.0];
        let sizes = [150.0, crate::arrows::size(0)];
        // 190 along the rows, at its x, either way; 200 is not nearer.
        assert!(holds(bat, [1000.0, 2190.0], sizes));
        assert!(holds(bat, [1000.0, 1810.0], sizes));
        assert!(!holds(bat, [1000.0, 2200.0], sizes));
        // 150 along and 150 across, some 212 off.
        assert!(!holds(bat, [1150.0, 1850.0], sizes));
        assert!(holds(bat, [1100.0, 1850.0], sizes));
    }

    #[test]
    fn a_ball_waits_two_seconds_then_flies_and_speeds_up() {
        let mut ball = Ball::new(centre((5401, 5147)), [0.0, 1.0]);
        for _ in 0..19 {
            ball.tick(0.1);
        }
        assert!(!ball.flying);
        ball.tick(0.2);
        assert!(ball.flying);
        // 20 every 5 s, to 1,000 at most.
        let mut ball = Ball::new([0.0; 2], [0.0, 1.0]);
        for _ in 0..51 {
            ball.tick(0.1);
        }
        assert_eq!(ball.speed, 270.0);
        for _ in 0..400 {
            ball.tick(1.0);
        }
        assert_eq!(ball.speed, TOP_SPEED);
    }

    #[test]
    fn a_ball_returns_off_a_bat_coming_at_it_and_gives_its_experience() {
        let bat = centre((5406, 5161));
        // A cell short of its row it is not yet near; 20 short it is.
        let mut ball = Ball::new(centre((5406, 5160)), [0.0, 1.0]);
        ball.flying = true;
        assert_eq!(ball.returns(Bat::Hero, bat), None);
        ball.place = [bat[0], bat[1] - 20.0];
        assert_eq!(ball.returns(Bat::Hero, bat), Some(100));
        assert!(ball.heading[1] < 0.0);
        // Going away from it, or past it across, it does not.
        assert_eq!(ball.returns(Bat::Hero, bat), None);
        let mut wide = Ball::new([bat[0] + 90.0, bat[1] - 20.0], [0.0, 1.0]);
        wide.flying = true;
        assert_eq!(wide.returns(Bat::Hero, bat), None);
        // The other bat turns it back toward the higher rows.
        let other = centre((5406, 5133));
        let mut ball = Ball::new([other[0], other[1] + 20.0], [0.0, -1.0]);
        ball.flying = true;
        assert_eq!(ball.returns(Bat::Other, other), Some(100));
        assert!(ball.heading[1] > 0.0);
        assert_eq!(experience(TOP_SPEED), 1_600);
        assert!(follows(5398) && follows(5419) && !follows(5420));
    }

    /// The frame's +y on the world's ground: down the screen, toward +x +y.
    const AIM: [f32; 2] = [
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    ];

    /// A ball flying from the cell `at`'s centre along `heading`, started at (5401, 5147).
    fn flying(at: Cell, heading: [f32; 2]) -> Ball {
        let mut ball = Ball::new(centre((5401, 5147)), AIM);
        ball.place = centre(at);
        ball.heading = heading;
        ball.flying = true;
        ball
    }

    /// Whether `ball` was lost: back at its start and standing, its speed its start's.
    fn lost(ball: &Ball) -> bool {
        ball.place == centre((5401, 5147)) && !ball.flying && ball.speed == START_SPEED
    }

    #[test]
    fn a_ball_bounces_off_a_wall_it_comes_into_from_a_free_cell_in_the_rows_or_out_of_them() {
        // docs/re/effects.md, "The scripts' Pong": a stopping cell entered from a free one turns
        // it back along the step's axis (`0x5A9403`).
        let mut dice = Rng::of(0, 0, 5);
        // A wall along the column 5420.
        let stops = |(x, _): Cell| x >= 5420;
        let mut ball = flying((5419, 5147), [1.0, 0.0]);
        assert!(!ball.fly(0.5, 1.0, (stops, cell_of), &mut dice));
        assert_eq!(ball.place, centre((5419, 5147)));
        assert!(ball.flying && ball.heading == [-1.0, 0.0]);
        // Past the hero's bat, a stopping cell turns it back too, whatever its row.
        let stops = |(_, y): Cell| y > 5170;
        let mut ball = flying((5406, 5170), [0.0, 1.0]);
        assert!(!ball.fly(0.5, 1.0, (stops, cell_of), &mut dice));
        assert!(ball.flying && ball.heading == [0.0, -1.0]);
    }

    #[test]
    fn a_ball_crossing_a_corner_turns_back_along_the_axis_of_the_stopping_neighbour() {
        // docs/re/effects.md, "The scripts' Pong": off the court's walls along the axis of the
        // stopping neighbour (`0x5A9403`); a step of 1.65 cells each way, from (5410, 5147) into
        // (5412, 5149).
        /// Whether a cell stops the ball.
        type Stops = fn(Cell) -> bool;
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let cases: [(Stops, [f32; 2]); 4] = [
            // A wall of columns: back across.
            (|(x, _)| x >= 5412, [-half, half]),
            // A wall of rows: back along.
            (|(_, y)| y >= 5149, [half, -half]),
            // A lone corner, or both walls: back both ways.
            (|cell| cell == (5412, 5149), [-half, -half]),
            (|(x, y)| x >= 5412 || y >= 5149, [-half, -half]),
        ];
        for (index, (stops, heading)) in cases.into_iter().enumerate() {
            let mut ball = flying((5410, 5147), [half, half]);
            assert!(!ball.fly(0.5, 1.0, (stops, cell_of), &mut Rng::of(0, 0, 5)));
            assert_eq!(ball.heading, heading, "the case {index}");
            assert_eq!(ball.place, centre((5410, 5147)));
        }
    }

    #[test]
    fn a_ball_is_lost_entering_a_free_row_past_a_bat_or_where_both_its_cells_stop_it() {
        // docs/re/effects.md, "The scripts' Pong": a free cell of a row of 5132 or less or 5162
        // or more loses it (`0x5A9273`, `0x5A9289`), as do two stopping cells (`0x5A967E`).
        let mut dice = Rng::of(0, 0, 5);
        let free = |_: Cell| false;
        // Toward the higher rows from the hero's bat's row, the step that enters 5162.
        let mut ball = flying((5406, 5161), [0.0, 1.0]);
        assert!(!ball.fly(0.1, 1.0, (free, cell_of), &mut dice));
        assert_eq!(cell_of(ball.place), (5406, 5161));
        assert!(ball.fly(0.1, 1.0, (free, cell_of), &mut dice));
        assert!(lost(&ball));
        // Toward the lower rows from the other bat's row, the step that enters 5132.
        let mut ball = flying((5407, 5133), [0.0, -1.0]);
        assert!(!ball.fly(0.1, 1.0, (free, cell_of), &mut dice));
        assert!(ball.fly(0.1, 1.0, (free, cell_of), &mut dice));
        assert!(lost(&ball));
        // Within the rows, a free cell lets it fly on.
        let mut ball = flying((5406, 5147), [1.0, 0.0]);
        assert!(!ball.fly(0.5, 1.0, (free, cell_of), &mut dice));
        assert_eq!(cell_of(ball.place), (5408, 5147));
        // Its own cell and the next both stopping it, it is lost where it stands in the rows.
        let walled = |(x, _): Cell| x >= 5410;
        let mut ball = flying((5410, 5147), [1.0, 0.0]);
        assert!(ball.fly(0.5, 1.0, (walled, cell_of), &mut dice));
        assert!(lost(&ball));
    }

    #[test]
    fn a_lost_ball_turns_from_the_frames_y_whatever_its_last_heading() {
        // docs/re/effects.md, "The scripts' Pong": its direction the frame's +y turned by
        // `rand() / 32767 − 0.5` radians (`0x5A92B4`, `0x529720`).
        let walled = |_: Cell| true;
        let mut turns = Vec::new();
        for seed in 0..64 {
            let mut dice = Rng::of(seed, 0, 5);
            let mut ball = flying((5406, 5147), [1.0, 0.0]);
            assert!(ball.fly(0.5, 1.0, (walled, cell_of), &mut dice));
            let [x, y] = ball.heading;
            assert!((x.hypot(y) - 1.0).abs() < 1e-5);
            let turn = (AIM[0] * y - AIM[1] * x).atan2(AIM[0] * x + AIM[1] * y);
            assert!(turn.abs() <= 0.5 + 1e-5, "{turn}");
            turns.push(turn);
        }
        // Either way about the aim, not about the heading it was lost along.
        assert!(turns.iter().any(|&turn| turn < -0.1) && turns.iter().any(|&turn| turn > 0.1));
        // A ball made turns from its aim as one lost does, by the same roll.
        let mut made = Ball::new(centre((5401, 5147)), AIM);
        assert_eq!(made.heading, AIM);
        made.turn(&mut Rng::of(3, 0, 5));
        let mut ball = flying((5406, 5147), [-1.0, 0.0]);
        assert!(ball.fly(0.5, 1.0, (walled, cell_of), &mut Rng::of(3, 0, 5)));
        assert_eq!(made.heading, ball.heading);
        assert_ne!(made.heading, AIM);
    }
}
