//! The Daemon's breath of fire's flight (docs/re/arts.md, "The Daemon's"; docs/re/effects.md,
//! "The breath (1006)"): its speed and hop by its time ([`speed`], [`height`]), its aim in the
//! effects' frame ([`aimed`]), its step, turned back before a cell that it may not pass
//! ([`step`]), its stop ([`stops`]), and the wall of fires that it then lays in pairs
//! ([`wall_spreads`], [`walls_due`]).

use crate::arrows::{Frame, Point};
use crate::flight;
use crate::minds::Spot;

/// How far the breath flies at most, of the effects' frame (`cParticleSystem_walloffire`).
pub const MOST: f32 = 650.0;

/// The breath's speed at its start, of the effects' frame a second (its start's `+0x98`,
/// `0x7AE630`).
const START_SPEED: f32 = 150.0;
/// The seconds of the breath's hop, over which its speed and its height fall to 0 (the handler's
/// case `0x87`, its `+0x84` at `0x5A566F`; docs/re/effects.md, "The breath (1006)").
const HOP_SECONDS: f32 = 10.0;
/// The rate of the breath's bounces, in radians a second (its `+0xB0`, `0x5A5689`).
pub const HOP_RATE: f32 = 3.0;

/// The breath's speed at its time `t` in seconds, of the effects' frame: [`START_SPEED`] falling
/// to 0 over [`HOP_SECONDS`], not below 0.
pub fn speed(t: f32) -> f32 {
    (START_SPEED * (1.0 - t / HOP_SECONDS)).max(0.0)
}

/// How high over the ground the breath bounces at its time `t`, its start `rise` over the ground:
/// `rise` falling to 0 over [`HOP_SECONDS`], times `|cos ωt|`, `ω` [`HOP_RATE`].
pub fn height(t: f32, rise: f32) -> f32 {
    ((1.0 - t / HOP_SECONDS) * rise * (HOP_RATE * t).cos().abs()).max(0.0)
}

/// How often the breath, stopped, asks for its wall's pair of fires, in seconds (`+0x20B0`;
/// docs/re/effects.md, "The breath (1006)").
pub const WALL_EVERY: f32 = 0.15;
/// How long each fire of the breath's wall burns, in seconds: its event's `+0x48`, the breath's
/// own, which its start keeps (`FX_WALLOFFIRE_LINE`, `+0x20A4`; docs/re/effects.md, "A fire of
/// its wall (1007)").
pub const WALL_BURNS: f32 = 10.0;

/// The spreads across its line at which the stopped breath lays its wall's fires in pairs, one on
/// each side: at each [`WALL_EVERY`] the spread grown at 200 a second, up to 200 (**estimate**: six
/// pairs, 30 to 180).
pub fn wall_spreads() -> Vec<f32> {
    (1..)
        .map(|k: u16| 200.0 * WALL_EVERY * f32::from(k))
        .take_while(|&spread| spread < 200.0)
        .collect()
}

/// How many pairs of its wall's fires the stopped breath has laid at its time `t` since it
/// stopped, `laid` of them before: one more at each [`WALL_EVERY`], `count` at most.
pub fn walls_due(laid: usize, t: f32, count: usize) -> usize {
    let due = |laid: usize| WALL_EVERY * f32::from(u16::try_from(laid + 1).unwrap_or(u16::MAX));
    (laid..count)
        .find(|&laid| t < due(laid))
        .unwrap_or(count.max(laid))
}

/// A breath's way toward the world's `line` from its maker (`0x51AA29` to `0x51AB59`), on foot,
/// the 65 that the original takes off a rider's never taken: its direction on the ground; the
/// ground's share of the line in three dimensions of `frame`, which its step takes, so that it
/// goes the slower along the ground toward a point above or below its maker (`0x51AB88` to
/// `0x51ABA6`), 1 for no line at all; and how far it flies, of the frame, [`MOST`] at most.
pub fn aimed(frame: Frame, line: Point) -> (Spot, f32, f32) {
    let ground = line.ground.length();
    let direction = if ground > 0.0 && ground.is_finite() {
        line.ground * (1.0 / ground)
    } else {
        Spot::new(1.0, 0.0)
    };
    let [x, y, z] = frame.frame(line);
    let length = (x * x + y * y + z * z).sqrt();
    let share = if length > 0.0 {
        (x * x + y * y).sqrt() / length
    } else {
        1.0
    };
    (direction, share, length.min(MOST))
}

/// How far the breath goes along its way in `dt` seconds at its time `t`, of the effects' frame:
/// its [`speed`] by the ground's `share` of its way ([`aimed`]).
pub fn travel(t: f32, share: f32, dt: f32) -> f32 {
    speed(t) * share * dt
}

/// The breath's place after `travel` of `frame` from `here` along `direction` (`0x5A6DF7` to
/// `0x5A7040`), and its direction after: where it may not pass the place's cell (`passes`, one
/// neither walked on nor flown over by an arrow, `0x636D20` at `0x5A7039`), it stays and turns
/// about (docs/decisions/arts.md, "Hops turned back before a barred cell").
pub fn step(
    frame: Frame,
    (here, direction): (Spot, Spot),
    travel: f32,
    passes: impl FnOnce(Spot) -> bool,
) -> (Spot, Spot) {
    let at = here + flight::stepped(frame, direction, travel);
    if passes(at) {
        (at, direction)
    } else {
        (here, direction * -1.0)
    }
}

/// Whether the breath stops at its time `t`: its way from its start `way`, its hop's height
/// too, as long as its `distance` in three dimensions of `frame` (`0x7AE290`), or its [`speed`]
/// spent.
pub fn stops(frame: Frame, way: Point, distance: f32, t: f32) -> bool {
    let [x, y, z] = frame.frame(way);
    (x * x + y * y + z * z).sqrt() >= distance || speed(t) <= 0.0
}

#[cfg(test)]
mod tests;
