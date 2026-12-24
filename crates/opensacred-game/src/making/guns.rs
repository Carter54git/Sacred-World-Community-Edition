//! The Dwarf's guns once they play ([`guns()`]: his flamethrower, mortar and cannon;
//! docs/re/arts.md, "The Dwarf's"), a function that [`make`] calls by the art's style.

use super::*;

/// The Dwarf's back cannon's muzzle bone (46), whose `x` axis on the ground directs the
/// flamethrower's flames (`0x44CDF0`, `0x516D45`).
const FLAMER_BONE: [&str; 1] = ["canon_fx01"];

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
        dying,
        children,
        bones,
        worn,
        hits,
        blows,
        ranks,
        sizes,
        ways,
        points,
        heights,
        dungeons,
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
    let flat = |v: Vec2| opensacred_rules::minds::Spot::new(v.x, v.y);
    // The flamer burns living hostiles alone (`0x516D45`); the cannon strikes every hostile near
    // its line, living or dead (`0x5174E7`; docs/re/arts.md, "The Dwarf's").
    let living_hostile_near = |from: Vec2, to: Vec2| -> Vec<Entity> {
        creatures
            .iter()
            .filter(|&(entity, at, mind, health)| {
                let size = sizes.get(entity).map_or(crate::arrows::size(0), |s| s.0);
                arts::line_strikes(
                    (flat(at.translation().xz()), size),
                    mind.hostile() && health.current > 0,
                    (flat(from), flat(to)),
                )
            })
            .map(|(entity, ..)| entity)
            .collect()
    };
    let cannon_hostile_near = |from: Vec2, to: Vec2| -> Vec<(Entity, Vec3, &Mind, bool)> {
        let mut found: Vec<(Entity, Vec3, &Mind, bool)> = creatures
            .iter()
            .filter(|&(entity, at, mind, _)| {
                let size = sizes.get(entity).map_or(crate::arrows::size(0), |s| s.0);
                arts::line_strikes(
                    (flat(at.translation().xz()), size),
                    mind.hostile(),
                    (flat(from), flat(to)),
                )
            })
            .map(|(entity, at, mind, health)| (entity, at.translation(), mind, health.current > 0))
            .collect();
        found.extend(dying.iter().filter_map(|(entity, at, mind, stashed)| {
            let mind = mind.or(stashed.map(|stashed| &stashed.mind))?;
            let size = sizes.get(entity).map_or(crate::arrows::size(0), |s| s.0);
            arts::line_strikes(
                (flat(at.translation().xz()), size),
                mind.hostile(),
                (flat(from), flat(to)),
            )
            .then(|| (entity, at.translation(), mind, false))
        }));
        found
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
                    // On his layer and reached by a straight way with the flyer's flag from him
                    // (`0x517027`, `0x4FCC80` flag 1; #3143).
                    let level = body.level();
                    let dungeon = dungeons
                        .as_deref()
                        .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
                    let reached = |entity: Entity| {
                        ways.get(entity).is_ok_and(|way| way.level == level)
                            && creatures.get(entity).is_ok_and(|(_, at, ..)| {
                                crate::paths::straight(from, at.translation().xz(), |cell| {
                                    heights
                                        .straight_level(cell, level)
                                        .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
                                })
                            })
                    };
                    // Along the `x` axis of `canon_fx01` on the ground (`0x44CDF0`), falling back to
                    // his facing where no such bone exists.
                    let along = bone_entity(hero, &FLAMER_BONE, children, (bones, worn))
                        .and_then(|bone| bones.get(bone).ok())
                        .and_then(|(_, at)| {
                            at.affine().transform_vector3(Vec3::X).xz().try_normalize()
                        })
                        .unwrap_or(facing);
                    let burned: Vec<Entity> =
                        living_hostile_near(from, from + along * arts::FLAMES_LENGTH)
                            .into_iter()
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
            // Takes the target's floor if alive, else the order point's (docs/re/arts.md, "The
            // Dwarf's"), then resolves the impact's floor at the landing cell (`0x5FCCB0`, #5915).
            let target_level = target
                .and_then(|_| ways.get(playing.target).ok().map(|way| way.level))
                .unwrap_or_else(|| body.level());
            let at = arts::mortar_point(here.xz().into(), aim.xz().into(), facing.into());
            let landing = heights.impact_level(crate::paths::cell_of(at[0], at[1]), target_level);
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
                landing,
                damages,
            ));
            arts.start(making.art);
            playing.struck = 1;
            playing.act();
        }
        _ => {
            // Before the flash it only waits or flashes and returns (`0x518E44`, `0x5173AA`);
            // from the next run it turns to its target while `left` is at least `0.5 − 0.0002·d`
            // (`0x517B64`) and shoots below it (`0x5174E7`, `0x517AF4`, #4264).
            let aim = target.unwrap_or(playing.point);
            let line = (aim - here).xz();
            if !runs || playing.struck > 1 {
                if finished {
                    end(commands);
                }
                return;
            }
            let first_point = playing.points.first().copied().unwrap_or(0.0);
            match arts::cannon_run(
                1.0 - done,
                first_point,
                rate,
                line.length(),
                playing.struck > 0,
            ) {
                arts::CannonRun::Wait => {
                    if finished {
                        end(commands);
                    }
                    return;
                }
                arts::CannonRun::Flash => {
                    playing.struck = 1;
                    gun_sound(points, CANNON_SOUND, here);
                    // Its flash at his cannon's muzzle (1017, `dwarf_fires`).
                    crate::dwarf_fires::fire(
                        commands,
                        opensacred_rules::particles::DwarfFire::Shoot,
                        hero,
                        rate,
                    );
                    if finished {
                        end(commands);
                    }
                    return;
                }
                arts::CannonRun::Turn => {
                    if let Some(at) = target {
                        playing.point = at;
                        if line.length() > f32::EPSILON {
                            transform.rotation = hero::facing(line.extend(0.0).xzy());
                        }
                    }
                    if finished {
                        end(commands);
                    }
                    return;
                }
                arts::CannonRun::Shoot => {}
            }
            let direction = line.try_normalize().unwrap_or(facing);
            let from = here.xz();
            let level = body.level();
            let reach = arts::cannon_reach(flat(from), flat(direction), |at| {
                heights.passes(crate::paths::cell_of(at.x, at.y), level)
            });
            let far = from + direction * reach;
            // Each creature near the line once, living or dead
            // (docs/decisions/arts.md, "Cannon strikes each creature near its line once").
            let struck = cannon_hostile_near(from, far);
            info!("making: {} shoots {} creatures", making.art, struck.len());
            for (entity, at, mind, alive) in struck {
                // Its impact at the creature along the line's far end less it
                // (`0x517A10`, `gun_fires`).
                let away = (far - at.xz()).try_normalize().unwrap_or(direction);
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
                if alive {
                    blows.write(crate::sfx::Blow::Swing {
                        striker: hero,
                        air: None,
                    });
                }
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
                    weapon: None,
                });
                if alive
                    && !mind.big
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
