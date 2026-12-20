//! The Dwarf's guns once they play ([`guns()`]: his flamethrower, mortar and cannon;
//! docs/re/arts.md, "The Dwarf's"), a function that [`make`] calls by the art's style.

use super::*;

/// How far ahead of the cannon's clip's first hit point its flash comes, a share of the clip for
/// each unit of the clips' rate (the double `0x890F08`, tested at `0x5172BB`–`0x5172CF`).
const CANNON_FLASH_LEAD: f32 = 0.05;

/// What a run of the flamethrower does, `left` of its clip still to play (`0x516D45`): its flames
/// burn while `left` lies below the first of [`arts::FLAMES`], and end below the second. Its runs
/// come at the world's ticks alone ([`Act::ready`]): at a frame between them, `runs` false, it
/// does neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flames {
    /// Nothing at this frame.
    Wait,
    /// The creatures along its line burn.
    Burn,
    /// The flames end, its act marked.
    End,
}

impl Flames {
    /// What its run does at a frame where it `runs` or not, `left` of its clip still to play.
    pub(super) fn at(left: f32, runs: bool) -> Self {
        if !runs || left >= arts::FLAMES[0] {
            Self::Wait
        } else if left < arts::FLAMES[1] {
            Self::End
        } else {
            Self::Burn
        }
    }
}

/// How far the cannon's shot from `from` along the unit `direction` on `level` reaches: by steps
/// of [`arts::CANNON_STEP`], at most [`arts::CANNON_STEPS`], to the last before the first whose
/// cell it may not pass, one that may be neither walked on nor flown over by an arrow
/// ([`crate::terrain::Heights::passes`], `0x636A60`).
pub(super) fn cannon_reach(
    heights: &crate::terrain::Heights,
    from: Vec2,
    direction: Vec2,
    level: crate::terrain::Level,
) -> f32 {
    let mut reach = 0.0;
    for step in 1..=arts::CANNON_STEPS {
        let at = from + direction * arts::CANNON_STEP * to_f32(step);
        if !heights.passes(crate::paths::cell_of(at.x, at.y), level) {
            break;
        }
        reach = arts::CANNON_STEP * to_f32(step);
    }
    reach
}

