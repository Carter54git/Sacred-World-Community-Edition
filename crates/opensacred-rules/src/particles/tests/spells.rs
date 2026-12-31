//! Tests of hero and creature spell particle systems.

use super::*;

#[test]
fn a_glyph_turns_and_its_rings_swirl_about_it_facing_the_camera() {
    let mut dice = crate::spawning::Script::new(vec![0, 32_767, 16_384, 0]);
    let mut glyph = UwGlyph::new(&mut dice);
    assert_eq!(glyph.rings[0], [-0.45, 15.0]);
    assert!((glyph.rings[1][0] - (-0.45 - 0.8 * 16_384.0 / 32_767.0)).abs() < 1e-6);
    assert_eq!(glyph.rings[1][1], 10.0);
    glyph.update(1.0);
    assert_eq!((glyph.clock, glyph.phase), (1.0, 1.0));
    glyph.update(6.0);
    assert!((glyph.phase - (7.0 - std::f32::consts::TAU)).abs() < 1e-5);
    assert_eq!(glyph.clock, 7.0);
    // The ring 0's nine points: 18 out, 20 under the rings' lift, from its turn on.
    let points = glyph.ring(0);
    let pi = std::f32::consts::PI;
    for (j, point) in points.iter().enumerate() {
        let share = f32::from(u8::try_from(j).unwrap()) / 9.0;
        let angle = (share - 0.45 * 7.0) * pi;
        assert!((point[0] - 18.0 * angle.cos()).abs() < 1e-3);
        assert!((point[1] - 18.0 * angle.sin()).abs() < 1e-3);
        assert_eq!(point[2], -20.0);
    }
    assert_eq!(glyph.ring(19)[0][2], 18.0);
    // Its band 3 to each side, across its way and the view's (0, −2, −1).
    let flat = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
        [6.0, 0.0, 0.0],
        [7.0, 0.0, 0.0],
        [8.0, 0.0, 0.0],
    ];
    let band = UwGlyph::band(&flat);
    let n = [0.0, 3.0 / 5.0_f32.sqrt(), -6.0 / 5.0_f32.sqrt()];
    for (j, [plus, minus]) in band.iter().enumerate() {
        let x = f32::from(u8::try_from(j).unwrap());
        for k in 0..3 {
            let p = if k == 0 { x } else { 0.0 };
            assert!((plus[k] - (p + n[k])).abs() < 1e-5, "{j} {k}");
            assert!((minus[k] - (p - n[k])).abs() < 1e-5, "{j} {k}");
        }
    }
    // Along the ring's own arc: each pair across its way to the next point and the view's,
    // the last pair the one before's.
    let band = UwGlyph::band(&points);
    let across = |j: usize| {
        let (a, b) = (points[j], points[j + 1]);
        let way = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        // way × (0, −2, −1)
        let n = [-way[1] + 2.0 * way[2], way[0], -2.0 * way[0]];
        let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        n.map(|v| 3.0 * v / length)
    };
    for (j, [plus, minus]) in band.iter().enumerate() {
        let n = across(j.min(7));
        for k in 0..3 {
            assert!((plus[k] - (points[j][k] + n[k])).abs() < 1e-4, "{j} {k}");
            assert!((minus[k] - (points[j][k] - n[k])).abs() < 1e-4, "{j} {k}");
        }
    }
    let tilted = [
        [0.0, 0.0, 0.0],
        [1.0, 2.0, 3.0],
        [3.0, 1.0, 5.0],
        [4.0, 4.0, 4.0],
        [6.0, 3.0, 7.0],
        [7.0, 7.0, 2.0],
        [9.0, 5.0, 1.0],
        [8.0, 9.0, 6.0],
        [11.0, 8.0, 3.0],
    ];
    let band = UwGlyph::band(&tilted);
    let [a, b] = [tilted[2], tilted[3]];
    let way = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let n = [-way[1] + 2.0 * way[2], way[0], -2.0 * way[0]];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    for k in 0..3 {
        assert!(
            (band[2][0][k] - (a[k] + 3.0 * n[k] / length)).abs() < 1e-4,
            "{k}"
        );
    }
    // The two passes' offsets.
    let [first, second] = glyph_offsets(2.0);
    assert_eq!(first, [(0.57_f32).sin(), (0.386_f32).cos()]);
    assert_eq!(second, [(0.126_f32).sin(), (0.286_f32).cos()]);
    assert!((UW_RING_COLOUR[0] - 0.392).abs() < 1e-3 && (UW_RING_COLOUR[1] - 0.294).abs() < 1e-3);
    assert!((UW_GLOW_COLOUR[0] - 0.369).abs() < 1e-3 && (UW_GLOW_COLOUR[1] - 0.278).abs() < 1e-3);
    assert!((UW_GLYPH_GREY - 0.502).abs() < 1e-3);
}

#[test]
fn the_glyphs_fire_glows_faintly_about_its_turning_sign() {
    let mut dice = Rng::of(1, 2, 1179);
    let mut fire = GlyphFire::default();
    for _ in 0..40 {
        fire.update(0.05, &mut dice);
    }
    // Some 113 glows at the detail 2, each still within its spread of 128 up.
    let count = fire.system.particles.len();
    assert!((105..=120).contains(&count), "{count}");
    assert!(fire.system.particles.iter().all(|p| {
        p.place[0].abs() <= 25.0
            && p.place[1].abs() <= 25.0
            && (83.0..=173.0).contains(&p.place[2])
            && p.velocity == [0.0; 3]
    }));
    assert!((fire.phase - 2.0).abs() < 1e-4);
    assert_eq!(
        GlyphFire::blocks()[0],
        Block {
            size: spread(20.0, 5.0),
            offset: spread([0.0, 0.0, 128.0], [25.0, 25.0, 45.0]),
            interval: 0.015,
            ..Block::default()
        }
    );
    assert_eq!(
        GlyphFire::layers()[0],
        Layer {
            life: -150.0,
            ..Layer::default()
        }
    );
    let ramp = GlyphFire::ramp();
    assert_eq!(ramp.at(255.0), [0.0; 4]);
    assert_eq!(
        ramp.at(215.0),
        [0.125, 0.011_718_75, 0.001_953_125, 0.0].map(byte)
    );
    assert_eq!(
        ramp.at(55.0),
        [0.125, 0.042_968_75, 0.003_906_25, 0.0].map(byte)
    );
}

#[test]
fn an_element_stone_turns_its_signs_about_it_and_its_beam_jumps() {
    assert_eq!(
        [827, 828, 829, 830, 841, 939, 768].map(element_stone),
        [1, 2, 3, 4, 5, 6, 7].map(Some)
    );
    assert_eq!(element_stone(831), None);
    // A radian a second, a whole turn taken off past one.
    let mut stone = ElementStone::default();
    stone.update(1.0);
    assert!((stone.phase - 1.0).abs() < 1e-6);
    stone.update(6.0);
    assert!((stone.phase - (7.0 - std::f32::consts::TAU)).abs() < 1e-5);
    // The first sign 40 toward the viewer at the phase 0, the second a third of a turn on.
    let still = ElementStone::default();
    let ([x, y, z], across) = still.sign(0);
    assert!(x.abs() < 1e-5 && (y - 40.0).abs() < 1e-5 && (z - 210.0).abs() < 1e-5);
    assert!((across[0] - 1.0).abs() < 1e-6 && across[1].abs() < 1e-6);
    let ([x, y, _], _) = still.sign(1);
    let angle = std::f32::consts::TAU / 3.0;
    assert!((x - 40.0 * angle.sin()).abs() < 1e-4 && (y - 40.0 * angle.cos()).abs() < 1e-4);
    // A quarter turn on, the first sign at x 40, its across turned with it.
    let ([x, y, _], across) = ElementStone {
        phase: std::f32::consts::FRAC_PI_2,
    }
    .sign(0);
    assert!((x - 40.0).abs() < 1e-4 && y.abs() < 1e-4);
    assert!(across[0].abs() < 1e-4 && (across[1] + 1.0).abs() < 1e-4);
    // The colours: the signs' pale blue, the unholy symbol's red.
    assert!((ELEMENT_SIGN_COLOUR[0] - 0.627).abs() < 1e-3);
    assert!((ELEMENT_SIGN_COLOUR[1] - 0.627).abs() < 1e-3);
    assert_eq!(ElementStone::colours(1)[0], [1.0; 4]);
    assert_eq!(ElementStone::colours(7)[0][1], 64.0 / 255.0);
    assert_eq!(ElementStone::colours(6), ElementStone::colours(2));
    assert_eq!(ElementStone::beam_u(0.25), [0.25, 0.65]);
}

#[test]
fn a_forge_element_shrinks_at_the_signal_and_the_air_asks_the_beam() {
    // Runs of a hundredth of a second each.
    let run = |element: &mut ForgeElement, hundredths: u32| {
        let mut asks = Vec::new();
        for _ in 0..hundredths {
            asks.push(element.update(0.01));
        }
        asks
    };
    let mut earth = ForgeElement::new(1);
    run(&mut earth, 205);
    assert!((earth.fade() - 1.0).abs() < 1e-6 && (earth.scale() - 1.0).abs() < 1e-6);
    // It waits until the signal, then shrinks to a twentieth in 2.375 s.
    run(&mut earth, 500);
    assert!(earth.shows() && (earth.scale() - 1.0).abs() < 1e-6);
    earth.signal();
    run(&mut earth, 240);
    assert!((earth.scale() - 0.05).abs() < 1e-6 && earth.fade() > 0.95);
    // Then it fades in 1.25 s, and ends at the next run.
    run(&mut earth, 126);
    assert!(!earth.shows() && earth.fade() == 0.0);
    let asks = run(&mut earth, 2);
    assert!(earth.ended() && asks.iter().all(|asks| *asks == ForgeAsks::default()));
    // The air quakes the screen from 2 s after its fading, harder and harder, and at 10 s
    // asks the beam with its hardest quake, 48, and ends.
    let mut air = ForgeElement::new(0);
    air.signal();
    run(&mut air, 365);
    assert!(!air.shows() && !air.ended());
    let asks = run(&mut air, 1050);
    let quakes: Vec<u32> = asks.iter().filter_map(|asks| asks.quake).collect();
    assert_eq!(quakes.first(), Some(&0));
    assert!(quakes.windows(2).all(|pair| pair[0] <= pair[1]));
    let beam = asks.iter().position(|asks| asks.beam).unwrap();
    assert_eq!(asks[beam].quake, Some(48));
    assert_eq!(asks.iter().filter(|asks| asks.beam).count(), 1);
    assert!(air.ended());
    // Its column's bright edge leads a tail dimming by 6 a pair around it.
    let edge = (0..FORGE_COLUMN_PAIRS)
        .find(|&pair| (earth.column_grey(pair) - 1.0).abs() < 1e-6)
        .unwrap();
    let after = (edge + 1) % FORGE_COLUMN_PAIRS;
    assert!((earth.column_grey(after) - 249.0 / 255.0).abs() < 1e-6);
    let before = (edge + FORGE_COLUMN_PAIRS - 1) % FORGE_COLUMN_PAIRS;
    assert!((earth.column_grey(before) - 75.0 / 255.0).abs() < 1e-6);
}

#[test]
fn the_forge_beam_holds_six_seconds_and_rises_its_rings() {
    let mut dice = Rng::of(24, 0x394, 12);
    let mut beam = ForgeBeam::new();
    for _ in 0..25 {
        beam.update(0.01, &mut dice);
    }
    assert!((beam.fade() - 1.0).abs() < 1e-6);
    assert!((0.95..=1.05).contains(&beam.pulse()));
    for _ in 0..200 {
        beam.update(0.01, &mut dice);
    }
    // A ring every 0.5 s, living 0.85 s, rising ever faster from 70 up.
    assert!((1..=2).contains(&beam.system.particles.len()));
    assert!(
        beam.system
            .particles
            .iter()
            .all(|ring| ring.place[2] >= FORGE_BEAM_LIFT && ring.size == 20.0)
    );
    for _ in 0..385 {
        beam.update(0.01, &mut dice);
    }
    assert!(!beam.done() && beam.fade() < 1.0);
    for _ in 0..25 {
        beam.update(0.01, &mut dice);
    }
    assert!(beam.done());
}

#[test]
fn a_spit_flies_its_arc_trailing_blobs_and_strikes_once_a_second() {
    let mut dice = Rng::of(24, 0x370, 12);
    let mut spit = Spit::new(false, ([0.0, 0.0, 120.0], [350.0, 0.0, 0.0]), &mut dice);
    assert!(spit.strikes() && !spit.strikes());
    let mut landed = None;
    for step in 0..200 {
        if spit.update(0.01, &mut dice) {
            landed = Some(step);
            break;
        }
    }
    // It lands in 0.83 to 1.11 s, at the end of its way.
    let step = landed.unwrap();
    assert!((83..=113).contains(&step), "{step}");
    let [x, y, z] = spit.place();
    assert!((x - 350.0).abs() < 1.0 && y.abs() < 1e-3 && z.abs() < 1.0);
    assert!(!spit.flies() && !spit.strikes());
    // Its blobs are green, but for the rare yellow ones, and fade out after it lands.
    assert!(!spit.system.particles.is_empty());
    assert!(spit.system.particles.iter().all(|blob| {
        let [r, g, b] = blob.colour;
        b == 0.0
            && (101.0 / 255.0..=165.0 / 255.0).contains(&g)
            && (r <= 94.0 / 255.0 || r >= 254.0 / 255.0)
    }));
    for _ in 0..60 {
        spit.update(0.01, &mut dice);
    }
    assert!(spit.done());
    // The crab queen's are red.
    let [r, g, b] = Spit::colour(true, &mut dice);
    assert!(r >= 194.0 / 255.0 && g <= 144.0 / 255.0 && b <= 144.0 / 255.0);
    // Its part, of the giant spider's set.
    assert!((0..50).all(|_| (991..=999).contains(&spit_part(&mut dice))));
}

