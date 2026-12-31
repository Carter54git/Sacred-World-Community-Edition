//! The arts that strike once they play ([`attacke`], [`hardhit`], [`rundum`], [`smite`],
//! [`sweep`]; docs/re/arts.md, "An art in a strike", "A `Rundum`'s run"), each a function that
//! [`make`] calls by the art's style.

use super::*;

/// The Dwarf's sweep: below its first hit point its target and every hostile about it are
/// struck once (`0x514790` at `0x517BB5`).
pub(super) fn sweep(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let hit = parts.hit();
    let due = act.due();
    let combo = around.combo_runs();
    let Around {
        commands,
        creatures,
        dying,
        hits,
        blows,
        corpses,
        ways,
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
    // Once what is left of its clip is below its first hit point: its target alive and
    // every hostile creature alive about it, those at a part of its factor; then its
    // regeneration starts, with a target or without, and it ends at the next tick, its
    // clip playing on until the stance comes over it (`0x514790` at `0x517BB5`,
    // `0x517BDD`, `0x517BE4`; `arts::stance_at_act`), or once no combo runs (`sweep_ends`).
    let Some(&point) = playing.points.first() else {
        end(commands);
        return;
    };
    if playing.struck > 0 || !due(point, done) {
        sweep_ends(playing, making.art, combo);
        if finished {
            end(commands);
        }
        return;
    }
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    // Its target, any object living or dead, takes the strike; those about it on its layer alone
    // (`0x517BB5`, `0x600730`; docs/re/arts.md, "The Dwarf's").
    let target = creatures
        .get(playing.target)
        .ok()
        .map(|(_, at, ..)| {
            (
                at.translation(),
                ways.get(playing.target).ok().and_then(|way| way.level),
            )
        })
        .or_else(|| {
            let (_, at, _, stashed) = dying.get(playing.target).ok()?;
            let level = ways
                .get(playing.target)
                .ok()
                .map(|way| way.level)
                .or_else(|| stashed.map(|stashed| stashed.way.level))
                .or_else(|| {
                    corpses
                        .get(playing.target)
                        .ok()
                        .map(|(_, corpse)| corpse.level)
                })
                .flatten();
            Some((at.translation(), level))
        });
    if let (Some(record), Some((centre, target_level))) = (record, target) {
        if creatures.contains(playing.target) {
            blows.write(crate::sfx::Blow::Swing {
                striker: hero,
                air: None,
            });
        }
        hits.write(hit(playing.target, playing));
        sparks.write(Spark {
            art: making.art,
            by: hero,
            on: playing.target,
        });
        let part = arts::sweep_factor(record, playing.level);
        let about: Vec<Entity> = creatures
            .iter()
            .filter(|&(entity, at, mind, health)| {
                entity != playing.target
                    && mind.hostile()
                    && health.current > 0
                    && ways.get(entity).ok().and_then(|way| way.level) == target_level
                    && arts::sweep_reaches(record, (at.translation() - centre).xz().into())
            })
            .map(|(entity, ..)| entity)
            .collect();
        info!(
            "making: {} strikes its target and {} about it",
            making.art,
            about.len()
        );
        for entity in about {
            blows.write(crate::sfx::Blow::Swing {
                striker: hero,
                air: None,
            });
            hits.write(fight::Hit {
                share: part,
                ..hit(entity, playing)
            });
            sparks.write(Spark {
                art: making.art,
                by: hero,
                on: entity,
            });
        }
    }
    arts.start(making.art);
    playing.struck = 1;
    playing.act();
    sweep_ends(playing, making.art, combo);
}

/// Sets the Dwarf's 1084 `playing` to end at the next tick once it acted
/// (`arts::stance_at_act`), but while a combo runs (`combo`): it then plays on, its own clip in
/// play, until the combo's runner gives the next step below 0.3 of it left or ends the combo, the
/// runner putting its sub-state 2 back to 1 (`0x4FEEDB`–`0x4FEF0D`; docs/re/arts.md, "A hero's
/// combos").
pub(super) fn sweep_ends(playing: &mut Playing, art: u16, combo: bool) {
    if playing.struck > 0 && !combo && playing.stance.is_none() {
        playing.stance = arts::stance_at_act(art);
    }
}

/// The Gladiator's smite: its target and the hero's hostiles nearer it than the two's reach,
/// struck once (`0x4FF0B0`).
pub(super) fn smite(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let reach = parts.reach();
    let hit = parts.hit();
    let due = act.due();
    let Around {
        commands,
        creatures,
        hits,
        blows,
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
    // Its target and the hero's hostiles nearer it than the two's reach, once
    // (`0x4FF0B0`).
    if playing.struck == 0
        && playing
            .points
            .first()
            .is_some_and(|&point| due(point, done))
    {
        playing.struck = 1;
        // The hostiles about the target, by their distance from it (`0x4FF0B0`).
        let target = creatures.get(playing.target).ok();
        let within = target.map_or(0, |(_, _, mind, _)| reach(mind));
        let centre = target.map_or(here, |(_, at, ..)| at.translation());
        let others: Vec<(Entity, Candidate)> = nearest
            .hostiles
            .iter()
            .enumerate()
            .filter_map(|(index, &entity)| {
                let (_, at, mind, health) = creatures.get(entity).ok()?;
                Some((
                    entity,
                    Candidate {
                        id: u32::try_from(index).ok()?,
                        distance: whole_distance(at.translation(), centre),
                        reach: reach(mind),
                        hostile: mind.hostile() && health.current > 0,
                        alive: health.current > 0,
                    },
                ))
            })
            .collect();
        let target_id = others
            .iter()
            .find(|(entity, _)| *entity == playing.target)
            .map(|&(_, c)| c.id);
        let candidates: Vec<Candidate> = others.iter().map(|&(_, c)| c).collect();
        let mut struck: Vec<Entity> = Vec::new();
        if target.is_some() && target_id.is_none() {
            struck.push(playing.target);
        }
        for id in arts::smitten(target_id, &candidates, within) {
            if let Some(&(entity, _)) = usize::try_from(id).ok().and_then(|index| others.get(index))
            {
                struck.push(entity);
            }
        }
        info!("making: {} strikes {} creatures", making.art, struck.len());
        for entity in struck {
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
        // It plays on to its end after the stance (`0x4FFB3A`, #4264).
        arts.start(making.art);
        playing.act();
    } else if finished {
        end(commands);
    }
}

/// An `Attacke`: its strikes at its points, its last one its act.
pub(super) fn attacke(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let reach = parts.reach();
    let hit = parts.hit();
    let due = act.due();
    let ready = act.ready();
    let Around {
        commands,
        speed,
        factors,
        graphs,
        creatures,
        hits,
        blows,
        fires,
        sparks,
        places,
        nearest,
        ..
    } = around;
    let Parts {
        hero,
        making,
        holding,
        here,
        clips,
        ref mut transform,
        ref mut player,
        ref mut transitions,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        standing,
        gun_held,
        ref mut playing,
        ..
    } = *act;
    // Its strikes at its points, then its clip plays on to its end, its last strike
    // its act (seen for 1059, docs/re/arts.md, "The click after the act", #4203).
    // With no hit points its act is marked at its first run past the blend and it plays
    // on so too (#4264).
    let Some(&point) = playing.points.get(playing.struck) else {
        if playing.points.is_empty() && ready {
            playing.act();
        }
        if finished && playing.lost {
            cut_art(commands, hero);
        } else if finished {
            end(commands);
        }
        return;
    };
    if !ready {
        if finished {
            end(commands);
        }
        return;
    }
    // The Dwarf's with a gun skips the replacement search and standing-slot end (`0x514B8D`–
    // `0x514BA7` jumping to `0x514CA8`) and fires at each hit point at its one target, alive or
    // not, at any distance (`0x514B62` to `0x514CA8`, `0x514E8F`).
    if making.art == arts::DWARF_ATTACKE && gun_held {
        if !due(point, done) {
            if finished {
                end(commands);
            }
            return;
        }
        fires.write(crate::sfx::Gunfire { shooter: hero });
        // The Dwarf's `1080` turns to its target, or the order's point where the id names none,
        // at every hit point (`0x514D02`–`0x514D64`; docs/re/arts.md, "An art in a strike").
        let at = places
            .get(playing.target)
            .ok()
            .map_or(playing.point, GlobalTransform::translation);
        let toward = (at - here).with_y(0.0);
        if toward.length() > f32::EPSILON {
            transform.rotation = hero::facing(toward);
        }
        if playing.struck == 0 {
            arts.start(making.art);
        }
        if creatures.contains(playing.target) {
            blows.write(crate::sfx::Blow::Swing {
                striker: hero,
                air: None,
            });
            hits.write(hit(playing.target, playing));
        }
        if places.contains(playing.target) {
            sparks.write(Spark {
                art: making.art,
                by: hero,
                on: playing.target,
            });
        }
        playing.struck += 1;
        if playing.struck >= playing.points.len() {
            playing.act();
        }
        return;
    }
    // At every post-blend run before `+0x16C` is set (the last strike), all eight executors run
    // the target lookup, alive-and-reach test, hostile replacement (with turn) and standing-slot
    // end before testing whether the next hit point is due (`0x4FF471`–`0x4FF5C8`,
    // `0x503CFD`–`0x503E2D`, `0x514B33`–`0x514CA8`, `0x519687`–`0x5197B5`; docs/re/arts.md,
    // "An art in a strike").
    // Its target gone from the world, its id naming no object, where a dying or dead body
    // still names one (`arts::attacke_target_gone`).
    if !places.contains(playing.target) {
        match arts::attacke_target_gone(arts.kind) {
            // At the next tick, its clip playing on, a running combo ending with it.
            arts::TargetGone::Ends => {
                playing.struck = playing.points.len();
                playing.stance = Some(1);
                playing.lost = true;
                playing.act();
            }
            // The Dwarf's (`0x514B5C`–`0x514CA8`): goes on to its hit points, turning to the
            // order's point and striking nothing at each.
            arts::TargetGone::Points if due(point, done) => {
                if making.art == arts::DWARF_ATTACKE {
                    fires.write(crate::sfx::Gunfire { shooter: hero });
                }
                let toward = (playing.point - here).with_y(0.0);
                if toward.length() > f32::EPSILON {
                    transform.rotation = hero::facing(toward);
                }
                if playing.struck == 0 {
                    arts.start(making.art);
                }
                playing.struck += 1;
                if playing.struck >= playing.points.len() {
                    playing.act();
                }
            }
            arts::TargetGone::Points | arts::TargetGone::PlaysOn if finished => end(commands),
            arts::TargetGone::Points | arts::TargetGone::PlaysOn => {}
        }
        return;
    }
    let candidate = |(_, at, mind, health): (Entity, &GlobalTransform, &Mind, &Health)| Candidate {
        id: 0,
        distance: whole_distance(at.translation(), here),
        reach: reach(mind),
        hostile: mind.hostile() && health.current > 0,
        alive: health.current > 0,
    };
    let listed: Vec<(Entity, Candidate)> = nearest
        .hostiles
        .iter()
        .filter_map(|&entity| Some((entity, candidate(creatures.get(entity).ok()?))))
        .collect();
    let found = creatures.get(playing.target).ok().map(candidate);
    let Some(chosen) = attacke_next(playing.target, found, &listed) else {
        // With no target left it plays the standing clip over its own, which empties its queued
        // stance, marks its act and ends at the second tick, the Dwarf's at the next
        // (docs/re/arts.md, "The art's later clips", "Which arts end at their act", #4264).
        let blend = arts::clip_blend(arts::attacke_end_blend(arts.kind), 1.0);
        let factor = factors.of_node(Some(&**graphs), clips.graph(), standing);
        transitions
            .play(player, standing, Duration::from_secs_f32(blend))
            .repeat()
            .set_speed(speed.0 * factor);
        playing.struck = playing.points.len();
        playing.stance = Some(arts::attacke_end_counted(arts.kind));
        playing.act();
        return;
    };
    // Every `Attacke` writes the replacement target and turns its maker toward it immediately on
    // this tick (`0x44DD90`; docs/re/arts.md, "An art in a strike").
    if chosen != playing.target {
        if let Ok((_, at, ..)) = creatures.get(chosen) {
            let toward = (at.translation() - here).with_y(0.0);
            if toward.length() > f32::EPSILON {
                transform.rotation = hero::facing(toward);
            }
        }
        playing.target = chosen;
    }
    if !due(point, done) {
        if finished {
            end(commands);
        }
        return;
    }
    // The Dwarf's `1080` turns to its target at every hit point (`0x514D02`–`0x514D64`).
    if making.art == arts::DWARF_ATTACKE {
        fires.write(crate::sfx::Gunfire { shooter: hero });
        if let Ok((_, at, ..)) = creatures.get(chosen) {
            let toward = (at.translation() - here).with_y(0.0);
            if toward.length() > f32::EPSILON {
                transform.rotation = hero::facing(toward);
            }
        }
    }
    if playing.struck == 0 {
        arts.start(making.art);
    }
    blows.write(crate::sfx::Blow::Swing {
        striker: hero,
        air: None,
    });
    hits.write(hit(chosen, playing));
    sparks.write(Spark {
        art: making.art,
        by: hero,
        on: chosen,
    });
    // The Gladiator's bare-handed one holds its creature, without ending what it does (#3429).
    if let Some(seconds) = arts::attacke_holds(making.art, holding.map(|holding| holding.0.class)) {
        commands
            .entity(chosen)
            .entry::<Mind>()
            .and_modify(move |mut mind| mind.held_at_least(seconds));
    }
    playing.struck += 1;
    if playing.struck >= playing.points.len() {
        playing.act();
    }
}

/// The creature that an `Attacke` strikes at its next hit point (`arts::attacke_target`): its
/// target `target` while it lives within the reach and 45 (`found`, none for a dying or dead
/// body), else the first of the hero's list of hostiles `listed`, nearest first, alive and
/// hostile within them; none ends the art. The candidates' ids are set here.
pub(crate) fn attacke_next(
    target: Entity,
    found: Option<Candidate>,
    listed: &[(Entity, Candidate)],
) -> Option<Entity> {
    let id = |index: usize| u32::try_from(index).unwrap_or(u32::MAX);
    let others: Vec<Candidate> = listed
        .iter()
        .enumerate()
        .map(|(index, &(_, c))| Candidate { id: id(index), ..c })
        .collect();
    let current = match listed.iter().position(|&(entity, _)| entity == target) {
        Some(index) => others.get(index).copied(),
        None => found.map(|c| Candidate {
            id: id(listed.len()),
            ..c
        }),
    };
    let dead = Candidate {
        id: id(listed.len()),
        distance: u32::MAX,
        reach: 0,
        hostile: false,
        alive: false,
    };
    let current = current.unwrap_or(dead);
    let chosen = attacke_target(Some(current), &others)?;
    if chosen == current.id {
        return Some(target);
    }
    usize::try_from(chosen)
        .ok()
        .and_then(|index| listed.get(index))
        .map(|&(entity, _)| entity)
}

/// A `Hardhit`: one strike at its point.
pub(super) fn hardhit(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let hit = parts.hit();
    let due = act.due();
    let Around {
        commands,
        speed,
        factors,
        graphs,
        creatures,
        hits,
        blows,
        fires,
        sparks,
        ..
    } = around;
    let Parts {
        hero,
        making,
        clips,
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
    // One strike at its point, then its clip plays on to its end (seen for 1058,
    // docs/re/arts.md, "The art's end and the stance after it", #4203).
    if playing.struck == 0 && due(hardhit_point(&playing.points), done) {
        // The Dwarf's fires a gun held at its point (`0x515298`).
        if making.art == arts::DWARF_HARDHIT {
            fires.write(crate::sfx::Gunfire { shooter: hero });
        }
        if creatures.get(playing.target).is_ok() {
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
        arts.start(making.art);
        playing.struck = 1;
        playing.act();
        // An art that cuts its clip at its act plays the standing clip; the Dwarf's `Hardhit`
        // 1079 plays its clip on and still sets sub-state 2 (`0x515500`, `0x515507`) to end at the
        // next tick (`stance_at_act`).
        if let Some(blend) = arts::act_cut(making.art) {
            let factor = factors.of_node(Some(&**graphs), clips.graph(), standing);
            transitions
                .play(
                    player,
                    standing,
                    Duration::from_secs_f32(arts::clip_blend(blend, 1.0)),
                )
                .repeat()
                .set_speed(speed.0 * factor);
        }
        playing.stance = arts::stance_at_act(making.art);
    } else if finished {
        end(commands);
    }
}

/// Whether the Dwarf's `Rundum` with a gun ends after the shots of this run: its run past its last
/// hit point, `ready` (`Act::ready`), marks its act, the first such run where its clip has none,
/// and it plays on to the second tick after its stance (`finished`), as the original's sets its
/// ending flag alone there (`0x516017`, `0x516025`; docs/re/arts.md, "Which arts end at their
/// act").
pub(super) fn gun_rundum_ends(playing: &mut Playing, ready: bool, finished: bool) -> bool {
    if ready && playing.fired >= playing.points.len() {
        playing.act();
    }
    finished
}

/// A `Rundum` or the whirling blow: its strikes about its weapon's or its hand's bone until its
/// clip ends, and the Dwarf's with a gun his shots at its hit points (`0x515C21` to
/// `0x516028`).
pub(super) fn rundum(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let reach = parts.reach();
    let hit = parts.hit();
    let due = act.due();
    let ready = act.ready();
    let Around {
        commands,
        tick,
        dice,
        creatures,
        children,
        bones,
        hits,
        blows,
        ranks,
        fires,
        sparks,
        worn,
        wielded,
        places,
        ..
    } = around;
    let Parts {
        hero,
        making,
        holding,
        here,
        ref mut transform,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        gun_held,
        ref mut playing,
        ..
    } = *act;
    // The Dwarf's with a gun fires at each of its clip's hit points, its target first,
    // the gathered three in turn, the fifth at no one, turning to each, its last marking
    // its act, its clip playing on to its stance (`0x515C21` to `0x516028`, #3122); each
    // shot at the world's first tick after its point, as its executor runs (seen, #3607).
    if making.art == arts::DWARF_RUNDUM && gun_held {
        while tick.seconds.is_some()
            && playing
                .points
                .get(playing.fired)
                .is_some_and(|&point| due(point, done))
        {
            let shot = playing.fired;
            let whom = arts::gun_rundum_shot(shot, Some(playing.target), &playing.gathered)
                .filter(|&whom| places.contains(whom));
            // At an object of the shot's word, alive or not, at any distance; with
            // none toward the order's point, striking nothing.
            let at = whom
                .and_then(|whom| places.get(whom).ok())
                .map_or(playing.point, GlobalTransform::translation);
            let toward = (at - here).with_y(0.0);
            if toward.length() > f32::EPSILON {
                transform.rotation = hero::facing(toward);
            }
            info!(
                "making: {}'s shot {shot} with a gun at {whom:?}, {} gathered",
                making.art,
                playing.gathered.len()
            );
            fires.write(crate::sfx::Gunfire { shooter: hero });
            if let Some(whom) = whom {
                if creatures.contains(whom) {
                    blows.write(crate::sfx::Blow::Swing {
                        striker: hero,
                        air: None,
                    });
                    hits.write(hit(whom, playing));
                }
                sparks.write(Spark {
                    art: making.art,
                    by: hero,
                    on: whom,
                });
            }
            // The first starts its regeneration, of the group 0 (`0x515FB3`).
            if shot == 0 {
                arts.start_with(making.art, 1.0, None);
            }
            playing.fired += 1;
        }
        if gun_rundum_ends(playing, ready, finished) {
            end(commands);
        }
        return;
    }
    // The Gladiator's, and the Dwarf's without a gun, start their regeneration below
    // a part of the clip left, once, of the group 0 (`0x500CCC`, `0x51556D`; #3011,
    // #4073).
    if let Some(left) = arts::rundum_starts_late(making.art)
        && !playing.regenerated
        && due(1.0 - left, done)
    {
        arts.start_with(making.art, 1.0, None);
        playing.regenerated = true;
    }
    if finished {
        end(commands);
        return;
    }
    // It looks for the creatures about its bones as its executor runs, on the
    // world's tick (docs/re/arts.md, "At the world's ticks") once its clip has blended
    // in, the Gladiator's from 0.3 of its clip and the Dwarf's without a gun from 0.4
    // (#4083).
    if !arts::rundum_looks(making.art, done) || !ready {
        return;
    }
    // The Seraphim's whirl 1020 and her `Rundum` 1069 share `0x504F37`–`0x504F61`: they start no
    // regeneration on their first run (`arts::rundum_starts`), instead starting once on their
    // first sub-state-1 tick past the blend (`ready`) with the group 0.
    if arts::rundum_starts(making.art).is_none()
        && arts::rundum_starts_late(making.art).is_none()
        && !playing.regenerated
    {
        arts.start_with(making.art, 1.0, None);
        playing.regenerated = true;
    }
    // The tables apart from the arts, whose regeneration each strike starts.
    let tables = std::sync::Arc::clone(&arts.tables);
    let Some(record) = tables.weapon_arts.iter().find(|a| a.id == making.art) else {
        return;
    };
    // About the effects' bone of the item in the right hand, else the hand's own,
    // its radius truncated; then about the bone of the item in the left hand, its
    // radius whole (docs/re/arts.md, "A `Rundum`'s run", #3120).
    let held_bone = |half: usize| {
        wielded
            .iter()
            .find(|(_, hand, by)| by.0 == hero && hand.half() == half)
            .and_then(|(model, ..)| bone(model, &WEAPON_BONES, children, (bones, worn)))
    };
    let hand = || bone(hero, &[HAND_BONE], children, (bones, worn));
    let class = holding.map(|holding| holding.0.class);
    for (point, truncated) in arts::rundum_points(
        (making.art, class),
        (held_bone(1), hand),
        held_bone(0),
        here,
    ) {
        let radius = |reach| {
            let radius = rundum_radius(record, playing.level, reach);
            if truncated { radius.trunc() } else { radius }
        };
        let found: Vec<(Entity, Candidate)> = creatures
            .iter()
            .enumerate()
            .map(|(index, (entity, at, mind, health))| {
                (
                    entity,
                    Candidate {
                        id: u32::try_from(index).unwrap_or(u32::MAX),
                        distance: whole_distance(at.translation(), point),
                        reach: reach(mind),
                        hostile: mind.hostile() && health.current > 0,
                        alive: health.current > 0,
                    },
                )
            })
            .collect();
        let last = playing.last.and_then(|last| {
            found
                .iter()
                .find(|(entity, _)| *entity == last)
                .map(|&(_, c)| c.id)
        });
        let candidates: Vec<Candidate> = found.iter().map(|&(_, c)| c).collect();
        if let Some(&(chosen, _)) = rundum_target(&candidates, radius, last)
            .and_then(|id| usize::try_from(id).ok())
            .and_then(|index| found.get(index))
        {
            blows.write(crate::sfx::Blow::Swing {
                striker: hero,
                air: None,
            });
            hits.write(hit(chosen, playing));
            sparks.write(Spark {
                art: making.art,
                by: hero,
                on: chosen,
            });
            playing.last = Some(chosen);
            // A fifth of its time again for each new creature struck, by its class
            // (`arts::rundum_hops`).
            if arts::rundum_hops(making.art) {
                arts.start_with(making.art, arts::RUNDUM_HOP, Some(making.art));
            }
            // The whirling blow knocks back each creature it strikes by a kick's roll
            // (`0x5038F0` at `0x50522A`), and so does the Dark Elf's 1065 (`arts::rundum_knockback`).
            let knockback = if playing.style == Style::Whirl {
                Some(to_f32(arts::whirl_knockback(record, playing.level)))
            } else {
                arts::rundum_knockback(making.art)
            };
            if let Some(left) = knockback
                && let Ok((_, _, mind, _)) = creatures.get(chosen)
                && knocks_back(&mut dice.0, playing.level, mind, is_boss(ranks, chosen))
            {
                commands.entity(chosen).queue(stop).insert(Knocked {
                    by: hero,
                    left,
                    held: 0.0,
                    throw: None,
                    unheld: false,
                });
            }
        }
    }
}
