//! The spells' act: [`act`] carries out each spell that [`Acts`] sends, with its object's sound
//! ([`object_sound`]) (docs/re/arts.md, "The spells' cast", "The objects' actions").

use super::*;

/// The living hostile creatures on `floor` about `here` that the Wood Elf's changeling (36) may
/// change (`0x525C8C`; docs/re/arts.md, "The Wood Elf's spells").
#[expect(
    clippy::type_complexity,
    reason = "borrows the same Bevy queries as `act`"
)]
pub(super) fn changeling_candidates(
    here: Vec3,
    floor: crate::terrain::Level,
    hearers: &Query<
        (
            Entity,
            &GlobalTransform,
            &ai::Mind,
            Option<&Effects>,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Dies>),
    >,
    sent: &Query<(&GlobalTransform, &crate::crowd::InTheWay, Option<&Combat>)>,
    targets: &Query<(&mut Health, Option<&ai::Mind>, Option<&fight::Ranked>)>,
    animals: &Query<(), With<Changeling>>,
) -> Vec<spells::Changeable<Entity>> {
    hearers
        .iter()
        .filter(|(entity, _, mind, ..)| {
            mind.hostile()
                && !animals.contains(*entity)
                && targets
                    .get(*entity)
                    .is_ok_and(|(health, ..)| health.current > 0)
                && sent.get(*entity).ok().and_then(|(_, way, _)| way.level) == floor
        })
        .map(|(entity, at, mind, ..)| spells::Changeable {
            id: entity,
            distance: (at.translation() - here).xz().length(),
            class: mind.class,
            big: mind.big,
            level: mind.level,
            rank: targets
                .get(entity)
                .ok()
                .and_then(|(.., rank)| rank)
                .map_or(fight::Rank::Common, |rank| rank.0),
        })
        .collect()
}

