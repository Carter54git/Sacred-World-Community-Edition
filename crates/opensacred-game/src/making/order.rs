//! The hero's order to make an art, until its clip starts ([`order()`]; docs/re/arts.md, "An art in
//! a strike", "The right button"), which [`make`] runs while no art plays.
//!
//! The order needs the art ready and of a style whose action is read; the hero comes on to the
//! art's distance (the record's own, or the reach of the two creatures), stepping back where the
//! target stands too near, turns to the target and plays its class's clip of the art at its rate
//! ([`art_rate`]); a spell is cast where the hero stands.

use super::*;

/// What the order of an art finds of its creature at a run ([`order_target`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Aim {
    /// Its place, and the reach of the hero and it.
    At(Vec3, u32),
    /// On the order's walk, gone from the world, its id naming no object: the art is made at
    /// once where the hero stands (`0x4FDE34`).
    Gone,
    /// Refused by the launch test (`0x51D840`, its cases 1 and 2).
    Refused,
}

/// What the order of an art at `target` finds of it (`0x4FD0F0`; docs/re/arts.md, "The order's
/// distance"), its reach of the hero by `reach`: at its first run a creature alive and hostile,
/// or a friend for an art of the launch type 2 (`friendly`); on its walk (`walking`), which no
/// later run ends, any creature living or struck down (peaceful included), or dying or lying dead
/// where its body lies by its mind, and [`Aim::Gone`] where no creature of the id nor body of a
/// mind is left.
pub(super) fn order_target(
    (target, walking, friendly): (Entity, bool, bool),
    (creatures, dying): (&Living, &Lying),
    reach: impl Fn(&Mind) -> u32,
) -> Aim {
    let creature = creatures.get(target).ok();
    if !walking {
        return creature
            .filter(|(_, _, mind, health)| (mind.hostile() || friendly) && health.current > 0)
            .map_or(Aim::Refused, |(_, at, mind, _)| {
                Aim::At(at.translation(), reach(mind))
            });
    }
    creature
        .map(|(_, at, mind, _)| Aim::At(at.translation(), reach(mind)))
        .or_else(|| {
            let (_, at, mind, stashed) = dying.get(target).ok()?;
            let mind = mind.or(stashed.map(|stashed| &stashed.mind))?;
            Some(Aim::At(at.translation(), reach(mind)))
        })
        .unwrap_or(Aim::Gone)
}

/// The hero's shot of the combat art `special` that `making` orders: at its target, or, made on
/// `hero` himself as an art whose launch test Ctrl skipped on the ground, at its point, else
/// where he stands at `here` (`0x4FD462`).
fn art_shot(
    making: &Making,
    hero: Entity,
    here: Vec3,
    special: crate::arrows::Special,
) -> crate::attack::Attack {
    if making.target == hero {
        crate::attack::Attack::shot_at(making.point.unwrap_or(here), special)
    } else {
        crate::attack::Attack::shot(making.target, special)
    }
}

