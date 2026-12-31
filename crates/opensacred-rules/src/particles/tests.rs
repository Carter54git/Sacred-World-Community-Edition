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

/// A channel as a ramp keeps it: its byte, `v·255` truncated, over 255.
fn byte(v: f32) -> f32 {
    (v * 255.0).trunc() / 255.0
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

mod effects;
mod spells;
