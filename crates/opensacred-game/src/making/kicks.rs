//! The hero's kicks and throws once they play ([`kick`], [`backbreaker`], [`hurl`], [`throw`]),
//! with the roar and the viper ([`roar`], [`viper`]), which knock back, hold or stun
//! (docs/re/arts.md, "The kicks", "The special weapon arts"): each a function that [`make`] calls
//! by the art's style.

use super::*;

/// The Gladiator's backbreaker: at its point its target is let go with its strike, thrown from
/// his right hand, and held on by a roll (`0x4FF0B0`).
pub(super) fn backbreaker(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let hit = parts.hit();
    let due = act.due();
    let Around {
        commands,
        experience,
        dice,
        creatures,
        children,
        bones,
        hits,
        ranks,
        ways,
        heights,
        sparks,
        worn,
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
    // At its point it lets its target go with its strike, thrown from his right hand
    // along the line from him to where it was taken up (`0x5014C7`–`0x501769`,
    // `backbreaker`); the target stays held by a roll, else its timer comes back
    // within 0.5 s (`0x4FF0B0`).
    let point = playing.points.first().copied().unwrap_or(0.5);
    // Its regeneration starts at its end, whether it let its target go or found it
    // gone, with the group 0 (`0x4FFB49`–`0x4FFB5A`, #4073). After its let-go it
    // plays on to its end after the stance (`0x5019C9`, #4264).
    if playing.struck > 0 || !due(point, done) {
        if finished {
            if playing.struck == 0 {
                arts.start_with(making.art, 1.0, None);
            }
            end(commands);
        }
        return;
    }
    arts.start_with(making.art, 1.0, None);
    if let Ok((_, _, _, health)) = creatures.get(playing.target)
        && health.current > 0
    {
        let speed = arts
            .tables
            .weapon_arts
            .iter()
            .find(|a| a.id == making.art)
            .map_or(0.0, |record| {
                arts::backbreaker_throw(record, playing.level, experience.level, health.level)
            });
        let hand = bone(
            hero,
            &crate::backbreaker::LET_GO_AT,
            children,
            (bones, worn),
        )
        .unwrap_or(here);
        let level = ways.get(playing.target).ok().and_then(|way| way.level);
        let ground = heights.standing(hand.x, hand.z, level).unwrap_or(here.y);
        // Along the line from him to where the target stood as the art began
        // (docs/decisions/arts.md, "Backbreaker's throw away from him").
        let along = (playing.point - here).xz().normalize_or_zero() * speed;
        let flight = arts::Flight {
            height: crate::backbreaker::model_height(hand.y, ground),
            ..arts::Flight::new(along.into(), arts::BACKBREAKER_RISE)
        };
        info!(
            "making: {} throws {} at {speed:.0}",
            making.art, playing.target
        );
        crate::backbreaker::throw(commands, playing.target, hand, flight);
        hits.write(hit(playing.target, playing));
        sparks.write(Spark {
            art: making.art,
            by: hero,
            on: playing.target,
        });
        let boss = ranks
            .get(playing.target)
            .is_ok_and(|rank| rank.0 == opensacred_rules::fight::Rank::Boss);
        let roll = dice.0.below(100);
        if !arts::backbreaker_holds(playing.level, health.level, boss, roll) {
            commands
                .entity(playing.target)
                .entry::<Mind>()
                .and_modify(|mut mind| mind.let_go(arts::LET_GO));
        }
    }
    playing.struck = 1;
    playing.act();
}

/// The Dark Elf's viper: below 0.2 left of its clip its target and the hostiles near it are
/// stunned by a kick's roll (`0x506770` at `0x508C3B`).
pub(super) fn viper(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        tick,
        dice,
        creatures,
        ranks,
        nearest,
        ..
    } = around;
    let Parts {
        making,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.2 left of its clip, at the world's first tick past it as its executor
    // runs (seen 2.18 s into its clip, #4069), its target and each hostile of the
    // hero's look within its radius of the target, by a kick's roll, stunned with the
    // effect 35; then it plays on to its end after the stance (`0x506770` at
    // `0x508C3B`, `0x5090B7`, #4264).
    let stings = playing.struck == 0 && due(1.0 - arts::VIPER_LEFT, done);
    if !stings || tick.seconds.is_none() {
        if finished && !stings {
            end(commands);
        }
        return;
    }
    // Its regeneration, with a target or none (`0x506770` at `0x507D84`, #2827).
    arts.start(making.art);
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    if let (Some(record), Ok((_, centre, ..))) = (record, creatures.get(playing.target)) {
        let (radius, seconds) = arts::viper(record, playing.level);
        let centre = centre.translation();
        let mut stung = Vec::new();
        let others = nearest.hostiles.iter().filter(|&&e| e != playing.target);
        for &entity in std::iter::once(&playing.target).chain(others) {
            let Ok((_, at, mind, health)) = creatures.get(entity) else {
                continue;
            };
            let near = entity == playing.target
                || to_f32(whole_distance(at.translation(), centre)) < radius;
            if !near || !mind.hostile() || health.current == 0 {
                continue;
            }
            if knocks_back(&mut dice.0, playing.level, mind, is_boss(ranks, entity)) {
                stung.push(entity);
                let effect = opensacred_rules::fight::Effect {
                    id: 35,
                    whole: 0,
                    value: 0.0,
                    art: u32::from(making.art),
                    level: 0,
                };
                let mut stunned = commands.entity(entity);
                stunned.remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
                // Each by its own period (docs/decisions/arts.md, "Viper holds each by its own
                // period").
                stunned
                    .entry::<Mind>()
                    .and_modify(move |mut mind| mind.stunned(seconds));
                stunned
                    .entry::<crate::effects::Effects>()
                    .or_default()
                    .and_modify(move |mut effects| effects.add(effect, seconds));
                // Its object 864 at it, the magic circle for its time
                // (`dark_sights`).
                commands.spawn(crate::dark_sights::sight(crate::dark_sights::Sight {
                    bearer: entity,
                    kind: DarkSightKind::Circle,
                    seconds,
                    bone: None,
                    follows: true,
                }));
            }
        }
        info!(
            "making: {} stuns {} creatures for {seconds} s",
            making.art,
            stung.len()
        );
    }
    playing.struck = 1;
    playing.act();
}

/// The Gladiator's roar: at its first run the hostiles about him are knocked back by a kick's
/// roll and held (`0x4FF0B0` at `0x4FFB75`).
pub(super) fn roar(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let ready = act.ready();
    let Around {
        commands,
        dice,
        creatures,
        ranks,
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
        finished,
        ref mut playing,
        ..
    } = *act;
    // At its first run each hostile creature within its radius of the hero, or of
    // the friend it is made on (`0x5490B0`, #3124), by a kick's roll, is knocked back
    // from there and held; then its regeneration starts and its clip plays on
    // (`0x4FF0B0` at `0x4FFB75`), that run its act (`0x50073A`), the first past its clip's
    // blend.
    if playing.struck == 0 && ready {
        playing.struck = 1;
        playing.act();
        let here = creatures
            .get(playing.target)
            .map_or(here, |(_, at, ..)| at.translation());
        if let Some(record) = arts.tables.weapon_arts.iter().find(|a| a.id == making.art) {
            let radius = arts::roar_radius(record, playing.level);
            let left = to_f32(arts::roar_knockback(record, playing.level));
            let held = arts::roar_hold(record, playing.level);
            let mut roared = 0;
            for (entity, at, mind, health) in creatures.iter() {
                if !mind.hostile()
                    || health.current == 0
                    || whole_distance(at.translation(), here) >= radius
                {
                    continue;
                }
                roared += 1;
                sparks.write(Spark {
                    art: making.art,
                    by: hero,
                    on: entity,
                });
                // Its hit clip, roared at, knocked or not (`0x593770`, #3141).
                hit_clip(commands, entity, left);
                if knocks_back(&mut dice.0, playing.level, mind, is_boss(ranks, entity)) {
                    commands.entity(entity).queue(stop).insert(Knocked {
                        by: hero,
                        left,
                        held,
                        throw: None,
                        unheld: false,
                    });
                }
            }
            info!("making: {} roars at {roared} creatures", making.art);
        }
        arts.start(making.art);
    }
    if finished {
        end(commands);
    }
}

/// The Dwarf's hurl: below its first hit point its target is thrown along the line from him,
/// held and struck (`0x514790` at `0x517EE2`).
pub(super) fn hurl(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let hit = parts.hit();
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        speed,
        creatures,
        hits,
        ..
    } = around;
    let Parts {
        hero,
        making,
        here,
        ref mut player,
        ref mut transitions,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        standing,
        ref mut playing,
        ..
    } = *act;
    // Once what is left of its clip is below its first hit point, once: its target
    // thrown along the line from the hero, held where it lives and struck; then its
    // regeneration starts, with a target or without, the standing clip comes over its
    // own and it ends at the next tick (`0x514790` at `0x517EE2`, `0x5183B4`,
    // `0x5183C8`; `arts::act_cut`, `arts::stance_at_act`).
    let Some(&point) = playing.points.first() else {
        end(commands);
        return;
    };
    if playing.struck > 0 || !due(point, done) {
        if finished {
            end(commands);
        }
        return;
    }
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    if let (Some(record), Ok((_, at, mind, health))) = (record, creatures.get(playing.target))
        && health.current > 0
    {
        let speed = arts::hurl_speed(record, playing.level, (mind.creature, mind.level), mind.big);
        let along = (at.translation() - here).xz().normalize_or_zero() * speed;
        let hold = arts::hurl_hold(playing.level, mind.level);
        info!(
            "making: {} throws {} at {speed:.0}, held {hold:.1} s",
            making.art, playing.target
        );
        // Its burning light for its hold's whole seconds (the FX event `0x2B`'s `[1]`,
        // #3142).
        crate::holding_sights::burn(commands, playing.target, hold);
        // Its hit clip at the rate 1.0 (`0x5182F3`, seen, #3141).
        commands.entity(playing.target).queue(stop).insert((
            Knocked {
                by: hero,
                left: 0.0,
                held: hold,
                throw: Some(arts::Flight::new(along.into(), arts::THROW_RISE)),
                unheld: false,
            },
            crate::npcs::ScriptClip::fall(arts::HIT_CLIP),
        ));
        hits.write(fight::Hit {
            share: arts::hurl_factor(record, playing.level),
            ..hit(playing.target, playing)
        });
    }
    arts.start(making.art);
    playing.struck = 1;
    playing.act();
    if let Some(blend) = arts::act_cut(making.art) {
        transitions
            .play(
                player,
                standing,
                Duration::from_secs_f32(arts::clip_blend(blend, 1.0)),
            )
            .repeat()
            .set_speed(speed.0);
    }
    playing.stance = arts::stance_at_act(making.art);
}

