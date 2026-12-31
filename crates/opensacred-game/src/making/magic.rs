//! The spells' casts and the arts that act like them once they play ([`cast`]; the Dark Elf's
//! traps, [`trap`]; the Daemon's ring, fan and breath, [`ring_fan_breath`]; docs/re/arts.md, "The
//! spells' cast", "The Dark Elf's", "The Daemon's"): each a function that [`make`] calls by the
//! art's style.

use super::*;

/// The Daemon's 1103 bolt count above which its executor plays a second `DEMON_CAST` (2122) at its
/// objects (`0x51B262`; docs/re/sound.md, "Spells and arts").
const DEMON_SECOND_CAST_ABOVE: usize = 9;

/// A spell's cast: once the share of its clip still to play falls below the spell's it acts
/// once, and it ends with less than 0.3 s of its clip after (`0x521D60`, `0x522480`), or under a
/// combo with its clip ([`cast_ends`]).
pub(super) fn cast(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let combo = around.combo_runs();
    let Around {
        commands,
        experience,
        creatures,
        acts,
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
    // Once the share of its clip still to play falls below the spell's, it acts
    // once: its regeneration starts and its object does what it does (`0x521D60`,
    // `0x522480`; `spells`), and an attack ordered after it is taken; then it ends
    // (`cast_ends`).
    if playing.struck == 0 && playing.points.first().is_some_and(|&p| due(p, done)) {
        playing.spell_acts();
        arts.start(making.art);
        // The fireball turns him again as it acts, to its target's place of that tick
        // where it has one (`0x522480` at `0x5235D1`), from the saddle his horse with
        // him (`0x52364D`, #4045).
        if spells::turns_at_act(making.art)
            && playing.target != hero
            && let Ok((_, at, ..)) = creatures.get(playing.target)
        {
            let toward = (at.translation() - here).with_y(0.0);
            if toward.length() > f32::EPSILON {
                transform.rotation = hero::facing(toward);
            }
        }
        // The spell's level in play is read at its act (`0x522480`, `0x580A10`), or the combo
        // step's level (`making.level`, `0x56ABE0`; docs/re/arts.md, "The spells' cast").
        let level = making
            .level
            .or_else(|| {
                arts.arts.level_in_play(
                    making.art,
                    Creature {
                        kind: arts.kind,
                        level: experience.level,
                        player: true,
                    },
                )
            })
            .unwrap_or(playing.level);
        acts.write(crate::spells::Acts {
            caster: hero,
            spell: making.art,
            target: playing.target,
            point: playing.point,
            level,
        });
    }
    let left = (1.0 - done) * playing.seconds;
    if cast_ends(playing, left, finished, combo) {
        end(commands);
    }
}

/// Whether a cast `playing` with `left` seconds of its clip to play ends at this frame: with its
/// clip done (`finished`), or once it acted with less than 0.3 s left (`spells::STANDS_WITHIN`),
/// but where a combo runs (`combo`), whose runner it calls at that point in its place, never
/// ending by itself (`0x51D61F`–`0x51D63F`; docs/re/arts.md, "The spells' cast").
pub(super) fn cast_ends(playing: &Playing, left: f32, finished: bool, combo: bool) -> bool {
    finished || (!combo && playing.struck > 0 && left < spells::STANDS_WITHIN)
}

/// The Dark Elf's traps: below 0.7 left of its clip he throws its ball to the action's point,
/// which makes the trap where it lands (`0x506770`).
pub(super) fn trap(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        rules,
        children,
        bones,
        worn,
        ..
    } = around;
    let Parts {
        hero,
        making,
        combat,
        base,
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
    // Below 0.7 left of its clip he throws its ball to the action's point, which makes
    // the trap where it lands; its regeneration starts; then it plays on to its end
    // after the stance (`0x506770`; docs/re/arts.md, "Which arts end at their act",
    // #4264).
    if playing.struck > 0 || !due(1.0 - arts::TRAPS, done) {
        if finished {
            end(commands);
        }
        return;
    }
    arts.start(making.art);
    let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
    // Its strikes' factor by his skills 2 and 26, his `a2` and the points spent on it
    // (`0x5AC6E9`, #3135).
    let trap = rules.trap_factor(
        &arts.skills,
        (
            combat.map_or(0.0, |combat| combat.attributes[2]),
            base.map_or(0, |base| base.extras[2]),
        ),
    );
    // From his right hand (the bone 2, `0x5A55B2`, #2112).
    let hand = bone(hero, &[HAND_BONE], children, (bones, worn)).unwrap_or(here);
    crate::spells::throw_trap(
        commands,
        hero,
        (making.art, playing.level),
        (multipliers, trap),
        (hand, playing.point, body.level()),
    );
    playing.struck = 1;
    playing.act();
}

/// The Daemon's ring of poison, fan of bolts and breath of fire: each once, below 0.3 of its
/// clip (`0x5192E0`, `0x51AD2B`).
pub(super) fn ring_fan_breath(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        creatures,
        sizes,
        launches,
        ways,
        heights,
        rings,
        points,
        data,
        ..
    } = around;
    let Parts {
        hero,
        making,
        combat,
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
    // Below 0.3 of its clip, once: the ring of poison burns every hostile creature
    // alive within its reach and the creature's size (`0x5192E0` at `0x51A9B7`), or
    // the fan of bolts leaves her toward her target, else her point (at `0x51AD88`);
    // its regeneration starts, and the art plays on to its end after the stance, as
    // the original's AI state 11 holds, which keeps her health ring (`0x599A04`,
    // #4239).
    if playing.struck > 0 || !due(1.0 - arts::DAEMON_ACTS, done) {
        if finished {
            end(commands);
        }
        return;
    }
    let record = arts.tables.weapon_arts.iter().find(|a| a.id == making.art);
    let multipliers = combat.map_or([1.0; 4], |combat| combat.multipliers);
    if let Some(record) = record {
        if playing.style == Style::Breath {
            // Her breath toward her point (`0x51AD2B`).
            let fire = crate::breath::Fire {
                by: hero,
                damage: arts::ring_poison(record, playing.level, multipliers[1]),
                seconds: to_f32(arts::daemon_ratio(record, playing.level)),
            };
            info!("making: {} breathes {fire:?}", making.art);
            // From her place to the point, each at its ground's height, her
            // height in the frame her ground's (`0x51AA29` to `0x51AB59`).
            let grounded =
                |at: Vec3| at.with_y(heights.standing(at.x, at.z, body.level()).unwrap_or(at.y));
            commands.spawn((
                crate::breath::Breath::new(
                    fire,
                    grounded(here),
                    grounded(playing.point),
                    body.level(),
                ),
                DespawnOnExit(crate::game::AppState::InGame),
            ));
        } else if playing.style == Style::Ring {
            let seconds = to_f32(arts::daemon_ratio(record, playing.level));
            let poison = arts::ring_poison(record, playing.level, multipliers[3]);
            let level = body.level();
            let ring_reach = data
                .as_deref()
                .and_then(|data| data.0.tables.item_size(arts::RING_ITEM))
                .unwrap_or_else(|| crate::arrows::size(0));
            let burned: Vec<Entity> = creatures
                .iter()
                .filter(|&(entity, at, mind, health)| {
                    let size = sizes.get(entity).map_or(crate::arrows::size(0), |s| s.0);
                    mind.hostile()
                        && health.current > 0
                        && ways.get(entity).ok().and_then(|way| way.level) == level
                        && (at.translation() - here).xz().length() < ring_reach + size
                })
                .map(|(entity, ..)| entity)
                .collect();
            info!(
                "making: {}'s ring burns {} creatures for {poison} a second, {seconds} s",
                making.art,
                burned.len()
            );
            // Its look, the object 1008 at him (`0x51B46E`).
            rings.write(crate::poison_rings::Made {
                at: here,
                kind: crate::poison_rings::Kind::Poison,
                level: body.level(),
            });
            commands
                .entity(hero)
                .entry::<crate::burns::Burns>()
                .or_default()
                .and_modify(move |mut burns| {
                    for entity in burned {
                        burns.add(entity, arts::Burn::new(poison, 3, seconds));
                    }
                });
        } else {
            let aim = creatures
                .get(playing.target)
                .ok()
                .filter(|(.., health)| health.current > 0)
                .map_or(playing.point, |(_, at, ..)| at.translation());
            let n = arts::daemon_ratio(record, playing.level);
            // `0x4D22E0` answers 1.0 for every creature, the Daemon's type included.
            let physical = arts::ring_poison(record, playing.level, 1.0);
            let magic = arts::fan_magic(record, playing.level, multipliers[2]);
            // The line, its length with its height and its turns in the effects'
            // frame, the bolts' directions brought to the ground (`0x51AF2B`; #4228).
            let line = aim - here;
            let fan = arts::fan(crate::iso::in_flight_3d(line), n);
            let line = line.xz();
            info!(
                "making: {} fans out {} bolts of {magic} magic",
                making.art,
                fan.len()
            );
            // Daemon's 1103 calls `DEMON_CAST` once (`0x51B233`) and a second time when the fan
            // count exceeds 9 (`0x51B262`; docs/re/sound.md, "Spells and arts").
            let plays = 1 + usize::from(fan.len() > DEMON_SECOND_CAST_ABOVE);
            for _ in 0..plays {
                for &id in crate::art_sounds::objects(making.art).1 {
                    points.write(crate::sfx::PlayAt {
                        sound: crate::sfx::Of::Id(id),
                        point: here,
                        rate: (0.5, crate::sfx::Roll::None),
                        factor: 1.0,
                    });
                }
            }
            for direction in fan {
                launches.write(crate::bolts::Launch {
                    shooter: hero,
                    direction: crate::iso::flight(direction).xz().normalize_or(line),
                    course: crate::bolts::Course::emperor(),
                    damages: [physical, 0.0, magic, 0.0],
                    wait: 0.0,
                });
            }
        }
    }
    arts.start(making.art);
    playing.struck = 1;
    playing.act();
}
