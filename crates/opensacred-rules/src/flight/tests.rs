use std::f32::consts::{FRAC_1_SQRT_2, SQRT_2};

use super::*;

/// World units of a unit of the models, the game's: the original's 1.92 pixels a unit of its
/// models over its ground's pixels a world unit.
const SCALE: f32 = 1024.0 / 534.0 * 53.665_63 * SQRT_2 / 96.0;
/// The camera's tilt, `2/√5`.
const TILT: f32 = 0.894_427_2;
/// The world's unit lines on the ground across the screen, along (1, −1), and down it, along
/// (1, 1).
const ACROSS: Spot = Spot::new(FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
const DOWN: Spot = Spot::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2);

/// The game's effects' frame: a unit [`SCALE`] world units across the screen and high, and
/// [`TILT`] of that down it.
fn screen() -> Frame {
    Frame {
        across: ACROSS * SCALE,
        down: DOWN * (SCALE * TILT),
        up: SCALE,
    }
}

/// The angle from `a` to `b`, positive toward `a`'s left.
fn angle(a: Spot, b: Spot) -> f32 {
    (a.x * b.y - a.y * b.x).atan2(a.x * b.x + a.y * b.y)
}

fn dot(a: Spot, b: Spot) -> f32 {
    a.x * b.x + a.y * b.y
}

fn unit(spot: Spot) -> Spot {
    spot * (1.0 / spot.length())
}

#[test]
fn a_fan_turns_in_the_effects_frame() {
    let frame = screen();
    // The angle on the ground of a bolt turned by 0.35 off `base`, to the same side.
    let ground = |base: Spot| {
        let turned = angle(base, fanned(frame, base, 0.35));
        assert!(turned > 0.0);
        turned
    };
    // Narrower across the screen, wider up and down it, about the same along a world axis.
    assert!((0.3..0.34).contains(&ground(ACROSS)));
    assert!((0.36..0.4).contains(&ground(DOWN)));
    assert!((0.33..0.37).contains(&ground(Spot::new(1.0, 0.0))));
    let x = Spot::new(1.0, 0.0);
    assert!((fanned(frame, x, 0.0) - x).length() < 1e-6);
    // A line of 124.5 world units across the screen is 82.1 frame units long, the original's
    // 82.09 to the goblin of #4224; up the screen, 124.5 is 91.8 of them.
    assert!((in_frame(frame, ACROSS * 124.5).length() - 82.1).abs() < 0.1);
    assert!((in_frame(frame, DOWN * 124.5).length() - 91.8).abs() < 0.1);
    // The original's splinters' directions in the frame, its line (−82.09, 0): the turn by
    // `15/82.09` toward the frame's second axis's less, up the screen.
    let line = ACROSS * -1.0;
    let first = unit(in_frame(frame, fanned(frame, line, -15.0 / 82.09)));
    assert!(
        (first - Spot::new(-0.983, 0.182)).length() < 1e-3,
        "{first:?}"
    );
    let last = unit(in_frame(frame, fanned(frame, line, 30.0 / 82.09)));
    assert!(
        (last - Spot::new(-0.934, -0.357)).length() < 1e-3,
        "{last:?}"
    );
    assert!(dot(fanned(frame, line, 30.0 / 82.09), DOWN) < 0.0);
}

#[test]
fn the_purgatory_homes_at_its_speed_in_the_effects_frame() {
    let frame = screen();
    let here = Spot::new(1000.0, 2000.0);
    // 40 of the frame a second: 60.6 world units across the screen, as the original's 60.4
    // seen for #4224, and 54.2 up or down it.
    let a_second = |line: Spot| (homed(frame, here, here + line * 500.0, 40.0) - here).length();
    assert!((a_second(ACROSS * -1.0) - 60.6).abs() < 0.1);
    assert!((a_second(DOWN) - 54.2).abs() < 0.1);
    // Along its line, and never past its target.
    let toward = here + Spot::new(300.0, -40.0);
    let next = homed(frame, here, toward, 40.0);
    assert!(dot(unit(next - here), unit(toward - here)) > 0.9999);
    assert_eq!(
        homed(frame, here, here + ACROSS * 30.0, 40.0),
        here + ACROSS * 30.0
    );
}

#[test]
fn a_homing_flight_turns_and_steps_in_the_effects_frame_in_three_dimensions() {
    let frame = screen();
    let flat = |spot: Spot| Point::new(spot, 0.0);
    let length = |p: Point| (p.ground.x.powi(2) + p.ground.y.powi(2) + p.height.powi(2)).sqrt();
    let along = |p: Point, q: Point| {
        (p.ground.x * q.ground.x + p.ground.y * q.ground.y + p.height * q.height)
            / (length(p) * length(q))
    };
    let (right, down) = (flat(ACROSS), flat(DOWN));
    // Straight on across the screen, a step of 10 of the frame is 15.16 world units; down the
    // screen, 13.56.
    let (heading, step) = homing(frame, right, flat(ACROSS * 500.0), |angle| angle, 10.0);
    assert!(along(heading, right) > 0.9999 && (length(heading) - 1.0).abs() < 1e-5);
    assert!((length(step) - 15.16).abs() < 0.01, "{}", length(step));
    let (heading, step) = homing(frame, down, flat(DOWN * 500.0), |angle| angle, 10.0);
    assert!(along(heading, down) > 0.9999);
    assert!((length(step) - 13.56).abs() < 0.01, "{}", length(step));
    // A neck as high over the ground ahead as it is far, of the world: turned by at most 0.1 rad
    // of the frame, the flight rises by that, its step still 10 of the frame.
    let to = Point::new(ACROSS * 100.0, 100.0);
    let (heading, step) = homing(frame, right, to, |angle| angle.min(0.1), 10.0);
    let [x, y, z] = frame.frame(heading);
    let turned = z / (x * x + y * y + z * z).sqrt();
    assert!((turned - 0.1_f32.sin()).abs() < 1e-3, "{turned}");
    let [x, y, z] = frame.frame(step);
    assert!(((x * x + y * y + z * z).sqrt() - 10.0).abs() < 1e-3);
    assert!(step.height > 0.0);
    // Turned the whole way: along its line.
    let (heading, _) = homing(frame, right, to, |angle| angle, 10.0);
    assert!(along(heading, to) > 0.999);
    // With no line to turn toward, straight on.
    let (heading, _) = homing(frame, right, flat(ACROSS * 3.0), |angle| angle, 10.0);
    assert!(along(heading, right) > 0.9999);
}

