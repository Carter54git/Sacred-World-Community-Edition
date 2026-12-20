use std::f32::consts::{FRAC_1_SQRT_2, SQRT_2};

use super::*;

/// World units of a unit of the models, the game's.
const SCALE: f32 = 1024.0 / 534.0 * 53.665_63 * SQRT_2 / 96.0;
/// The world's unit lines on the ground across the screen and down it.
const ACROSS: Spot = Spot::new(FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
const DOWN: Spot = Spot::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2);

/// The game's effects' frame: a unit [`SCALE`] world units across the screen and high, `2/√5`
/// of that down it.
fn screen() -> Frame {
    let tilt = 0.894_427_2;
    Frame {
        across: ACROSS * SCALE,
        down: DOWN * (SCALE * tilt),
        up: SCALE,
    }
}

#[test]
fn the_daemons_breath_slows_bounces_and_lays_a_wall() {
    assert_eq!((speed(0.0), speed(5.0), speed(12.0)), (150.0, 75.0, 0.0));
    assert!((travel(5.0, 0.6, 0.5) - 22.5).abs() < 1e-4);
    assert!((height(0.0, 80.0) - 80.0).abs() < 1e-5);
    assert!(height(std::f32::consts::FRAC_PI_6, 80.0) < 1e-3);
    assert_eq!(height(11.0, 80.0), 0.0);
    let spreads = wall_spreads();
    assert_eq!(spreads.len(), 6);
    assert!((spreads[0] - 30.0).abs() < 1e-4 && (spreads[5] - 180.0).abs() < 1e-3);
}

#[test]
fn the_stopped_breath_lays_a_pair_of_fires_at_each_step_of_its_wall() {
    // None at once; one at 0.15 s, two at 0.3 s; every one due by a late frame; no more than six.
    assert_eq!(walls_due(0, 0.0, 6), 0);
    assert_eq!(walls_due(0, 0.149, 6), 0);
    assert_eq!(walls_due(0, 0.15, 6), 1);
    assert_eq!(walls_due(1, 0.31, 6), 2);
    assert_eq!(walls_due(0, 0.5, 6), 3);
    assert_eq!(walls_due(2, 5.0, 6), 6);
    assert_eq!(walls_due(6, 5.0, 6), 6);
}

#[test]
fn a_breath_aims_and_reaches_in_the_effects_frame() {
    let frame = screen();
    let flat = |spot: Spot| Point::new(spot, 0.0);
    // Its reach of 650 of the frame: 985 world units across the screen, 881 up or down it.
    let (direction, share, distance) = aimed(frame, flat(ACROSS * 500.0));
    assert!((direction - ACROSS).length() < 1e-6 && (share - 1.0).abs() < 1e-6);
    assert!((distance - 500.0 / SCALE).abs() < 0.1);
    assert!((aimed(frame, flat(ACROSS * 2000.0)).2 - MOST).abs() < 1e-3);
    assert!((aimed(frame, flat(DOWN * 881.0)).2 - 649.8).abs() < 0.2);
    // Its reach counts the point's height over his: 300 of the frame across the screen and 400
    // up, 500 (#4716); its step goes along that line, the ground taking 300 of each 500 of it.
    let up = Point::new(ACROSS * (300.0 * SCALE), 400.0 * SCALE);
    let (direction, share, distance) = aimed(frame, up);
    assert!((distance - 500.0).abs() < 0.1, "{distance}");
    assert!((direction - ACROSS).length() < 1e-6);
    assert!((share - 0.6).abs() < 1e-4, "{share}");
    // No line: along the world's x, all of its step on the ground, no reach.
    assert_eq!(
        aimed(frame, Point::default()),
        (Spot::new(1.0, 0.0), 1.0, 0.0)
    );
}

#[test]
fn a_breath_turns_back_before_a_cell_that_may_not_be_walked_on_and_stops_at_its_reach() {
    let frame = screen();
    let here = Spot::new(100.0, 100.0);
    let (at, direction) = step(frame, (here, ACROSS), 100.0, |_| true);
    assert!(((at - here).length() - 151.6).abs() < 0.1 && direction == ACROSS);
    let (at, direction) = step(frame, (here, ACROSS), 100.0, |_| false);
    assert_eq!((at, direction), (here, ACROSS * -1.0));
    // As far as its distance in the frame, its hop counted; or once its speed is spent.
    let way = Point::new(ACROSS * (300.0 * SCALE), 400.0 * SCALE);
    assert!(stops(frame, way, 499.9, 1.0) && !stops(frame, way, 500.1, 1.0));
    assert!(stops(frame, Point::default(), 501.0, 10.0));
}

#[test]
fn the_breaths_hop_falls_by_its_time_and_its_share_and_step_follow_its_frame() {
    let frame = screen();
    // At 1 s: 0.9 of its rise by |cos 3|.
    assert!(
        (height(1.0, 80.0) - 71.2795).abs() < 1e-3,
        "{}",
        height(1.0, 80.0)
    );
    // Along a world axis, on the ground: all of its step there, its reach that line's length in
    // the frame.
    let x = Spot::new(1.0, 0.0);
    let (direction, share, distance) = aimed(frame, Point::new(x * 300.0, 0.0));
    assert!((direction - x).length() < 1e-6);
    assert!((share - 1.0).abs() < 1e-6, "{share}");
    assert!(
        (distance - 300.0 / flight::scale(frame, x)).abs() < 1e-2,
        "{distance}"
    );
    // A step goes along its way.
    let (at, _) = step(frame, (Spot::new(0.0, 0.0), DOWN), 100.0, |_| true);
    assert!(at.x * DOWN.x + at.y * DOWN.y > 135.0);
    // Its reach counted down the screen and up: 300 of the frame and 400, 500.
    let way = Point::new(DOWN * (300.0 * SCALE * 0.894_427_2), 400.0 * SCALE);
    assert!(stops(frame, way, 499.9, 1.0) && !stops(frame, way, 500.1, 1.0));
}
