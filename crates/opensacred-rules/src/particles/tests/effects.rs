//! Tests of combat, impact, and environmental particle systems.

use super::*;

#[test]
fn a_homing_fire_trails_its_flames_and_bursts_into_a_ball() {
    let mut dice = Rng::of(13, 13, 910);
    let mut fire = HomingFlames::new(HomingKind::Demon);
    for k in 0..30u8 {
        let x = f32::from(k) * 4.0;
        fire.update(1.0 / 60.0, [x + 4.0, 0.0, 60.0], &mut dice);
    }
    // Half a second at one every 0.006 s, each living 0.85 s.
    assert!((80..=84).contains(&fire.system.particles.len()));
    assert!(fire.system.particles.iter().all(|p| p.place[2] >= 40.0));
    fire.burst([120.0, 0.0, 60.0], &mut dice);
    assert_eq!(fire.system.particles.len(), 300);
    for _ in 0..80 {
        fire.update(1.0 / 60.0, [120.0, 0.0, 60.0], &mut dice);
    }
    assert!(fire.done());
    let mut guard = HomingFlames::new(HomingKind::Guard);
    guard.update(0.1, [0.0; 3], &mut dice);
    assert!(guard.system.particles.iter().all(|p| p.size < 8.0));
    assert_eq!(HomingFlames::ramp().at(250.0)[3], byte(0.352));
    // The renderer's wind carries its rising flames against it, before its burst and after.
    let mean_x = |wind: [f32; 3], burst: bool| {
        let mut dice = Rng::of(5, 5, 910);
        let mut fire = HomingFlames::new(HomingKind::Demon);
        // Burst, the wind blows after the burst alone, on its layer of then.
        fire.wind = if burst { [0.0; 3] } else { wind };
        for _ in 0..30 {
            fire.update(1.0 / 60.0, [0.0; 3], &mut dice);
        }
        if burst {
            fire.wind = wind;
            fire.burst([0.0; 3], &mut Ends(false));
            fire.system.particles.retain(|p| p.buoyancy < 0.0);
            for _ in 0..10 {
                fire.update(1.0 / 60.0, [0.0; 3], &mut dice);
            }
        }
        let flames = &fire.system.particles;
        flames.iter().map(|p| p.place[0]).sum::<f32>()
            / f32::from(u16::try_from(flames.len()).unwrap_or(1))
    };
    for burst in [false, true] {
        assert!(
            mean_x([1.2, 0.0, 0.0], burst) < mean_x([0.0; 3], burst) - 0.5,
            "{burst}"
        );
    }
}

#[test]
fn a_whirlwind_leaves_its_dust_and_a_fire_bolt_carries_its_smoke() {
    let mut dice = Rng::of(14, 14, 831);
    let ground = [120.0 / 255.0, 100.0 / 255.0, 60.0 / 255.0];
    let mut dust = BoltTrail::new(TrailKind::Windstrike).with_ground(ground);
    for k in 0..30u8 {
        let x = f32::from(k) * 3.3;
        dust.update(1.0 / 60.0, [x + 3.3, 0.0, 0.0], &mut dice);
    }
    // Half a second at a hundred a second, each living 0.64 s and rising to at most
    // 400² / 1400.
    assert!((48..=51).contains(&dust.system.particles.len()));
    assert!(
        dust.system
            .particles
            .iter()
            .all(|p| p.place[2] >= 0.0 && p.place[2] < 115.0)
    );
    // Each puff its own colour about the ground's by 16 in each byte, not all one (#3155).
    let bytes: Vec<[f32; 3]> = dust
        .system
        .particles
        .iter()
        .map(|p| p.colour.map(|c| (c * 255.0).round()))
        .collect();
    assert!(bytes.iter().all(|&[r, g, b]| {
        (104.0..=136.0).contains(&r) && (84.0..=116.0).contains(&g) && (44.0..=76.0).contains(&b)
    }));
    assert!(bytes.iter().any(|&[r, ..]| r < 112.0) && bytes.iter().any(|&[r, ..]| r > 128.0));
    dust.end(true, false, &mut dice);
    assert!(dust.done());
    let mut smoke = BoltTrail::new(TrailKind::Shaddar);
    for _ in 0..30 {
        smoke.update(1.0 / 60.0, [5.0, 0.0, 0.0], &mut dice);
    }
    // Twenty a second about its origin.
    assert!((9..=11).contains(&smoke.system.particles.len()));
    assert!(
        smoke
            .system
            .particles
            .iter()
            .all(|p| p.place.iter().all(|v| v.abs() < 20.0))
    );
    // Past its 2 s it makes no more.
    let puffs = smoke.system.particles.len();
    let mut timed = smoke.clone();
    timed.end(false, true, &mut dice);
    assert_eq!(timed.system.particles.len(), puffs);
    // At its hit it bursts one more, of the size 10, within 15 of its place.
    smoke.end(false, false, &mut dice);
    assert_eq!(smoke.system.particles.len(), puffs + 1);
    let last = smoke.system.particles.last().copied();
    assert!(last.is_some_and(|p| {
        p.size == 10.0
            && p.life == 255.0
            && p.place.iter().all(|v| v.abs() <= 15.0)
            && p.velocity.iter().all(|v| v.abs() <= 20.0)
    }));
    // Ended once, it bursts no more.
    smoke.end(false, false, &mut dice);
    assert_eq!(smoke.system.particles.len(), puffs + 1);
    assert!(!smoke.done());
    for _ in 0..40 {
        smoke.update(1.0 / 60.0, [0.0; 3], &mut dice);
    }
    assert!(smoke.done());
    assert_eq!(BoltTrail::ramp().at(255.0)[3], byte(0.781));
    // Each last puff turned, placed and flying off at random.
    let lasts: Vec<_> = (0..20)
        .filter_map(|_| {
            let mut smoke = BoltTrail::new(TrailKind::Shaddar);
            smoke.end(false, false, &mut dice);
            smoke.system.particles.first().copied()
        })
        .collect();
    assert_eq!(lasts.len(), 20);
    assert!(lasts.iter().any(|p| p.angle.abs() > 0.5));
    assert!(lasts.iter().any(|p| p.place.iter().any(|v| v.abs() > 3.0)));
    assert!(
        lasts
            .iter()
            .any(|p| p.velocity.iter().any(|v| v.abs() > 3.0))
    );
    // The whirlwind's dust bursts none.
    let mut dust = BoltTrail::new(TrailKind::Windstrike);
    dust.end(false, false, &mut dice);
    assert!(dust.system.particles.is_empty());
}

#[test]
fn a_whirlwinds_dust_stops_at_its_courses_time_and_its_last_puff_lives_its_seconds() {
    // docs/re/effects.md, "The whirlwind and the fire bolt": past its 2 s its run stops its
    // puffs, and its bolt flies on until the last of them dies.
    let mut dice = Rng::of(14, 14, 832);
    let (_, puffs_for, _) = crate::spells::WHIRLWIND_COURSE;
    let mut dust = BoltTrail::new(TrailKind::Windstrike);
    let dt = 0.01;
    let mut clock = 0.0;
    let mut x = 0.0;
    while clock < puffs_for - dt / 2.0 {
        x += 2.0;
        dust.update(dt, [x, 0.0, 0.0], &mut dice);
        clock += dt;
    }
    let mut count = dust.system.particles.len();
    assert!(count > 50, "{count}");
    let mut last_alive = clock;
    while !dust.system.particles.is_empty() && clock < puffs_for + 2.0 {
        x += 2.0;
        dust.update(dt, [x, 0.0, 0.0], &mut dice);
        clock += dt;
        let now = dust.system.particles.len();
        assert!(now <= count, "a puff made past its time at {clock}");
        count = now;
        if now > 0 {
            last_alive = clock;
        }
    }
    assert!(
        (last_alive - puffs_for - WINDSTRIKE_LIVES).abs() < 0.03,
        "{last_alive}"
    );
    assert!((WINDSTRIKE_LIVES - 0.6375).abs() < 1e-6);
}

#[test]
fn the_emperors_last_ray_lives_its_seconds_past_its_time() {
    // docs/re/effects.md, "The emperor (1159)": its rays for 1.14 s, each living 0.21 s.
    let mut dice = Rng::of(11, 5, 10);
    let mut emperor = Emperor::new();
    let dt = 0.005;
    let mut clock = 0.0;
    let mut last_alive = 0.0;
    while !emperor.done() && clock < 3.0 {
        emperor.update(dt, &mut dice);
        clock += dt;
        if !emperor.system.particles.is_empty() {
            last_alive = clock;
        }
    }
    let (_, _, life) = crate::arts::EMPEROR_COURSE;
    assert!(
        (last_alive - life - EMPEROR_RAYS_LIVE).abs() < 0.02,
        "{last_alive}"
    );
    assert!((EMPEROR_RAYS_LIVE - 0.2125).abs() < 1e-6);
}

#[test]
fn the_splinters_trail_rings_and_burst_into_sparks() {
    let mut dice = Rng::of(14, 14, 839);
    let mut ice = IceSplinters::new([0.0, 0.0, 60.0], true, &mut dice);
    assert!(ice.offsets.iter().flatten().all(|v| v.abs() <= 20.0));
    // A ring's place every 0.1 s: four places after 0.3 s and more.
    for k in 0..30u8 {
        ice.update(0.0125, [f32::from(k) * 2.0, 0.0, 60.0], 0.0);
    }
    assert_eq!(ice.history.iter().flatten().count(), 4);
    let rings = ice.rings();
    assert_eq!(rings.len(), 20);
    assert!(
        rings
            .iter()
            .all(|&(_, half, _)| (2.0..=10.0).contains(&half))
    );
    ice.burst([60.0, 0.0, 60.0], [1.0, 0.0, 0.0], &mut dice);
    assert!(ice.rings().is_empty() && !ice.flying());
    assert_eq!(ice.system.particles.len(), 200);
    // They fall and bounce off the ground and live 1.7 s.
    for _ in 0..100 {
        ice.update(0.0125, [60.0, 0.0, 60.0], 0.0);
    }
    assert!(ice.system.particles.iter().all(|p| p.place[2] > -20.0));
    for _ in 0..80 {
        ice.update(0.0125, [60.0, 0.0, 60.0], 0.0);
    }
    assert!(ice.done());
    assert_eq!(
        ice.ramp().at(255.0),
        [127.0 / 255.0, 127.0 / 255.0, 1.0, 0.0]
    );
    let grey = IceSplinters::new([0.0; 3], false, &mut dice)
        .ramp()
        .at(255.0);
    assert_eq!(grey, [63.0 / 255.0, 63.0 / 255.0, 63.0 / 255.0, 0.0]);
}

#[test]
fn a_bubbles_share_grows_and_shrinks_as_its_run_has_it_and_a_stopped_one_stands_it_out() {
    // docs/re/effects.md, "The bubble": it grows by 3 a second to its size, shrinks by 2 a second
    // from half a second before its seconds' end, and a cell that stops it shrinks it there.
    let seconds = 7.35;
    for (clock, share) in [
        (0.0, 0.0),
        (0.1, 0.3),
        (0.5, 1.0),
        (6.85, 1.0),
        (7.1, 0.5),
        (7.35, 0.0),
        (8.0, 0.0),
    ] {
        assert!(
            (bubble_share(clock, seconds) - share).abs() < 1e-4,
            "{clock}: {}",
            bubble_share(clock, seconds)
        );
    }
    // Its share as its run steps it, and the time a stop then stands.
    let mut bubble = BubbleTrap::new(seconds);
    for _ in 0..710 {
        bubble.update(0.01);
    }
    assert!((bubble.scale - bubble_share(bubble.clock, seconds)).abs() < 0.03);
    assert!((bubble_shrinks_for(3.0, seconds) - 0.5).abs() < 1e-6);
    assert!((bubble_shrinks_for(0.1, seconds) - 0.15).abs() < 1e-5);
    assert!((bubble_shrinks_for(7.1, seconds) - 0.25).abs() < 1e-5);
}

#[test]
fn a_bubble_grows_flies_and_shrinks_or_bursts() {
    let mut bubble = BubbleTrap::new(7.35);
    bubble.update(0.2);
    assert!((bubble.scale - 0.6).abs() < 1e-5 && bubble.drawn());
    bubble.update(0.2);
    assert_eq!(bubble.scale, 1.0);
    // Half a second before its end it shrinks, gone at its end.
    for _ in 0..66 {
        bubble.update(0.1);
    }
    assert!(bubble.scale < 1.0 && bubble.scale > 0.0);
    for _ in 0..6 {
        bubble.update(0.1);
    }
    assert!(bubble.done() && !bubble.drawn());
    // It shrinks only once its clock is past half a second before its end, not at it.
    let mut edge = BubbleTrap::new(1.25);
    for _ in 0..3 {
        edge.update(0.25);
    }
    edge.update(0.25);
    assert_eq!(edge.scale, 1.0);
    edge.update(0.25);
    assert_eq!(edge.scale, 0.5);
    // A cell stops it: it shrinks where it is.
    let mut stopped = BubbleTrap::new(7.35);
    stopped.update(0.5);
    stopped.stop();
    stopped.update(0.3);
    assert!((stopped.scale - 0.4).abs() < 1e-5 && !stopped.done());
    // An arrow bursts it into 75 green glows living 1.7 s.
    let mut dice = Rng::of(14, 14, 847);
    let mut popped = BubbleTrap::new(7.35);
    popped.update(1.0);
    // It lights the world by 100 while it flies, by 150 once burst.
    assert_eq!(popped.light(), 100.0);
    popped.burst([0.0, 0.0, 60.0], &mut dice);
    assert!(!popped.drawn() && popped.system.particles.len() == 75);
    assert_eq!(popped.light(), 150.0);
    assert!(popped.is_burst() && !stopped.is_burst());
    let mut last_alive = 0.0;
    let mut clock = 0.0;
    while !popped.done() && clock < 3.0 {
        popped.update(0.01);
        clock += 0.01;
        if !popped.system.particles.is_empty() {
            last_alive = clock;
        }
    }
    assert!(popped.done());
    assert!(
        (last_alive - BUBBLE_GLOWS_LIVE).abs() < 0.02,
        "{last_alive}"
    );
    assert!((BUBBLE_GLOWS_LIVE - 1.7).abs() < 1e-6);
    assert_eq!(
        BubbleTrap::ramp().at(255.0),
        [127.0 / 255.0, 1.0, 127.0 / 255.0, 0.0]
    );
    let mut ring = SonarRing::default();
    assert_eq!(ring.radii(), (10.0, 40.0));
    assert_eq!(ring.colour(), [128.0 / 255.0, 1.0, 128.0 / 255.0, 1.0]);
    ring.update(0.25);
    assert_eq!(ring.radii(), (72.5, 102.5));
    assert_eq!(
        ring.colour(),
        [64.0 / 255.0, 127.0 / 255.0, 64.0 / 255.0, 1.0]
    );
    ring.update(0.3);
    assert!(ring.done());
}