/// The Dwarf's flamethrower, mortar and cannon, their damages by his multipliers and his gun's
/// (`0x514790`, `0x4D21C0`).
pub(super) fn guns(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    // Its executor's runs, at the world's ticks once its clip has blended in, which alone burn,
    // end the flames and turn him (docs/re/arts.md, "At the world's ticks").
    let runs = act.ready();
    let Around {
        commands,
        tick,
        rules,
        dice,
        creatures,
        hits,
        ranks,
        sizes,
        ways,
        points,
        heights,
        impacts,
        ..
    } = around;
    let Parts {
        hero,
        making,
        combat,
        here,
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
    // The Dwarf's guns (`0x514790`), their damages by his multipliers and his gun's
    // factor, his `a2`'s and his skill 2's (`0x4D21C0`).
    let Some(record) = arts
        .tables
        .weapon_arts
        .iter()
        .find(|a| a.id == making.art)
        .cloned()
    else {
        end(commands);
        return;
    };
    let multipliers = combat.map_or([1.0; 4], |combat| combat.multipliers);
    // His clips' rate `r`, the casts' (`0x518CF6`, #4374).
    let rate =
        arts::cast_rate(combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast));
    let gun = rules.glance_factor(
        &arts.skills,
        combat.map_or(0.0, |combat| combat.attributes[2]),
    );
    let facing = (transform.rotation * Vec3::X).xz().normalize_or(Vec2::X);
    let target = creatures
        .get(playing.target)
        .ok()
        .filter(|(.., health)| health.current > 0)
        .map(|(_, at, ..)| at.translation());
    let first = playing.points.first().copied().unwrap_or(0.5);
    let hostile_near = |from: Vec2, to: Vec2| -> Vec<(Entity, &Mind)> {
        creatures
            .iter()
            .filter(|&(entity, at, mind, health)| {
                let size = sizes.get(entity).map_or(crate::arrows::size(0), |s| s.0);
                mind.hostile()
                    && health.current > 0
                    && segment_distance(at.translation().xz(), from, to)
                        < crate::arrows::size(0) + size
            })
            .map(|(entity, _, mind, _)| (entity, mind))
            .collect()
    };
    match playing.style {
        Style::Flamer => {
            // At its clip's first hit point its regeneration starts; at each run
            // while what is left of its clip lies within the flames' part, every
            // hostile creature along the line before him burns, once a burn
            // (`0x516D45`); below it, its act marked, it plays on to its end after the
            // stance (`0x517208`, #4264).
            if playing.struck == 0 && due(first, done) {
                playing.struck = 1;
                arts.start(making.art);
                gun_sound(points, FLAMER_SOUND, here);
                // Its flames at his cannon's muzzle (1016, `dwarf_fires`).
                crate::dwarf_fires::fire(
                    commands,
                    opensacred_rules::particles::DwarfFire::Flamer,
                    hero,
                    rate,
                );
            }
            let left = 1.0 - done;
            if finished {
                end(commands);
                return;
            }
            match Flames::at(left, runs) {
                Flames::Wait => {}
                Flames::End => {
                    if playing.struck == 1 {
                        playing.struck = 2;
                        playing.act();
                    }
                }
                Flames::Burn => {
                    let fire =
                        arts::gun_damage(record.value_58, playing.level, multipliers[1], gun);
                    let seconds = to_f32(arts::flame_seconds(&record, playing.level));
                    let from = here.xz();
                    // On his layer and reached by a straight way from him (`0x5FFC70`,
                    // `0x4FCC80`; #3143).
                    let level = body.level();
                    let reached = |entity: Entity| {
                        ways.get(entity).is_ok_and(|way| way.level == level)
                            && creatures.get(entity).is_ok_and(|(_, at, ..)| {
                                crate::paths::straight(from, at.translation().xz(), |cell| {
                                    heights.walkable_on(cell, level)
                                })
                            })
                    };
                    let burned: Vec<Entity> =
                        hostile_near(from, from + facing * arts::FLAMES_LENGTH)
                            .into_iter()
                            .map(|(entity, _)| entity)
                            .filter(|&entity| reached(entity))
                            .collect();
                    if !burned.is_empty() {
                        commands
                            .entity(hero)
                            .entry::<crate::burns::Burns>()
                            .or_default()
                            .and_modify(move |mut burns| {
                                for entity in burned {
                                    if burns.add(entity, arts::Burn::new(fire, 1, seconds)) {
                                        debug!("making: the flames burn {entity}");
                                    }
                                }
                            });
                    }
                }
            }
        }
        Style::Mortar => {
            // At the world's first tick past its clip's first hit point, as its
            // executor runs (seen, #4099), a shell to its target's place, else its
            // point, at least 200 off, which strikes 0.775 s later; its regeneration
            // starts and it plays on to its end after the stance (`0x514790`,
            // `0x5B40CD`, `0x516BE8`, #4264).
            if playing.struck > 0 || !due(first, done) || (tick.seconds.is_none() && !finished) {
                if finished {
                    end(commands);
                }
                return;
            }
            let aim = target.unwrap_or(playing.point);
            let at = arts::mortar_point(here.xz().into(), aim.xz().into(), facing.into());
            let damages = [
                arts::gun_damage(record.factor, playing.level, multipliers[0], gun),
                arts::gun_damage(record.value_58, playing.level, multipliers[1], gun),
                0.0,
                0.0,
            ];
            info!(
                "making: {} throws a shell to {at:?} of {damages:?}",
                making.art
            );
            gun_sound(points, MORTAR_SOUND, here);
            // Its burst at his cannon's muzzle (1018, `dwarf_fires`).
            crate::dwarf_fires::fire(
                commands,
                opensacred_rules::particles::DwarfFire::Grenade,
                hero,
                rate,
            );
            commands.spawn(crate::guns::Shell::thrown(
                hero,
                Vec2::from(at),
                body.level(),
                damages,
            ));
            arts.start(making.art);
            playing.struck = 1;
            playing.act();
        }
        _ => {
            // While what is left of its clip lies above `0.5 − 0.0002·d` he turns to
            // his target; then the shot along the line to it, to the first cell
            // that stops it, strikes every hostile creature on it and may knock it
            // back; its regeneration starts and it plays on to its end after the
            // stance (`0x5174E7`, `0x517AF4`, #4264).
            // Its flash 1017 once what is left of its clip falls below
            // `1 − h₀ + CANNON_FLASH_LEAD·r` (`0x5172F0`).
            if playing.struck == 0 && due(first - CANNON_FLASH_LEAD * rate, done) {
                playing.struck = 1;
                gun_sound(points, CANNON_SOUND, here);
                // Its flash at his cannon's muzzle (1017, `dwarf_fires`).
                crate::dwarf_fires::fire(
                    commands,
                    opensacred_rules::particles::DwarfFire::Shoot,
                    hero,
                    rate,
                );
            }
            let aim = target.unwrap_or(playing.point);
            let line = (aim - here).xz();
            if playing.struck > 1 || !due(1.0 - arts::cannon_left(line.length()), done) {
                if runs && playing.struck < 2 && target.is_some() && line.length() > f32::EPSILON {
                    transform.rotation = hero::facing(line.extend(0.0).xzy());
                }
                if finished {
                    end(commands);
                }
                return;
            }
            let direction = line.try_normalize().unwrap_or(facing);
            let from = here.xz();
            let far = from + direction * cannon_reach(heights, from, direction, body.level());
            // Each creature near the line once
            // (docs/decisions/arts.md, "Cannon strikes each creature near its line once").
            let struck = hostile_near(from, far);
            info!("making: {} shoots {} creatures", making.art, struck.len());
            for (entity, mind) in struck {
                // Its impact at the creature along the line's far end less it
                // (`0x517A10`, `gun_fires`).
                let away = creatures
                    .get(entity)
                    .ok()
                    .and_then(|(_, at, _, _)| (far - at.translation().xz()).try_normalize())
                    .unwrap_or(direction);
                impacts.write(crate::gun_fires::Impact {
                    on: entity,
                    direction: Vec3::new(away.x, 0.0, away.y),
                });
                let damages = arts::cannon_damages(
                    &record,
                    playing.level,
                    multipliers,
                    gun,
                    entity == playing.target,
                );
                hits.write(fight::Hit {
                    attacker: hero,
                    target: entity,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: false,
                    object: false,
                });
                if !mind.big
                    && knocks_back(&mut dice.0, playing.level, mind, is_boss(ranks, entity))
                {
                    hit_clip(commands, entity, arts::CANNON_KNOCK);
                    commands.entity(entity).queue(stop).insert(Knocked {
                        by: hero,
                        left: arts::CANNON_KNOCK,
                        held: 0.0,
                        throw: None,
                        // Its hold cleared at once (`0x51798E`, #3430).
                        unheld: true,
                    });
                }
            }
            arts.start(making.art);
            playing.struck = 2;
            playing.act();
        }
    }
}
