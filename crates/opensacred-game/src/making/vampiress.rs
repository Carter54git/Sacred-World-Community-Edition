//! The Vampiress's arts once they play ([`kiss`], [`dominate`], [`bats`], [`master_bite`],
//! [`raise`], [`summon`], [`bite`], [`dash`], [`changeling`]; docs/re/arts.md, "The
//! Vampiress's"), each a function that [`make`] calls by the art's style.

use super::*;

/// The Vampiress's death's kiss: below 0.6 left of its clip a skull leaves her neck and homes
/// on its target (`0x51042C`).
pub(super) fn kiss(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        children,
        bones,
        worn,
        ..
    } = around;
    let Parts {
        hero,
        making,
        here,
        ref mut body,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.6 left of its clip a skull leaves her neck and homes on its target,
    // cursing each hostile creature it touches (`0x51042C`, `spells::kiss`); its
    // regeneration starts; its clip plays on to its end.
    if playing.struck > 0 || !due(1.0 - arts::KISSES, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    // Its regeneration as the skull leaves her, whatever its target (`0x50E6C0`,
    // #2827).
    arts.start(making.art);
    if let Some(record) = arts.tables.weapon_arts.iter().find(|a| a.id == making.art) {
        let neck = bone(hero, &[NECK], children, (bones, worn)).unwrap_or(here + Vec3::Y * 100.0);
        crate::spells::kiss(
            commands,
            (hero, playing.target),
            neck,
            (
                arts::curse(record, playing.level),
                arts::bleed_value(record, playing.level),
            ),
            arts::skull_life(record, playing.level),
            body.level(),
        );
        info!(
            "making: {} sends its skull at {}",
            making.art, playing.target
        );
    }
}

/// Her domination: below 0.6 left of its clip its target, no boss nor champion, is stopped
/// under the effect 13 (`0x50E6C0`).
pub(super) fn dominate(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        creatures,
        ranks,
        experience,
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
    // Below 0.6 left of its clip its target, no boss nor champion, is stopped and takes
    // the effect 13, under which it does not fight her (`ai`); its clip plays on to its
    // end (`0x50E6C0`).
    if playing.struck > 0 || !due(1.0 - arts::DOMINATES, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    // Its regeneration starts there, whatever the target, with the group 1024 for
    // both arts (`0x51258F`–`0x5125A9`, `0x512CCB`, #4073).
    arts.start_with(making.art, 1.0, Some(arts::DOMINATION));
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    let ranked = ranks.get(playing.target).map(|rank| rank.0).ok();
    let common = !matches!(
        ranked,
        Some(opensacred_rules::fight::Rank::Boss | opensacred_rules::fight::Rank::Champion)
    );
    // A target dead or turned to her side since the order takes nothing (docs/decisions/arts.md,
    // "Domination and bite of a living foe alone").
    if let (Some(record), Ok((_, _, mind, health))) = (record, creatures.get(playing.target))
        && mind.hostile()
        && health.current > 0
        && common
    {
        let seconds = arts::domination_seconds(record, playing.level, health.level);
        dominated(commands, playing.target, seconds, experience.level);
        // Its object 857 at it (`0x5124CE`), looping `VAMP_BEHERRSCHUNG_LOOP` while
        // it lives, its ring about its neck (`vamp_sights`).
        commands.entity(playing.target).with_child((
            crate::hums::Hum(DOMINATION_LOOP),
            crate::spells::Fades(opensacred_rules::particles::Domination::life(seconds)),
            Transform::default(),
        ));
        crate::vamp_sights::dominate(commands, playing.target, seconds);
        info!(
            "making: {} dominates {} for {seconds} s",
            making.art, playing.target
        );
    }
}

/// Her domination's `target` stopped where it stands, unheld, its walk and strike ended, and
/// given the effect 13 for `seconds` of the whole value `level`, her level (`0x512445`–`0x5124B5`;
/// docs/re/arts.md, "The Vampiress's").
pub(super) fn dominated(commands: &mut Commands, target: Entity, seconds: f32, level: u32) {
    let effect = opensacred_rules::fight::Effect {
        whole: i32::try_from(level).unwrap_or(i32::MAX),
        ..opensacred_rules::fight::Effect::new(arts::DOMINATED, 0.0)
    };
    let mut dominated = commands.entity(target);
    dominated.remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
    dominated
        .entry::<Mind>()
        .and_modify(|mut mind| mind.stopped());
    dominated
        .entry::<crate::effects::Effects>()
        .or_default()
        .and_modify(move |mut effects| effects.add(effect, seconds));
}

/// Her bats: below 0.87 left of its clip a bat of its type beside her as her follower
/// (`0x50E6C0`).
pub(super) fn bats(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around { commands, .. } = around;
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
    // Below 0.87 left of its clip a bat of its type beside her as her follower, her
    // older bats of that type beyond its number killed; its regeneration starts; its
    // clip plays on to its end (`0x50E6C0`).
    if playing.struck > 0 || !due(1.0 - arts::BATS, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    arts.start(making.art);
    crate::followers::bats(
        commands,
        hero,
        arts::bat(making.art),
        arts::bats_most(playing.level),
    );
}

/// Her master's bite: below 0.6 left of its clip its target, if the bite takes it, has its
/// sides turned over (`0x50E6C0`).
pub(super) fn master_bite(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        experience,
        creatures,
        ranks,
        sizes,
        ..
    } = around;
    let Parts {
        making,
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
    // Below 0.6 left of its clip its target, of no big type and below her bound,
    // takes the effect 14 for 12 + 3·L s, which turns
    // its sides over, so that it fights its old friends (seen); its clip plays on to
    // its end (`0x50E6C0`).
    if playing.struck > 0 || !due(1.0 - arts::MASTER_BITES, done) {
        if finished {
            end(commands);
        }
        return;
    }
    // Its regeneration once it has a target of no big type (`0x426CB0`), whether its
    // level lets it take it or not; without one it waits at each frame, and a clip
    // that ends so starts none (`0x50E6C0` at `0x50FF4D`, #2827).
    if !creatures
        .get(playing.target)
        .is_ok_and(|(_, _, mind, _)| !mind.big)
    {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    arts.start(making.art);
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    let boss = ranks
        .get(playing.target)
        .is_ok_and(|rank| rank.0 == opensacred_rules::fight::Rank::Boss);
    // A target dead or turned to her side since the order takes nothing (docs/decisions/arts.md,
    // "Domination and bite of a living foe alone").
    if let (Some(record), Ok((_, _, mind, health))) = (record, creatures.get(playing.target))
        && mind.hostile()
        && health.current > 0
        && arts::master_bites(
            mind.big,
            health.level,
            boss,
            experience.level,
            playing.level,
        )
    {
        let seconds = arts::master_bite_seconds(record, playing.level);
        // Its three ghosts about its head, each lighting where she stands
        // (`0x50FC88`, #3062).
        let size = sizes
            .get(playing.target)
            .map_or(crate::arrows::size(0), |size| size.0);
        crate::bite_sights::master_bite(
            commands,
            playing.target,
            (size, seconds),
            transform.translation,
        );
        let effect = opensacred_rules::fight::Effect {
            whole: 1,
            art: u32::from(making.art),
            ..opensacred_rules::fight::Effect::new(opensacred_rules::spells::CONVERTED, 0.0)
        };
        let mut bitten = commands.entity(playing.target);
        bitten.remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
        bitten
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| effects.add(effect, seconds));
        info!(
            "making: {} turns {} over for {seconds} s",
            making.art, playing.target
        );
    }
}

/// Her awakening: below 0.6 left of its clip its dead creature rises as her follower
/// (`0x511088`).
pub(super) fn raise(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        experience,
        corpses,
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
    // Below 0.6 left of its clip its dead creature rises as her follower, its level
    // `⌊3·L + 0.4·l⌋`, for twice its factor in seconds (the effect 29); its
    // regeneration starts; its clip plays on to its end (`0x511088`).
    if playing.struck > 0 || !due(1.0 - arts::RAISES, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    arts.start(making.art);
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    if let Some(record) = record
        && let Ok((corpse, _)) = corpses.get(playing.target)
    {
        // Its object 866 at the corpse (`0x51127E`): its pentagram under it, with its sound
        // (`vamp_sights`).
        crate::vamp_sights::raise(commands, playing.target, corpse.translation());
        crate::followers::raise(
            commands,
            hero,
            playing.target,
            arts::raised_level(experience.level, playing.level),
            Some(arts::raised_seconds(record, playing.level)),
        );
    }
}

/// Her call of the wolf: below 0.6 left of its clip a summoning about its point makes her a
/// wolf for her follower (`0x512A13`, `0x512AEC`).
pub(super) fn summon(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        experience,
        dice,
        heights,
        ..
    } = around;
    let Parts {
        hero,
        making,
        here,
        by_day,
        ref mut body,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.6 left of its clip a summoning at the first point about the call's that a
    // straight way from her reaches, which makes her a wolf of her level and the
    // call's for her follower; its regeneration starts whether one is made or not;
    // its clip plays on to its end (`0x512A13`, `0x512AEC`).
    if playing.struck > 0 || !due(1.0 - arts::SUMMONS, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    arts.start(making.art);
    let level = body.level();
    let reaches = |[x, z]: [f32; 2]| {
        heights.walkable_on(crate::paths::cell_of(x, z), level)
            && crate::paths::straight(here.xz(), Vec2::new(x, z), |cell| {
                heights
                    .straight_level(cell, level)
                    .is_some_and(|at| heights.walkable_on(cell, at))
            })
    };
    let point = [playing.point.x, playing.point.z];
    match arts::summoning_point(point, &mut dice.0, reaches) {
        Some([x, z]) => crate::followers::summon(
            commands,
            hero,
            opensacred_rules::casts::summoned(arts.kind, 0),
            arts::wolf_level(experience.level, playing.level, !by_day),
            Vec3::new(x, here.y, z),
        ),
        None => info!("making: {} finds no point to summon at", making.art),
    }
}

/// Her blood bite: below 0.9 left of its clip its target is held and drained of health that
/// she takes (`0x50E6C0`).
pub(super) fn bite(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let hit = parts.hit();
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        creatures,
        dying,
        hits,
        heights,
        ..
    } = around;
    let Parts {
        hero,
        making,
        ref mut transform,
        ref mut body,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.9 left of its clip its target is held with the effect 15 and struck with
    // a fixed physical damage of its drain, and she takes as much health as a heal,
    // her poisons cured; its clip plays on to its end (`0x50E6C0`).
    if playing.struck > 0 || !due(1.0 - arts::BITES, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    // Its regeneration, with a target or none, whatever her bones and her beam reach
    // (`0x50E6C0` at `0x510418`, #2827).
    arts.start(making.art);
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    // Her star at her spine where her target is a creature (`0x50FFAC`, #3062).
    if creatures.contains(playing.target) || dying.contains(playing.target) {
        crate::bite_sights::bite(commands, hero);
    }
    // Her beam from her spine to its (`beams`, #2119), whose line, which a cell it may
    // not pass cuts short, the bite's hold and drain go with (`0x510140`, `0x604030`,
    // #2123; docs/decisions/arts.md, "Bite by its beam's line").
    crate::beams::lay(
        commands,
        (
            crate::beams::End::spine(hero),
            crate::beams::End::spine(playing.target),
        ),
        opensacred_rules::particles::BITE_BEAM,
    );
    let target = creatures
        .get(playing.target)
        .ok()
        .map(|(_, at, mind, health)| (at.translation(), mind.hostile() && health.current > 0))
        .or_else(|| {
            dying
                .get(playing.target)
                .ok()
                .map(|(_, at, ..)| (at.translation(), false))
        });
    if let (Some(record), Some((at, strikes))) = (record, target)
        && crate::paths::laser_reaches(transform.translation, at, |cell| {
            heights.passes(cell, body.level())
        })
    {
        let drain = arts::bite_drain(record, playing.level);
        // Its star at its spine, as the bite reaches it (`0x51014D`, #3062).
        crate::bite_sights::bite(commands, playing.target);
        let effect = opensacred_rules::fight::Effect {
            art: u32::from(making.art),
            ..opensacred_rules::fight::Effect::new(opensacred_rules::fight::TIME, 0.0)
        };
        // Its effect 15 freezes it in what it does (`npc_time`).
        commands
            .entity(playing.target)
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| effects.add(effect, arts::BITE_HOLD));
        // Her health by her own event 6 of the sub-kind 3, the heal's, which cures
        // her poisons too (`0x510248` to `0x5102DC`, #3213), before the strike and
        // whatever the strike's handler drops (docs/re/arts.md, "The Vampiress's", 1030).
        commands
            .entity(hero)
            .entry::<Health>()
            .and_modify(move |mut health| {
                health.current = (health.current + drain).min(health.most);
            });
        crate::effects::heal_cures(commands, hero);
        // A record of fixed damages of the kind 0, which takes no hit chance
        // (`0x5102EA`–`0x5103CE`, `0x56B939`, #4106); dropped where the target is dead
        // or no foe (`0x531DD3`–`0x531E9A`).
        if strikes {
            hits.write(fight::Hit {
                share: 1.0,
                fixed: Some([to_f32(drain), 0.0, 0.0, 0.0]),
                kind: fight::Kind::Plain,
                ..hit(playing.target, playing)
            });
        }
        info!("making: {} drains {drain}", making.art);
    }
}

/// Her dash: below 0.8 left of its clip she runs her line and is put at its point
/// (`0x50E6C0`, `0x50F980`).
pub(super) fn dash(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        tick,
        heights,
        ..
    } = around;
    let Parts {
        hero,
        making,
        ref mut transform,
        ref mut body,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.8 left of its clip, at the world's first tick past it as her executor
    // runs (#4071), she runs her line, put via `0x5FCCB0` at every 30th step (`0x50F7ED`)
    // with a figure of her in red sparks (`0x50F857`, #3468, #4126), is put at its point
    // (`0x50F967`), starts its regeneration and plays on to its end after the stance
    // (`0x50E6C0`, `0x50F980`, #4264).
    let dashes = playing.struck == 0 && due(1.0 - arts::DASHES, done);
    if dashes && tick.seconds.is_some() {
        let places = std::mem::take(&mut playing.figures);
        let level = body.level();
        for &place in &places {
            body.step_put(heights, place, level);
        }
        commands.queue(move |world: &mut World| {
            crate::group_looks::figures_at(world, hero, &places, arts::DASH_SPARKS);
        });
        body.teleport_at(transform, playing.point, level, heights);
        arts.start(making.art);
        playing.struck = 1;
        playing.act();
    } else if finished {
        end(commands);
    }
}

/// Her change of form: below 0.5 left of its clip into her night's form or back to her day's
/// (`0x50E6C0`, `0x557040`).
pub(super) fn changeling(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around { commands, .. } = around;
    let Parts {
        making,
        holding,
        by_day,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Below 0.5 left of its clip the Vampiress changes her form: 1022 into her
    // night's for its time and its regeneration started, 1023 back to her day's, the
    // change setting 1022's regeneration whole again (seen; `0x50E6C0`, `0x557040`);
    // its clip plays on to its end, the new form's model playing it on (#4124).
    if playing.struck > 0 || !due(1.0 - arts::CHANGES, done) {
        if finished {
            end(commands);
        }
        return;
    }
    playing.struck = 1;
    playing.act();
    let night = making.art == 1022;
    let seconds = arts
        .tables
        .weapon_arts
        .iter()
        .find(|a| a.id == making.art)
        .map_or(0.0, |record| {
            arts::changeling_seconds(
                record,
                playing.level,
                by_day,
                holding.map_or(1.0, |holding| holding.0.sets.night_form_times()),
            )
        });
    // Her change's event with no ring (`0x51285A`, `0x512963`, #4249).
    commands.trigger(crate::forms::Change {
        night,
        seconds,
        again: false,
        ring: false,
    });
    // 1022 its own start; 1023 its own only out of her night's form, which it is
    // made in, so none then (`0x5129D7`); her change of form then sets her day's
    // arts' waits whole (`forms`, `0x557040`; #2995).
    if night || arts.kind != opensacred_rules::arts::VAMPIRESS_BY_NIGHT {
        arts.start(making.art);
    }
}