#[test]
fn a_soulcatcher_twirls_over_its_bone_and_swells_at_a_soul() {
    let mut dice = Rng::of(14, 14, 869);
    let mut catcher = Soulcatcher::default();
    for _ in 0..60 {
        catcher.update(1.0 / 60.0, [0.0, 0.0, 100.0], &mut dice);
    }
    // Fifty a second, four in five gold living 0.51 s, one in five black living 1.02 s.
    let n = catcher.system.particles.len();
    assert!((25..=40).contains(&n), "{n}");
    assert!(
        catcher
            .system
            .particles
            .iter()
            .all(|p| (p.place[2] - 140.0).abs() <= 1.0 && (12.0..=28.0).contains(&p.size))
    );
    assert_eq!(catcher.glow(), None);
    catcher.absorb();
    assert_eq!(catcher.glow(), Some(40.0));
    catcher.update(0.5, [0.0, 0.0, 100.0], &mut dice);
    assert_eq!(catcher.pulse, 13.5);
    let [gold, black] = Soulcatcher::ramps();
    assert_eq!(gold.at(127.0)[3], byte(0.25));
    assert_eq!(black.at(127.0)[3], byte(0.996));
}

#[test]
fn a_souls_sparks_stream_to_its_place_and_fade_where_it_arrives() {
    let points = (0..600u16).map(|k| [f32::from(k % 10), f32::from(k / 10), 0.0]);
    let mut soul = SoulSparks::new(points);
    assert_eq!(soul.system.particles.len(), SOUL_SPARKS);
    let centre = [200.0, 0.0, 90.0];
    let far = |soul: &SoulSparks| {
        soul.system
            .particles
            .iter()
            .map(|p| {
                let d: [f32; 3] = std::array::from_fn(|k| p.place[k] - centre[k]);
                d.iter().map(|v| v * v).sum::<f32>().sqrt()
            })
            .fold(0.0, f32::max)
    };
    let before = far(&soul);
    for _ in 0..60 {
        soul.update(1.0 / 60.0, centre);
    }
    // Drawn toward its place, the size shrunk by about 1.75.
    assert!(far(&soul) < before);
    let size = soul.system.particles[0].size;
    assert!((size - (5.0 - 2.0 + 0.25)).abs() < 0.05, "{size}");
    soul.arrive();
    assert!(soul.system.particles.iter().all(|p| p.velocity == [0.0; 3]));
    for _ in 0..62 {
        soul.update(1.0 / 60.0, centre);
    }
    assert!(soul.done());
}

#[test]
fn a_vanishing_bodys_sparks_rise_and_are_gone_in_two_and_a_half_seconds() {
    let points = (0..10u16).map(|k| [f32::from(k), 0.0, 0.0]);
    let mut soul = SoulSparks::rising(points);
    let centre = [500.0, 0.0, 0.0];
    for _ in 0..60 {
        soul.update(1.0 / 60.0, centre);
    }
    // No pull: each rises straight up, its size 5 shrunk by 2 and its life 255 by 100.
    let spark = &soul.system.particles[3];
    assert!((spark.place[0] - 3.0).abs() < 1e-4 && spark.place[1] == 0.0);
    assert!(spark.place[2] > 20.0, "{:?}", spark.place);
    assert!((spark.size - 3.0).abs() < 0.01, "{}", spark.size);
    assert!((spark.life - 155.0).abs() < 0.1, "{}", spark.life);
    for _ in 0..84 {
        soul.update(1.0 / 60.0, centre);
    }
    assert!(!soul.done());
    for _ in 0..12 {
        soul.update(1.0 / 60.0, centre);
    }
    assert!(soul.done());
}

#[test]
fn a_layers_pull_turns_its_particles_toward_the_place() {
    let mut system = System::new(1);
    system.particles.push(Particle {
        place: [10.0, 0.0, 0.0],
        velocity: [0.0; 3],
        buoyancy: 0.0,
        size: 1.0,
        life: 255.0,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [1.0; 3],
    });
    let layers = [Layer {
        pull: 50.0,
        ..Layer::default()
    }];
    system.update_toward(0.1, &layers, [0.0; 3]);
    assert_eq!(system.particles[0].velocity, [-5.0, 0.0, 0.0]);
}

#[test]
fn four_systems_take_the_notes_figures() {
    // The rising ring added whole, the flags 0x19.
    assert_eq!(rise_ring().blend, Blend::Whole);
    // The dwarves' magic every 0.2 s whatever the detail.
    assert_eq!(DwarfMagic::new(1).system.factor(), 1.0);
    // The hand of god's own factors, and the spikes by the detail.
    assert_eq!([0, 1, 2].map(hand_of_god_factor), [1.1, 0.75, 1.0]);
    assert_eq!([0, 1, 2].map(spikes_at), [3, 6, 10]);
}

#[test]
fn the_spikes_rise_with_the_wave_stand_and_sink() {
    let mut dice = Rng::of(14, 14, 1163);
    let mut spikes = Spikes::new(SpikesKind::Demon, [320.0, 0.0, 0.0], &mut dice);
    assert_eq!(spikes.spikes.len(), 10);
    assert!(spikes.spikes.iter().all(|spike| {
        (0.65..=1.2).contains(&spike.size)
            && spike.offset[..2].iter().all(|v| v.abs() <= 70.0)
            && spike.model < 5
            && !spike.shown()
    }));
    // The wave comes to them at 350 a second, 250 to 390 away, within 1.12 s.
    for _ in 0..72 {
        spikes.update(1.0 / 60.0);
    }
    assert!(
        spikes
            .spikes
            .iter()
            .all(|spike| spike.shown() && spike.growth > 0.0)
    );
    let tall = spikes.spikes[0];
    assert_eq!(tall.scale()[0], 0.5 * tall.scale()[2]);
    // Up in 0.5 s, standing 0.75 s and down in 0.5 s, all gone by 2.9 s.
    for _ in 0..110 {
        spikes.update(1.0 / 60.0);
    }
    assert!(spikes.done());
    let prince = Spikes::new(SpikesKind::Prince, [0.0; 3], &mut dice);
    assert!(
        prince
            .spikes
            .iter()
            .all(|spike| (0.45..=0.7).contains(&spike.size))
    );
    assert_eq!(
        SpikesKind::prince_glow(185),
        [32.0 / 255.0, 1.0, 32.0 / 255.0, 1.0]
    );
    assert_eq!(SpikesKind::prince_glow(252), [1.0; 4]);
}

#[test]
fn a_stargate_grows_ripples_and_changes_its_picture() {
    let mut dice = Rng::of(14, 14, 802);
    let mut gate = Stargate::new(&mut dice);
    assert!(gate.pictures.iter().all(|&p| p < 16));
    assert_eq!(gate.scale(), 0.0);
    // The capsule: the middle rows fade over their outer five columns, the first row clear.
    assert_eq!(
        (0..10).map(|i| Stargate::mask(i, 17)).collect::<Vec<_>>(),
        [1, 4, 8, 11, 14, 15, 15, 15, 15, 15]
    );
    assert!((0..20).all(|i| Stargate::mask(i, 0) == 0));
    // Its round ends: 5 rows beyond either end of its spine, by the distance from that end.
    let round = [
        0, 0, 3, 5, 8, 10, 12, 14, 15, 15, 15, 15, 14, 12, 10, 8, 5, 3, 0, 0,
    ];
    assert_eq!(
        (0..20).map(|i| Stargate::mask(i, 5)).collect::<Vec<_>>(),
        round
    );
    assert_eq!(
        (0..20).map(|i| Stargate::mask(i, 29)).collect::<Vec<_>>(),
        round
    );
    assert_eq!(Stargate::triangles().len(), 3762);
    let window = gate.window();
    assert_eq!(window.len(), 680);
    // A flat place shades it at 213 of 255; the shown picture whole at its middle.
    let middle = window[usize::from(17 * STARGATE_COLUMNS + 9)];
    assert!(middle.colours[0][3] > 0.99 && middle.colours[1][3] == 0.0);
    let first = gate.pictures[1];
    for _ in 0..70 {
        gate.update(0.05, &mut dice);
    }
    // Grown by 2 s; at 3.5 s the next picture half in.
    assert_eq!(gate.scale(), 1.0);
    assert_eq!(gate.levels, [15, 7]);
    for _ in 0..32 {
        gate.update(0.05, &mut dice);
    }
    // Past 5 s the next is shown.
    assert_eq!(gate.pictures[0], first);
    assert_eq!(gate.levels, [15, 0]);
    // Its whirls as see-through as the original's colours' alpha bytes.
    assert_eq!(
        STARGATE_WHIRL_ALPHAS.map(|a| (a * 255.0).round()),
        [0x8F_u8, 0xAF].map(f32::from)
    );
    let corners = gate.whirl(0);
    assert!(
        corners
            .iter()
            .all(|c| { ((c[0] / 125.0).powi(2) + (c[2] / 220.0).powi(2) - 1.0).abs() < 1e-4 })
    );
    // Its ripples run out by 5 a second: a corner's height `5·cos(2r − t)` at the phase 0.5.
    let mut rippled = Stargate::new(&mut dice);
    rippled.update(0.1, &mut dice);
    // Grown by a half a second, a twentieth so far.
    let grown = (0.05 * std::f32::consts::FRAC_PI_2).sin();
    assert!(
        (rippled.scale() - grown).abs() < 1e-6,
        "{}",
        rippled.scale()
    );
    let r = 9.5_f32.hypot(17.0);
    let corner = rippled.window()[0].place;
    assert!(
        (corner[1] - 5.0 * (2.0 * r - 0.5).cos()).abs() < 1e-4,
        "{corner:?}"
    );
    assert_eq!([corner[0], corner[2]], [-60.0, -102.0]);
    let window = rippled.window();
    let last = window[window.len() - 1].place;
    let r = 9.5_f32.hypot(16.0);
    assert!(
        (last[1] - 5.0 * (2.0 * r - 0.5).cos()).abs() < 1e-4,
        "{last:?}"
    );
    assert_eq!([last[0], last[2]], [54.0, 96.0]);
    // Its texture over 33 steps either way, its rows from the texture's top.
    assert_eq!(window[window.len() - 1].uv, [19.0 / 33.0, 0.0]);
    assert_eq!(
        window[usize::from(17 * STARGATE_COLUMNS + 9)].uv,
        [9.0 / 33.0, 1.0 - 17.0 / 33.0]
    );
    // Half a step from the ripples' centre, where the phase stands, the window lies flat and its
    // shading is the light's height over it: 213 of 255.
    let flat = window[usize::from(17 * STARGATE_COLUMNS + 9)].colours[0];
    assert_eq!(flat[..3], [213.0 / 255.0; 3]);
    // Its alpha the shown picture's level times its fade, whole at the middle; 14 of 15 fades
    // four columns in.
    assert_eq!(flat[3], 1.0);
    let edge = window[usize::from(17 * STARGATE_COLUMNS + 4)].colours[0][3];
    assert_eq!(edge, 238.0 / 255.0);
    // Its next picture fades in only past 3 s of its clock, the shown out past 4, and the next is
    // shown past 5, its clock begun anew.
    let mut waiting = Stargate::new(&mut dice);
    let states: Vec<(f32, u8, [u8; 2])> = (0..11)
        .map(|_| {
            waiting.update(0.5, &mut dice);
            (waiting.clock, waiting.state, waiting.levels)
        })
        .collect();
    let clocks = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 0.0];
    let staged = [0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 0];
    let mut levels = [[15, 0]; 11];
    levels[7..10].copy_from_slice(&[[15, 15], [15, 15], [0, 15]]);
    let expected: Vec<(f32, u8, [u8; 2])> =
        (0..11).map(|k| (clocks[k], staged[k], levels[k])).collect();
    assert_eq!(states, expected);
    // Its whirls turn slowly while it is small, at its growth of a tenth too.
    let mut whirled = Stargate::new(&mut dice);
    whirled.update(0.2, &mut dice);
    let quarter = std::f32::consts::FRAC_PI_4;
    let turned = [0.3, 0.4].map(|rate: f32| quarter + rate * 0.1 * 0.2);
    assert!(
        (0..2).all(|k| (whirled.turns[k] - turned[k]).abs() < 1e-6),
        "{:?}",
        whirled.turns
    );
    // Past it, by their rates over its growth: at 0.2, five times their rates.
    let before = whirled.turns;
    whirled.update(0.2, &mut dice);
    let turned = [0.3, 0.4].map(|rate: f32| rate * 5.0 * 0.2);
    assert!((0..2).all(|k| (whirled.turns[k] - before[k] - turned[k]).abs() < 1e-5));
    // A frame longer than a second runs nothing; one of a second runs.
    let mut stalled = Stargate::new(&mut dice);
    stalled.update(1.5, &mut dice);
    assert_eq!(stalled.scale(), 0.0);
    stalled.update(1.0, &mut dice);
    assert!(stalled.scale() > 0.0);
    // Its pictures rolled among all its slots.
    let rolled: std::collections::BTreeSet<usize> = (0..200)
        .flat_map(|_| Stargate::new(&mut dice).pictures)
        .collect();
    assert_eq!(rolled, (0..STARGATE_SLOTS).collect());
    // Its window's light a unit way, (2, −2, 1)/3.
    let [x, y, z] = STARGATE_SHADE;
    assert!((x * x + y * y + z * z - 1.0).abs() < 1e-6);
    assert!((x + y).abs() < 1e-6 && (x - 2.0 * z).abs() < 1e-6 && z > 0.0);
}

#[test]
fn a_grown_stargates_whirls_turn_at_their_rates_from_a_quarter() {
    // Its whirls start at π/4 and, grown whole, turn by 0.3 and 0.4 a second, the blended one
    // and the added one (docs/re/effects.md, "The stargates").
    let mut dice = Rng::of(14, 14, 802);
    let mut gate = Stargate::new(&mut dice);
    assert_eq!(gate.turns, [std::f32::consts::FRAC_PI_4; 2]);
    // Grown whole by 2 s.
    for _ in 0..21 {
        gate.update(0.1, &mut dice);
    }
    assert_eq!(gate.scale(), 1.0);
    let before = gate.turns;
    gate.update(0.5, &mut dice);
    let turned = [0, 1].map(|k| gate.turns[k] - before[k]);
    assert!(
        (turned[0] - 0.15).abs() < 1e-5 && (turned[1] - 0.2).abs() < 1e-5,
        "{turned:?}"
    );
}

