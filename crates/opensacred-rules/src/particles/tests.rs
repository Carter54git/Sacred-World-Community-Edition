#[test]
fn the_heroic_courages_pulse_runs_out_across_its_rings_and_the_dagger_stares_rays_swell() {
    assert!(GladRings::new(1014, 40.0).is_none());
    let mut courage = GladRings::new(1015, 40.0).unwrap();
    let dim = [32.0 / 255.0, 32.0 / 255.0, 128.0 / 255.0, 1.0];
    // At the making the glow and the inner ring at the entry 0, dim, and each ring outside
    // 40 entries behind the one within it, back round the ramp: the second at 216, dim, the
    // third at 176, in the pulse's fall.
    let made = courage.courage().unwrap();
    assert_eq!([made[0], made[1], made[5]], [dim; 3]);
    assert_eq!(made[2], courage_entry(176));
    assert!(made[2][0] > dim[0]);
    assert!(courage.rays().is_empty());
    // At 1.28 s the inner ring and the glow at the pulse's peak, the second ring 0.4 s behind.
    assert!(courage.update(1.28));
    let colours = courage.courage().unwrap();
    let peak = [176.0 / 255.0, 176.0 / 255.0, 208.0 / 255.0, 1.0];
    assert_eq!((colours[0], colours[5]), (peak, peak));
    assert_eq!(colours[1], courage_entry(88));
    assert!(colours[1][0] > dim[0] && colours[1][0] < peak[0]);
    assert_eq!(colours[4], courage_entry(224));
    // A quarter of the way from the peak, cos π/4: (133, 133, 184), on either side of it.
    let quarter = [133.0 / 255.0, 133.0 / 255.0, 184.0 / 255.0, 1.0];
    assert_eq!([courage_entry(96), courage_entry(160)], [quarter; 2]);
    // At 1.0 s the inner ring at the entry 100, in the pulse's rise, the second at 60, dim.
    let mut early = GladRings::new(1015, 40.0).unwrap();
    early.update(1.0);
    let colours = early.courage().unwrap();
    assert_eq!(colours[1], dim);
    assert!(colours[0][0] > dim[0]);
    // The whole again every 2.56 s, and gone past its seconds.
    let mut again = GladRings::new(1015, 40.0).unwrap();
    again.update(2.56 + 1.28);
    assert_eq!(again.courage().unwrap()[0], peak);
    assert!(!courage.update(39.0));

    let mut stare = GladRings::new(1016, 40.0).unwrap();
    assert!(stare.courage().is_none());
    // At first the inner ring alone, at 0, black (`s` = sin π = 0).
    let rays = stare.rays();
    assert_eq!(rays.len(), 1);
    assert_eq!((rays[0].0, rays[0].1), (10.0, 50.0));
    assert!(rays[0].2[0] < 1e-6);
    // At 0.25 s all three, the first at 10 and brightest near there.
    stare.update(0.25);
    let rays = stare.rays();
    assert_eq!(rays.len(), 3);
    assert!((rays[0].0 - 20.0).abs() < 1e-4 && (rays[2].0 - 10.0).abs() < 1e-4);
    let s = (std::f32::consts::PI * 0.75_f32.powi(2)).sin();
    assert!((rays[0].2[0] - (128.0 * s).trunc() / 255.0).abs() < 1e-6);
    assert!((rays[0].2[1] - (96.0 * s).trunc() / 255.0).abs() < 1e-6);
    assert!((rays[0].2[2] - (32.0 * s).trunc() / 255.0).abs() < 1e-6);
    // Past 40 each goes back to 0; at 40 it stays.
    stare.update(0.8);
    assert!(stare.rays()[0].0 < 15.0);
    let mut whole = GladRings::new(1016, 40.0).unwrap();
    for _ in 0..4 {
        whole.update(0.25);
    }
    assert_eq!(whole.rays()[0].0, 50.0);
}

use super::*;

#[test]
fn a_footprint_lies_by_the_nature_and_the_type_and_turns_with_its_creature() {
    assert_eq!(Print::of(1), Some(Print::Desert));
    assert_eq!(Print::of(2), Some(Print::Snow));
    assert_eq!(Print::of(9), Some(Print::Ripple));
    assert_eq!(Print::of(10), Some(Print::Ripple));
    for nature in [0, 3, 4, 5, 6, 7, 8, 11, 15] {
        assert_eq!(Print::of(nature), None);
    }
    assert!((Print::Desert.seconds() - 8.333_333).abs() < 1e-4);
    assert!((Print::Ripple.seconds() - 5.0 / 7.0).abs() < 1e-6);
    // The horses lay them whatever their byte; the animals and the ghosts none.
    assert!(lays_footprints(4, 0x40));
    assert!(lays_footprints(0, 0));
    assert!(!lays_footprints(2, 0x40));
    assert!(!lays_footprints(11, 0));
    assert!(lays_footprints(10, 0x3F));
    // Along a grid axis the square leans toward the screen's level, 18.4°.
    let (forward, right) = footprint_axes([1.0, 0.0]).unwrap();
    let s10 = 10.0f32.sqrt();
    assert!((forward[0] - 3.0 / s10).abs() < 1e-6 && (forward[1] + 1.0 / s10).abs() < 1e-6);
    assert!((right[0] - 1.0 / s10).abs() < 1e-6 && (right[1] - 3.0 / s10).abs() < 1e-6);
    assert!((forward[0] * right[0] + forward[1] * right[1]).abs() < 1e-6);
    // Along a screen axis, the grid's diagonal, it does not.
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let (forward, _) = footprint_axes([half, half]).unwrap();
    assert!((forward[0] - half).abs() < 1e-6 && (forward[1] - half).abs() < 1e-6);
    assert_eq!(footprint_axes([0.0, 0.0]), None);
    // Askew: a facing of (0.6, 0.8) leans its axes (1.0, 1.8) and (−1.8, 1.0).
    let (forward, right) = footprint_axes([0.6, 0.8]).unwrap();
    let norm = 1.0f32.hypot(1.8);
    assert!((forward[0] - 1.0 / norm).abs() < 1e-6 && (forward[1] - 1.8 / norm).abs() < 1e-6);
    assert!((right[0] + 1.8 / norm).abs() < 1e-6 && (right[1] - 1.0 / norm).abs() < 1e-6);
    // 34 and 24 of the ground's screen units in world units.
    assert!((FOOTPRINT_SIDE - 34.0 * (5.0f32 / 8.0).sqrt()).abs() < 1e-3);
    assert!((FOOTPRINT_AHEAD - 24.0 * (5.0f32 / 8.0).sqrt()).abs() < 1e-3);
}

#[test]
fn the_renderers_wind_turns_once_a_day_and_carries_a_layers_particles() {
    let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
    // 1.2 along the models' `x` at midnight, 0.7 along `y` at 6:00, 0.2 against `x` at noon
    // and 0.7 against `y` at 18:00.
    assert!(near(renderer_wind(0), [1.2, 0.0, 0.0]));
    assert!(near(renderer_wind(360), [0.0, 0.699_65, 0.0]));
    assert!(near(renderer_wind(720), [-0.200_7, 0.0, 0.0]));
    assert!(near(renderer_wind(1080), [0.0, -0.701_04, 0.0]));
    // At 3:00: θ = 0.78555, k = 2·(0.5 − 180/1439) + 0.2 = 0.94983.
    assert!(near(renderer_wind(180), [0.671_49, 0.671_80, 0.0]));
    // A layer blown keeps its rates and takes the wind.
    let layer = Layer {
        buoyancy: -35.0,
        life: -200.0,
        ..Layer::default()
    };
    let blown = layer.blown([1.2, 0.0, 0.0]);
    assert_eq!(blown.wind, [1.2, 0.0, 0.0]);
    assert_eq!(blown.blown([0.0; 3]), layer);
    // A rising smoke (the buoyancy −35) drifts against it: 42 units a second each second.
    let mut system = System::new(1);
    system.particles.push(Particle {
        place: [0.0; 3],
        velocity: [0.0; 3],
        buoyancy: -35.0,
        size: 1.0,
        life: 255.0,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [1.0; 3],
    });
    system.update(1.0, &[blown]);
    let velocity = system.particles[0].velocity;
    assert!((velocity[0] + 42.0).abs() < 1e-3 && velocity[1].abs() < 1e-6);
}

#[test]
fn the_illusion_grows_in_casts_and_fades_over_twice_its_clip() {
    // `BDMN_CAST_MAGIC01`'s 8.9667 s at half speed.
    let life = illusion_life(8.9667);
    assert!((life - 17.9334).abs() < 1e-3);
    assert_eq!(illusion_grey(0.0, life), 0.0);
    // A third of the sine at 0.108 of its life: full from about 1.94 s to its last 1.94 s.
    assert_eq!(illusion_grey(1.0, life), 133.0 / 255.0);
    assert_eq!(illusion_grey(2.0, life), 1.0);
    assert_eq!(illusion_grey(life / 2.0, life), 1.0);
    assert_eq!(illusion_grey(life - 2.0, life), 1.0);
    assert!(illusion_grey(life - 1.0, life) < 1.0);
    // Floored to a 255th: 3·sin of 0.01 of π is 0.0942, 24.02 of 255.
    assert_eq!(illusion_grey(0.01 * life, life), 24.0 / 255.0);
    assert_eq!(illusion_grey(life + 1.0, life), 0.0);
    assert_eq!(illusion_grey(1.0, 0.0), 0.0);
    // It faces the screen's left a little downward: the models' `−x` and `+y`.
    let half = std::f32::consts::FRAC_1_SQRT_2;
    assert_eq!(ILLUSION_FRONT, [-half, half, 0.0]);
}

/// Dice that roll `0` alone, or the highest roll of 0 to 0x7FFF.
struct Ends(bool);

impl Dice for Ends {
    fn below(&mut self, n: u32) -> u32 {
        if self.0 { n.saturating_sub(1) } else { 0 }
    }
}

#[test]
fn a_particles_colour_rolls_each_byte_and_ors_it_into_the_word() {
    let byte = |b: f32| b / 255.0;
    let colour = |c: [f32; 3]| c.map(byte);
    // No spread: the colour itself, truncated to its bytes.
    let mut low = Ends(false);
    assert_eq!(
        rolled_colour(colour([100.0, 128.0, 240.0]), [0.0; 3], &mut low),
        colour([100.0, 128.0, 240.0])
    );
    // At the highest roll each byte its value plus its spread.
    let mut high = Ends(true);
    assert_eq!(
        rolled_colour(colour([128.0, 128.0, 240.0]), [byte(15.0); 3], &mut high),
        colour([143.0, 143.0, 255.0])
    );
    // A green above 255 sets the lowest bit of the red above it.
    assert_eq!(
        rolled_colour(
            colour([100.0, 250.0, 0.0]),
            [0.0, byte(16.0), 0.0],
            &mut high
        ),
        colour([101.0, 10.0, 0.0])
    );
    // A blue below 0 sets every byte above it.
    assert_eq!(
        rolled_colour(colour([10.0, 20.0, 0.0]), [0.0, 0.0, byte(16.0)], &mut low),
        colour([255.0, 255.0, 240.0])
    );
    // A block's spread of colour gives each particle its own.
    let block = Block {
        colour: spread(colour([128.0, 128.0, 240.0]), [byte(15.0); 3]),
        ..Block::default()
    };
    assert_eq!(
        born(&block, 0, &mut high).colour,
        colour([143.0, 143.0, 255.0])
    );
    assert_eq!(born(&Block::default(), 0, &mut high).colour, [1.0; 3]);
}

#[test]
fn the_persistent_fx_types_are_the_set_ups_list() {
    let kept: Vec<u32> = (768..=1181).filter(|&kind| persistent(kind)).collect();
    let mut want = vec![768, 771, 787, 795, 802];
    want.extend(810..=813);
    want.extend(827..=830);
    want.extend([832, 833, 841, 853, 854, 876, 879, 881, 882]);
    want.extend(884..=886);
    want.extend([889, 890]);
    want.extend(894..=900);
    want.extend([904, 939, 1160, 1161]);
    want.extend(1175..=1181);
    assert_eq!(kept, want);
    // The temple door's spikes, the scripts' field and the butterflies are not.
    assert!(!persistent(1174) && !persistent(891) && !persistent(873));
}

#[test]
fn a_bubble_prisons_cylinders_turn_and_its_last_rises_and_starts_again() {
    // Every roll the highest: each cylinder turned a whole turn, turning at 10, `3k` high; the
    // last turned anew, 0.02 high and turning at 11 (`0x79C860`, #2750).
    let mut dice = crate::spawning::Script::new(vec![32_767; 64]);
    let mut bubble = BubblePrison::new(&mut dice);
    assert_eq!(dice.taken(), 32);
    let tau = std::f32::consts::TAU;
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    for (k, (turn, height)) in (0_u8..).zip(bubble.cylinders()) {
        assert!(close(turn, tau), "{k}: {turn}");
        let high = if k == 9 { 0.02 } else { 3.0 * f32::from(k) };
        assert!(close(height, high), "{k}: {height}");
    }
    assert!(close(bubble.speeds[0], 10.0) && close(bubble.speeds[9], 11.0));
    // Half a second on: each turns by half its speed; the last rises to three times its
    // height and turns faster by 1.5 (`0x79C490`).
    bubble.update(0.5, &mut dice);
    let (turn, _) = bubble.cylinders().next().unwrap_or_default();
    assert!(close(turn, tau + 5.0));
    let (turn, height) = bubble.cylinders().last().unwrap_or_default();
    assert!(close(turn, tau + 5.5) && close(height, 0.06));
    assert!(close(bubble.speeds[9], 12.5));
    assert_eq!(dice.taken(), 32);
    // It rises past 150 and starts again, its rolls the highest: 0.03 high, a whole turn,
    // turning at 5; the others stand as they were.
    let rises = (1..=20).find(|_| {
        bubble.update(0.5, &mut dice);
        bubble.heights[9] < 0.05
    });
    assert_eq!(
        rises,
        Some(8),
        "0.06 times 3 a step passes 150 at the eighth"
    );
    assert!(close(bubble.heights[9], 0.03));
    assert!(close(bubble.turns[9], tau));
    assert!(close(bubble.speeds[9], 5.0));
    assert_eq!(dice.taken(), 35);
    assert!(close(bubble.heights[3], 9.0));
    // At 150 it rises on.
    bubble.heights[9] = 150.0;
    bubble.update(0.0, &mut dice);
    assert!(close(bubble.heights[9], 150.0));
    // Every roll the lowest: no turn, turning at 3 and the last at 1, on the ground.
    let mut low = crate::spawning::Script::new(vec![0; 32]);
    let bubble = BubblePrison::new(&mut low);
    assert!(
        bubble
            .cylinders()
            .all(|(turn, height)| turn == 0.0 && height < 0.03)
    );
    assert!(close(bubble.speeds[0], 3.0) && close(bubble.speeds[9], 1.0));
}

