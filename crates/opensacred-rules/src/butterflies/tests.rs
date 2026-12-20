use super::*;
use crate::spawning::Rng;

#[test]
fn a_swarm_is_rolled_of_three_to_six_butterflies_at_twenty_to_forty() {
    let mut dice = Rng::of(0, 0, 0x369);
    let mut counts = [0_u32; 7];
    let mut glows = 0;
    for _ in 0..2000 {
        let swarm = Swarm::new(&mut dice);
        let [x, y] = swarm.way;
        assert!(((x * x + y * y).sqrt() - 1.0).abs() < 1e-5);
        assert!((0.0..=0.3).contains(&swarm.turn));
        assert!((20.0..=40.0).contains(&swarm.speed) && swarm.speed.fract() == 0.0);
        counts[swarm.flies.len()] += 1;
        glows += u32::from(swarm.glow);
        for fly in &swarm.flies {
            let [x, y, z] = fly.offset;
            assert!(x.abs() <= 5.0 && y.abs() <= 5.0 && (8.0..=32.0).contains(&z));
            assert_eq!((fly.velocity, fly.timer, fly.life), ([0.0; 3], 0.0, LIFE));
            assert!(fly.colour.iter().all(|c| (0.0..=1.0).contains(c)));
        }
    }
    assert_eq!(counts[..3], [0; 3]);
    assert!(counts[3..].iter().all(|&n| n > 400), "{counts:?}");
    // One in 31 glows: some 65 of 2000.
    assert!((40..90).contains(&glows), "{glows}");
}

#[test]
fn a_butterfly_flutters_about_the_point_above_its_swarm_and_its_life_loops() {
    let mut dice = Rng::of(0, 0, 7);
    let mut fly = Fly::new(&mut dice);
    // Its first frame turns it at once, at most FLUTTER and PULL a second.
    fly.update(0.05, &mut dice);
    let speed = fly.velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!(speed > 0.0 && speed <= FLUTTER + PULL + 1e-4, "{speed}");
    assert!((0.45..=1.15).contains(&fly.timer), "{}", fly.timer);
    assert!((fly.life - (LIFE - 5.0)).abs() < 1e-3);
    // Its life of 255 falls 100 a second and loops: after 3 s more, 255 − 305 + 255.
    for _ in 0..60 {
        fly.update(0.05, &mut dice);
    }
    assert!((fly.life - 205.0).abs() < 0.01, "{}", fly.life);
    // Pulled toward the point above its swarm, it stays about it.
    for _ in 0..4000 {
        fly.update(0.05, &mut dice);
        let [x, y, z] = fly.offset;
        assert!(x.abs() < 40.0 && y.abs() < 40.0 && (z - ABOVE).abs() < 40.0);
    }
}

#[test]
fn the_swarms_ways_and_their_butterflies_places_spread_every_way() {
    let mut dice = Rng::of(0, 0, 11);
    let swarms: Vec<Swarm> = (0..200).map(|_| Swarm::new(&mut dice)).collect();
    assert!(swarms.iter().any(|s| s.way[0] < -0.5) && swarms.iter().any(|s| s.way[0] > 0.5));
    assert!(swarms.iter().any(|s| s.way[1] < -0.5) && swarms.iter().any(|s| s.way[1] > 0.5));
    let flies = || swarms.iter().flat_map(|s| s.flies.iter());
    assert!(flies().any(|f| f.offset[0] < -4.0) && flies().any(|f| f.offset[0] > 4.0));
    assert!(flies().any(|f| f.offset[2] < 10.0) && flies().any(|f| f.offset[2] > 30.0));
}

#[test]
fn a_butterfly_of_middle_rolls_is_grey_and_flutters_up_toward_the_point_above() {
    use crate::spawning::Script;
    // Every roll 16384: `rand()/32767` a hair above a half, a signed roll a hair above 0.
    let mut dice = Script::new(vec![16_384; 16]);
    let mut fly = Fly::new(&mut dice);
    let [x, y, z] = fly.offset;
    assert!(x.abs() < 1e-3 && y.abs() < 1e-3 && (z - 20.0).abs() < 1e-3);
    assert!(
        fly.colour.iter().all(|c| (c - 128.0 / 255.0).abs() < 1e-6),
        "{:?}",
        fly.colour
    );
    // Its colour's rolls of 0: the block's colour less its whole spread, 1 of 255.
    let rolls = vec![16_384, 16_384, 16_384, 0, 0, 0, 0];
    let low = Fly::new(&mut Script::new(rolls)).colour;
    assert!(
        low.iter().all(|c| (c - 1.0 / 255.0).abs() < 1e-6),
        "{low:?}"
    );
    // At its turn below the point above: FLUTTER along (1, 1, 1) and PULL up.
    fly.offset = [0.0; 3];
    fly.update(0.1, &mut dice);
    let along = FLUTTER / 3.0_f32.sqrt();
    let expected = [along, along, along + PULL];
    for (v, e) in fly.velocity.iter().zip(expected) {
        assert!((v - e).abs() < 1e-3, "{:?}", fly.velocity);
    }
    assert!((fly.timer - (0.5 + 0.7 * 16_384.0 / 32_767.0)).abs() < 1e-5);
    // At the point above, with no way to it, FLUTTER alone.
    let mut dice = Script::new(vec![16_384; 8]);
    fly.offset = [0.0, 0.0, ABOVE];
    fly.timer = 0.0;
    fly.update(0.1, &mut dice);
    let speed = fly.velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((speed - FLUTTER).abs() < 1e-3, "{speed}");
}

#[test]
fn a_butterflys_life_loops_only_once_it_falls_below_nothing() {
    let mut dice = Rng::of(0, 0, 5);
    let mut fly = Fly::new(&mut dice);
    // 51 frames of 5: its life of 255 at exactly 0, kept; the next frame back to 250.
    for _ in 0..51 {
        fly.update(0.05, &mut dice);
    }
    assert_eq!(fly.life, 0.0);
    fly.update(0.05, &mut dice);
    assert_eq!(fly.life, 250.0);
}