/// Carries out each spell that acts.
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its resources grouped; \
              the spells read best together"
)]
pub(super) fn act(
    mut commands: Commands,
    mut acts: MessageReader<Acts>,
    (arts, rules, experience): (
        Option<Res<crate::arts::HeroArts>>,
        Res<crate::fight::Rules>,
        Res<fight::Experience>,
    ),
    casters: Query<(&Transform, &Body, Option<&Combat>, Option<&fight::Holding>)>,
    places: Query<&GlobalTransform>,
    sent: Query<(&GlobalTransform, &crate::crowd::InTheWay, Option<&Combat>)>,
    mut targets: Query<(&mut Health, Option<&ai::Mind>, Option<&fight::Ranked>)>,
    (mut launches, mut sounds, mut points, mut cell_triggers): (
        MessageWriter<crate::bolts::Launch>,
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::sfx::PlayAt>,
        Option<MessageWriter<crate::scripts::CellTrigger>>,
    ),
    (mut hits, mut dice, heights, animals): (
        MessageWriter<fight::Hit>,
        ResMut<Dice>,
        Res<crate::terrain::Heights>,
        Query<(), With<Changeling>>,
    ),
    hearers: Query<
        (
            Entity,
            &GlobalTransform,
            &ai::Mind,
            Option<&Effects>,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Dies>),
    >,
) {
    let Some(arts) = arts else {
        acts.clear();
        return;
    };
    for act in acts.read() {
        let Some(record) = arts.tables.spells.iter().find(|s| s.id == act.spell) else {
            warn!("spells: no record {} of the first table", act.spell);
            continue;
        };
        let Ok((at, body, combat, holding)) = casters.get(act.caster) else {
            continue;
        };
        let here = at.translation;
        let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
        let level = i32::try_from(act.level).unwrap_or(1);
        let mut given = Vec::new();
        if spells::lasts(act.spell) && act.spell != spells::SOULS {
            given.push(spells::lasting(record, act.level));
        }
        // The sound of the spell's object at its target, whose sight is `shields`' (below): a
        // loop for the object's life, or once.
        match object_sound(act.spell) {
            Some((sound, true)) => {
                let (_, seconds) = spells::lasting(record, act.level);
                commands.entity(act.target).with_child((
                    crate::hums::Hum(sound),
                    Fades(object_life(act.spell, seconds)),
                    Transform::default(),
                ));
            }
            Some((sound, false)) => {
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(sound),
                    at: Some(act.target),
                    rate: (0.5, crate::sfx::Roll::None),
                });
            }
            None => {}
        }
        // The shields' and the regenerations' sights about their bearer for the spell's time.
        let sight = match act.spell {
            HOLY_SHIELD => Some(crate::shields::Kind::Holy),
            SHIELD_WALL => Some(crate::shields::Kind::Wall),
            SPRING => Some(crate::shields::Kind::Regen(Regen::Mana)),
            REIKI => Some(crate::shields::Kind::Regen(Regen::Health)),
            _ => None,
        };
        if let Some(kind) = sight {
            let (_, seconds) = spells::lasting(record, act.level);
            crate::shields::show(&mut commands, kind, act.target, seconds);
        }
        match act.spell {
            FIREBALL => {
                // For its target's place, or the point where it is gone (`0x522480`).
                let toward = places
                    .get(act.target)
                    .ok()
                    .filter(|_| act.target != act.caster)
                    .map_or(act.point, GlobalTransform::translation);
                let direction = (toward - here)
                    .xz()
                    .try_normalize()
                    .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
                let damages = bolt_damages(record, level, multipliers);
                info!("spells: the fireball leaves for {toward} with {damages:?}");
                launches.write(crate::bolts::Launch {
                    shooter: act.caster,
                    direction,
                    course: crate::bolts::Course::fireball(act.level, true),
                    damages,
                    wait: 0.0,
                });
            }
            REIKI | SPRING => given.extend(spells::effects(record, act.level)),
            // The Daemon's: the call of death's, the force of hell's and the tentacles' effects
            // on her; the fear's five objects about her.
            spells::DOOM | spells::FORCE | spells::TENTACLES => {
                given.extend(spells::daemons(record, act.level));
                if act.spell == spells::FORCE {
                    let seconds = fight_seconds(spells::value(record, 0, act.level));
                    crate::hell_forces::show(&mut commands, act.target, seconds);
                }
                if act.spell == spells::TENTACLES {
                    commands.spawn((
                        TentacleAura {
                            bearer: act.caster,
                            seconds: fight_seconds(spells::value(record, 0, act.level)),
                        },
                        Transform::from_translation(here),
                        Visibility::Inherited,
                        DespawnOnExit(AppState::InGame),
                    ));
                }
            }
            spells::FEAR => fear_objects(
                &mut commands,
                (act.caster, here, body.level()),
                spells::fear(record, act.level),
            ),
            // The Wood Elf's summoning at the order's point, which makes her creature of
            // `0x426F60`, her unicorn, of the level `v₀` for her follower (`0x523413`).
            opensacred_rules::casts::SUMMON => crate::followers::summon(
                &mut commands,
                act.caster,
                opensacred_rules::casts::summoned(arts.kind, 0),
                spells::value(record, 0, act.level),
                act.point,
            ),
            // The Wood Elf's: the speed's effects from each of its two objects, the second's 28
            // refused (`0x526625`).
            spells::SPEED => {
                // Its two systems at the bearer's root for its seconds (846, `0x526625`).
                let seconds = fight_seconds(spells::value(record, 0, act.level));
                crate::speed_sights::show(&mut commands, act.target, seconds);
                let once = spells::effects(record, act.level);
                given.extend(once.iter().copied());
                given.extend(once.into_iter().filter(|(e, _)| e.id != 28));
            }
            spells::PLANT_HEAL => {
                // Its butterflies about the bearer (851, `0x526806`).
                crate::plant_healings::show(&mut commands, act.target);
                let lore = opensacred_rules::fight::magic_lore(&arts.skills, &rules);
                let health = spells::healing(record, act.level, lore);
                if let Ok((mut bearer, ..)) = targets.get_mut(act.target) {
                    bearer.current = bearer.current.saturating_add(health).min(bearer.most);
                    info!("spells: the plants heal {health}, to {}", bearer.current);
                }
                crate::effects::heal_cures(&mut commands, act.target);
            }
            spells::BUBBLE => {
                let toward = places
                    .get(act.target)
                    .ok()
                    .filter(|_| act.target != act.caster)
                    .map_or(act.point, GlobalTransform::translation);
                let direction = (toward - here)
                    .xz()
                    .try_normalize()
                    .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
                let mut course = crate::bolts::Course::passing(spells::BUBBLE_COURSE, 6);
                course.beat = spells::BUBBLE_BEAT;
                course.bursts = Some(spells::BURST);
                launches.write(crate::bolts::Launch {
                    shooter: act.caster,
                    direction,
                    course,
                    damages: bolt_damages(record, level, multipliers),
                    wait: 0.0,
                });
            }
            spells::THORNS => {
                // About the target's place, else the point.
                let centre = places
                    .get(act.target)
                    .ok()
                    .filter(|_| act.target != act.caster)
                    .map_or(act.point, GlobalTransform::translation);
                thorns(
                    &mut commands,
                    (&mut dice, &heights),
                    &mut points,
                    (record, act.level),
                    (act.caster, body.level(), true),
                    (centre, THORNS_SCATTER),
                    bolt_damages(record, level, multipliers),
                );
            }
            spells::SOULS => {
                // Its souls about her, homing, each striking the first it touches once a
                // second; her effect `0x22` for their value 1 (`0x5268E5`).
                let seconds = fight_seconds(spells::value(record, 1, act.level));
                let effect = Effect {
                    id: spells::LASTS,
                    whole: 0,
                    value: 0.0,
                    art: u32::from(act.spell),
                    level: 0,
                };
                given.push((effect, seconds));
                let damages = bolt_damages(record, level, multipliers);
                let n = spells::count(record, act.level);
                for i in 0..n {
                    let angle = std::f32::consts::TAU * fight_seconds(i) / fight_seconds(n)
                        + spells::SOULS_ANGLE;
                    // 50 off along the world's sin and cos, only where a creature may stand, on
                    // the ground there (`0x5268E5`, `0x636890`; #2056).
                    let place =
                        here + Vec3::new(angle.sin(), 0.0, angle.cos()) * spells::SOULS_FROM;
                    let cell = crate::paths::cell_of(place.x, place.z);
                    let Some(ground) = heights
                        .standing(place.x, place.z, body.level())
                        .filter(|_| heights.walkable_on(cell, body.level()))
                    else {
                        continue;
                    };
                    let place = place.with_y(ground);
                    commands.spawn((
                        Disk {
                            caster: act.caster,
                            target: None,
                            last: None,
                            damages,
                            level: body.level(),
                            left: seconds,
                            cooldown: 0.0,
                            speed: spells::SOULS_SPEED,
                            reach: spells::SOULS_REACH,
                            all: false,
                            flight: Flight::Soul {
                                heading: Vec3::Y,
                                turn: spells::SOULS_TURN,
                            },
                        },
                        Transform::from_translation(place),
                        Visibility::Inherited,
                        crate::hums::Hum(SOULS_LOOP),
                        // It looks as its system (`lost_souls`).
                        crate::lost_souls::Look(seconds),
                        DespawnOnExit(AppState::InGame),
                    ));
                    // Its mark on the ground where it starts (779, `0x526B49`).
                    crate::marks::lay(
                        &mut commands,
                        (place, body.level()),
                        opensacred_rules::particles::SOUL_MARK,
                    );
                }
            }
            spells::TELEPORT => {
                // Set 46's bearer, at a creature of no big type that is no boss nor champion,
                // sends it along the line from him instead and stays, at the creature's level of
                // the spell and its cast's rate (`0x52278F`; docs/re/sets.md, "Set 46's
                // teleport").
                // At a creature refused, the bearer teleports as without the set
                // (docs/decisions/arts.md, "Set 46's teleport at a refused creature moves its
                // bearer").
                let sends = holding.is_some_and(|holding| {
                    holding.0.sets.flags & opensacred_rules::set_bonuses::SENDS_AWAY != 0
                });
                if sends
                    && act.target != act.caster
                    && let Ok((_, Some(mind), ranked)) = targets.get(act.target)
                    && opensacred_rules::set_bonuses::sends_away(
                        mind.big,
                        ranked.map_or(fight::Rank::Common, |ranked| ranked.0),
                    )
                    && let Ok((place, way, its)) = sent.get(act.target)
                {
                    let points = spells::value(
                        record,
                        0,
                        rules
                            .0
                            .creature_spell_level(mind.level, fight::Rank::Common),
                    );
                    let rate = opensacred_rules::arts::cast_rate(
                        its.map_or(opensacred_rules::fight::CAST_SPEED, |c| c.cast),
                    );
                    info!("spells: the teleport sends {} away", act.target);
                    crate::script_attacks::send_teleport(
                        &mut commands,
                        &heights,
                        act.target,
                        (here, place.translation(), act.point, way.level),
                        (points, rate),
                    );
                    continue;
                }
                // Along the line to the point, the last point where he may stand, some 3.35 s
                // over the cast's rate later (`0x522742`); for the local hero each point tested
                // runs its cell's base triggers (`0x45`).
                let level = body.level();
                let layer = heights.floor(level).map_or(0, |(_, floor)| floor);
                let (passes, stands) = crate::script_attacks::teleport_tests(&heights, level);
                let visited = std::cell::RefCell::new(Vec::new());
                let [x, z] = spells::teleport(
                    [here.x, here.z],
                    [act.point.x, act.point.z],
                    spells::value(record, 0, act.level),
                    passes,
                    |point| {
                        let cell = crate::paths::cell_of(point[0], point[1]);
                        let mut cells = visited.borrow_mut();
                        if cells.last() != Some(&cell) {
                            cells.push(cell);
                        }
                        stands(point)
                    },
                );
                if let Some(triggers) = cell_triggers.as_mut() {
                    for cell in visited.into_inner() {
                        triggers.write(crate::scripts::CellTrigger { cell, layer });
                    }
                }
                let rate = opensacred_rules::arts::cast_rate(
                    combat.map_or(opensacred_rules::fight::CAST_SPEED, |c| c.cast),
                );
                let to = Vec3::new(x, heights.standing(x, z, level).unwrap_or(here.y), z);
                commands.entity(act.caster).insert(Teleporting {
                    to: Vec3::new(x, here.y, z),
                    left: spells::TELEPORT_TIME / rate.max(f32::EPSILON),
                    level,
                });
                // Its sights at his feet and at the arrival on the ground (774, 775, `teleports`).
                crate::teleports::spawn(&mut commands, act.caster, (here, to), rate);
            }
            spells::WATER_FORM => {
                let seconds = fight_seconds(spells::value(record, 0, act.level));
                let rate = opensacred_rules::arts::cast_rate(
                    combat.map_or(opensacred_rules::fight::CAST_SPEED, |c| c.cast),
                );
                commands.entity(act.caster).insert(Unseen {
                    after: SHIELD_TIME / rate.max(f32::EPSILON),
                    left: seconds + spells::WATER_AFTER,
                });
                // Its strike follows its caster, its object at his place (783, `0x52313A`).
                crate::light_strikes::strike(
                    &mut commands,
                    StrikeKind::WaterForm,
                    (act.caster, act.caster),
                    rate,
                );
            }
            spells::STONE | spells::CAGE => {
                // A creature of no big type held for its value 0 (the effect 15, action 7): the
                // Mage's stone, or the Wood Elf's cages about it.
                let Ok((health, Some(mind), _)) = targets.get(act.target) else {
                    continue;
                };
                if mind.big || health.current == 0 {
                    continue;
                }
                // The Wood Elf's own cage at a level of her set 60's where it binds.
                let held_at = if act.spell == spells::CAGE {
                    holding.map_or(act.level, |holding| {
                        holding.0.sets.own_cage_level(act.level, experience.level)
                    })
                } else {
                    act.level
                };
                let seconds = fight_seconds(spells::value(record, 0, held_at));
                if act.spell == spells::STONE {
                    let effect = Effect {
                        id: opensacred_rules::fight::TIME,
                        whole: 0,
                        value: 0.0,
                        art: u32::from(act.spell),
                        level: 0,
                    };
                    given.push((effect, seconds));
                    // The stone's sight and skin as long (822, `stones`); its effect 15 freezes
                    // it in what it does (`npc_time`).
                    crate::stones::stone(&mut commands, act.target, seconds);
                } else {
                    // The cages about it (849, `plant_cages`), which hold it as they have grown
                    // (#3166).
                    let cages = spells::count(record, held_at);
                    crate::plant_cages::cage(&mut commands, act.target, cages, (true, seconds));
                }
            }
            spells::CHANGELING => {
                // The nearest 20 hostile creatures on her floor within about 179 of her that it
                // may change, where the original takes the first 20 of its gathering (`0x525C8C`;
                // docs/decisions/arts.md, "The changeling takes the nearest 20"), each into an
                // animal at random (`0x795E20`); not an animal that stands in for one changed,
                // which holds the effect.
                let hostiles =
                    changeling_candidates(here, body.level(), &hearers, &sent, &targets, &animals);
                let levels = (experience.level, act.level);
                for (changed, animal) in spells::changed(hostiles, levels, &mut dice.0) {
                    let (entity, rank) = (changed.id, changed.rank);
                    let seconds = spells::changed_seconds(record, act.level, rank);
                    commands.queue(move |world: &mut World| change(world, entity, animal, seconds));
                }
            }
            spells::BANISHING => {
                // Eight runes at 200 about him, and a zone of 4 cells along each axis about his
                // cell for `v₀` seconds, which sends the creatures in it away (`0x522DE3`).
                let seconds = fight_seconds(spells::value(record, 0, act.level));
                let cell = crate::paths::cell_of(here.x, here.z);
                let zone = Banishing {
                    centre: here,
                    cell,
                    level: body.level(),
                    left: seconds,
                };
                // At its cast, the creatures in it of no boss nor champion and of a level up to
                // 5·L + 3; every hostile one in it, sent away or not, gets the fear's symbol at
                // its feet (`0x59F960`, the object 864 of 16 at `0x59FD33`).
                for (entity, at, mind, ..) in &hearers {
                    let level = sent.get(entity).ok().and_then(|(_, way, _)| way.level);
                    if !inside(&zone, at.translation(), level) || !mind.hostile() {
                        continue;
                    }
                    commands.spawn(fear(entity));
                    let boss = proof(targets.get(entity).ok().and_then(|(.., rank)| rank));
                    if spells::banishes(act.level, mind.level, boss) {
                        commands.entity(entity).insert(Banished { from: here });
                    }
                }
                commands.spawn((
                    zone,
                    Transform::from_translation(here),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
                // Its eight runes look as their systems (`banishing_runes`).
                crate::banishing_runes::circle(
                    &mut commands,
                    &heights,
                    (here, body.level()),
                    seconds,
                );
            }
            spells::FROST_RING => {
                // And its zone, 4 cells along each axis about his cell for 25 s (`0x52555A`).
                commands.spawn((
                    Frosting {
                        cell: crate::paths::cell_of(here.x, here.z),
                        level: body.level(),
                        spell: act.level,
                        left: spells::FROST_LIFE,
                    },
                    DespawnOnExit(AppState::InGame),
                ));
                let damages = bolt_damages(record, level, multipliers);
                for k in 0..8u8 {
                    // 170 off along the world's sin and cos, at a whole place (#4077), only
                    // where a creature may stand, on the ground there (`0x52555A`, `0x636890`;
                    // #2050, #2052).
                    let [x, z] = spells::frost_place(here.xz().into(), k);
                    let at = Vec3::new(x, here.y, z);
                    let cell = crate::paths::cell_of(at.x, at.z);
                    let Some(ground) = heights
                        .standing(at.x, at.z, body.level())
                        .filter(|_| heights.walkable_on(cell, body.level()))
                    else {
                        continue;
                    };
                    let at = at.with_y(ground);
                    commands.spawn((
                        Aura {
                            caster: act.caster,
                            follows: None,
                            reach: spells::FROST_REACH,
                            classes: &[],
                            damages: Some(damages),
                            gives: Vec::new(),
                            key: act.spell,
                            level: body.level(),
                            left: spells::FROST_LIFE,
                            cooldown: 0.0,
                            strikes: Strikes::About,
                        },
                        Transform::from_translation(at),
                        Visibility::Inherited,
                        // It looks as its system (`icebergs`).
                        crate::icebergs::Look(spells::FROST_LIFE),
                        DespawnOnExit(AppState::InGame),
                    ));
                }
            }
            spells::WHIRLWIND | spells::SPLINTERS => {
                // A fan of bolts along the line to the target's place, or the point, passing
                // through what they strike once a second (`0x524EA2`, `0x5258B5`).
                let toward = places
                    .get(act.target)
                    .ok()
                    .filter(|_| act.target != act.caster)
                    .map_or(act.point, GlobalTransform::translation);
                let line = (toward - here).xz();
                let base = line
                    .try_normalize()
                    .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
                let n = spells::count(record, act.level);
                let (course, look) = if act.spell == spells::WHIRLWIND {
                    (spells::WHIRLWIND_COURSE, 4)
                } else {
                    (spells::SPLINTERS_COURSE, 5)
                };
                let damages = bolt_damages(record, level, multipliers);
                let mut course = crate::bolts::Course::passing(course, look);
                if act.spell == spells::WHIRLWIND {
                    course.knocks = Some(spells::whirlwind_knocks(
                        record,
                        act.level,
                        experience.level,
                    ));
                }
                for angle in spells::fan(act.spell, n, in_frame(line).length()) {
                    launches.write(crate::bolts::Launch {
                        shooter: act.caster,
                        direction: fanned(base, angle),
                        course,
                        damages,
                        wait: 0.0,
                    });
                }
            }
            spells::METEORS => {
                let damages = bolt_damages(record, level, multipliers);
                meteors(
                    &mut commands,
                    &mut dice,
                    (record, act.level),
                    (act.caster, body.level()),
                    act.point,
                    damages,
                );
            }
            spells::CHAIN => {
                // Its first strike on its target at once where its bolt reaches it, then its
                // leaps (`0x526CAA`).
                if act.target == act.caster || places.get(act.target).is_err() {
                    continue;
                }
                let damages = bolt_damages(record, level, multipliers);
                chain_lightning(
                    &mut commands,
                    (act.caster, act.target),
                    spells::value(record, 0, act.level),
                    damages,
                    body.level(),
                );
            }
            spells::SPIRAL => {
                spiral_flames(
                    &mut commands,
                    true,
                    (record, act.level),
                    (act.caster, here, body.level()),
                    bolt_damages(record, level, multipliers),
                );
            }
            spells::PURGATORY => {
                purgatory(
                    &mut commands,
                    true,
                    (record, act.level),
                    (act.caster, body.level()),
                    act.point,
                    bolt_damages(record, level, multipliers),
                );
            }
            spells::DISK => {
                let damages = bolt_damages(record, level, multipliers);
                commands.spawn((
                    Disk {
                        caster: act.caster,
                        target: None,
                        last: None,
                        damages,
                        level: body.level(),
                        left: fight_seconds(spells::value(record, 0, act.level)),
                        cooldown: 0.0,
                        speed: spells::DISK_SPEED,
                        reach: spells::DISK_REACH,
                        all: false,
                        // From his feet, straight up (`0x527BA9`, `0x5A55F8`, #2115).
                        flight: Flight::HellDisk { heading: Vec3::Y },
                    },
                    HellDisk,
                    Transform::from_translation(here),
                    Visibility::Inherited,
                    crate::hums::Hum(HELL_DISK_LOOP),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            spells::HELLFIRE => {
                // It strikes from its growth's end to its seconds, and lives and sounds while it
                // shrinks after (#2114).
                let (strikes, lives) =
                    spells::hellfire_times(fight_seconds(spells::value(record, 0, act.level)));
                commands.spawn((
                    Aura {
                        caster: act.caster,
                        follows: None,
                        reach: 0.0,
                        classes: &[],
                        damages: Some(bolt_damages(record, level, multipliers)),
                        gives: Vec::new(),
                        key: act.spell,
                        level: body.level(),
                        left: strikes,
                        cooldown: spells::HELLFIRE_GROWS,
                        strikes: Strikes::OneAtRandom,
                    },
                    Transform::from_translation(act.point),
                    DespawnOnExit(AppState::InGame),
                ));
                commands.spawn((
                    DemonFire {
                        times: (strikes, lives),
                    },
                    Fades(lives),
                    Transform::from_translation(act.point),
                    Visibility::Inherited,
                    crate::hums::Hum(DEMON_FIRE_LOOP),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            spells::CHOIR => {
                // The nearest 20 creatures hostile to the hero, alive, within its reach, of no
                // big type and without its effect: each with a choir following it, striking it
                // once a second, the effect 35 keyed by the spell, and the effect 15 of its
                // time's factor by its level for the spell's seconds (`spells::choir_slows`).
                let seconds = fight_seconds(spells::value(record, 0, act.level));
                let damages = bolt_damages(record, level, multipliers);
                let floor = body.level();
                // On her floor (`0x600730` at `0x527DD9`), taking the nearest 20 of those its
                // tests admit (docs/decisions/arts.md, "The changeling takes the nearest 20").
                let mut taken: Vec<(Entity, f32, f32)> = hearers
                    .iter()
                    .filter(|(hearer, at, mind, effects, _)| {
                        mind.hostile()
                            && targets
                                .get(*hearer)
                                .is_ok_and(|(health, ..)| health.current > 0)
                            && sent.get(*hearer).ok().and_then(|(_, way, _)| way.level) == floor
                            && !mind.big
                            && !effects.is_some_and(|e| e.holds_any(&[act.spell]))
                            && (at.translation() - here).xz().length() < spells::CHOIR_REACH
                    })
                    .map(|(entity, at, .., size)| {
                        (
                            entity,
                            size.map_or(arrows::size(0), |size| size.0),
                            (at.translation() - here).xz().length_squared(),
                        )
                    })
                    .collect();
                taken.sort_by(|a, b| a.2.total_cmp(&b.2));
                taken.truncate(spells::CHOIR_MOST);
                for (hearer, size, _) in taken {
                    let effect = Effect {
                        id: BORNE,
                        whole: 0,
                        value: 0.0,
                        art: u32::from(act.spell),
                        level: 0,
                    };
                    let slows = targets.get(hearer).map_or(1.0, |(health, _, rank)| {
                        let boss = rank.is_some_and(|rank| rank.0 == fight::Rank::Boss);
                        spells::choir_slows(health.level, boss, act.level)
                    });
                    let slowing = Effect {
                        art: u32::from(act.spell),
                        ..Effect::new(opensacred_rules::fight::TIME, slows)
                    };
                    debug!("spells: the choir slows {hearer} to {slows:.2}");
                    give(
                        &mut commands,
                        hearer,
                        vec![(effect, seconds), (slowing, seconds)],
                    );
                    commands.spawn((
                        Aura {
                            caster: act.caster,
                            follows: Some(hearer),
                            reach: 0.0,
                            classes: &[],
                            damages: Some(damages),
                            gives: Vec::new(),
                            key: act.spell,
                            level: body.level(),
                            left: seconds,
                            cooldown: 0.0,
                            strikes: Strikes::Bearer,
                        },
                        Transform::from_translation(here),
                        // It looks as its system on the creature (`choirs`).
                        crate::choirs::Look { size, seconds },
                        DespawnOnExit(AppState::InGame),
                    ));
                }
            }
            spells::MINES => {
                // His sign, with the mines' count of its values' ratio; their damages by his
                // weapons' multipliers, the second array (`0x528995`). It locks the spell on him
                // while it lives (`spells::MINES_LOCK`, `unlock_mines`).
                let lock = Effect {
                    id: BORNE,
                    whole: 0,
                    value: 0.0,
                    art: u32::from(spells::MINES),
                    level: 0,
                };
                give(&mut commands, act.caster, vec![(lock, spells::MINES_LOCK)]);
                let damages = bolt_damages(
                    record,
                    level,
                    combat.map_or([1.0; 4], |combat| combat.multipliers),
                );
                let left = spells::ratio(record, 0, 1, act.level);
                commands.spawn((
                    MineSign {
                        caster: act.caster,
                        left,
                        total: left,
                        cooldown: 0.0,
                        damages,
                        level: body.level(),
                    },
                    Transform::from_translation(here),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            // The Dwarf's: the greed's and the steel's effects at once; the burrowing's and the
            // armour's with their action 6, the armour's object's effect 35 too.
            spells::GREED | spells::STEEL => {
                given.extend(spells::dwarfs(record, act.level));
                // The steel's object 1022 on its target (`0x5288BF`, `dwarf_armours`), the
                // greed's 1155 at its caster (`0x528A9C`, `dwarf_greeds`).
                let seconds = fight_seconds(spells::value(record, 0, act.level));
                if act.spell == spells::STEEL {
                    crate::dwarf_armours::show(&mut commands, act.target, true, seconds);
                } else {
                    crate::dwarf_greeds::show(&mut commands, act.caster, seconds);
                }
            }
            spells::BURROWING | spells::ARMOUR => {
                given.extend(spells::dwarfs(record, act.level));
                given.extend(spells::effects(record, act.level));
                if act.spell == spells::BURROWING {
                    // Its dome 1152 over its caster (`0x5287B9`, `dwarf_burrows`).
                    let seconds = fight_seconds(spells::value(record, 0, act.level));
                    crate::dwarf_burrows::show(&mut commands, act.caster, seconds);
                }
                if act.spell == spells::ARMOUR {
                    // Its object 1021 on its target (`0x5286CE`, `dwarf_armours`).
                    let seconds = fight_seconds(spells::value(record, 0, act.level));
                    crate::dwarf_armours::show(&mut commands, act.target, false, seconds);
                    let effect = Effect {
                        id: BORNE,
                        whole: 0,
                        value: 0.0,
                        art: u32::from(act.spell),
                        level: 0,
                    };
                    given.push((effect, fight_seconds(spells::value(record, 0, act.level))));
                }
            }
            QUICKENING => {
                // As the stone skin's, its clock at the cast's rate (`0x7883C0`).
                let rate = opensacred_rules::arts::cast_rate(
                    combat.map_or(opensacred_rules::fight::CAST_SPEED, |c| c.cast),
                );
                commands.entity(act.target).insert(Shielding {
                    left: SHIELD_TIME / rate.max(f32::EPSILON),
                    effects: spells::effects(record, act.level),
                    skin: Some((
                        crate::skins::Overlay::Speed,
                        fight_seconds(spells::value(record, 0, act.level)),
                    )),
                });
                // Its strike follows its caster, its object at his place (825, `0x524C8C`).
                crate::light_strikes::strike(
                    &mut commands,
                    StrikeKind::Quickening,
                    (act.caster, act.caster),
                    rate,
                );
            }
            SHIELD_WALL => {
                given.extend(spells::turning(record, act.level));
                commands.entity(act.target).insert(Shielding {
                    left: WALL_TIME,
                    effects: spells::effects(record, act.level),
                    skin: None,
                });
            }
            HOLY_SHIELD => given.push(spells::holy_shield(record, act.level)),
            IRRITATION | CONVERSION => {
                // On a hostile creature alive; conversion (`0x5242D3`) refuses a big type whole,
                // while a boss or a champion (`+0x2B8` bit `0x40`) still gets the object's sight
                // (`0x524196`, `0x5242D3`) and only the action 7's effect is withheld.
                let Ok((health, Some(mind), rank)) = targets.get(act.target) else {
                    continue;
                };
                let alive = health.current > 0;
                if !mind.hostile() || !alive || (act.spell == CONVERSION && mind.big) {
                    info!("spells: {} does not hold {}", act.spell, act.target);
                    continue;
                }
                // Its sight for the hold's seconds untruncated (816, 806; `holding_sights`).
                let seconds =
                    spells::holding_sight(record, act.level, experience.level, health.level);
                if act.spell == IRRITATION {
                    crate::holding_sights::burn(&mut commands, act.target, seconds);
                } else {
                    crate::holding_sights::convert(&mut commands, act.target, seconds);
                }
                let rank = rank.map_or(fight::Rank::Common, |rank| rank.0);
                if spells::holds_target(act.spell, (mind.hostile(), alive), rank, mind.big) {
                    given.extend(spells::holding(
                        record,
                        act.level,
                        experience.level,
                        health.level,
                    ));
                } else {
                    info!("spells: {} does not hold {}", act.spell, act.target);
                }
            }
            CRUSADERS_STRENGTH => {
                commands.entity(act.target).insert(Shielding {
                    left: STRENGTH_TIME,
                    effects: spells::effects(record, act.level),
                    skin: Some((
                        crate::skins::Overlay::Cross,
                        fight_seconds(spells::value(record, 0, act.level)),
                    )),
                });
                // Its strike follows its target, its object at its caster's place, at the
                // world's time (818, `0x5244EF`).
                crate::light_strikes::strike(
                    &mut commands,
                    StrikeKind::Crusader,
                    (act.target, act.caster),
                    1.0,
                );
            }
            STONE_SKIN => {
                // The shield's clock runs at the cast's rate (`+0x3E`).
                let rate = opensacred_rules::arts::cast_rate(
                    combat.map_or(opensacred_rules::fight::CAST_SPEED, |c| c.cast),
                );
                commands.entity(act.target).insert(Shielding {
                    left: SHIELD_TIME / rate.max(f32::EPSILON),
                    effects: spells::effects(record, act.level),
                    skin: Some((
                        crate::skins::Overlay::Glow,
                        fight_seconds(spells::value(record, 0, act.level)),
                    )),
                });
                // Its strike follows its bearer, its object at its place (769, `0x522CDD`).
                crate::light_strikes::strike(
                    &mut commands,
                    StrikeKind::StoneSkin,
                    (act.target, act.target),
                    rate,
                );
            }
            HEALING => {
                let lore = opensacred_rules::fight::magic_lore(&arts.skills, &rules);
                let health = spells::healing(record, act.level, lore);
                if let Ok((mut bearer, ..)) = targets.get_mut(act.target) {
                    bearer.current = bearer.current.saturating_add(health).min(bearer.most);
                    info!("spells: the healing gives {health}, to {}", bearer.current);
                }
                crate::effects::heal_cures(&mut commands, act.target);
                // Its object's sparks and sound (784, `healings`).
                crate::healings::heal(&mut commands, act.target, true);
            }
            LIGHTNING => {
                // Its object at its target strikes it alone at its first frame, of the record's
                // damages by the caster's spells' multipliers (`0x5B5069`).
                let Ok(place) = places.get(act.target) else {
                    continue;
                };
                let damages = bolt_damages(record, level, multipliers);
                info!(
                    "spells: the lightning strikes {} for {damages:?}",
                    act.target
                );
                hits.write(fight::Hit {
                    attacker: act.caster,
                    target: act.target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: true,
                    object: true,
                    weapon: None,
                });
                crate::lightning_strikes::strike(
                    &mut commands,
                    act.target,
                    place.translation(),
                    true,
                );
            }
            spell => {
                let Some(area) = spells::area(spell) else {
                    continue;
                };
                let seconds = fight_seconds(spells::value(record, 0, act.level));
                let follows = area.follows.then_some(act.target);
                let centre = match follows {
                    Some(bearer) => places.get(bearer).map_or(here, |at| at.translation()),
                    None => act.point,
                };
                let damages = bolt_damages(record, level, multipliers);
                info!(
                    "spells: {spell} strikes within {} for {seconds} s with {damages:?}",
                    area.reach
                );
                strikes_about(
                    &mut commands,
                    (record, act.level),
                    (act.caster, follows, body.level()),
                    centre,
                    damages,
                );
                // The fire skin's effects of its record at once, and the turning aside of the
                // fire skin and the gust.
                given.extend(spells::turning(record, act.level));
                if spell == FIRE_SKIN {
                    given.extend(spells::effects(record, act.level));
                }
                if spells::borne(spell) {
                    let effect = Effect {
                        id: BORNE,
                        whole: 0,
                        value: 0.0,
                        art: u32::from(spell),
                        level: 0,
                    };
                    given.push((effect, seconds));
                }
            }
        }
        give(&mut commands, act.target, given);
    }
}

/// The life of the object of the spell `spell` of `seconds`, which its loop holds: the shield
/// wall's unbuilt past its seconds ([`opensacred_rules::particles::ShieldWall::life`]), the holy
/// shield's and the mana's spring's ending at them (docs/re/effects.md, "The holy shield, the
/// shield wall, the mana's spring and the regeneration").
pub(super) fn object_life(spell: u16, seconds: f32) -> f32 {
    if spell == SHIELD_WALL {
        opensacred_rules::particles::ShieldWall::life(seconds)
    } else {
        seconds
    }
}

/// The sound of the object of the spell `spell` whose sight `shields` draws, and whether it loops
/// (docs/re/sound.md, "Spells and arts"): the holy shield's 819 (`0x785DE0`) loops
/// `SERA_LICHTSCHILD_LOOP` (2040), the shield wall's 834 (`0x78B040`) `MAGE_MAGIESCHILD_LOOP`
/// (2022) and the mana's spring's 835 (`0x78B4B0`) 2028 from their starts while they live, and
/// the regeneration's 836 (`0x78B900`) plays 2042 once as it starts.
pub(super) fn object_sound(spell: u16) -> Option<(u32, bool)> {
    match spell {
        HOLY_SHIELD => Some((2040, true)),
        SHIELD_WALL => Some((2022, true)),
        SPRING => Some((2028, true)),
        REIKI => Some((2042, false)),
        _ => None,
    }
}