#[test]
fn the_dwarves_magic_twinkles_and_rises() {
    let mut dice = Rng::of(14, 14, 832);
    let mut yellow = DwarfMagic::new(1);
    for _ in 0..300 {
        yellow.update(1.0 / 60.0, &mut dice);
    }
    // Five a second, each living 1.46 s: about seven at once, 100 over its place and above.
    let n = yellow.system.particles.len();
    assert!((6..=8).contains(&n), "{n}");
    assert!(
        yellow
            .system
            .particles
            .iter()
            .all(|p| p.place[2] >= 95.0 && p.place[2] < 145.0)
    );
    assert_eq!(yellow.ramp().at(127.0), [1.0, 1.0, 0.6, 1.0].map(byte));
    let blue = DwarfMagic::new(2);
    assert_eq!(blue.ramp().at(127.0), [0.7, 0.7, 1.0, 1.0].map(byte));
    assert_eq!((dwarf_magic_light(1), dwarf_magic_light(2)), (350.0, 400.0));
}

#[test]
fn the_daemons_form_whirls_its_comets_and_grows_its_crest() {
    let mut look = DemonForm::new(DemonForm::variant_of(1098), 45.0);
    assert_eq!(look.colour(), [1.0, 170.0 / 255.0, 101.0 / 255.0, 1.0]);
    // At first the crest has no size; grown in 2 s.
    assert_eq!(look.square(3).0, 0.0);
    for _ in 0..40 {
        look.update(0.05);
    }
    let (half, turn, colour) = look.square(3);
    assert!((13.0..=26.0).contains(&half) && turn == 0.0);
    assert!(colour[0] >= 0.2 && colour[0] <= 0.8);
    // A square's half side `13·g·(1.5 + 0.5·sin(t + 0.8k))`, its share of the light's colour
    // `0.2 + 0.3·(1 + sin(2.4t + 1.5k))`, its turn its place from the fan's middle over 17.
    let t = look.clock;
    let (half, turn, colour) = look.square(5);
    let pulse = 1.5 + 0.5 * (t + 0.8 * 5.0).sin();
    assert!((half - 13.0 * pulse).abs() < 1e-3, "{half}");
    let share = 0.2 + 0.3 * (1.0 + (2.4 * t + 1.5 * 5.0).sin());
    assert!((colour[0] - share).abs() < 1e-5 && (colour[1] - 0.7 * share).abs() < 1e-5);
    assert!((turn - 2.0 / 17.0).abs() < 1e-6);
    // Each ring's points within its radii, its head turning at A·π a second.
    for r in 0..3 {
        for p in look.ring(r) {
            let radius = (p[0] * p[0] + p[1] * p[1]).sqrt();
            assert!((10.9..=25.1).contains(&radius), "{radius}");
        }
    }
    let head = look.ring(0)[0];
    look.update(0.5);
    let later = look.ring(0)[0];
    let turned = later[1].atan2(later[0]) - head[1].atan2(head[0]);
    assert!((turned.rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs() < 1e-3);
    // Its ribbons 6 wide.
    let (a, b) = look.ribbon(1)[4];
    let width = a
        .iter()
        .zip(b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt();
    assert!((width - 6.0).abs() < 1e-3);
    // Across the way to the next point and the line of sight (0, −2, −1): their cross product.
    let points = look.ring(1);
    let d: [f32; 3] = std::array::from_fn(|j| points[5][j] - points[4][j]);
    let n = [2.0 * d[2] - d[1], d[0], -2.0 * d[0]];
    let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((0..3).all(|j| (a[j] - b[j] - 6.0 * n[j] / length).abs() < 1e-3));
    assert!(!look.done());
    look.update(43.0);
    assert!(look.done());
}

#[test]
fn the_vampiress_change_ring_splits_and_fades() {
    let ring = change_ring();
    assert_eq!(ring.particles.len(), 50);
    assert!(
        ring.particles.iter().all(|p| {
            ((p.place[0].hypot(p.place[1])) - 17.5).abs() < 1e-3 && p.place[2] == 40.0
        })
    );
    let falling = ring
        .particles
        .iter()
        .filter(|p| p.velocity[2] < 0.0)
        .count();
    assert_eq!(falling, 25);
    let mut system = System::new(50);
    system.particles = ring.particles.clone();
    system.update(0.25, &[ring.layer]);
    assert_eq!(system.particles.len(), 50);
    system.update(0.3, &[ring.layer]);
    assert!(system.particles.is_empty());
    assert_eq!(ring.ramp.at(255.0), [1.0, 0.5, 0.5, 1.0].map(byte));
}

#[test]
fn a_queued_partikels_codes_make_the_sights_of_their_styles() {
    // The ritual's codes in turn, both hands each.
    let styles: Vec<u8> = [-1, -5, -2, -6, -3, -7]
        .into_iter()
        .map(|code| {
            let sights = ritual_sights(code);
            assert_eq!(sights.len(), 2);
            assert_eq!(
                (sights[0].0, sights[1].0),
                (CastBone::Left, CastBone::Right)
            );
            sights[0].1
        })
        .collect();
    assert_eq!(styles, [0, 5, 1, 6, 2, 7]);
    assert_eq!(
        ritual_sights(-10),
        [(CastBone::LeftFoot, 8), (CastBone::RightFoot, 8)]
    );
    assert!(ritual_sights(-9).is_empty());
    assert!(ritual_sights(-11).is_empty());
    assert!(ritual_sights(0).is_empty());
}

#[test]
fn a_fireballs_cast_pops_orange_glows_at_the_left_hand() {
    assert_eq!(cast_sights(5, false), [(CastBone::Left, 9)]);
    assert_eq!(cast_sights(5, true), [(CastBone::Left, 12)]);
    assert_eq!(
        art_sights(1098),
        [(CastBone::Left, 18), (CastBone::Right, 18)]
    );
    assert!(cast_sights(1, false).is_empty());
    let mut dice = Rng::of(14, 14, 791);
    let mut sight = CastSight::new(9, 1.2);
    // Nothing before 0.1 of its clock; then about 27 a second to 1.0.
    let mut most = 0;
    for k in 0..90u8 {
        let x = f32::from(k);
        sight.update(1.0 / 60.0, [x + 1.0, 0.0, 80.0], &mut dice);
        most = most.max(sight.system.particles.len());
    }
    assert!((8..=12).contains(&most), "{most}");
    let ramp = sight.ramp();
    let first = sight.system.particles.first().copied();
    if let Some(p) = first {
        assert_eq!(sight.colour(&p, &ramp)[0], 1.0);
    }
    for _ in 0..60 {
        sight.update(1.0 / 60.0, [0.0; 3], &mut dice);
    }
    assert!(sight.done());
    // A form's flare swells and shrinks between 0.2 and 2.8.
    let mut flare = CastSight::new(19, 1.0);
    flare.update(1.5, [0.0; 3], &mut dice);
    let (style, half, _) = flare.glow().unwrap_or_default();
    assert_eq!(style, 8);
    assert!((half - 15.0).abs() < 0.1, "{half}");
    // Irritation's sight (the style 7) rolls each particle's channels apart about the grey 80
    // by 48, as the original's emission does (#4185): any hue, green and cyan among them.
    let mut irritation = CastSight::new(7, 1.0);
    let ramp = irritation.ramp();
    let mut colours = Vec::new();
    for _ in 0..240 {
        irritation.update(1.0 / 60.0, [0.0; 3], &mut dice);
        let particles = irritation.system.particles.iter();
        colours.extend(particles.map(|p| irritation.colour(p, &ramp)));
    }
    let (low, high) = (32.0 / 255.0 - 1e-3, 128.0 / 255.0 + 1e-3);
    assert!(!colours.is_empty());
    assert!(
        colours
            .iter()
            .all(|c| c[..3].iter().all(|v| (low..=high).contains(v)))
    );
    let green = |c: &&[f32; 4]| c[1] > c[0] + 0.1 && c[1] > c[2] + 0.1;
    let cyan = |c: &&[f32; 4]| c[1] > c[0] + 0.1 && c[2] > c[0] + 0.1;
    assert!(colours.iter().any(|c| green(&c)) && colours.iter().any(|c| cyan(&c)));
}

#[test]
fn a_cast_sights_particles_take_their_styles_colours() {
    let mut dice = Rng::of(14, 14, 791);
    // The styles 5 to 8 and 24 roll each particle's own colour within their base's spread,
    // which the drawing then takes as it is (#4185).
    let own: [(u8, [u8; 3], [u8; 3]); 5] = [
        (5, [0x80; 3], [0x6F; 3]),
        (6, [0x50, 0x50, 0xE0], [0x30, 0x30, 0x0F]),
        (7, [0x50; 3], [0x30; 3]),
        (8, [0x50, 0x50, 0x80], [0x10, 0x10, 0x30]),
        (24, [0x50, 0x50, 0x80], [0x10, 0x10, 0x30]),
    ];
    for (style, base, spread) in own {
        let mut sight = CastSight::new(style, 1.0);
        let ramp = sight.ramp();
        let mut colours = Vec::new();
        // Past the latest's making, the styles 8 and 24's from 4.2 to 8.0 s of its clock.
        for _ in 0..600 {
            sight.update(1.0 / 60.0, [0.0; 3], &mut dice);
            for p in &sight.system.particles {
                let c = sight.colour(p, &ramp);
                assert_eq!(c, [p.colour[0], p.colour[1], p.colour[2], p.life / 255.0]);
                colours.push(c);
            }
        }
        assert!(colours.len() > 1, "style {style}");
        for c in &colours {
            for k in 0..3 {
                let low = f32::from(base[k] - spread[k]) / 255.0 - 1e-3;
                let high = f32::from(base[k] + spread[k]) / 255.0 + 1e-3;
                assert!((low..=high).contains(&c[k]), "style {style}: {c:?}");
            }
        }
        assert!(colours.iter().any(|c| c != &colours[0]), "style {style}");
    }
    // The fireball's styles 9 and 12 take a fixed colour, their alpha the particle's life.
    let mut p = Particle {
        place: [0.0; 3],
        velocity: [0.0; 3],
        buoyancy: 0.0,
        size: 1.0,
        life: 127.5,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [0.0; 3],
    };
    let fixed = |style: u8, p: &Particle| {
        let sight = CastSight::new(style, 1.0);
        sight.colour(p, &sight.ramp())
    };
    assert_eq!(fixed(9, &p), [1.0, 175.0 / 255.0, 47.0 / 255.0, 0.5]);
    assert_eq!(
        fixed(12, &p),
        [143.0 / 255.0, 252.0 / 255.0, 244.0 / 255.0, 0.5]
    );
    p.life = 255.0;
    assert_eq!(fixed(9, &p)[3], 1.0);
}

#[test]
fn a_cast_sights_ramps_are_their_styles_keys_in_256ths() {
    let ramp = |style: u8| CastSight::new(style, 1.0).ramp().0;
    let whole = |[r, g, b]: [u16; 3]| {
        let [r, g, b] = [r, g, b].map(|c| f32::from(c) / 256.0);
        [r, g, b, 1.0]
    };
    let keyed = |start: [u16; 3], keys: &[([u16; 3], u16)]| {
        let keys: Vec<_> = keys.iter().map(|&(c, n)| (whole(c), n)).collect();
        Ramp::new(whole(start), &keys).0
    };
    // 11: green to orange to black to white, its alphas of no part in its draw.
    let sparks = [
        ([106, 255, 10], 119),
        ([254, 173, 0], 15),
        ([34, 35, 24], 108),
        ([249, 248, 240], 5),
        ([254, 254, 253], 9),
    ];
    assert_eq!(ramp(11), keyed([129, 255, 6], &sparks));
    // 14 orange and 15 green, the one's channels turned the other's, 15's last key (56, 56, 55).
    let orange = [
        ([254, 132, 77], 76),
        ([168, 99, 68], 66),
        ([56, 55, 56], 114),
    ];
    assert_eq!(ramp(14), keyed([255, 97, 2], &orange));
    let green = [
        ([77, 254, 132], 76),
        ([68, 168, 99], 66),
        ([56, 56, 55], 114),
    ];
    assert_eq!(ramp(15), keyed([2, 255, 97], &green));
    // 16: black at the alpha 0.996 over 80 entries, then to transparent.
    let black = [0.0, 0.0, 0.0, 0.996];
    let puffs = Ramp::new(black, &[(black, 80), ([0.0; 4], 176)]);
    assert_eq!(ramp(16), puffs.0);
    // 17 to 21: from black through their colour over 10 entries, held over 150, to black over 96.
    let tints = [
        (17, [50, 250, 50]),
        (18, [255, 110, 50]),
        (19, [140, 140, 160]),
        (20, [200, 200, 200]),
        (21, [140, 140, 160]),
    ];
    for (style, tint) in tints {
        let keys = [(tint, 10), (tint, 150), ([0; 3], 96)];
        assert_eq!(ramp(style), keyed([0; 3], &keys), "style {style}");
    }
    // 0 to 4 entry by entry, their dim channels ⌊128·i/256⌋, of 255.
    for i in [0_u8, 1, 2, 3, 100, 255] {
        let full = f32::from(i) / 255.0;
        let dim = (f32::from(i) / 2.0).floor() / 255.0;
        let entry = usize::from(i);
        assert_eq!(ramp(0)[entry], [full, dim, full, 1.0]);
        assert_eq!(ramp(1)[entry], [dim, dim, full, 1.0]);
        for style in 2..=4 {
            assert_eq!(ramp(style)[entry], [dim, full, dim, 1.0], "style {style}");
        }
    }
    // The rest white.
    assert_eq!(ramp(9), [[1.0; 4]; 256]);
}

#[test]
fn a_cast_sights_layers_blocks_glows_and_twirls_are_their_styles() {
    // Each style's particles' life and size a second.
    let layers: Vec<(f32, f32)> = (0..25)
        .map(|style| {
            let layer = CastSight::new(style, 1.0).layer();
            (layer.life, layer.size)
        })
        .collect();
    let mut expected = vec![
        (-300.0, 2.0),
        (-300.0, 2.0),
        (-150.0, 0.0),
        (-200.0, 0.0),
        (-100.0, 0.0),
        (-1.0, -20.0),
        (-1.0, -4.0),
        (-1.0, -6.0),
        (-1.0, -6.0),
        (-700.0, -16.0),
        (0.0, 0.0),
        (-200.0, 0.0),
        (-700.0, -16.0),
        (0.0, 0.0),
        (-80.0, -7.0),
        (-80.0, -7.0),
        (-200.0, 10.0),
    ];
    expected.extend([(-60.0, -1.5); 4]);
    expected.extend([(-200.0, -1.5), (0.0, 0.0), (0.0, 0.0), (-1.0, -6.0)]);
    assert_eq!(layers, expected);
    // Their buoyancy and its spread, none for the styles that make no particle.
    let buoyancies: Vec<Option<(f32, f32)>> = (0..25)
        .map(|style| {
            let block = CastSight::new(style, 1.0).block()?;
            Some((block.buoyancy.value, block.buoyancy.spread))
        })
        .collect();
    let still = Some((0.0, 0.0));
    let mut expected = vec![
        still,
        still,
        Some((-10.0, 0.0)),
        Some((-10.0, 0.0)),
        still,
        still,
    ];
    expected.extend([
        Some((-15.0, 2.0)),
        still,
        Some((-30.0, 10.0)),
        still,
        None,
        still,
    ]);
    expected.extend([still, None, still, still, still]);
    expected.extend([Some((-10.0, 2.0)); 4]);
    expected.extend([still, None, None, Some((-30.0, 10.0))]);
    assert_eq!(buoyancies, expected);
    // Its whole block: the style 0's drifting particles and the style 11's turned sparks, their
    // intervals over the clock's rate.
    let block = |style: u8| CastSight::new(style, 2.0).block();
    let drifting = Block {
        buoyancy: spread(0.0, 0.0),
        size: spread(8.0, 0.0),
        angle: spread(0.0, 0.0),
        velocity: spread([0.0; 3], [5.0; 3]),
        offset: spread([0.0; 3], [2.0; 3]),
        interval: 0.02 / 2.0,
        ..Block::default()
    };
    assert_eq!(block(0), Some(drifting));
    let pi = std::f32::consts::PI;
    let turned = Block {
        buoyancy: spread(0.0, 0.0),
        size: spread(10.0, 0.0),
        angle: spread(pi, pi),
        velocity: spread([0.0; 3], [0.0; 3]),
        offset: spread([0.0; 3], [3.0; 3]),
        interval: 0.0666 / 2.0,
        ..Block::default()
    };
    assert_eq!(block(11), Some(turned));
    // Their glows' styles: 7 of the styles 10 and 13, 8 of 17 to 21, none of the rest.
    let glows: Vec<Option<u8>> = (0..25)
        .map(|style| CastSight::new(style, 1.0).glow_style())
        .collect();
    let mut expected = vec![None; 25];
    expected[10] = Some(7);
    expected[13] = Some(7);
    expected[17..=21].fill(Some(8));
    assert_eq!(glows, expected);
    // The style 13's blue glow at its middle its most half side, a sixth of its times in a half
    // of it.
    let mut blue = CastSight::new(13, 1.0);
    let (first, second) = blue.times();
    blue.clock = (first + second) / 2.0;
    let blue_glow = [0x40, 0x40, 0xFF].map(|c: u8| f32::from(c) / 255.0);
    let [r, g, b] = blue_glow;
    assert_eq!(blue.glow(), Some((7, 40.0, [r, g, b, 1.0])));
    blue.clock = first + (second - first) / 6.0;
    let (_, half, _) = blue.glow().unwrap_or_default();
    assert!((half - 20.0).abs() < 1e-3, "{half}");
    // The style 22's twirls turn backwards, by −1.7 and −1.3 a second of its clock; their half
    // sides 80 and 70 times `1 − f²`, at the middle of its times three quarters of them.
    let mut twirl = CastSight::new(22, 1.0);
    let (first, second) = twirl.times();
    twirl.clock = (first + second) / 2.0;
    let turns = twirl.twirls().map(|t| t.map(|(_, turn)| turn));
    assert_eq!(turns, Some([-1.7 * twirl.clock, -1.3 * twirl.clock]));
    let halves = twirl.twirls().map(|t| t.map(|(half, _)| half));
    let [a, b] = halves.unwrap_or_default();
    assert!(
        (a - 60.0).abs() < 1e-4 && (b - 52.5).abs() < 1e-4,
        "{halves:?}"
    );
    // The style 22's sight alone is placed once, where its bone stood as it began.
    assert!(twirl.placed_once());
    assert!(!blue.placed_once());
    assert!(!CastSight::new(21, 1.0).placed_once());
}

#[test]
fn a_cast_sights_times_textures_and_blends_are_their_styles() {
    // The clock's times from which and to which each style shows, 23 none (docs/re/effects.md,
    // "The casts' sights").
    let times: Vec<(f32, f32)> = (0..25)
        .map(|style| CastSight::new(style, 1.0).times())
        .collect();
    let expected = [
        (1.0, 4.0),
        (0.7, 2.3),
        (0.5, 1.2),
        (0.5, 2.0),
        (0.3, 3.5),
        (1.0, 2.9),
        (0.7, 2.9),
        (2.0, 3.5),
        (4.2, 8.0),
        (0.1, 1.0),
        (0.5, 2.3),
        (1.0, 2.9),
        (0.1, 1.0),
        (0.5, 2.5),
        (0.2, 1.7),
        (0.2, 1.7),
        (0.2, 1.7),
        (0.2, 2.8),
        (0.2, 2.8),
        (0.2, 2.8),
        (0.2, 2.8),
        (0.7, 1.7),
        (1.8, 10.0),
        (0.0, 0.0),
        (4.2, 8.0),
    ];
    assert_eq!(times, expected);
    // Their particles' textures: `SPARK06` of 0 to 4, 14, 15 and 17 to 21, `GLOW03` of 5 to 9,
    // 12 and 24, `SPARK08` of 11 and `GLOW01` of 16.
    let textures = [
        (
            "PARTICLE_SPARK06",
            &[0, 1, 2, 3, 4, 14, 15, 17, 18, 19, 20, 21][..],
        ),
        ("PARTICLE_GLOW03", &[5, 6, 7, 8, 9, 12, 24][..]),
        ("PARTICLE_SPARK08", &[11][..]),
        ("PARTICLE_GLOW01", &[16][..]),
    ];
    for (texture, styles) in textures {
        for &style in styles {
            assert_eq!(cast_texture(style), texture, "{style}");
        }
    }
    // All added whole but 16's dark puffs, laid over by their alpha; 11's sparks alone turned.
    for style in 0..25 {
        let blend = if style == 16 {
            (Blend::Over, false)
        } else {
            (Blend::Whole, style == 11)
        };
        assert_eq!(cast_blend(style), blend, "{style}");
    }
    // The style 22's twirls show only within its times, its other styles' never.
    let mut twirl = CastSight::new(22, 1.0);
    for clock in [0.0, 1.8, 10.0, 10.5] {
        twirl.clock = clock;
        assert!(twirl.twirls().is_none(), "{clock}");
    }
    twirl.clock = 1.8 + 1e-3;
    let [(a, _), (b, _)] = twirl.twirls().unwrap_or_default();
    assert!(
        (a - 80.0).abs() < 1e-3 && (b - 70.0).abs() < 1e-3,
        "{a} {b}"
    );
    let mut other = CastSight::new(13, 1.0);
    other.clock = 1.0;
    assert!(other.twirls().is_none());
}

#[test]
fn the_raising_fades_in_a_third_of_a_second_and_out_in_a_second_and_a_third() {
    let mut raising = Raising::default();
    let (dt, mut lived, mut brightest) = (0.001, 0.0, 0.0_f32);
    while !raising.done() {
        raising.update(dt);
        lived += dt;
        if raising.fade() >= 1.0 && brightest == 0.0 {
            brightest = lived;
        }
    }
    assert!((brightest - 1.0 / 3.0).abs() < 0.01, "{brightest}");
    assert!((lived - (1.0 / 3.0 + 4.0 / 3.0)).abs() < 0.01, "{lived}");
}

#[test]
fn the_domination_grows_holds_shrinks_and_sweeps_its_red_band() {
    // A domination of 5 s: a second growing, held to 5 s, a second shrinking.
    let mut ring = Domination::new(5.0, 25.0);
    let (dt, mut lived) = (0.001, 0.0);
    while !ring.done() {
        ring.update(dt);
        lived += dt;
        assert!(ring.radius() >= 25.0 - 1e-4 && ring.radius() <= 27.5 + 1e-4);
    }
    assert!((lived - 6.0).abs() < 0.01, "{lived}");
    // One shorter than a second lives two.
    let mut short = Domination::new(0.4, 25.0);
    let mut lived = 0.0;
    while !short.done() {
        short.update(dt);
        lived += dt;
    }
    assert!((lived - 2.0).abs() < 0.01, "{lived}");
    // The band's greys: 255 at its head, 20 less a column after it, 15 from the twelfth on;
    // its head steps back a column every 2/31 s.
    let mut band = Domination::new(5.0, 25.0);
    band.update(0.5);
    let greys: Vec<f32> = (0..=30).map(|c| band.grey(c) * 255.0).collect();
    let head = greys.iter().position(|&g| (g - 255.0).abs() < 0.5).unwrap();
    assert_eq!(head, 23);
    assert!((greys[(head + 1) % 31] - 235.0).abs() < 0.5);
    assert!((greys[(head + 12) % 31] - 15.0).abs() < 0.5);
    assert!((greys[(head + 20) % 31] - 15.0).abs() < 0.5);
}

#[test]
fn a_dark_ward_rises_stands_its_seconds_and_sinks() {
    use std::f32::consts::PI;
    // The arrowproof of level 3: 47 s standing, π s rising and π sinking.
    let mut ward = DarkWard::new(47.0, true);
    let dt = 0.01;
    let (mut lived, mut breadths, mut greys) = (0.0, Vec::new(), Vec::new());
    while !ward.done() {
        ward.update(dt);
        lived += dt;
        breadths.push(ward.breadth());
        greys.push(ward.grey());
        assert!(lived < 60.0);
    }
    assert!((lived - (47.0 + PI)).abs() < 0.05, "{lived}");
    // Risen whole π s in, turned a turn every 4π s, clockwise.
    let mut risen = DarkWard::new(47.0, true);
    for _ in 0..315 {
        risen.update(dt);
    }
    assert!((risen.height() - 1.0).abs() < 1e-3 && risen.turn() < -1.5);
    // Breathing 0.72 to 0.78 wide, pulsing 128 to 240 grey.
    let (low, high) = breadths
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    assert!((low - 0.72).abs() < 1e-3 && (high - 0.78).abs() < 1e-3);
    let (low, high) = greys
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    assert!((low * 255.0 - 128.0).abs() < 2.0 && (high * 255.0 - 240.0).abs() < 2.0);
    // The spellproof stands whole; a turned aside spell widens it by a tenth, back in 1 s.
    let mut spellproof = DarkWard::new(47.0, false);
    spellproof.update(dt);
    spellproof.flash();
    assert!((spellproof.breadth() - 1.1).abs() < 1e-6);
    for _ in 0..100 {
        spellproof.update(dt);
    }
    assert!((spellproof.breadth() - 1.0).abs() < 1e-3);
}

#[test]
fn the_dark_helix_shows_three_seconds_on_and_stretches_as_it_fades() {
    let mut helix = DarkHelix::new(1047, 0.0).unwrap();
    let dt = 0.001;
    let (mut lived, mut first, mut brightest) = (0.0, None, (0.0, 0.0_f32));
    while !helix.done() {
        helix.update(dt);
        lived += dt;
        if helix.shows() && first.is_none() {
            first = Some(lived);
        }
        let alpha = helix.colour()[3];
        if alpha > brightest.1 {
            brightest = (lived, alpha);
        }
    }
    assert!((first.unwrap() - 3.0).abs() < 0.01);
    assert!((lived - (3.0 + 1.0 / 0.6)).abs() < 0.01, "{lived}");
    // Brightest about the middle of its phase, rounded down within 0.03 of it.
    assert!((brightest.0 - (3.0 + 0.5 / 0.6)).abs() < 0.06 && brightest.1 > 0.99);
    // Its steps' rise from 0.1 to about 1.2 (`0.1·e^{2.5·phase}`), its 50 steps a coil of
    // radius 20 whose foot rises with the phase.
    let mut half = DarkHelix::new(1048, 0.0).unwrap();
    for _ in 0..3833 {
        half.update(dt);
    }
    let [flat, upright] = half.ribbons();
    assert_eq!((flat.len(), upright.len()), (50, 50));
    let [inner, outer] = flat[0];
    assert!((inner[0].hypot(inner[1]) - 17.0).abs() < 1e-3);
    assert!((outer[0].hypot(outer[1]) - 23.0).abs() < 1e-3);
    assert!(inner[2] > 10.0 && inner[2] < 25.0, "{inner:?}");
    assert!(half.colour()[1] > 0.99);
}

#[test]
fn the_gladiators_sights_last_as_the_originals() {
    let mut dice = Rng::of(7, 3, 1);
    let dt = 0.001;
    let run = |art: u16, dice: &mut Rng| {
        let mut sight = GladSight::new(art).unwrap();
        let (mut lived, mut most, mut auras) = (0.0, 0, Vec::new());
        while !sight.done() {
            sight.update(dt, [0.0; 3], dice);
            lived += dt;
            most = most.max(sight.system.particles.len());
            let shown = sight.auras().len();
            if auras.len() < shown {
                auras.push(lived);
            }
            assert!(lived < 10.0);
        }
        (lived, most, auras)
    };
    // The awe: five auras 0.075 s apart, the last gone 1.5 s after it showed.
    let (lived, _, auras) = run(1014, &mut dice);
    assert_eq!(auras.len(), 5);
    assert!((auras[4] - auras[0] - 0.3).abs() < 0.01, "{auras:?}");
    assert!((lived - 1.8).abs() < 0.01, "{lived}");
    // The heroism: all its sparks at 0.65 s, gone with it at 1.3 s.
    let (lived, most, _) = run(1015, &mut dice);
    assert_eq!(most, 100);
    assert!((lived - 1.3).abs() < 0.01, "{lived}");
    // The hand of god: a spark every 0.05 s for 2.6 s, its last gone 0.64 s later.
    let (lived, most, _) = run(1012, &mut dice);
    assert!((lived - (2.6 + 0.6375)).abs() < 0.06, "{lived}");
    assert!((12..=14).contains(&most), "{most}");
    assert!(GladSight::new(1013).is_none());
}

#[test]
fn the_hand_of_gods_sparks_grow_by_its_clock_about_the_bone() {
    let mut dice = Rng::of(7, 3, 3);
    let mut sight = GladSight::new(1012).unwrap();
    let (dt, mut t) = (0.01, 0.0);
    while t < 2.0 {
        sight.update(dt, [0.0; 3], &mut dice);
        t += dt;
    }
    let sparks = &sight.system.particles;
    assert!(sparks.len() > 5);
    // Each spark of the size `2 + 3.5·c` at the clock `c` of its birth, the newest's near 2.0.
    let newest = sparks.iter().map(|p| p.size).fold(0.0_f32, f32::max);
    assert!((newest - (2.0 + 3.5 * t)).abs() < 0.2, "{newest}");
    // Each within 5 of the bone along each axis, spread about it.
    assert!(
        sparks
            .iter()
            .all(|p| p.place.iter().all(|x| x.abs() <= 5.0))
    );
    assert!(sparks.iter().any(|p| p.place.iter().any(|x| x.abs() > 2.0)));
    // Its glow swells by 7 a second of its clock, no star.
    let (half, star) = sight.glow().unwrap_or_default();
    assert!(
        (half - 7.0 * sight.system.clock).abs() < 1e-4 && !star,
        "{half}"
    );
    assert!(half > 13.0);
}

#[test]
fn the_awes_next_aura_starts_once_a_timer_falls_below_its_mark() {
    let mut dice = Rng::of(7, 3, 4);
    let mut awe = GladSight::new(1014).unwrap();
    let still = [0.0; 3];
    // A frame of 0.075 s brings the first timer exactly to the mark, which starts none yet.
    assert_eq!(AWE_TIMER - AWE_FALL * 0.075, AWE_NEXT);
    awe.update(0.075, still, &mut dice);
    assert_eq!(awe.auras().len(), 1);
    // The next frame takes it below, and the second aura starts, 20 larger than the first's 30.
    awe.update(0.075, still, &mut dice);
    let halves: Vec<f32> = awe.auras().iter().map(|&(half, _, _)| half).collect();
    assert_eq!(halves, [30.0, 50.0]);
    assert_eq!(awe.glow(), None);
}

#[test]
fn the_heroisms_sparks_are_drawn_back_to_the_bone() {
    let mut dice = Rng::of(7, 3, 2);
    let mut sight = GladSight::new(1015).unwrap();
    let (dt, mut t) = (0.005, 0.0);
    // No glow before its burst; at it the star, and its sparks of 3.5 flying out at up to 100
    // along each axis.
    while sight.system.particles.is_empty() {
        assert_eq!(sight.glow(), None);
        sight.update(dt, [0.0; 3], &mut dice);
        t += dt;
    }
    assert_eq!(sight.glow(), Some((GLAD_STAR_HALF, true)));
    let burst = &sight.system.particles;
    assert!(burst.iter().all(|p| p.size == 3.5));
    let flying = |p: &Particle| p.velocity.iter().any(|v| v.abs() > 50.0);
    assert!(
        burst
            .iter()
            .all(|p| p.velocity.iter().all(|v| v.abs() <= 100.0))
    );
    assert!(burst.iter().filter(|p| flying(p)).count() > 50);
    // Then 0.4 s of its pull toward the bone at the origin.
    while t < HEROISM[0] + 0.4 {
        sight.update(dt, [0.0; 3], &mut dice);
        t += dt;
    }
    let sparks = &sight.system.particles;
    assert_eq!(sparks.len(), 100);
    let length = |v: [f32; 3]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    let near = sparks.iter().map(|p| length(p.place)).sum::<f32>() / 100.0;
    // Unpulled, at up to 100 along each axis for 0.4 s, they would lie some 38 out on average.
    assert!(near < 25.0, "{near}");
}

#[test]
fn a_blow_bleeds_from_a_fiftieth_of_the_health_in_the_types_blood() {
    assert!(!blow_bleeds(0, 100));
    assert!(!blow_bleeds(1, 100));
    assert!(blow_bleeds(2, 100) && blow_bleeds(1, 50));
    let red = blood_colour(2, 0);
    assert!((red[0] - 170.0 / 255.0).abs() < 1e-6 && red[1] == 0.0);
    assert!((blood_colour(3, 1)[1] - 170.0 / 255.0).abs() < 1e-6);
    assert_eq!(blood_colour(5, 0), [0.0; 3]);
    // Its fifty droplets at once, gone in 0.425 s, sideways at 50 to 80 ± 40.
    let mut dice = Rng::of(4, 7, 2);
    let mut bleed = Bleed::new(&mut dice);
    bleed.update(0.0, &mut dice);
    assert_eq!(bleed.system.particles.len(), 50);
    let mut lived = 0.0_f32;
    while !bleed.done() {
        bleed.update(0.001, &mut dice);
        lived += 0.001;
    }
    assert!((lived - 0.425).abs() < 0.01, "{lived}");
}

#[test]
fn a_parade_flies_its_streaks_about_56_and_is_gone_in_a_quarter_second() {
    let mut dice = Rng::of(9, 1, 3);
    let mut parade = Parade::new(&mut dice);
    assert_eq!(parade.streaks.len(), 10);
    let head = parade.streaks[0][0];
    let mut lived = 0.0_f32;
    while !parade.done() {
        parade.update(0.001);
        lived += 0.001;
    }
    assert!((lived - 0.255).abs() < 0.002, "{lived}");
    let moved = parade.streaks[0][0];
    let flown = (0..3)
        .map(|k| (moved[k] - head[k]).powi(2))
        .sum::<f32>()
        .sqrt();
    assert!((flown - 56.0).abs() < 1.0, "{flown}");
    // Up, about 76° above the ground's plane, its spread of 0.2 on each axis bringing it to
    // about 60° at the least.
    assert!(moved[2] > 1.5 * moved[0].hypot(moved[1]));
}

#[test]
fn a_master_bites_ghost_rolls_its_look_and_lives_its_seconds_and_one_more() {
    // Each roll the highest: the speed 1.3, the scale s/65, the turn 2π, the tilt 0.5.
    let ghost = MasterGhost::new(65.0, 15.0, &mut Ends(true));
    assert!((ghost.speed() - 1.3).abs() < 1e-6);
    assert!((ghost.scale - 1.0).abs() < 1e-6);
    assert!((ghost.turn - std::f32::consts::TAU).abs() < 1e-5);
    assert!((ghost.tilt - 0.5).abs() < 1e-6);
    let mut ghost = MasterGhost::new(50.0, 15.0, &mut Ends(false));
    assert!((ghost.scale - 50.0 / 55.0).abs() < 1e-6 && ghost.tilt == -0.5);
    let points: [[f32; 3]; 9] =
        std::array::from_fn(|k| [f32::from(u8::try_from(k).unwrap_or(0)), 0.0, 0.0]);
    // No width before it fades in, its whole 10 once it has.
    let width = |ghost: &MasterGhost| {
        let [a, b] = ghost.ribbon(&points)[0];
        (0..3)
            .map(|axis| (a[axis] - b[axis]).powi(2))
            .sum::<f32>()
            .sqrt()
            / ghost.scale
    };
    assert!(width(&ghost) < 1e-6);
    let mut seconds = 0.0;
    while !ghost.done() {
        ghost.update(0.05);
        seconds += 0.05;
        if (seconds - 2.0f32).abs() < 0.01 {
            assert!((width(&ghost) - 20.0).abs() < 1e-3);
        }
        assert!(seconds < 30.0);
    }
    assert!((seconds - 16.0).abs() < 0.1, "{seconds}");
}

#[test]
fn a_ribbon_turns_its_points_and_lays_its_pairs_across_their_way() {
    let points: [[f32; 3]; 9] = std::array::from_fn(|k| {
        let k = f32::from(u8::try_from(k).unwrap_or(0));
        [k, 0.5 * k * k, 2.0 - k]
    });
    let made = ribbon(&points, (0.7, 0.4), 3.0, 2.0);
    // Worked apart from the code: the first pair, the fifth and the last, which keeps the
    // eighth's side.
    let want = [
        (
            0,
            [[-6.45857, 1.54798, 0.58829], [3.34323, -1.54798, 6.7802]],
        ),
        (
            4,
            [
                [-7.74232, 16.26111, -3.05521],
                [3.14149, 18.52132, -7.57563],
            ],
        ),
        (
            8,
            [
                [-27.04096, 57.78102, -19.3902],
                [-17.02064, 60.73375, -25.29566],
            ],
        ),
    ];
    for (k, pair) in want {
        for (side, want) in made[k].iter().zip(pair) {
            for (got, want) in side.iter().zip(want) {
                assert!((got - want).abs() < 1e-3, "{k}: {:?}", made[k]);
            }
        }
    }
    // Points that do not move give no side.
    let still = ribbon(&[[1.0, 2.0, 3.0]; 9], (0.0, 0.0), 3.0, 1.0);
    assert_eq!(still[0], [[1.0, 2.0, 3.0]; 2]);
}

#[test]
fn the_skulls_curse_takes_its_drops_by_its_creatures_size() {
    let curse = SkullCurse::new(10.0);
    assert_eq!(
        curse.layer(),
        Layer {
            life: -150.0,
            size: 9.0,
            ..Layer::default()
        }
    );
    let block = curse.block();
    assert_eq!(block.buoyancy, spread(17.0, 2.0));
    assert_eq!(block.size, spread(4.0, 1.0));
    assert_eq!(
        block.angle,
        spread(std::f32::consts::PI, std::f32::consts::PI)
    );
    assert_eq!(block.velocity, spread([0.0; 3], [3.0, 3.0, 3.0]));
    assert_eq!(block.offset, spread([0.0, 0.0, 8.0], [1.0; 3]));
    assert_eq!(block.interval, 0.008);
}

#[test]
fn the_skulls_curse_emits_below_5_s_and_splashes_at_its_timer() {
    let mut curse = SkullCurse::new(25.0);
    let mut dice = Ends(true);
    let mut splashes = Vec::new();
    for step in 1..=10u8 {
        if let Some(angle) = curse.update(0.5, [0.0; 3], &mut dice) {
            splashes.push((step, angle));
        }
    }
    // At 5 s no drop is born: the youngest has aged half a second since 4.5 s.
    let youngest = curse
        .system
        .particles
        .iter()
        .map(|drop| drop.life)
        .fold(0.0, f32::max);
    assert!(youngest <= 180.0 + 1e-3, "{youngest}");
    // The first splash at 1.5 s, the next 2 s on at the highest roll, at the angle 2π.
    assert_eq!(splashes[0], (3, std::f32::consts::TAU));
    assert_eq!(splashes[1].0, 7);
}

#[test]
fn the_skulls_curse_drops_blood_for_5_s_and_splashes_beside_it() {
    let mut curse = SkullCurse::new(25.0);
    let mut dice = Ends(false);
    let mut splashes = Vec::new();
    let mut seconds = 0.0;
    while !curse.done() {
        if let Some(angle) = curse.update(0.01, [0.0; 3], &mut dice) {
            splashes.push((seconds, angle));
        }
        seconds += 0.01;
        if (seconds - 4.0f32).abs() < 0.005 {
            assert!(
                curse.system.particles.len() > 150,
                "{}",
                curse.system.particles.len()
            );
        }
        assert!(seconds < 10.0);
    }
    // Its drops for 5 s and the last one's 1.7 s.
    assert!((seconds - CURSE_LIFE).abs() < 0.05, "{seconds}");
    // A splash at 1.5 s, then one each second at the lowest rolls.
    assert!((splashes[0].0 - 1.49).abs() < 0.02, "{splashes:?}");
    assert!(
        (splashes[1].0 - splashes[0].0 - 1.0).abs() < 0.02,
        "{splashes:?}"
    );
    assert!(splashes.iter().all(|&(_, angle)| angle == 0.0));
    // The drops fall, grow and darken to nothing.
    let ramp = SkullCurse::ramp();
    assert_eq!(
        ramp.at(255.0),
        [0.996_093_75, 0.046_875, 0.0, 1.0].map(byte)
    );
    assert!(ramp.at(0.0)[3] < 0.01);
    assert!(curse.block().buoyancy.value > 0.0 && curse.layer().size > 0.0);
}

#[test]
fn the_berserks_ribbons_follow_its_frenzy_and_fade_over_its_seconds() {
    let mut dice = Rng::of(2, 7, 1);
    let mut berserk = Berserk::new(5.0, &mut dice);
    assert!((0.7..=1.3).contains(&berserk.speed()));
    let arc: [[f32; 3]; 9] = std::array::from_fn(|k| {
        let angle = f32::from(u8::try_from(k).unwrap_or(0)) * 0.314;
        [60.0 * angle.cos(), 60.0 * angle.sin(), 0.0]
    });
    berserk.update(0.5, 0.0);
    // One ribbon of the width 0.5 until its first beat, its pairs 10·0.5·fade either side.
    let ribbons = berserk.ribbons(&arc);
    assert_eq!(ribbons.len(), 1);
    let [a, b] = ribbons[0][3];
    let apart = a
        .iter()
        .zip(&b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt();
    let expected = 2.0 * 10.0 * 0.5 * 0.5 * berserk.scale;
    assert!((apart - expected).abs() < 1e-3, "{apart} {expected}");
    // A frenzy of 60% of its whole: 6 ribbons of the width 0.4.
    berserk.update(0.6, 0.6);
    assert_eq!(berserk.ribbons(&arc).len(), 6);
    assert!((berserk.width - 0.4).abs() < 1e-6);
    // None: one ribbon, still of the width 0.4; a frenzy of 3 its whole: 8 of 1.5 (#4082).
    let mut held = Berserk::new(60.0, &mut dice);
    held.update(1.0, 0.0);
    assert_eq!((held.ribbons(&arc).len(), held.width), (1, 0.4));
    held.update(1.0, 3.0);
    assert_eq!((held.ribbons(&arc).len(), held.width), (8, 1.5));
    held.update(1.0, 0.9);
    assert!((held.width - 0.6).abs() < 1e-6);
    berserk.update(1.0, 1.0);
    assert_eq!(berserk.ribbons(&arc).len(), 8);
    // Gone a second after its seconds.
    let mut clock = 2.1_f32;
    while !berserk.done() {
        berserk.update(0.01, 1.0);
        clock += 0.01;
        assert!(clock < 7.0);
    }
    assert!((clock - 6.0).abs() < 0.03, "{clock}");
}

#[test]
fn the_war_cry_raises_three_ghosts_bursts_and_fades_with_its_glow() {
    let mut dice = Rng::of(9, 1, 7);
    let mut cry = WarCry::new(1.2);
    let dt = 1.0 / 60.0;
    let mut clock = 0.0_f32;
    let (mut seen, mut burst_at, mut highest) = ([false; 3], None, 0.0_f32);
    while !cry.done() {
        cry.update(dt, &mut dice);
        clock += dt;
        for (i, height, _, _) in cry.ghosts() {
            seen[i] = true;
            highest = highest.max(height);
        }
        if cry.burst() && burst_at.is_none() {
            burst_at = Some(clock);
            assert_eq!(cry.sparks.particles.len(), 170);
        }
        for spark in &cry.sparks.particles {
            assert!(spark.place[2] > -10.0);
        }
        assert!(clock < 5.0);
    }
    // Three ghosts, rising to 50; the burst at 1.1 / 1.2 s, the end 2.75 s after it.
    assert_eq!(seen, [true; 3]);
    assert!(highest > 49.0 && highest <= 50.2, "{highest}");
    let burst_at = burst_at.unwrap_or_default();
    assert!((burst_at - 1.1 / 1.2).abs() < 0.03, "{burst_at}");
    assert!((clock - burst_at - 2.75).abs() < 0.03, "{clock}");
    // White at its birth, black at its death.
    assert_eq!(
        cry.colour(255.0),
        [254.0 / 255.0, 254.0 / 255.0, 254.0 / 255.0, 1.0]
    );
    let death = cry.colour(0.0);
    assert!(death[..3].iter().all(|c| *c < 0.01) && death[3] == 1.0);
}

#[test]
fn the_dwarfs_burrowing_builds_its_dome_down_holds_it_and_takes_it_back() {
    let mut dome = Burrow::new(8.0);
    let mut clock = 0.0_f32;
    let mut phases = Vec::new();
    while !dome.done() {
        dome.update(0.01);
        clock += 0.01;
        if phases.last() != Some(&dome.phase()) {
            phases.push(dome.phase());
        }
        assert!(clock < 12.0);
    }
    // Built over 1.11 s, held to 8 s, taken back over 1.30 s.
    assert_eq!(phases, [0, 1, 2, 3, 2, 1, 0]);
    assert!((clock - (8.0 + 3.5 / 2.7)).abs() < 0.03, "{clock}");
    let fresh = Burrow::new(1.0);
    assert!((fresh.lit_alpha() - 89.0 / 255.0).abs() < 1e-6);
    assert!((fresh.added_grey() - 178.0 / 255.0).abs() < 1e-6);
    assert_eq!(fresh.offsets()[0], [0.0, 1.0]);
}

#[test]
fn the_war_crys_sign_sweeps_two_fans_of_rays_and_fades_over_its_seconds() {
    let mut sign = WarCrySign::new(5.0);
    assert!(sign.glow_half() == 0.0);
    // Faded in after 2 s, its phase 0.7 back from 1: 0.3.
    for _ in 0..200 {
        sign.update(0.01);
    }
    sign.update(0.01);
    assert!((sign.glow_half() - 30.0).abs() < 1e-4);
    let rays = sign.rays();
    // 32 rays of the 80 within the sweep, each twice.
    assert_eq!(rays.len(), 64, "{}", rays.len());
    let longest = rays.iter().map(|r| r.outer).fold(0.0_f32, f32::max);
    let shortest = rays.iter().map(|r| r.outer).fold(f32::MAX, f32::min);
    assert!(longest > 63.0 && longest <= 65.0, "{longest}");
    assert!((20.0..23.0).contains(&shortest), "{shortest}");
    // Opposite fans.
    assert!((rays[1].angle - rays[0].angle - std::f32::consts::PI).abs() < 1e-5);
    assert!(rays.iter().all(|r| r.alphas[0] == 1.0));
    // Its rays flash at some phases of a lap, three more times each.
    let mut probe = sign.clone();
    let mut flashed = false;
    for _ in 0..286 {
        probe.update(0.01);
        flashed |= probe.rays().iter().any(|r| r.alphas.len() == 4);
    }
    assert!(flashed);
    // Gone 2 s past its seconds.
    let mut clock = 2.01_f32;
    while !sign.done() {
        sign.update(0.01);
        clock += 0.01;
        assert!(clock < 8.0);
    }
    assert!((clock - 7.0).abs() < 0.03, "{clock}");
}

#[test]
fn the_dwarfs_greed_sparkles_gold_about_his_neck_with_a_leaping_light() {
    let mut dice = Rng::of(4, 4, 2);
    let mut greed = Greed::new(3.0);
    greed.update(0.01, &mut dice);
    let first = greed.light_point();
    // The light 15 under the neck within (18, 18, 20), flaring up and out over 0.2 s.
    assert!(first[0].abs() <= 18.0 && first[1].abs() <= 18.0);
    assert!((-35.0..=5.0).contains(&first[2]), "{first:?}");
    for _ in 0..9 {
        greed.update(0.01, &mut dice);
    }
    let bright = greed.light_colour();
    assert!(
        bright[0] > 1.9 && (bright[1] - bright[0] / 2.0).abs() < 1e-5,
        "{bright:?}"
    );
    for _ in 0..12 {
        greed.update(0.01, &mut dice);
    }
    assert_ne!(greed.light_point(), first);
    // About 45 sparks alive at once (one every 0.007 s, 0.32 s each), within reach of it.
    for _ in 0..100 {
        greed.update(0.01, &mut dice);
    }
    let alive = greed.sparks.particles.len();
    assert!((40..=50).contains(&alive), "{alive}");
    for spark in &greed.sparks.particles {
        assert!(spark.place[2] <= 5.0 + 1e-3 && spark.place[2] >= -35.0 - 1e-3);
    }
    // Born black, gold through its middle, a white core.
    assert_eq!(greed.colour(255.0, false), [0.0, 0.0, 0.0, 1.0]);
    let gold = greed.colour(128.0, false);
    assert!((gold[0] - 223.0 / 255.0).abs() < 1e-5 && (gold[2] - 17.0 / 255.0).abs() < 1e-5);
    assert!((greed.colour(128.0, true)[1] - 254.0 / 255.0).abs() < 1e-5);
    // Ends 0.32 s after its seconds.
    let mut clock = 1.22_f32;
    while !greed.done() {
        greed.update(0.01, &mut dice);
        clock += 0.01;
        assert!(clock < 4.0);
    }
    assert!((clock - 3.32).abs() < 0.03, "{clock}");
}

#[test]
fn the_dwarfs_armour_and_steel_breathe_turn_and_fade_over_their_seconds() {
    let mut armour = DwarfArmour::new(false, 10.0);
    let steel = DwarfArmour::new(true, 10.0);
    assert_eq!(armour.texture(), "fx_dwarf_panzer");
    assert_eq!(steel.texture(), "fx_dwarf_stahl");
    // At its start the armour red, the steel blue.
    assert!((armour.colour()[0] - 0.85).abs() < 1e-6 && (armour.colour()[1] - 0.15).abs() < 1e-6);
    assert!((steel.colour()[0] - 0.45).abs() < 1e-6 && steel.colour()[2] == 1.0);
    // Faded in after 2 s: its first ring at 140, its copies from 45 down, 71 in all.
    for _ in 0..210 {
        armour.update(0.01);
    }
    let rings = armour.rings();
    assert_eq!(rings.len(), 71);
    assert!((rings[0].1[3] - 140.0 / 255.0).abs() < 1e-6);
    assert!((rings[1].1[3] - 45.0 / 255.0).abs() < 1e-6);
    assert!((rings[1].1[2] - 34.0 / 255.0).abs() < 1e-6);
    // Its column 0.2·(sin t + 2) a copy apart, 69 copies up.
    let top = rings[70].0;
    let expected = 69.0 * 0.2 * (armour.clock.sin() + 2.0);
    assert!((top - expected).abs() < 1e-3, "{top} {expected}");
    assert!(armour.turn() < 0.0 && DwarfArmour::new(true, 1.0).turn() == 0.0);
    // It fades out from 9.5 s and is gone 2 s on.
    let mut clock = 2.1_f32;
    while !armour.done() {
        armour.update(0.01);
        clock += 0.01;
        assert!(clock < 12.0);
    }
    assert!((clock - 11.5).abs() < 0.03, "{clock}");
}

#[test]
fn the_call_of_deaths_sign_spins_braking_and_fades_over_its_three() {
    let mut sign = DoomSign::new(50.0);
    assert!(sign.signs().is_empty());
    assert!((sign.half() - 70.0).abs() < 1e-4);
    sign.update(0.1);
    // At 0.1 s its fade 2.83: two whole, turned 3 and 1, and one of 211 turned 0.6.
    let signs = sign.signs();
    assert_eq!(signs.len(), 3);
    assert!((signs[0].0 - 3.0).abs() < 1e-4 && signs[0].1 == 1.0);
    assert!((signs[1].0 - 1.0).abs() < 1e-4);
    assert!((signs[2].0 - 0.6).abs() < 1e-4);
    assert!((signs[2].1 - 211.0 / 255.0).abs() < 1e-4, "{}", signs[2].1);
    let mut lived = 0.1_f32;
    while !sign.done() {
        sign.update(0.01);
        lived += 0.01;
        assert!(lived < 2.0);
    }
    // Gone at 3 / 1.7 s.
    assert!((lived - 3.0 / 1.7).abs() < 0.02, "{lived}");
}

#[test]
fn the_changelings_sparks_fall_at_the_change_and_rise_at_the_change_back() {
    let mut dice = Rng::of(8, 1, 3);
    let points = [[0.0, 0.0, 40.0]; 30];
    let change = changeling_sparks(&points, false, &mut dice);
    let back = changeling_sparks(&points, true, &mut dice);
    assert_eq!(change.particles.len(), 30);
    assert!(
        change
            .particles
            .iter()
            .all(|p| (120.0..=180.0).contains(&p.buoyancy))
    );
    assert!(
        back.particles
            .iter()
            .all(|p| (-180.0..=-120.0).contains(&p.buoyancy))
    );
    assert!(back.particles.iter().all(|p| p.velocity == [0.0; 3]));
    assert!(
        change
            .particles
            .iter()
            .all(|p| (3.0..=7.0).contains(&p.size))
    );
    assert_eq!(
        change.ramp.at(0.0),
        [128.0 / 255.0, 1.0, 128.0 / 255.0, 1.0]
    );
    assert_eq!(change.ground, Some(0.0));
    assert_eq!(change.layer.size, -2.0);
}

#[test]
fn a_weapon_bursts_into_still_blue_sparks_at_its_vertices() {
    // A model of 1,200 vertices in two meshes: 500 of them, every second one of each mesh.
    let picks = vertex_picks_at_most(&[700, 500], GENERIC_PARTICLES);
    assert_eq!(picks.len(), 500);
    assert_eq!(picks[1], (0, 2));
    assert_eq!(picks[350], (1, 0));
    assert_eq!(picks[499], (1, 298));
    // A small one: every vertex.
    assert_eq!(
        vertex_picks_at_most(&[3, 2], GENERIC_PARTICLES),
        [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1)]
    );
    assert!(vertex_picks_at_most(&[], GENERIC_PARTICLES).is_empty());
    let mut dice = Rng::of(4, 2, 9);
    let points = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
    let burst = vertex_sparks(&points, WEAPON_SPARKS, &mut dice);
    assert_eq!(burst.particles.len(), 2);
    assert_eq!(burst.particles[1].place, [4.0, 5.0, 6.0]);
    assert!(
        burst
            .particles
            .iter()
            .all(|p| (4.0..=10.0).contains(&p.size))
    );
    assert_eq!(
        burst.ramp.at(128.0),
        [128.0 / 255.0, 128.0 / 255.0, 1.0, 1.0]
    );
    assert_eq!(burst.layer.size, -5.0);
    assert_eq!(burst.light, 0.0);
}

#[test]
fn a_bleeds_splashes_fall_for_a_second_and_lie_twelve() {
    assert_eq!(
        [0, 1, 2, 3, 4, 5].map(bleed_splashes),
        [true, true, true, false, false, true]
    );
    let mut dice = Rng::of(4, 2, 9);
    let offsets: Vec<[f32; 2]> = (0..200).map(|_| splash_offset(&mut dice)).collect();
    for axis in 0..2 {
        let along = offsets.iter().map(|offset| offset[axis]);
        // Whole units of the world.
        assert!(
            along
                .clone()
                .all(|v| (-15.0..=15.0).contains(&v) && v.fract() == 0.0)
        );
        // Over the whole of ± 15.
        assert!(along.clone().fold(f32::MAX, f32::min) < -10.0);
        assert!(along.fold(f32::MIN, f32::max) > 10.0);
    }
    assert!(offsets.iter().any(|[x, y]| (x - y).abs() > 5.0));
    // The offset along `y` is the first roll, the one along `x` the second.
    let mut rolls = Rng::of(7, 7, 7);
    let [first, second] = [(); 2].map(|()| {
        let unit = f32::from(u16::try_from(rolls.below(0x8000)).unwrap()) / 32_767.0;
        (unit * 30.0 - 15.0).trunc()
    });
    assert_ne!(first, second);
    assert_eq!(splash_offset(&mut Rng::of(7, 7, 7)), [second, first]);
    let mut splashes = Splashes::new([170.0 / 255.0, 0.0, 0.0]);
    splashes.system = System::at_factor(100, 1.0);
    assert!(!splashes.done());
    // Half a second: a blob every 0.04 s.
    for _ in 0..50 {
        splashes.update(0.01, &mut dice);
    }
    let fallen = splashes.system.particles.len();
    assert!((11..=14).contains(&fallen), "{fallen}");
    // Past 1.1 s no more fall: 27 or so in all, flat within 25 of the place, still.
    for _ in 0..100 {
        splashes.update(0.01, &mut dice);
    }
    let all = splashes.system.particles.len();
    assert!((26..=29).contains(&all), "{all}");
    for blob in &splashes.system.particles {
        assert!(blob.place[0].abs() <= 25.0 && blob.place[1].abs() <= 25.0);
        assert_eq!(blob.place[2], 0.0);
        assert_eq!(blob.velocity, [0.0; 3]);
        assert!((1.0..=5.0).contains(&blob.size) && blob.frame < 4);
        assert!((0.0..=std::f32::consts::TAU).contains(&blob.angle));
    }
    // About the whole of ± 25, turned every way, of every frame.
    let blobs = &splashes.system.particles;
    assert!(blobs.iter().any(|blob| blob.place[0].abs() > 12.0));
    assert!(blobs.iter().any(|blob| blob.place[1].abs() > 12.0));
    assert!(blobs.iter().any(|blob| blob.angle < 2.0) && blobs.iter().any(|b| b.angle > 4.0));
    assert!((0..4).all(|frame| blobs.iter().any(|blob| blob.frame == frame)));
    assert!(!splashes.done());
    // At 1.1 s exactly none falls: two runs of 0.55 s drop as many as three.
    let fallen_by = |runs: usize| {
        let mut dice = Rng::of(4, 2, 9);
        let mut splashes = Splashes::new([1.0; 3]);
        splashes.system = System::at_factor(100, 1.0);
        for _ in 0..runs {
            splashes.update(0.55, &mut dice);
        }
        splashes.system.particles.len()
    };
    // The first at once, then one every 0.04 s after it.
    assert!(fallen_by(2) > 10, "{}", fallen_by(2));
    assert_eq!(fallen_by(2), fallen_by(3));
    // Whole in its blood until its last 36 parts, then fading.
    assert_eq!(splashes.ramp.at(255.0), [170.0 / 255.0, 0.0, 0.0, 1.0]);
    assert_eq!(splashes.ramp.at(40.0)[3], 1.0);
    let fading = splashes.ramp.at(18.0)[3];
    assert!(fading > 0.3 && fading < 0.7, "{fading}");
    // The first lies 12.75 s; the last falls at 1.1 s and is gone by 13.9 s.
    for _ in 0..120 {
        splashes.update(0.1, &mut dice);
    }
    assert!(splashes.system.particles.len() < all && !splashes.done());
    for _ in 0..10 {
        splashes.update(0.1, &mut dice);
    }
    assert!(splashes.done());
}

#[test]
fn the_effect_33_puts_an_aura_of_its_whole_values_colour_over_the_head() {
    let colours = [-1, 0, 1, 2, 3, 4, 5, 6].map(power_aura);
    assert_eq!(
        colours,
        [
            None,
            Some(0xFF30_3030),
            Some(0xFF30_0000),
            Some(0xFF00_3000),
            Some(0xFF00_0030),
            Some(0xFF00_3030),
            Some(0xFFFF_8030),
            None
        ]
    );
    // At 0 ms both quads of the half side 20, unturned.
    assert_eq!(aura_quads(0), [(20.0, 0.0), (20.0, -0.0)]);
    // A quarter of the pulse on, the largest, 21; the first turned twice as far as the
    // second the other way.
    let [(half, first), (other, second)] = aura_quads(512);
    assert!((half - 21.0).abs() < 1e-4 && half == other);
    assert!((first - 0.0625).abs() < 1e-6 && (second + 0.03125).abs() < 1e-6);
    // Three quarters on, the smallest, 19; the time wraps at 65,536 ms.
    assert!((aura_quads(1536)[0].0 - 19.0).abs() < 1e-4);
    assert_eq!(aura_quads(65_536 + 512), aura_quads(512));
    assert!((aura_quads(65_535)[0].1 - 65_535.0 / 8192.0).abs() < 1e-3);
}

#[test]
fn a_level_up_flares_gold_on_a_hero_dark_gold_on_a_follower_and_red_on_a_creature() {
    let colours = [Riser::Hero, Riser::Follower, Riser::Creature].map(Riser::colour);
    assert_eq!(colours, [0xFFD0_A527, 0xFFC0_9517, 0xFFC0_2020]);
    assert_eq!(Riser::of(true, false), Riser::Hero);
    assert_eq!(Riser::of(false, true), Riser::Follower);
    assert_eq!(Riser::of(false, false), Riser::Creature);
    // The hero's sparks are a statue's power-up's gold, (208, 165, 39).
    let mut dice = Rng::of(4, 2, 9);
    let burst = vertex_sparks(&[[0.0; 3]], Riser::Hero.colour(), &mut dice);
    assert_eq!(
        burst.ramp.at(0.0),
        [208.0 / 255.0, 165.0 / 255.0, 39.0 / 255.0, 1.0]
    );
}

#[test]
fn the_force_of_hell_rains_sparks_along_its_blade_for_its_seconds() {
    let mut dice = Rng::of(6, 3, 8);
    let mut force = ForceOfHell::new(2.0);
    let blade = [[0.0, 0.0, 40.0], [0.0, 30.0, 70.0]];
    let dt = 0.01;
    let (mut lived, mut most, mut after) = (0.0_f32, 0, 0);
    while !force.done() {
        force.update(dt, Some(blade), &mut dice);
        lived += dt;
        most = most.max(force.system.particles.len());
        // Past its seconds it goes on while a spark lives, its line with it.
        if lived > 2.0 && !force.done() {
            after += 1;
        }
        assert!(lived < 5.0);
    }
    assert!((80..=86).contains(&after), "{after}");
    // About 85 alive at once (100 a second, 0.85 s each); its last gone 0.85 s after its
    // seconds.
    assert!((80..=90).contains(&most), "{most}");
    assert!((lived - 2.85).abs() < 0.03, "{lived}");
    // Its line: a bead every 2 units along the blade, 21 along its 42.
    let beads = FORCE_LINE.points(blade[0], blade[1]).len();
    assert_eq!(beads, 21);
    assert!((ForceOfHell::colour(255.0)[3] - 1.0).abs() < 1e-6);
    for _ in 0..100 {
        assert!((3.0..=4.0).contains(&ForceOfHell::bead_half(&mut dice)));
    }
    // A spark's trail is the bats' of its layer, its dots shrinking from 0.62 by 0.03: a
    // spark 0.05 s old leaves five.
    let spark = Particle {
        place: [0.0, 0.0, 50.0],
        velocity: [10.0, 0.0, 0.0],
        buoyancy: 60.0,
        size: 0.65,
        life: 240.0,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [1.0; 3],
    };
    let trail = ForceOfHell::trail(&spark);
    assert_eq!(
        trail,
        spark_trail(
            &spark,
            &Layer {
                life: -300.0,
                ..Layer::default()
            }
        )
    );
    assert_eq!(trail.len(), 5);
    assert!((trail[0].1 - 0.63).abs() < 1e-6 && (trail[4].1 - 0.51).abs() < 1e-6);
    assert!((trail[0].0[0] + 0.1).abs() < 1e-5);
}

#[test]
fn a_system_emits_its_first_particle_at_once_and_the_others_by_its_moment() {
    let blocks = [Block {
        size: spread(5.0, 0.0),
        offset: spread([1.0, 2.0, 3.0], [0.0; 3]),
        interval: 0.05,
        ..Block::default()
    }];
    let layers = [Layer {
        life: -100.0,
        ..Layer::default()
    }];
    let mut dice = crate::spawning::Rng::of(1, 2, 3);
    let mut system = System::at_factor(10, 1.0);
    // At its first call, one at once at its place and its block's offset, unaged.
    system.clock = 0.0144;
    system.emit_along(&blocks, &layers, 10, [10.0, 0.0, 0.0], &mut dice);
    assert_eq!(system.particles.len(), 1);
    assert_eq!(system.particles[0].place, [11.0, 2.0, 3.0]);
    assert_eq!(system.particles[0].life, 255.0);
    // The next a whole interval after that call, not after the clock's 0.
    system.clock = 0.0640;
    system.emit(&blocks, &layers, 10, &mut dice);
    assert_eq!(system.particles.len(), 1);
    system.clock = 0.0650;
    system.emit(&blocks, &layers, 10, &mut dice);
    assert_eq!(system.particles.len(), 2);
    assert!(system.particles[1].life < 255.0);
    // With no room none, and it tries again at its next call.
    let mut full = System::at_factor(0, 1.0);
    full.clock = 0.5;
    full.emit(&blocks, &layers, 0, &mut dice);
    assert!(full.particles.is_empty());
    full.emit(&blocks, &layers, 1, &mut dice);
    assert_eq!(full.particles.len(), 1);
    // A first call at the clock's 0 leaves its moment 0, and the next emits at once again; but
    // not a call at the clock 0 again, as a frame of no time makes it.
    let mut early = System::at_factor(10, 1.0);
    early.emit(&blocks, &layers, 10, &mut dice);
    early.emit(&blocks, &layers, 10, &mut dice);
    assert_eq!(early.particles.len(), 1);
    early.clock = 0.01;
    early.emit(&blocks, &layers, 10, &mut dice);
    assert_eq!(early.particles.len(), 2);
    early.emit(&blocks, &layers, 10, &mut dice);
    assert_eq!(early.particles.len(), 2);
}

#[test]
fn a_full_system_owes_the_particles_it_holds_back_and_its_pre_age_spins_none() {
    let blocks = [Block {
        size: spread(5.0, 0.0),
        velocity: spread([1.0, 0.0, 0.0], [0.0; 3]),
        interval: 0.125,
        ..Block::default()
    }];
    let layers = [Layer {
        life: -1.0,
        ..Layer::default()
    }];
    let mut dice = crate::spawning::Rng::of(1, 2, 3);
    let mut system = System::at_factor(2, 1.0);
    // The first at 0.125, the second at 0.25 fills its two slots, and none at 0.375.
    for clock in [0.125, 0.25, 0.375] {
        system.clock = clock;
        system.emit(&blocks, &layers, 2, &mut dice);
    }
    assert_eq!(system.particles.len(), 2);
    // A slot freed, the call at 0.5 emits the one owed of the moment 0.375, aged 0.125; the
    // one of 0.5 is owed still, and comes at the next call with room, unaged.
    system.particles.remove(0);
    system.clock = 0.5;
    system.emit(&blocks, &layers, 2, &mut dice);
    assert_eq!(system.particles.len(), 2);
    assert_eq!(system.particles[1].place[0], 0.125);
    system.particles.remove(0);
    system.emit(&blocks, &layers, 2, &mut dice);
    assert_eq!(system.particles.len(), 2);
    assert_eq!(system.particles[1].place[0], 0.0);
    // The pre-age turns the angle by the layer's rate alone, not by the particle's own spin.
    let spun = [Block {
        size: spread(5.0, 0.0),
        angle: spread(1.0, 0.0),
        spin: spread(10.0, 0.0),
        interval: 0.125,
        ..Block::default()
    }];
    let mut system = System::at_factor(10, 1.0);
    for clock in [0.125, 0.375] {
        system.clock = clock;
        system.emit(&spun, &layers, 10, &mut dice);
    }
    assert_eq!(system.particles.len(), 3);
    assert!(
        system
            .particles
            .iter()
            .all(|p| p.angle == 1.0 && p.spin == 10.0)
    );
}

#[test]
fn a_moving_full_systems_owed_particles_lie_on_the_way_it_lags_behind_on() {
    // docs/re/effects.md, "The emission": the `i`-th of a call at `i·I/(t − t₀)` of the way from
    // the last point to the present one, the last point moved by those emitted alone.
    let blocks = [Block {
        size: spread(5.0, 0.0),
        interval: 0.125,
        ..Block::default()
    }];
    let layers = [Layer::default()];
    let mut dice = crate::spawning::Rng::of(1, 2, 3);
    let mut system = System::at_factor(2, 1.0);
    // Straight along x from 0 at 100 a second: the first at 0.1 at once, the second at 0.225 at
    // 22.5, and the system full at 0.5.
    let at = |t: f32| [100.0 * t, 0.0, 0.0];
    for clock in [0.1, 0.25, 0.5] {
        system.clock = clock;
        system.emit_along(&blocks, &layers, 2, at(clock), &mut dice);
    }
    let xs = |system: &System| {
        system
            .particles
            .iter()
            .map(|p| p.place[0])
            .collect::<Vec<_>>()
    };
    assert_eq!(xs(&system), [10.0, 22.5]);
    // A slot freed at 0.6, the one owed of the moment 0.35 lies where the system stood then, a
    // third of the way from 22.5 to 60, not at the frame's start; the next owed of 0.475 at 0.7.
    system.particles.remove(0);
    system.clock = 0.6;
    system.emit_along(&blocks, &layers, 2, at(0.6), &mut dice);
    assert!((xs(&system)[1] - 35.0).abs() < 1e-3, "{:?}", xs(&system));
    system.particles.remove(0);
    system.clock = 0.7;
    system.emit_along(&blocks, &layers, 2, at(0.7), &mut dice);
    assert!((xs(&system)[1] - 47.5).abs() < 1e-3, "{:?}", xs(&system));
}

#[test]
fn a_moving_segments_owed_particles_lie_across_the_segment_of_their_moment() {
    // docs/re/effects.md, "The emission between two points": two last points, each moved as the
    // one point of `0x764760`, and each particle at a roll along the segment between them.
    let blocks = [Block {
        size: spread(5.0, 0.0),
        interval: 0.125,
        ..Block::default()
    }];
    let layers = [Layer::default()];
    let mut dice = crate::spawning::Rng::of(4, 5, 6);
    let mut system = System::at_factor(2, 1.0);
    // A segment 10 long across y, sweeping along x at 100 a second.
    let at = |t: f32| [[100.0 * t, 0.0, 0.0], [100.0 * t, 10.0, 0.0]];
    for clock in [0.1, 0.25, 0.5] {
        system.clock = clock;
        system.emit_along_segment(&blocks, &layers, 2, at(clock), &mut dice);
    }
    system.particles.remove(0);
    system.clock = 0.6;
    system.emit_along_segment(&blocks, &layers, 2, at(0.6), &mut dice);
    let [x, y, _] = system.particles[1].place;
    assert!(
        (x - 35.0).abs() < 1e-3 && (0.0..=10.0).contains(&y),
        "{x} {y}"
    );
}

#[test]
fn a_systems_way_holds_through_a_call_with_none_owed_and_starts_where_it_stands_after_a_load() {
    let blocks = [Block {
        size: spread(5.0, 0.0),
        interval: 0.1,
        ..Block::default()
    }];
    let layers = [Layer::default()];
    let mut dice = crate::spawning::Rng::of(7, 8, 9);
    let mut system = System::at_factor(3, 1.0);
    let xs = |system: &System| {
        system
            .particles
            .iter()
            .map(|p| p.place[0])
            .collect::<Vec<_>>()
    };
    // The first at 0, then a second call at the same moment owes none and leaves the way at 0,
    // so the one owed at 0.2 lies at its whole share of the way to 10.
    for (clock, x) in [(0.1, 0.0), (0.1, 10.0), (0.2, 10.0)] {
        system.clock = clock;
        system.emit_along(&blocks, &layers, 3, [x, 0.0, 0.0], &mut dice);
    }
    assert_eq!(xs(&system), [0.0, 10.0]);
    // Loaded from a save without its way: it takes where it stands at its first call, 20 at 0.25,
    // and the one owed of 0.3 lies halfway from there to 40 at 0.4.
    system.way = None;
    for (clock, x) in [(0.25, 20.0), (0.4, 40.0)] {
        system.clock = clock;
        system.emit_along(&blocks, &layers, 3, [x, 0.0, 0.0], &mut dice);
    }
    assert!((xs(&system)[2] - 30.0).abs() < 1e-3, "{:?}", xs(&system));
}

#[test]
fn the_dwarfs_fires_and_smoke_and_a_claws_glows_end_at_their_moments() {
    let mut dice = Rng::of(3, 1, 4);
    let mut flamer = DwarfFireSight::new(DwarfFire::Flamer, 1.0);
    let muzzle = ([0.0, 0.0, 60.0], [1.0, 0.0, 0.0]);
    // At its flames' end it makes none, and its smoke begins.
    flamer.update(flamer.until, muzzle, &mut dice);
    assert!(flamer.system.particles.is_empty() && !flamer.lit());
    assert_eq!(flamer.smoke.particles.len(), 1);
    // At its smoke's end, 6.25 s, it makes no more: its last emission stays its first puff's.
    flamer.update(3.0, muzzle, &mut dice);
    assert_eq!(flamer.smoke.last, flamer.until);
    // The cannon's flash makes none at its end.
    let mut shot = DwarfFireSight::new(DwarfFire::Shoot, 1.0);
    shot.update(shot.until, muzzle, &mut dice);
    assert!(shot.system.particles.is_empty());
    let until = vamp_claws_until(1039).unwrap_or_else(|| unreachable!());
    let mut claw = VampClaw::new(1039).unwrap_or_else(|| unreachable!());
    claw.update(until, [0.0; 3], &mut dice);
    assert!(claw.system.particles.is_empty());
}

#[test]
fn the_detail_stretches_the_emitters_intervals() {
    assert_eq!([0, 1, 2, 3].map(interval_factor), [2.2, 1.5, 1.0, 1.0]);
    let blocks = [Block {
        size: spread(5.0, 0.0),
        interval: 0.125,
        ..Block::default()
    }];
    let layers = [Layer::default()];
    let emitted = |factor: f32| {
        let mut system = System::at_factor(100, factor);
        let mut dice = crate::spawning::Rng::of(1, 2, 3);
        for clock in [0.5, 1.5] {
            system.clock = clock;
            system.emit(&blocks, &layers, 100, &mut dice);
        }
        system.particles.len()
    };
    // The first at once, then every 0.125 s at the detail 2, every 0.1875 s at 1, every
    // 0.275 s at 0.
    assert_eq!(
        [2, 1, 0].map(|detail| emitted(interval_factor(detail))),
        [1 + 8, 1 + 5, 1 + 3]
    );
}

#[test]
fn a_burst_kept_reads_back_whole() {
    let burst = Burst {
        texture: "PARTICLE_GLOW01",
        grid: 2,
        blend: Blend::Over,
        layer: Layer {
            life: -150.0,
            ..Layer::default()
        },
        ramp: Ramp::new([1.0, 0.5, 0.25, 1.0], &[([0.0, 0.0, 0.0, 0.0], 200)]),
        particles: vec![Particle {
            place: [1.0, 2.0, 3.0],
            velocity: [0.5; 3],
            buoyancy: 0.1,
            size: 4.0,
            life: 120.0,
            angle: 0.3,
            spin: 0.2,
            layer: 0,
            frame: 1,
            colour: [0.9, 0.8, 0.7],
        }],
        ground: Some(5.0),
        light: 100.0,
        tinted: true,
        trail: false,
        stream: Some(Stream {
            block: Block {
                size: Spread {
                    value: 3.0,
                    spread: 1.0,
                },
                velocity: Spread {
                    value: [1.0, 2.0, 3.0],
                    spread: [0.5; 3],
                },
                interval: 0.01,
                ..Block::default()
            },
            until: 0.5,
            count: 40,
        }),
    };
    let bytes = postcard::to_stdvec(&burst).unwrap();
    let back: Burst = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(back, burst);
    // Its texture's name is one copy, the same at each load.
    let again: Burst = postcard::from_bytes(&bytes).unwrap();
    assert!(std::ptr::eq(back.texture, again.texture));
    assert!(std::ptr::eq(
        statics::intern("PARTICLE_GLOW01"),
        back.texture
    ));
    // A ramp kept short reads back padded with none.
    let short = postcard::to_stdvec(&vec![[1.0_f32; 4]; 3]).unwrap();
    let ramp: Ramp = postcard::from_bytes(&short).unwrap();
    assert_eq!(&ramp.0[..3], &[[1.0; 4]; 3]);
    assert_eq!(ramp.0[3], [0.0; 4]);
}

#[test]
fn a_system_kept_reads_back_with_its_clocks() {
    let mut system = System::at_factor(4, 1.5);
    system.clock = 2.5;
    system.particles.push(Particle {
        place: [0.0; 3],
        velocity: [0.0; 3],
        buoyancy: 0.0,
        size: 1.0,
        life: 50.0,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [1.0; 3],
    });
    let bytes = postcard::to_stdvec(&system).unwrap();
    let back: System = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(back, system);
}

#[test]
fn a_laser_segment_tells_its_variant() {
    assert_eq!(LaserSegment::new(5, (2, 7)).variant(), 5);
    assert_eq!(LaserSegment::new(1, (0, 1)).variant(), 1);
}

#[test]
fn an_explosion_tells_whether_a_traps() {
    let mut dice = crate::spawning::Rng::of(1, 2, 3);
    assert!(Explosion::new(true, &mut dice).trap());
    assert!(!Explosion::new(false, &mut dice).trap());
}

#[test]
fn a_streak_laid_on_the_clip_in_play_takes_its_seconds_truncated_or_one() {
    // The clip's seconds to the millisecond, from 0 to 10 s.
    assert_eq!(streak_seconds(0.5), 0.5);
    assert_eq!(streak_seconds(1.2348), 1.234);
    assert_eq!(streak_seconds(0.0), 0.0);
    assert_eq!(streak_seconds(10.0), 10.0);
    // Out of order or longer than 10 s: one second.
    assert_eq!(streak_seconds(-0.25), 1.0);
    assert_eq!(streak_seconds(10.5), 1.0);
}

#[test]
fn the_starts_effects_of_passing_types_far_from_it_end_at_once() {
    // The add-on's start in 97,60, the temple door's spikes at the cell 695,2630 (10,41).
    let start = (97, 60);
    assert!(ends_at_start(start, (695, 2630), Some(1174)));
    // Within the 3 × 3 about the start, of a persistent type, or no effect at all: kept.
    assert!(!ends_at_start(
        start,
        (98 * 64 + 5, 61 * 64 + 5),
        Some(1174)
    ));
    assert!(!ends_at_start(start, (96 * 64, 59 * 64), Some(1174)));
    assert!(!ends_at_start(start, (695, 2630), Some(1175)));
    assert!(!ends_at_start(start, (695, 2630), None));
    // Two sectors off along either axis is outside.
    assert!(ends_at_start(start, (99 * 64, 60 * 64), Some(891)));
    assert!(ends_at_start(start, (97 * 64, 62 * 64), Some(891)));
}

#[test]
fn a_spread_of_three_axes_rolls_each_about_its_value() {
    let value = spread([10.0, -20.0, 30.0], [4.0, 8.0, 0.0]);
    let signed = QUARTER * 2.0 - 1.0;
    let rolled = spread_3(value, &mut Quarter);
    let expected = [10.0 + 4.0 * signed, -20.0 + 8.0 * signed, 30.0];
    assert!(
        rolled
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );
}

#[test]
fn deep_lava_bursts_below_three_tenths_of_a_hundred() {
    assert!(lava_bursts(&mut Ends(false)));
    assert!(!lava_bursts(&mut Ends(true)));
}

#[test]
fn the_rolled_angles_of_rings_helices_and_tongues_are_their_shares_of_a_turn() {
    let tau = std::f32::consts::TAU;
    // The script's ring: each spark on its ring and turned at its share of a turn.
    let ring = generic_ring(RISING_RING, 0xFFFF_FFFF, &mut Quarter).unwrap();
    let first = &ring.particles[0];
    assert!(same_turn(
        first.place[1].atan2(first.place[0]),
        QUARTER * tau
    ));
    assert!(same_turn(first.angle, QUARTER * tau));
    // The beacon's and the confusion's helices start again at their share of a turn.
    let mut beacon = Beacon::new(&mut Ends(false));
    for _ in 0..34 {
        beacon.update(0.1, &mut Quarter);
    }
    let [flat, _] = beacon.helix();
    let [inner, _] = flat[0];
    assert!(same_turn(inner[1].atan2(inner[0]), QUARTER * tau));
    let mut confusion = ConfusionCircle::new(&mut Ends(false));
    for _ in 0..67 {
        confusion.update(0.1, &mut Quarter);
    }
    let [flat, _] = confusion.helix();
    let [inner, _] = flat[0];
    assert!(same_turn(inner[1].atan2(inner[0]), QUARTER * tau));
    // The trampling's tongues stand at their share of the whole circle, the mines' sign's of
    // its arc of the mines left.
    let mut floops = HorseFloops::new();
    floops.update(0.05, true, &mut Quarter);
    let p = floops.system.particles[0].place;
    assert!(same_turn(p[1].atan2(p[0]), QUARTER * tau));
    let mut sign = MineSign::new();
    sign.update(0.05, 0.5, &mut Quarter);
    let p = sign.system.particles[0].place;
    assert!(same_turn(p[1].atan2(p[0]), 0.5 * QUARTER * tau));
}

#[test]
fn a_burning_lights_burst_stands_at_its_rolled_point_and_rolls_its_next_timer() {
    let mut light = BurningLight::new(3.0, 50.0);
    light.update(0.05, [0.0, 0.0, 50.0], &mut Quarter);
    // Its point: `20·U − 10` high, `2·s·U − s` along `y` and `x`, `s` half its creature's size.
    let across = 2.0 * 25.0 * QUARTER - 25.0;
    let [x, y, z] = light.system.particles[0].place;
    assert!((x - across).abs() < 1e-3 && (y - across).abs() < 1e-3);
    assert!((z - (50.0 + 20.0 * QUARTER - 10.0)).abs() < 1e-3);
    // Its next burst after `0.01 + 0.19·U` s (0.0575): not in the next frame, in the one after.
    assert_eq!(light.system.particles.len(), 30);
    light.update(0.05, [0.0, 0.0, 50.0], &mut Quarter);
    assert_eq!(light.system.particles.len(), 30);
    light.update(0.05, [0.0, 0.0, 50.0], &mut Quarter);
    assert_eq!(light.system.particles.len(), 60);
}

#[test]
fn the_greeds_light_leaps_to_its_rolled_point_of_the_sparks_block() {
    let mut greed = Greed::new(3.0);
    greed.update(0.05, &mut Quarter);
    let signed = QUARTER * 2.0 - 1.0;
    let expected = [18.0 * signed, 18.0 * signed, -15.0 + 20.0 * signed];
    let light = greed.light_point();
    assert!(
        light
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-3),
        "{light:?}"
    );
}

#[test]
fn a_demons_death_ray_starts_again_once_it_passes_its_rolled_length() {
    let mut death = DemonDeath::new(&mut Ends(true));
    death.update(2.0, &mut Ends(true));
    // Holding, a ray grows by 15 a second and starts again past `30 + 20·U`, 50 at the highest.
    death.rays[1].1 = 48.5;
    death.rays[2].1 = 49.5;
    death.update(0.1, &mut Ends(true));
    assert_eq!(death.rays[1].1, 50.0);
    assert_eq!(death.rays[2].1, 0.0);
}

#[test]
fn the_rolled_steps_of_bolts_and_sparks_are_their_shares_of_their_ranges() {
    // A summoning's bolts: each point a step of `60·U − 30` and `20·U − 10` on along each axis.
    let summon = BigSummon::new([1.0; 3], false, &mut Quarter);
    let bolt = summon.bolts(&mut Quarter)[0];
    let d = (60.0 * QUARTER - 30.0) + 20.0 * QUARTER - 10.0;
    for n in 1..bolt.len() {
        for k in 0..3 {
            assert!((bolt[n][k] - bolt[n - 1][k] - d).abs() < 1e-3, "{bolt:?}");
        }
    }
    // A chain lightning's ends: `16·U − 8` across, whole at its middle.
    let chain = ChainBolt::new(60.0, &mut Quarter);
    let across = 16.0 * QUARTER - 8.0;
    assert!(
        chain.segments[0]
            .far
            .iter()
            .all(|v| (v - across).abs() < 1e-3)
    );
    // A teleport's spark loosed flies out at `10·(U + 1)` a second.
    let mut sight = TeleportSight::new(1.0, &mut Quarter);
    sight.update(0.1, -1e6, &mut Quarter);
    let loosed = sight.sparks(&mut Quarter)[0].0;
    sight.update(0.1, -1e6, &mut Quarter);
    let flown = sight.sparks(&mut Quarter)[0].0;
    let d: f32 = (0..3)
        .map(|k| (flown[k] - loosed[k]).powi(2))
        .sum::<f32>()
        .sqrt();
    assert!((d - 10.0 * (QUARTER + 1.0) * 0.1).abs() < 1e-3, "{d}");
}

#[test]
fn a_pentagrams_sparks_lie_at_their_rolled_angles_on_its_ring() {
    let tau = std::f32::consts::TAU;
    // A point of its ring at the angle `θ`: `(r·sin θ, r·cos θ)`.
    let angle = |[x, y, _]: [f32; 3]| x.atan2(y);
    let mut pentagram = PentagramKiller::new(30.0);
    for _ in 0..30 {
        pentagram.update(1.0 / 30.0, false, &mut Quarter);
    }
    // Half drawn: the ring's sparks at `U·f·2π`, `f` its fade of 0.5.
    let sparks = pentagram.sparks(&mut Quarter);
    assert!(same_turn(angle(sparks[0]), QUARTER * 0.5 * tau));
    for _ in 0..31 {
        pentagram.update(1.0 / 30.0, false, &mut Quarter);
    }
    // Armed: after the ring's 160, each comet's `i`th spark `U·i/30` on from its head.
    let sparks = pentagram.sparks(&mut Quarter);
    assert!(same_turn(angle(sparks[190]) - angle(sparks[160]), QUARTER));
}

#[test]
fn a_shield_wall_and_a_domination_live_past_their_growth_to_their_seconds_and_a_second_more() {
    // Run by `dt` until done, at most 10 s: how long it lived.
    let lived = |mut done: Box<dyn FnMut(f32) -> bool>| {
        let mut clock = 0.0;
        for _ in 0..1000 {
            if done(0.01) {
                break;
            }
            clock += 0.01;
        }
        clock
    };
    for (seconds, life) in [(0.4, 2.0), (3.0, 4.0)] {
        assert_eq!(ShieldWall::life(seconds), life);
        assert_eq!(Domination::life(seconds), life);
        let mut wall = ShieldWall::new(seconds);
        let walls = lived(Box::new(move |dt| {
            wall.update(dt);
            wall.done()
        }));
        let mut ring = Domination::new(seconds, 50.0);
        let rings = lived(Box::new(move |dt| {
            ring.update(dt);
            ring.done()
        }));
        assert!((walls - life).abs() < 0.03, "{seconds}: {walls}");
        assert!((rings - life).abs() < 0.03, "{seconds}: {rings}");
    }
}
