//! The effects' flights in their own frame (docs/re/effects.md, "Their flight", "The frames of
//! the offsets about a point"): their speeds, turns and reaches are the frame's, which the game
//! gives as a [`Frame`]. Here are a homing flight's turn and step ([`homing`]), the purgatory's
//! homing on the ground ([`homed`]), a fan's turned line ([`fanned`]), the breath's step and its
//! wall's spread ([`stepped`], [`across`]), a bolt's speed ([`bolt_speed`]) and the world units of
//! a unit of the frame along a heading ([`scale`]).

use crate::arrows::{Frame, Point};
use crate::minds::Spot;

/// The frame's vector on the ground of the world's `line` on the ground, its height left out.
pub fn in_frame(frame: Frame, line: Spot) -> Spot {
    let [x, y, _] = frame.frame(Point::new(line, 0.0));
    Spot::new(x, y)
}

/// The world's vector on the ground of the frame's vector `line` on the ground.
fn on_ground(frame: Frame, line: Spot) -> Spot {
    frame.world([line.x, line.y, 0.0]).ground
}

/// `v` of unit length, none where its length is 0 or not finite.
pub(crate) fn unit<const N: usize>(v: [f32; N]) -> Option<[f32; N]> {
    let recip = 1.0 / v.iter().map(|c| c * c).sum::<f32>().sqrt();
    (recip.is_finite() && recip > 0.0).then(|| v.map(|c| c * recip))
}

/// `spot` of unit length, else `or`.
fn unit_or(spot: Spot, or: Spot) -> Spot {
    unit([spot.x, spot.y]).map_or(or, |[x, y]| Spot::new(x, y))
}

/// A homing flight's turn and step (`0x5A7DBF` to `0x5A853E`), all of it in `frame` in three
/// dimensions: the world's `heading` turned toward the world's line `to` by `turn` of its angle
/// off it (radians of the frame), and the step of `travel` frame units along the turned heading.
/// Its new heading, of unit length, and its step, both the world's.
pub fn homing(
    frame: Frame,
    heading: Point,
    to: Point,
    turn: impl Fn(f32) -> f32,
    travel: f32,
) -> (Point, Point) {
    let along = unit(frame.frame(heading)).unwrap_or([0.0, 0.0, 1.0]);
    let aim = unit(frame.frame(to)).unwrap_or([0.0; 3]);
    let dot: f32 = along.iter().zip(aim).map(|(a, b)| a * b).sum();
    let angle = (dot * 0.9999).clamp(-1.0, 1.0).acos();
    let turned = unit(cross(along, aim)).map_or(along, |axis| {
        // About an axis square to it, a turn by `a` is `v cos a + (axis × v) sin a`.
        let (sin, cos) = turn(angle).sin_cos();
        let side = cross(axis, along);
        let turned = [0, 1, 2].map(|i| along[i] * cos + side[i] * sin);
        unit(turned).unwrap_or(along)
    });
    let world = frame.world(turned);
    let heading = unit([world.ground.x, world.ground.y, world.height])
        .map_or(heading, |[x, y, z]| Point::new(Spot::new(x, y), z));
    (heading, frame.world(turned.map(|c| c * travel)))
}

/// `a × b`.
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The purgatory's place on the ground after it homes from `here` toward `toward` by `travel` of
/// `frame`, never past it (`0x5A780B` to `0x5A79D0`): along the ground, stopping at its target
/// (docs/decisions/arts.md, "Purgatory homes on the ground and stops on its target").
pub fn homed(frame: Frame, here: Spot, toward: Spot, travel: f32) -> Spot {
    let line = in_frame(frame, toward - here);
    let length = line.length();
    if length <= travel {
        return toward;
    }
    here + on_ground(frame, line * (travel / length))
}

/// The direction on the ground of a fan's bolt at `angle` off the line `base`
/// ([`crate::spells::fan`]), the whirlwind's and the splinters': turned in `frame`, as their
/// makers turn the line there (`0x5250F4` to `0x52518B`, `0x525A78` to `0x525B62`), so that the
/// fan is narrower across the screen and wider up and down it than on the ground.
pub fn fanned(frame: Frame, base: Spot, angle: f32) -> Spot {
    let line = in_frame(frame, base);
    let (sin, cos) = angle.sin_cos();
    let turned = Spot::new(line.x * cos - line.y * sin, line.x * sin + line.y * cos);
    unit_or(on_ground(frame, turned), base)
}

/// The breath's step on the ground of `travel` of `frame` along its way `direction`
/// (`0x5A6DF7` to `0x5A7040`).
pub fn stepped(frame: Frame, direction: Spot, travel: f32) -> Spot {
    let way = unit_or(in_frame(frame, direction), Spot::new(1.0, 0.0));
    on_ground(frame, way * travel)
}

/// The offset on the ground of a fire of the breath's wall at `spread` of `frame` across the
/// breath's way `direction` (`0x5B3DC4` to `0x5B3E39`), so that the wall lies across the way as
/// the screen shows it.
pub fn across(frame: Frame, direction: Spot, spread: f32) -> Spot {
    let way = unit_or(in_frame(frame, direction), Spot::new(1.0, 0.0));
    on_ground(frame, Spot::new(-way.y, way.x) * spread)
}

/// How many world units a flight goes along the world's unit `heading` on the ground for each
/// unit of `frame`'s speed (`0x5AA330` by `0x623AD0`, #2018): the more across the screen, the
/// more (**seen**: the railgun of 400 going 570 a second along the world's x and along its y).
pub fn scale(frame: Frame, heading: Spot) -> f32 {
    1.0 / in_frame(frame, heading).length().max(f32::EPSILON)
}

/// A bolt's speed in its frame once it has flown `flown` seconds: its course's `speed` less
/// `slows` a second, never below 0 (docs/decisions/arts.md, "Daemon's 1103 bolt slows by the
/// time").
pub fn bolt_speed(speed: f32, slows: f32, flown: f32) -> f32 {
    (speed - slows * flown).max(0.0)
}

#[cfg(test)]
mod tests;