#[test]
fn a_body_part_hops_away_bouncing_and_lies_turned() {
    // A hop of 1 s at the speed 300, the height 50 and the rate 6.
    let mut hop = Hop::new(0.0, (1.0, 50.0, 6.0, 300.0));
    let mut along = 0.0;
    let mut bounces = 0;
    let mut highest: f32 = 0.0;
    for _ in 0..100 {
        let step = hop.update(0.01);
        along += step.moved[0];
        bounces += usize::from(step.bounced);
        highest = highest.max(step.lift);
    }
    // About 300·T/2 along its way, bouncing at each half turn of 6 radians a second (π/12,
    // 3π/12 … within 1 s: 2 crossings), never higher than its height.
    assert!((along - 150.0).abs() < 2.0, "{along}");
    assert_eq!(bounces, 2);
    assert!(highest <= 50.0 && highest > 40.0, "{highest}");
    // Its last frame past its time (the sum of the frames falls a little short of 1 s).
    hop.update(0.01);
    assert!(hop.update(0.01).lies);
    // A part thrown flies a while, turned, trailing puffs, then lies; it goes past its end.
    let mut dice = crate::spawning::Rng::of(50, 39, 1);
    let mut part = BodyPart::new(0.0, &mut dice);
    let mut place = [0.0_f32; 3];
    let mut puffs = 0;
    for _ in 0..200 {
        let step = part.update(0.01);
        let next = [
            place[0] + step.moved[0],
            place[1] + step.moved[1],
            step.lift,
        ];
        part.trail_on(0.01, next, &mut dice);
        place = next;
        puffs = puffs.max(part.trail.particles.len());
    }
    assert!(part.lies() && puffs > 10 && part.turns()[0] >= 0.39);
    let turned = part.turns();
    part.update(0.5);
    assert_eq!(part.turns(), turned);
    for _ in 0..70 {
        part.update(1.0);
        part.trail_on(1.0, place, &mut dice);
    }
    assert!(part.done());
}