#[test]
fn a_bubble_prisons_cylinder_stands_its_sides_about_its_place() {
    // Unturned, its first side runs from 35 along y to its next point a twelfth round, 40
    // high, the texture's foot at v 1 (`0x79C380`).
    let sides: Vec<BubbleSide> = BubblePrison::sides(0.0, 10.0).collect();
    assert_eq!(sides.len(), 12);
    let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
    let (corners, uvs) = sides[0];
    assert!(close(corners[0], [0.0, 35.0, 10.0]), "{corners:?}");
    assert!(close(corners[1], [17.5, 30.311, 10.0]), "{corners:?}");
    assert!(close(corners[2], [17.5, 30.311, 50.0]), "{corners:?}");
    assert!(close(corners[3], [0.0, 35.0, 50.0]), "{corners:?}");
    let twelfth = 1.0 / 12.0;
    assert_eq!(
        uvs,
        [[0.0, 1.0], [twelfth, 1.0], [twelfth, 0.0], [0.0, 0.0]]
    );
    // The last side closes the round at u 1.
    let (corners, uvs) = sides[11];
    assert!(close(corners[1], [0.0, 35.0, 10.0]), "{corners:?}");
    assert!((uvs[1][0] - 1.0).abs() < 1e-6);
    // Turned a quarter, its first point lies at −35 along x.
    let (corners, _) = BubblePrison::sides(std::f32::consts::FRAC_PI_2, 0.0)
        .next()
        .unwrap_or_default();
    assert!(close(corners[0], [-35.0, 0.0, 0.0]), "{corners:?}");
}

#[test]
fn a_big_demons_death_grows_writhes_its_rays_and_fades() {
    let mut dice = Rng::of(0, 0, 9);
    let mut death = DemonDeath::new(&mut dice);
    // Its rays lean at most half a radian from the upright, the first starting at once.
    assert!(death.rays.iter().all(|(dir, _)| dir[2] > 0.75));
    assert_eq!(death.rays[0].1, 0.0);
    assert!(
        death.rays[1..]
            .iter()
            .all(|(_, l)| (-50.0..=-2.0).contains(l))
    );
    assert!((1.0..=2.0).contains(&death.scale));
    // No ray while it grows; its ball's middle slice its whole radius.
    for _ in 0..19 {
        death.update(0.1, &mut dice);
    }
    assert!(death.ribbon(0).is_empty());
    assert_eq!(death.light(), 190.0);
    death.update(0.1, &mut dice);
    death.update(0.1, &mut dice);
    assert_eq!(death.light(), 200.0);
    let glows = death.glows();
    assert_eq!(glows.len(), 15);
    let radius = death.clock.sin() * 10.0 + 100.0;
    assert!((glows[7].1 - radius).abs() < 1e-3 && glows[0].1.abs() < 1e-2);
    // The first ray reaches out once its length passes 1.3.
    for _ in 0..3 {
        death.update(0.1, &mut dice);
    }
    let ribbon = death.ribbon(0);
    assert!((2..=9).contains(&ribbon.len()), "{}", ribbon.len());
    assert_eq!(ribbon[1].1, 0.125);
    // It holds to 15 s and fades in 3.3 s more.
    for _ in 0..120 {
        death.update(0.1, &mut dice);
    }
    assert!(!death.done() && death.light() == 200.0);
    for _ in 0..50 {
        death.update(0.1, &mut dice);
    }
    assert!(death.done());
    assert_eq!(death.light(), 0.0);
}
use crate::spawning::Rng;

#[test]
fn a_strike_spills_its_classs_sparks_and_they_fall_and_go() {
    let mut dice = Rng::of(3, 4, 5);
    let mut burst = hit_sparks(Sparks::Sera, &mut dice);
    assert_eq!(burst.particles.len(), 151);
    assert_eq!(burst.texture, "PARTICLE_SPARK06");
    assert_eq!(
        hit_sparks(Sparks::Vamp, &mut dice).texture,
        "PARTICLE_GLOW07"
    );
    // Born blue (127, 127, 255), dying black.
    let born = burst.ramp.at(255.0);
    assert!((born[0] - 127.0 / 255.0).abs() < 1e-6 && (born[2] - 1.0).abs() < 1e-6);
    assert_eq!(burst.ramp.at(0.0), [0.0, 0.0, 0.0, 1.0]);
    let mut system = System::new(burst.particles.len());
    system.particles = std::mem::take(&mut burst.particles);
    let layers = [burst.layer];
    for _ in 0..20 {
        system.update(0.025, &layers);
    }
    // Half a second on, they have risen at most some 60 and come back down.
    assert!(system.particles.iter().all(|spark| spark.place[2] < 60.0));
    for _ in 0..40 {
        system.update(0.025, &layers);
    }
    assert!(system.particles.is_empty());
}