/// The hero's order before its art plays (`0x4FD0F0`; docs/re/arts.md, "The order's distance"):
/// an art made at a point wants a straight way there, a spell is cast where the hero stands, and
/// any other art comes on to its distance `D` (the record's 1 to 99, else the reach of the two
/// creatures), within 10 of it at the order and from 35 short of it to 30 beyond on the way,
/// stepping back where the target stands nearer, or is made where it stands for one of the
/// distance 0, then starts its clip ([`Playing`]); one it may not make ends.
pub(super) fn order(around: &mut Around, parts: &mut Parts) {
    let end = parts.end();
    let refuse = parts.refuse();
    let reach = parts.reach();
    let Around {
        commands,
        tick,
        speed,
        buttons,
        rules,
        experience,
        dice,
        animations,
        factors,
        sets,
        tables,
        graphs,
        creatures,
        dying,
        children,
        bones,
        cries,
        made,
        corpses,
        ways,
        nearest,
        crowd,
        heights,
        worn,
        dungeons,
        ..
    } = around;
    let Parts {
        hero,
        making,
        combat,
        holding,
        frenzy,
        effects,
        on_the_way,
        riding,
        pass,
        mount,
        flight_times,
        here,
        clips,
        ref mut transform,
        ref mut body,
        ref mut player,
        ref mut transitions,
        ref mut arts,
        ..
    } = *parts;
    // The hero in a dungeon's sector, whose lines of flight pass no closed trigger (`0x63D180`).
    let dungeon = dungeons
        .as_deref()
        .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
    // The order's state runs at the world's ticks alone, so that the art's clip starts
    // at the first tick after its order (`0x4FD0F0` in the creature's update at
    // `0x5398F6`; docs/re/arts.md, "At the world's ticks", #4135).
    if tick.seconds.is_none() {
        return;
    }
    // An art made at a point wants it on the hero's floor, a straight way to it and a
    // cell there he may stand on, else its launch test refuses it, without its
    // regeneration, the hero standing (`0x51D840`, its case 3).
    if launch(arts, making.art) == Some(3)
        && let Some(point) = making.point
    {
        let level = body.level();
        let walkable = |cell| heights.walkable_on(cell, level);
        let flown = |cell| {
            heights
                .straight_level(cell, level)
                .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
        };
        if !point_reached((here, level), (point, level), (flown, walkable)) {
            info!(
                "making: no straight way leads to {}'s point, or it may not be stood on",
                making.art
            );
            body.stop();
            refuse(commands);
            return;
        }
    }
    if let Some(Style::Cast(slot)) = arts::style(making.art) {
        // A rider's cast plays its own slot (`0x522030`).
        let slot = if riding {
            spells::riding_slot(making.art)
        } else {
            slot
        };
        // A spell is cast where the hero stands (its order's reach not read), with the
        // clip of its slot, blended in over 0.2, at its casts' speed (`+0x3E`).
        body.stop();
        // Its target's place where it is another creature, and its point: the order's,
        // the cell under the cursor, else that place.
        let aimed = creatures
            .get(making.target)
            .ok()
            .filter(|_| making.target != hero)
            .map(|(_, at, ..)| at.translation());
        let point = making.point.or(aimed).unwrap_or(here);
        // Its cast turns him first, at once, to its target else its point, or to its
        // point, by the spell (`0x51E110`'s cases; docs/re/arts.md, "The spells' cast"),
        // from the saddle his horse with him, straight (`0x4DBC10`; seen, #4045); a spell
        // that does not turn him leaves him facing as he faced.
        let toward = match spells::turn(making.art) {
            Some(spells::Turn::Target) => aimed.unwrap_or(point),
            Some(spells::Turn::Point) => point,
            None => here,
        };
        let toward = (toward - here).with_y(0.0);
        if toward.length() > f32::EPSILON {
            transform.rotation = hero::facing(toward);
        }
        let level = making.level.or_else(|| {
            arts.arts.level_in_play(
                making.art,
                Creature {
                    kind: arts.kind,
                    level: experience.level,
                    player: true,
                },
            )
        });
        let action = clips
            .arts
            .iter()
            .find(|a| a.style == Style::Cast(slot) && a.node.is_some())
            .or_else(|| {
                let mut arts = clips.arts.iter();
                arts.find(|a| {
                    a.style == Style::Cast(opensacred_rules::casts::CAST_SLOT) && a.node.is_some()
                })
            });
        let (Some(level), Some(share), Some(action)) = (level, spells::share(making.art), action)
        else {
            info!("making: the hero has no cast of {} read", making.art);
            end(commands);
            return;
        };
        let (Some(node), Some(clip)) = (action.node, &action.clip) else {
            end(commands);
            return;
        };
        let length = animations
            .get(clip)
            .map_or(1.0, AnimationClip::duration)
            .max(0.01);
        let cast = combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast);
        // Times its motion's own factor (`0x413610`, #3567), and blended in over its
        // blend, 0.2, over the casts' speed, not that factor (`0x593320` from
        // `0x521BD2`).
        let rate = arts::cast_rate(cast);
        let played = speed.0 * rate * factors.of(clip);
        let blend = arts::clip_blend(action.blend, rate);
        transitions
            .play(player, node, Duration::from_secs_f32(blend))
            .set_speed(played);
        // Its clip starts here: the spells' captures time their frames from this record
        // (`tools/game/arts.py`, #4285).
        info!(
            "making: the hero casts {} at level {level} on {}",
            making.art, making.target
        );
        made.write(crate::events::Made {
            maker: hero,
            art: making.art,
            level,
        });
        commands.entity(hero).insert(cast_playing(
            slot,
            (node, clip.clone(), clips.graph_id()),
            (length, played),
            (point, share),
            (making.target, level),
            (action.blend, cast),
        ));
        return;
    }
    let Some(record) = arts.tables.weapon_arts.iter().find(|a| a.id == making.art) else {
        end(commands);
        return;
    };
    // The awakening takes a dead creature that it may raise, else its launch test refuses it
    // (`0x51D840`, its case 4), within 400 with a straight way to it, else its executor ends
    // it, without its regeneration (`0x513868`, `0x513B09`).
    let raises = arts::style(making.art) == Some(Style::Raise);
    let bow = holding.and_then(|holding| bow_shot(making.art, holding.0.ranged, holding.0.gun));
    // The class of the gun in hand of one of the Dwarf's own three (#3122), a musket's
    // as his order reads it (#3961).
    let gun = holding
        .filter(|holding| holding.0.gun && arts::dwarf_gun_art(making.art))
        .map(|holding| arts::executors_class(holding.0.class, holding.0.gun));
    if raises {
        let level = body.level();
        let Some((at, _)) = corpses.get(making.target).ok().filter(|(_, corpse)| {
            arts::raises(corpse.class, corpse.creature, corpse.dialogue, false)
        }) else {
            info!("making: {} finds no dead creature to raise", making.art);
            refuse(commands);
            return;
        };
        let at = at.translation();
        if (at - here).xz().length() > arts::RAISES_WITHIN
            || !crate::paths::straight(here.xz(), at.xz(), |cell| {
                heights
                    .straight_level(cell, level)
                    .is_some_and(|at| heights.walkable_on(cell, at))
            })
        {
            info!(
                "making: {}'s dead creature lies too far or out of the way",
                making.art
            );
            end(commands);
            return;
        }
    }
    // The mortar wants its target's place, else its point, on the hero's floor and in a
    // dungeon a straight way to it, else its launch test refuses it, without its
    // regeneration, the hero standing (`0x51D840`).
    if arts::style(making.art) == Some(Style::Mortar) {
        let level = body.level();
        let aimed = creatures.get(making.target).ok().map(|(_, at, ..)| {
            let on = ways.get(making.target).map_or(level, |way| way.level);
            (at.translation(), on)
        });
        let point = aimed.or_else(|| making.point.map(|point| (point, level)));
        let reaches = point.is_some_and(|point| {
            mortar_reaches((here, level), point, dungeon, |cell| {
                heights
                    .straight_level(cell, level)
                    .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
            })
        });
        if !reaches {
            info!(
                "making: {}'s point is off the hero's floor or no straight way leads there",
                making.art
            );
            body.stop();
            refuse(commands);
            return;
        }
    }
    // A boon is made where the hero stands, on itself, and the changeling, launch-type-3 point
    // arts, and launch-type-0 arts on non-hostile or dead targets there whatever their target
    // (`0x50E6C0`, #4124; docs/re/arts.md, "The Dark Elf's", "The special weapon arts"); any
    // other art on its target alive, within its distance.
    let changeling = arts::style(making.art) == Some(Style::Changeling);
    let art_launch = launch(arts, making.art);
    let direct_art = art_launch == Some(3)
        || (!on_the_way
            && art_launch == Some(0)
            && !creatures
                .get(making.target)
                .is_ok_and(|(_, _, mind, health)| mind.hostile() && health.current > 0));
    // The creature targeted by a changeling, launch-type-3, or non-hostile launch-type-0 art, at
    // its place of this tick.
    let direct_target = ((changeling || direct_art) && making.target != hero)
        .then(|| {
            creatures
                .get(making.target)
                .ok()
                .map(|(_, at, ..)| at.translation())
                .or_else(|| {
                    direct_art
                        .then(|| {
                            corpses
                                .get(making.target)
                                .ok()
                                .map(|(at, _)| at.translation())
                        })
                        .flatten()
                })
        })
        .flatten();
    if making.target != hero && !raises && !changeling && !direct_art {
        // On an enemy hostile; one of the launch type 2 on a friend, which the aim
        // admitted (#3124); else its launch test refuses it (`0x51D840`, its cases 1 and 2).
        let friendly = launch(arts, making.art) == Some(2);
        let aim = order_target(
            (making.target, on_the_way, friendly),
            (creatures, dying),
            &reach,
        );
        let gone = aim == Aim::Gone;
        let (target, target_reach) = match aim {
            Aim::At(target, target_reach) => (target, target_reach),
            // Made at once where the hero stands, of no distance.
            Aim::Gone => (here, 0),
            Aim::Refused => {
                refuse(commands);
                return;
            }
        };
        // With a bow, the `Rundum`, the `Hardhit` and the `Attacke` are shots made where
        // the hero stands (`0x4FD0F0`); with a gun the Dwarf's own three too, a pistol's
        // only by a line of sight to the target, which the order asks again as he walks.
        let level = body.level();
        let by_gun = gun.and_then(|class| {
            arts::gun_order_distance(class, || in_sight(here, target, level, (heights, dungeon)))
        });
        let distance = if bow.is_some() {
            0
        } else if let Some(distance) = by_gun {
            distance
        } else {
            arts::order_distance(making.art, record.distance)
        };
        let Some((at, within)) = made_from(distance, to_f32(target_reach)) else {
            info!("making: {}'s distance is not made yet", making.art);
            end(commands);
            return;
        };
        let distance = (target - here).with_y(0.0).length();
        // On the level it stands on, which the hero's way to it is tested on
        // (`0x4F8560`).
        let onto = ways
            .get(making.target)
            .ok()
            .map(|way| way.level)
            .or_else(|| {
                dying
                    .get(making.target)
                    .ok()
                    .and_then(|(.., stashed)| stashed.map(|stashed| stashed.way.level))
            });
        // A rider within 120 of it at the order (`0x4FE630`).
        let within = if riding { arts::RIDER_WITHIN } else { within };
        let reach = if !on_the_way {
            arts::at_order(at, within, distance)
        } else if !body.ordered() && body.target().is_none() {
            // Its walk over, it makes the art where it stands (`0x4FD87A`).
            Reach::Make
        } else if tick.seconds.is_some() {
            if gone {
                Reach::Make
            } else {
                arts::on_the_way(at, distance)
            }
        } else {
            return;
        };
        match reach {
            Reach::Make => {}
            Reach::Approach => {
                body.send_to(target, onto);
                commands.entity(hero).insert(OnTheWay);
                return;
            }
            Reach::StepBack => {
                // The first point it may stand on, a straight walk's line leading there,
                // the cells alone counting (`0x4EBC40`, `0x4FCC80`).
                let floor = onto.unwrap_or(level);
                let tries = if on_the_way {
                    arts::step_back_again([here.x, here.z], [target.x, target.z], at)
                } else {
                    arts::step_back_points([here.x, here.z], [target.x, target.z], at)
                };
                let point = tries
                    .into_iter()
                    .map(|[x, z]| Vec3::new(x, here.y, z))
                    .find(|point| {
                        heights.walkable_on(crate::paths::cell_of(point.x, point.z), floor)
                            && crate::paths::straight(here.xz(), point.xz(), |cell| {
                                heights
                                    .straight_level(cell, floor)
                                    .is_some_and(|at| heights.walkable_on(cell, at))
                            })
                    });
                match point {
                    // Backwards on foot; a rider's horse to it (**hypothesis**: not seen).
                    Some(point) => {
                        if riding {
                            body.send_to(point, onto);
                        } else {
                            body.send_back_to(point, onto);
                        }
                        commands.entity(hero).insert(OnTheWay);
                    }
                    // None at the order: it stops, and makes nothing (`0x54E6D0(1, 0)`).
                    None if !on_the_way => {
                        info!("making: no point to step back to for {}", making.art);
                        body.halt();
                        end(commands);
                    }
                    // None on the way: it walks on to the point it had.
                    None => {}
                }
                return;
            }
        }
        debug!(
            "making: {} made {distance:.0} from its target, its distance {at:.0}",
            making.art
        );
        // Its first run wants its way to its target before it turns him, with a gun the Dwarf's
        // line of sight (`0x518484` to `0x51852B`); refused, he stands with no turn and it ends
        // without its clip or its regeneration, his own play blending his stance in
        // (docs/decisions/arts.md, "Refused art's stance at the hero's blend").
        if !gone
            && arts::first_run_tests_way(record.launch, record.distance)
            && !first_run_way(
                (here, level),
                target,
                gun.is_some(),
                (heights, dungeon),
                |cell, at| pass.passes_but(heights, Some(crowd), cell, at, making.target),
            )
        {
            info!("making: {} finds no way to its target", making.art);
            body.stop();
            end(commands);
            return;
        }
        // From the saddle his order turns the horse with him by its executor, off the
        // line to its target, a shot of a bow as a shot does (`0x4DBAD0`, `0x4DBB70`;
        // docs/re/horses.md, "The mount's turns"; seen, #2908, #4045); an art of no such
        // turn keeps the pair's facing. The Daemon's breath 1102 turns her on foot to the
        // order's point rather than the creature (`0x51B764`; docs/re/arts.md, "The
        // Daemon's").
        let breath = arts::style(making.art) == Some(Style::Breath);
        let toward = if breath {
            making.point.unwrap_or(target)
        } else {
            target
        };
        let toward = (toward - here).with_y(0.0);
        if gone && !breath {
            // Its creature gone, he keeps his facing.
        } else if !riding {
            if toward.length() > f32::EPSILON {
                transform.rotation = hero::facing(toward);
            }
        } else if let Some(turn) = bow
            .map(|_| opensacred_rules::horses::MountTurn::Shot)
            .or_else(|| arts::mount_turn(arts.kind, making.art, true))
            && let Some(facing) = crate::riding::mount_facing(toward, turn, (arts.kind, mount))
        {
            transform.rotation = facing;
        }
    } else if riding {
        // From the saddle, made on no living creature, it turns the horse with him by
        // its executor to the dead one it raises, else to its point, one made on himself
        // of no point keeping the pair's facing (docs/re/horses.md, "The mount's turns",
        // #4045).
        let toward = if raises {
            corpses
                .get(making.target)
                .ok()
                .map(|(at, _)| at.translation())
        } else if arts::style(making.art) == Some(Style::Breath) {
            making.point
        } else if changeling || direct_art {
            direct_target.or(making.point)
        } else {
            making.point
        };
        if let Some(toward) = toward
            && let Some(turn) = arts::mount_turn(arts.kind, making.art, false)
            && let Some(facing) =
                crate::riding::mount_facing(toward - here, turn, (arts.kind, mount))
        {
            transform.rotation = facing;
        }
    } else if direct_target.is_some() || arts::turns_to_point(arts.kind, making.art) {
        // Made on no living creature, it turns him on foot at once, before its clip, to the
        // dead one it raises, else to its point where his executor turns to the order's
        // point (docs/re/arts.md, "The maker's turn"); one made on himself, of no point,
        // keeps his facing (docs/decisions/arts.md, "Self-made arts keep the maker's
        // facing"). The changeling, made where she stands, turns her to its creature
        // first, else to its point (`0x5131C7` to `0x513299`, #4124).
        let toward = if raises {
            corpses
                .get(making.target)
                .ok()
                .map(|(at, _)| at.translation())
        } else if arts::style(making.art) == Some(Style::Breath) {
            making.point
        } else if changeling || direct_art {
            direct_target.or(making.point)
        } else {
            making.point
        };
        if let Some(toward) = toward.map(|to| (to - here).with_y(0.0))
            && toward.length() > f32::EPSILON
        {
            transform.rotation = hero::facing(toward);
        }
    }
    body.stop();
    // Its clip starts in this run, or its shot or its act where it has none, as the
    // original's executor's first run plays its clip at the tick its action is set
    // (`0x4FD0F0`): the arts' captures time their frames from here (`tools/game/arts.py`,
    // #4272).
    info!("making: {} begins where the hero stands", making.art);
    // A combo's step at its own level (`0x56ABE0`).
    let (Some(style), Some(level)) = (
        arts::style(making.art),
        making.level.or_else(|| {
            arts.arts.level_in_play(
                making.art,
                Creature {
                    kind: arts.kind,
                    level: experience.level,
                    player: true,
                },
            )
        }),
    ) else {
        end(commands);
        return;
    };
    // The backbreaker takes up a creature of its classes alone, small, and for any other
    // ends at once, without its regeneration (`0x4FF0B0` at `0x502D01`).
    if style == Style::Backbreaker
        && !creatures.get(making.target).is_ok_and(|(_, _, mind, _)| {
            let thinks = &mind.thinks;
            arts::backbreaker_takes(thinks.creature, thinks.class, thinks.big)
        })
    {
        info!("making: {} does not take up {}", making.art, making.target);
        end(commands);
        return;
    }
    // The Seraphim's 1013, 1020 and 1054 with a bow or a crossbow in hand end at once,
    // without their clips and their regeneration, their streaks laid on the clip in play
    // (docs/decisions/arts.md, "A refused art ends at once").
    if holding.is_some_and(|holding| {
        arts::refused_with_bow(
            arts.kind,
            making.art,
            arts::executors_class(holding.0.class, holding.0.gun),
        )
    }) {
        info!("making: {} is refused with a bow in hand", making.art);
        let in_play = in_play(
            (player, transitions),
            graphs.get(clips.graph_id()),
            animations,
        );
        crate::weapon_streaks::lay(
            commands,
            hero,
            (making.art, arts.kind, true),
            crate::weapon_streaks::Lasts::clip(in_play.unwrap_or(0.0)),
        );
        end(commands);
        return;
    }
    // The hurled weapon wants a weapon in the right hand, else in the left where the
    // right is empty, and without one ends at once, without its clip and its
    // regeneration (`0x5031C6`, `0x4FF82E`; seen 2026-12-01, #4029).
    if style == Style::Throw
        && !sets
            .as_deref()
            .zip(tables.as_deref())
            .is_some_and(|(sets, tables)| sets.hurls(|item| tables.category(item)))
    {
        info!("making: {} finds no weapon to hurl", making.art);
        end(commands);
        return;
    }
    // The multi-shot plays no clip: its effect at once, its regeneration, and it ends
    // (`0x50AC00` at `0x50C585`).
    if style == Style::Volley {
        let Some(record) = arts.tables.weapon_arts.iter().find(|a| a.id == making.art) else {
            end(commands);
            return;
        };
        let (effect, seconds) = arts::volley(record, level);
        info!(
            "making: {} gives the hero {} arrows a shot for {seconds} s",
            making.art, effect.whole
        );
        commands
            .entity(hero)
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| effects.add(effect, seconds));
        // Its comets at her left hand for its seconds (861, `0x50C633`).
        crate::elf_sights::multi_shot(commands, hero, level, seconds);
        arts.start(making.art);
        // Under a combo the runner gives the next step at once, its test of the clip waived
        // (`0x50C773`).
        call_runner(commands, hero);
        return;
    }
    // The `Rundum` with a bow is the hero's shot of its arrows at its target and its
    // nearest hostiles, by 1061's factor at the art's level (#2238); the `Hardhit` its
    // ray at its target by 1062's, the `Attacke` its arrows fanned by 1063's at the level
    // of 1063 itself, which the hero may not hold (#2275).
    if let Some(shot) = bow {
        let struck = if shot == arts::BOW_ATTACKE {
            arts.arts
                .level_in_play(
                    shot,
                    Creature {
                        kind: arts.kind,
                        level: experience.level,
                        player: true,
                    },
                )
                .unwrap_or(0)
        } else {
            level
        };
        let factor = arts
            .tables
            .weapon_arts
            .iter()
            .find(|a| a.id == shot)
            .map_or(1.0, |record| arts::factor(record, struck));
        let special = crate::arrows::Special {
            art: shot,
            level: struck,
            factor,
            seconds: None,
            count: if shot == arts::BOW_HARDHIT {
                1
            } else {
                arts::bow_rundum_arrows(level)
            },
        };
        info!(
            "making: {} with a bow shoots {} at the level {level}",
            making.art, making.target
        );
        commands
            .entity(hero)
            .insert(art_shot(making, hero, here, special));
        // The `Hardhit`'s and the `Attacke`'s start of the group 0, their time to every art
        // of their kind, the Vampiress's bites and the Dark Elf's traps too (`0x5133A1`,
        // `0x50A29C`, `0x50A409`; #2995); the `Rundum`'s executor starts none, its shot
        // starts 1061's time as it looses (`arrows::loose`, `0x4DEB8C`; #3297).
        if shot != arts::BOW_RUNDUM {
            arts.start_with(making.art, 1.0, None);
        }
        // Under a combo the runner gives the next step at the shot's end (`0x4FDAC8`,
        // `crate::attack`).
        end(commands);
        return;
    }
    // A special arrow is the hero's shot at its target, or at its point where Ctrl skipped
    // its launch test, of the art's own arrows, with a bow or a crossbow in hand, its
    // regeneration started; without one, nothing (`0x50AC00`).
    if style == Style::Arrow {
        if holding.is_some_and(|holding| holding.0.ranged) {
            // The blades' strikes carry their own factor, and fly for a time.
            let (seconds, factor) = if making.art == 1008 {
                let (seconds, factor) = arts::blades(record, level);
                (Some(seconds), factor)
            } else {
                (None, arts::factor(record, level))
            };
            let special = crate::arrows::Special {
                art: making.art,
                level,
                factor,
                seconds,
                count: 1,
            };
            info!(
                "making: {} shoots {} at the level {level}",
                making.art, making.target
            );
            commands
                .entity(hero)
                .insert(art_shot(making, hero, here, special));
            arts.start(making.art);
            // Under a combo the runner gives the next step at the shot's end (`0x4FDAC8`).
            end(commands);
        } else {
            // Under a combo the runner gives the next step at once (`0x50C7AF`).
            info!("making: {} wants a bow or a crossbow", making.art);
            call_runner(commands, hero);
        }
        return;
    }
    let Some(action) = clips.arts.iter().find(|a| a.style == style) else {
        info!(
            "making: the hero has no clip of {} for its model and what it holds",
            making.art
        );
        end(commands);
        return;
    };
    // From the saddle a `Hardhit` plays the rider's 194 at its attack speed (the Gladiator's
    // `0x4FF0B0` at `0x502B01`, the Seraphim's `0x5038F0` at `0x505EC6`, the Wood Elf's
    // `0x50AC00` at `0x50C35D`, the others' alike), at its first hit; the arts of a
    // rider's clip of their own play it, at its hit points where it has them, else at
    // the art's (`arts::saddle_clip`, #3134).
    let saddle = if !riding {
        None
    } else if style == Style::Hardhit {
        clips.riding_attack.as_ref().map(|(node, clip, fractions)| {
            let points = vec![fractions[0]];
            (
                *node,
                clip.clone(),
                points,
                SaddleRate::Attack,
                arts::RIDER_BLEND,
                false,
            )
        })
    } else {
        arts::saddle_clip(making.art).and_then(|(slot, rate)| {
            let own = clips
                .arts
                .iter()
                .find(|a| a.style == Style::Cast(slot) && a.node.is_some())?;
            let points = if own.points.is_empty() {
                action.points.clone()
            } else {
                own.points.clone()
            };
            Some((
                own.node?,
                own.clip.clone()?,
                points,
                rate,
                arts::saddle_blend(slot),
                own.stand_in,
            ))
        })
    };
    // The art's clip, or the class's first attack clip four times in five, else one of the others
    // (`0x5467A0(4)`).
    let (node, clip, mut points, stand_in) = match (action.node, &action.clip) {
        _ if let Some((node, clip, points, _, _, stand_in)) = &saddle => {
            (*node, clip.clone(), points.clone(), *stand_in)
        }
        // The Daemon's charge plays her running clip, her form's while it holds
        // (`0x5467A0(2)` at `0x51B68A`, #3887).
        _ if style == Style::Charge => {
            let (node, clip) = clips.running(hero::soaring(effects));
            (node, clip, action.points.clone(), false)
        }
        (Some(node), Some(clip)) => (node, clip.clone(), action.points.clone(), action.stand_in),
        _ => {
            let count = clips.attacks.len();
            let index = if count < 2 {
                0
            } else {
                let first = dice.0.unit();
                opensacred_rules::minds::hero_attack(count, first, || dice.0.unit())
            };
            let Some((node, clip, fractions)) = clips.attacks.get(index) else {
                end(commands);
                return;
            };
            (
                *node,
                clip.clone(),
                vec![fractions[0]],
                clips.attacks_stand_in,
            )
        }
    };
    let length = animations
        .get(&clip)
        .map_or(1.0, AnimationClip::duration)
        .max(0.01);
    // At the attack speed, quickened by the Dwarf's frenzy and braked by `Kampfdaemonbremse`
    // (`0x584FE0`), or the casts' rate.
    let clip_speed =
        fight::attack_speed(combat, frenzy, (arts.kind, effects, Some(&*rules))) / 100.0;
    let cast_rate =
        arts::cast_rate(combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast));
    // The target's place, the jump's point, else the order's point; the order's point,
    // whatever the target, for the arts that go to it: the traps' ball, the breath and
    // the summoning (docs/re/arts.md, "The right button"; seen for the traps, #4046).
    let target_place = creatures
        .get(making.target)
        .ok()
        .map(|(_, at, ..)| at.translation());
    let mut point = match (style, making.point) {
        (Style::Trap | Style::Breath | Style::Summon, Some(point)) => point,
        _ => target_place.or(making.point).unwrap_or(here),
    };
    let mut rate = action.rate;
    if style == Style::Panther {
        // Its point at its reach at most, at its reach where the middle button is held,
        // where it may stand, and its clip at a rate by its reach (`0x506770` at
        // `0x509E7B`).
        let aimed = making.point.unwrap_or(point);
        let reach = arts::panther_reach(record, level);
        let [x, z] = arts::panther_point(
            here.xz().into(),
            aimed.xz().into(),
            reach,
            buttons.pressed(MouseButton::Middle),
        );
        point = Vec3::new(x, here.y, z);
        // He turned above to the order's point, or its creature, along the same line,
        // before its cell is tested, and keeps that facing through the flight (the
        // executor's block `0x509CCB` to `0x509DA9`; the flight `0x44DED0` turns no one).
        let to = crate::paths::cell_of(point.x, point.z);
        if !heights.walkable_on(to, body.level()) {
            info!("making: the panther may not stand at its point");
            end(commands);
            return;
        }
        rate = arts::panther_rate(reach);
    }
    let mut figures = Vec::new();
    if style == Style::Dash {
        // A straight way to its point and a place to stand there, else it ends at once
        // (`0x5139FA`); its line ends at the first thirtieth step beyond her reach, counted
        // along its longer axis, where she may stand, else at its point (`0x50F6AD`).
        let aimed = making.point.unwrap_or(point);
        let floor = body.level();
        let stands = |at: Vec3| heights.walkable_on(crate::paths::cell_of(at.x, at.z), floor);
        let straight_walkable = |cell| {
            heights
                .straight_level(cell, floor)
                .is_some_and(|at| heights.walkable_on(cell, at))
        };
        if !stands(aimed) || !crate::paths::straight(here.xz(), aimed.xz(), straight_walkable) {
            info!(
                "making: the dash's point {:?} from {:?} has no straight way or may not \
                 be stood on",
                crate::paths::cell_of(aimed.x, aimed.z),
                crate::paths::cell_of(here.x, here.z)
            );
            end(commands);
            return;
        }
        let reach = arts::dash_reach(record, level);
        let dash = arts::dash(here.xz().into(), aimed.xz().into(), reach, |at| {
            stands(Vec3::new(at[0], here.y, at[1]))
        });
        point = Vec3::new(dash.end[0], here.y, dash.end[1]);
        figures = dash.figures;
    }
    if matches!(style, Style::Jump | Style::Charge) {
        // A jump, and the Daemon's charge, want a straight way to their point and a place
        // to stand there, else end at once (`0x5038F0` at `0x505B6E`; `0x5192E0` at
        // `0x51B65D`, #3173).
        let level = body.level();
        let walkable = |cell| heights.walkable_on(cell, level);
        let flown = |cell| {
            heights
                .straight_level(cell, level)
                .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
        };
        if !point_reached((here, level), (point, level), (flown, walkable)) {
            info!("making: no straight way for the jump or the charge to its target");
            // Ended, it still reaches its executor's switch, which streaks its weapons
            // for the clip in play (docs/re/effects.md, "The arts' streaks").
            let in_play = in_play(
                (player, transitions),
                graphs.get(clips.graph_id()),
                animations,
            );
            crate::weapon_streaks::lay(
                commands,
                hero,
                (making.art, arts.kind, true),
                crate::weapon_streaks::Lasts::clip(in_play.unwrap_or(0.0)),
            );
            end(commands);
            return;
        }
    }
    if style == Style::Jump {
        // A jump plays at a rate by its length (`0x5038F0` at `0x505B6E`), at least 1
        // (docs/decisions/arts.md, "Seraphim's jump rate at least 1").
        rate = if arts.kind == arts::VAMPIRESS_BY_NIGHT {
            arts::CLAW_JUMP_RATE
        } else {
            arts::jump_rate(whole_distance(here, point))
        };
    }
    // Times its motion's own factor, the Vampiress's clip of the slot 221 among them
    // (`0x413610`, #3567).
    let rate = art_rate(
        action,
        rate,
        saddle.as_ref().map(|saddle| saddle.3),
        (clip_speed, cast_rate),
    );
    let factor = if stand_in { 1.0 } else { factors.of(&clip) };
    let played = speed.0 * factor * rate;
    // Blended in over its executor's blend over that rate, not its motion's factor, at
    // most 0.2 s (`0x593320`; docs/re/arts.md, "The blends of the arts' clips").
    let blend = saddle.as_ref().map_or(action.blend, |saddle| saddle.4);
    let blend = Duration::from_secs_f32(arts::clip_blend(blend, rate));
    transitions.play(player, node, blend).set_speed(played);
    let factor = if style == Style::Backbreaker {
        arts::backbreaker_factor(level)
    } else {
        arts::strike_factor(arts.kind, record, level, action.halved)
    };
    // The backbreaker tries the hold first (`0x502DF5`–`0x50317E`): where the target holds its
    // neck bone and the Gladiator holds his right hand bone, it stops and holds the target and
    // takes it up; else nothing is held or stunned and his clip plays alone (`0x4FF0B0`,
    // `0x5030E4`, `backbreaker`).
    if style == Style::Backbreaker
        && let Ok((_, at, _, health)) = creatures.get(making.target)
        && crate::backbreaker::can_hold(making.target, hero, children, (bones, worn))
    {
        let seconds = arts::backbreaker_hold(experience.level, health.level);
        crate::making::stun(commands, making.target, seconds);
        crate::backbreaker::take_up(commands, making.target, hero, at.rotation());
    }
    // A smite strikes at its own point of its clip, the hurled blades throw at theirs.
    if style == Style::Smite {
        points = vec![1.0 - arts::SMITE_LEFT];
    }
    if style == Style::Throw {
        points = vec![1.0 - arts::THROW_LEFT];
    }
    // A boon gives its effects at its own point of its clip.
    if matches!(
        style,
        Style::Boon
            | Style::Frenzy
            | Style::Bolts
            | Style::Glance
            | Style::Ward
            | Style::WardSpells
            | Style::Form
    ) {
        let boon = boon_of(arts, record, level, (1.0, flight_times));
        points = boon
            .as_ref()
            .map(|boon| vec![boon.point])
            .unwrap_or_default();
        // What it takes off and gives as it starts (the Daemon's 1094): her keys off her,
        // whatever creature her form is made on (docs/decisions/arts.md, "Daemon's form on a
        // creature takes her other forms off at its order").
        if let Some(boon) = boon.filter(|b| !b.clears.is_empty() || !b.starts.is_empty()) {
            commands
                .entity(hero)
                .entry::<crate::effects::Effects>()
                .or_default()
                .and_modify(move |mut effects| {
                    effects.take_off(&boon.clears);
                    for (effect, seconds) in boon.starts {
                        effects.add(effect, seconds);
                    }
                });
        }
    }
    // A `Rundum` starts its regeneration as it starts, by its class's group
    // (`arts::rundum_starts`, #2995), but the Gladiator's, the Dwarf's, and the Seraphim's 1020
    // and 1069, later; the hurled blades likewise, its own group. The backbreaker starts its at
    // its let-go and the domination at its point (#4073).
    if matches!(style, Style::Rundum | Style::Whirl) {
        if let Some(group) = arts::rundum_starts(making.art) {
            arts.start_with(making.art, 1.0, group);
        }
    } else if style == Style::Blades {
        arts.start(making.art);
    }
    info!(
        "making: the hero makes {} ({style:?}) at level {level}, its factor {factor}",
        making.art
    );
    // The hero's battle cry (`0x67A7A0`'s event 5, `0x693FE0`, #713, #3938), after a walk
    // to the art's distance too, where the original's post finds an unused record of the type 0
    // (#3947; docs/decisions/sound.md, "Battle cry after a walk to the art's distance").
    if let Some(cry) = crate::art_sounds::battle_cry(making.art, arts.kind) {
        cries.write(crate::voices::BattleCry {
            hero,
            sure: cry == crate::art_sounds::Cry::Sure,
        });
    }
    let seconds = length / played.max(f32::EPSILON);
    // The Dwarf's `Rundum` with a gun gathers up to three other hostiles of the hero's
    // list before its clip (`0x518760` to `0x518894`).
    let gathered = if gun.is_some() && style == Style::Rundum {
        let listed = nearest.hostiles.iter().filter_map(|&entity| {
            let (_, at, mind, health) = creatures.get(entity).ok()?;
            let hostile = mind.hostile() && health.current > 0;
            Some((entity, at.translation(), reach(mind), hostile))
        });
        gathers(
            (here, body.level(), making.target),
            listed,
            (heights, dungeon),
        )
    } else {
        Vec::new()
    };
    made.write(crate::events::Made {
        maker: hero,
        art: making.art,
        level,
    });
    commands.entity(hero).remove::<OnTheWay>().insert(Playing {
        style,
        node,
        length,
        seconds,
        point,
        points,
        struck: 0,
        fired: 0,
        gathered,
        regenerated: false,
        target: making.target,
        last: None,
        level,
        factor,
        resume: false,
        clip: Some(clip),
        graph: clips.graph_id(),
        played: 0.0,
        figures,
        acted: None,
        stance: None,
        lost: false,
        blend: blend.as_secs_f32(),
    });
    // The weapons' streaks of the arts that its executor streaks, for its clip (#3454).
    crate::weapon_streaks::lay(
        commands,
        hero,
        (making.art, arts.kind, true),
        crate::weapon_streaks::Lasts::clip(seconds),
    );
}

/// Builds [`Playing`] for a hero's spell cast (`0x51D150`, `0x51D472`), whose first clip blends
/// in over `arts::clip_blend(action_blend, arts::cast_rate(cast))` before it may act
/// (docs/re/arts.md, "The spells' cast").
pub(super) fn cast_playing(
    slot: u16,
    (node, clip, graph): (
        AnimationNodeIndex,
        Handle<AnimationClip>,
        AssetId<AnimationGraph>,
    ),
    (length, played): (f32, f32),
    (point, share): (Vec3, f32),
    (target, level): (Entity, u32),
    (action_blend, cast): (f32, f32),
) -> Playing {
    Playing {
        style: Style::Cast(slot),
        node,
        length,
        seconds: length / played.max(f32::EPSILON),
        point,
        points: vec![1.0 - share],
        struck: 0,
        fired: 0,
        gathered: Vec::new(),
        regenerated: false,
        target,
        last: None,
        level,
        factor: 1.0,
        resume: false,
        clip: Some(clip),
        graph,
        played: 0.0,
        figures: Vec::new(),
        acted: None,
        stance: None,
        lost: false,
        blend: arts::clip_blend(action_blend, arts::cast_rate(cast)),
    }
}