#[test]
fn the_changelings_ring_stands_its_columns_about_her_and_they_rise_and_go() {
    // The first at π − 0.5 from her, 200 off, truncated; the fifth and the ninth a quarter
    // and a half turn on.
    let places: Vec<_> = changeling_ring([1_000.5, 2_000.5]).collect();
    assert_eq!(places.len(), 16);
    assert_eq!(places[0], (0, [1_096.0, 1_824.0]));
    assert_eq!(places[4], (4, [824.0, 1_904.0]));
    assert_eq!(places[8], (8, [904.0, 2_176.0]));
    // A glow every 0.05 s for its first second, born about 10 above its place and rising.
    let mut dice = Rng::of(7, 8, 9);
    let mut column = ChangelingColumn {
        glows: System::at_factor(100, 1.0),
    };
    assert_eq!(column.pool(), Some([48.0 / 255.0, 1.0, 64.0 / 255.0, 1.0]));
    column.update(0.06, &mut dice);
    assert_eq!(column.glows.particles.len(), 1);
    let glow = column.glows.particles[0];
    assert!(glow.place[0].abs() <= 3.0 && glow.place[1].abs() <= 3.0);
    assert!((5.0..=15.5).contains(&glow.place[2]));
    assert!(glow.velocity[2] >= 12.0 && (3.0..=7.5).contains(&glow.size));
    for _ in 0..94 {
        column.update(0.01, &mut dice);
    }
    let born = column.glows.particles.len();
    assert!((19..=20).contains(&born), "{born}");
    assert!(column.glows.particles[0].velocity[2] > glow.velocity[2]);
    for _ in 0..20 {
        column.update(0.01, &mut dice);
    }
    assert!(column.glows.particles.len() <= 20 && !column.done());
    // It ends with its last glow, near 2.3 s.
    for _ in 0..90 {
        column.update(0.01, &mut dice);
    }
    assert!(!column.done());
    for _ in 0..20 {
        column.update(0.01, &mut dice);
    }
    assert!(column.done());
    // A run that brings its clock to its first second's end makes no glow.
    let mut late = ChangelingColumn {
        glows: System::at_factor(100, 1.0),
    };
    late.update(1.0, &mut dice);
    assert!(late.glows.particles.is_empty() && late.done());
    // Its pool fades from 1 s and is gone at 1.5 s.
    let mut pool = ChangelingColumn::default();
    pool.glows.clock = 1.25;
    assert_eq!(pool.pool().map(|pool| pool[3]), Some(127.0 / 255.0));
    pool.glows.clock = 1.5;
    assert_eq!(pool.pool(), None);
    // Its glows green at their birth and black at their death.
    let byte = |b: f32| b / 255.0;
    let colour = ChangelingColumn::glow_colour;
    assert_eq!(colour(255.0), [byte(47.0), byte(254.0), byte(63.0), 1.0]);
    assert_eq!(colour(128.5), [byte(24.0), byte(127.0), byte(32.0), 1.0]);
    assert_eq!(colour(-3.0), [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn the_rundum_with_a_bows_ring_shrinks_about_its_shooter() {
    let mut ring = BowRundumRing::new([30.0, 0.0, 60.0]);
    let glows = ring.glows();
    assert_eq!(glows.len(), 50);
    // The last on the hand, the first a step past it, the 26th none.
    let [x, y, z] = glows[49].0;
    assert!((x - 30.0).abs() < 1e-3 && y.abs() < 1e-3 && (z - 60.0).abs() < 1e-6);
    assert!((glows[49].1 - 6.24).abs() < 1e-4 && (glows[0].1 - 6.5).abs() < 1e-4);
    assert!(glows[25].1.abs() < 1e-6);
    assert!((ring.star().1 - 32.5).abs() < 1e-4);
    ring.update(1.31);
    assert!(ring.done() && ring.star().1 == 0.0);
}

#[test]
fn the_hardhits_ray_sight_spirals_its_motes_off_a_fading_line() {
    let mut ray = HardRay::new([-20.0, 0.0, 80.0], [20.0, 0.0, 80.0]);
    let motes: Vec<_> = ray.motes().collect();
    assert_eq!(motes.len(), 30);
    // The first at the start straight above it, the eighth a quarter turn on beside it.
    let ([x, y, z], size, colour) = motes[0];
    assert!((x + 20.0).abs() < 1e-4 && y.abs() < 1e-4 && (z - 83.0).abs() < 1e-4);
    assert_eq!(size, 3.0);
    assert!((colour[1] - 63.0 / 255.0).abs() < 1e-6 && colour[3] == 0.0);
    let ([_, y, z], ..) = motes[7];
    assert!((y.abs() - 3.0 * (7.0 * std::f32::consts::TAU / 30.0).sin().abs()).abs() < 1e-3);
    assert!(z < 83.0);
    // The line full, then at its third gone; the motes a little later.
    let (line, ..) = ray.line().expect("a line");
    assert_eq!(line.argb, 0xFFD0_D0FF);
    ray.update(0.34);
    assert!(ray.line().is_none() && !ray.done());
    ray.update(1.1);
    assert!(ray.done());
}

#[test]
fn a_choir_fades_in_then_rises_black_wisps_over_its_beating_discs() {
    let mut dice = Rng::of(22, 0x3F3, 10);
    let mut choir = Choir::new(60.0, 3.0);
    assert_eq!(choir.base, 10.0);
    for _ in 0..40 {
        choir.update(0.025, &mut dice);
    }
    // A second of fading in, with no wisp yet.
    assert!(choir.fade < 1.0 + 1e-3 && choir.system.particles.is_empty());
    for _ in 0..41 {
        choir.update(0.025, &mut dice);
    }
    assert!(!choir.system.particles.is_empty());
    assert!(
        choir
            .system
            .particles
            .iter()
            .all(|p| p.place[0].abs() <= 10.0 && p.place[1].abs() <= 10.0 && p.place[2] >= 0.0)
    );
    let discs: Vec<(f32, f32)> = choir.discs().collect();
    assert_eq!(discs.len(), 5);
    assert_eq!(discs[4].0, 12.0);
    let t = choir.clock;
    assert!((discs[0].1 - 10.0 * (t.sin() + 10.0)).abs() < 1e-3);
    assert_eq!(Choir::WISP, [0.0, 0.0, 0.0, 1.0]);
    for _ in 0..200 {
        choir.update(0.025, &mut dice);
    }
    assert!(choir.done());
}

#[test]
fn the_fire_skin_burns_flames_about_its_bearer() {
    let mut dice = Rng::of(14, 0x335, 2);
    let skin = fire_skin(true);
    assert_eq!(skin.texture, "PARTICLE_FIRE02");
    assert_eq!(fire_skin(false).texture, "PARTICLE_FIRE09");
    let mut flames = System::new(skin.count);
    for _ in 0..40 {
        flames.update(0.025, &skin.layers);
        flames.emit(&skin.blocks, &skin.layers, skin.count, &mut dice);
    }
    // A flame every 0.01 s, living up to 0.73 s but shrinking out at 50 a second: under 73.
    let alive = flames.particles.len();
    assert!((25..=73).contains(&alive), "{alive}");
    assert!(
        flames
            .particles
            .iter()
            .all(|p| p.place[0].abs() <= 15.0 && p.place[2] == 0.0)
    );
    // Born transparent, at its whitest 32 entries on, black at its death.
    assert_eq!(skin.ramps[0].at(255.0)[3], 0.0);
    assert_eq!(skin.ramps[0].at(223.0), [1.0, 1.0, 1.0, 1.0]);
    let death = skin.ramps[0].at(0.0);
    assert!(death[..3].iter().all(|c| *c < 0.02) && death[3] == 1.0);
}

#[test]
fn a_flat_turn_takes_the_frames_x_toward_its_minus_y() {
    let near = |[x, y]: [f32; 2], [u, v]: [f32; 2]| (x - u).abs() < 1e-6 && (y - v).abs() < 1e-6;
    assert!(near(flat_turn([1.0, 0.0], 0.0), [1.0, 0.0]));
    assert!(near(
        flat_turn([1.0, 0.0], std::f32::consts::FRAC_PI_2),
        [0.0, -1.0]
    ));
    assert!(near(
        flat_turn([0.0, 1.0], std::f32::consts::FRAC_PI_2),
        [1.0, 0.0]
    ));
    let [x, y] = flat_turn([2.0, 1.0], 0.3);
    assert!((x.hypot(y) - 2.0_f32.hypot(1.0)).abs() < 1e-6);
}

#[test]
fn a_fire_spirals_flame_burns_wide_and_orange_to_its_end() {
    let mut dice = Rng::of(16, 0x316, 4);
    let circle = fire_circle(true);
    assert_eq!(circle.texture, "PARTICLE_FIRE02");
    assert_eq!(circle.light, 300.0);
    // A creature's draws the blue of its fire skin, its flames else the same.
    let creatures = fire_circle(false);
    assert_eq!(creatures.texture, "PARTICLE_FIRE09");
    assert_eq!(creatures.layers, circle.layers);
    let mut flames = System::new(circle.count);
    for _ in 0..40 {
        flames.update(0.025, &circle.layers);
        flames.emit(&circle.blocks, &circle.layers, circle.count, &mut dice);
    }
    // A flame every 0.01 s, of 20 to 60 shrinking at 70 a second: the smallest out by 0.29 s.
    let alive = flames.particles.len();
    assert!((25..=73).contains(&alive), "{alive}");
    assert!(flames.particles.iter().all(|p| p.place[0].abs() <= 7.0
        && p.place[1].abs() <= 7.0
        && p.place[2] == 0.0
        && p.size <= 60.0));
    // Its life of 255 lost at 350 a second: none outlives 0.73 s, the largest, which would
    // shrink away by 0.86 s, out by its life.
    assert!((FIRE_CIRCLE_LIVES - 255.0 / 350.0).abs() < 1e-6);
    let mut last = System::new(circle.count);
    last.update(0.05, &circle.layers);
    last.emit(&circle.blocks, &circle.layers, circle.count, &mut dice);
    assert!(!last.particles.is_empty());
    for flame in &mut last.particles {
        flame.size = 60.0;
    }
    last.update(FIRE_CIRCLE_LIVES - 0.01, &circle.layers);
    assert!(!last.particles.is_empty());
    last.update(0.02, &circle.layers);
    assert!(last.particles.is_empty());
    // Born transparent, its orange (255, 178, 127) whole 32 entries on and to its death.
    let orange = [1.0, 178.0 / 255.0, 127.0 / 255.0, 1.0];
    assert_eq!(circle.ramps[0].at(255.0)[3], 0.0);
    assert_eq!(circle.ramps[0].at(223.0), orange);
    assert_eq!(circle.ramps[0].at(0.0), orange);
}

#[test]
fn a_meteor_falls_from_aside_bursts_and_leaves_its_crater_to_fade() {
    let mut dice = Rng::of(18, 0x337, 6);
    let mut meteor = Meteor::new(0.2, &mut dice);
    assert!(
        meteor
            .turns
            .iter()
            .all(|turn| (0.0..=std::f32::consts::TAU).contains(turn))
    );
    assert!(!meteor.update(0.1, &mut dice));
    assert_eq!(meteor.crater_alpha(), None);
    let mut steps = 0;
    while !meteor.update(0.025, &mut dice) {
        steps += 1;
        assert!(steps < 40, "it lands 0.625 s after its wait");
    }
    // It comes down from the side onto its place, its trail behind it.
    assert!((-1.0..=5.0).contains(&meteor.head[0]), "{:?}", meteor.head);
    assert!(meteor.system.particles.len() > 300);
    assert!(meteor.system.particles.iter().any(|p| p.place[2] > 250.0));
    assert_eq!(meteor.phase, MeteorPhase::Burning);
    assert_eq!(meteor.crater_alpha(), Some(1.0));
    // Its fire and smoke burn out in under 2 s; its crater lies 15 s and fades over 3.
    for _ in 0..80 {
        meteor.update(0.025, &mut dice);
    }
    assert!(matches!(meteor.phase, MeteorPhase::Lying(_)));
    for _ in 0..640 {
        meteor.update(0.025, &mut dice);
    }
    let alpha = meteor.crater_alpha().unwrap_or(0.0);
    assert!(
        matches!(meteor.phase, MeteorPhase::Fading(_)) && alpha < 1.0,
        "{alpha}"
    );
    for _ in 0..120 {
        meteor.update(0.025, &mut dice);
    }
    assert!(meteor.done());
    // The fire's ramp warms from grey; the smoke's greys.
    let [fire, smoke] = Meteor::ramps();
    assert_eq!(
        fire.at(255.0),
        [86.0 / 256.0, 86.0 / 256.0, 86.0 / 256.0, 255.0 / 256.0].map(byte)
    );
    assert!(smoke.at(0.0).iter().all(|c| *c < 0.01));
}

#[test]
fn the_purgatory_burns_wider_under_its_column_a_creatures_white() {
    let mut dice = Rng::of(17, 0x334, 5);
    let fire = hellfire(true);
    assert_eq!(fire.light, 200.0);
    assert_eq!(fire.layers, fire_circle(true).layers);
    let mut flames = System::new(fire.count);
    for _ in 0..40 {
        flames.update(0.025, &fire.layers);
        flames.emit(&fire.blocks, &fire.layers, fire.count, &mut dice);
    }
    assert!(
        flames
            .particles
            .iter()
            .all(|p| p.place[0].abs() <= 25.0 && p.place[1].abs() <= 25.0 && p.place[2] == 0.0)
    );
    assert!(flames.particles.iter().any(|p| p.place[0].abs() > 7.0));
    let creatures = hellfire(false);
    assert_eq!(creatures.texture, "PARTICLE_FIRE09");
    assert_eq!(creatures.ramps[0].at(0.0), [1.0; 4]);
    // Its column fades from its foot to nothing at its top, in its colour.
    let column = hellfire_column(false);
    assert_eq!(column.foot, [64.0 / 255.0, 64.0 / 255.0, 1.0]);
    assert_eq!(
        (column.height, column.alphas, column.tops),
        (200.0, [160.0, 128.0], [0.0; 2])
    );
}

#[test]
fn the_gust_circles_rises_and_goes_in_the_grounds_colour() {
    assert_eq!(
        argb(GROUND_COLOURS[3]),
        [48.0 / 255.0, 64.0 / 255.0, 16.0 / 255.0, 1.0]
    );
    let mut dice = Rng::of(15, 0x33A, 3);
    let mut gust = Twister::new(5.0, &mut dice);
    assert_eq!(gust.puffs.len(), 250);
    assert!(gust.puffs.iter().all(|p| (30.0..=35.0).contains(&p.radius)
        && (0.0..=1.0).contains(&p.share)
        && (0.3..=4.0).contains(&p.spin)));
    // Its column at 100 by 3.4 s, standing to its 5 s, then 2 s of climbing.
    for _ in 0..140 {
        gust.update(0.025);
    }
    assert_eq!(gust.height, 100.0);
    for _ in 0..70 {
        gust.update(0.025);
    }
    assert!(gust.height > 100.0 && !gust.done());
    for _ in 0..80 {
        gust.update(0.025);
    }
    assert!(gust.done());
    // A puff at the top widens by 0.6 and grows to a half side of 21.
    let puff = Puff {
        angle: 0.0,
        radius: 30.0,
        share: 1.0,
        spin: 1.0,
        turn: 0.0,
    };
    assert_eq!(puff.at(100.0), ([48.0, 0.0, 100.0], 21.0));
}

#[test]
fn the_battle_fog_puffs_for_its_seconds_and_lives_out() {
    let fog = battle_fog(0);
    assert_eq!(fog.ramps[0].at(255.0)[3], 0.0);
    assert_eq!(battle_fog(1).ramps[0].at(255.0)[0], byte(193.0 / 256.0));
    let mut dice = Rng::of(16, 0x364, 4);
    let mut puffs = System::new(fog.count);
    for _ in 0..400 {
        puffs.update(0.025, &fog.layers);
        puffs.emit(&fog.blocks, &fog.layers, fog.count, &mut dice);
    }
    // A puff every 0.3 s living 5.1 s: 17 alive, each a frame of the four.
    let alive = puffs.particles.len();
    assert!((16..=18).contains(&alive), "{alive}");
    assert!(
        puffs
            .particles
            .iter()
            .all(|p| p.frame < 4 && p.place[1].abs() <= 80.0)
    );
    for _ in 0..210 {
        puffs.update(0.025, &fog.layers);
    }
    assert!(puffs.particles.is_empty());
}

#[test]
fn a_ring_of_frosts_object_strikes_bursts_and_stands_its_iceberg() {
    let mut dice = Rng::of(19, 0x348, 7);
    let mut ice = Iceberg::new(25.0, &mut dice);
    assert!(ice.model < 4 && (0.0..=std::f32::consts::TAU).contains(&ice.turn));
    let mut frames = std::collections::BTreeSet::new();
    for _ in 0..59 {
        ice.update(0.025, &mut dice);
        frames.insert(ice.frame);
    }
    // It strikes for 1.5 s, its frame of eight flickering; no sparks yet.
    assert!(ice.striking() && ice.sparks.particles.is_empty());
    assert!(frames.len() > 4 && frames.iter().all(|&frame| frame < 8));
    ice.update(0.025, &mut dice);
    ice.update(0.025, &mut dice);
    assert!(!ice.striking());
    assert_eq!(ice.sparks.particles.len(), 50);
    // Its sparks fall onto the ground and die within 1.7 s; it stands to its 25 s.
    for _ in 0..80 {
        ice.update(0.025, &mut dice);
    }
    assert!(ice.sparks.particles.is_empty() && !ice.done());
    for _ in 0..900 {
        ice.update(0.025, &mut dice);
    }
    assert!(ice.done());
    assert_eq!(Iceberg::ramp().at(255.0), [1.0, 1.0, 1.0, 0.0]);
    let mut odd = Iceberg::new(1.0, &mut dice);
    odd.frame = 5;
    assert_eq!(odd.strike(), (2, [1.0, 0.5]));
}

#[test]
fn a_banishing_rune_pulses_warm_and_ends_with_its_seconds() {
    let (grey, bar, rays) = rune_colours(0.0);
    assert_eq!(grey, [128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0]);
    assert_eq!(bar, [96.0 / 255.0, 48.0 / 255.0, 0.0, 1.0]);
    assert_eq!(rays[0], [16.0 / 255.0, 8.0 / 255.0, 0.0, 1.0]);
    // At its brightest the grey holds at 255.
    let (bright, ..) = rune_colours(std::f32::consts::FRAC_PI_2);
    assert_eq!(bright[0], 1.0);
    let mut dice = Rng::of(17, 0x325, 5);
    let mut rune = Rune::new(2.0);
    for _ in 0..40 {
        rune.update(0.025, &mut dice);
    }
    // A spark every 0.05 s living 0.51 s: some ten, rising.
    let alive = rune.sparks.particles.len();
    assert!((9..=11).contains(&alive), "{alive}");
    assert!(rune.sparks.particles.iter().all(|p| p.place[2] >= 0.0));
    assert!(!rune.done());
    for _ in 0..41 {
        rune.update(0.025, &mut dice);
    }
    assert!(rune.done());
}

#[test]
fn a_flip_book_plays_once_over_a_particles_life() {
    assert_eq!(age_frame(255.0, 4), 0);
    assert_eq!(age_frame(127.5, 4), 7);
    assert_eq!(age_frame(0.0, 4), 15);
    assert_eq!(age_frame(-5.0, 2), 3);
}

#[test]
fn the_bfgs_glows_pulse_against_one_another() {
    assert_eq!(
        bfg_greys(0.0),
        [127.0 / 255.0, 128.0 / 255.0, 254.0 / 255.0]
    );
    // A quarter of its period on: the first at its brightest, the second at its darkest.
    let quarter = bfg_greys(std::f32::consts::FRAC_PI_2 / 4.21);
    assert!((quarter[0] - 254.0 / 255.0).abs() < 1e-6, "{quarter:?}");
    assert!((quarter[1] - 1.0 / 255.0).abs() < 1e-6, "{quarter:?}");
}

#[test]
fn a_fireball_leaves_its_flames_along_its_way_and_burns_out_after_its_hit() {
    let mut dice = Rng::of(7, 7, 8);
    let mut fireball = Firestrike::new();
    // A second at 160 a second along x, in frames of 0.05 s.
    let mut at = [0.0; 3];
    for _ in 0..20 {
        let to = [at[0] + 8.0, 0.0, 0.0];
        fireball.update(0.05, to, &mut dice);
        at = to;
    }
    // One flame every 0.07 s, each living 0.73 s: some ten alive, along the way behind it.
    let alive = fireball.system.particles.len();
    assert!((9..=11).contains(&alive), "{alive}");
    assert!(
        fireball
            .system
            .particles
            .iter()
            .all(|flame| (40.0..=164.0).contains(&flame.place[0])),
        "{:?}",
        fireball.system.particles
    );
    // A hit: one flame more about its place, then none, and it ends with its last.
    fireball.hit();
    fireball.update(0.05, at, &mut dice);
    assert_eq!(fireball.state, Flames::Out);
    let burst = fireball.system.particles.last().expect("the burst's flame");
    assert!((burst.place[0] - at[0]).abs() <= 16.0, "{burst:?}");
    for _ in 0..20 {
        fireball.update(0.05, at, &mut dice);
    }
    assert!(fireball.done());
}

#[test]
fn the_emperors_rays_crackle_for_their_time_and_flare_at_a_hit() {
    let mut dice = Rng::of(11, 5, 9);
    let mut emperor = Emperor::new();
    for _ in 0..50 {
        emperor.update(0.01, &mut dice);
    }
    // One ray every 0.005 s, each living 0.21 s: some 42 alive.
    let alive = emperor.system.particles.len();
    assert!((38..=44).contains(&alive), "{alive}");
    assert!((emperor.glow_half(0.5) - 12.0).abs() < 1e-6);
    // A hit: 2 s more, 1.75 times as large.
    emperor.flare();
    for _ in 0..150 {
        emperor.update(0.01, &mut dice);
    }
    assert!(emperor.emits() && (emperor.glow_half(0.0) - 17.5).abs() < 1e-6);
    for _ in 0..80 {
        emperor.update(0.01, &mut dice);
    }
    assert!(emperor.done());
    // Its ramp: black at death, (220, 220, 255) at birth.
    let ramp = Emperor::ramp();
    assert_eq!(ramp.at(0.0), [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        ramp.at(255.0),
        [219.0 / 255.0, 219.0 / 255.0, 254.0 / 255.0, 1.0]
    );
}

#[test]
fn a_burst_clouds_in_its_sets_colour_for_a_second() {
    assert_eq!(
        [0, 1, 2, 3, 4, 9].map(burst_colour),
        [
            0xFFAA_0000,
            0xFF00_AA00,
            0xFF11_1111,
            0xFF73_5623,
            0x80AB_BECD,
            0xFF00_0000
        ]
    );
    let cloud = burst_cloud(0xFF00_AA00);
    // Green at its birth, gone at its death.
    assert_eq!(cloud.ramp.at(255.0), [0.0, 170.0 / 255.0, 0.0, 1.0]);
    assert!(cloud.ramp.at(0.0)[3] < 0.01);
    let stream = cloud.stream.expect("a stream");
    let mut system = System::new(stream.count);
    let mut dice = Rng::of(1, 2, 3);
    let layers = std::slice::from_ref(&cloud.layer);
    let mut most = 0;
    for _ in 0..60 {
        system.update(1.0 / 60.0, layers);
        if system.clock < stream.until {
            system.emit(
                std::slice::from_ref(&stream.block),
                layers,
                stream.count,
                &mut dice,
            );
        }
        most = most.max(system.particles.len());
    }
    // A particle each 0.02 s for a second, none dying before 1.275 s.
    assert!((48..=50).contains(&most), "{most}");
    for _ in 0..90 {
        system.update(1.0 / 60.0, layers);
    }
    assert!(system.particles.is_empty());
}

#[test]
fn a_poisons_strike_glows_green_about_its_bearer_by_its_size() {
    // A hero's 50: 1.5 growing by 15 a second, rising by 250, living 0.498 s.
    let few: Vec<[f32; 3]> = (0..10).map(|k| [k as f32, 0.0, 0.0]).collect();
    let glows = poison_glows(&few, 50.0);
    assert_eq!(glows.particles.len(), 10);
    let first = glows.particles[0];
    assert!((first.size - 1.5).abs() < 1e-6 && (first.buoyancy + 250.0).abs() < 1e-4);
    assert_eq!((first.velocity, first.life), ([0.0; 3], 255.0));
    assert!((glows.layer.size - 15.0).abs() < 1e-5 && glows.layer.life == -512.0);
    assert!(glows.blend == Blend::Whole && !glows.tinted && glows.light == 0.0);
    assert_eq!(glows.texture, "PARTICLE_GLOW03");
    // Of a body of many points, every ⌊V/300⌋th, 300 at the most.
    let many: Vec<[f32; 3]> = (0..1_000).map(|k| [k as f32, 0.0, 0.0]).collect();
    let glows = poison_glows(&many, 50.0);
    assert_eq!(glows.particles.len(), 300);
    assert_eq!(glows.particles[1].place, [3.0, 0.0, 0.0]);
    // Its ramp from (19, 126, 24) at its birth down to black.
    let at = |k: usize| glows.ramp.0[k].map(|c| (c * 255.0).round());
    assert_eq!(at(255), [19.0, 126.0, 24.0, 255.0]);
    assert_eq!(at(128), [10.0, 63.0, 12.0, 255.0]);
    assert_eq!(at(0), [0.0, 0.0, 0.0, 255.0]);
}

#[test]
fn the_dark_smoke_veils_its_figure_faintly_and_thins_away() {
    let mut dice = Rng::of(4, 6, 34);
    // A puff at each of a small body's points, still, of the size 5, rising, turned at random.
    let few: Vec<[f32; 3]> = (0..10).map(|k| [k as f32, 0.0, 0.0]).collect();
    let smoke = dark_smoke(&few, &mut dice);
    assert_eq!(smoke.particles.len(), 10);
    for puff in &smoke.particles {
        assert_eq!(
            (puff.velocity, puff.size, puff.life),
            ([0.0; 3], 5.0, 255.0)
        );
        assert_eq!((puff.buoyancy, puff.spin), (-20.0, 0.0));
        assert!((0.0..=std::f32::consts::TAU).contains(&puff.angle));
    }
    assert!(
        smoke
            .particles
            .iter()
            .any(|puff| puff.angle != smoke.particles[0].angle)
    );
    // Growing by 10 a second, living 0.729 s, laid over the frame, untinted and lighting nothing.
    assert_eq!((smoke.layer.size, smoke.layer.life), (10.0, -350.0));
    assert!(smoke.blend == Blend::Over && !smoke.tinted && smoke.light == 0.0);
    assert_eq!((smoke.texture, smoke.ground), ("PARTICLE_CLOUD01", None));
    // Of a body of many points, every ⌊V/300⌋th, 300 at the most.
    let many: Vec<[f32; 3]> = (0..1_000).map(|k| [k as f32, 0.0, 0.0]).collect();
    let smoke = dark_smoke(&many, &mut dice);
    assert_eq!(smoke.particles.len(), DARK_PUFFS);
    assert_eq!(smoke.particles[1].place, [3.0, 0.0, 0.0]);
    // The grey 0x222222, its alpha 39 of 255 at its birth down to none.
    let at = |k: usize| smoke.ramp.0[k].map(|c| (c * 255.0).round());
    assert_eq!(at(255), [34.0, 34.0, 34.0, 39.0]);
    assert_eq!(at(128), [34.0, 34.0, 34.0, 20.0]);
    assert_eq!(at(0), [34.0, 34.0, 34.0, 0.0]);
}

#[test]
fn the_falling_sparks_stand_small_and_fall_ever_faster_gone_in_two_seconds() {
    // The variant 5 at a figure: one at each point, at most 250, still, of the size 3.
    let sparks = falling_sparks(&[[0.0, 0.0, 40.0]; 300], 0xFFFF_0000);
    assert_eq!(sparks.particles.len(), FALLING_SPARKS);
    let first = sparks.particles[0];
    assert_eq!(first.place, [0.0, 0.0, 40.0]);
    assert_eq!(
        (first.velocity, first.buoyancy, first.size),
        ([0.0; 3], 0.0, 3.0)
    );
    assert_eq!(sparks.ramp.at(255.0), [1.0, 0.0, 0.0, 1.0]);
    assert!(sparks.blend == Blend::Add && sparks.light == 100.0 && !sparks.tinted);
    assert_eq!(sparks.ground, Some(0.0));
    assert_eq!(sparks.texture, "PARTICLE_SPARK06");
    // Their buoyancy grows by 30 a second and their size falls by 1.5, their life none.
    let mut system = System::new(1);
    system.particles.push(first);
    system.update_over(1.0, &[sparks.layer], sparks.ground);
    let after = system.particles[0];
    assert_eq!(after.size, 1.5);
    assert_eq!(after.buoyancy, 30.0);
    assert_eq!(after.life, 255.0);
    system.update_over(1.0, &[sparks.layer], sparks.ground);
    assert!(system.particles.is_empty());
    // About a place with no creature: 30 over it within ± 10 along each axis.
    let mut dice = Rng::of(4, 5, 6);
    let points = place_points(FALLING_AT_PLACE, &mut dice);
    assert_eq!(points.len(), 75);
    assert!(
        points
            .iter()
            .all(|&[x, y, z]| x.abs() <= 10.0 && y.abs() <= 10.0 && (20.0..=40.0).contains(&z))
    );
    assert!(points.iter().any(|&[x, _, z]| x != 0.0 && z != 30.0));
    assert_eq!(place_points(FLASH_AT_PLACE, &mut dice).len(), 150);
}

#[test]
fn the_last_burnings_sparks_bounce_and_their_flames_and_scorch_fade() {
    // The goblins' red sparks, the ghoul's and the skeletons' flames, none for another.
    assert_eq!(
        [142, 73, 81, 76].map(burn_variant),
        [Some(0), Some(7), Some(8), None]
    );
    let mut dice = Rng::of(1, 2, 3);
    // One at each point, at most 500 (`0x767FB0`, #4149).
    let sparks = generic_sparks(&[[0.0, 0.0, 10.0]; 600], BURN_SPARKS, &mut dice);
    assert_eq!(sparks.particles.len(), GENERIC_PARTICLES);
    let points: Vec<[f32; 3]> = (0..300_u16).map(|k| [f32::from(k), 0.0, 0.0]).collect();
    let sparks = generic_sparks(&points, BURN_SPARKS, &mut dice);
    assert_eq!(sparks.particles.len(), 300);
    assert_eq!(sparks.particles[299].place, [299.0, 0.0, 0.0]);
    assert_eq!(sparks.ramp.at(255.0)[1], 64.0 / 255.0);
    // A spark that falls onto the ground bounces back up without loss.
    let mut system = System::new(1);
    system.particles.push(Particle {
        place: [0.0, 0.0, 0.5],
        velocity: [0.0, 0.0, -10.0],
        size: 5.0,
        life: 255.0,
        buoyancy: 0.0,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [1.0; 3],
    });
    system.update_over(0.1, &[sparks.layer], Some(0.0));
    assert!(system.particles[0].velocity[2] > 0.0);
    assert!(death_flames(7).is_some() && death_flames(8).is_some() && death_flames(0).is_none());
    // The scorch whole to 10 s, half at 11 s, gone at 12 s; its texture by the coin.
    assert_eq!(scorch_alpha(9.0), Some(1.0));
    assert_eq!(scorch_alpha(11.0), Some(0.5));
    assert_eq!(scorch_alpha(12.0), None);
    assert_eq!(scorch_texture(true), "fx_streaks02");
}

#[test]
fn a_scripts_ring_of_sparks_rises_about_its_place_and_is_gone_in_two_and_a_half_seconds() {
    let mut dice = Rng::of(4, 5, 6);
    // The variant 1 in red: 150 on a ring of 25, rising ever faster, in the colour.
    let ring = generic_ring(RISING_RING, 0xFFFF_0000, &mut dice).unwrap();
    assert_eq!(ring.particles.len(), 150);
    assert_eq!(ring.ramp.at(128.0), [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(ring.light, 150.0);
    for particle in &ring.particles {
        let [x, y, z] = particle.place;
        assert!(((x * x + y * y).sqrt() - 25.0).abs() < 1e-3 && z == 0.0);
        assert!((-90.0..=-10.0).contains(&particle.buoyancy));
    }
    // The variant 4: 500 tighter and smaller; another variant none.
    let spawn = generic_ring(SPAWN_RING, 0xFFFF_FFFF, &mut dice).unwrap();
    assert_eq!(spawn.particles.len(), GENERIC_PARTICLES);
    assert_eq!(spawn.particles[0].size, 7.0);
    assert!(generic_ring(10, 0xFFFF_FFFF, &mut dice).is_none());
    // They live 255 / 104 s.
    let mut system = System::new(150);
    system.particles = ring.particles;
    for _ in 0..24 {
        system.update_over(0.1, &[ring.layer], ring.ground);
    }
    assert!(!system.particles.is_empty());
    system.update_over(0.1, &[ring.layer], ring.ground);
    assert!(system.particles.is_empty());
}

#[test]
fn a_scripts_smoke_puffs_rise_ever_faster_tinted_and_are_gone_in_1_275_seconds() {
    let mut dice = Rng::of(7, 8, 9);
    // The variant 10 in a grey: 25 about the place, of the colour's bytes over 256, tinted.
    let smoke = generic_smoke(SMOKE_PUFFS, 0xFF80_8080, &mut dice).unwrap();
    assert_eq!(smoke.particles.len(), 25);
    // The variants 11 and 12 the same smoke, larger; none for another.
    let count = |variant| generic_smoke(variant, 0xFF80_8080, &mut Rng::of(1, 1, 1));
    assert_eq!(count(11).map(|smoke| smoke.particles.len()), Some(60));
    assert_eq!(count(12).map(|smoke| smoke.particles.len()), Some(80));
    assert!(count(9).is_none() && count(13).is_none());
    assert_eq!(smoke.ramp.at(255.0), [0.5, 0.5, 0.5, 0.996].map(byte));
    assert!(smoke.ramp.at(0.0)[3] < 0.01);
    assert!(smoke.tinted && smoke.light == 0.0 && smoke.blend == Blend::Over);
    for particle in &smoke.particles {
        let [x, y, z] = particle.place;
        assert!(x.abs() <= 15.0 && y.abs() <= 15.0 && z.abs() <= 4.0);
        assert!((-70.0..=-50.0).contains(&particle.buoyancy));
        assert!((7.0..=9.0).contains(&particle.size));
        assert_eq!(particle.velocity[2], 5.0);
    }
    // They rise, grow by 10 a second and live 255 / 200 s.
    let mut system = System::new(25);
    system.particles.clone_from(&smoke.particles);
    for _ in 0..12 {
        system.update(0.1, &[smoke.layer]);
    }
    let first = (smoke.particles[0], system.particles[0]);
    assert!(first.1.place[2] > first.0.place[2] + 30.0);
    assert!((first.1.size - first.0.size - 12.0).abs() < 1e-3);
    system.update(0.1, &[smoke.layer]);
    assert!(system.particles.is_empty());
}

#[test]
fn a_gold_arrow_bobs_and_turns_under_a_helix_that_fades_in_and_out() {
    let mut dice = Rng::of(1, 2, 3);
    let mut beacon = Beacon::new(&mut dice);
    assert_eq!(beacon.arrow(), (0.0, 45.0));
    assert_eq!(beacon.light(), 100.0);
    // Half a cycle on (1.6 s): the helix whole, the arrow turned by 3.2 radians.
    for _ in 0..16 {
        beacon.update(0.1, &mut dice);
    }
    assert!(beacon.alpha() > 0.99);
    let (spin, height) = beacon.arrow();
    assert!((spin - 3.2).abs() < 1e-3 && (35.0..=55.0).contains(&height));
    // The ribbons: 50 segments each, a fifth of a radian and a quarter of a unit apart.
    let [flat, upright] = beacon.helix();
    assert_eq!((flat.len(), upright.len()), (50, 50));
    let [inner, outer] = flat[0];
    let radius = |[x, y, _]: [f32; 3]| x.hypot(y);
    assert!((radius(inner) - 15.0).abs() < 1e-3 && (radius(outer) - 19.0).abs() < 1e-3);
    assert!((upright[0][0][2] - upright[0][1][2] - 4.0).abs() < 1e-3);
    assert!((flat[1][0][2] - flat[0][0][2] - 0.25).abs() < 1e-4);
    // The cycle ends at 3.33 s, the helix starting again at its foot, 50 over the place.
    for _ in 0..18 {
        beacon.update(0.1, &mut dice);
    }
    assert!((beacon.helix()[0][0][0][2] - 50.0).abs() < 1.0);
    assert!((25.0..=175.0).contains(&beacon.light()));
}

#[test]
fn the_glitter_wanders_within_ten_its_sparks_in_full_hues() {
    for step in 0..200 {
        let t = step as f32 * 0.137;
        let sparks = glitter(t, GLITTER_SPARKS[2]);
        assert_eq!(sparks.len(), 8);
        for spark in sparks {
            assert!(spark.offset.iter().all(|v| v.abs() <= 10.0));
            assert!((1.0..=3.0).contains(&spark.half));
            let peak = spark.colour.iter().copied().fold(0.0, f32::max);
            assert!((peak - 250.0 / 255.0).abs() < 1e-5);
            assert!(spark.colour.contains(&0.0));
        }
    }
    // The wheel runs on round its turn: blue at 0, yellow at a half, red at two thirds.
    assert_eq!(hue_colour(0.0, 1.0), [0.0, 0.0, 1.0]);
    assert_eq!(hue_colour(0.5, 1.0), [1.0, 1.0, 0.0]);
    assert_eq!(hue_colour(4.0 / 6.0, 1.0), [1.0, 0.0, 0.0]);
    let near_end = hue_colour(0.999, 1.0);
    assert!(near_end[2] == 1.0 && near_end[0] < 0.01);
    // A spark's hue turns once in two seconds of the game, its time running at half of them.
    let (now, later) = (glitter(3.0, 3), glitter(4.0, 3));
    assert!((now[0].colour[0] - later[0].colour[0]).abs() < 1e-4);
}

#[test]
fn a_mouse_events_sparks_rise_as_high_as_25_at_half_the_value() {
    for step in 0..200 {
        let t = step as f32 * 0.137;
        let (event, glitter) = (event_sparks(t, 8), glitter(t, 8));
        for (spark, glint) in event.iter().zip(&glitter) {
            assert!((0.0..=25.0).contains(&spark.offset[2]));
            // The same wander across and along, and the same grey square.
            assert_eq!(spark.offset[..2], glint.offset[..2]);
            assert!((spark.half - glint.half).abs() < f32::EPSILON);
            let peak = spark.colour.iter().copied().fold(0.0, f32::max);
            assert!((peak - 125.0 / 255.0).abs() < 1e-5);
        }
    }
}

#[test]
fn a_ramp_runs_from_its_birth_to_its_death() {
    let ramp = flame_ramp();
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(close(ramp.at(255.0)[3], 90.0 / 255.0));
    // The 23rd entry, the next key's first, opaque, the 22nd a step short of it.
    assert!(close(ramp.at(255.0 - 22.0)[3], 1.0));
    assert!(ramp.at(255.0 - 21.0)[3] < 1.0);
    assert!(ramp.at(0.0).iter().all(|c| *c < 0.01));
    // Each channel kept as its byte, `v·255` truncated: black to white over 256 entries, the
    // entry `255 − s` at `s/256` of the way, its byte `⌊255·s/256⌋`.
    let grey = Ramp::new([0.0; 4], &[([1.0; 4], 256)]);
    for s in 0..=255_u16 {
        let byte = (255 * u32::from(s)) / 256;
        #[expect(clippy::cast_precision_loss, reason = "a byte")]
        let whole = byte as f32 / 255.0;
        assert_eq!(grey.at(f32::from(255 - s)), [whole; 4], "{s}");
    }
}

#[test]
fn a_risen_undeads_ring_rises_and_its_even_half_falls_back() {
    let burst = rise_ring();
    assert_eq!(burst.particles.len(), 75);
    let radius = |p: &Particle| p.place[0].hypot(p.place[1]);
    assert!(
        burst
            .particles
            .iter()
            .all(|p| (radius(p) - 17.5).abs() < 1e-3)
    );
    let mut system = System::new(75);
    system.particles = burst.particles.clone();
    for _ in 0..42 {
        system.update(1.0 / 60.0, &[burst.layer]);
    }
    // At 0.7 s the even ones stand at their highest, about 24.5, the odd ones at 49.
    let even = system.particles[0].place[2];
    let odd = system.particles[1].place[2];
    assert!((even - 24.5).abs() < 1.0, "{even}");
    assert!((odd - 49.0).abs() < 1.0, "{odd}");
    // All gone at 1.275 s.
    for _ in 0..36 {
        system.update(1.0 / 60.0, &[burst.layer]);
    }
    assert!(system.particles.is_empty());
}

#[test]
fn a_vanishing_corpses_dust_leaves_its_points_and_fades() {
    let mut dice = Rng::of(0, 0, 9);
    let points: Vec<[f32; 3]> = (0..200_u8).map(|k| [0.0, 0.0, f32::from(k)]).collect();
    let burst = body_end(BodyEnd::Dust, &points, [0.0; 3], &mut dice);
    assert_eq!(burst.particles.len(), 150);
    assert!(
        burst
            .particles
            .iter()
            .zip(&points)
            .all(|(p, &at)| p.place == at && p.frame < 4)
    );
    assert_eq!(burst.ramp.at(255.0)[3], byte(0.5));
    assert!(
        body_end(BodyEnd::Dust, &[], [0.0; 3], &mut dice)
            .particles
            .is_empty()
    );
    let mut system = System::new(150);
    system.particles = burst.particles;
    for _ in 0..154 {
        system.update(1.0 / 60.0, &[burst.layer]);
    }
    assert!(system.particles.is_empty());
}

#[test]
fn the_bodies_ends_burst_by_their_variants() {
    let mut dice = Rng::of(0, 0, 9);
    let points = vec![[0.0, 0.0, 10.0]; 600];
    let counts = [BodyEnd::Sparks, BodyEnd::Smoke, BodyEnd::Stone]
        .map(|end| body_end(end, &points, [0.0; 3], &mut dice).particles.len());
    assert_eq!(counts, [500, 250, 150]);
    // The sparks: blue-white to black, added whole, of a size of 2, rising by −5 ± 5; no
    // wind.
    let wind = [1.2, 0.0, 0.0];
    let sparks = body_end(BodyEnd::Sparks, &points, wind, &mut dice);
    assert_eq!(sparks.layer.wind, [0.0; 3]);
    assert_eq!(
        (sparks.texture, sparks.blend),
        ("PARTICLE_SPARK06", Blend::Whole)
    );
    assert_eq!(sparks.ramp.at(255.0), [0.8, 0.9, 1.0, 1.0].map(byte));
    assert!(
        sparks
            .particles
            .iter()
            .all(|p| p.size == 2.0 && (-10.0..=0.0).contains(&p.buoyancy) && p.frame == 0)
    );
    // The smoke: black at the alpha of its life, laid over, gone at 1.7 s.
    let smoke = body_end(BodyEnd::Smoke, &points, wind, &mut dice);
    assert_eq!(smoke.layer.wind, [0.0; 3]);
    assert_eq!(
        (smoke.texture, smoke.blend),
        ("PARTICLE_SMOKE03", Blend::Over)
    );
    assert_eq!(smoke.ramp.at(255.0), [0.0, 0.0, 0.0, 1.0]);
    assert!((smoke.ramp.at(128.0)[3] - 0.5).abs() < 0.01);
    // The dusts keep the wind of their start; the stone's pale green, smaller and slower than
    // the bone's.
    assert_eq!(
        body_end(BodyEnd::Dust, &points, wind, &mut dice).layer.wind,
        wind
    );
    let stone = body_end(BodyEnd::Stone, &points, wind, &mut dice);
    assert_eq!(stone.layer.wind, wind);
    assert!((stone.ramp.at(255.0)[1] - byte(0.684)).abs() < 1e-3);
    assert!(
        stone
            .particles
            .iter()
            .all(|p| p.size == 7.0 && (-24.0..=-8.0).contains(&p.buoyancy))
    );
    assert_eq!(vertex_picks_at_most(&[400, 200], 150).len(), 150);
    assert_eq!(vertex_picks_at_most(&[400, 200], 150)[1], (0, 4));
}

#[test]
fn a_fire_rises_and_dies_by_its_layers() {
    let fire = fire(10).unwrap();
    let mut system = System::new(fire.count);
    let mut dice = Rng::of(0, 0, 7);
    for _ in 0..60 {
        system.update(1.0 / 60.0, &fire.layers);
        system.emit(&fire.blocks, &fire.layers, fire.count, &mut dice);
    }
    // About 50 a second, the flames four in five.
    let flames = system.particles.iter().filter(|p| p.layer == 0).count();
    let smokes = system.particles.len() - flames;
    assert!(
        (40..=60).contains(&system.particles.len()),
        "{}",
        system.particles.len()
    );
    assert!(flames > smokes);
    // The flames rise.
    assert!(system.particles.iter().all(|p| p.velocity[2] > -1.0));
    // A flame lives 1.275 s.
    for _ in 0..90 {
        system.update(1.0 / 60.0, &fire.layers);
    }
    assert!(system.particles.iter().all(|p| p.layer == 1));
    assert_eq!(fire_variant(884), Some(12));
}

#[test]
fn the_smoke_classs_fires_and_smokes_are_its_variants_table() {
    // The scripts' types by their variants 1 to 13 (docs/re/effects.md, "The fires and smokes").
    let kinds = [
        771, 810, 811, 812, 813, 876, 879, 882, 881, 886, 885, 884, 904,
    ];
    for (variant, kind) in (1..=13).zip(kinds) {
        assert_eq!(fire_variant(kind), Some(variant), "{kind}");
    }
    assert_eq!(fire_variant(880), None);
    assert!(fire(0).is_none() && fire(14).is_none());
    let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
    let grey = |g: f32, a: f32| [g / 255.0, g / 255.0, g / 255.0, a];
    // The chimneys' smokes 1 to 3 and the lavas' 8 and 9: their life and growth a second, their
    // buoyancy, size, place's spread, velocity and its spread, spin's spread and interval.
    type Smoke = (
        u8,
        [f32; 2],
        [f32; 2],
        [f32; 2],
        [f32; 3],
        [f32; 3],
        f32,
        f32,
        f32,
    );
    let smokes: [Smoke; 5] = [
        (
            1,
            [-300.0, 10.0],
            [-50.0, 0.0],
            [6.0, 2.0],
            [2.0; 3],
            [0.0, 0.0, 1.0],
            0.3,
            3.0,
            0.04,
        ),
        (
            2,
            [-120.0, 10.0],
            [1.5, 0.0],
            [5.0, 2.0],
            [2.0; 3],
            [0.0, 0.0, 23.0],
            2.0,
            3.0,
            0.1,
        ),
        (
            3,
            [-75.0, 8.0],
            [2.0, 0.0],
            [5.0, 2.0],
            [2.0; 3],
            [0.0, 0.0, 30.0],
            2.0,
            3.0,
            0.1,
        ),
        (
            8,
            [-200.0, 12.0],
            [-35.0, 5.0],
            [1.0, 0.75],
            [5.0, 0.0, 0.0],
            [0.0; 3],
            0.4,
            1.0,
            0.03,
        ),
        (
            9,
            [-150.0, 14.0],
            [-35.0, 5.0],
            [1.5, 1.0],
            [20.0, 0.0, 0.0],
            [0.0; 3],
            0.5,
            2.0,
            0.03,
        ),
    ];
    for (variant, [life, size], buoyancy, sizes, place, velocity, drift, spin, interval) in smokes {
        let smoke = fire(variant).unwrap();
        // `SMOKE03`'s 2 × 2 frames, a frame of four at random, laid over by their alpha; the
        // chimneys' tinted by the light, the lavas' not.
        assert_eq!(
            (smoke.texture, smoke.grid, smoke.count, smoke.light),
            ("particle_smoke03", 2, SMOKE_PARTICLES, 0.0)
        );
        assert_eq!(smoke.tinted, variant <= 3, "{variant}");
        assert_eq!(smoke.blends, [Blend::Over]);
        let layer = Layer {
            life,
            size,
            ..Layer::default()
        };
        assert_eq!(smoke.layers, [layer], "{variant}");
        let block = Block {
            buoyancy: spread(buoyancy[0], buoyancy[1]),
            size: spread(sizes[0], sizes[1]),
            spin: spread(0.0, spin),
            velocity: spread(velocity, [drift; 3]),
            offset: spread([0.0; 3], place),
            interval,
            frames: 4,
            ..Block::default()
        };
        assert_eq!(smoke.blocks, [block], "{variant}");
        // The chimneys' grey of 224, the life their alpha; the lavas' ramp B from the alpha 1.
        let ramp = &smoke.ramps[0].0;
        if variant <= 3 {
            assert!(close(ramp[255], grey(224.0, 1.0)));
            assert!(
                close(ramp[0], grey(224.0, byte(1.0 / 256.0))),
                "{:?}",
                ramp[0]
            );
        } else {
            let alpha = if variant == 8 { 0.77 } else { 1.0 };
            assert!(close(ramp[255], grey(60.0, 1.0)));
            assert!(close(ramp[145], grey(33.0, byte(alpha))), "{variant}");
        }
    }
    // The fire smokes 4 to 6 and the fires 11 and 12, a flame and a smoke: their lives and
    // growths a second, the flame's size and the smoke's, the places' spread along x and y, the
    // velocities' spreads and the light.
    type Flames = (u8, [f32; 2], [f32; 2], [f32; 4], [f32; 2], [f32; 2], f32);
    let fires: [Flames; 5] = [
        (
            4,
            [-200.0, -180.0],
            [15.0, 10.0],
            [0.5, 0.2, 1.0, 0.5],
            [4.0, 0.0],
            [0.2, 0.3],
            280.0,
        ),
        (
            5,
            [-150.0, -130.0],
            [17.5, 10.0],
            [0.75, 0.35, 2.0, 0.75],
            [9.0, 0.0],
            [0.35, 0.4],
            370.0,
        ),
        (
            6,
            [-100.0, -80.0],
            [20.0, 10.0],
            [1.0, 0.5, 3.0, 1.0],
            [9.0, 0.0],
            [0.5, 0.5],
            530.0,
        ),
        (
            11,
            [-160.0, -150.0],
            [10.0, 10.0],
            [0.75, 0.35, 2.0, 0.75],
            [7.0, 0.0],
            [0.35, 0.4],
            370.0,
        ),
        (
            12,
            [-100.0, -100.0],
            [12.0, 12.0],
            [1.0, 0.5, 3.0, 1.0],
            [9.0, 0.0],
            [0.5, 0.5],
            530.0,
        ),
    ];
    for (variant, lives, growths, [flame, flames, smoke, smokes], [x, y], drifts, light) in fires {
        let fire = fire(variant).unwrap();
        // `FIRE03` whole, the flames added by their alpha and the smoke laid over by it, both
        // untinted.
        assert_eq!(
            (fire.texture, fire.grid, fire.count, fire.light, fire.tinted),
            ("particle_fire03", 1, SMOKE_PARTICLES, light, false)
        );
        assert_eq!(fire.blends, [Blend::Add, Blend::Over]);
        let layer = |k: usize| Layer {
            life: lives[k],
            size: growths[k],
            ..Layer::default()
        };
        assert_eq!(fire.layers, [layer(0), layer(1)], "{variant}");
        let block = |buoyancy: f32, size: Spread<f32>, drift: f32| Block {
            buoyancy: spread(-35.0, buoyancy),
            size,
            velocity: spread([0.0; 3], [drift; 3]),
            offset: spread([0.0; 3], [x, y, 0.0]),
            interval: 0.02,
            ..Block::default()
        };
        let blocks = [
            block(34.0, spread(flame, flames), drifts[0]),
            block(5.0, spread(smoke, smokes), drifts[1]),
        ];
        assert_eq!(fire.blocks, blocks, "{variant}");
        // Ramp A, the flame: its keys at the entries 255, 233, 204 and 119, to transparent black.
        let ramp = &fire.ramps[0].0;
        let c = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a / 255.0];
        assert!(close(ramp[255], c(254.0, 243.0, 131.0, 90.0)));
        assert!(close(ramp[233], c(254.0, 80.0, 40.0, 255.0)));
        assert!(close(ramp[204], c(232.0, 67.0, 20.0, 229.0)));
        assert!(close(ramp[119], c(0.0, 0.0, 0.0, 139.0)));
        assert!(ramp[0][3] < 0.005);
        // The fire smokes' ramp B at their alpha, the fires' ramp C.
        let ramp = &fire.ramps[1].0;
        if variant <= 6 {
            let alpha = [0.5, 0.77, 1.0][usize::from(variant - 4)];
            assert!(close(ramp[255], grey(60.0, 0.0)));
            assert!(close(ramp[145], grey(33.0, byte(alpha))), "{variant}");
            assert!(close(ramp[0], grey(33.0 / 146.0, alpha / 146.0).map(byte)));
        } else {
            assert!(close(ramp[255], grey(159.0, 0.0)));
            assert!(close(ramp[145], grey(133.0, 80.0 / 255.0)));
            assert!(close(
                ramp[0],
                grey(133.0 - 33.0 * 145.0 / 146.0, 80.0 / 255.0 / 146.0).map(byte)
            ));
        }
    }
}

#[test]
fn a_magic_fire_burns_three_layers_each_of_its_frame_by_their_rates() {
    let fire = fire(fire_variant(904).unwrap()).unwrap();
    assert_eq!((fire.layers.len(), fire.grid, fire.light), (3, 2, 230.0));
    assert!(fire.blends.iter().all(|&blend| blend == Blend::Whole));
    let mut system = System::new(fire.count);
    let mut dice = Rng::of(0, 0, 11);
    let mut born = [0_usize; 3];
    for _ in 0..600 {
        let before = system.particles.len();
        system.update(1.0 / 60.0, &fire.layers);
        let survived = system.particles.len();
        system.emit(&fire.blocks, &fire.layers, fire.count, &mut dice);
        for particle in &system.particles[survived..] {
            born[usize::from(particle.layer)] += 1;
        }
        assert!(survived <= before);
    }
    // Each particle takes its layer's frame.
    assert!(system.particles.iter().all(|p| p.frame == p.layer));
    // About 38 a second over 10 s, by the rates' shares 0.38, 0.16 and 0.46.
    let all: usize = born.iter().sum();
    assert!((360..=400).contains(&all), "{all}");
    let share = |k: usize| born[k] as f32 / all as f32;
    assert!((share(0) - 0.385).abs() < 0.06, "{born:?}");
    assert!((share(1) - 0.156).abs() < 0.05, "{born:?}");
    assert!((share(2) - 0.459).abs() < 0.06, "{born:?}");
    // The flames rise; the glows hang about the system's place, not their block's 20 up.
    assert!(
        system
            .particles
            .iter()
            .filter(|p| p.layer == 0)
            .all(|p| p.velocity[2] > 0.0)
    );
    let glows: Vec<_> = system.particles.iter().filter(|p| p.layer == 2).collect();
    assert!(!glows.is_empty() && glows.iter().all(|p| p.place[2].abs() < 2.0));
}

#[test]
fn a_geyser_bursts_a_second_and_one_of_them_sounds() {
    let mut dice = Rng::of(0, 0, 3);
    let mut fire = fire(7).unwrap();
    let mut latch = false;
    let mut geyser = Geyser { clock: 1.5 };
    assert_eq!(
        geyser.update(0.4, &mut fire, &mut latch, &mut dice),
        Jet::Rests
    );
    assert_eq!(fire.blocks[0].interval, 0.1);
    // Below 1, the burst; its sound once, and none for another geyser while it bursts.
    assert_eq!(
        geyser.update(0.2, &mut fire, &mut latch, &mut dice),
        Jet::Bursts { sounds: true }
    );
    assert_eq!(fire.blocks[0].velocity.value[2], 200.0);
    let mut other = Geyser { clock: 0.5 };
    assert_eq!(
        other.update(0.1, &mut fire, &mut latch, &mut dice),
        Jet::Bursts { sounds: false }
    );
    // Past 0, at rest again 30 to 100 s on, the latch open.
    assert_eq!(
        geyser.update(1.0, &mut fire, &mut latch, &mut dice),
        Jet::Rests
    );
    assert!((30.0..=100.0).contains(&geyser.clock) && !latch);
}

#[test]
fn a_creature_bleeds_by_its_class_its_set_and_its_type() {
    assert!(bleeds(30, 1, 0) && bleeds(36, 2, 1) && bleeds(44, 3, 2));
    // No undead, no set of bones nor of none, no dragon.
    assert!(!bleeds(30, 5, 0) && !bleeds(30, 1, 3) && !bleeds(30, 1, 4));
    assert!(!bleeds(52, 1, 0) && !bleeds(1, 1, 0));
}

#[test]
fn a_blood_fountain_spurts_five_seconds_then_dries_up() {
    let mut dice = Rng::of(9, 0, 8);
    let mut fountain = BloodFountain::new(0);
    assert_eq!(
        fountain.ramp.at(255.0),
        [255.0 / 256.0, 12.0 / 256.0, 0.0, 1.0].map(byte)
    );
    let place = [0.0, 0.0, 50.0];
    for _ in 0..50 {
        fountain.update(0.1, place, ([0.0, 0.0, 1.0], 0.0), &mut dice);
    }
    assert_eq!(fountain.strength, 1.0);
    // A drop every 0.005 s living 1.42 s, unless the ground takes it first.
    let count = fountain.system.particles.len();
    assert!((200..=284).contains(&count), "{count}");
    assert!(fountain.system.particles.iter().all(|p| p.place[2] > 0.0));
    fountain.update(0.1, place, ([0.0, 0.0, 1.0], 0.0), &mut dice);
    assert!((fountain.strength - 0.95).abs() < 1e-4);
    for _ in 0..19 {
        fountain.update(0.1, place, ([0.0, 0.0, 1.0], 0.0), &mut dice);
    }
    assert!(fountain.done());
}

#[test]
fn a_death_spurts_in_one_case_of_ten_and_a_marked_one_in_three() {
    struct Roll(u32);
    impl Dice for Roll {
        fn below(&mut self, n: u32) -> u32 {
            assert_eq!(n, 101);
            self.0
        }
    }
    let spurts = |roll, marked| spurts_at_death(&mut Roll(roll), marked);
    assert!(spurts(9, false) && !spurts(10, false));
    assert!(spurts(10, true) && spurts(29, true) && !spurts(30, true));
}

#[test]
fn a_blood_fountain_bleeds_the_colour_of_its_set() {
    assert_eq!(
        BloodFountain::blood(1).at(255.0)[..2],
        [12.0 / 256.0, 255.0 / 256.0].map(byte)
    );
    assert_eq!(
        BloodFountain::blood(2).at(255.0)[..2],
        [byte(12.0 / 256.0); 2]
    );
    // Its death one entry short of its last key, transparent black.
    assert!(BloodFountain::blood(0).at(0.0).iter().all(|c| *c < 0.01));
    let mut dice = Rng::of(1, 2, 3);
    let sounds: std::collections::HashSet<u32> = (0..50).map(|_| blood_sound(&mut dice)).collect();
    assert_eq!(sounds.len(), 2);
}

#[test]
fn a_dragons_breath_burns_from_its_head_after_its_wait_and_lays_fires() {
    let mut dice = Rng::of(5, 2, 852);
    let mut fire = DragonFire::new(dragon_fire_variant(88), &mut dice);
    assert_eq!(fire.variant, 2);
    let head = [0.0, 0.0, 200.0];
    let mut laid = 0;
    for _ in 0..14 {
        laid += u32::from(fire.update(0.1, head, [0.0, -1.0, 0.0], &mut dice));
    }
    // Nothing for 1.5 s.
    assert!(!fire.burns() && fire.system.particles.is_empty() && laid == 0);
    for _ in 0..11 {
        laid += u32::from(fire.update(0.1, head, [0.0, -1.0, 0.0], &mut dice));
    }
    // Then a jet along the head's −y, at most 0.2 s long, and a fire every 0.3 s.
    assert!(fire.burns() && !fire.system.particles.is_empty());
    assert!(fire.system.particles.iter().all(|p| p.place[1] < 10.0));
    assert!(fire.system.particles.iter().all(|p| p.place[1] > -260.0));
    assert!((3..=4).contains(&laid), "{laid}");
    for _ in 0..16 {
        fire.update(0.1, head, [0.0, -1.0, 0.0], &mut dice);
    }
    assert!(fire.done());
}

#[test]
fn a_fire_on_the_ground_burns_two_seconds_and_dies_down() {
    let mut dice = Rng::of(5, 3, 923);
    let mut fire = GroundFire::new(0);
    for _ in 0..20 {
        fire.update(0.1, &mut dice);
    }
    let count = fire.system.particles.len();
    assert!((45..=51).contains(&count), "{count}");
    assert!(
        fire.system
            .particles
            .iter()
            .all(|p| p.place[0].abs() <= 50.0 && p.place[2] == 0.0)
    );
    assert!(!fire.done());
    for _ in 0..26 {
        fire.update(0.1, &mut dice);
    }
    assert!(fire.done());
    assert_eq!(GroundFire::ramp().at(255.0), [0.0; 4]);
    assert_eq!(GroundFire::ramp().at(128.0)[0], byte(200.0 / 256.0));
}

#[test]
fn the_breath_bounces_every_third_of_pi_and_leaves_a_narrower_fire_and_sparks() {
    // Its bounces at π/6 + kπ/3: 0.52, 1.57 and 2.62 s.
    let bounces: Vec<u32> = (1..=300_u16)
        .filter(|&k| breath_bounced(f32::from(k - 1) / 100.0, f32::from(k) / 100.0))
        .map(u32::from)
        .collect();
    assert_eq!(bounces, [53, 158, 262]);
    // Its fire of the variant 1: the flame shorter and narrower, the light 100.
    let fire = breath_small_fire();
    let variant_2 = small_fire();
    assert_eq!(fire.layers[0].life, -200.0);
    assert_eq!(fire.layers[0].size, 15.0);
    assert_eq!(fire.layers[1], variant_2.layers[1]);
    assert_eq!(fire.blocks[0].size, spread(0.5, 0.2));
    assert_eq!(fire.blocks[0].velocity, spread([0.0; 3], [0.2; 3]));
    assert_eq!(fire.blocks[0].offset, spread([0.0; 3], [4.0, 0.0, 0.0]));
    assert_eq!(fire.blocks[0].buoyancy, variant_2.blocks[0].buoyancy);
    assert_eq!(fire.blocks[1].size, spread(1.0, 0.5));
    assert_eq!(fire.blocks[1].spin, spread(0.0, 0.5));
    assert_eq!(fire.blocks[1].velocity, spread([0.0; 3], [0.3; 3]));
    assert_eq!(fire.blocks[1].buoyancy, variant_2.blocks[1].buoyancy);
    assert_eq!(fire.light, 100.0);
    let peak = |fire: &Fire| {
        (145..=255_u8)
            .map(|life| fire.ramps[1].at(f32::from(life))[3])
            .fold(0.0, f32::max)
    };
    assert!((peak(&fire) - 0.496).abs() < 0.01 && (peak(&variant_2) - 0.996).abs() < 0.01);
    assert_eq!(
        (fire.texture, fire.count),
        (variant_2.texture, variant_2.count)
    );
    // Its sparks: 80, white at birth, falling to black, added whole, its light 200.
    let sparks = bounce_sparks(&mut Rng::of(9, 9, 1009));
    assert_eq!(sparks.particles.len(), 80);
    assert_eq!(sparks.blend, Blend::Whole);
    assert_eq!(sparks.light, 200.0);
    assert_eq!((sparks.layer.life, sparks.layer.size), (-200.0, -2.0));
    assert!((sparks.ramp.at(255.0)[0] - 254.0 / 255.0).abs() < 1e-6);
    let orange = sparks.ramp.at(155.0);
    let expected = [254.0 / 255.0, 129.0 / 255.0, 74.0 / 255.0];
    assert!(
        (0..3).all(|c| (orange[c] - expected[c]).abs() < 0.01),
        "{orange:?}"
    );
    assert!(sparks.ramp.at(0.0)[0] < 0.01);
    let all = |test: &dyn Fn(&Particle) -> bool| sparks.particles.iter().all(test);
    let most =
        |value: &dyn Fn(&Particle) -> f32| sparks.particles.iter().map(value).fold(0.0, f32::max);
    assert!(all(&|p| p.place[0].abs() <= 7.0
        && p.place[1].abs() <= 7.0
        && p.place[2] == 0.0));
    assert!(most(&|p| p.place[0].abs()) > 3.0 && most(&|p| p.place[1].abs()) > 3.0);
    assert!(all(&|p| (80.0..=200.0).contains(&p.velocity[2])));
    assert!(all(&|p| (70.0..=150.0).contains(&p.buoyancy)));
    assert!(all(&|p| (5.0..=9.0).contains(&p.size)));
    // Their angles rolled and drawn unturned (the flags `0x19` lack `0x04`).
    assert!(all(&|p| p.angle == 0.0 && p.spin == 0.0));
}

#[test]
fn a_fire_skins_arrow_is_thrown_off_in_a_low_arc_to_its_end_turned_and_not_turning() {
    let end = [120.0, -40.0, 0.0];
    let tau = std::f32::consts::TAU;
    // The lowest rolls: 50 high, its share rising by 0.5 a second; the highest: 60 and 0.7.
    for (high, height, seconds, turns) in [(false, 50.0, 2.0, 0.0), (true, 60.0, 1.0 / 0.7, tau)] {
        let mut dice = Ends(high);
        let mut burst = LavaBurst::thrown(end, &mut dice);
        assert_eq!(burst.turns, [turns; 2]);
        let mut highest = 0.0_f32;
        let mut gone = 0.0_f32;
        while !burst.update(0.01, &mut dice) {
            highest = highest.max(burst.place()[2]);
            gone += 0.01;
            assert!(gone < 3.0);
        }
        assert!((highest - height).abs() < 0.5, "{highest}");
        assert!((gone - seconds).abs() < 0.03, "{gone}");
        // Its arrow never turns, and it lands at the way's end.
        assert_eq!(burst.turns, [turns; 2]);
        let [x, y, _] = burst.place();
        assert!(
            (x - end[0]).abs() < 2.0 && (y - end[1]).abs() < 1.0,
            "{x} {y}"
        );
    }
    assert_eq!((THROWN_ARROW_SCALE, THROWN_FROM), (0.6, 50.0));
}

#[test]
fn deep_lava_bursts_throw_a_rock_in_an_arc_that_lays_a_small_fire() {
    assert!(deep_lava(5, [-10, -5, -2, -30]));
    assert!(!deep_lava(5, [-10, -5, -1, -30]) && !deep_lava(1, [-10; 4]));
    assert!(!deep_lava(8, [-10; 4]));
    let mut dice = Rng::of(4, 8, 877);
    let mut burst = LavaBurst::new(&mut dice);
    let mut highest = 0.0_f32;
    let mut seconds = 0.0;
    while !burst.update(0.05, &mut dice) {
        highest = highest.max(burst.place()[2]);
        seconds += 0.05;
        assert!(seconds < 3.0);
    }
    // 1.7 to 2.5 s up to 80 to 180 high, 150 to 250 away.
    assert!((1.6..=2.6).contains(&seconds), "{seconds}");
    assert!((79.0..=181.0).contains(&highest), "{highest}");
    // Past the way's end by the last run's step, under it a little: the fire goes on the ground.
    let [x, y, z] = burst.place();
    assert!(
        (149.0..=260.0).contains(&x.hypot(y)) && z < 1.0,
        "{x} {y} {z}"
    );
    assert!(!burst.flies() && !burst.done());
    assert_eq!(
        LavaBurst::ramp().at(255.0),
        [127.0 / 255.0, 49.0 / 255.0, 9.0 / 255.0, 1.0]
    );
    let mut flames = LavaFlames::new(&mut dice);
    assert_eq!(flames.system.particles.len(), 5);
    for _ in 0..40 {
        flames.update(0.05);
    }
    assert!(flames.done());
}

#[test]
fn an_arrows_fire_sparks_along_its_shaft_and_lights_by_its_share() {
    let mut dice = Rng::of(7, 9, 796);
    let mut sparks = ArrowSparks::of_weapon(crate::arrows::Element::Fire, 0.5).unwrap();
    assert!(ArrowSparks::of_weapon(crate::arrows::Element::Magic, 0.5).is_none());
    assert_eq!(sparks.light(), 300.0);
    // An arrow's are of the share 0 whatever its element's: of the size 2, its fire's light 200.
    let arrow = ArrowSparks::of_arrow(crate::arrows::Element::Fire).unwrap();
    assert_eq!(arrow.light(), 200.0);
    assert_eq!(arrow.block().size, spread(2.0, 0.0));
    assert_eq!(arrow.layer().size, 10.0);
    // A weapon's in thousandths, truncated.
    let weapon = ArrowSparks::of_weapon(crate::arrows::Element::Poison, 0.4129).unwrap();
    assert!((weapon.share - 0.412).abs() < 1e-6);
    let shaft = [[0.0, 0.0, 50.0], [60.0, 0.0, 50.0]];
    for _ in 0..10 {
        sparks.update(0.05, shaft, &mut dice);
    }
    // A spark every 0.1 s, living 0.425 s, on the shaft.
    let count = sparks.system.particles.len();
    assert!((4..=5).contains(&count), "{count}");
    assert!(
        sparks
            .system
            .particles
            .iter()
            .all(|p| (0.0..=60.0).contains(&p.place[0]) && p.place[2] == 50.0)
    );
    assert_eq!(
        sparks.colour(255.0),
        [1.0, 136.0 / 255.0, 68.0 / 255.0, 1.0]
    );
}

#[test]
fn a_burning_bone_burns_white_half_a_second_and_its_flames_rise() {
    let mut dice = Rng::of(7, 8, 788);
    let mut bone = BurningBone::new(0.0, 0);
    assert_eq!(bone.grey, 1.0);
    assert_eq!(BurningBone::new(20.0, 0).grey, 55.0 / 255.0);
    let at = [0.0, 0.0, 100.0];
    for _ in 0..10 {
        bone.update(0.05, at, &mut dice);
    }
    assert!(!bone.system.particles.is_empty());
    assert!(bone.system.particles.iter().all(|p| p.velocity[2] > 0.0));
    for _ in 0..12 {
        bone.update(0.05, at, &mut dice);
    }
    assert!(bone.done());
}

#[test]
fn a_blaze_burns_a_third_of_the_bones_its_burns_seconds_and_half_a_second_more() {
    // Each of the 50 bones of a roll of 0 burns: rolls of 0, 1 and 2 by turns, a third.
    let rolls: Vec<u32> = (0..50).collect();
    let mut dice = crate::spawning::Script::new(rolls);
    let bones = blaze_bones(&mut dice);
    assert_eq!(dice.taken(), 50);
    assert_eq!(bones, (0..50).step_by(3).collect::<Vec<_>>());
    // The Dwarf's 1085 at the level 1: 3 seconds, flames of 12 in the grey 135 for 3.5 s.
    let mut bone = BurningBone::blaze(3.0);
    assert_eq!(bone.grey, 135.0 / 255.0);
    assert_eq!(bone.size, 12.0);
    let mut dice = Rng::of(7, 8, 788);
    let at = [0.0, 0.0, 100.0];
    for _ in 0..69 {
        bone.update(0.05, at, &mut dice);
    }
    assert!(bone.burning);
    bone.update(0.05, at, &mut dice);
    bone.update(0.05, at, &mut dice);
    assert!(!bone.burning);
    assert_eq!(BurningBone::blaze(0.29).clock, -0.2);
    assert_eq!(BurningBone::blaze(-1.0).clock, 0.0);
}

#[test]
fn a_line_of_glows_has_a_glow_a_unit_over_its_density_from_its_start() {
    let line = GlowLine {
        density: 0.5,
        half: 2.0,
        argb: 0x40FF_8844,
    };
    let points = line.points([0.0; 3], [10.0, 0.0, 0.0]);
    assert_eq!(points.len(), 5);
    assert_eq!(points[0], [0.0; 3]);
    assert_eq!(points[4], [8.0, 0.0, 0.0]);
    // A line of no length still has its one glow.
    assert_eq!(line.points([1.0; 3], [1.0; 3]), vec![[1.0; 3]]);
    assert_eq!(
        line.colour(),
        [1.0, 136.0 / 255.0, 68.0 / 255.0, 64.0 / 255.0]
    );
}

#[test]
fn a_line_of_glows_runs_over_the_bones_found() {
    assert!(glow_segments(0).is_empty());
    assert_eq!(glow_segments(1), &[(0, 0)]);
    assert_eq!(glow_segments(2), &[(0, 1)]);
    assert_eq!(glow_segments(3), &[(0, 1), (1, 2)]);
}

#[test]
fn the_staff_the_lightsabers_and_the_glittering_wings_draw_their_own() {
    assert_eq!(own_glows(SERAPHIM_STAFF, 0, None).lines.len(), 1);
    assert_eq!(own_glows(LIGHTSABER, 0, None).lines.len(), 2);
    // A type derived from the lightsaber, not one of its model alone.
    assert_eq!(own_glows(2296, LIGHTSABER, None).lines.len(), 2);
    assert_eq!(own_glows(3073, 0, None), OwnGlows::default());
    assert!(own_glows(3111, 0, Some(GLITTERING_WINGS)).glitters);
    assert!(!own_glows(4018, 0, Some(3)).glitters);
}

#[test]
fn a_glitter_is_white_of_a_half_side_of_3_to_4() {
    let mut low = crate::spawning::Script::new(vec![0]);
    let mut high = crate::spawning::Script::new(vec![32_767]);
    assert_eq!(wings_glitter(&mut low).half, 3.0);
    assert_eq!(wings_glitter(&mut high).half, 4.0);
    assert_eq!(wings_glitter(&mut low).colour(), [1.0; 4]);
    assert_eq!(BLUE_GLOW.colour()[2], 1.0);
}

#[test]
fn a_raised_creatures_ring_turns_once_and_its_lines_stand_and_fade() {
    let mut dice = Rng::of(3, 5, 924);
    let mut ring = Reanimate::new();
    for _ in 0..13 {
        ring.update(0.05, &mut dice);
    }
    // Some 0.63 s of a line every 0.004 s, none moving, on the circle of 25 or within it on the
    // chords that the frames' turns of 0.5 radians cut, each from the way's point of the last
    // emission to the point now (docs/re/effects.md, "The emission"): no nearer than 23.5.
    let count = ring.system.particles.len();
    assert!((140..=170).contains(&count), "{count}");
    assert!(ring.system.particles.iter().all(|p| {
        let r = p.place[0].hypot(p.place[1]);
        (23.5..=25.01).contains(&r) && p.place[2] == 0.0
    }));
    assert!(!ring.done());
    for _ in 0..60 {
        ring.update(0.05, &mut dice);
    }
    assert!(ring.done());
    let ramp = Reanimate::ramp();
    assert_eq!(ramp.at(255.0)[3], 0.0);
    assert_eq!(
        ramp.at(200.0),
        [100.0 / 256.0, 100.0 / 256.0, 1.0, 1.0].map(byte)
    );
}

#[test]
fn a_blast_burns_for_0_8_s_and_its_scorch_lies_15_s() {
    let mut dice = Rng::of(1, 2, 794);
    let mut mine = Explosion::new(false, &mut dice);
    assert_eq!(mine.flames(), 0);
    assert_eq!(mine.ring(), None);
    for _ in 0..16 {
        mine.update(0.05, &mut dice);
    }
    // A flame every 0.02 s over 0.8 s, none dead yet.
    let count = mine.system.particles.len();
    assert!((38..=42).contains(&count), "{count}");
    assert!(!mine.strikes());
    let mut steps = 0;
    while !mine.done() {
        mine.update(0.05, &mut dice);
        steps += 1;
    }
    // Whole until 10 s, then 5 s of fading: 14.2 s past its first 0.8.
    assert!((280..=290).contains(&steps), "{steps}");
    let trap = Explosion::new(true, &mut dice);
    assert_eq!((trap.flames(), trap.ring()), (1, Some(10.0)));
}

#[test]
fn a_mine_puffs_once_and_flashes_two_tenths_in_every_1_7_s() {
    let mut dice = Rng::of(5, 6, 1153);
    let mut mine = DwarfMine::new(&mut dice);
    mine.update(0.05, &mut dice);
    assert_eq!(mine.system.particles.len(), 20);
    let mut flashing = 0;
    for _ in 0..340 {
        mine.update(0.05, &mut dice);
        flashing += usize::from(mine.flashes());
    }
    // 17 s: ten flashes of four or five frames each.
    assert!((36..=50).contains(&flashing), "{flashing}");
    assert!(mine.system.particles.is_empty());
}

#[test]
fn a_trampling_horses_floops_stand_on_their_circle_while_it_runs() {
    let mut dice = Rng::of(8, 9, 1077);
    let mut floops = HorseFloops::new();
    for _ in 0..10 {
        floops.update(0.05, true, &mut dice);
    }
    // 400 a second over half a second, all on the whole circle.
    let count = floops.system.particles.len();
    assert!((195..=205).contains(&count), "{count}");
    assert!(
        floops
            .system
            .particles
            .iter()
            .all(|p| { (p.place[0].hypot(p.place[1]) - FLOOPS_RADIUS).abs() < 0.1 })
    );
    // The trample over, none more come, and those there die within 1.7 s.
    for _ in 0..40 {
        floops.update(0.05, false, &mut dice);
    }
    assert!(floops.system.particles.is_empty());
}

#[test]
fn the_mines_sign_stands_its_tongues_on_the_arc_of_the_mines_left() {
    let mut dice = Rng::of(8, 9, 1154);
    let mut sign = MineSign::new();
    for _ in 0..20 {
        sign.update(0.05, 0.25, &mut dice);
    }
    // 200 a second times a quarter over a second.
    let count = sign.system.particles.len();
    assert!((45..=55).contains(&count), "{count}");
    assert!(sign.system.particles.iter().all(|p| {
        let a = p.place[1].atan2(p.place[0]);
        p.place[0].hypot(p.place[1]) > 24.9
            && (-0.01..=std::f32::consts::FRAC_PI_2 + 0.01).contains(&a)
    }));
}

#[test]
fn a_flying_skull_trails_a_glow_every_twentieth_and_ends_after_its_seconds() {
    let mut dice = Rng::of(4, 4, 905);
    let mut skull = FlyingSkull::new(1.0);
    for k in 0..10 {
        let x = f32::from(u8::try_from(k).unwrap_or(0)) * 7.5;
        skull.update(0.05, [x + 7.5, 0.0, 50.0], &mut dice);
    }
    assert_eq!(skull.system.particles.len(), 10);
    assert!(skull.flies().is_some());
    for _ in 0..40 {
        skull.update(0.05, [0.0; 3], &mut dice);
    }
    assert!(skull.flies().is_none() && skull.done());
    assert_eq!(FlyingSkull::ramp().at(255.0), [0.0; 4]);
    assert!((skull_turn([1.0, 0.0]) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn a_laser_segment_holds_and_fades_by_its_variant_and_lies_along_its_axis() {
    // The hellfire's: 0.5 s, orange, 30 wide, straight.
    let mut laser = LaserSegment::new(LASER_BEAM, (0, 3));
    assert_eq!(laser.colour(), [1.0, 146.0 / 255.0, 39.0 / 255.0, 1.0]);
    let [(across, uvs), _] = laser.quads(53.0);
    assert_eq!(
        (across[0], across[2]),
        ([0.0, -15.0, 0.0], [53.0, 15.0, 0.0])
    );
    assert_eq!(uvs[0], [0.0, 1.0]);
    for _ in 0..15 {
        laser.update(1.0 / 30.0);
    }
    assert!(!laser.done());
    for _ in 0..2 {
        laser.update(1.0 / 30.0);
    }
    assert!(laser.done());
    // The drain's: half grey, 20 wide, pinned at the chain's start, a quarter of the texture.
    let drain = LaserSegment::new(DRAIN_BEAM, (0, 4));
    assert_eq!(drain.colour()[0], 127.0 / 255.0);
    let [(across, uvs), (upright, _)] = drain.quads(53.0);
    assert_eq!(
        (across[0], upright[0]),
        ([0.0, -10.0, 0.0], [0.0, 0.0, -10.0])
    );
    assert_eq!((uvs[0], uvs[2]), ([0.0, 0.25], [1.0, 0.0]));
    // Its end at the chain's next joint, swayed across by a quarter turn's sine.
    let sway = (4.0 * (1.456_34_f32 + 1.783_56).cos() + 3.0 * 2.852_61_f32.cos())
        * std::f32::consts::FRAC_PI_4.sin();
    assert!((across[1][1] - (sway - 10.0)).abs() < 1e-4);
    // The bite's holds 4.4 s.
    let mut bite = LaserSegment::new(BITE_BEAM, (1, 2));
    for _ in 0..130 {
        bite.update(1.0 / 30.0);
    }
    assert!(!bite.done());
    // A segment along y turns its x onto y, its z kept up.
    let [x, _, z] = laser_axes([0.0, 2.0, 0.0]);
    assert!((x[1] - 1.0).abs() < 1e-6 && (z[2] - 1.0).abs() < 1e-6);
    assert_eq!(LaserSegment::texture(LASER_BEAM), "LASERBEAMPART");
    assert_eq!(LaserSegment::sound(BITE_BEAM), Some(2076));
    assert_eq!(LaserSegment::second_texture(LASER_BEAM), None);
    assert!(drain.second_quads(53.0).is_none() && !LaserSegment::flows(LASER_BEAM));
}

#[test]
fn the_zhadums_beam_is_70_wide_white_and_flows_in_two_textures() {
    let mut beam = LaserSegment::new(ZHADUM_BEAM, (2, 5));
    assert_eq!(beam.colour(), [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(LaserSegment::texture(ZHADUM_BEAM), "LASERBEAMPART3");
    assert_eq!(
        LaserSegment::second_texture(ZHADUM_BEAM),
        Some("LASERBEAMPART4")
    );
    assert!(LaserSegment::flows(ZHADUM_BEAM) && LaserSegment::sound(ZHADUM_BEAM).is_none());
    let [(across, uvs), (upright, _)] = beam.quads(53.0);
    assert_eq!(
        (across[0], across[2], upright[3]),
        ([0.0, -35.0, 0.0], [53.0, 35.0, 0.0], [0.0, 0.0, 35.0])
    );
    assert_eq!((uvs[0], uvs[2]), ([0.0, 1.0], [1.0, 0.0]));
    // Half a second on: the first set's `u` fell by 0.22, the second's by 0.39.
    beam.update(0.25);
    beam.update(0.25);
    let [(_, first), _] = beam.quads(53.0);
    let Some([(_, second), _]) = beam.second_quads(53.0) else {
        panic!("the zhadum's beam has a second set");
    };
    assert!((first[0][0] + 0.22).abs() < 1e-5 && (first[1][0] - 0.78).abs() < 1e-5);
    assert!((second[0][0] + 0.39).abs() < 1e-5 && (second[2][0] - 0.61).abs() < 1e-5);
    // It holds a second and fades over two thirds of one, white times its fade.
    beam.update(0.25);
    beam.update(0.25);
    assert_eq!(beam.colour(), [1.0, 1.0, 1.0, 1.0]);
    beam.update(0.2);
    let c = (255.0_f32 * (1.0 - 1.5 * 0.2)).floor() / 255.0;
    assert!((beam.colour()[0] - c).abs() < 1e-6);
    for _ in 0..5 {
        beam.update(0.1);
    }
    assert!(beam.done());
}

#[test]
fn a_killer_plant_grows_from_its_foot_stands_and_sinks_with_its_seven_spurs() {
    let mut dice = Rng::of(5, 5, 848);
    let mut plant = KillerPlant::new(2.0, true, &mut dice);
    assert_eq!(plant.colour, PLANT_GREEN);
    assert!(plant.dots().is_empty());
    assert_eq!(plant.glow(), 0.0);
    // A third of its rise: the dots of a width above 2, its lower half.
    for _ in 0..10 {
        plant.update(1.0 / 30.0);
    }
    let low = plant.dots();
    assert_eq!(low.len(), 64);
    assert!(low.iter().all(|&([_, _, z], _)| z < 32.0));
    // Risen: the 128 dots of its vine to 63.5 high and its seven spurs' 14 each.
    for _ in 0..25 {
        plant.update(1.0 / 30.0);
    }
    let dots = plant.dots();
    assert_eq!(dots.len(), 128 + 7 * 14);
    assert_eq!(plant.glow(), 15.0);
    assert!((dots[0].1 - 3.0).abs() < 1e-6);
    assert!(dots.iter().any(|&([_, _, z], _)| z == 63.5));
    // Its two seconds, then its sink of a second.
    for _ in 0..60 {
        plant.update(1.0 / 30.0);
    }
    assert!(!plant.done());
    for _ in 0..32 {
        plant.update(1.0 / 30.0);
    }
    assert!(plant.done() && plant.dots().is_empty());
    assert_eq!(KillerPlant::new(3.0, false, &mut dice).colour, PLANT_BLUE);
}

#[test]
fn the_dark_elfs_sights_stand_fade_and_crackle() {
    let mut dice = Rng::of(4, 2, 864);
    // The viper's circle: white, added whole, turning a radian a second, its time.
    let mut circle = DarkSight::new(DarkSightKind::Circle, 1.0);
    assert!(circle.update(0.5, &mut dice));
    let flat = circle.flat().unwrap();
    assert_eq!(
        (flat.texture, flat.turn, flat.colour, flat.whole),
        (DARK_CIRCLE, 0.5, [1.0; 4], true)
    );
    assert!(circle.update(0.5, &mut dice));
    assert!(!circle.update(0.25, &mut dice));
    assert!(circle.glow(0.5).is_none());
    // A turned spell's fire symbol fades by 0.75 a second; the fear's turns four times.
    let mut symbol = DarkSight::new(DarkSightKind::Symbol(2), 0.0);
    assert!(symbol.update(0.5, &mut dice));
    let flat = symbol.flat().unwrap();
    assert_eq!(
        (flat.texture, flat.turn, flat.whole),
        ("FXGROUND_FEUER", 0.5, false)
    );
    assert_eq!(
        flat.colour,
        [1.0, 1.0, 1.0, (255.0_f32 * 0.625).floor() / 255.0]
    );
    assert!(symbol.update(0.5, &mut dice));
    assert!(!symbol.update(0.5, &mut dice));
    // The symbol of a turned spell's largest kind, the first of equal ones.
    assert_eq!(
        DarkSightKind::turned([1.0, 0.0, 0.0, 0.0]),
        DarkSightKind::Symbol(0)
    );
    assert_eq!(
        DarkSightKind::turned([1.0, 2.0, 0.0, 2.0]),
        DarkSightKind::Symbol(2)
    );
    assert_eq!(
        DarkSightKind::turned([1.0, 0.0, 3.0, 0.0]),
        DarkSightKind::Symbol(1)
    );
    assert_eq!(
        DarkSightKind::turned([0.0, 0.0, 0.0, 0.5]),
        DarkSightKind::Symbol(3)
    );
    assert_eq!(DarkSightKind::turned([0.0; 4]), DarkSightKind::Symbol(0));
    let mut fear = DarkSight::new(DarkSightKind::Fear, 0.0);
    fear.update(0.25, &mut dice);
    let flat = fear.flat().unwrap();
    assert_eq!((flat.texture, flat.turn), (DARK_FEAR, 1.0));
    assert_eq!(
        DarkSight::new(DarkSightKind::Symbol(0), 0.0)
            .flat()
            .unwrap()
            .texture,
        "FXGROUND_PHYSISCH"
    );
    assert_eq!(
        DarkSight::new(DarkSightKind::Symbol(9), 0.0)
            .flat()
            .unwrap()
            .texture,
        "FXGROUND_GIFT"
    );
    // A boon's crackle: bolts of 0.32 s while its time runs, then its last die.
    let mut crackle = DarkSight::new(DarkSightKind::Crackle { red: true }, 0.2);
    assert!(crackle.flat().is_none());
    for _ in 0..4 {
        assert!(crackle.update(0.05, &mut dice));
    }
    let count = crackle.system.particles.len();
    assert!((8..=12).contains(&count), "{count}");
    assert!(crackle.update(0.05, &mut dice));
    let mut ended = false;
    for _ in 0..10 {
        ended |= !crackle.update(0.05, &mut dice);
    }
    assert!(ended && crackle.system.particles.is_empty());
    // One whose time is over at its start makes no bolt and ends at once.
    let mut over = DarkSight::new(DarkSightKind::Crackle { red: false }, 0.0);
    assert!(!over.update(0.05, &mut dice) && over.system.particles.is_empty());
    assert_eq!(DarkSight::layers()[0].life, -800.0);
    assert_eq!(
        (
            DarkSight::block().size.value,
            DarkSight::block().size.spread
        ),
        (4.0, 3.0)
    );
    assert_eq!(DarkSight::block().angle.spread, std::f32::consts::PI);
    assert_eq!(DarkSight::block().interval, 0.02);
    assert_eq!(
        DarkSight::crackle_colour(true, 255.0),
        [1.0, 127.0 / 255.0, 127.0 / 255.0, 1.0]
    );
    assert_eq!(
        DarkSight::crackle_colour(false, 100.0),
        [100.0 / 255.0, 100.0 / 255.0, 50.0 / 255.0, 1.0]
    );
    assert_eq!(
        crackle.glow(0.5),
        Some((8.0, [1.0, 64.0 / 255.0, 64.0 / 255.0, 1.0]))
    );
    let yellow = DarkSight::new(DarkSightKind::Crackle { red: false }, 1.0);
    assert_eq!(yellow.glow(0.0), Some((7.0, [1.0, 1.0, 64.0 / 255.0, 1.0])));
}

#[test]
fn a_terror_sprinters_aura_grows_in_stands_and_shrinks_away() {
    let mut dice = crate::spawning::Script::new(vec![7; 20]);
    let mut aura = TerrorSprinter::new(false, 1.0, &mut dice);
    assert_eq!(aura.runes, vec![3; 20]);
    assert_eq!(terror_rune(5), "fx_terrorsp_rune5");
    assert_eq!(aura.circle(), (40.0, 0.0, [0.0, 0.0, 0.0, 1.0]));
    // A quarter second in: half grown, turned by −0.8.
    assert!(aura.update(0.25));
    let (half, turn, colour) = aura.circle();
    assert_eq!((half, turn), (40.0, -0.8));
    assert_eq!(colour, [60.0 / 255.0, 10.0 / 255.0, 60.0 / 255.0, 1.0]);
    assert_eq!((aura.ring().inner, aura.ring().outer), (32.0, 36.0));
    assert_eq!((aura.ring().segments, aura.ring().turn), (20, 0.0));
    // Grown past 1, then standing until its second has passed.
    assert!(aura.update(0.375));
    assert_eq!((aura.ring().inner, aura.ring().outer), (30.0, 38.0));
    assert!(aura.update(0.375));
    assert_eq!(aura.circle().2[0], 120.0 / 255.0);
    assert!(aura.update(0.125));
    assert!(aura.update(0.25));
    assert_eq!(aura.circle().2[0], (120.0_f32 * 0.5).floor() / 255.0);
    assert!(aura.update(0.25));
    assert!(!aura.update(0.125));
    assert_eq!(aura.circle().2, [0.0, 0.0, 0.0, 1.0]);
    // A sprinter's copy: smaller and dimmer.
    let mut copy = TerrorSprinter::new(true, 9.0, &mut dice);
    copy.update(0.5);
    assert_eq!(
        copy.circle(),
        (25.0, -1.6, [70.0 / 255.0, 10.0 / 255.0, 70.0 / 255.0, 1.0])
    );
    assert_eq!((copy.ring().inner, copy.ring().outer), (18.5, 23.5));
    // A fade of 1 exactly is not past it: it stands a run later, and shrinks a run later
    // still.
    let mut short = TerrorSprinter::new(true, 0.5, &mut dice);
    short.update(0.5);
    short.update(0.25);
    short.update(0.25);
    assert_eq!(short.circle().2[0], 70.0 / 255.0);
    short.update(0.25);
    assert_eq!(short.circle().2[0], 35.0 / 255.0);
}

#[test]
fn a_tentacle_stands_its_seconds_over_its_rune_rings_then_sinks_in_a_second() {
    let mut dice = Rng::of(6, 6, 1013);
    let mut tentacle = Tentacle::new(1.0, &mut dice);
    assert_eq!(tentacle.runes.len(), 50);
    assert!(tentacle.runes.iter().all(|&rune| (1..=15).contains(&rune)));
    let dots = tentacle.dots();
    assert_eq!(dots.len(), 5 * 128);
    assert!((dots[0].1 - 3.5).abs() < 1e-6);
    // Its tips 63.5 · 127/128 high, its feet within 8 of the corpse.
    assert!(
        dots.iter()
            .all(|&([x, y, z], _)| z < 63.1 && (z > 0.0 || x.abs().max(y.abs()) <= 8.0))
    );
    let rings = tentacle.rings();
    assert_eq!(rings.len(), 2);
    assert_eq!(
        (rings[0].inner, rings[1].outer, rings[1].segments),
        (25.0, 39.0, 17)
    );
    let segment = rings[0].segments()[0];
    assert_eq!(segment.0, 0);
    assert!((segment.1[0][1] - 25.0).abs() < 1e-4 && (segment.1[1][1] - 32.0).abs() < 1e-4);
    for _ in 0..45 {
        tentacle.update(1.0 / 30.0);
    }
    assert!(!tentacle.done() && tentacle.rings()[0].inner < 25.0);
    for _ in 0..30 {
        tentacle.update(1.0 / 30.0);
    }
    assert!(tentacle.done() && tentacle.dots().is_empty());
    let mut aura = TentacleAura::new(2.0, &mut dice);
    assert_eq!(
        aura.rings().iter().map(|ring| ring.segments).sum::<u16>(),
        98
    );
    for _ in 0..85 {
        aura.update(1.0 / 30.0);
    }
    assert!(!aura.done());
    for _ in 0..6 {
        aura.update(1.0 / 30.0);
    }
    assert!(aura.done());
    assert_eq!(tentacle_rune(15), "fx_tentacle_rune15");
}

#[test]
fn a_thrown_ball_trails_its_glows_tumbling_and_ends_with_its_last() {
    let mut dice = Rng::of(7, 7, 867);
    let colour = ball_colour(1052).unwrap_or_default();
    assert_eq!(colour, [32.0 / 255.0, 1.0, 32.0 / 255.0, 1.0]);
    assert_eq!(ball_colour(1048), None);
    let mut ball = TrapBall::new(colour, &mut dice);
    for k in 0..10u8 {
        let x = f32::from(k) * 5.0;
        ball.update(0.01, [x + 5.0, 0.0, 40.0], &mut dice);
    }
    // The first at once and then two a hundredth of a second, the first born 0.09 s ago and
    // still alive (7 ± 2 by 30).
    let glows = ball.system.particles.len();
    assert!((18..=19).contains(&glows), "{glows}");
    assert!(ball.turns.iter().all(|turn| (0.2..=0.4).contains(turn)));
    assert_eq!(ball.glow_colour(), colour);
    ball.end();
    for _ in 0..40 {
        ball.update(0.01, [50.0, 0.0, 40.0], &mut dice);
    }
    assert!(ball.done());
}

#[test]
fn a_demon_fire_grows_bursts_its_rays_while_it_strikes_and_shrinks() {
    let mut dice = Rng::of(8, 8, 1015);
    let mut fire = DemonFire::new((3.0, 5.0));
    for _ in 0..30 {
        fire.update(1.0 / 30.0, &mut dice);
    }
    // A second on: half grown, its rays of the last second alive, 250 a second.
    assert!((fire.growth() - 0.5).abs() < 1e-3);
    assert!((240..=251).contains(&fire.system.particles.len()));
    let [(inner, _), (outer, _)] = fire.spheres();
    assert!(inner < outer && inner > 0.1);
    // Its ball 45 over its point, wobbling by `3 sin(1.17 t)`.
    let [x, y, z] = fire.centre();
    assert!(x == 0.0 && y == 0.0 && (z - 47.762).abs() < 1e-3, "{z}");
    for _ in 0..90 {
        fire.update(1.0 / 30.0, &mut dice);
    }
    assert!((fire.centre()[2] - 42.002).abs() < 1e-3);
    // Past its strikes: shrinking, no more rays made.
    assert!((fire.growth() - 0.5).abs() < 1e-2);
    assert!(fire.system.particles.len() < 240 && !fire.done());
    for _ in 0..31 {
        fire.update(1.0 / 30.0, &mut dice);
    }
    assert!(fire.done());
    assert_eq!((lava_frame(0.5, 70.0), lava_frame(0.71, 70.0)), (35, 0));
    assert_eq!(lava_frame_name(7), "A_LAVA07");
}

#[test]
fn a_hell_disk_trails_its_glows_and_ends_with_its_last() {
    let mut dice = Rng::of(9, 9, 1005);
    let mut disk = HellDisk::new();
    for k in 0..20u8 {
        let x = f32::from(k) * 4.0;
        disk.update(0.015, [x + 4.0, 0.0, 60.0], &mut dice);
    }
    // One every 0.015 s.
    assert!((19..=20).contains(&disk.system.particles.len()));
    assert!((disk.glow() - (40.0 + 10.0 * 0.3_f32.sin())).abs() < 1e-3);
    // At 0.3 s: the frame 30, the copy's 80 less 49.5.
    let [own, copy] = disk.frames();
    assert!((29..=30).contains(&own) && copy == 30);
    disk.end();
    for _ in 0..90 {
        disk.update(0.015, [80.0, 0.0, 60.0], &mut dice);
    }
    assert!(disk.done());
    assert_eq!(HellDisk::ramp().at(255.0)[3], 0.0);
}

#[test]
fn a_pentagram_draws_itself_bursts_into_fire_and_ends() {
    let mut dice = Rng::of(10, 10, 782);
    let mut pentagram = PentagramKiller::new(30.0);
    for _ in 0..30 {
        pentagram.update(1.0 / 30.0, false, &mut dice);
    }
    // Half drawn: 80 of the ring's and 40 of each side's.
    assert_eq!(pentagram.sparks(&mut dice).len(), 80 + 5 * 40);
    for _ in 0..31 {
        pentagram.update(1.0 / 30.0, false, &mut dice);
    }
    // Armed: the ring's 160, the comets' 80 and the star's 400.
    assert_eq!(pentagram.sparks(&mut dice).len(), 160 + 80 + 400);
    assert!(
        pentagram
            .sparks(&mut dice)
            .iter()
            .all(|&[x, y, _]| (x * x + y * y).sqrt() <= 40.001)
    );
    pentagram.update(1.0 / 30.0, true, &mut dice);
    for _ in 0..15 {
        pentagram.update(1.0 / 30.0, true, &mut dice);
    }
    assert!(!pentagram.system.particles.is_empty());
    assert!(
        pentagram
            .system
            .particles
            .iter()
            .all(|p| p.velocity[2] >= 200.0)
    );
    for _ in 0..60 {
        pentagram.update(1.0 / 30.0, true, &mut dice);
    }
    assert!(pentagram.done() && pentagram.sparks(&mut dice).is_empty());
    // Unburst, it fades out over 2 s past its seconds.
    let mut expired = PentagramKiller::new(3.0);
    for _ in 0..90 {
        expired.update(1.0 / 30.0, false, &mut dice);
    }
    for _ in 0..58 {
        expired.update(1.0 / 30.0, true, &mut dice);
    }
    assert!(!expired.done());
    for _ in 0..5 {
        expired.update(1.0 / 30.0, true, &mut dice);
    }
    assert!(expired.done());
}

#[test]
fn a_confusions_helix_climbs_fading_in_and_out_and_its_spinner_rises() {
    let mut dice = Rng::of(11, 11, 871);
    let mut confusion = ConfusionCircle::new(&mut dice);
    for _ in 0..100 {
        confusion.update(1.0 / 30.0, &mut dice);
    }
    // A phase of 0.5: fully shown, its helix from 25 to 49.5 high.
    assert!(confusion.alpha() > 0.99);
    let [flat, upright] = confusion.helix();
    assert_eq!((flat.len(), upright.len()), (50, 50));
    assert!((flat[0][0][2] - 25.0).abs() < 0.1 && (flat[49][0][2] - 49.5).abs() < 0.1);
    assert!((upright[0][0][2] - upright[0][1][2] - 4.0).abs() < 1e-4);
    let (big, small, rise) = confusion.circles();
    assert!((small + 5.0 * big).abs() < 1e-4 && rise > 1.0);
    let mut poison = GroundPoison::new();
    for _ in 0..30 {
        poison.update(1.0 / 30.0, &mut dice);
    }
    // 25 a second, rising.
    assert!((24..=26).contains(&poison.system.particles.len()));
    assert!(
        poison
            .system
            .particles
            .iter()
            .all(|p| p.frame < 4 && p.place[2] >= 0.0)
    );
    assert_eq!(
        GroundPoison::ramp().at(255.0),
        [0.5, 1.0, 0.5, 1.0].map(byte)
    );
}