#[test]
fn a_bolt_flies_faster_across_the_screen_than_up_it() {
    let frame = screen();
    // Along a world axis, as the railgun of 400 went 570 a second (#2018).
    for axis in [Spot::new(1.0, 0.0), Spot::new(0.0, 1.0)] {
        assert!((scale(frame, axis) - 1.429).abs() < 0.002);
    }
    assert!((scale(frame, ACROSS) - SCALE).abs() < 1e-4);
    assert!((scale(frame, DOWN) - SCALE * TILT).abs() < 1e-4);
    assert!(scale(frame, Spot::new(0.0, 0.0)).is_finite());
}

#[test]
fn a_bolt_slows_by_its_time_to_a_stop() {
    assert!((bolt_speed(500.0, 300.0, 1.0) - 200.0).abs() < 1e-4);
    assert_eq!(bolt_speed(500.0, 300.0, 2.0), 0.0);
    assert_eq!(bolt_speed(400.0, 0.0, 5.0), 400.0);
}

#[test]
fn the_breath_steps_and_its_wall_spreads_in_the_effects_frame() {
    let frame = screen();
    // 100 of the frame: 151.6 world units across the screen, 135.6 up or down it.
    assert!((stepped(frame, ACROSS, 100.0).length() - 151.6).abs() < 0.1);
    assert!((stepped(frame, DOWN * -1.0, 100.0).length() - 135.6).abs() < 0.1);
    assert!(dot(unit(stepped(frame, DOWN, 100.0)), DOWN) > 0.9999);
    // A way to the left on the screen: its first fires 30 of the frame up and down the screen,
    // 28.8 world units along each of the world's x and y, as the original's of 32.8 were 31.5
    // (#4224).
    let fire = across(frame, ACROSS * -1.0, 30.0);
    assert!(dot(unit(fire), DOWN).abs() > 0.9999);
    assert!((fire.x.abs() - 28.76).abs() < 0.01 && (fire.y.abs() - 28.76).abs() < 0.01);
    // A way down the screen: across it on the screen, of the whole scale.
    let fire = across(frame, DOWN, 30.0);
    assert!(dot(unit(fire), ACROSS).abs() > 0.9999);
    assert!((fire.length() - 30.0 * SCALE).abs() < 0.01);
}

#[test]
fn a_line_of_no_length_or_of_none_finite_has_no_unit() {
    assert_eq!(super::unit([3.0, 4.0]), Some([0.6, 0.8]));
    assert_eq!(super::unit([0.0; 3]), None);
    assert_eq!(super::unit([f32::MAX, f32::MAX, 0.0]), None);
}

#[test]
fn a_homing_flight_turns_in_the_plane_of_its_heading_and_its_line() {
    let frame = screen();
    let length = |v: [f32; 3]| v.iter().map(|c| c * c).sum::<f32>().sqrt();
    let dot = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    // A heading and a line of no axis of the frame: turned by 0.1 of the frame toward the line,
    // in the plane of both.
    let heading = Point::new(Spot::new(0.8, 0.3), 0.5);
    let to = Point::new(Spot::new(-0.2, 0.9), 0.4);
    let (turned, step) = homing(frame, heading, to, |_| 0.1, 10.0);
    let [h, a, t] = [heading, to, turned].map(|p| {
        let v = frame.frame(p);
        v.map(|c| c / length(v))
    });
    assert!(
        (dot(h, t).acos() - 0.1).abs() < 1e-3,
        "{}",
        dot(h, t).acos()
    );
    let normal = cross(h, a);
    assert!(dot(normal, t).abs() < 1e-4, "{}", dot(normal, t));
    assert!(dot(a, t) > dot(a, h));
    assert!((length(frame.frame(step)) - 10.0).abs() < 1e-3);
    // A line some 0.01 off: the cosine taken at 0.9999 of itself turns the flight past it.
    let x = Spot::new(1.0, 0.0);
    let near = Point::new(x, 0.0);
    let off = Point::new(x, 0.01_f32.tan() * SCALE / scale(frame, x));
    let (turned, _) = homing(frame, near, off, |angle| angle, 10.0);
    let [n, o, t] = [near, off, turned].map(|p| {
        let v = frame.frame(p);
        v.map(|c| c / length(v))
    });
    assert!(
        (dot(n, o).acos() - 0.01).abs() < 1e-3,
        "{}",
        dot(n, o).acos()
    );
    assert!(dot(n, t).acos() > 0.015, "{}", dot(n, t).acos());
}

#[test]
fn the_walls_spread_lies_square_to_the_way_in_the_frame_whatever_the_way() {
    let frame = screen();
    // Along the world's x, no axis of the frame: its spread square to the way there.
    for way in [Spot::new(1.0, 0.0), Spot::new(0.6, -0.8)] {
        let fire = in_frame(frame, across(frame, way, 30.0));
        let line = in_frame(frame, way);
        assert!(dot(unit(fire), unit(line)).abs() < 1e-5);
        assert!((fire.length() - 30.0).abs() < 1e-3);
    }
}
