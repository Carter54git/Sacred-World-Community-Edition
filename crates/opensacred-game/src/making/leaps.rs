//! The arts that fly once they play ([`jump`], [`charge`], [`panther`]; docs/re/arts.md, "The
//! special weapon arts"), each a function that [`make`] calls by the art's style.

use super::*;

/// The Dark Elf's panther: below 0.7 left of its clip he leaps to its point in half its clip's
/// time (`0x506770` at `0x507DAA`).
pub(super) fn panther(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around { commands, .. } = around;
    let Parts {
        hero,
        making,
        here,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.7 left of its clip it leaps to its point in half its clip's time and
    // starts its regeneration (`0x506770` at `0x507DAA`); its executor ends there, but
    // the hero's action stays the art's while its clip plays on through the flight and
    // the landing, and the making ends with the clip. Its act is its leap
    // (`0x507E75`), so that a click in its flight is taken, the flight going on under
    // the strike (docs/re/arts.md, "The click after the act").
    if playing.struck == 0 && due(1.0 - arts::PANTHER_LEAPS, done) {
        playing.struck = 1;
        playing.act();
        let to = Vec3::new(playing.point.x, here.y, playing.point.z);
        commands.entity(hero).insert(Leap {
            from: here,
            to,
            time: playing.seconds * arts::PANTHER_FLIGHT,
            flown: 0.0,
            peak: arts::jump_height((to - here).xz().length(), 0.5),
            stops: arts::flight_stops(arts.kind),
        });
        arts.start(making.art);
    } else if finished {
        end(commands);
    }
}

/// The Daemon's charge: at its first run once its clip has blended in she flies to her target,
/// and landed strikes it and makes her blast (`0x5192E0` at `0x519BD0`).
pub(super) fn charge(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let reach = parts.reach();
    let hit = parts.hit();
    let Around {
        commands,
        tick,
        speed,
        animations,
        factors,
        creatures,
        hits,
        blows,
        leaps,
        nearest,
        sparks,
        ..
    } = around;
    let Parts {
        hero,
        making,
        holding,
        riding,
        shooed,
        here,
        clips,
        ref mut body,
        ref mut player,
        ref mut transitions,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        finished,
        blended,
        ref mut playing,
        ..
    } = *act;
    // At its first run once its clip has blended in, 0.2 s, mostly the third tick of
    // the world, she flies to her target short of half the two's reach, or to its
    // point, in a flight of her own (`0x5192E0` at `0x519BD0`; it waits at `0x5194EF`
    // while her `+0x241`, the slot blending in, holds, #4221, `Playing::blended`, as
    // every weapon art, #4259); landed, at the next
    // tick, her rage's effects go (those keyed by 1094 and `DAEMON_FORM`), its
    // regeneration starts, she strikes her target within the reach, else the first of
    // her hostiles within it, makes her blast about her (at `0x519D41`) and plays on
    // through a loop of her stance (#4264).
    if tick.seconds.is_none() {
        return;
    }
    if playing.struck > 1 {
        if finished {
            end(commands);
        }
        return;
    }
    if playing.struck == 0 {
        if !blended {
            return;
        }
        playing.struck = 1;
        let target = creatures
            .get(playing.target)
            .ok()
            .filter(|(.., health)| health.current > 0);
        let to = target.map_or(playing.point, |(_, at, ..)| at.translation());
        let within = target.map(|(_, _, mind, _)| reach(mind));
        let [x, z] = arts::jump_landing(here.xz().into(), to.xz().into(), within);
        let (time, peak) = arts::charge_flight((to - here).xz().length());
        commands.entity(hero).insert(Leap {
            from: here,
            to: Vec3::new(x, here.y, z),
            time,
            flown: 0.0,
            peak,
            stops: arts::flight_stops(arts.kind),
        });
        return;
    }
    if leaps.contains(hero) {
        return;
    }
    commands
        .entity(hero)
        .entry::<crate::effects::Effects>()
        .or_default()
        .and_modify(|mut effects| effects.take_off(&[1094, arts::DAEMON_FORM]));
    arts.start(making.art);
    let near = |(_, at, _, health): &(Entity, &GlobalTransform, &Mind, &Health), within: u32| {
        health.current > 0 && whole_distance(at.translation(), here) <= within
    };
    let struck = creatures
        .get(playing.target)
        .ok()
        .filter(|target| near(target, reach(target.2)))
        .or_else(|| {
            let first = creatures.get(*nearest.hostiles.first()?).ok()?;
            near(&first, reach(first.2).saturating_sub(1)).then_some(first)
        })
        .filter(|(_, _, mind, _)| mind.hostile());
    if let Some((entity, ..)) = struck {
        blows.write(crate::sfx::Blow::Swing {
            striker: hero,
            air: None,
        });
        hits.write(hit(entity, playing));
        sparks.write(Spark {
            art: making.art,
            by: hero,
            on: entity,
        });
    }
    if let Some(record) = arts.tables.weapon_arts.iter().find(|a| a.id == making.art) {
        let blast = arts::Blast::of(record, playing.level);
        info!("making: the hero's charge lands, its blast {blast:?}");
        commands.spawn((
            crate::blast::Blasting::new(hero, blast, body.level(), playing.level, here),
            DespawnOnExit(crate::game::AppState::InGame),
        ));
    }
    // Landed, she plays her fight stance (slot 14, [`hero::Clips::fight_stance`]) once over the
    // charge's clip at the blend 0.5 (`0x519E94`; docs/re/arts.md, "The art's later clips"), and
    // marks her act (`0x519ECF`): the art plays on through that loop, its clip now, queues her
    // standing clip once its end nears (`styles`), and ends at the second tick after that stance
    // starts (`arts::ends_after_stance`; docs/re/arts.md, "Which arts end at their act").
    let (stance, clip) = match clips.fight_stance() {
        Some(stance) => stance,
        None => {
            let stance = clips.standing(nearest, holding, (riding, None, shooed));
            let Some(clip) = clips.clip_at(stance).cloned() else {
                end(commands);
                return;
            };
            (stance, clip)
        }
    };
    let blend = arts::clip_blend(arts::CLIP_BLEND, 1.0);
    let played = speed.0 * factors.of(&clip);
    transitions
        .play(player, stance, Duration::from_secs_f32(blend))
        .set_speed(played);
    let length = animations
        .get(&clip)
        .map_or(1.0, AnimationClip::duration)
        .max(0.01);
    playing.node = stance;
    playing.length = length;
    playing.seconds = length / played.max(f32::EPSILON);
    playing.clip = Some(clip);
    playing.struck = 2;
    playing.act();
}

/// The jumps: below its first point the flight to the target, below its second the landing
/// and its strikes (`0x5038F0` at `0x504570`, `0x4FF0B0`).
pub(super) fn jump(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let reach = parts.reach();
    let hit = parts.hit();
    let due = act.due();
    let Around {
        commands,
        dice,
        creatures,
        hits,
        blows,
        ranks,
        nearest,
        sparks,
        ..
    } = around;
    let Parts {
        hero,
        making,
        here,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Once what is left of its clip is below its first point it flies to its target,
    // short of it by half the two's reach, or to its point; below its second it lands:
    // the Seraphim strikes her target where it lives (`0x5038F0` at `0x504570`), the
    // Gladiator every hostile of his list about him, stunning some by the kicks' roll
    // (`0x4FF0B0` at `0x50057C`); then its clip plays on to its end (seen for 1003,
    // docs/re/arts.md, "The Gladiator's", #4203).
    let [flies, lands] = arts::jump_points(arts.kind);
    if playing.struck == 0 && due(1.0 - flies, done) {
        playing.struck = 1;
        let target = creatures
            .get(playing.target)
            .ok()
            .filter(|(.., health)| health.current > 0);
        let to = target.map_or(playing.point, |(_, at, ..)| at.translation());
        // Its height a twelfth of the way to its target's place, before its landing
        // comes short of it (`0x5005CD`–`0x50067B`, `0x504624`–`0x5046A4`; #4205).
        let peak = arts::jump_height((to - here).xz().length(), 0.5);
        let within = target.map(|(_, _, mind, _)| reach(mind));
        let [x, z] = arts::jump_landing(here.xz().into(), to.xz().into(), within);
        let to = Vec3::new(x, here.y, z);
        commands.entity(hero).insert(Leap {
            from: here,
            to,
            time: playing.seconds * arts::JUMP_FLIGHT,
            flown: 0.0,
            peak,
            stops: arts::flight_stops(arts.kind),
        });
        // The Seraphim's 1017 and Vampiress's 1032 start regeneration at takeoff; the Gladiator's
        // 1003 starts its regeneration as it lands below 0.6 left (`0x4FF0B0`; docs/re/arts.md,
        // "The Gladiator's").
        if arts.kind != 2 {
            arts.start(making.art);
        }
    } else if playing.struck == 1 && due(1.0 - lands, done) {
        playing.struck = 2;
        if arts.kind == 2 {
            arts.start(making.art);
        }
        let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
        match (arts.kind, record) {
            (2, Some(record)) => {
                // The screen's quake of 45 as it lands (`0x4FF0B0` at `0x500765`).
                commands.queue(|world: &mut World| {
                    if let Some(mut weather) = world.get_resource_mut::<crate::weather::Weather>() {
                        weather.set(opensacred_rules::weather::Event::Quake(arts::JUMP_SHAKES));
                    }
                });
                // Each hostile in reach struck once, where the original's strikes all
                // fall on the art's target (`0x5008BF`; docs/decisions/arts.md,
                // "Gladiator's jump strikes each creature in reach once"), at the art's
                // factor, its landing's (`arts::strike_factor`).
                let (radius, _) = arts::jump_quake(record, playing.level);
                for &entity in &nearest.hostiles {
                    let Ok((_, at, mind, health)) = creatures.get(entity) else {
                        continue;
                    };
                    let distance = to_f32(whole_distance(at.translation(), here));
                    if !mind.hostile() || health.current == 0 || distance >= radius {
                        continue;
                    }
                    blows.write(crate::sfx::Blow::Swing {
                        striker: hero,
                        air: None,
                    });
                    hits.write(fight::Hit {
                        fixed: None,
                        word: fight::Word::None,
                        ward: false,
                        ..hit(entity, playing)
                    });
                    if knocks_back(&mut dice.0, playing.level, mind, is_boss(ranks, entity)) {
                        let seconds = arts::jump_stun(mind.level);
                        // Its burning light for its hold, where the original's shows
                        // at the Gladiator for 0.5 s (`0x5009F6`;
                        // docs/decisions/arts.md, "Gladiator's jump's light at each
                        // creature it stuns").
                        crate::holding_sights::burn(commands, entity, seconds);
                        // Stopped first (`0x500978`).
                        crate::making::stun(commands, entity, seconds);
                    }
                }
            }
            (arts::VAMPIRESS_BY_NIGHT, Some(record)) => {
                // Each hostile about her beyond the two's reach: a strike of a fixed
                // physical damage, and held by the kicks' roll (`0x50E6C0` at
                // `0x512F6F`).
                let (radius, damage) = arts::claw_quake(record, playing.level);
                for &entity in &nearest.hostiles {
                    let Ok((_, at, mind, health)) = creatures.get(entity) else {
                        continue;
                    };
                    let distance = to_f32(whole_distance(at.translation(), here));
                    if !mind.hostile()
                        || health.current == 0
                        || distance >= radius + to_f32(reach(mind))
                    {
                        continue;
                    }
                    // Stopped first (`0x54E6D0` at `0x512F6F`).
                    if knocks_back(&mut dice.0, playing.level, mind, is_boss(ranks, entity)) {
                        crate::making::stun(commands, entity, arts::CLAW_HOLD);
                    }
                    // Its landing's record of the kind 0 (`0x51308A`), of fixed
                    // damages, which takes no hit chance (`0x56B939`, #4106).
                    hits.write(fight::Hit {
                        share: 1.0,
                        fixed: Some([damage, 0.0, 0.0, 0.0]),
                        kind: fight::Kind::Plain,
                        ..hit(entity, playing)
                    });
                }
            }
            _ => {
                if let Ok((_, _, mind, health)) = creatures.get(playing.target)
                    && mind.hostile()
                    && health.current > 0
                {
                    blows.write(crate::sfx::Blow::Swing {
                        striker: hero,
                        air: None,
                    });
                    hits.write(hit(playing.target, playing));
                    sparks.write(Spark {
                        art: making.art,
                        by: hero,
                        on: playing.target,
                    });
                }
            }
        }
        // Its clip plays on to its end, the landing its act (#4203).
        playing.act();
    } else if finished {
        end(commands);
    }
}