/// The Gladiator's throw: below 0.6 left of its clip the weapon leaves his hand toward his
/// target (`0x501D39`, `0x50226D`).
pub(super) fn throw(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        creatures,
        ..
    } = around;
    let Parts {
        hero,
        making,
        here,
        ref mut transform,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Once what is left of its clip is below 0.6, once: the weapon leaves the hero's
    // hand toward where its target stands (`hurled`) and its regeneration starts
    // (`0x501D39`, `0x50226D`); its clip plays on to its end, the throw its act (seen
    // for 1013, docs/re/arts.md, "The click after the act", #4203).
    let point = playing.points.first().copied().unwrap_or(0.4);
    if playing.struck > 0 || !due(point, done) {
        if finished {
            end(commands);
        }
        return;
    }
    let at = creatures.get(playing.target).map_or_else(
        |_| here + transform.rotation * Vec3::X,
        |(_, at, ..)| at.translation(),
    );
    commands.entity(hero).insert(crate::hurled::Hurls {
        at,
        level: playing.level,
        factor: playing.factor,
        clip_left: playing.seconds * (1.0 - done.clamp(0.0, 1.0)),
    });
    arts.start(making.art);
    playing.struck = 1;
    playing.act();
}

/// Whether a kick at its point bursts its sparks and whether it strikes and may knock its target
/// back, the target being a creature of `health` that lives or not, or one that dies or lies dead
/// (`dying`): its sparks at any creature, its strike and knock at one living, as a body's entry
/// drops the strike (`0x507A6A` to `0x507D6F`, `0x548F60`; docs/re/arts.md, "The kicks").
pub(super) fn kicked(health: Option<&Health>, dying: bool) -> (bool, bool) {
    let lives = health.is_some_and(|health| health.current > 0);
    (health.is_some() || dying, lives)
}

