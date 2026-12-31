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

/// A hero in the AI's state 1 (going to a target) or 10 (talking), during which no creature parts
/// (`0x5454E5`–`0x545B2A`; docs/re/ai.md, "The peaceful creatures' behaviours").
type HeroPartingBusy = Or<(
    With<crate::talk::Talking>,
    With<crate::pickup::Picks>,
    With<crate::pickup::Picking>,
    With<crate::containers::Opens>,
    With<crate::doors::Opens>,
    With<crate::stashes::Searches>,
)>;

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
    (heights, dungeons, owned): (
        Res<Heights>,
        Option<Res<crate::daynight::Dungeons>>,
        Option<Res<crate::riding::Owned>>,
    ),
    (hero, hero_busy_query, keys): (
        Query<(
            Entity,
            &Transform,
            &Body,
            Option<&crate::attack::Attack>,
            Has<crate::attack::Striking>,
            Option<&crate::making::Making>,
            Option<&crate::making::Playing>,
            Option<&crate::riding::Seat>,
        )>,
        Query<(), (With<Body>, HeroPartingBusy)>,
        crate::controls::Keys,
    ),
    cameras: Query<&Projection, crate::iso::Eye>,
    doors: Query<(Entity, &Object, &Door), Without<Mind>>,
    mut door_cache: Local<(u64, std::collections::HashMap<Entity, Option<DoorPoints>>)>,
    npcs: Option<Res<Npcs>>,
    clock: Res<Clock>,
    (daemon, quests): (Res<Daemon>, Option<Res<crate::rewards::QuestCounts>>),
    mut creatures: Query<
        (
            Entity,
            &mut Transform,
            &InTheWay,
            &mut Mind,
            Option<&Walk>,
            Has<Strikes>,
        ),
        (
            Without<Body>,
            Without<crate::npcs::Dies>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    forms: Option<Res<crate::forms::Forms>>,
    (
        followers,
        queued,
        script_clips,
        arms,
        clips,
        (ran, once),
        (ridden, casting, makes),
        partner_info,
    ): (
        Query<(), With<crate::followers::Follower>>,
        Query<(), With<crate::npcs::ScriptQueue>>,
        Query<&crate::npcs::ScriptClip>,
        Query<&crate::npcs::Arms>,
        Query<&crate::npcs::Npc>,
        (
            Query<(), With<Ran>>,
            Query<(), Or<(With<crate::npcs::ScriptClip>, With<Talks>)>>,
        ),
        (
            Query<(), With<crate::riding::Ridden>>,
            Query<(), With<crate::creature_casts::Casting>>,
            Query<&crate::creature_arts::Makes>,
        ),
        PartnerInfo,
    ),
) {
    let Some((the_hero, hero, body, attack, hero_striking, hero_making, hero_playing, hero_seat)) =
        hero.iter().next()
    else {
        return;
    };
    let hero_parting_busy = matches!(hero_seat, Some(crate::riding::Seat::Approaching { .. }))
        || !hero_busy_query.is_empty();
    // The hero's own horse, linked to the hero (`+0x570`).
    let owned = owned.and_then(|owned| owned.0);
    // The hero's count of its quests' rewards, by which the Daemon's onlookers fear her or not.
    let quests = quests.map_or(0, |counts| counts.0.quests);
    // The hero shoos the children standing with Shift held, the walk's key (`0x4F2AD7`, #1364).
    let shoos = body.moving().is_none() && keys.pressed(crate::controls::Action::Walk);
    // The hero attacks in the AI's states 4 or 8 (`Attack::target`), action 3 or 5 (`Striking`),
    // or AI states 6 or 11 (`Making`, `Playing`; `0x4EF373`–`0x4EF455`, `0x4EB890`).
    let hero_attacks = attack.is_some_and(|attack| attack.target().is_some())
        || hero_striking
        || hero_making.is_some()
        || hero_playing.is_some();
    // The hero's gait kept standing (`+0x1F8`, `Body::gait`), 0 before its first step, which walks
    // (`0x4EF687`–`0x4EF697`, `0x4EF6FD`–`0x4EF715`; docs/re/ai.md, "Partners", "The gait").
    let hero_runs = body.gait() == Some(crate::hero::Gait::Run);
    let hero_level = body.level();
    let hero = hero.translation;
    // Every creature as a guard sees it, for the nearest hostile to it, the hero among them
    // (`0x4EEE40`): the hero of its side 1 and a type of no exception's.
    let others: Vec<Other> = creatures
        .iter()
        .map(|(entity, transform, _, mind, ..)| Other::of(entity, transform.translation, mind))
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
    let in_settlement = super::settled(&heights, (hero.x, hero.z));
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
        .map(|(entity, transform, _, mind, ..)| {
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
    let [animals, humans, traders]: [Vec<(Entity, Vec3, Level)>; 3] = if nearest.looked {
        let of = |wanted: fn(&Mind) -> bool| -> Vec<(Entity, Vec3, Level)> {
            creatures
                .iter()
                .filter(|(_, _, _, mind, ..)| wanted(mind))
                .map(|(entity, transform, way, ..)| (entity, transform.translation, way.level))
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
        .filter_map(|(_, _, _, mind, ..)| mind.partner)
        .filter_map(|partner| {
            let (_, transform, way, mind, walk, _) = creatures.get(partner).ok()?;
            let kept = (ran.contains(partner), once.contains(partner));
            Some((
                partner,
                partner_info.creature(
                    partner,
                    (transform.translation, way.level),
                    (mind, walk),
                    kept,
                    npcs.as_deref(),
                ),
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
    let is_open = |door: Entity| doors.get(door).is_ok_and(|(_, _, door)| door.open);
    let seen_doors: Vec<(Entity, Vec3, Option<DoorPoints>)> = if nearest.looked {
        if door_cache.0 != heights.generation() {
            door_cache.0 = heights.generation();
            door_cache.1.clear();
        }
        doors
            .iter()
            .map(|(entity, object, door)| {
                let points = npcs.as_ref().and_then(|npcs| {
                    *door_cache
                        .1
                        .entry(entity)
                        .or_insert_with(|| door_points(door, npcs.door_cell(door), &heights))
                });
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
    let mut cuts: Vec<Entity> = Vec::new();
    // The doings written on others than the one deciding: a meeting's partner's (`0x4FC650`).
    let mut doings: Vec<(Entity, u16)> = Vec::new();
    let mut torches: Vec<(Entity, minds::Torch)> = Vec::new();
    for (entity, transform, way, mut mind, walk, striking) in &mut creatures {
        // A follower keeps by its master instead (`followers`), one whose script's queue runs by
        // its queue (`0x544890` at `0x545B1B`, #1220), and one playing a non-standing clip
        // (`!is_standing`) stands out of the standing action 0.
        if mind.still
            || followers.contains(entity)
            || queued.contains(entity)
            || script_clips
                .get(entity)
                .is_ok_and(|clip| !clip.is_standing())
        {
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
            // A guard decides as it walks too, once the AI's state 2 comes back (`0x4EE030`,
            // `0x544401`–`0x54440F`, #608): on a stroll it turns back to its post from farther
            // than 90, its walk leaving it in the AI's state 0 (`0x4EFCFA`, `0x4EFC5D`).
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
                // A guard's walk back to its post or its stroll takes it back to the AI's state 0
                // (`0x4EFCFA`, `0x4EFC5D`).
                mind.active = false;
            }
            continue;
        }
        // Through its door, in or out, it closes it behind it and clears `+0x124` (`0x4F348C`,
        // `0x4F35EF`); a door that stayed closed stays in `+0x124` so the next choice leaves it
        // out (`0x4F10B1`, `0x4F3A09`).
        if mind.entering.is_none()
            && let Some(door) = mind.door
            && is_open(door)
        {
            mind.door = None;
            swings.push((door, false));
        }
        // At its door's outer point it opens the door and walks through to its inner point onto
        // the building's floor (the sub-states 9 and 7); one that stopped farther than
        // [`OPENS_WITHIN`] from the door gives up, to decide again (docs/decisions/ai.md,
        // "Townsfolk's traders, doors and danger"). A closed door is tried once (written to
        // `+0x124` and sent `0x21`); still closed, it stays in `+0x124` and the decision runs
        // again without it (`0x4F10B1`, `0x4F3A09`).
        if let Some((door, at, inner)) = mind.entering.take()
            && (at - here).xz().length() <= OPENS_WITHIN
        {
            if is_open(door) {
                debug!(
                    "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                    Why::GoesIn,
                    here.x,
                    here.z,
                    inner.x,
                    inner.z
                );
                mind.door = Some(door);
                // In danger before the Daemon it runs through.
                let runs = daemon_danger(daemon_near(daemon.0, spot(here), spot(hero)), quests);
                let inner_level = heights.level_of(paths::cell_of(inner.x, inner.z));
                walks.push((
                    entity,
                    townsfolk_walk(inner, way.level, &mind, runs).onto(inner_level),
                ));
                continue;
            }
            if mind.door != Some(door) {
                mind.door = Some(door);
                mind.entering = Some((door, at, inner));
                swings.push((door, true));
                continue;
            }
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
            if mind.partner_far((here - hero).xz().length(), &mut minds.rng) {
                continue;
            }
            let found = if partner == the_hero {
                Some(Partner::hero(hero, hero_level, hero_runs, hero_attacks))
            } else {
                followed.get(&partner).copied()
            };
            // Gone, dead or off-timer creature partners are forgotten at once (docs/decisions/ai.md,
            // "A townsperson forgets a gone, dead or off-timer partner").
            let Some(found) = found else {
                mind.partner = None;
                continue;
            };
            let at = found.at;
            let nearest_hostile = (!nearest.hostiles.is_empty()).then_some(nearest.distance);
            let danger = minds::in_danger(nearest_hostile, found.fights);
            let why = if once.contains(entity) {
                follow_clip(spot(here), spot(at), (found.player, danger))
            } else {
                follow(spot(here), spot(at), (found.player, danger))
            };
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
            let mut meet = |mind: &mut Mind, rng: &mut Rng| {
                let npc = clips.get(entity).ok();
                let meeting = (&mut turns, &mut doings, &mut stops);
                let met = (partner, &found);
                match meets((entity, here), met, (mind, npc.is_some()), rng, meeting) {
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
            };
            let order_off = |rng: &mut Rng| {
                let to = point(runs_off(spot(here), spot(at), rng), at.y);
                Walk::run(to, way.level, mind.run).onto(found.level)
            };
            match why {
                // In danger beyond 500, or a creature partner in danger within 500 outside meeting
                // distance (`0x4F363D`; docs/decisions/ai.md, "A follower of a creature partner in
                // danger stands").
                Why::Stands => {}
                // A player partner in danger within 500 ordered off (`0x539F60(0)` at `0x4EF479`),
                // partner kept.
                Why::Flees => {
                    walks.push((entity, order_off(&mut minds.rng)));
                }
                Why::Follows => {
                    walks.push((entity, gait(at, found.run_after()).onto(found.level)));
                    if minds::forgets_on_its_way((at - here).xz().length()) {
                        mind.last = Some(partner);
                        mind.partner = None;
                    }
                }
                // Within 150 it tries its step-off points first (`0x4EF565`–`0x4EF6AD`): with a
                // point found, it rolls a floor `0..=f` of its own (`0x4EF63C`–`0x4EF681`) and
                // either steps off (`<= 80`) or meets (`80 < d < 150`); with none reached it ends
                // its tick (`0x4F00B4`), standing with its partner kept (or fleeing a player
                // partner in danger).
                Why::StepsOff | Why::StepsOffThenMeets => {
                    let reached = |to: Spot| reaches(here, way.level, to, &heights, Some(&crowd));
                    if let Some(target) = steps_off(spot(at), &mut minds.rng, reached) {
                        let floor = heights.floor(way.level);
                        let on = step_off_floor(floor.map_or(0, |(_, f)| f), &mut minds.rng);
                        let onto = match floor {
                            None => way.level,
                            Some(_) if on == 0 => None,
                            Some((building, _)) => {
                                heights.floor_level(building, usize::from(on)).or(way.level)
                            }
                        };
                        if why == Why::StepsOff {
                            let walk = gait(point(target, at.y), found.runs)
                                .onto(onto)
                                .stepping_off();
                            walks.push((entity, walk));
                        } else {
                            meet(&mut mind, &mut minds.rng);
                        }
                    } else if danger && found.player {
                        walks.push((entity, order_off(&mut minds.rng)));
                    }
                }
                Why::Meets => meet(&mut mind, &mut minds.rng),
                // Beyond 900 it forgets its partner, its last kept (`0x4EF6AF`–`0x4EF6DF`).
                Why::GoesBack => mind.partner = None,
                _ => {
                    mind.last = Some(partner);
                    mind.partner = None;
                }
            }
            continue;
        }
        // Standing clips (`ScriptClip::fidget`, `PlayAnim`, parry) still skip the non-partner
        // behaviours below.
        if script_clips.contains(entity) {
            continue;
        }
        // Crowded in its cell, about it where its type is wide, and on the ground's cells too on
        // a building's floor 1; the hero's own horse not by the hero (`0x54FCB0`).
        let crowded = crowd.crowds(
            (
                paths::cell_of(here.x, here.z),
                way.level,
                heights
                    .floor(way.level)
                    .is_some_and(|(_, floor)| floor == 1),
            ),
            (entity, (owned == Some(entity)).then_some(the_hero)),
            opensacred_rules::ways::crowded_about(opensacred_rules::pick::creature_size(
                mind.creature,
            )),
        );
        let folk = mind.is_townsperson();
        // A townsperson of a dialogue keeps still before every test of its branch: it goes not
        // dormant by its distance, nor into a house at dusk (`0x4F0A6A`–`0x4F0A81`; docs/re/ai.md,
        // "Range, dialogue and the far ones").
        if mind.is_far((here - hero).xz().length(), zoom) {
            // At dusk and by night one on the ground goes dormant in a house: by the nearest door
            // within [`DOOR_WITHIN`] of it, put there at once (`0x4F0ADC`, `0x4EEFCB`), and its
            // timer's distance is measured again from there (`0x4F0BA0`).
            let mut from = here;
            if folk && evening && way.level.is_none() {
                let door = nearest_door(here, &seen_doors, barred)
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
                    from = at;
                    commands
                        .entity(entity)
                        .insert((PutAt { at, level }, crate::npcs::JustPlaced));
                }
            }
            mind.dormant_far((from - hero).xz().length(), &mut minds.rng);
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
            // The nearest door (`0x4EE300`), which the day's way leaves by (where `+0x124` names
            // none) and the roll's stop measures from; the evening's way and the going in leave
            // out `+0x124`, a door within 350 that stayed closed (`0x4F1056`, `0x4F39AD`), within
            // [`DOOR_WITHIN`] (`0x4F1068`, `0x4F39BF`).
            let nearest_door_all = nearest_door(here, &seen_doors, barred);
            let chosen_door = nearest_door(here, &seen_doors, |door| {
                barred(door) || mind.door == Some(door)
            });
            let door_within =
                chosen_door.filter(|&(_, at, _)| (at - here).xz().length() <= DOOR_WITHIN);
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
            // Going in, it walks to the door's outer point from afar (clearing `+0x124`,
            // `0x4F16A5`, `0x4F3BEB`), and within 350 writes `+0x124`, opens a closed door first
            // and walks through to its inner point once open (#431); without the points, through
            // the building's entrance to a cell inside.
            let goes_in = |mind: &mut Mind,
                           swings: &mut Vec<(Entity, bool)>,
                           rng: &mut Rng|
             -> Option<(Vec3, Level)> {
                match door_within.and_then(|door| entering(door, here, &heights)) {
                    Some(Entering::ToDoor(outer, then)) => {
                        mind.door = None;
                        mind.entering = Some(then);
                        Some((outer, None))
                    }
                    Some(Entering::Through(door, inner, level)) => {
                        let at = door_within.map_or(here, |(_, at, _)| at);
                        mind.door = Some(door);
                        if is_open(door) {
                            Some((inner, level))
                        } else {
                            mind.entering = Some((door, at, inner));
                            swings.push((door, true));
                            None
                        }
                    }
                    None => {
                        let (door, at, _) = door_within?;
                        let (inside, level) = indoors(at, &heights, rng)?;
                        mind.door = Some(door);
                        if is_open(door) {
                            Some((inside, level))
                        } else {
                            mind.entering = Some((door, at, inside));
                            swings.push((door, true));
                            None
                        }
                    }
                }
            };
            // Before the Daemon, on a free cell, it may show a line over itself, and walk up to
            // her on the Daemon's floor, at a walk, in place of its evening's way (`0x4F0DAC`).
            let before_daemon = daemon_near(daemon.0, spot(here), spot(hero));
            let in_danger = daemon_danger(before_daemon, quests);
            let Onlooks { line, walks_up } = if before_daemon && !crowded {
                onlooks(quests, spot(hero), &mut minds.rng)
            } else {
                Onlooks::default()
            };
            if let Some((line, shade)) = line {
                let shade = match shade {
                    Shade::Red => ONLOOKERS_RED,
                    Shade::Yellow => ONLOOKERS_YELLOW,
                    Shade::Green => ONLOOKERS_GREEN,
                };
                commands.entity(entity).insert(Says::new(line, shade));
            }
            if let Some(to) = walks_up {
                let target = point(to, hero.y);
                debug!(
                    "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                    Why::WalksUp,
                    here.x,
                    here.z,
                    target.x,
                    target.z
                );
                walks.push((
                    entity,
                    townsfolk_walk(target, way.level, &mind, false).onto(body.level()),
                ));
                continue;
            }
            // At dusk and by night, or with the Daemon near, on a free cell, it takes the
            // evening's way (`0x4F0F5E`): outdoors, in danger or by its roll, it goes into the
            // house of the nearest door, by stages from afar, and without a door it wanders; else
            // it takes the way indoors, walking among the cells under a building by its roll.
            if (evening || before_daemon) && !crowded {
                let inside = way.level.is_some();
                let way_taken = evening_way(
                    spot(here),
                    (inside, in_danger),
                    door.map(spot),
                    &mut minds.rng,
                );
                // On its way outdoors by night it takes a torch; on the way indoors it puts away
                // what it holds in its left hand, but outdoors by night (`0x4F0FA8`, `0x4F1898`).
                let outdoors_way = !matches!(way_taken, Evening::Indoors(_));
                if let Some(torch) = mind.townsperson_torch(outdoors_way, (!inside, night), left())
                {
                    torches.push((entity, torch));
                }
                // Its doing: the evening's way taken, then its stage's, one more in danger
                // (`0x4F0F72`, `0x4F1037`, `0x4F1AAB`, `0x4F2FEB`).
                let danger = u16::from(in_danger);
                mind.activity = activity::SLEEPS + danger;
                let stage = match way_taken {
                    Evening::Indoors(walks) => {
                        mind.activity = activity::NERVOUS;
                        walks
                            .then(|| indoors(here, &heights, &mut minds.rng))
                            .flatten()
                            .map(|(to, level)| (to, Some(level), Why::Wanders))
                    }
                    Evening::Toward(to) => {
                        mind.door = None;
                        mind.activity = activity::TO_DOOR + danger;
                        Some((point(to, here.y), Some(None), Why::GoesIn))
                    }
                    Evening::GoesIn => {
                        mind.activity = activity::TO_DOOR + danger;
                        goes_in(&mut mind, &mut swings, &mut minds.rng)
                            .map(|(to, level)| (to, Some(level), Why::GoesIn))
                    }
                    Evening::Wanders(to) => {
                        mind.activity = activity::WALKS + danger;
                        Some((point(to, here.y), None, Why::Wanders))
                    }
                };
                if let Some((target, onto, why)) = stage {
                    debug!(
                        "ai: {entity} {why:?} from {:.0},{:.0} to {:.0},{:.0}",
                        here.x, here.z, target.x, target.z
                    );
                    // On its way outdoors, in danger, it runs (`0x4F138D`, `0x4F17B7`).
                    let runs = in_danger && outdoors_way;
                    let walk = townsfolk_walk(target, way.level, &mind, runs);
                    walks.push((
                        entity,
                        match onto {
                            Some(level) => walk.onto(level),
                            None => walk,
                        },
                    ));
                }
                continue;
            }
            // On the day's way it puts away what its left hand holds, but outdoors by night
            // (`0x4F1ACF`).
            if let Some(torch) = mind.townsperson_torch(false, (way.level.is_none(), night), left())
            {
                torches.push((entity, torch));
            }
            // Indoors on a free cell, by its roll, it leaves by day (`0x4F1AB9`), through `+0x124`
            // where it names a door (`0x4F1E2C`), else the nearest (`0x4F1E12`).
            let leave_door = mind
                .door
                .and_then(|door| seen_doors.iter().copied().find(|&(e, ..)| e == door))
                .or(nearest_door_all);
            if way.level.is_some()
                && !crowded
                && leaves_by_day(&mut minds.rng)
                && let Some(target) =
                    leave_door.and_then(|(_, door, _)| outdoors(door, &heights, &mut minds.rng))
            {
                debug!(
                    "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                    Why::GoesOut,
                    here.x,
                    here.z,
                    target.x,
                    target.z
                );
                through(&mut mind, &mut swings, leave_door);
                mind.activity = activity::GOES_OUT;
                walks.push((entity, Walk::to(target, way.level, mind.speed).onto(None)));
                continue;
            }
            let nearest = |of: &[(Entity, Vec3, Level)]| {
                of.iter()
                    .filter(|&&(other, at, _)| {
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
                .filter(|&&(other, at, _)| {
                    let (ax, ay) = sector(at);
                    other != entity && (ax - x).abs() <= 1.0 && (ay - y).abs() <= 1.0
                })
                .map(|&trader| (trader, spot(trader.1)))
                .collect();
            let trader = trader_for(spot(here), near_traders);
            let home_level = |home: Vec3| heights.lifted_onto(paths::cell_of(home.x, home.z));
            match townsperson(&mind, human, animal, trader, &mut minds.rng) {
                Decision::Visits((animal, target, level)) => {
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
                    walks.push((entity, Walk::to(target, way.level, mind.speed).onto(level)));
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
                    walks.push((
                        entity,
                        Walk::to(target, way.level, mind.speed).onto(home_level(target)),
                    ));
                    continue;
                }
                Decision::Partner((partner, ..), home) => {
                    debug!("ai: {entity} {:?} {partner}", Why::TakesPartner);
                    mind.partner = Some(partner);
                    mind.activity = if home {
                        activity::GOES_HOME
                    } else {
                        activity::ROMANCE
                    };
                    if home {
                        let home = point(mind.home, here.y);
                        walks.push((
                            entity,
                            Walk::to(home, way.level, mind.speed).onto(home_level(home)),
                        ));
                    }
                    continue;
                }
                Decision::Trade((trader, at, level)) => {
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
                    let walk = Walk::to(at, way.level, mind.speed)
                        .onto(level)
                        .within(AT_THE_TRADER);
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
                    if let Some((target, level)) = goes_in(&mut mind, &mut swings, &mut minds.rng) {
                        debug!(
                            "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                            Why::GoesIn,
                            here.x,
                            here.z,
                            target.x,
                            target.z
                        );
                        walks.push((entity, Walk::to(target, way.level, mind.speed).onto(level)));
                        continue;
                    }
                    if mind.entering.is_some() {
                        continue;
                    }
                }
                Decision::Juggle => {
                    let (instrument, on) = mind.juggles(&mut minds.rng);
                    debug!("ai: {entity} {:?} {instrument} on {on}", Why::Juggles);
                    commands.entity(entity).insert(Plays { instrument, on });
                    continue;
                }
                // A field's roll that found no field (`0x4F22F0`): it returns without stopping,
                // walking off no door's point.
                Decision::Again => {}
                Decision::Stop => {
                    mind.activity = activity::NONE;
                    // Standing by a door's point, it walks off within 250 of itself as a trader's
                    // visit's sub-state 12, to talk once where it stands again (`0x4F332F`,
                    // docs/re/ai.md, "The roll", #3424).
                    if by_door_point(nearest_door_all, here) {
                        mind.activity = activity::WALKS_OFF;
                        mind.visiting = Some(entity);
                        let target = point(minds::walks_off(spot(here), &mut minds.rng), here.y);
                        let target_cell = paths::cell_of(target.x, target.z);
                        let onto = heights.on_floor(target_cell, heights.floor_number(way.level));
                        debug!(
                            "ai: {entity} walks off a door's point from {:.0},{:.0} to {:.0},{:.0}",
                            here.x, here.z, target.x, target.z
                        );
                        walks.push((entity, Walk::to(target, way.level, mind.speed).onto(onto)));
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
            let on_ground = way.level.is_none();
            let busy = casting.contains(entity)
                || makes
                    .get(entity)
                    .is_ok_and(crate::creature_arts::Makes::bars_walks);
            let around = minds::Parting {
                crowded,
                on_ground,
                ridden: ridden.contains(entity),
                busy,
                hero_busy: hero_parting_busy,
            };
            if let Some(target) = mind.parts(spot(here), around, &mut minds.rng) {
                let target = point(target, here.y);
                debug!(
                    "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
                    Why::Parts,
                    here.x,
                    here.z,
                    target.x,
                    target.z
                );
                // The standing action's (`0x544890`), with the AI's state 0, which wakes it
                // (`Mind::parts`); a flyer's flown (`flight::take_wing`).
                walks.push((entity, Walk::to(target, way.level, mind.speed).idle()));
            } else if crowded && walk.is_none() {
                // Standing crowded, a creature of a behaviour that does not part is woken, and
                // takes its behaviour at its next tick: an animal strolls at once (`0x54646C`).
                mind.wakes_crowded();
            }
            continue;
        }
        // Animals woken in mid-strike return keeping state 2.0 (`0x4EE129`–`0x4EE1A3`, #5909).
        if striking && mind.is_animal() {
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
        // A guard's walk back to its post or its stroll takes it back to the AI's state 0
        // (`0x4EFCFA`, `0x4EFC5D`), cutting a mid-strike if it was fighting (#5909).
        if mind.is_guard() {
            mind.active = false;
            if striking {
                mind.loses_foe();
                mind.foe = None;
                cuts.push(entity);
            }
        }
    }
    let sent: std::collections::HashSet<Entity> = walks.iter().map(|&(entity, _)| entity).collect();
    for entity in cuts {
        commands.entity(entity).remove::<Strikes>();
    }
    for (entity, walk) in walks {
        commands.entity(entity).insert(walk);
    }
    // A partner stopped at a meeting stands in the AI's state 0, its behaviour and fight ended
    // where its health is 2 or more (`0x54E6D0`).
    for entity in stops {
        commands
            .entity(entity)
            .queue(|mut creature: EntityWorldMut| {
                if creature
                    .get::<crate::fight::Health>()
                    .is_some_and(|health| health.current < crate::making::STOPPED_FROM)
                {
                    return;
                }
                if let Some(mut mind) = creature.get_mut::<Mind>() {
                    mind.called_off();
                    mind.active = false;
                }
                crate::making::stop(creature);
            });
    }
    for (door, open) in swings {
        commands.entity(door).insert(Swing::to(open));
    }
    // Its torch taken or put away as it rearms (`npcs::Rearms`), unless it rearms already.
    for (entity, torch) in torches {
        debug!("ai: {entity} {torch:?} a torch");
        commands.entity(entity).insert_if_new(Rearms::torch(torch));
    }
    // The other children in the AI's state 0 within 599 rounded of one at play, without a
    // dialogue, run after it (`0x4EE820`): idle children without a partner (not sent off this
    // tick), and children running after a partner (`0x4EE0BD`–`0x4EE0DD`), whose partner is
    // overwritten; a child standing beside its partner keeps it.
    for (leader, at) in playing {
        let (lx, ly) = sector(at);
        for (entity, transform, _, mut mind, walk, _) in &mut creatures {
            let (x, y) = sector(transform.translation);
            let in_state_0 = if mind.partner.is_some() {
                walk.is_some() || sent.contains(&entity)
            } else {
                walk.is_none() && !sent.contains(&entity)
            };
            if entity != leader
                && in_state_0
                && mind.is_child()
                && !mind.dialogue
                && (x - lx).abs() <= 1.0
                && (y - ly).abs() <= 1.0
                && (transform.translation - at).xz().length().round() < PLAYMATES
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
        commands.entity(the_hero).insert(Shoos { toward });
    }
}