#[test]
fn a_guns_fire_is_two_crossed_flames_along_its_shot() {
    let quads = gunfire_quads();
    // The narrow flames reach 12.5 ahead and 2.5 behind, the wide ones 25 and 5.
    let reach = |quad: &GunfireQuad| {
        let ys = quad.corners.map(|corner| corner[1]);
        (
            ys.iter().copied().fold(f32::MAX, f32::min),
            ys.iter().copied().fold(f32::MIN, f32::max),
        )
    };
    assert_eq!(reach(&quads[0]), (-2.5, 12.5));
    assert_eq!(reach(&quads[3]), (-5.0, 25.0));
    // The first and third lie flat, the second and fourth upright.
    assert!(quads[0].corners.iter().all(|corner| corner[2] == 0.0));
    assert!(quads[1].corners.iter().all(|corner| corner[0] == 0.0));
    // The flame's tip, the texture's top, lies ahead.
    assert_eq!(quads[2].uvs[2][1], 0.0);
    assert_eq!(quads[2].corners[2][1], 25.0);
    assert!((quads[0].colour[1] - 176.0 / 255.0).abs() < 1e-6);
    assert_eq!(gunfire_scale(Some(1855)), 2.0);
    assert_eq!(gunfire_scale(Some(1856)), 0.7);
    assert_eq!(gunfire_scale(Some(1857)), 1.4);
    assert_eq!(gunfire_scale(Some(1481)), 1.0);
    let mut dice = Rng::of(1, 7, 2);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..64 {
        seen.insert(gunfire_texture(&mut dice));
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn a_shots_impact_sprays_red_along_the_shot_and_is_drawn_back() {
    let mut dice = Rng::of(5, 1, 9);
    let mut burst = shoot_impact([0.0, 2.0, 0.0], &mut dice);
    assert_eq!(burst.particles.len(), 200);
    assert_eq!(burst.texture, "particle_dots03");
    assert!(burst.tinted && burst.blend == Blend::Over);
    // Born opaque red, dying transparent.
    let born = burst.ramp.at(255.0);
    assert!((born[0] - 254.0 / 255.0).abs() < 1e-6 && born[3] == 1.0);
    assert!(burst.ramp.at(0.0)[3] < 0.01);
    let mean = burst.particles.iter().map(|p| p.velocity[1]).sum::<f32>() / 200.0;
    assert!((mean - 120.0).abs() < 10.0, "{mean}");
    let mut system = System::new(burst.particles.len());
    system.particles = std::mem::take(&mut burst.particles);
    let layers = [burst.layer];
    for _ in 0..10 {
        system.update_toward(0.025, &layers, [0.0; 3]);
    }
    // A quarter of a second on, the pull has slowed them along the shot.
    let mean = system.particles.iter().map(|p| p.velocity[1]).sum::<f32>()
        / f32::from(u16::try_from(system.particles.len()).unwrap_or(1));
    assert!(mean < 110.0, "{mean}");
    for _ in 0..20 {
        system.update_toward(0.025, &layers, [0.0; 3]);
    }
    assert!(system.particles.is_empty());
}

#[test]
fn a_goblin_balls_hit_cracks_for_two_seconds_and_a_miss_summons_once() {
    let mut dice = Rng::of(4, 2, 7);
    let mut hit = GoblinImpact::new(GoblinLanding::Hit);
    let mut most = 0;
    for _ in 0..39 {
        hit.update(0.05, &mut dice);
        most = most.max(hit.system.particles.len());
        assert!(!hit.done());
    }
    // A hundred a second living about a second.
    assert!((90..=105).contains(&most), "{most}");
    assert!(hit.system.particles.iter().all(|p| p.frame < 4));
    hit.update(0.05, &mut dice);
    assert!(hit.done());
    // Its cracks show over the first tenth of their life.
    assert_eq!(hit.ramp().at(255.0)[3], 0.0);
    assert_eq!(hit.ramp().at(245.0)[3], 1.0);
    assert_eq!(hit.ramp().at(200.0)[3], 0.0);

    assert_eq!(GoblinLanding::missed_by(127), GoblinLanding::Summons(1));
    assert_eq!(GoblinLanding::missed_by(143).summoned(), Some(142));
    assert_eq!(GoblinLanding::missed_by(144).summoned(), Some(145));
    assert_eq!(GoblinLanding::missed_by(127).summoned(), Some(76));
    // The god's child takes its wand, the others nothing.
    assert_eq!(GoblinLanding::summoned_wand(145), Some(1850));
    assert_eq!(GoblinLanding::summoned_wand(76), None);
    // Its creature comes as its turn passes π, some 0.31 s on.
    assert!((GOBLIN_SUMMONS - 0.314).abs() < 0.001);
    let mut miss = GoblinImpact::new(GoblinLanding::missed_by(127));
    for _ in 0..100 {
        miss.update(0.01, &mut dice);
    }
    assert!(!miss.done());
    // The streaks ring the circle of 15 about its place.
    let far = miss
        .system
        .particles
        .iter()
        .map(|p| p.place[0].hypot(p.place[1]))
        .fold(0.0_f32, f32::max);
    assert!((far - 15.0).abs() < 0.01, "{far}");
    for _ in 0..300 {
        miss.update(0.01, &mut dice);
    }
    assert!(miss.done());
    // The god's and the undead goblin mage's misses make no streaks.
    let mut quiet = GoblinImpact::new(GoblinLanding::missed_by(144));
    for _ in 0..70 {
        quiet.update(0.01, &mut dice);
    }
    assert!(quiet.system.particles.is_empty() && quiet.done());
}

#[test]
fn the_vampiresss_claws_glow_for_their_arts_time_and_her_bats_runes_fade() {
    assert_eq!(vamp_red().at(255.0), [1.0, 63.0 / 255.0, 63.0 / 255.0, 1.0]);
    assert_eq!(vamp_red().at(0.0), [0.0, 0.0, 0.0, 1.0]);
    assert!(VampClaw::new(1073).is_none());
    let mut dice = Rng::of(2, 9, 4);
    let mut claw = VampClaw::new(1039).unwrap_or_else(|| unreachable!());
    let mut most = 0;
    for step in 0..120 {
        let x = f32::from(u8::try_from(step).unwrap_or(0));
        claw.update(0.01, [x + 1.0, 0.0, 50.0], &mut dice);
        most = most.max(claw.system.particles.len());
        if claw.done() {
            // Its 0.7 s and the 0.3 s its last glow lives.
            assert!((97..=103).contains(&step), "{step}");
            break;
        }
    }
    assert!((28..=31).contains(&most), "{most}");
    assert!(claw.done());

    let mut bats = VampBats::new(&mut dice);
    assert_eq!(bats.system.particles.len(), 10);
    let runes = bats.runes();
    assert_eq!(runes.map(|rune| rune.half), [18.0, 30.0, 18.0, 30.0]);
    for _ in 0..50 {
        bats.update(0.01);
    }
    let runes = bats.runes();
    assert!((runes[0].turn - 1.0).abs() < 1e-4 && (runes[1].turn + 1.0).abs() < 1e-4);
    assert!((runes[0].colour[3] - 0.625).abs() < 1e-4);
    assert!((runes[2].colour[0] - 0.625).abs() < 1e-4 && runes[2].colour[3] == 1.0);
    // The sparks die about 1 s on, the runes cut off before they fade.
    for _ in 0..55 {
        bats.update(0.01);
    }
    assert!(bats.done());
}

#[test]
fn the_vampiresss_change_trails_its_ribbons_along_the_bones_way_till_its_clip_ends() {
    let mut dice = Rng::of(8, 3, 1);
    let ribbon = VampRibbon::new(VAMP_RIBBON_ANGLES[1], 1.0);
    let turned = ribbon.turned([10.0, 0.0, 5.0]);
    assert!(turned[0].abs() < 1e-5 && (turned[1] - 10.0).abs() < 1e-5 && turned[2] == 5.0);
    let mut ribbon = VampRibbon::new(0.0, 1.0);
    let mut frames = std::collections::HashSet::new();
    for step in 0..100_u8 {
        let x = f32::from(step);
        ribbon.update(0.01, [x + 1.0, 0.0, 100.0], &mut dice);
        assert!(ribbon.heads());
        for particle in &ribbon.system.particles {
            frames.insert(particle.frame);
        }
    }
    // A hundred a second, of the three blocks' frames, along the way.
    assert!(
        ribbon.system.particles.len() > 80,
        "{}",
        ribbon.system.particles.len()
    );
    assert_eq!(frames.len(), 3);
    let far = ribbon
        .system
        .particles
        .iter()
        .map(|p| p.place[0])
        .fold(0.0_f32, f32::max);
    assert!(far > 90.0, "{far}");
    // Its particles outlive its end by the life of its slowest layer at most (docs/re/effects.md,
    // "The Vampiress's casts").
    assert!((VampRibbon::outlives() - 1.7).abs() < 1e-6);
    for _ in 0..171 {
        ribbon.update(0.01, [100.0, 0.0, 100.0], &mut dice);
    }
    assert!(!ribbon.heads() && ribbon.done());
    // Born magenta, orange later, nothing at the last.
    let [first, _, third] = VampRibbon::ramps();
    assert_eq!(first.at(255.0), [0.996_09, 0.0, 0.277_34, 1.0].map(byte));
    assert!(first.at(100.0)[1] > 0.6);
    assert_eq!(first.at(0.0), [0.0; 4]);
    assert!(third.at(110.0)[1] > 0.9);
}

#[test]
fn a_sparks_trail_runs_back_along_its_fall() {
    let layer = VampBats::layer();
    let old = Particle {
        place: [0.0, 0.0, 50.0],
        velocity: [0.0, 0.0, -30.0],
        buoyancy: 180.0,
        size: 4.0,
        life: 100.0,
        angle: 0.0,
        spin: 0.0,
        layer: 0,
        frame: 0,
        colour: [1.0; 3],
    };
    let trail = spark_trail(&old, &layer);
    assert_eq!(trail.len(), 21);
    assert!((trail[0].1 - 0.63).abs() < 1e-6);
    // Back in time it was higher, and rising faster before.
    assert!(trail[0].0[2] > 50.0 && trail[20].0[2] > trail[10].0[2]);
    // A spark born a twentieth of a second ago has a shorter trail.
    let young = Particle {
        life: 255.0 - 250.0 * 0.05,
        ..old
    };
    assert_eq!(spark_trail(&young, &layer).len(), 5);
}

#[test]
fn a_plant_cage_runs_from_the_neck_to_its_base_and_grows_from_the_ground() {
    let mut dice = Rng::of(6, 6, 2);
    let mut cage = PlantCage::new(1.0, false, &mut dice);
    assert_eq!(cage.colour, PLANT_BLUE);
    assert!(cage.base.iter().all(|v| v.abs() <= 50.0) && cage.base[2] == 0.0);
    let to_base = [20.0, -10.0, -90.0];
    // At its start nothing shows; a twentieth of a second on, the ground's end alone.
    assert!(cage.dots(to_base).is_empty());
    for _ in 0..2 {
        cage.update(0.025);
    }
    assert!(!cage.grown());
    let dots = cage.dots(to_base);
    assert!(!dots.is_empty());
    assert!(
        dots.iter().all(|(at, _)| at[2] < -40.0),
        "the ground's end first"
    );
    for _ in 0..30 {
        cage.update(0.025);
    }
    // Grown: from the neck to the base, thin at the neck and thick at the ground.
    assert!(cage.grown());
    let dots = cage.dots(to_base);
    let (first, last) = (dots[0], dots[dots.len() - 1]);
    assert!(first.0.iter().all(|v| v.abs() < 1e-4) && (first.1 - 1.0).abs() < 1e-4);
    let near = dots
        .iter()
        .filter(|(at, _)| (at[0] - 20.0).abs() < 1.0 && (at[2] + 90.0).abs() < 1.0)
        .count();
    assert!(near > 0, "{last:?}");
    assert!((cage.glow() - 20.0).abs() < 1e-4);
    // It stands its second and sinks in 0.667 s.
    for _ in 0..40 {
        cage.update(0.025);
    }
    assert!(!cage.done());
    for _ in 0..30 {
        cage.update(0.025);
    }
    assert!(cage.done() && cage.grown());
}

#[test]
fn a_summoning_swells_and_bolts_as_its_creature_comes_and_ends_at_pi() {
    assert_eq!(summon_colour(5), [64.0 / 255.0, 1.0, 64.0 / 255.0]);
    assert_eq!(summon_colour(6), summon_colour(7));
    assert_eq!(summon_colour(127), [231.0 / 255.0, 73.0 / 255.0, 1.0]);
    let mut dice = Rng::of(7, 1, 3);
    let mut summon = BigSummon::new(summon_colour(5), true, &mut dice);
    assert_eq!(summon.runes()[0].colour[3], 0.0);
    let mut bolted = Vec::new();
    let mut widest = 0.0_f32;
    for step in 0..400_u16 {
        summon.update(0.01);
        if summon.bolts_show() {
            bolted.push(step);
        }
        for (corners, _) in summon.triangles() {
            widest = widest.max(
                corners[1][0]
                    .hypot(corners[1][1])
                    .hypot(corners[1][2] - 20.0),
            );
        }
        if summon.done() {
            // Its phase past 2π, 3.14 s on.
            assert!((312..=315).contains(&step), "{step}");
            break;
        }
    }
    assert!(summon.done());
    // The bolts from 1.45 to 1.7 s, the orbits out to 160.
    assert!(
        bolted.first().is_some_and(|&s| (143..=146).contains(&s)),
        "{bolted:?}"
    );
    assert!(
        bolted.last().is_some_and(|&s| (168..=170).contains(&s)),
        "{bolted:?}"
    );
    assert!(widest > 155.0 && widest <= 160.0, "{widest}");
    assert_eq!(summon.triangles().len(), 10);
    assert_eq!(summon.bolts(&mut dice).len(), 10);
    // A creature's has no runes.
    assert!(
        BigSummon::new(summon_colour(127), false, &mut dice)
            .runes()
            .is_empty()
    );
    // A frame longer than a second is skipped.
    let mut stalled = BigSummon::new(summon_colour(6), true, &mut dice);
    stalled.update(1.5);
    assert_eq!(stalled.clock, 0.0);
}

#[test]
fn a_healing_rises_from_a_ring_about_its_creature_and_ends_in_two_and_a_half_seconds() {
    let mut dice = Rng::of(9, 2, 4);
    let mut sight = HealingSight::new(&mut dice);
    assert_eq!(sight.system.particles.len(), 400);
    assert!(
        sight
            .system
            .particles
            .iter()
            .all(|p| { (p.place[0].hypot(p.place[1]) - 20.0).abs() < 1e-3 && p.buoyancy <= -10.0 })
    );
    for _ in 0..100 {
        sight.update(0.02);
    }
    // Two seconds on, risen and shrunk.
    assert!(
        sight
            .system
            .particles
            .iter()
            .all(|p| p.place[2] > 20.0 && p.size < 5.0)
    );
    for _ in 0..30 {
        sight.update(0.02);
    }
    assert!(sight.done());
    assert_eq!(
        healing_corners(true)[1],
        [1.0, 127.0 / 255.0, 127.0 / 255.0, 1.0]
    );
    assert_eq!(
        healing_corners(false)[0],
        [128.0 / 255.0, 128.0 / 255.0, 1.0, 1.0]
    );
    assert_eq!(ball_heal_level(3), 1);
    assert_eq!(ball_heal_level(22), 5);
}

#[test]
fn the_dwarfs_flamethrower_streams_its_flames_then_smokes_and_his_cannon_flashes() {
    let mut dice = Rng::of(5, 8, 1);
    let along = [1.0, 0.0, 0.0];
    let muzzle = [0.0, 0.0, 60.0];
    let mut flamer = DwarfFireSight::new(DwarfFire::Flamer, 1.2);
    let mut steps = 0_u32;
    let mut most = 0;
    while !flamer.done() && steps < 1000 {
        flamer.update(0.02, (muzzle, along), &mut dice);
        most = most.max(flamer.system.particles.len());
        steps += 1;
        if steps == 50 {
            // A second on, its flames run along the muzzle's axis, 200 a second.
            let far = flamer
                .system
                .particles
                .iter()
                .map(|p| p.place[0])
                .fold(0.0_f32, f32::max);
            assert!(far > 150.0 && far < 230.0, "{far}");
            assert!(flamer.lit());
        }
    }
    // About 333 a second living a second; its smoke till 6.25/1.2 s and its last puff.
    assert!((300..=360).contains(&most), "{most}");
    assert!(flamer.done() && !flamer.lit());
    let seconds = f32::from(u16::try_from(steps).unwrap_or(0)) * 0.02;
    assert!((6.2..=6.6).contains(&seconds), "{seconds}");
    let mut shot = DwarfFireSight::new(DwarfFire::Shoot, 1.2);
    let mut layers = std::collections::HashSet::new();
    for _ in 0..8 {
        shot.update(0.02, (muzzle, along), &mut dice);
        for particle in &shot.system.particles {
            layers.insert(particle.layer);
        }
    }
    assert!(!shot.lit());
    assert_eq!(layers.len(), 4);
    // Its streaks shoot 1500 a second along the shot.
    assert!(
        shot.system
            .particles
            .iter()
            .any(|p| p.layer == 3 && p.place[0] > 50.0)
    );
    while !shot.done() {
        shot.update(0.05, (muzzle, along), &mut dice);
    }
    assert!(shot.system.particles.is_empty());
    assert_eq!(DwarfFireSight::new(DwarfFire::Grenade, 2.0).until, 0.15);
}

#[test]
fn the_arts_streak_their_weapons_by_their_executors() {
    // The Gladiator's one hand, the others' both.
    assert_eq!(streak_hands(2, 1003), Some(StreakHands::One));
    assert_eq!(streak_hands(4, 1065), Some(StreakHands::Both));
    assert_eq!(streak_hands(4, 1067), Some(StreakHands::Both));
    assert_eq!(streak_hands(2, 1059), Some(StreakHands::One));
    assert_eq!(streak_hands(1, 1003), Some(StreakHands::Both));
    assert_eq!(streak_hands(1, 1071), Some(StreakHands::Both));
    for (executor, art) in [
        (1, 1013),
        (1, 1017),
        (1, 1020),
        (1, 1054),
        (1, 1069),
        (2, 1013),
        (2, 1054),
        (2, 1057),
        (3, 1000),
        (3, 1002),
        (5, 1061),
        (5, 1063),
        (6, 1073),
        (7, 1075),
        (8, 1078),
        (8, 1080),
        (9, 1091),
        (9, 1092),
    ] {
        assert!(streak_hands(executor, art).is_some(), "{executor} {art}");
    }
    // The kicks, the Seraphim's casts, the Gladiator's others, the Dark Elf's others, another
    // type.
    for (executor, art) in [
        (1, 1072),
        (2, 1060),
        (1, 1018),
        (1, 1019),
        (1, 1021),
        (2, 1010),
        (2, 1016),
        (1, 1057),
        (5, 1060),
        (5, 1064),
        (6, 1076),
        (8, 1081),
        (9, 1090),
        (9, 1093),
        (3, 1003),
        (4, 1064),
        (4, 1068),
        (4, 1042),
        (4, 1003),
        (0, 1003),
    ] {
        assert_eq!(streak_hands(executor, art), None, "{executor} {art}");
    }
    assert!(streaks_on(5) && streaks_on(33));
    assert!(!streaks_on(13) && !streaks_on(6) && !streaks_on(0));
}

#[test]
fn a_streaks_colour_is_its_class_and_a_creature_gladiators_its_weapons() {
    let blue = [128.0 / 255.0, 128.0 / 255.0, 1.0];
    let green = [128.0 / 255.0, 1.0, 128.0 / 255.0];
    let red = [1.0, 128.0 / 255.0, 128.0 / 255.0];
    let grey = [128.0 / 255.0; 3];
    assert_eq!(streak_colour(1, true, [0.0; 4]), blue);
    assert_eq!(streak_colour(2, true, [9.0, 0.0, 0.0, 5.0]), blue);
    assert_eq!(streak_colour(5, false, [0.0; 4]), green);
    assert_eq!(streak_colour(4, true, [0.0; 4]), [1.0, 1.0, 128.0 / 255.0]);
    assert_eq!(streak_colour(6, true, [0.0; 4]), red);
    assert_eq!(streak_colour(7, false, [0.0; 4]), red);
    assert_eq!(streak_colour(8, false, [0.0, 0.0, 0.0, 9.0]), blue);
    // A creature Gladiator's: poison, else magic, else fire, else grey.
    assert_eq!(streak_colour(2, false, [9.0, 1.0, 1.0, 1.0]), green);
    assert_eq!(
        streak_colour(2, false, [9.0, 1.0, 1.0, 0.0]),
        [64.0 / 255.0, 64.0 / 255.0, 1.0]
    );
    assert_eq!(streak_colour(2, false, [9.0, 1.0, 0.0, 0.0]), red);
    assert_eq!(streak_colour(2, false, [9.0, 0.0, 0.0, 0.0]), grey);
}

#[test]
fn a_streak_lays_a_pair_a_frame_for_its_seconds_and_each_fades_in_a_quarter_second() {
    let mut streak = WeaponStreak::new(0.09, [1.0; 3]);
    let at = |x: f32| [[x, 0.0, 0.0], [x, 0.0, 50.0]];
    for k in 0..6_u8 {
        streak.update(0.02, Some(at(f32::from(k))));
    }
    // Five frames within its 0.09 s, then none.
    let quads = streak.quads();
    assert_eq!(quads.len(), 4);
    let StreakQuad {
        corners,
        uvs,
        alphas,
    } = quads[0];
    assert_eq!(
        corners,
        [
            [4.0, 0.0, 0.0],
            [4.0, 0.0, 50.0],
            [3.0, 0.0, 50.0],
            [3.0, 0.0, 0.0]
        ]
    );
    assert_eq!(uvs, [[1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [1.0, 0.0]]);
    // The newest born 0.02 s ago at 255, aged 20; the one before 40.
    assert_eq!(
        alphas,
        [235.0 / 255.0, 235.0 / 255.0, 215.0 / 255.0, 215.0 / 255.0]
    );
    // Without the bones it lays none, and it ends 0.255 s after its last pair.
    let mut lost = WeaponStreak::new(1.0, [1.0; 3]);
    lost.update(0.02, None);
    assert!(lost.quads().is_empty() && !lost.done());
    let mut frames = 0;
    while !streak.done() && frames < 100 {
        streak.update(0.01, Some(at(9.0)));
        frames += 1;
    }
    assert_eq!(frames, 24);
    // Stopped, it makes no more.
    let mut stopped = WeaponStreak::new(5.0, [1.0; 3]);
    stopped.update(0.01, Some(at(0.0)));
    stopped.stop();
    stopped.update(0.01, Some(at(1.0)));
    assert!(stopped.quads().is_empty());
    stopped.update(0.3, Some(at(1.0)));
    assert!(stopped.done());
}

#[test]
fn a_teleport_opens_rises_puts_the_hero_and_closes_at_the_casts_rate() {
    let mut dice = Rng::of(3, 3, 8);
    let mut sight = TeleportSight::new(1.2, &mut dice);
    let mut arrival = None;
    let mut steps = 0_u32;
    while !sight.done() && steps < 2000 {
        let before = sight.arrived();
        if sight.update(0.01, -10.0, &mut dice) {
            arrival = Some(steps);
            // Arrived as its hold ends, not before (#4079).
            assert!(!before && sight.arrived());
        }
        steps += 1;
    }
    assert!(sight.arrived());
    // The hero at the arrival 3.35/1.2 = 2.8 s on, the sight over at 6.69/1.2 = 5.6 s, a run
    // later for each of the four stages that test their ends before they step on.
    let at = arrival.map(|s| f32::from(u16::try_from(s).unwrap_or(0)) * 0.01);
    assert!(at.is_some_and(|at| (2.78..=2.85).contains(&at)), "{at:?}");
    let end = f32::from(u16::try_from(steps).unwrap_or(0)) * 0.01;
    assert!((5.62..=5.7).contains(&end), "{end}");
    // At its full height, its ring's sparks lie 30 about it between 0 and 100 up.
    let mut sight = TeleportSight::new(1.0, &mut dice);
    for _ in 0..300 {
        sight.update(0.01, -10.0, &mut dice);
    }
    let sparks = sight.sparks(&mut dice);
    assert_eq!(sparks.len(), 500);
    let ringed: Vec<_> = sparks.iter().filter(|(_, half, _)| *half == 7.0).collect();
    assert!(ringed.iter().all(|(at, ..)| {
        (at[0].hypot(at[1]) - 30.0).abs() < 1e-3 && (0.0..=100.0).contains(&at[2])
    }));
    assert!(
        ringed.iter().any(|(at, ..)| at[2] > 90.0) && ringed.iter().any(|(at, ..)| at[2] < 10.0)
    );
    // Each star at a turn of its own over a whole turn, kept from frame to frame.
    let turns: Vec<f32> = sparks.iter().map(|&(_, _, turn)| turn).collect();
    assert!(turns.iter().all(|turn| (0.0..ROLLED_TURN).contains(turn)));
    assert!(turns.iter().any(|&turn| turn > 3.0) && turns.iter().any(|&turn| turn < 1.0));
    // Each spark on the ring in both frames keeps its turn.
    let before = sight.sparks.clone();
    sight.update(0.01, -10.0, &mut dice);
    let both: Vec<(f32, f32)> = before
        .iter()
        .zip(&sight.sparks)
        .filter(|(was, is)| was.loose.is_none() && is.loose.is_none())
        .map(|(was, is)| (was.turn, is.turn))
        .collect();
    assert!(both.len() > 450, "{}", both.len());
    assert!(both.iter().all(|(was, is)| was == is));
}

#[test]
fn a_teleports_loose_spark_takes_a_new_turn_as_it_comes_back_to_the_ring() {
    let mut dice = Rng::of(5, 1, 4);
    let mut sight = TeleportSight::new(1.0, &mut dice);
    let turn = sight.sparks[0].turn;
    sight.sparks[0].loose = Some(([0.0, 0.0, 50.0], [0.0; 3], 0.01));
    sight.update(0.01, -10.0, &mut dice);
    assert!(sight.sparks[0].loose.is_none());
    assert_ne!(sight.sparks[0].turn, turn);
    assert!((0.0..ROLLED_TURN).contains(&sight.sparks[0].turn));
}

#[test]
fn a_mortar_shells_impact_flashes_for_a_second_and_its_crater_lies_fourteen() {
    let mut dice = Rng::of(2, 6, 9);
    let mut impact = GrenadeImpact::new(&mut dice);
    assert_eq!(impact.tongues.len(), 75);
    assert!(impact.tongues.iter().all(|tongue| {
        let high = tongue.corners[2][2];
        tongue.corners[0][2] == 0.0 && (21.0..=33.0).contains(&high)
    }));
    impact.update(0.01, &mut dice);
    let sparks = impact.system.particles.len();
    assert!((195..=210).contains(&sparks), "{sparks}");
    let mut steps = 1_u32;
    let mut stopped = None;
    while !impact.done() && steps < 3000 {
        impact.update(0.01, &mut dice);
        steps += 1;
        if !impact.bursting() && stopped.is_none() {
            stopped = Some(steps);
        }
        if steps == 30 {
            // The flash grows, the cloud gone at 0.25 s, the sparks fly.
            let (half, alpha) = impact.flash().unwrap_or_default();
            assert!((55.0..=65.0).contains(&half) && alpha == 1.0, "{half}");
            assert!(impact.cloud().is_none());
            assert!(impact.system.particles.iter().all(|p| p.place[2] >= -5.0));
        }
    }
    // The burst over at about a second, the crater faded at 14.
    let stopped = stopped.map(|s| f32::from(u16::try_from(s).unwrap_or(0)) * 0.01);
    assert!(
        stopped.is_some_and(|s| (0.95..=1.1).contains(&s)),
        "{stopped:?}"
    );
    let end = f32::from(u16::try_from(steps).unwrap_or(0)) * 0.01;
    assert!((13.9..=14.1).contains(&end), "{end}");
    assert!(impact.crater < 2);
}

#[test]
fn a_burning_light_bursts_about_its_creature_till_its_time_and_a_halo_swells_away() {
    let mut dice = Rng::of(4, 4, 1);
    let mut light = BurningLight::new(BURNING_KNOCKED, 25.0);
    let mut most = 0;
    let mut steps = 0_u32;
    while !light.done() && steps < 1000 {
        light.update(0.02, [0.0, 0.0, 50.0], &mut dice);
        most = most.max(light.system.particles.len());
        steps += 1;
    }
    // Bursts of 30 till 3 s, their last sparks a second after.
    let end = f32::from(u16::try_from(steps).unwrap_or(0)) * 0.02;
    assert!((3.0..=4.1).contains(&end), "{end}");
    assert!((60..=200).contains(&most), "{most}");
    assert_eq!(BurningLight::new(0.0, 0.0).seconds, 0.5);
    let mut halo = HolyConversion::new(2.0);
    let glows = halo.glows();
    assert_eq!(glows.len(), 43);
    assert!(glows.iter().all(|glow| (glow.place[0] - 9.6).abs() <= 1.01));
    for _ in 0..100 {
        halo.update(0.02);
    }
    assert!(!halo.done());
    for _ in 0..60 {
        halo.update(0.02);
    }
    assert!(halo.done());
}

#[test]
fn a_light_strike_flickers_for_its_time_at_its_rate_but_the_crusaders() {
    let mut dice = Rng::of(7, 7, 1);
    let mut strike = LightStrike::new(StrikeKind::StoneSkin, 2.0);
    let mut frames = std::collections::BTreeSet::new();
    let mut steps = 0_u16;
    while !strike.done() {
        strike.update(0.01, &mut dice);
        frames.insert(strike.frame);
        steps += 1;
    }
    // 1.6 s of its clock at twice the frame's time, its frame rolled about every 0.07 s.
    assert!((80..=81).contains(&steps), "{steps}");
    assert!(frames.len() > 3 && frames.iter().all(|&frame| frame < 8));
    let mut crusader = LightStrike::new(StrikeKind::Crusader, 2.0);
    for _ in 0..100 {
        crusader.update(0.01, &mut dice);
    }
    assert!(!crusader.done());
    assert_eq!(strike_frame(0), (0, [0.5, 0.0]));
    assert_eq!(strike_frame(7), (3, [1.0, 0.5]));
    assert_eq!(StrikeKind::StoneSkin.colour(true)[1], 128.0 / 255.0);
    assert_eq!(StrikeKind::StoneSkin.colour(false), [1.0; 4]);
    assert_eq!(StrikeKind::Quickening.glow_colour(true)[2], 1.0);
}

#[test]
fn the_holy_shields_band_goes_round_and_an_arrow_lights_it_whole() {
    let mut shield = HolyShield::new(45.0);
    // At the phase 0 the band's head is the column pair 0, its tail behind it to the pair 7.
    assert_eq!(shield.foot(0), 1.0);
    assert_eq!(shield.foot(1), 223.0 / 255.0);
    assert_eq!(shield.foot(7), 31.0 / 255.0);
    assert_eq!(shield.foot(8), 0.0);
    assert_eq!(shield.foot(30), 0.0);
    assert_eq!(shield.top(), 0.0);
    // A quarter second on, the phase down to 0.875, the head at the pair 27, the band
    // wrapping past the pair 30 onto 0 to 3.
    for _ in 0..25 {
        shield.update(0.01);
    }
    assert!((shield.phase - 0.875).abs() < 1e-4, "{}", shield.phase);
    assert_eq!(shield.foot(27), 1.0);
    assert_eq!(shield.foot(30), 159.0 / 255.0);
    assert_eq!(shield.foot(3), 31.0 / 255.0);
    assert_eq!(shield.foot(4), 0.0);
    // Its ground's arc under the band's head.
    let angle = shield.ground_angle();
    assert!((angle - (std::f32::consts::TAU * 0.875 + std::f32::consts::PI - 0.1)).abs() < 1e-3);
    // An arrow turned aside lights every column whole, fading by 4 a frame of 0.01 s.
    shield.flash();
    assert_eq!(shield.foot(10), 1.0);
    assert_eq!(shield.top(), 1.0);
    shield.update(0.01);
    assert_eq!(shield.top(), 251.0 / 255.0);
    for _ in 0..70 {
        shield.update(0.01);
    }
    assert_eq!(shield.top(), 0.0);
    // Its seconds over, it goes at once.
    assert!(!shield.done());
    for _ in 0..4500 {
        shield.update(0.01);
    }
    assert!(shield.done());
}

#[test]
fn the_shield_wall_is_built_in_a_second_and_unbuilt_after_its_seconds() {
    let mut wall = ShieldWall::new(3.0);
    assert_eq!(wall.columns(), 0);
    for _ in 0..50 {
        wall.update(0.01);
    }
    assert_eq!(wall.columns(), 15);
    for _ in 0..60 {
        wall.update(0.01);
    }
    assert_eq!(wall.columns(), 30);
    // Standing, bobbing about its height; a turned arrow doubles it, falling back.
    let [a, b] = wall.heights();
    assert!(
        (0.8..=1.2).contains(&a) && (0.8..=1.2).contains(&b),
        "{a} {b}"
    );
    wall.flash();
    assert!(wall.heights()[0] > 1.7);
    for _ in 0..140 {
        wall.update(0.01);
    }
    assert!(wall.heights()[0] < 1.3, "{:?}", wall.heights());
    assert!((1.7..=2.3).contains(&wall.glow_scale()));
    // Past its seconds, unbuilt over a second, then gone.
    for _ in 0..100 {
        wall.update(0.01);
    }
    assert!(wall.columns() < 30 && !wall.done());
    for _ in 0..110 {
        wall.update(0.01);
    }
    assert!(wall.done());
    assert_eq!(wall.columns(), 0);
}

#[test]
fn the_speeds_twirls_grow_ride_their_second_and_end_with_its_seconds() {
    let mut dice = Rng::of(3, 5, 7);
    let mut twirls = SpeedSight::new(0, 2.0);
    let mut dots = SpeedSight::new(1, 2.0);
    // At their first interval little more than a fifth of their size grown.
    for _ in 0..11 {
        twirls.update(0.01, &mut dice);
        dots.update(0.01, &mut dice);
    }
    let first = twirls.system.particles[0];
    assert!((7.0..=12.0).contains(&first.size), "{}", first.size);
    for _ in 0..140 {
        twirls.update(0.01, &mut dice);
        dots.update(0.01, &mut dice);
    }
    // Grown whole, some ten twirls and four dots alive, each born within 5 of the root.
    let newest = twirls.system.particles.last().copied().unwrap();
    assert!((39.0..=41.0).contains(&newest.size), "{}", newest.size);
    assert!((9..=11).contains(&twirls.system.particles.len()));
    assert!((3..=5).contains(&dots.system.particles.len()));
    assert!(twirls.system.particles.iter().all(|p| p.place[2] == 0.0));
    // Green at birth, near white at death; the dots dark blue at birth.
    assert_eq!(twirls.colour(255.0), s256(20, 255, 22).map(byte));
    // Its last key, over 12 entries, 11/12 of the way at the death.
    let near_white = s256(237, 240, 255);
    let before = s256(27, 69, 255);
    let death = twirls.colour(0.0);
    assert!(
        (0..4).all(|k| death[k] == byte(before[k] + (near_white[k] - before[k]) * (11.0 / 12.0)))
    );
    assert_eq!(dots.colour(255.0), s256(5, 25, 127).map(byte));
    assert_eq!(twirls.texture(), "PARTICLE_TWIRL02");
    for _ in 0..50 {
        twirls.update(0.01, &mut dice);
    }
    assert!(twirls.done());
}

#[test]
fn the_knockouts_butterflies_circle_the_head_for_their_seconds() {
    // `rand()` answering the half way each time: a butterfly of half side 4, at 9.5 along the
    // ground and 11 up, turning at 5 radians a second.
    let mut dice = crate::spawning::Script::new(vec![16_383; 64]);
    let mut knockout = Knockout::new(knockout_seconds(20));
    assert!((knockout_seconds(500) - 75.0).abs() < 1e-3);
    knockout.update(0.1, &mut dice);
    for butterfly in knockout.butterflies() {
        assert!((butterfly.size - 4.0).abs() < 1e-3);
        let [x, y, z] = butterfly.offset;
        assert!(((x * x + y * y).sqrt() - 9.5).abs() < 1e-3, "{x} {y}");
        assert!((z - 11.0).abs() < 1e-3);
        // Its life round from 0 to 245 after its first tenth of a second: the frame 2.
        assert!((butterfly.life - 245.0).abs() < 1e-3);
        assert_eq!(butterfly.frame(), 2);
    }
    let before = knockout.butterflies()[0].offset;
    knockout.update(0.2, &mut dice);
    let after = knockout.butterflies()[0].offset;
    // A turn of one radian about the upright, its distance kept.
    let turned = (before[0] * after[0] + before[1] * after[1]) / (9.5 * 9.5);
    assert!((turned - 1.0_f32.cos()).abs() < 1e-3, "{turned}");
    // Its 3 s run out a run past their end.
    for _ in 0..27 {
        knockout.update(0.1, &mut dice);
    }
    assert!(!knockout.done());
    knockout.update(0.1, &mut dice);
    knockout.update(0.1, &mut dice);
    assert!(knockout.done());
    // The frames play the grid's 64 over a life's 2.55 s.
    let frame = |life: f32| {
        Butterfly {
            life,
            ..Butterfly::default()
        }
        .frame()
    };
    assert_eq!(frame(255.0), 0);
    assert_eq!(frame(0.0), 63);
}

#[test]
fn the_knockouts_rolls_and_bounds() {
    // The effect 31's blue, `0xFF6060FF`.
    assert_eq!(
        KNOCKOUT_COLOUR.map(|c| (c * 255.0).round()),
        [96.0, 96.0, 255.0, 255.0]
    );
    // Each butterfly's rolls: its size, its direction's `y` and `x`, its distance, its height
    // and its turn; `y` three quarters, `x` the least: toward (−1, 0.5) along the ground.
    let mut rolls = Vec::new();
    for _ in 0..KNOCKOUT_COUNT {
        rolls.extend([0, 24_575, 0, 0, 0, 0]);
    }
    let mut dice = crate::spawning::Script::new(rolls);
    let mut knockout = Knockout::new(0.5);
    // A run of no time leaves a life of 0 at 0, the last frame.
    knockout.update(0.0, &mut dice);
    let butterfly = knockout.butterflies()[0];
    assert!((butterfly.size - 3.0).abs() < 1e-6);
    let along = 7.0 / 1.25_f32.sqrt();
    assert!(
        (butterfly.offset[0] + along).abs() < 1e-3,
        "{:?}",
        butterfly.offset
    );
    assert!(
        (butterfly.offset[1] - along / 2.0).abs() < 1e-3,
        "{:?}",
        butterfly.offset
    );
    assert!((butterfly.offset[2] - 10.0).abs() < 1e-6);
    assert_eq!(butterfly.life, 0.0);
    assert_eq!(butterfly.frame(), 63);
    // Its 0.5 s end once its age has passed them, not as it reaches them.
    for _ in 0..3 {
        knockout.update(0.25, &mut dice);
    }
    assert!(!knockout.done());
    knockout.update(0.25, &mut dice);
    assert!(knockout.done());
}

#[test]
fn a_mark_holds_its_seconds_and_fades_over_four() {
    let (_, hold, _) = SOUL_MARK;
    let mut mark = Mark::new(hold);
    for _ in 0..999 {
        mark.update(0.01);
    }
    assert_eq!(mark.alpha(), 1.0);
    // Two seconds into its fade, half of it left, the byte truncated (the sum of the frames'
    // times may reach its hold a frame either way).
    for _ in 0..201 {
        mark.update(0.01);
    }
    let byte = mark.alpha() * 255.0;
    assert!((125.5..=128.5).contains(&byte), "{byte}");
    assert!(!mark.done());
    for _ in 0..200 {
        mark.update(0.01);
    }
    assert!(mark.done());
}

#[test]
fn the_plants_healing_lays_coloured_butterflies_for_three_seconds() {
    let mut dice = Rng::of(19, 23, 29);
    let mut healing = NatureHealing::default();
    for _ in 0..100 {
        healing.update(0.01, [0.0; 3], &mut dice);
    }
    // One every 0.01 s, each living 1.457 s: a hundred after a second.
    let count = healing.system.particles.len();
    assert!((95..=101).contains(&count), "{count}");
    // Their colours each its own about the grey 128.
    let colours: std::collections::BTreeSet<u32> = healing
        .system
        .particles
        .iter()
        .map(|p| p.colour[0].to_bits())
        .collect();
    assert!(colours.len() > 50, "{}", colours.len());
    // Opaque at every life (#4246).
    let first = &healing.system.particles[0];
    let (frame, colour) = NatureHealing::butterfly(first);
    let [r, g, b] = first.colour;
    assert_eq!(colour, [r, g, b, 1.0]);
    assert!(r < 0.99);
    assert_eq!(frame, age_frame(first.life, NATURE_HEALING_GRID));
    assert!((2..64).contains(&frame), "{frame}");
    assert!(first.life < 255.0);
    for _ in 0..200 {
        healing.update(0.01, [0.0; 3], &mut dice);
    }
    assert!(!healing.done());
    for _ in 0..160 {
        healing.update(0.01, [0.0; 3], &mut dice);
    }
    assert!(healing.done());
    // Its butterflies rise against the renderer's wind of its start.
    let mean_x = |wind: [f32; 3]| {
        let mut dice = Rng::of(19, 23, 29);
        let mut healing = NatureHealing {
            wind,
            ..NatureHealing::default()
        };
        for _ in 0..100 {
            healing.update(0.01, [0.0; 3], &mut dice);
        }
        let flies = &healing.system.particles;
        flies.iter().map(|p| p.place[0]).sum::<f32>()
            / f32::from(u16::try_from(flies.len()).unwrap_or(1))
    };
    assert!(mean_x([1.2, 0.0, 0.0]) < mean_x([0.0; 3]) - 1.0);
}

#[test]
fn the_multi_shots_comets_go_round_the_hand_after_a_burst() {
    let mut dice = Rng::of(11, 13, 17);
    let mut sight = MultiShot::new(1, 20.0, &mut dice);
    assert_eq!(MultiShot::new(9, 20.0, &mut dice).comets().len(), 6);
    sight.update(0.01, [0.0; 3], &mut dice);
    assert_eq!(sight.sparks.particles.len(), 200);
    // At its first draw its sparks stand at the hand, whole (docs/re/effects.md, "The Wood
    // Elf's sights").
    assert!(
        sight
            .sparks
            .particles
            .iter()
            .all(|p| p.life == 255.0 && p.place == [0.0; 3])
    );
    // Two comets at the level 1, each 20 glows and a head 4 from the hand.
    let comets = sight.comets();
    assert_eq!(comets.len(), 2);
    for (tail, head) in &comets {
        assert_eq!(tail.len(), 20);
        assert_eq!(tail[19].1, 19.0 / 15.0);
        for point in tail.iter().map(|(p, _)| p).chain([head]) {
            let length = point.iter().map(|a| a * a).sum::<f32>().sqrt();
            assert!((length - 4.0).abs() < 1e-3, "{length}");
        }
    }
    // Its comets go round at 5 radians a second: 0.03 s on, each tail's end stands where its next
    // glow stood, a step of 0.15 radians on.
    let mut turned = sight.clone();
    turned.update(0.03, [0.0; 3], &mut dice);
    for ((before, _), (after, _)) in comets.iter().zip(turned.comets()) {
        let [was, now] = [before[1].0, after[0].0];
        let off = was.iter().zip(now).map(|(a, b)| (a - b).abs());
        assert!(
            off.fold(0.0_f32, f32::max) < 1e-3,
            "{was:?} against {now:?}"
        );
    }
    // The burst gone in 0.64 s, pulled back near the hand: a spark of the speed `v` turns at
    // `v²/500` from it, 22 at most (#2198), where without the pull the fastest would be 31
    // away by 0.3 s.
    for _ in 0..30 {
        sight.update(0.01, [0.0; 3], &mut dice);
    }
    assert!(!sight.sparks.particles.is_empty());
    let farthest = sight
        .sparks
        .particles
        .iter()
        .map(|p| p.place.iter().map(|a| a * a).sum::<f32>().sqrt())
        .fold(0.0_f32, f32::max);
    assert!(farthest < 23.0, "{farthest}");
    for _ in 0..40 {
        sight.update(0.01, [0.0; 3], &mut dice);
    }
    assert!(sight.sparks.particles.is_empty());
    assert_eq!(
        sight.spark_colour(255.0),
        [127.0 / 255.0, 1.0, 127.0 / 255.0, 1.0]
    );
    assert!(!sight.done());
}

#[test]
fn the_seraphims_bolts_go_round_her_hand_in_four_headless_blue_comets() {
    let mut dice = Rng::of(5, 9, 21);
    let mut sight = MultiShot::seraphim(30.0, &mut dice);
    sight.update(0.01, [0.0; 3], &mut dice);
    assert_eq!(sight.sparks.particles.len(), 200);
    assert!(
        sight
            .sparks
            .particles
            .iter()
            .all(|p| p.life == 255.0 && p.place == [0.0; 3])
    );
    let comets = sight.comets();
    assert_eq!(comets.len(), 4);
    for (tail, head) in &comets {
        assert_eq!(tail.len(), 20);
        assert!((tail[19].1 - 1.9).abs() < 1e-6);
        for point in tail.iter().map(|(p, _)| p).chain([head]) {
            let length = point.iter().map(|a| a * a).sum::<f32>().sqrt();
            assert!((length - 6.0).abs() < 1e-3, "{length}");
        }
    }
    assert_eq!(sight.head(), None);
    assert_eq!(sight.colour(), SERA_BOLTS_BLUE);
    assert_eq!(
        sight.spark_colour(255.0),
        [127.0 / 255.0, 127.0 / 255.0, 1.0, 1.0]
    );
    assert_eq!(MultiShot::new(1, 20.0, &mut dice).head(), Some(5.0));
    // Its seconds the effect's.
    for _ in 0..3000 {
        sight.update(0.01, [0.0; 3], &mut dice);
    }
    assert!(sight.done());
}

#[test]
fn the_bolts_sparks_stand_in_the_world_and_are_pulled_toward_the_moving_hand() {
    let mean = |sight: &MultiShot| -> [f32; 3] {
        let mut sum = [0.0_f32; 3];
        let mut count = 0.0_f32;
        for (place, _) in sight.sparks_at_hand() {
            for k in 0..3 {
                sum[k] += place[k];
            }
            count += 1.0;
        }
        sum.map(|v| v / count)
    };
    // Burst at a hand standing at (100, 50, 40), the sparks' mean at the hand.
    let mut dice = Rng::of(5, 9, 21);
    let mut sight = MultiShot::seraphim(30.0, &mut dice);
    let hand = [100.0, 50.0, 40.0];
    sight.update(0.01, hand, &mut dice);
    let at_burst = mean(&sight);
    assert!(at_burst.iter().all(|v| v.abs() < 3.0), "{at_burst:?}");
    // The hand still for 0.3 s: the sparks pulled toward it where it stands, their mean at it.
    for _ in 0..30 {
        sight.update(0.01, hand, &mut dice);
    }
    let still = mean(&sight);
    assert!(still.iter().all(|v| v.abs() < 3.0), "{still:?}");
    // Then it rises 17 in 0.03 s: the sparks stay behind it, their mean about 17 below the
    // hand, where riding the hand they would keep with it.
    let risen = [100.0, 50.0, 57.0];
    for step in 1..=3 {
        let z = 40.0 + 17.0 * f32::from(u8::try_from(step).unwrap_or(0)) / 3.0;
        sight.update(0.01, [100.0, 50.0, z], &mut dice);
    }
    assert_eq!(sight.hand, risen);
    let behind = mean(&sight);
    assert!((behind[2] + 17.0).abs() < 4.0, "{behind:?}");
    // Pulled toward the hand where it stands now: the mean rises toward it.
    for _ in 0..20 {
        sight.update(0.01, risen, &mut dice);
    }
    let pulled = mean(&sight);
    assert!(pulled[2] > behind[2] + 2.0, "{pulled:?} against {behind:?}");
    // A sight saved before #4202, of no burst's place, takes the hand's place at its next run.
    let mut old = MultiShot::seraphim(30.0, &mut dice);
    old.update(0.01, [0.0; 3], &mut dice);
    old.from = None;
    old.update(0.01, hand, &mut dice);
    assert_eq!(old.from, Some(hand));
    let near = mean(&old);
    assert!(near.iter().all(|v| v.abs() < 5.0), "{near:?}");
}

#[test]
fn the_seraphims_charge_glows_for_three_seconds_then_sparks() {
    let mut dice = Rng::of(3, 1, 4);
    let mut charge = SeraCharge::default();
    let dt = 0.01;
    let mut clock = 0.0_f32;
    let mut step = |charge: &mut SeraCharge, clock: &mut f32| {
        charge.update(dt, [10.0, 20.0, 30.0], &mut dice);
        *clock += dt;
    };
    // Its glow grows to 21 over its first 3 s, no spark nor light.
    while clock < 1.995 {
        step(&mut charge, &mut clock);
    }
    let (texture, half) = charge.glow().unwrap_or_default();
    assert_eq!(texture, 0);
    assert!((half - 14.0).abs() < 0.1, "{half}");
    assert!(charge.sparks.particles.is_empty() && !charge.lit());
    // Then the star of 30, the light and its sparks, about 85 at once by 4.3 s.
    while clock < 4.2 {
        step(&mut charge, &mut clock);
    }
    assert_eq!(charge.glow(), Some((1, 30.0)));
    assert!(charge.lit());
    let alive = charge.sparks.particles.len();
    assert!((80..=95).contains(&alive), "{alive}");
    // Pulled back at 50: none farther than 45·√3 · 0.85 s at most.
    let farthest = charge
        .sparks
        .particles
        .iter()
        .map(|p| p.place.iter().map(|a| a * a).sum::<f32>().sqrt())
        .fold(0.0_f32, f32::max);
    assert!(farthest < 66.3, "{farthest}");
    // Past 4.3 s no glow, and it ends with its last spark 0.85 s on.
    while clock < 4.4 {
        step(&mut charge, &mut clock);
    }
    assert_eq!(charge.glow(), None);
    assert!(!charge.done());
    while !charge.done() {
        step(&mut charge, &mut clock);
        assert!(clock < 6.0);
    }
    assert!((clock - 5.15).abs() < 0.05, "{clock}");
    assert_eq!(SeraCharge::spark_colour(0.0), [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn the_seraphims_charges_sparks_stand_in_the_world_as_her_finger_moves() {
    let mut dice = Rng::of(2, 7, 1);
    let mut charge = SeraCharge::default();
    let finger = [100.0, 50.0, 40.0];
    let dt = 0.01;
    for _ in 0..330 {
        charge.update(dt, finger, &mut dice);
    }
    let born: Vec<[f32; 3]> = charge.sparks_at_hand().map(|(place, _)| place).collect();
    assert!(born.len() > 20, "{}", born.len());
    // The finger rises 20 in one run: the sparks born before stay where they stood, moved by
    // their velocities and their pull toward the finger alone, so about 20 below it now.
    let risen = [100.0, 50.0, 60.0];
    charge.update(dt, risen, &mut dice);
    let moved: Vec<[f32; 3]> = charge
        .sparks_at_hand()
        .map(|(place, _)| place)
        .take(born.len())
        .collect();
    for (before, after) in born.iter().zip(&moved) {
        assert!(
            (after[2] - (before[2] - 20.0)).abs() < 1.0,
            "{before:?} {after:?}"
        );
    }
    // The spark born at that run's end lies at the finger where it is now.
    let newest: Vec<f32> = charge
        .sparks_at_hand()
        .skip(born.len())
        .map(|(place, _)| place[2])
        .collect();
    assert!(!newest.is_empty());
    for z in newest {
        assert!((-3.0..=3.0).contains(&z), "{z}");
    }
}

#[test]
fn the_regenerations_symbols_turn_their_ways() {
    assert!(Regen::Mana.angle(2.0) < 0.0 && Regen::Health.angle(2.0) > 0.0);
    assert_eq!(Regen::Mana.texture(), "FX_MANAREGEN");
    assert_eq!(Regen::Health.glow_colour()[3], 64.0 / 255.0);
}

#[test]
fn the_daemons_attacke_and_charge_spark_as_the_gladiators_and_his_rundum_none() {
    // The Daemon's `Attacke` 1092 and her charge's landing 1091 make the Gladiator's class's
    // sparks at the struck one's neck; her `Rundum` 1090 none (docs/re/effects.md, "The hit
    // sparks").
    assert_eq!(sparks_of(1092), Some((Sparks::Glad, SparksAt::Neck)));
    assert_eq!(sparks_of(1091), Some((Sparks::Glad, SparksAt::Neck)));
    assert_eq!(sparks_of(1090), None);
    assert!(![1090, 1091, 1092].into_iter().any(sparks_lit_at_struck));
    assert!(![1090, 1091, 1092].into_iter().any(sparks_if_alive));
}

#[test]
fn the_arts_spark_by_their_classes() {
    assert_eq!(sparks_of(1059), Some((Sparks::Glad, SparksAt::Neck)));
    assert_eq!(sparks_of(1072), Some((Sparks::Sera, SparksAt::LeftFoot)));
    assert_eq!(sparks_of(1060), Some((Sparks::Glad, SparksAt::RightFoot)));
    assert_eq!(sparks_of(1041), Some((Sparks::Glad, SparksAt::RightFoot)));
    assert_eq!(sparks_of(1002), Some((Sparks::Elve, SparksAt::Neck)));
    assert_eq!(sparks_of(1001), Some((Sparks::Sera, SparksAt::Neck)));
    assert_eq!(sparks_of(1017), Some((Sparks::Sera, SparksAt::Root)));
    assert_eq!(sparks_of(1074), Some((Sparks::Vamp, SparksAt::Neck)));
    assert_eq!(sparks_of(1068), Some((Sparks::Dark, SparksAt::Neck)));
    // The Dark Elf's kick lights the night under its target, every other under its striker
    // (#4708).
    assert!(sparks_lit_at_struck(1068));
    assert!(
        ![1067, 1060, 1072, 1059]
            .into_iter()
            .any(sparks_lit_at_struck)
    );
    // The jumps of the Gladiator and the Vampiress, the throw and the spells, none.
    assert_eq!(sparks_of(1003), None);
    assert_eq!(sparks_of(1032), None);
    assert_eq!(sparks_of(5), None);
    // The hurled weapon's and the explosive arrow's, at the struck creature (#3129); the
    // explosive arrow's only where it lives.
    assert_eq!(sparks_of(1013), Some((Sparks::Dark, SparksAt::Neck)));
    assert_eq!(sparks_of(1004), Some((Sparks::Elve, SparksAt::Neck)));
    assert!(sparks_if_alive(1004));
    assert!(!sparks_if_alive(1013) && !sparks_if_alive(1002));
    // The club arrow's and the spider arrow's are their own looks.
    assert_eq!(sparks_of(1007), None);
    assert_eq!(sparks_of(1006), None);
}

#[test]
fn an_arrows_trail_lays_twenty_green_glows_along_its_way_that_rise_and_shrink_away() {
    let mut dice = Rng::of(7, 8, 7);
    let trail = arrow_trail(([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0]), &mut dice);
    assert_eq!(trail.particles.len(), 20);
    assert_eq!(
        (trail.texture, trail.blend),
        ("PARTICLE_GLOW03", Blend::Whole)
    );
    assert_eq!((trail.layer.life, trail.layer.size), (-1.0, -8.0));
    assert_eq!(trail.ramp.0[17], [1.0; 4]);
    for glow in &trail.particles {
        // Along its way, within 3 of it.
        assert!(glow.place[0].abs() <= 23.0, "{:?}", glow.place);
        assert!(glow.place[1].abs() <= 3.0 && glow.place[2].abs() <= 3.0);
        assert!((2.0..=12.0).contains(&glow.size), "{}", glow.size);
        assert!(
            (-34.0..=-26.0).contains(&glow.buoyancy),
            "{}",
            glow.buoyancy
        );
        let [r, g, b] = glow.colour.map(|c| c * 255.0);
        assert!(
            (16.0..=144.0).contains(&r) && (193.0..=255.0).contains(&g),
            "{r} {g}"
        );
        assert!((16.0..=144.0).contains(&b), "{b}");
    }
    // Spread over its whole way, both halves.
    assert!(trail.particles.iter().any(|glow| glow.place[0] < -8.0));
    assert!(trail.particles.iter().any(|glow| glow.place[0] > 8.0));
    // Each its own shade, and scattered about the line.
    assert!(
        trail
            .particles
            .windows(2)
            .any(|pair| pair[0].colour != pair[1].colour)
    );
    assert!(
        trail
            .particles
            .iter()
            .any(|glow| glow.place[1].abs() > 0.5 || glow.place[2].abs() > 0.5)
    );
    // Between its own two points, wherever they lie.
    let ahead = arrow_trail(([0.0, 10.0, 0.0], [40.0, 10.0, 0.0]), &mut dice);
    for glow in &ahead.particles {
        assert!((-3.0..=43.0).contains(&glow.place[0]), "{:?}", glow.place);
        assert!((7.0..=13.0).contains(&glow.place[1]), "{:?}", glow.place);
    }
}

#[test]
fn the_eye_lasers_impact_bursts_fifty_yellow_sparks_that_fall_away() {
    let mut dice = Rng::of(7, 8, 7);
    let impact = laser_impact(&mut dice);
    assert_eq!(impact.particles.len(), 50);
    assert_eq!(
        (impact.blend, impact.light, impact.tinted),
        (Blend::Whole, 200.0, false)
    );
    assert_eq!((impact.layer.life, impact.layer.size), (-350.0, -7.0));
    // Its draw takes its own layer as the trail's: each spark trails copies back along its way,
    // none at its birth.
    assert!(impact.trail);
    let spark = &impact.particles[0];
    assert!(spark_trail(spark, &impact.layer).is_empty());
    let aged = Particle {
        life: 220.0,
        ..*spark
    };
    assert!(!spark_trail(&aged, &impact.layer).is_empty());
    for spark in &impact.particles {
        assert_eq!((spark.size, spark.angle), (4.0, 0.0));
        assert!(spark.place.iter().all(|p| p.abs() <= 5.0));
        assert!(
            (60.0..=140.0).contains(&spark.buoyancy),
            "{}",
            spark.buoyancy
        );
        assert!(
            (10.0..=90.0).contains(&spark.velocity[2]),
            "{:?}",
            spark.velocity
        );
        assert!(spark.velocity[0].abs() <= 80.0 && spark.velocity[1].abs() <= 80.0);
    }
    assert!(
        impact
            .particles
            .iter()
            .any(|spark| spark.velocity[0].abs() > 10.0)
    );
    assert!(
        impact
            .particles
            .iter()
            .any(|spark| spark.place[0].abs() > 1.0)
    );
    assert_eq!(
        impact.ramp.0[255],
        [199.0 / 255.0, 199.0 / 255.0, 39.0 / 255.0, 1.0]
    );
    // Toward black at the death, the last key's first entry its own.
    assert!(impact.ramp.0[0][..3].iter().all(|&c| c < 0.02));
    let orange = impact.ramp.0[255 - 200];
    assert!((orange[0] - 159.0 / 255.0).abs() < 0.02, "{orange:?}");
}

#[test]
fn the_club_arrows_ring_spreads_and_fades_in_half_a_second() {
    let mut ring = ClubRing::default();
    assert_eq!(ring.radii(), (0.0, 13.0));
    assert_eq!(ring.colour(), [128.0 / 255.0, 1.0, 128.0 / 255.0, 1.0]);
    ring.update(0.25);
    assert_eq!(ring.radii(), (10.0, 23.0));
    assert_eq!(
        ring.colour(),
        [64.0 / 255.0, 127.0 / 255.0, 64.0 / 255.0, 1.0]
    );
    assert!(!ring.done());
    ring.update(0.25);
    assert_eq!(ring.radii(), (20.0, 33.0));
    assert!(!ring.done());
    ring.update(0.01);
    assert!(ring.done());
    assert_eq!(ring.colour(), [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn the_spider_arrows_smoke_is_ten_pale_green_puffs_rising_away() {
    let mut dice = Rng::of(7, 8, 7);
    let smoke = spider_smoke(&mut dice);
    assert_eq!(smoke.particles.len(), 10);
    assert_eq!(smoke.texture, "PARTICLE_SMOKE01");
    for puff in &smoke.particles {
        assert!((15.0..=25.0).contains(&puff.size), "{}", puff.size);
        assert!(puff.place[0].abs() <= 20.0 && puff.place[2].abs() <= 30.0);
        assert!(puff.velocity.iter().all(|v| v.abs() <= 5.0));
        assert!((0.0..=std::f32::consts::TAU).contains(&puff.angle));
    }
    assert!(
        smoke
            .particles
            .iter()
            .any(|puff| puff.place[2].abs() > 20.0)
    );
    // Turned at random and moving a little, each its own way.
    assert!(smoke.particles.iter().any(|puff| puff.angle > 1.0));
    assert!(
        smoke
            .particles
            .iter()
            .any(|puff| puff.velocity.iter().any(|v| v.abs() > 1.0))
    );
    assert_eq!(
        smoke.ramp.0[255],
        [127.0 / 255.0, 195.0 / 255.0, 127.0 / 255.0, 1.0]
    );
    assert_eq!(smoke.ramp.0[0], [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        smoke.ramp.0[100],
        [50.0 / 255.0, 76.0 / 255.0, 50.0 / 255.0, 1.0]
    );
    assert_eq!(
        (smoke.layer.buoyancy, smoke.layer.life, smoke.layer.size),
        (-30.0, -200.0, 30.0)
    );
    assert_eq!(smoke.blend, Blend::Add);
    assert!(!smoke.tinted);
}

#[test]
fn a_torch_burns_a_tongue_of_flames_and_goes_out_with_its_last() {
    let mut dice = Rng::of(7, 8, 7);
    let mut torch = Torchsmoke::new();
    for _ in 0..40 {
        torch.update(0.025, [0.0; 3], &mut dice);
    }
    // One flame every 0.03 s, each living 0.32 s: some ten alive, risen at most about 19.
    let alive = torch.system.particles.len();
    assert!((9..=12).contains(&alive), "{alive}");
    assert!(
        torch
            .system
            .particles
            .iter()
            .all(|flame| flame.place[2] <= 20.0)
    );
    torch.put_out();
    for _ in 0..20 {
        torch.update(0.025, [0.0; 3], &mut dice);
    }
    assert!(torch.done());
}

#[test]
fn the_breath_leaves_flames_and_smoke_along_its_way_and_its_wall_burns_its_seconds() {
    let mut dice = Rng::of(10, 0x6, 2);
    let breath = walloffire();
    let mut system = System::new(breath.count);
    // A second's flight at 150 a second along x: a particle every 0.01 s, one in five smoke,
    // laid along the way it flew.
    for step in 0..40 {
        let from = [
            150.0 * 0.025 * f32::from(u8::try_from(step).unwrap_or(0)),
            0.0,
            80.0,
        ];
        let to = [from[0] + 150.0 * 0.025, 0.0, 80.0];
        system.update(0.025, &breath.layers);
        system.emit_along(&breath.blocks, &breath.layers, breath.count, to, &mut dice);
    }
    let alive = system.particles.len();
    assert!((95..=101).contains(&alive), "{alive}");
    let smoke = system.particles.iter().filter(|p| p.layer == 1).count();
    assert!((10..=30).contains(&smoke), "{smoke}");
    let reach = system
        .particles
        .iter()
        .map(|p| p.place[0])
        .fold(f32::MIN, f32::max);
    assert!((140.0..=160.0).contains(&reach), "{reach}");
    // Born yellow-white at an alpha of 90, the smoke a transparent grey.
    assert_eq!(breath.ramps[0].at(255.0)[3], 90.0 / 255.0);
    assert_eq!(breath.ramps[1].at(255.0)[3], 0.0);
    // A wall's fire: a flame every 0.08 s for its 10 s, each living 2.55 s, then none.
    let wall = walloffire_line();
    assert_eq!(wall.blends, [Blend::Whole]);
    let mut fire = System::new(wall.count);
    for _ in 0..400 {
        fire.update(0.025, &wall.layers);
        if fire.clock < crate::breath::WALL_BURNS {
            fire.emit(&wall.blocks, &wall.layers, wall.count, &mut dice);
        }
    }
    let burning = fire.particles.len();
    assert!((24..=33).contains(&burning), "{burning}");
    assert!(fire.particles.iter().all(|p| p.place[2] == 0.0));
    for _ in 0..110 {
        fire.update(0.025, &wall.layers);
    }
    assert!(fire.particles.is_empty());
    // Its grey up over its first entries, held, and gone at its death.
    assert!((wall.ramps[0].at(200.0)[0] - 199.0 / 255.0).abs() < 1e-6);
    assert!(wall.ramps[0].at(0.0)[0] < 0.02);
}

#[test]
fn the_ring_of_poison_spreads_fades_and_its_twirls_shrink_over_3_s() {
    // The ring: 40 wide from 150 t, green, held to 0.45 s, gone at 0.75 s.
    let (inner, outer, colour) = poison_ring(0.2).unwrap_or_default();
    assert!((inner - 30.0).abs() < 1e-4 && (outer - 70.0).abs() < 1e-4);
    assert_eq!(colour, [34.0 / 255.0, 128.0 / 255.0, 34.0 / 255.0, 1.0]);
    let (_, _, fading) = poison_ring(0.55).unwrap_or_default();
    assert_eq!(fading[1], 85.0 / 255.0);
    assert!(poison_ring(0.75).is_none());
    // The twirls: whole at the start, turning the other way at their two rates, gone at 3 s.
    assert_eq!(poison_twirls(0.0), Some([(100.0, 0.0), (90.0, 0.0)]));
    let [(half, angle), (_, other)] = poison_twirls(1.5).unwrap_or_default();
    assert!((half - 75.0).abs() < 1e-4 && (angle + 2.55).abs() < 1e-4);
    assert!((other + 1.95).abs() < 1e-4);
    assert!(poison_twirls(POISON_RING_LIVES).is_none());
    // The sparks: 150 at once, shot up and falling back, gone within 1.5 s.
    let mut dice = Rng::of(11, 0x8, 4);
    let mut burst = ring_sparks(&mut dice);
    assert_eq!(burst.particles.len(), 150);
    assert!(
        burst
            .particles
            .iter()
            .all(|p| p.place[2] == 0.0 && (110.0..=190.0).contains(&p.velocity[2]))
    );
    let mut system = System::new(150);
    system.particles = std::mem::take(&mut burst.particles);
    for _ in 0..61 {
        system.update(0.025, &[burst.layer]);
    }
    assert!(system.particles.is_empty());
}

#[test]
fn the_blast_spreads_its_ring_at_its_reach_in_its_blue() {
    let (inner, outer, colour) = blast_ring(0.5, 160.0).unwrap_or_default();
    assert!((inner - 80.0).abs() < 1e-4 && (outer - 120.0).abs() < 1e-4);
    // Fading from 0.45 s: a share of 5/6.
    assert_eq!(colour, [83.0 / 255.0, 83.0 / 255.0, 106.0 / 255.0, 1.0]);
    assert!(blast_ring(0.75, 160.0).is_none());
    let mut dice = Rng::of(12, 0x9, 5);
    let burst = blast_sparks(&mut dice);
    assert_eq!(burst.particles.len(), 150);
    assert_eq!(burst.ramp.at(155.0), [0.820, 0.820, 0.996, 1.0].map(byte));
    assert_eq!(
        ring_sparks(&mut dice).ramp.at(156.0)[0],
        byte(254.0 / 255.0)
    );
}

#[test]
fn the_holy_light_rises_in_sparks_pulses_and_fades_over_its_seconds() {
    assert!((holy_pulse(0.0) - 0.8).abs() < 1e-6);
    assert!((holy_pulse(std::f32::consts::FRAC_PI_8) - 0.9).abs() < 1e-6);
    let mut dice = Rng::of(12, 0x3, 24);
    let mut light = HolyLight::new(4.0);
    for _ in 0..80 {
        light.update(0.025, &mut dice);
    }
    // A spark every 0.03 s living 0.85 s: some 28 alive, risen fast, at half its fade.
    let alive = light.system.particles.len();
    assert!((26..=30).contains(&alive), "{alive}");
    assert!(light.system.particles.iter().any(|p| p.place[2] > 300.0));
    assert!((light.fade - 0.5).abs() < 1e-3, "{}", light.fade);
    assert!(!light.done());
    // Each spark its own colour about `0x8080F0` by 15 in each byte, not all one (#3155).
    let bytes = |c: f32| (c * 255.0).round();
    let colours: Vec<[f32; 3]> = light
        .system
        .particles
        .iter()
        .map(|p| p.colour.map(bytes))
        .collect();
    assert!(colours.iter().all(|&[r, g, b]| {
        (113.0..=143.0).contains(&r) && (113.0..=143.0).contains(&g) && (225.0..=255.0).contains(&b)
    }));
    assert!(colours.windows(2).any(|pair| pair[0] != pair[1]));
    // Its glow's colour, `0xFF4BE9F7`.
    assert_eq!(HOLY_GLOW_COLOUR.map(bytes), [75.0, 233.0, 247.0, 255.0]);
    for _ in 0..80 {
        light.update(0.025, &mut dice);
    }
    assert!(light.done());
}

#[test]
fn the_blades_of_light_climb_in_two_turning_spirals_over_a_ring() {
    let mut blades = Blades::default();
    // Three seconds: 99 high and turned by 15 radians less two whole turns.
    for _ in 0..120 {
        blades.update(0.025);
    }
    assert!((blades.height - 99.0).abs() < 0.1, "{}", blades.height);
    let turned = 15.0 - 2.0 * std::f32::consts::TAU;
    assert!((blades.angle - turned).abs() < 1e-3, "{}", blades.angle);
    // It rises no higher than 100 and a step more.
    for _ in 0..40 {
        blades.update(0.025);
    }
    assert!(blades.height < 101.0);
    let dots = blades.dots(50.0);
    assert_eq!(dots.len(), 500);
    // The ring on the ground at the radius, the spirals rising to under the height.
    assert!(dots[..100].iter().all(|d| d[2] == 0.0));
    assert!(dots.iter().all(|d| (d[0].hypot(d[1]) - 50.0).abs() < 1e-3));
    let top = dots[100..].iter().map(|d| d[2]).fold(0.0, f32::max);
    assert!(top < blades.height && top > 0.99 * blades.height);
    // The sparks at the spirals' tops, on either side.
    let [a, b] = blades.sparks(50.0);
    assert!((a[0] + b[0]).abs() < 1e-3 && (a[1] + b[1]).abs() < 1e-3);
    assert_eq!(a[2], blades.height);
}

#[test]
fn a_chain_lightnings_bolt_bulges_between_its_ends_and_its_impact_draws_its_sparks_back() {
    let mut dice = Rng::of(20, 0x31F, 8);
    let mut bolt = ChainBolt::new(100.0, &mut dice);
    let lengths: Vec<f32> = bolt.segments.iter().map(|s| s.length).collect();
    assert_eq!(lengths, [30.0, 30.0, 30.0, 10.0]);
    // Its start lies on its line; each segment's far end is the next's near end.
    assert!(bolt.segments[0].near.iter().all(|o| o.abs() < 1e-5));
    for pair in bolt.segments.windows(2) {
        let s = (std::f32::consts::PI * (100.0 - 30.0 * f32::from(pair[1].index)) / 100.0).sin();
        let t =
            (std::f32::consts::PI * (100.0 - 30.0 * f32::from(pair[0].index) - 30.0) / 100.0).sin();
        for k in 0..2 {
            assert!((pair[1].near[k] * t - pair[0].far[k] * s).abs() < 1e-4);
        }
    }
    assert!(
        bolt.segments
            .iter()
            .all(|s| s.far.iter().all(|o| o.abs() <= 8.0))
    );
    assert_eq!(ChainBolt::new(1_000.0, &mut dice).segments.len(), 19);
    // Whole for 0.4 s, gone 0.05 s after.
    for _ in 0..15 {
        bolt.update(0.025);
    }
    assert_eq!((bolt.fade, bolt.grey()), (1.0, 127.5 / 255.0));
    for _ in 0..4 {
        bolt.update(0.025);
    }
    assert!(bolt.done());
    let mut impact = ChainImpact::new(&mut dice);
    assert_eq!(impact.sparks.particles.len(), 15);
    // Its sparks fly off and the pull draws them back: nearer than without it.
    let mut free = impact.sparks.clone();
    for _ in 0..12 {
        impact.update(0.025);
        free.update(0.025, &[ChainImpact::layer()]);
    }
    // Whole until 0.4 s.
    assert_eq!(impact.fade, 1.0);
    let reach = |sparks: &System| {
        sparks
            .particles
            .iter()
            .map(|p| p.place.iter().map(|a| a * a).sum::<f32>().sqrt())
            .sum::<f32>()
    };
    assert!(reach(&impact.sparks) < reach(&free));
    for _ in 0..16 {
        impact.update(0.025);
    }
    assert!(impact.done() && impact.fade == 0.0);
    assert_eq!(
        ChainImpact::ramp().at(255.0),
        [127.0 / 255.0, 127.0 / 255.0, 1.0, 0.0]
    );
}

#[test]
fn a_chain_lightnings_bolt_is_laid_up_to_the_first_segment_whose_cell_fails() {
    // Each segment's start tested, from the hand on by 30, while any of the bolt is left.
    let mut tested = Vec::new();
    let first = CHAIN_SEGMENTS;
    let whole = ChainBolt::laid(100.0, first, |at| {
        tested.push(at);
        true
    });
    assert_eq!((whole, tested), (None, vec![0.0, 30.0, 60.0, 90.0]));
    // The first that fails ends it with the segments before it alone, the first too.
    assert_eq!(ChainBolt::laid(100.0, first, |at| at < 60.0), Some(2));
    assert_eq!(ChainBolt::laid(100.0, first, |_| false), Some(0));
    assert_eq!(ChainBolt::laid(45.0, first, |at| at < 60.0), None);
    // None to lay, none tested; at most 19, the 20th's start never tested.
    assert_eq!(ChainBolt::laid(0.0, first, |_| false), None);
    assert_eq!(ChainBolt::laid(1_000.0, first, |at| at < 540.0), Some(18));
    // A line longer than its 19 keeps them and ends there, no strike; one of 570 is whole.
    assert_eq!(ChainBolt::laid(1_000.0, first, |at| at < 570.0), Some(19));
    assert_eq!(ChainBolt::laid(1_000.0, first, |_| true), Some(19));
    assert_eq!(ChainBolt::laid(570.0, first, |_| true), None);
    // A leap's at most 20.
    let leap = CHAIN_LEAP_SEGMENTS;
    assert_eq!(ChainBolt::laid(590.0, leap, |_| true), None);
    assert_eq!(ChainBolt::laid(601.0, leap, |_| true), Some(20));
    assert_eq!(ChainBolt::laid(590.0, first, |_| true), Some(19));
}

#[test]
fn the_lightnings_bolts_climb_slanted_and_its_sparks_fall() {
    let mut dice = Rng::of(13, 0x31E, 1);
    let bolts = LightningBolt::three(&mut dice);
    assert!(bolts.iter().all(|b| (-1.0..=1.0).contains(&b.slant)));
    let bolt = LightningBolt { slant: 0.5 };
    // The foot of the first segment 20 wide about its place, its top 20 to the side, 250 up.
    let [bl, br, tr, tl] = bolt.segment(0, false);
    assert_eq!((bl.0, br.0), ([-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]));
    assert_eq!((tl.0, tr.0), ([10.0, 0.0, 250.0], [30.0, 0.0, 250.0]));
    // The strip along `u`, from the slant at the top to one more at the foot.
    assert_eq!(
        (tl.1, tr.1, br.1, bl.1),
        ([0.5, 0.125], [0.5, 0.0], [1.5, 0.0], [1.5, 0.125])
    );
    // Turned over and shifted by half.
    let [fbl, _, ftr, _] = bolt.segment(0, true);
    assert_eq!((fbl.1, ftr.1), ([2.0, 0.0], [1.0, 0.125]));
    // The third segment follows the second.
    let [second_bl, ..] = bolt.segment(2, false);
    assert_eq!(second_bl.0, [30.0, 0.0, 500.0]);
    let burst = lightning_sparks(LIGHTNING_COLOURS[0], &mut dice);
    assert_eq!(burst.particles.len(), 150);
    assert_eq!(burst.ramp.at(128.0), LIGHTNING_COLOURS[0]);
    // Their angles rolled and drawn unturned (the flags `0x13` lack `0x04`).
    assert!(
        burst
            .particles
            .iter()
            .all(|p| p.angle == 0.0 && p.spin == 0.0)
    );
}

#[test]
fn the_light_is_a_ball_of_slices() {
    let slices: Vec<(f32, f32)> = maglite_slices().collect();
    assert_eq!(slices.len(), 21);
    assert_eq!(slices[0], (-25.0, 2_400.0_f32.sqrt()));
    assert_eq!(slices[10], (0.0, 55.0));
    assert_eq!(slices[20].0, 25.0);
}

#[test]
fn a_lost_soul_trails_green_dots_from_its_wobble_and_beats_its_glow() {
    assert_eq!((beat(0.0), beat(0.15), beat(0.3)), (0.0, 0.5, 1.0));
    assert!((beat(0.65) - 0.5).abs() < 1e-5 && (beat(1.0)).abs() < 1e-5);
    assert_eq!(
        soul_glow(0.3),
        (28.0, [192.0 / 255.0, 1.0, 192.0 / 255.0, 1.0])
    );
    assert!(soul_wobble(0.4).iter().all(|o| o.abs() <= 5.0));
    let mut dice = Rng::of(21, 0x352, 9);
    let mut soul = LostSoul::new(1.0);
    let mut at = [0.0f32; 3];
    for _ in 0..30 {
        at[0] += 150.0 * 0.025;
        soul.update(0.025, at, &mut dice);
    }
    // A dot every 0.01 s, living 0.64 s: its trail lies behind it along its way.
    let dots = soul.system.particles.len();
    assert!((60..=76).contains(&dots), "{dots}");
    assert!(
        soul.system
            .particles
            .iter()
            .all(|p| p.place[0] <= at[0] + 5.0)
    );
    assert!(
        soul.system
            .particles
            .iter()
            .any(|p| p.place[0] < at[0] - 50.0)
    );
    assert_eq!(LostSoul::new(1.0).ramp().at(255.0)[1], byte(255.0 / 256.0));
    // A dryad ghost's dots are blue, its seconds endless.
    let ghost = LostSoul::dryad_ghost();
    assert_eq!(ghost.ramp().at(255.0)[2], byte(255.0 / 256.0));
    assert_eq!(ghost.ramp().at(255.0)[1], byte(60.0 / 256.0));
    for _ in 0..70 {
        soul.update(0.025, at, &mut dice);
    }
    assert!(soul.done());
}

#[test]
fn a_magic_prison_stands_a_column_of_lilac_glows() {
    let mut dice = Rng::of(23, 0x356, 11);
    let prison = magic_prison();
    let mut glows = System::new(prison.count);
    for _ in 0..120 {
        glows.update(0.025, &prison.layers);
        glows.emit(&prison.blocks, &prison.layers, prison.count, &mut dice);
    }
    // One every 0.05 s living 1.275 s: about 25 at once, in a column up to 100 high.
    let alive = glows.particles.len();
    assert!((20..=27).contains(&alive), "{alive}");
    assert!(glows.particles.iter().all(|p| p.place[0].abs() <= 2.0
        && p.place[1].abs() <= 2.0
        && p.place[2] >= -30.0
        && p.place[2] <= 130.0));
    assert!(glows.particles.iter().any(|p| p.place[2] > 50.0));
    assert_eq!(
        prison.ramps[0].at(255.0)[..3],
        [63.0 / 255.0, 63.0 / 255.0, 127.0 / 255.0]
    );
    assert_eq!(prison.ramps[0].at(0.0)[..3], [0.0; 3]);
}

#[test]
fn a_fears_column_rises_as_it_fades_in_and_its_ring_spreads_over_and_over() {
    let mut fear = HellScream::new(25.0);
    assert_eq!(fear.ring().0, 10.0);
    for _ in 0..40 {
        fear.update(0.025);
    }
    // Whole after a second, its column 124 high, its ring at 80 and dimming.
    assert!((fear.fade - 1.0).abs() < 1e-3);
    let top = fear.column().last().map_or(0.0, |(height, _)| height);
    assert!((top - 124.0).abs() < 0.2, "{top}");
    assert!(fear.column().all(|(_, half)| (2.6..=18.0).contains(&half)));
    let (inner, outer, colour) = fear.ring();
    assert!((inner - 80.0).abs() < 0.1 && (outer - inner - 20.0).abs() < 1e-4);
    assert!(colour[0] < 1.0 && colour[0] > 0.7);
    for _ in 0..12 {
        fear.update(0.025);
    }
    // Past 100 it starts again at 10.
    assert!(fear.ring().0 < 20.0);
    for _ in 0..958 {
        fear.update(0.025);
    }
    assert!(!fear.done() && fear.fade < 1.0);
    for _ in 0..200 {
        fear.update(0.025);
    }
    assert!(fear.done());
}

#[test]
fn a_fears_look_fades_out_while_its_objects_strike_on_after_their_life() {
    let mut fear = HellScream::new(crate::spells::FEAR_LIFE);
    for _ in 0..2000 {
        if fear.done() {
            break;
        }
        fear.update(0.025);
    }
    // Done within the two frames after its fade reaches 0.
    let ends = crate::spells::FEAR_LIFE + crate::spells::FEAR_FADES;
    assert!((ends..ends + 0.06).contains(&fear.clock), "{}", fear.clock);
}

#[test]
fn a_summonings_six_objects_draw_a_burning_pentagram_in_its_circle() {
    let mut dice = Rng::of(24, 0x396, 12);
    let mut circle = DemonSummon::new(0);
    let mut side = DemonSummon::new(1);
    assert_eq!((circle.light(), side.light()), (SUMMON_LIGHT, 0.0));
    for _ in 0..80 {
        circle.update(0.025, &mut dice);
        side.update(0.025, &mut dice);
    }
    // The circle's glows lie on its radius; the side's on the line from its first point,
    // half way along it after 2 s of the 4 s of its turn.
    assert!(circle.system.particles.iter().all(|p| {
        let r = (p.place[0] * p.place[0] + p.place[1] * p.place[1]).sqrt();
        (r - SUMMON_RADIUS).abs() < 1.0
    }));
    let to = summon_point(1);
    assert!((side.emitter[0] - to[0]).abs() < 10.0 && (side.emitter[1] - to[1]).abs() < 10.0);
    assert!(side.system.particles.iter().all(|p| {
        // On the segment from (0, 285) to its second point: across it, under 1.
        let (a, b) = (summon_point(0), to);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let cross = ((p.place[0] - a[0]) * dy - (p.place[1] - a[1]) * dx).abs();
        cross / (dx * dx + dy * dy).sqrt() < 1.0
    }));
    // It emits for 8 s, its last glows dying 1.7 s after.
    for _ in 0..400 {
        circle.update(0.025, &mut dice);
    }
    assert!(circle.done());
    assert!(circle.ramp().at(0.0)[..3].iter().all(|c| *c < 0.01));
    assert_eq!(
        DemonSummon::new(10).ramp().at(250.0)[..3],
        [150.0 / 256.0, 100.0 / 256.0, 100.0 / 256.0].map(byte)
    );
}

#[test]
fn a_gate_up_raises_fifteen_threads_of_glows_and_breaks_them_up_as_it_fades() {
    let mut dice = Rng::of(1, 2, 2917);
    let mut gate = HellgateUp::new(1.0, &mut dice);
    assert_eq!(gate.threads.len(), 15);
    let first = &gate.threads[0].clone();
    assert_eq!((first.half, first.length), (20.0, 1000.0));
    assert!(first.foot[0].hypot(first.foot[1]) <= 50.0);
    assert!(gate.threads.iter().all(|thread| {
        let [a, b, c] = thread.rates;
        (0.8..=1.0).contains(&a) && (0.02..=0.0667).contains(&b) && (2.2..=4.7).contains(&c)
    }));
    // 50 glows up the first thread, every 6, its foot at the ground and swaying with the clock.
    let glows = gate.glows(first);
    assert_eq!(glows.len(), 50);
    assert_eq!(glows[1].place[2], 6.0);
    assert!(glows.iter().all(|glow| {
        (76.0 / 255.0..=140.0 / 255.0).contains(&glow.colour[0])
            && glow.colour[0] == glow.colour[1]
            && glow.colour[2] > glow.colour[0]
    }));
    let ([x, y, z], half) = gate.pool(first);
    assert_eq!(([x, y], z, half), (gate.sway(first, 0.0), 0.0, 90.0));
    let still = gate.sway(first, 100.0);
    assert!(gate.update(0.5));
    assert_ne!(gate.sway(first, 100.0), still);
    // A lower detail draws more glows of the same threads.
    let more = HellgateUp::new(2.2, &mut dice);
    assert_eq!(more.glows(&more.threads[0]).len(), 110);
    // Signalled, it fades by 0.07 a second, its threads gapped, and ends in 14.3 s.
    assert!(gate.threads.iter().all(|thread| gate.shows(thread)));
    gate.signalled = true;
    assert!(gate.update(7.0));
    assert!((gate.fade - 0.51).abs() < 1e-5);
    let thread = gate.threads[0].clone();
    assert!(gate.glows(&thread).len() < 50);
    gate.fade = 0.0;
    assert!(gate.threads.iter().all(|thread| !gate.shows(thread)));
    assert!(!gate.update(0.1));
}

#[test]
fn a_gate_down_spins_its_rings_faster_as_they_shrink() {
    let mut dice = Rng::of(1, 2, 1161);
    let mut gate = HellgateDown::default();
    for _ in 0..40 {
        gate.update(0.05, &mut dice);
    }
    // Two hundred a second, living some 4 s.
    let count = gate.system.particles.len();
    assert!((350..=420).contains(&count), "{count}");
    let reds = gate
        .system
        .particles
        .iter()
        .filter(|p| p.layer == 0)
        .count();
    assert!(reds * 10 > count * 7, "{reds} of {count}");
    assert!(gate.system.particles.iter().all(|p| p.frame == p.layer));
    // A spark of 2 s turns at 0.5 + 2.5·2 a second, give or take its roll, sunk 8.
    let old = gate
        .system
        .particles
        .iter()
        .max_by(|a, b| b.life.total_cmp(&a.life))
        .unwrap();
    assert!((5.0..=5.8).contains(&old.spin), "{}", old.spin);
    assert!((-8.5..=-7.0).contains(&old.place[2]), "{}", old.place[2]);
    assert!((54.0..=86.0).contains(&old.size), "{}", old.size);
    let [red, yellow] = HellgateDown::ramps();
    assert!(red.at(255.0)[0] > 0.99 && red.at(255.0)[3] < 0.36);
    assert_eq!(yellow.at(255.0)[3], 0.0);
    assert_eq!(yellow.at(235.0)[3], 254.0 / 255.0);
    assert_eq!(HellgateDown::BLENDS, [Blend::Over, Blend::Add]);
}

#[test]
fn a_gates_threads_and_eyes_follow_their_formulas() {
    let close = |got: f32, want: f32| (got - want).abs() < 1e-3;
    let mut waves = [[[0.0; 3]; 10]; 2];
    waves[0][0] = [5.0, 0.01, 1.0];
    waves[0][3] = [7.0, 0.03, 2.0];
    waves[1][0] = [6.0, 0.02, 0.5];
    waves[1][9] = [8.0, 0.005, 3.0];
    let thread = GateThread {
        half: 10.0,
        length: 600.0,
        foot: [12.0, -7.0],
        rates: [0.9, 0.05, 3.0],
        waves,
    };
    let mut gate = HellgateUp {
        threads: vec![thread.clone()],
        clock: 1.0,
        fade: 1.0,
        signalled: false,
    };
    assert!(gate.update(0.5));
    assert_eq!(gate.clock, 1.5);
    let tau: f32 = 1.5;
    // Its sway: its foot and its waves' sum.
    let [x, y] = gate.sway(&thread, 40.0);
    let want_x = 12.0 + 5.0 * (0.4 - tau).sin() + 7.0 * (1.2 - 2.0 * tau).sin();
    let want_y = -7.0 + 6.0 * (0.8 - 0.5 * tau).sin() + 8.0 * (0.2 - 3.0 * tau).sin();
    assert!(close(x, want_x) && close(y, want_y), "{x} {y}");
    // Its glows, 600/10 of them every 5 up, banded.
    let height = |k: usize| 5.0 * f32::from(u16::try_from(k).unwrap());
    let glows = gate.glows(&thread);
    assert_eq!(glows.len(), 60);
    for (k, glow) in glows.iter().enumerate() {
        let t = height(k);
        let q = 0.6 + 0.5 * (0.05 * t - 3.0 * tau).sin().powi(2);
        let red = (128.0 * q).floor() / 255.0;
        assert!(close(glow.place[2], t));
        assert_eq!(glow.colour, [red, red, (196.0 * q).floor() / 255.0, 1.0]);
        assert_eq!(
            [glow.place[0], glow.place[1]],
            gate.sway(&thread, glow.place[2])
        );
    }
    // Signalled: a thread blinks by its rates and the fade, and two gaps run up it.
    gate.signalled = true;
    for step in 0..200u16 {
        gate.clock = 0.1 * f32::from(step);
        gate.fade = 1.0 - 0.005 * f32::from(step);
        let (tau, open) = (gate.clock, 1.0 - gate.fade);
        let blink = 2.0 * (gate.fade - 0.5)
            + ((0.9 * tau).sin() + (0.05 * tau).sin() + (3.0 * tau).sin()) / 3.0;
        assert_eq!(gate.shows(&thread), blink >= 0.0, "{step}");
        let g = (150.0 * tau).rem_euclid(300.0);
        let h = (399.0 * tau).rem_euclid(300.0);
        let gapped = |t: f32| (g < t && t < g + 144.0 * open) || (h < t && t < h + 102.6 * open);
        let want: Vec<f32> = (0..60).map(height).filter(|&t| !gapped(t)).collect();
        let got: Vec<f32> = gate.glows(&thread).iter().map(|g| g.place[2]).collect();
        assert_eq!(got.len(), want.len(), "{step}");
        assert!(got.iter().zip(&want).all(|(got, want)| close(*got, *want)));
    }
    let pale = 160.0 / 255.0;
    assert_eq!(GATE_POOL_COLOUR, [pale, pale, 1.0, 1.0]);
    assert!(close(pale, 0.627));
    // The gate down's and the head's blocks, layers and ramps.
    let pi = std::f32::consts::PI;
    assert_eq!(
        HellgateDown::blocks()[1],
        Block {
            buoyancy: spread(4.0, 0.0),
            size: spread(140.0, 15.0),
            angle: spread(pi, pi),
            spin: spread(0.5, 0.15),
            interval: 0.005,
            frames: FRAME_OF_LAYER,
            ..Block::default()
        }
    );
    let [red, yellow] = HellgateDown::ramps();
    let c = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a / 255.0];
    assert_eq!(red.at(255.0), c(254.0, 9.0, 9.0, 89.0));
    assert_eq!(red.at(175.0), c(99.0, 4.0, 4.0, 254.0));
    assert_eq!(yellow.at(235.0), c(249.0, 208.0, 80.0, 254.0));
    assert_eq!(
        HellgateHead::layers()[0],
        Layer {
            life: -65.0,
            size: 12.0,
            ..Layer::default()
        }
    );
    assert_eq!(
        HellgateHead::blocks()[0],
        Block {
            buoyancy: spread(-30.0, 0.0),
            size: spread(25.0, 6.0),
            angle: spread(pi, pi),
            spin: spread(0.0, 1.0),
            velocity: spread([-30.0, 60.0, 0.0], [6.0; 3]),
            offset: spread([-22.0, -113.0, 30.0], [5.0; 3]),
            interval: 0.06,
            frames: 4,
            ..Block::default()
        }
    );
    assert_eq!(HellgateHead::ramp().at(235.0), c(254.0, 99.0, 99.0, 49.0));
    // The eyes at the clock 0.7: the large by `80(1 + 0.2 sin 0.945τ)`, both by the beat.
    let head = HellgateHead {
        clock: 0.7,
        fade: 0.5,
        ..HellgateHead::default()
    };
    let phase = 0.945 * 0.7;
    let b = beat(phase);
    let [eye, _] = head.eyes();
    assert!(close(eye.large.0, 80.0 * (1.0 + 0.2 * phase.sin()) * 0.5));
    assert_eq!(eye.small.0, 8.5);
    let reds = |base: f32| (base + 16.0 * b).round() / 255.0;
    assert_eq!(eye.large.1, [1.0, reds(48.0), reds(48.0), 1.0]);
    assert_eq!(eye.small.1, [1.0, reds(112.0), reds(112.0), 1.0]);
    assert!(eye.large.1[1] > 48.0 / 255.0);
}

#[test]
fn a_gate_head_smokes_before_its_pulsing_eyes_and_goes_at_once_when_signalled() {
    let mut dice = Rng::of(1, 2, 1181);
    let mut head = HellgateHead::default();
    for _ in 0..100 {
        assert!(head.update(0.05, &mut dice));
    }
    // Some 65 puffs alive, rising and drifting toward the viewer and to the left.
    let count = head.system.particles.len();
    assert!((55..=70).contains(&count), "{count}");
    assert!(head.system.particles.iter().all(|p| p.frame < 4));
    let old = head
        .system
        .particles
        .iter()
        .min_by(|a, b| a.life.total_cmp(&b.life))
        .unwrap();
    assert!(old.place[0] < -22.0 && old.place[1] > -113.0 && old.place[2] > 30.0);
    let ramp = HellgateHead::ramp();
    assert_eq!(ramp.at(255.0)[3], 0.0);
    assert_eq!(ramp.at(235.0)[3], 49.0 / 255.0);
    // The eyes: at the clock 0 the large 80 and the small 17, their reds at the beat's foot.
    let still = HellgateHead::default();
    let [left, right] = still.eyes();
    assert_eq!(left.place, [-36.0, -257.0, 60.0]);
    assert_eq!(right.place, [57.0, -207.0, 60.0]);
    assert_eq!(left.large.0, 80.0);
    assert_eq!(left.small, (17.0, [1.0, 112.0 / 255.0, 112.0 / 255.0, 1.0]));
    assert_eq!(left.large.1, [1.0, 48.0 / 255.0, 48.0 / 255.0, 1.0]);
    // Signalled after 5 s, it goes at its next run.
    head.signalled = true;
    let puffs = head.system.particles.clone();
    assert!(!head.update(0.05, &mut dice));
    assert_eq!(head.system.particles, puffs);
    let mut early = HellgateHead {
        signalled: true,
        ..HellgateHead::default()
    };
    assert!(early.update(0.5, &mut dice));
    assert!((early.fade - 0.875).abs() < 1e-6);
    assert_eq!(early.eyes()[0].small.0, 17.0 * 0.875);
}

#[test]
fn the_temple_doors_spikes_grow_stand_and_sink_at_the_signal() {
    let mut spikes = DoorSpikes::default();
    assert!(spikes.update(0.4));
    assert!((spikes.growth - 0.4).abs() < 1e-6);
    // A signal while they grow waits.
    spikes.signalled = true;
    assert!(spikes.update(0.7));
    assert_eq!(spikes.growth, 1.0);
    assert!(!spikes.sinking);
    assert!(spikes.update(0.1));
    assert!(spikes.sinking);
    assert_eq!(spikes.growth, 1.0);
    assert!(spikes.update(0.5));
    assert!((spikes.growth - 0.5).abs() < 1e-6);
    assert!(spikes.update(0.5));
    assert!(!spikes.update(0.01));
    // Unsignalled, they stand.
    let mut standing = DoorSpikes {
        growth: 1.0,
        ..DoorSpikes::default()
    };
    assert!(standing.update(5.0) && standing.growth == 1.0 && !standing.sinking);
    // Six of them, mirrored pairs along (1, 1), leaning in.
    let six = DoorSpikes::spikes();
    assert_eq!(six.len(), 6);
    let quarter = std::f32::consts::FRAC_PI_4;
    assert_eq!(
        six[0],
        DoorSpike {
            size: 7.0,
            offset: [6.5, 6.5],
            turn: 3.0 * quarter
        }
    );
    assert_eq!(
        six[3],
        DoorSpike {
            size: 9.7,
            offset: [-19.5, -19.5],
            turn: -quarter
        }
    );
    assert!((six[5].size - 12.4).abs() < 1e-5 && six[5].offset == [-32.5, -32.5]);
    assert_eq!((six[1].offset, six[1].turn), ([-6.5, -6.5], -quarter));
    assert_eq!((six[2].offset, six[2].turn), ([19.5, 19.5], 3.0 * quarter));
}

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

/// A channel as a ramp keeps it: its byte, `v·255` truncated, over 255.
fn byte(v: f32) -> f32 {
    (v * 255.0).trunc() / 255.0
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

/// Dice whose every roll of `rand()` is 8192 of 0 to 32,767, a share of [`QUARTER`], and every
/// other throw 0.
struct Quarter;

impl Dice for Quarter {
    fn below(&mut self, n: u32) -> u32 {
        if n == 0x8000 { 8192 } else { 0 }
    }
}

/// The share of each of [`Quarter`]'s rolls of `rand()`.
const QUARTER: f32 = 8192.0 / 32767.0;

/// Whether `a` and `b` are one angle, whole turns apart.
fn same_turn(a: f32, b: f32) -> bool {
    let d = (a - b).rem_euclid(std::f32::consts::TAU);
    d < 1e-3 || std::f32::consts::TAU - d < 1e-3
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