/// A kick: one strike at its point, which may knock its target back (#650), its sparks at its
/// target living or dead ([`kicked`]).
pub(super) fn kick(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let hit = parts.hit();
    let due = act.due();
    let Around {
        commands,
        dice,
        creatures,
        dying,
        hits,
        ranks,
        sparks,
        ..
    } = around;
    let Parts {
        hero,
        making,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // One strike at its point, which may knock its target back; its clip plays on
    // to its end (#650). The Wood Elf's 1064 and the generic 1009 have none and
    // strike nothing, their regeneration not started (#3121).
    if playing.struck == 0 && playing.points.first().is_some_and(|&at| due(at, done)) {
        playing.struck = 1;
        let living = creatures.get(playing.target).ok();
        let (bursts, strikes) = kicked(
            living.map(|(.., health)| health),
            dying.contains(playing.target),
        );
        if bursts {
            sparks.write(Spark {
                art: making.art,
                by: hero,
                on: playing.target,
            });
        }
        if let Some((_, _, mind, _)) = living.filter(|_| strikes) {
            hits.write(hit(playing.target, playing));
            let knocks = knocks_back(
                &mut dice.0,
                playing.level,
                mind,
                is_boss(ranks, playing.target),
            );
            let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
            if knocks
                && let Some(left) =
                    record.and_then(|record| arts::knockback(record, playing.level, mind.level))
            {
                hit_clip(commands, playing.target, to_f32(left));
                commands.entity(playing.target).queue(stop).insert(Knocked {
                    by: hero,
                    left: to_f32(left),
                    held: 0.0,
                    throw: None,
                    unheld: false,
                });
            }
        }
        arts.start(making.art);
        playing.act();
    }
    if finished {
        end(commands);
    }
}
