//! The peaceful creatures' behaviours and the guards', at each of the world's ticks
//! ([`behave`]): the animals, the guards and the townsfolk walked, turned and stopped as the
//! rules' behaviours decide, and a townsperson's flight from a danger ([`danger`]), following
//! docs/re/ai.md, "The peaceful creatures' behaviours".

use super::*;

/// Where a townsperson at `here` in danger runs from its threat, the nearest of `hostiles` within
/// 800 (`0x4F0BDA`), as the rules send it (`opensacred_rules::minds::runs_from`), not into a
/// house (docs/decisions/ai.md, "Townsfolk's traders, doors and danger"); `None` out of danger.
pub(super) fn danger(here: Vec3, hostiles: &[Vec3], rng: &mut Rng) -> Option<Vec3> {
    let threat = hostiles
        .iter()
        .copied()
        .filter(|at| (*at - here).xz().length() < DANGER)
        .min_by(|a, b| {
            (*a - here)
                .length_squared()
                .total_cmp(&(*b - here).length_squared())
        })?;
    Some(point(runs_from(spot(here), spot(threat), rng), here.y))
}

/// The peaceful creatures' behaviours while they stand awake, at every tick (`0x4EF150`); a
/// creature farther than 1,500 from the hero goes dormant again, a townsperson farther than 600
/// times the camera's zoom. A townsperson decides at each of the hero's looks, which wake it, as
/// the original's goes dormant after most of its rolls and decides again when woken. An idle
/// creature, or a townsperson between its rolls, that shares its cell with another parts from it
/// by chance (`0x544890`); an animal awake strolls at once. The decisions are the rules'
/// (`opensacred_rules::minds`); this system finds the creatures, the doors and the cells they
/// take, and walks, turns and stops them.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(super) fn behave(
    mut commands: Commands,
    mut minds: ResMut<Minds>,
    nearest: Res<Nearest>,
    crowd: Res<Crowd>,
    (heights, dungeons): (Res<Heights>, Option<Res<crate::daynight::Dungeons>>),
    (hero, keys, hero_gait): (
        Query<(Entity, &Transform, &Body, Option<&crate::attack::Attack>)>,
        crate::controls::Keys,
        Option<Res<crate::hero::Hero>>,
    ),
    cameras: Query<&Projection, crate::iso::Eye>,
    doors: Query<(Entity, &Object, &Door), Without<Mind>>,
    npcs: Option<Res<Npcs>>,
    clock: Res<Clock>,
    daemon: Res<Daemon>,
    mut creatures: Query<
        (Entity, &mut Transform, &InTheWay, &mut Mind, Option<&Walk>),
        (
            Without<Body>,
            Without<crate::npcs::Dies>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    forms: Option<Res<crate::forms::Forms>>,
    (followers, queued, arms, clips, (ran, once)): (
        Query<(), With<crate::followers::Follower>>,
        Query<
            (),
            Or<(
                With<crate::npcs::ScriptQueue>,
                With<crate::npcs::ScriptClip>,
            )>,
        >,
        Query<&crate::npcs::Arms>,
        Query<&crate::npcs::Npc>,
        (
            Query<(), With<Ran>>,
            Query<(), Or<(With<crate::npcs::ScriptClip>, With<Talks>)>>,
        ),
    ),
) {
    let Some((the_hero, hero, body, attack)) = hero.iter().next() else {
        return;
    };
    // The hero shoos the children standing with Shift held, the walk's key (`0x4F2AD7`, #1364).
    let shoos = body.moving().is_none() && keys.pressed(crate::controls::Action::Walk);
    // The hero attacks while its attack has a target (`0x4EB890`).
    let hero_attacks = attack.is_some_and(|attack| attack.target().is_some());
    // The hero's gait, which a child that follows her takes (docs/re/ai.md, "Partners").
    let hero_runs = hero_gait.is_none_or(|hero| hero.gait == crate::hero::Gait::Run);
    let hero = hero.translation;
    // Every creature as a guard sees it, for the nearest hostile to it, the hero among them
    // (`0x4EEE40`): the hero of its side 1 and a type of no exception's.
    let others: Vec<Other> = creatures
        .iter()
        .map(|(entity, transform, _, mind, _)| Other::of(entity, transform.translation, mind))
        .chain(std::iter::once(Other {
            entity: the_hero,
            at: hero,
            side: minds::HEROES,
            creature: 0,
            class: 0,
            level: 0,
            size: minds::SIZE,
            turned: false,
            fighting: false,
            tagged: false,
        }))
        .collect();
    // Whether the hero stands on a settlement's ground, where the children gather about it.
    let in_settlement = heights
        .flags(paths::cell_of(hero.x, hero.z))
        .is_some_and(|flags| flags & SETTLEMENT != 0);
    // The children at play this tick, whom the others follow.
    let mut playing: Vec<(Entity, Vec3)> = Vec::new();
    // The camera's zoom, its scale.
    let zoom = cameras
        .iter()
        .find_map(|projection| match projection {
            Projection::Orthographic(ortho) => Some(ortho.scale),
            _ => None,
        })
        .unwrap_or(1.0);
    let side = crate::iso::CELL * 64.0;
    let sector = |p: Vec3| ((p.x / side).floor(), (p.z / side).floor());
    // What the animals may fear: every creature, an animal of the classes 4 and 6 only while it
    // attacks, and the hero (`minds::Mind::fears`, #1364).
    let feared: Vec<(Entity, Vec3, bool, u32, bool)> = creatures
        .iter()
        .map(|(entity, transform, _, mind, _)| {
            (
                entity,
                transform.translation,
                matches!(mind.class, 4 | 6),
                mind.flags,
                mind.fighting(),
            )
        })
        .chain(std::iter::once((
            Entity::PLACEHOLDER,
            hero,
            false,
            0,
            hero_attacks,
        )))
        .collect();
    // What the townsfolk visit and take for partners: the farm and wild animals, the humans of
    // class 3 and the traders, at the hero's looks.
    let [animals, humans, traders]: [Vec<(Entity, Vec3)>; 3] = if nearest.looked {
        let of = |wanted: fn(&Mind) -> bool| -> Vec<(Entity, Vec3)> {
            creatures
                .iter()
                .filter(|(_, _, _, mind, _)| wanted(mind))
                .map(|(entity, transform, ..)| (entity, transform.translation))
                .collect()
        };
        [
            of(|mind| mind.class == minds::ANIMAL_CLASS && mind.is_animal()),
            of(|mind| mind.class == 3),
            of(|mind| mind.trader),
        ]
    } else {
        [Vec::new(), Vec::new(), Vec::new()]
    };
    // The creatures that others follow as their partners.
    let followed: std::collections::HashMap<Entity, Partner> = creatures
        .iter()
        .filter_map(|(_, _, _, mind, _)| mind.partner)
        .filter_map(|partner| {
            let (_, transform, _, mind, walk) = creatures.get(partner).ok()?;
            let kept = (ran.contains(partner), once.contains(partner));
            Some((
                partner,
                Partner::creature(transform.translation, mind, walk, kept),
            ))
        })
        .collect();
    // The hero's hostiles, which put the townsfolk near them in danger: those its last look
    // took (`0xAD3CE0`, `crowd::look`).
    let hostiles: Vec<Vec3> = nearest
        .hostiles
        .iter()
        .filter_map(|&hostile| creatures.get(hostile).ok())
        .map(|(_, transform, ..)| transform.translation)
        .collect();
    // The doors at their logical positions, with their points, and those barred, at the hero's
    // looks.
    let barred: Vec<Entity> = if nearest.looked {
        doors
            .iter()
            .filter(|(_, _, door)| npcs.as_ref().is_some_and(|npcs| npcs.locked(door)))
            .map(|(entity, ..)| entity)
            .collect()
    } else {
        Vec::new()
    };
    let barred = |door: Entity| barred.contains(&door);
    let door_states = &doors;
    let doors: Vec<(Entity, Vec3, Option<DoorPoints>)> = if nearest.looked {
        doors
            .iter()
            .map(|(entity, object, door)| {
                let points = npcs
                    .as_ref()
                    .and_then(|npcs| door_points(door, npcs.door_cell(door), &heights));
                (entity, object.at, points)
            })
            .collect()
    } else {
        Vec::new()
    };
    // The doors to open and to close this tick.
    let mut swings: Vec<(Entity, bool)> = Vec::new();
    // At dusk and by night the townsfolk take the evening's way (`0x41BB50`, `0x41BAB0`).
    let evening = matches!(clock.phase(), Phase::Dusk | Phase::Night);
    // By night, not at dusk, the guards and the townsfolk take torches (`0x41BAB0`).
    let night = clock.phase() == Phase::Night;
    let mut walks = Vec::new();
    let mut turns: Vec<(Entity, Vec3)> = Vec::new();
    // The last child shooed this tick, which the hero faces (#3150).
    let mut shooed: Option<Vec3> = None;
    let mut stops: Vec<Entity> = Vec::new();
    // The doings written on others than the one deciding: a meeting's partner's (`0x4FC650`).
    let mut doings: Vec<(Entity, u16)> = Vec::new();
    let mut torches: Vec<(Entity, minds::Torch)> = Vec::new();
    for (entity, transform, way, mut mind, walk) in &mut creatures {
        // A follower keeps by its master instead (`followers`), and one whose script's queue runs
        // by its queue (`0x544890` at `0x545B1B`, #1220).
        if followers.contains(entity) || queued.contains(entity) {
            continue;
        }
        let here = transform.translation;
        let left = || arms.get(entity).ok().and_then(crate::npcs::Arms::left);
        // On the ground outside a dungeon a flyer takes off (`+0x24` 0, `0x63D180`, #2250).
        let in_the_open = way.level.is_none()
            && !dungeons
                .as_deref()
                .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
        // Its first test (`0x4EF97D`).
        if mind.guards_far((here - hero).xz().length(), &mut minds.rng) {
            continue;
        }
        // A guard awake within 1,500 of the hero takes a torch into its empty left hand by night
        // and puts it away by day (`0x4EFA50`), before it looks for a foe.
        if mind.active
            && mind.is_guard()
            && (here - hero).xz().length() <= BEHAVES_WITHIN
            && let Some(torch) = mind.guard_torch(odd(mind.home), night, left())
        {
            torches.push((entity, torch));
        }
        // A guard awake, walking or standing, attacks the nearest creature of the 3 × 3 sectors
        // about it that it is hostile to, within 500 (`0x4EF150`, `0x4EEE40`, the event `0x100`).
        if mind.active
            && mind.is_guard()
            && (here - hero).xz().length() <= BEHAVES_WITHIN
            && let Some(foe) = nearest_foe(entity, here, &mind, &others)
            && mind.guards(spot(here), spot(foe.at))
        {
            let d = (foe.at - here).xz().length();
            debug!(
                "ai: {entity} {:?} {}, a {} of the side {}, from {d:.0}",
                Why::Attacks,
                foe.entity,
                foe.creature,
                foe.side
            );
            mind.foe = (foe.entity != the_hero).then_some(foe.entity);
            mind.activity = activity::FIGHTS;
            // The event `0x100` it sends itself stops nothing: a stroll walks on until its
            // melee decides (#4300).
            mind.enters(Entry::Own, true);
            continue;
        }
        // Its doing at every run of its behaviour: a guard's post, one that stands its own
        // (`0x4EFB03`, `0x4F46C9`).
        if mind.active && mind.is_guard() {
            mind.activity = activity::GUARDS;
        } else if mind.stands_by_flags() {
            mind.activity = activity::STANDS;
        }
        if let Some(walk) = walk {
            // A guard decides as it walks too, the others only standing (`0x4EE030`, #608): on a
            // stroll it turns back to its post from farther than 90.
            let walking = (false, Some(spot(walk.target())), in_the_open);
            if mind.active
                && mind.is_guard()
                && !walk.comes_on()
                && let Some((target, why)) = mind.behaves(spot(here), None, walking, &mut minds.rng)
            {
                let target = point(target, here.y);
                debug!(
                    "ai: {entity} {why:?} on its way from {:.0},{:.0} to {:.0},{:.0}",
                    here.x, here.z, target.x, target.z
                );
                walks.push((entity, Walk::to(target, way.level, mind.speed)));
                // A hostile guard's walk takes it back to the AI's state 0 (#3073).
                if mind.on_guard() {
                    mind.active = false;
                }
            }
            continue;
        }
        // Through its door, in or out, it closes it behind it (the sub-states 2 and 3).
        if let Some(door) = mind.door.take() {
            if door_states.get(door).is_ok_and(|(_, object, state)| {
                !state.open && (object.at - here).xz().length() <= OPENS_WITHIN
            }) {
                mind.refused_door = Some(door);
            } else {
                mind.refused_door = None;
                swings.push((door, false));
            }
        }
        // At its door's outer point it opens the door and walks through to its inner point onto
        // the building's floor (the sub-states 9 and 7); one that stopped farther than
        // [`OPENS_WITHIN`] from the door gives up, to decide again (docs/decisions/ai.md,
        // "Townsfolk's traders, doors and danger").
        if let Some((door, at, inner)) = mind.entering.take()
            && (at - here).xz().length() <= OPENS_WITHIN
        {
            debug!(
                "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                Why::GoesIn,
                here.x,
                here.z,
                inner.x,
                inner.z
            );
            mind.door = Some(door);
            swings.push((door, true));
            // Before the Daemon it runs through.
            let runs = daemon_near(daemon.0, spot(here), spot(hero));
            walks.push((entity, townsfolk_walk(inner, way.level, &mind, runs)));
            continue;
        }
        // At the trader it walked to, it talks once (the sub-states 12 and 13), and stays, where
        // the original's goes into a house (docs/decisions/ai.md, "Townsfolk's traders, doors and
        // danger").
        if mind.visiting.take().is_some() {
            commands.entity(entity).insert(Talks);
            continue;
        }
        // A creature with a partner follows it, before its own behaviour, while the hero is
        // within 1,500 of it; a child forgets it where the hero stands off a settlement's ground
        // (`0x4EF191`–`0x4EF29D`), the hero's followers skipped above.
        if let Some(partner) = mind.partner {
            mind.activity = activity::FOLLOWS;
            if mind.keeps_to_settlements() && !in_settlement {
                mind.partner = None;
                continue;
            }
            if (here - hero).xz().length() > BEHAVES_WITHIN {
                mind.active = false;
                continue;
            }
            // Not followed (#5664): a partner in the action 3 or 5 or the AI's state 11 or 6 with
            // `+0x158` set fights too (`0x4EF373`–`0x4EF455`).
            let found = if partner == the_hero {
                Some(Partner::hero(hero, hero_runs, hero_attacks))
            } else {
                followed.get(&partner).copied()
            };
            // Not followed (#5665): the original finds its partner by its id's slot alone
            // (`0x5FE000`), a dead one as its body, and stands where the slot holds no creature.
            let Some(found) = found else {
                mind.partner = None;
                continue;
            };
            let at = found.at;
            // Not followed (#5659): it follows while it plays a clip once (`0x4EF4BD`).
            let nearest_hostile = (!nearest.hostiles.is_empty()).then_some(nearest.distance);
            let danger = minds::in_danger(nearest_hostile, found.fights);
            let why = follow(spot(here), spot(at), (found.player, danger));
            debug!(
                "ai: {entity} {why:?} from {:.0},{:.0} about {partner} at {:.0},{:.0}",
                here.x, here.z, at.x, at.z
            );
            let gait = |to: Vec3, runs: bool| {
                if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                }
            };
            // Not followed (#5661): its walk takes its partner's floor (`0x4EF6E4`–`0x4EF724`),
            // and its step-off the ground or a floor up to its own at random
            // (`0x4EF63C`–`0x4EF681`).
            match why {
                // In danger, its partner farther than 500, it stands (`0x4F363D`).
                // Not followed (#5657): within 500 it is ordered off first (`0x539F60`).
                Why::Stands => {}
                Why::Follows => {
                    // Not followed (#5659): its walk's each search takes its partner's gait again
                    // (`0x4F6073`–`0x4F61D9`).
                    // Not followed (#5660): its moving action re-aims it at its partner farther
                    // than 270 and stops it within 200 (`0x4F4C57`–`0x4F4F60`).
                    walks.push((entity, gait(at, found.run_after())));
                    if minds::forgets_on_its_way((at - here).xz().length()) {
                        mind.last = Some(partner);
                        mind.partner = None;
                    }
                }
                // To no point that it reaches it stands, its partner kept (`0x4F00B4`).
                Why::StepsOff => {
                    let reached = |to: Spot| reaches(here, way.level, to, &heights);
                    if let Some(target) = steps_off(spot(at), &mut minds.rng, reached) {
                        walks.push((entity, gait(point(target, at.y), found.runs)));
                    }
                }
                // Not followed (#5662): within 150 it steps off first, and stands with no point
                // reached (`0x4F00B4`).
                Why::Meets => {
                    let npc = clips.get(entity).ok();
                    let meeting = (&mut turns, &mut doings, &mut stops);
                    let mind = (&mut *mind, npc.is_some());
                    let met = (partner, &found);
                    match meets((entity, here), met, mind, &mut minds.rng, meeting) {
                        Talk::Slaps => {
                            if let Some(npc) = npc {
                                debug!("ai: {entity} slaps {partner}");
                                let slot = npc.fidget_slot(minds::Fidget::Attack);
                                commands
                                    .entity(entity)
                                    .insert(crate::npcs::ScriptClip::fidget(slot));
                            }
                        }
                        Talk::Talks => {
                            commands.entity(entity).insert(Talks);
                        }
                        Talk::Silent => {}
                    }
                }
                // Beyond 900 it forgets its partner, its last kept (`0x4EF6AF`–`0x4EF6DF`).
                Why::GoesBack => mind.partner = None,
                _ => {
                    mind.last = Some(partner);
                    mind.partner = None;
                }
            }
            continue;
        }
        let crowded = crowd.crowded(paths::cell_of(here.x, here.z), way.level, entity);
        let folk = mind.is_townsperson();
        // A townsperson of a dialogue keeps still before every test of its branch: it goes not
        // dormant by its distance, nor into a house at dusk (`0x4F0A6A`–`0x4F0A81`; docs/re/ai.md,
        // "Range, dialogue and the far ones").
        let keeps_still = folk && mind.dialogue;
        if mind.active
            && !mind.is_guard()
            && !keeps_still
            && (here - hero).xz().length() > mind.range(zoom)
        {
            mind.active = false;
            // At dusk and by night one on the ground goes dormant in a house: by the nearest door
            // within [`DOOR_WITHIN`] of it, put there at once (`0x4F0ADC`, `0x4EEFCB`).
            if folk && evening && way.level.is_none() {
                let door = nearest_door(here, &doors, barred)
                    .map(|(_, at, _)| at)
                    .filter(|&at| (at - here).xz().length() <= DOOR_WITHIN);
                if let Some((at, level)) =
                    door.and_then(|door| indoors(door, &heights, &mut minds.rng))
                {
                    debug!(
                        "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                        Why::PutIn,
                        here.x,
                        here.z,
                        at.x,
                        at.z
                    );
                    commands
                        .entity(entity)
                        .insert((PutAt { at, level }, crate::npcs::JustPlaced));
                }
            }
        }
        // A townsperson awake in danger runs from its threat, at every tick it stands
        // (docs/decisions/ai.md, "Townsfolk's traders, doors and danger").
        if mind.active
            && folk
            && !mind.dialogue
            && let Some(target) = danger(here, &hostiles, &mut minds.rng)
        {
            // Away from a danger (`0x4F1875`).
            mind.activity = activity::WALKS + 1;
            debug!(
                "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                Why::Flees,
                here.x,
                here.z,
                target.x,
                target.z
            );
            walks.push((entity, Walk::run(target, way.level, mind.run)));
            continue;
        }
        // A townsperson awake decides at a look of the hero's, unless its dialogue holds it.
        if mind.active && folk && nearest.looked && !mind.dialogue {
            let (x, y) = sector(here);
            // The nearest door (`0x4EE300`), which the day's way leaves by and the roll's stop
            // measures from, and the one the evening's way and the going in take, within
            // [`DOOR_WITHIN`] (`0x4F1068`, `0x4F39BF`).
            // Only the entrance search skips a failed door. An opened door is usable again.
            let refused = mind.refused_door.take().filter(|&id| {
                door_states.get(id).is_ok_and(|(_, object, state)| {
                    !state.open && (object.at - here).xz().length() <= OPENS_WITHIN
                })
            });
            let entrance = nearest_door(here, &doors, |id| Some(id) == refused || barred(id));
            let nearest_door = if refused.is_some() {
                nearest_door(here, &doors, barred)
            } else {
                entrance
            };
            let door_within =
                entrance.filter(|&(_, at, _)| (at - here).xz().length() <= DOOR_WITHIN);
            let door = door_within.map(|(_, at, _)| at);
            // Going through it, it opens its door (`0x4FC8D0`).
            let through =
                |mind: &mut Mind,
                 swings: &mut Vec<(Entity, bool)>,
                 by: Option<(Entity, Vec3, Option<DoorPoints>)>| {
                    if let Some((door, ..)) = by {
                        mind.door = Some(door);
                        swings.push((door, true));
                    }
                };
            // Going in, it walks to the door's outer point from afar, and within 350 opens it and
            // walks through to its inner point (#431); without the points, through the
            // building's entrance to a cell inside.
            let goes_in = |mind: &mut Mind,
                           swings: &mut Vec<(Entity, bool)>,
                           rng: &mut Rng|
             -> Option<Vec3> {
                match door_within.and_then(|door| entering(door, here, &heights)) {
                    Some(Entering::ToDoor(outer, then)) => {
                        mind.entering = Some(then);
                        Some(outer)
                    }
                    Some(Entering::Through(door, inner)) => {
                        mind.door = Some(door);
                        swings.push((door, true));
                        Some(inner)
                    }
                    None => {
                        let (inside, _) = door.and_then(|door| indoors(door, &heights, rng))?;
                        through(mind, swings, door_within);
                        Some(inside)
                    }
                }
            };
            // At dusk and by night, or with the Daemon near, on a free cell, it takes the
            // evening's way (`0x4F0F5E`): indoors it walks among the building's cells; outdoors
            // it goes into the house of the nearest door, by stages from afar, and without a
            // door it wanders.
            let before_daemon = daemon_near(daemon.0, spot(here), spot(hero));
            // Not followed (#5550): before the Daemon a townsperson is in danger only while the
            // hero has solved fewer than 25 quests (`+0x2CF`); else its line is yellow or green by
            // its rolls and it walks to within 50 to 150 of her.
            // Before the Daemon, in one case of three, it shows its fear over itself
            // (`0x4F0DAC`, red while the hero has solved fewer than 25 quests).
            if before_daemon
                && !crowded
                && let Some(line) = daemon_fear(&mut minds.rng)
            {
                commands.entity(entity).insert(Says::new(line, FEAR_RED));
            }
            if (evening || before_daemon) && !crowded {
                let inside = way.level.is_some();
                // Outdoors by night it takes a torch; indoors it puts away what it holds in its
                // left hand (`0x4F0FA8`, `0x4F1898`).
                if let Some(torch) = mind.townsperson_torch(!inside, (!inside, night), left()) {
                    torches.push((entity, torch));
                }
                // Its doing: the evening's way taken, then its stage's, one more before the
                // Daemon (`0x4F0F72`, `0x4F1037`, `0x4F1AAB`, `0x4F2FEB`).
                let danger = u16::from(before_daemon);
                mind.activity = activity::SLEEPS + danger;
                let stage = match evening_way(spot(here), inside, door.map(spot), &mut minds.rng) {
                    Evening::Indoors => {
                        mind.activity = activity::NERVOUS;
                        indoors(here, &heights, &mut minds.rng).map(|(to, _)| (to, Why::Wanders))
                    }
                    Evening::Toward(to) => {
                        mind.activity = activity::TO_DOOR + danger;
                        Some((point(to, here.y), Why::GoesIn))
                    }
                    Evening::GoesIn => {
                        mind.activity = activity::TO_DOOR + danger;
                        goes_in(&mut mind, &mut swings, &mut minds.rng).map(|to| (to, Why::GoesIn))
                    }
                    Evening::Wanders(to) => {
                        mind.activity = activity::WALKS + danger;
                        Some((point(to, here.y), Why::Wanders))
                    }
                };
                if let Some((target, why)) = stage {
                    debug!(
                        "ai: {entity} {why:?} from {:.0},{:.0} to {:.0},{:.0}",
                        here.x, here.z, target.x, target.z
                    );
                    // Outdoors, before the Daemon, it runs (`0x4F138D`, `0x4F17B7`).
                    let runs = before_daemon && !inside;
                    walks.push((entity, townsfolk_walk(target, way.level, &mind, runs)));
                }
                continue;
            }
            // On the day's way it puts away what its left hand holds, but outdoors by night
            // (`0x4F1ACF`).
            if let Some(torch) = mind.townsperson_torch(false, (way.level.is_none(), night), left())
            {
                torches.push((entity, torch));
            }
            // Indoors on a free cell, it leaves by day (`0x4F1AB9`).
            if way.level.is_some()
                && !crowded
                && let Some(target) =
                    nearest_door.and_then(|(_, door, _)| outdoors(door, &heights, &mut minds.rng))
            {
                debug!(
                    "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                    Why::GoesOut,
                    here.x,
                    here.z,
                    target.x,
                    target.z
                );
                through(&mut mind, &mut swings, nearest_door);
                mind.activity = activity::GOES_OUT;
                walks.push((entity, Walk::to(target, way.level, mind.speed)));
                continue;
            }
            let nearest = |of: &[(Entity, Vec3)]| {
                of.iter()
                    .filter(|&&(other, at)| {
                        let (ax, ay) = sector(at);
                        other != entity
                            && Some(other) != mind.last
                            && (ax - x).abs() <= 1.0
                            && (ay - y).abs() <= 1.0
                    })
                    .min_by(|a, b| {
                        let da = (a.1 - here).length_squared();
                        da.total_cmp(&(b.1 - here).length_squared())
                    })
                    .copied()
            };
            let (human, animal) = (nearest(&humans), nearest(&animals));
            let near_traders = traders
                .iter()
                .filter(|&&(other, at)| {
                    let (ax, ay) = sector(at);
                    other != entity && (ax - x).abs() <= 1.0 && (ay - y).abs() <= 1.0
                })
                .map(|&trader| (trader, spot(trader.1)))
                .collect();
            let trader = trader_for(spot(here), near_traders);
            match townsperson(&mind, human, animal, trader, &mut minds.rng) {
                Decision::Visits((animal, target)) => {
                    mind.last = Some(animal);
                    mind.activity = activity::ANIMAL;
                    debug!(
                        "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                        Why::Visits,
                        here.x,
                        here.z,
                        target.x,
                        target.z
                    );
                    walks.push((entity, Walk::to(target, way.level, mind.speed)));
                    continue;
                }
                Decision::GoesHome => {
                    mind.activity = activity::GOES_HOME;
                    let target = point(mind.home, here.y);
                    debug!(
                        "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                        Why::GoesHome,
                        here.x,
                        here.z,
                        target.x,
                        target.z
                    );
                    walks.push((entity, Walk::to(target, way.level, mind.speed)));
                    continue;
                }
                Decision::Partner((partner, _), home) => {
                    debug!("ai: {entity} {:?} {partner}", Why::TakesPartner);
                    mind.partner = Some(partner);
                    mind.activity = if home {
                        activity::GOES_HOME
                    } else {
                        activity::ROMANCE
                    };
                    if home {
                        let home = point(mind.home, here.y);
                        walks.push((entity, Walk::to(home, way.level, mind.speed)));
                    }
                    continue;
                }
                Decision::Trade((trader, at)) => {
                    debug!(
                        "ai: {entity} {:?} from {:.0},{:.0} at {trader} at {:.0},{:.0}",
                        Why::Trades,
                        here.x,
                        here.z,
                        at.x,
                        at.z
                    );
                    mind.last = Some(trader);
                    mind.visiting = Some(trader);
                    mind.activity = activity::TRADER;
                    let walk = Walk::to(at, way.level, mind.speed).within(AT_THE_TRADER);
                    walks.push((entity, walk));
                    continue;
                }
                Decision::Child => {
                    // A child flees before a hero of the type 7, the Vampiress by night, as
                    // before the Daemon's 9 (`0x4F2AD7`, #2897).
                    let feared =
                        daemon.0 || forms.as_deref().is_some_and(crate::forms::Forms::by_night);
                    let does = child(
                        &mind,
                        spot(here),
                        (spot(hero), feared, shoos),
                        in_settlement,
                        &mut minds.rng,
                    );
                    debug!("ai: {entity} {:?} {does:?}", Why::Plays);
                    match does {
                        Child::Plays(to) => {
                            mind.activity = activity::WALKS;
                            let to = point(to, here.y);
                            walks.push((entity, Walk::run(to, way.level, mind.run)));
                            playing.push((entity, here));
                        }
                        Child::FollowsHero => mind.partner = Some(the_hero),
                        Child::LooksUp => turns.push((entity, hero)),
                        Child::Speaks(line) => {
                            turns.push((entity, hero));
                            commands.entity(entity).insert(Says::new(line, CHILD_GREEN));
                        }
                        Child::RunsUp(to) | Child::Flees(to) => {
                            let to = point(to, here.y);
                            walks.push((entity, Walk::run(to, way.level, mind.run)));
                        }
                        Child::Shooed(to) => {
                            mind.activity = activity::WALKS;
                            shooed = Some(here);
                            let to = point(to, here.y);
                            walks.push((entity, Walk::run(to, way.level, mind.run)));
                        }
                        Child::Stays => {}
                    }
                    continue;
                }
                Decision::House => {
                    mind.activity = activity::GOES_IN;
                    if let Some(target) = goes_in(&mut mind, &mut swings, &mut minds.rng) {
                        debug!(
                            "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                            Why::GoesIn,
                            here.x,
                            here.z,
                            target.x,
                            target.z
                        );
                        walks.push((entity, Walk::to(target, way.level, mind.speed)));
                        continue;
                    }
                }
                Decision::Juggle => {
                    let (instrument, on) = mind.juggles(&mut minds.rng);
                    debug!("ai: {entity} {:?} {instrument} on {on}", Why::Juggles);
                    commands.entity(entity).insert(Plays { instrument, on });
                    continue;
                }
                Decision::Stop => {
                    mind.activity = activity::NONE;
                    // Standing by a door's point, it walks off within 250 of itself as a trader's
                    // visit's sub-state 12, to talk once where it stands again (`0x4F332F`,
                    // docs/re/ai.md, "The roll", #3424).
                    if by_door_point(nearest_door, here) {
                        mind.activity = activity::WALKS_OFF;
                        mind.visiting = Some(entity);
                        let target = point(minds::walks_off(spot(here), &mut minds.rng), here.y);
                        debug!(
                            "ai: {entity} walks off a door's point from {:.0},{:.0} to {:.0},{:.0}",
                            here.x, here.z, target.x, target.z
                        );
                        walks.push((entity, Walk::to(target, way.level, mind.speed)));
                        continue;
                    }
                }
            }
        }
        // Held (`+0x200` bit `0x40000`, `Mind::held`), it neither parts, its standing action
        // returning at once (`0x5448CA`), nor takes a behaviour's decision, every hold but the
        // bare-handed `Attacke`'s stopping it into the idle state, which does nothing while it is
        // held (`0x542B4B`; docs/re/ai.md, "A held creature").
        if mind.held() {
            continue;
        }
        if !mind.active || folk {
            // Not followed (#5552): a creature of a behaviour that stands crowded wakes
            // (`0x54647A`), and so an animal strolls at once.
            let on_ground = way.level.is_none();
            if let Some(target) = mind.parts(spot(here), (crowded, on_ground), &mut minds.rng) {
                let target = point(target, here.y);
                debug!(
                    "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                    Why::Parts,
                    here.x,
                    here.z,
                    target.x,
                    target.z
                );
                // The standing action's (`0x544890`), with the AI's state 0; a flyer's flown
                // (`flight::take_wing`).
                walks.push((entity, Walk::to(target, way.level, mind.speed).idle()));
            }
            continue;
        }
        // The nearest it fears in its own sector, each within its distance; it flees whatever
        // the hero wears, the effect 855's and set 41's terror being a swooping flyer's (#3596).
        let fear = mind.nearest_feared(
            spot(here),
            feared
                .iter()
                .filter(|&&(other, at, ..)| other != entity && sector(at) == sector(here))
                .map(|&(_, at, animal, flags, attacks)| minds::Fearsome {
                    at: spot(at),
                    animal,
                    flags,
                    attacks,
                }),
        );
        let Some((target, why)) = mind.behaves(
            spot(here),
            fear,
            (crowded, None, in_the_open),
            &mut minds.rng,
        ) else {
            continue;
        };
        let target = point(target, here.y);
        debug!(
            "ai: {entity} {why:?} from {:.0},{:.0} to {:.0},{:.0}",
            here.x, here.z, target.x, target.z
        );
        walks.push((
            entity,
            match mind.gait(why, in_the_open) {
                minds::Gait::Flies => Walk::fly(target, way.level, mind.fly),
                minds::Gait::Runs => Walk::run(target, way.level, mind.run),
                minds::Gait::Walks => Walk::to(target, way.level, mind.speed),
            },
        ));
        // A hostile guard's walk back to its post or its stroll takes it back to the AI's state 0
        // (#3073).
        if mind.on_guard() {
            mind.active = false;
        }
    }
    let sent: std::collections::HashSet<Entity> = walks.iter().map(|&(entity, _)| entity).collect();
    for (entity, walk) in walks {
        commands.entity(entity).insert(walk);
    }
    // A partner stopped at a meeting stands in the AI's state 0, its behaviour ended
    // (`0x54E6D0`).
    for entity in stops {
        commands.entity(entity).remove::<Walk>();
        if let Ok((.., mut mind, _)) = creatures.get_mut(entity) {
            mind.active = false;
        }
    }
    // When two walkers meet, let the one entering finish before closing.
    let entering: std::collections::HashSet<_> = swings.iter()
        .filter_map(|&(door, open)| open.then_some(door)).collect();
    for (door, open) in swings {
        if open || !entering.contains(&door) {
            commands.entity(door).insert(Swing::to(open));
        }
    }
    // Its torch taken or put away as it rearms (`npcs::Rearms`), unless it rearms already.
    for (entity, torch) in torches {
        debug!("ai: {entity} {torch:?} a torch");
        commands.entity(entity).insert_if_new(Rearms::torch(torch));
    }
    // The other idle children within 600 of one at play, without a dialogue, run after it
    // (`0x4EE820`); not one sent off this tick (`sent`).
    for (leader, at) in playing {
        let (lx, ly) = sector(at);
        for (entity, transform, _, mut mind, walk) in &mut creatures {
            let (x, y) = sector(transform.translation);
            if entity != leader
                && walk.is_none()
                && !sent.contains(&entity)
                && mind.is_child()
                && mind.partner.is_none()
                && !mind.dialogue
                && (x - lx).abs() <= 1.0
                && (y - ly).abs() <= 1.0
                && (transform.translation - at).xz().length() <= PLAYMATES
            {
                debug!("ai: {entity} {:?} {leader}", Why::Gathers);
                mind.partner = Some(leader);
            }
        }
    }
    for (entity, doing) in doings {
        if let Ok((_, _, _, mut mind, ..)) = creatures.get_mut(entity) {
            mind.activity = doing;
        }
    }
    for (entity, at) in turns {
        if let Ok((_, mut transform, ..)) = creatures.get_mut(entity) {
            transform.rotation = crate::hero::facing(at - transform.translation);
        }
    }
    if let Some(toward) = shooed {
        commands.entity(the_hero).insert(Shoos {
            toward,
            left: SHOO_HOLDS,
        });
    }
}
