//! The scripts' records carried out during the play: those that place, change and move the creatures
//! and objects ([`script_records`]), their group moves ([`PendingGroupGotos`], [`group_gotos`];
//! docs/re/netscript.md, "`GroupGoto`"), the objects' states ([`script_states`]), and the
//! townsfolk put into their houses at once ([`PutAt`], [`put`]).

use super::*;

/// Resolved `GroupGoto` (`74`, `0x49FC50`; docs/re/netscript.md, "`GroupGoto`") orders collected
/// by [`script_records`] and executed by [`group_gotos`] after `place` so same-batch `CreateNPC`
/// members have already joined `groups::Lists`.
#[derive(Resource, Default)]
pub(crate) struct PendingGroupGotos(pub(super) Vec<ResolvedGroupGoto>);

/// Deterministic PRNG for `GroupGoto` walk-mode member angles (`0x49FF40`) and `0x8A` ring
/// bursts (`0x4A0120`).
#[derive(Resource)]
struct GroupGotoDice(opensacred_rules::spawning::Rng);

impl Default for GroupGotoDice {
    fn default() -> Self {
        Self(crate::seed::dice(0x49FC))
    }
}

/// A `GroupGoto` order with its target resolved against places and live entities as its script
/// batch ran (`0x49FC50`).
#[derive(Clone, Debug)]
pub(super) struct ResolvedGroupGoto {
    /// Script group id tagged with [`SCRIPT_GROUP`].
    group: u32,
    /// `(world_x, world_z, explicit_floor)`: `None` floor for literal `0x04` or `DefPos`
    /// (`0x49FD02`), `Some(floor)` for `0x20` or `CPOS:` (`0x49FCE2`, `0x47427D`).
    target: Option<(f32, f32, Option<i32>)>,
    /// Teleport mode (`0x7B`, `0x49FD59`).
    teleport: bool,
    /// Per-member `FX_GENERIC` variant 1 marker (`0x8A`, `0x49FD60`).
    fx: bool,
}

/// Places the records of the world that the scripts ran during the play (#1014,
/// [`Npcs::add`]), and carries out on the creatures and the objects in the world what their
/// other records do to them: their `EquipNPC`s, their `SetNPCState`s ([`Npcs::restate`]), their
/// `SetGroupState`s and `DelNPC`s ([`Npcs::regroup`]) and their moves ([`Npcs::moves`]), at once
/// or as steps of the creatures' queues under the anim mode ([`ScriptQueue`]); their `Morph`s
/// and their `Attack`s without an art it hands on ([`Morphs`], [`ScriptAttacks`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn script_records(
    mut commands: Commands,
    records: Option<ResMut<crate::scripts::WorldRecords>>,
    mut npcs: ResMut<Npcs>,
    (mut heights, heroes, mut bodies, streamer, mut changes, crowd, passes, dungeons): (
        ResMut<Heights>,
        Query<&Transform, With<hero::Body>>,
        Query<(Entity, &mut hero::Body)>,
        Res<Streamer>,
        ResMut<AreaChanges>,
        Option<Res<crowd::Crowd>>,
        hero::HeroPasses,
        Option<Res<crate::daynight::Dungeons>>,
    ),
    mut creatures: Query<
        (
            Entity,
            Option<&ScriptName>,
            Option<&mut OnDeath>,
            &mut Transform,
            Option<&mut ai::Mind>,
            Option<&mut crowd::InTheWay>,
            Option<&mut fight::Health>,
            Option<&Talk>,
            Option<&mut buildings::Layered>,
            (
                Option<&Called>,
                Has<crate::riding::OwnHorse>,
                Option<&crate::followers::Follower>,
                Option<&crate::riding::Ridden>,
            ),
        ),
        (Without<Dies>, Without<hero::Body>, Without<ObjectName>),
    >,
    (
        mut queues,
        real,
        sounds,
        mut lines,
        mut states,
        mut morphed,
        mut attacks,
        mut pending,
        mut pending_groups,
    ): (
        Query<&mut ScriptQueue>,
        Res<Time<bevy::time::Real>>,
        Option<Res<sfx::Sfx>>,
        MessageWriter<crate::scripts::ScriptLine>,
        Option<ResMut<crate::scripts::ObjStates>>,
        ResMut<Morphs>,
        ResMut<ScriptAttacks>,
        ResMut<crate::creature_casts::PendingCasts>,
        Option<ResMut<PendingGroupGotos>>,
    ),
    (mut dying, mut particles, traders, objects, indexed, giving): (
        Query<
            (
                Entity,
                Option<&ScriptName>,
                &Transform,
                Option<&mut OnDeath>,
                Option<&mut ai::Mind>,
                Option<&mut crowd::InTheWay>,
                Option<&mut Stashed>,
                Option<&mut Corpse>,
                (Option<&Talk>, Option<&Called>),
            ),
            (With<Dies>, Without<hero::Body>, Without<ObjectName>),
        >,
        Particles,
        Query<&Trades>,
        Query<(
            Entity,
            &ObjectName,
            Option<&Transform>,
            Option<&Object>,
            Option<&crate::buildings::Layered>,
        )>,
        Query<(Entity, &PlacementIndex), Without<Dies>>,
        (
            Res<fight::Experience>,
            Option<Res<crate::game::Difficulty>>,
            Option<Res<drops::Tables>>,
            Option<ResMut<crate::pickup::Pack>>,
            MessageWriter<crate::pickup::Taken>,
        ),
    ),
) {
    let (experience, difficulty, items, mut pack, mut taken) = giving;
    // A creature's dialogue as a change leaves it, its mind's flag with it.
    let talk_to = |commands: &mut Commands, entity: Entity, talk: Option<String>| match talk {
        Some(talk) => {
            commands.entity(entity).insert(Talk(talk));
        }
        None => {
            commands.entity(entity).remove::<Talk>();
        }
    };
    let Some(mut records) = records else {
        return;
    };
    let records = std::mem::take(&mut records.0);
    if records.is_empty() {
        return;
    }
    // `FillChest` (78, `0x4A02A0`) emitted outside a container's `Take:` function goes to
    // `containers::run_fills` so named-container fills run instead of being dropped or persisted
    // in `npcs.records`.
    let (fills, mut records): (Vec<Record>, Vec<Record>) = records
        .into_iter()
        .partition(|record| record.kind == crate::containers::FILL_CHEST);
    if !fills.is_empty() {
        commands.queue(move |world: &mut bevy::prelude::World| {
            crate::containers::run_fills(world, None, fills);
        });
    }
    if records.is_empty() {
        return;
    }
    // The dead that the scripts name, whose queues take the steps of the anim mode as the
    // living's do (`0x59A840`, #2477): Anducar's of `QIS_OnEnter56`, whose `PlayAnim` lifts him.
    let dead: Vec<(Entity, String)> = dying
        .iter()
        .filter_map(|(entity, named, ..)| Some((entity, named?.0.clone())))
        .collect();
    let dead_of = |name: &str| {
        dead.iter()
            .filter(move |(_, named)| named == name)
            .map(|&(entity, _)| entity)
            .collect::<Vec<_>>()
    };
    // The `CreateObj`s that wait their turns in the queues of the creatures they name, under the
    // anim mode, which the moves below queue (#1826): living and dead creatures alike (`0x486CB2`),
    // the others made at once.
    let present: HashSet<&str> = creatures
        .iter()
        .filter_map(|(_, named, ..)| named.map(|named| named.0.as_str()))
        .chain(dead.iter().map(|(_, name)| name.as_str()))
        .collect();
    let deferred = deferred_objects(&records, |name| present.contains(name));
    // Under anim mode, `scripts` defers `0x79` sparks on any `CreateObj` with a second `_01`:
    // emit them now when that creature is absent and the object is created immediately.
    {
        let mut anim = false;
        for (index, record) in records.iter().enumerate() {
            match record.kind {
                SET_ANIM_MODE | SET_CINEMA_MODE => anim = true,
                SET_PLAY_MODE => anim = false,
                _ => {}
            }
            if anim
                && !deferred.contains(&index)
                && maker(record).is_some()
                && let Some((at, numbers)) = made_partikel(record, &npcs.places)
            {
                partikel_turn((&at, None, &numbers), &mut particles);
            }
        }
    }
    let all = (!deferred.is_empty()).then(|| records.clone());
    if !deferred.is_empty() {
        let mut index = 0;
        records.retain(|_| {
            index += 1;
            !deferred.contains(&(index - 1))
        });
    }
    // The places of the creatures that the records name (`CPOS:`), as they stand now: their
    // cells and floors (#1046); for none, the hero's, or the first free point about the hero
    // where another creature stands in its cell (`0x45FF80`, #2858).
    let floor_of = |level| {
        heights
            .floor(level)
            .map_or(0, |(_, floor)| i32::from(floor))
    };
    let cell_at = |at: Vec3, floor: i32| {
        let (x, y) = crate::paths::cell_of(at.x, at.z);
        (x, y, floor)
    };
    let object_at = |name: &str| {
        objects
            .iter()
            .find(|(_, named, ..)| named.0 == name)
            .and_then(|(_, _, at, object, layered)| {
                let pos = at
                    .map(|at| at.translation)
                    .or_else(|| object.map(|object| object.at))?;
                let level = object.and_then(|object| object.level);
                let layer = layered.map(|layered| layered.layer);
                Some((pos, level, layer))
            })
    };
    locate(&mut records, |name| match name {
        None => heroes.iter().next().map(|at| {
            let (hero, level) = bodies
                .iter()
                .next()
                .map_or((Entity::PLACEHOLDER, None), |(hero, body)| {
                    (hero, body.level())
                });
            let ((x, y), floor) = crate::paths::about_hero(
                (passes.of(hero), at.translation, level),
                (&heights, crowd.as_deref()),
                true,
            );
            (x, y, floor)
        }),
        // A dying creature still stands where it fell, as its death's function runs while its
        // object lives on (#1295): quest 204's guard lays its book there; non-creature objects
        // (`ObjectName`) resolve too (`0x474222`, `0x474295`).
        Some(name) => creatures
            .iter()
            .find(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
            .map(|(_, _, _, at, _, way, ..)| {
                cell_at(at.translation, way.map_or(0, |way| floor_of(way.level)))
            })
            .or_else(|| {
                dying
                    .iter()
                    .find(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                    .map(|(_, _, at, _, _, way, stashed, ..)| {
                        let level = way
                            .and_then(|way| way.level)
                            .or_else(|| stashed.and_then(|stashed| stashed.way.level));
                        cell_at(at.translation, floor_of(level))
                    })
            })
            .or_else(|| {
                object_at(name).map(|(pos, level, layer)| {
                    cell_at(pos, layer.unwrap_or_else(|| floor_of(level)))
                })
            }),
    });
    let living: HashMap<String, Option<u32>> = creatures
        .iter()
        .filter_map(|(_, named, _, _, mind, ..)| {
            Some((named?.0.clone(), mind.as_ref().and_then(|m| m.group)))
        })
        .collect();
    let mut gone: HashSet<Entity> = HashSet::new();
    let (born, equipped, into_pack) = match npcs.add_with(&records, |at| streamer.area(at), &living)
    {
        Ok(added) => {
            if added.placed > 0 {
                bevy::log::info!(
                    "npcs: the scripts place {} creatures and objects",
                    added.placed
                );
            }
            changes.0.extend(added.changes);
            // The triggers that the run made: their cells closed or opened at once (#3867).
            for (name, open) in &added.triggers {
                bevy::log::info!("npcs: the scripts make the trigger {name}, open {open}");
                open_trigger(&mut npcs, &mut heights, name, *open);
            }
            // Existing living creatures teleported by a duplicate-name `CreateNPC` (`0x4830E4`).
            for (name, (x, y), layer) in &added.teleported {
                let floor = usize::try_from(*layer).ok().filter(|&f| f > 0);
                let level = floor.and_then(|floor| {
                    let cell = (i32::try_from(*x).ok()?, i32::try_from(*y).ok()?);
                    heights.on_floor(cell, floor)
                });
                let mut at = iso::ground(*x as f32 + 0.5, *y as f32 + 0.5);
                if let Some(h) = heights.standing(at.x, at.z, level) {
                    at.y = h;
                }
                for (entity, _, _, mut transform, _, way, _, _, layered, _) in creatures
                    .iter_mut()
                    .filter(|(_, named, ..)| named.is_some_and(|named| &named.0 == name))
                {
                    transform.translation = at;
                    if let Some(mut way) = way {
                        way.level = level;
                    }
                    if let Some(mut layered) = layered {
                        *layered = buildings::Layered::at(&heights, at.x, at.z, level);
                    }
                    commands.entity(entity).remove::<Walk>().insert(JustPlaced);
                }
            }
            (added.born, added.equipped, added.into_pack)
        }
        Err(e) => {
            bevy::log::warn!("npcs: the scripts' records: {e:#}");
            (Vec::new(), Vec::new(), Vec::new())
        }
    };
    // A `CreateObj` of the tag `0x3F` gives its item straight into the hero's backpack where it
    // finds room, marked until it is moved, the scripts hearing of it as of an item picked up into
    // the grid, its placement taken; a key goes to the keys' list, which no trigger asks, its
    // object gone; without room it lies where its record put it, unmarked (`0x48862D` to
    // `0x48873E`, #3543).
    let laying = items
        .as_deref()
        .map(|items| (items, difficulty.map(|d| d.0).unwrap_or_default()));
    for index in into_pack {
        let Some((dropped, uses)) = npcs.pack_item(index, (experience.level, laying)) else {
            continue;
        };
        let item = dropped.item;
        let size = items.as_deref().map_or((1, 1), |items| items.size(item));
        if items
            .as_deref()
            .is_some_and(|items| items.category(item) == KEY)
        {
            if let Some(pack) = pack.as_deref_mut()
                && pack.grid.first_fit(size).is_some()
            {
                bevy::log::info!("npcs: the scripts give the key {item} to the hero's keys");
                pack.add_key(item);
                npcs.taken.insert(index);
            } else {
                bevy::log::info!(
                    "npcs: no room in the hero's backpack for key {item}, which lies where its record put it"
                );
            }
        } else if pack
            .as_deref_mut()
            .is_some_and(|pack| pack.give_marked(dropped, size, uses))
        {
            bevy::log::info!("npcs: the scripts give {item} straight into the hero's backpack");
            npcs.taken.insert(index);
            taken.write(crate::pickup::Taken(item));
        } else {
            bevy::log::info!(
                "npcs: no room in the hero's backpack for {item}, which lies where its record put it"
            );
        }
    }
    // Kept for a save, whose load places them again (`Npcs::resume`, #1958).
    if !records.is_empty() {
        npcs.records.push(records.clone());
    }
    // `GroupGoto` (74, `0x49FC50`; docs/re/netscript.md, "`GroupGoto`") never queues under anim
    // or cinema mode; resolve its destinations now (after `add_with` defines any same-batch
    // `DefPos`) and apply after `place` so same-batch `CreateNPC` members have joined
    // `groups::Lists`.
    if let Some(pending_groups) = pending_groups.as_deref_mut() {
        let floor_number = |level| {
            heights
                .floor(level)
                .map_or(0, |(_, floor)| i32::from(floor))
        };
        for record in records.iter().filter(|r| r.kind == GROUP_GOTO) {
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            let Some(order) = GroupGoto::of(ops) else {
                continue;
            };
            let target = match order.target {
                Some(GroupGotoTarget::Cell(x, y)) => {
                    let point = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
                    Some((point.x.trunc(), point.z.trunc(), None))
                }
                Some(GroupGotoTarget::World(wx, wy, floor)) => {
                    Some((wx as f32, wy as f32, Some(floor)))
                }
                Some(GroupGotoTarget::Named(name)) => {
                    let lower = name.to_ascii_lowercase();
                    if let Some(who) = lower.strip_prefix(CREATURE_POSITION) {
                        if who == HERO {
                            heroes.iter().next().map(|at| {
                                let (hero, level) = bodies
                                    .iter()
                                    .next()
                                    .map_or((Entity::PLACEHOLDER, None), |(hero, body)| {
                                        (hero, body.level())
                                    });
                                let ((x, y), floor) = crate::paths::about_hero(
                                    (passes.of(hero), at.translation, level),
                                    (&heights, crowd.as_deref()),
                                    true,
                                );
                                let point = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
                                (point.x.trunc(), point.z.trunc(), Some(floor))
                            })
                        } else {
                            creatures
                                .iter()
                                .find(|(_, named, ..)| named.is_some_and(|named| named.0 == who))
                                .map(|(_, _, _, at, _, way, ..)| {
                                    (
                                        at.translation.x.trunc(),
                                        at.translation.z.trunc(),
                                        Some(way.map_or(0, |way| floor_number(way.level))),
                                    )
                                })
                                .or_else(|| {
                                    dying
                                        .iter()
                                        .find(|(_, named, ..)| {
                                            named.is_some_and(|named| named.0 == who)
                                        })
                                        .map(|(_, _, at, _, _, way, stashed, ..)| {
                                            let level =
                                                way.and_then(|way| way.level).or_else(|| {
                                                    stashed.and_then(|stashed| stashed.way.level)
                                                });
                                            (
                                                at.translation.x.trunc(),
                                                at.translation.z.trunc(),
                                                Some(floor_number(level)),
                                            )
                                        })
                                })
                                .or_else(|| {
                                    object_at(who).map(|(pos, level, layer)| {
                                        (
                                            pos.x.trunc(),
                                            pos.z.trunc(),
                                            Some(layer.unwrap_or_else(|| floor_number(level))),
                                        )
                                    })
                                })
                        }
                    } else {
                        npcs.places.place(&name).map(|place| {
                            let point =
                                iso::ground(place.cell.0 as f32 + 0.5, place.cell.1 as f32 + 0.5);
                            (point.x.trunc(), point.z.trunc(), None)
                        })
                    }
                }
                None => None,
            };
            pending_groups.0.push(ResolvedGroupGoto {
                group: order.group,
                target,
                teleport: order.teleport,
                fx: order.fx,
            });
        }
    }
    let icons = set_icons(&records);
    let npcs = &mut *npcs;
    // An `EquipNPC` of a creature in the world that earlier records made puts its items on it
    // (`0x481D80`, #2756): what it holds made anew, those it held keeping their values, and what
    // it wears that it did not put on.
    for (index, before, after) in equipped {
        let Some(placement) = npcs.placements.get(index) else {
            continue;
        };
        let creature = placement.creature.0;
        let worn: Vec<u32> = npcs
            .makers
            .arming(&before, creature)
            .worn
            .iter()
            .map(|&(item, _)| item)
            .collect();
        let arming = npcs.makers.arming(&after, creature);
        let stripped = after.is_empty()
            || worn
                .iter()
                .any(|item| !arming.worn.iter().any(|&(kept, _)| kept == *item));
        for (entity, _) in indexed.iter().filter(|(_, at)| at.0 == index) {
            bevy::log::info!("npcs: the scripts equip {entity} with {after:?}");
            if stripped {
                let rearm = (!after.is_empty()).then(|| Rearms::equipping(&arming, &[]));
                commands.queue(move |world: &mut bevy::prelude::World| {
                    strip(world, entity);
                    if let Some(rearm) = rearm
                        && let Ok(mut target) = world.get_entity_mut(entity)
                    {
                        target.insert(rearm);
                    }
                });
            } else {
                commands
                    .entity(entity)
                    .insert(Rearms::equipping(&arming, &worn));
            }
        }
    }
    reicon(&npcs.dialogues, &mut npcs.icons, icons);
    let values = npcs.revalue(&records, &born);
    if !values.is_empty() {
        commands.queue(move |world: &mut bevy::prelude::World| set_values(world, &values));
    }
    for (name, state) in npcs.restate(&records, &born) {
        // A dead creature takes its dialogue too, which holds its body to be spoken to (the dying
        // action's hold, `0x53ECA0`; #2444): Wilbur's of quest 45, given by his death's function.
        if state.talk.is_some() {
            for (entity, .., (talk, _)) in dying
                .iter()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
            {
                let talk = state.talk_of(talk.map(|talk| talk.0.clone()));
                talk_to(&mut commands, entity, talk);
                bevy::log::info!("npcs: the scripts set {name}'s dialogue as it lies dead");
            }
        }
        // A dead creature's body let go (`0x80`, `0x46224D`–`0x4622B6`, #3445): its hold cleared,
        // its talk taken away and its stamp put back, so that it vanishes a second later.
        if state.releases {
            for (entity, ..) in dying
                .iter()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
            {
                talk_to(&mut commands, entity, None);
                commands.entity(entity).insert(crate::bodies::Released);
                bevy::log::info!("npcs: the scripts let {name}'s body go");
            }
        }
        // White butterflies over its head for its seconds, living or dying (`0x7F`, `0x462180`,
        // #3446): quest 2101's deaths' functions show them over their bodies.
        if let Some(seconds) = state.butterflies {
            let named: Vec<Entity> = dying
                .iter()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                .map(|(entity, ..)| entity)
                .chain(
                    creatures
                        .iter()
                        .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                        .map(|(entity, ..)| entity),
                )
                .collect();
            for entity in named {
                crate::knockouts::white(&mut commands, entity, seconds);
            }
        }
        // A dead creature takes a vision's mark too (#3064): the Underworld's `Game_over` marks
        // Vilya as the same run's `SetHP` lifts her.
        if state.vision {
            for (entity, corpse) in dying
                .iter()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                .filter_map(|(entity, .., corpse, _)| Some((entity, corpse?)))
            {
                envision(commands.entity(entity), corpse.creature);
            }
        }
        let mut follower_sides: Vec<(Entity, bool)> = Vec::new();
        for (entity, _, on_death, mut transform, mut mind, way, _, talk, _, (_, own_horse, _, _)) in
            creatures
                .iter_mut()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
        {
            if let Some(hire) = state.hire {
                commands
                    .entity(entity)
                    .insert((crate::followers::Hired(hire), crate::followers::ByState));
            }
            // Its level, 1000 a boss (#2966).
            if state.level > 0 {
                let tag = state.level;
                commands.queue(move |world: &mut bevy::prelude::World| {
                    state_level(world, entity, tag);
                });
            }
            match state.rises {
                Some(true) => {
                    commands.entity(entity).insert(RisesAgain);
                }
                Some(false) => {
                    commands.entity(entity).remove::<RisesAgain>();
                }
                None => {}
            }
            if state.talk.is_some() || state.stocked {
                let talk = state.talk_of(talk.map(|talk| talk.0.clone()));
                if let Some(mind) = mind.as_mut() {
                    mind.dialogue = talk.is_some();
                }
                talk_to(&mut commands, entity, talk);
            }
            if state.sights()
                && let Some(mind) = mind.as_mut()
            {
                mind.flags |= minds::SIGHT;
            }
            // A vision's mark, which it keeps (#3064): Vilya in the Underworld's last scene.
            if state.vision
                && let Some(mind) = mind.as_ref()
            {
                envision(commands.entity(entity), mind.creature);
                commands.queue(move |world: &mut bevy::prelude::World| {
                    fight_as_vision(world, entity);
                });
            }
            match on_death {
                Some(mut on_death) => state.restate(&mut on_death.0),
                None if state.deaths.is_empty() => {}
                None => {
                    let mut functions = DeathFunctions::default();
                    state.restate(&mut functions);
                    commands.entity(entity).insert(OnDeath(functions));
                }
            }
            if let Some(degrees) = state.heading {
                transform.rotation = hero::facing(heading(degrees));
            }
            if let Some(mut mind) = mind {
                if let Some((hx, hy, _)) = state.home {
                    let home = iso::ground(hx as f32 + 0.5, hy as f32 + 0.5);
                    mind.home = minds::Spot::new(home.x, home.z);
                }
                if state.group.is_some() {
                    mind.group = state.group;
                    commands.trigger(crate::groups::Joins(entity));
                }
                if state.stocked {
                    mind.dialogue = false;
                }
                // Each horse keeps its own trader link without unlinking the trader's previous
                // horse (docs/decisions/interface.md, "Horse window of its own state").
                if let Some(trader) = &state.stock
                    && !own_horse
                {
                    commands.entity(entity).insert(crate::stables::Stabled {
                        trader: trader.clone(),
                    });
                }
                // Its flags word, as its placement's (`0x461540`, #2426): the arena's dark
                // gladiator takes the bit 1 by which the hero's look wakes it to fight; a
                // trader's mode `0x800` takes its trades.
                let trades = traders.get(entity).map_or(0, |trades| trades.0);
                let (flags, stated, untrades) = state.flags_of(mind.flags, trades);
                mind.flags = flags;
                // Its body let go before its death (`0x80`, #3445): applied after `flags_of` so
                // `0x45 + 0x80` leaves `LIES_ON` and dialogue clear.
                if state.releases {
                    mind.flags &= !opensacred_rules::undead::LIES_ON;
                    mind.dialogue = false;
                }
                // A word of the bit 0 written wakes it (`0x461DE6`, `sdk_WAKE` `0x59F5AC`–
                // `0x59F5CF`, #3149).
                if stated & 0x1 != 0 {
                    mind.wake();
                    commands.entity(entity).insert(crate::ai::Woken);
                }
                let new_trades = (if untrades { 0 } else { trades }) | state.trades;
                if new_trades != 0 && (state.trades != 0 || untrades) {
                    commands.entity(entity).insert(Trades(new_trades));
                } else if untrades {
                    commands.entity(entity).remove::<Trades>();
                }
                if state.trades != 0 || untrades {
                    mind.trader = new_trades != 0;
                }
                if state.stamped && !state.stocked {
                    mind.dialogue = true;
                }
                if let Some(mut way) = way {
                    way.stands.hostile = ways::stops_the_hero(mind.flags);
                }
                // `0x85` sets side 2 before `0x08`/`0x0E` (`0x46176A`; docs/re/netscript.md,
                // "`SetNPCState`"), so a same-record `0x0E` can turn it peaceful again.
                if stated & crate::followers::RAISED != 0 {
                    mind.side = RAISED_SIDE;
                }
                // Its spell (`0x67`, `0x461F23`–`0x461F83`).
                match state.spell {
                    Some(Given::Unmarked) => {
                        mind.unmark();
                        mind.spell = 0;
                    }
                    Some(Given::Spell(spell)) => {
                        mind.spell = spell;
                    }
                    None => {}
                }
                // Its side by the record's hostility, as its placement's (`0x461540`, #1841); a
                // side changed flashes, its figure taken as it was.
                if let Some(hostile) = state.hostile {
                    let side = minds::stated_side(mind.side, mind.creature, stated, hostile);
                    if let Some(colour) = minds::stated_flash(mind.side, side, hostile) {
                        commands.queue(move |world: &mut bevy::prelude::World| {
                            crate::group_looks::flash(world, entity, colour);
                        });
                    }
                    mind.side = side;
                    follower_sides.push((entity, hostile));
                }
            }
            if state.releases {
                talk_to(&mut commands, entity, None);
            }
            // Post-state stat recomputation (`0x5796A0` at `0x462BA3`; `state.level > 0` already
            // runs `state_level` -> `relevel` -> `refit`).
            if state.level == 0 {
                commands.queue(move |world: &mut bevy::prelude::World| {
                    levels::refit_entity(world, entity);
                });
            }
            bevy::log::info!("npcs: the scripts set {name}'s state");
        }
        // Followers' side updates (`0x461BCC`–`0x461CD5`): `0x08` always sets side `2`, `0x0E`
        // sets `7` when `(flags & 0x4000) != 0 || side == 7` else `3`, with no recursion or flash.
        for (leader, hostile) in follower_sides {
            for (_, _, _, _, mind, _, _, _, _, (_, _, follower, _)) in &mut creatures {
                if let (Some(follower), Some(mut mind)) = (follower, mind)
                    && follower.master == leader
                {
                    mind.side = if hostile {
                        2
                    } else if mind.flags & 0x4000 != 0 || mind.side == 7 {
                        7
                    } else {
                        3
                    };
                }
            }
        }
    }
    // The creatures and the objects that this run's changes have removed already (`gone` above):
    // a name or a group removed again finds nothing more, as the original's second `DelNPC` does
    // (#4030).
    for change in npcs.regroup(&records, &born) {
        // A `DelNPC` takes an item of its name out of the hero's slots too (`0x497F80`, #3147).
        if let Regrouped::Removed { name, .. } = &change {
            let name = name.clone();
            commands.queue(move |world: &mut bevy::prelude::World| {
                crate::pickup::take_named(world, &name);
            });
        }
        for (entity, named, on_death, transform, mind, way, health, _, _, (called, _, _, _)) in
            &mut creatures
        {
            let member = match &change {
                Regrouped::Group(state) => {
                    mind.as_ref().is_some_and(|mind| mind.group == state.group)
                }
                Regrouped::Removed { name, .. } => named.is_some_and(|named| &named.0 == name),
            };
            if !member || gone.contains(&entity) {
                continue;
            }
            match (&change, mind) {
                (Regrouped::Group(state), Some(mut mind)) if !state.removes => {
                    // A side changed flashes, its figure taken as it was (#2893).
                    if let Some(colour) = state
                        .hostile
                        .and_then(|hostile| minds::grouped_flash(mind.side, mind.creature, hostile))
                    {
                        commands.queue(move |world: &mut bevy::prelude::World| {
                            crate::group_looks::flash(world, entity, colour);
                        });
                    }
                    let mut functions = on_death.as_ref().map(|d| d.0.clone()).unwrap_or_default();
                    state.apply_to(&mut mind, way.map(|way| way.into_inner()), &mut functions);
                    talk_to(&mut commands, entity, state.talk.clone());
                    // Its key where it bears no name of its own (skipping type 7, whose
                    // `items.pak +0x20` is 6), and its rising again (`0x49F0F7`, `0x6B`; #3148).
                    if let Some(key) = state.key
                        && mind.creature != 7
                        && named.is_none()
                        && called.is_none()
                    {
                        commands.entity(entity).insert(Called(key));
                    }
                    match state.rises {
                        Some(true) => {
                            commands.entity(entity).insert(RisesAgain);
                        }
                        Some(false) => {
                            commands.entity(entity).remove::<RisesAgain>();
                        }
                        None => {}
                    }
                    // Its level, 1000 a boss (#2894).
                    if state.level > 0 {
                        let tag = state.level;
                        commands.queue(move |world: &mut bevy::prelude::World| {
                            state_level(world, entity, tag);
                        });
                    }
                    match on_death {
                        Some(mut on_death) => on_death.0 = functions,
                        None if functions.is_empty() => {}
                        None => {
                            commands.entity(entity).insert(OnDeath(functions));
                        }
                    }
                }
                // Removed without a death, its function not run, nothing dropped: kept from
                // coming back as it goes (`sdk_DESTROY(id, 1, 0, 1)`, `0x463A70`); a group's
                // member in the soul's sparks, its figure taken before it goes (#2893), a
                // `DelNPC`'s with none, or burst where its tag says so.
                (_, mind) => {
                    if let Some(mut health) = health {
                        health.current = 0;
                    }
                    match &change {
                        Regrouped::Group(state) if state.removes => {
                            commands.queue(move |world: &mut bevy::prelude::World| {
                                crate::group_looks::vanish(world, entity);
                            });
                        }
                        Regrouped::Removed { bursts: true, .. } => {
                            let at = transform.translation;
                            let creature = mind.map_or(0, |mind| mind.creature);
                            let level = way.and_then(|way| way.level);
                            commands.queue(move |world: &mut bevy::prelude::World| {
                                crate::undead::burst_living(world, at, creature, level);
                            });
                        }
                        _ => {}
                    }
                    gone.insert(entity);
                    commands.entity(entity).despawn();
                }
            }
        }
        // Dead members in the world take `SetGroupState` outside `0x51` like living ones
        // (`0x49E760`), and under `0x51` rise in the soul's sparks while keeping their bodies
        // (`0x49ED51`, #3148).
        if let Regrouped::Group(state) = &change
            && state.group.is_some()
        {
            for (entity, named, _, on_death, mind, way, stashed, corpse, (_, called)) in &mut dying
            {
                let (mind, way) = match (mind, stashed) {
                    (Some(mind), _) => (mind.into_inner(), way.map(bevy::prelude::Mut::into_inner)),
                    (None, Some(stashed)) => {
                        let stashed = stashed.into_inner();
                        (&mut stashed.mind, Some(&mut stashed.way))
                    }
                    (None, None) => continue,
                };
                if mind.group != state.group || gone.contains(&entity) {
                    continue;
                }
                if state.removes {
                    if gone.insert(entity) {
                        commands.queue(move |world: &mut bevy::prelude::World| {
                            crate::group_looks::vanish(world, entity);
                        });
                    }
                    continue;
                }
                if let Some(colour) = state
                    .hostile
                    .and_then(|hostile| minds::grouped_flash(mind.side, mind.creature, hostile))
                {
                    commands.queue(move |world: &mut bevy::prelude::World| {
                        crate::group_looks::flash(world, entity, colour);
                    });
                }
                let mut functions = on_death.as_ref().map(|d| d.0.clone()).unwrap_or_default();
                state.apply_to(mind, way, &mut functions);
                if let Some(mut corpse) = corpse {
                    corpse.dialogue = mind.dialogue;
                    corpse.hostile = mind.hostile();
                    corpse.flags = mind.flags;
                }
                talk_to(&mut commands, entity, state.talk.clone());
                if let Some(key) = state.key
                    && mind.creature != 7
                    && named.is_none()
                    && called.is_none()
                {
                    commands.entity(entity).insert(Called(key));
                }
                match state.rises {
                    Some(true) => {
                        commands.entity(entity).insert(RisesAgain);
                    }
                    Some(false) => {
                        commands.entity(entity).remove::<RisesAgain>();
                    }
                    None => {}
                }
                if state.level > 0 {
                    let tag = state.level;
                    commands.queue(move |world: &mut bevy::prelude::World| {
                        state_level(world, entity, tag);
                    });
                }
                match on_death {
                    Some(mut on_death) => on_death.0 = functions,
                    None if functions.is_empty() => {}
                    None => {
                        commands.entity(entity).insert(OnDeath(functions));
                    }
                }
            }
        }
        match change {
            Regrouped::Group(state) => bevy::log::info!(
                "npcs: the scripts {} the group {}",
                if state.removes { "remove" } else { "set" },
                state.group.map_or(0, |group| group & !SCRIPT_GROUP)
            ),
            Regrouped::Removed { name, bursts } => {
                // Dead creatures of the name in the world too (`0x497F80`, `0x49809C`).
                for (entity, _, transform, _, _, way, stashed, corpse, _) in dying
                    .iter()
                    .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == *name))
                {
                    if !gone.insert(entity) {
                        continue;
                    }
                    if bursts {
                        let at = transform.translation;
                        let creature = corpse
                            .map(|corpse| corpse.creature)
                            .or_else(|| stashed.map(|stashed| stashed.mind.creature))
                            .unwrap_or(0);
                        let level = way
                            .and_then(|way| way.level)
                            .or_else(|| stashed.and_then(|stashed| stashed.way.level));
                        commands.queue(move |world: &mut bevy::prelude::World| {
                            crate::undead::burst_living(world, at, creature, level);
                        });
                    }
                    commands.entity(entity).despawn();
                }
                // The objects of the name too (`0x497F80`, #2758).
                for (object, ..) in objects.iter().filter(|(_, named, ..)| named.0 == *name) {
                    if gone.insert(object) {
                        commands.entity(object).despawn();
                    }
                }
                bevy::log::info!(
                    "npcs: the scripts {} {name}",
                    if bursts { "burst" } else { "remove" }
                );
            }
        }
    }
    // A `Morph` throws any rider off a ridden horse at once, anim mode on or off (`0x4A15A0`;
    // docs/re/netscript.md, "`Morph`").
    for record in &records {
        if record.kind != MORPH {
            continue;
        }
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        if ops.iter().any(|o| o.tag == QUEUED_MORPH) {
            continue;
        }
        let (Some(name), Some(_)) = (name_of(ops).filter(|name| name != HERO), morphed_type(ops))
        else {
            continue;
        };
        for (entity, ..) in creatures
            .iter()
            .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
        {
            commands.queue(move |world: &mut bevy::prelude::World| {
                dismount_ridden(world, entity);
            });
        }
    }
    morphed.0.extend(morphs(&records));
    attacks.0.extend(script_attacks(&records));
    // The steps queued in this run, for the creatures without a queue yet.
    let mut queued: HashMap<Entity, Vec<Queued>> = HashMap::new();
    for moved in npcs.moves(all.as_deref().unwrap_or(&records), real.elapsed_secs_f64()) {
        let (whither, (walks, strolls, turn)) = match moved.act {
            Act::Go {
                whither,
                walks,
                strolls,
                heading: turn,
            } => (whither, (walks, strolls, turn)),
            // The hero stopped where its queue is empty (#1280, `0x47740E`, `0x54E6D0`).
            Act::Halt => {
                if let Ok((entity, mut body)) = bodies.single_mut()
                    && queues.get(entity).is_err()
                    && !queued.contains_key(&entity)
                {
                    body.halt();
                    commands.entity(entity).remove::<crate::attack::Attack>();
                    bevy::log::info!("npcs: the scripts' cinema mode stops the hero");
                }
                continue;
            }
            Act::Clip { slot, loops } => {
                if !moved.queued {
                    // Outside the mode, the event `0x108`, which the creature's receive takes
                    // for the type 700 alone, Shaddar, dead or alive: the clip and its loops
                    // (`0x52E8AB`, #3252); a dead one plays it while staying dead (`Dies` kept,
                    // body end stopped so it holds the clip without re-entering combat).
                    for (entity, ..) in creatures.iter().filter(|(_, named, _, _, mind, ..)| {
                        named.is_some_and(|named| named.0 == moved.name)
                            && mind
                                .as_ref()
                                .is_some_and(|mind| clip_outside_the_mode(mind.thinks.creature))
                    }) {
                        commands
                            .entity(entity)
                            .remove::<Walk>()
                            .insert(ScriptClip::played(slot, loops));
                    }
                    for (entity, ..) in
                        dying
                            .iter()
                            .filter(|(_, named, _, _, mind, _, stashed, corpse, _)| {
                                named.is_some_and(|named| named.0 == moved.name)
                                    && corpse
                                        .map(|corpse| corpse.creature)
                                        .or_else(|| mind.map(|mind| mind.thinks.creature))
                                        .or_else(|| {
                                            stashed.map(|stashed| stashed.mind.thinks.creature)
                                        })
                                        .is_some_and(clip_outside_the_mode)
                            })
                    {
                        let mut dead = commands.entity(entity);
                        crate::bodies::stands_again(&mut dead);
                        dead.remove::<Walk>()
                            .insert(ScriptClip::played(slot, loops));
                    }
                    bevy::log::info!("npcs: the scripts play the slot {slot} of {}", moved.name);
                    continue;
                }
                let bearers: Vec<Entity> = if moved.name == HERO {
                    bodies.iter().map(|(entity, _)| entity).collect()
                } else {
                    creatures
                        .iter()
                        .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                        .map(|(entity, ..)| entity)
                        .chain(dead_of(&moved.name))
                        .collect()
                };
                for entity in bearers {
                    let step = Queued::Clip { slot };
                    match queues.get_mut(entity) {
                        Ok(mut queue) => queue.0.push_back(step),
                        Err(_) => queued.entry(entity).or_default().push(step),
                    }
                }
                bevy::log::info!(
                    "npcs: the scripts play the slot {slot} of {}{}",
                    moved.name,
                    if moved.queued { " in its turn" } else { "" }
                );
                continue;
            }
            // The carry of the slot 255 waits its turn in the queue of each creature of the name,
            // living or dead (`0x4A2550`, `0x59A840`, #3959).
            Act::Carry { other } => {
                let bearers: Vec<Entity> = creatures
                    .iter()
                    .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                    .map(|(entity, ..)| entity)
                    .chain(dead_of(&moved.name))
                    .collect();
                for entity in bearers {
                    let step = Queued::Carry {
                        other: other.clone(),
                    };
                    match queues.get_mut(entity) {
                        Ok(mut queue) => queue.0.push_back(step),
                        Err(_) => queued.entry(entity).or_default().push(step),
                    }
                }
                bevy::log::info!("npcs: {} is to carry {other} in its turn", moved.name);
                continue;
            }
            // A sound of no id plays nothing (`0x676170`); the hero's waits in its queue, a
            // creature's in each of its name's, and one of a name that none bears plays at once
            // as the line by name (`0x4A9730`).
            Act::Sound(sound) => {
                let Some((id, _)) = sounds
                    .as_ref()
                    .and_then(|sounds| sounds.named(&crate::talk::sound_name(&sound)))
                else {
                    continue;
                };
                let takers: Vec<Entity> = if moved.name == HERO {
                    bodies.iter().map(|(entity, _)| entity).collect()
                } else {
                    creatures
                        .iter()
                        .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                        .map(|(entity, ..)| entity)
                        .chain(dead_of(&moved.name))
                        .collect()
                };
                if takers.is_empty() {
                    lines.write(crate::scripts::ScriptLine(sound));
                    continue;
                }
                for entity in takers {
                    match queues.get_mut(entity) {
                        Ok(mut queue) => queue.0.push_back(Queued::Sound(id)),
                        Err(_) => queued.entry(entity).or_default().push(Queued::Sound(id)),
                    }
                }
                bevy::log::info!("npcs: the scripts play {sound} at {}'s turn", moved.name);
                continue;
            }
            // In the queue of the first creature of its second name in the world, the hero's for
            // `HERO`, its effect at its first name's creature as the record runs (`0x464BD0`,
            // #1890); made at once where the second is none.
            Act::Partikel { at, numbers } => {
                let find = |name: &str| {
                    if name == HERO {
                        bodies.iter().map(|(entity, _)| entity).next()
                    } else {
                        creatures
                            .iter()
                            .find(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                            .map(|(entity, ..)| entity)
                            .or_else(|| dead_of(name).first().copied())
                    }
                };
                let Some(taker) = find(&moved.name) else {
                    partikel_turn((&at, None, &numbers), &mut particles);
                    continue;
                };
                let step = Queued::Partikel {
                    caster: find(&at),
                    at,
                    numbers,
                };
                match queues.get_mut(taker) {
                    Ok(mut queue) => queue.0.push_back(step),
                    Err(_) => queued.entry(taker).or_default().push(step),
                }
                bevy::log::info!("npcs: a Partikel waits for {}'s turn", moved.name);
                continue;
            }
            // The hero's or a creature's in the world (`0x464BD0`), none else; under the mode at
            // its turn, in the queue of the first of its name.
            Act::Obj { object, open } => {
                let actor = if moved.name == HERO {
                    bodies.iter().map(|(entity, _)| entity).next()
                } else {
                    creatures
                        .iter()
                        .find(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                        .map(|(entity, ..)| entity)
                        .or_else(|| dead_of(&moved.name).first().copied())
                };
                let Some(actor) = actor else {
                    continue;
                };
                bevy::log::info!(
                    "npcs: {} {} the door of {object}{}",
                    moved.name,
                    if open { "opens" } else { "closes" },
                    if moved.queued { " in its turn" } else { "" }
                );
                if moved.queued {
                    let step = Queued::Obj { object, open };
                    match queues.get_mut(actor) {
                        Ok(mut queue) => queue.0.push_back(step),
                        Err(_) => queued.entry(actor).or_default().push(step),
                    }
                } else if let Some(states) = states.as_deref_mut() {
                    states.0.push(act_on(&object, open));
                }
                continue;
            }
            Act::Phase(whither) => {
                let cell = match &whither {
                    Whither::Cell(cell) => Some(*cell),
                    Whither::Creature(_) => None,
                };
                let to = match whither {
                    Whither::Cell((x, y, layer)) => {
                        crate::script_attacks::Phase::to_cell((x, y, layer), &heights)
                    }
                    Whither::Creature(None) => heroes
                        .iter()
                        .next()
                        .map(|at| crate::script_attacks::Phase::to(at.translation, None)),
                    Whither::Creature(Some(name)) => creatures
                        .iter()
                        .find(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                        .map(|(_, _, _, at, _, way, ..)| {
                            crate::script_attacks::Phase::to(
                                at.translation,
                                way.and_then(|way| way.level),
                            )
                        })
                        .or_else(|| {
                            dying
                                .iter()
                                .find(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                                .map(|(_, _, at, _, _, way, stashed, ..)| {
                                    let level = way
                                        .and_then(|way| way.level)
                                        .or_else(|| stashed.and_then(|stashed| stashed.way.level));
                                    crate::script_attacks::Phase::to(at.translation, level)
                                })
                        })
                        .or_else(|| {
                            object_at(&name)
                                .map(|(pos, level, _)| crate::script_attacks::Phase::to(pos, level))
                        }),
                };
                let Some(phase) = to else {
                    continue;
                };
                if let Some((entity, _, _, _, mind, ..)) = creatures
                    .iter()
                    .find(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                {
                    if moved.queued {
                        let step = Queued::Phase {
                            phase,
                            begun: false,
                        };
                        match queues.get_mut(entity) {
                            Ok(mut queue) => queue.0.push_back(step),
                            Err(_) => queued.entry(entity).or_default().push(step),
                        }
                    } else if mind.is_some_and(|mind| mind.thinks.deaf()) {
                        // Its order, the event `0x105`, which a deaf one drops (`0x52FDFE`).
                        bevy::log::info!("npcs: {} is deaf to the scripts' teleport", moved.name);
                        continue;
                    } else {
                        commands.entity(entity).insert(phase);
                    }
                    bevy::log::info!(
                        "npcs: the scripts teleport {}{}",
                        moved.name,
                        if moved.queued { " in its turn" } else { "" }
                    );
                } else if let Some(entity) = dead_of(&moved.name).first().copied() {
                    if moved.queued {
                        let step = Queued::Phase {
                            phase,
                            begun: false,
                        };
                        match queues.get_mut(entity) {
                            Ok(mut queue) => queue.0.push_back(step),
                            Err(_) => queued.entry(entity).or_default().push(step),
                        }
                    }
                } else if let Some((x, y, layer)) = cell {
                    // One away from the world goes there all the same, which its sector places
                    // as it comes in, as a `Teleport` puts it (#2448, #2470): the Underworld's
                    // quest 11 sends Valor's ghost from his throne to the hero. A cell of
                    // negative numbers is the cell `|c| − 1`, keeping `|layer|` (`0x522742`,
                    // `0x4A3E75`).
                    let unsigned = |c: i32| if c < 0 { -c - 1 } else { c };
                    let layer = if x < 0 && y < 0 {
                        layer.saturating_abs()
                    } else {
                        layer
                    };
                    if npcs.put_away(&moved.name, (unsigned(x), unsigned(y)), layer, None) {
                        bevy::log::info!(
                            "npcs: the scripts teleport {} to {},{}, away from the world",
                            moved.name,
                            unsigned(x),
                            unsigned(y)
                        );
                    }
                }
                continue;
            }
            Act::Cast { spell, ref at } => {
                // By the first creature of the name, at its target's creature, a member of its
                // group, the hero or a place, at once or at its turn (#1871).
                let named = |name: &str| {
                    creatures
                        .iter()
                        .find(|(_, named, ..)| named.is_some_and(|named| named.0 == name))
                        .map(|(entity, _, _, at, ..)| (entity, at.translation))
                };
                let hero = || {
                    bodies
                        .iter()
                        .next()
                        .map(|(entity, _)| entity)
                        .zip(heroes.iter().next().map(|at| at.translation))
                };
                let target = match at {
                    CastAt::Hero => hero(),
                    CastAt::Named(name) => named(name),
                    CastAt::Group(group) => creatures
                        .iter()
                        .find(|(_, _, _, _, mind, ..)| {
                            mind.as_ref()
                                .is_some_and(|mind| mind.group == Some(SCRIPT_GROUP | group))
                        })
                        .map(|(entity, _, _, at, ..)| (entity, at.translation)),
                    CastAt::Place(Whither::Cell((x, y, _))) => {
                        let centre = crate::paths::centre((*x, *y));
                        let height = heights.standing(centre.x, centre.y, None).unwrap_or(0.0);
                        Some((Entity::PLACEHOLDER, Vec3::new(centre.x, height, centre.y)))
                    }
                    CastAt::Place(Whither::Creature(None)) => {
                        hero().map(|(_, point)| (Entity::PLACEHOLDER, point))
                    }
                    CastAt::Place(Whither::Creature(Some(name))) => named(name)
                        .map(|(_, point)| (Entity::PLACEHOLDER, point))
                        .or_else(|| {
                            dying
                                .iter()
                                .find(|(_, named, ..)| named.is_some_and(|named| named.0 == *name))
                                .map(|(_, _, at, ..)| (Entity::PLACEHOLDER, at.translation))
                        })
                        .or_else(|| object_at(name).map(|(pos, ..)| (Entity::PLACEHOLDER, pos))),
                };
                let Some((target, point)) = target else {
                    continue;
                };
                let cast = crate::creature_casts::ScriptCast::new(spell, target, point);
                // A caster that the run makes comes in a later frame: its cast waits for it;
                // under anim mode a dead creature queues the step too (`0x5375C0`, `0x59A840`).
                let Some((caster, _)) = named(&moved.name) else {
                    if moved.queued {
                        if let Some(caster) = dead_of(&moved.name).first().copied() {
                            let step = Queued::Cast { cast, begun: false };
                            match queues.get_mut(caster) {
                                Ok(mut queue) => queue.0.push_back(step),
                                Err(_) => queued.entry(caster).or_default().push(step),
                            }
                        }
                    } else {
                        pending.wait(moved.name.clone(), cast);
                    }
                    continue;
                };
                let deaf = creatures.get(caster).is_ok_and(|(_, _, _, _, mind, ..)| {
                    mind.is_some_and(|mind| mind.thinks.deaf())
                });
                if moved.queued {
                    let step = Queued::Cast { cast, begun: false };
                    match queues.get_mut(caster) {
                        Ok(mut queue) => queue.0.push_back(step),
                        Err(_) => queued.entry(caster).or_default().push(step),
                    }
                } else if deaf {
                    // Its order, the event `0x105`, which a deaf one drops (`0x52FDFE`).
                    bevy::log::info!("npcs: {} is deaf to the scripts' cast", moved.name);
                    continue;
                } else {
                    commands.entity(caster).insert(cast);
                }
                bevy::log::info!(
                    "npcs: the scripts have {} cast {spell}{}",
                    moved.name,
                    if moved.queued { " in its turn" } else { "" }
                );
                continue;
            }
            Act::Morph(creature) => {
                let bearers: Vec<Entity> = creatures
                    .iter()
                    .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                    .map(|(entity, ..)| entity)
                    .chain(dead_of(&moved.name))
                    .collect();
                for entity in bearers {
                    let step = Queued::Morph {
                        name: moved.name.clone(),
                        creature,
                    };
                    match queues.get_mut(entity) {
                        Ok(mut queue) => queue.0.push_back(step),
                        Err(_) => queued.entry(entity).or_default().push(step),
                    }
                }
                continue;
            }
            // Made at the turn of the first creature of the name; where none bears it, it was
            // made at once.
            Act::Make(record) => {
                if let Some(entity) = creatures
                    .iter()
                    .find(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                    .map(|(entity, ..)| entity)
                    .or_else(|| dead_of(&moved.name).first().copied())
                {
                    let sparks = made_partikel(&record, &npcs.places);
                    let step = Queued::Make(record);
                    match queues.get_mut(entity) {
                        Ok(mut queue) => {
                            queue.0.push_back(step);
                            if let Some((at, numbers)) = sparks {
                                queue.0.push_back(Queued::Partikel {
                                    at,
                                    caster: None,
                                    numbers,
                                });
                            }
                        }
                        Err(_) => {
                            let steps = queued.entry(entity).or_default();
                            steps.push(step);
                            if let Some((at, numbers)) = sparks {
                                steps.push(Queued::Partikel {
                                    at,
                                    caster: None,
                                    numbers,
                                });
                            }
                        }
                    }
                    bevy::log::info!("npcs: the scripts make an object at {}'s turn", moved.name);
                }
                continue;
            }
            act @ (Act::Other(_) | Act::Call(_) | Act::Wait(..)) => {
                let bearers: Vec<Entity> = if moved.name == HERO {
                    bodies.iter().map(|(entity, _)| entity).collect()
                } else {
                    creatures
                        .iter()
                        .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
                        .map(|(entity, ..)| entity)
                        .chain(dead_of(&moved.name))
                        .collect()
                };
                for entity in bearers {
                    let step = match &act {
                        Act::Call(function) => Queued::Call(function.clone()),
                        Act::Other(kind) => Queued::Other(*kind),
                        Act::Wait(other, until) => Queued::Wait {
                            other: other.clone(),
                            until: *until,
                        },
                        _ => continue,
                    };
                    match queues.get_mut(entity) {
                        Ok(mut queue) => queue.0.push_back(step),
                        Err(_) => queued.entry(entity).or_default().push(step),
                    }
                }
                continue;
            }
        };
        // A creature's place: the hero's, or the first creature's of the name.
        let spot = match &whither {
            Whither::Cell((x, y, layer)) => {
                let floor = usize::try_from(*layer).ok().filter(|&f| f > 0);
                let level = floor.and_then(|floor| heights.on_floor((*x, *y), floor));
                Some((iso::ground(*x as f32 + 0.5, *y as f32 + 0.5), level, *layer))
            }
            Whither::Creature(None) => heroes.iter().next().map(|at| (at.translation, None, 1)),
            Whither::Creature(Some(name)) => creatures
                .iter()
                .find(|(_, named, ..)| named.is_some_and(|named| &named.0 == name))
                .map(|(_, _, _, at, _, way, ..)| (at.translation, way.and_then(|way| way.level), 1))
                .or_else(|| {
                    dying
                        .iter()
                        .find(|(_, named, ..)| named.is_some_and(|named| &named.0 == name))
                        .map(|(_, _, at, _, _, way, stashed, ..)| {
                            let level = way
                                .and_then(|way| way.level)
                                .or_else(|| stashed.and_then(|stashed| stashed.way.level));
                            (at.translation, level, 1)
                        })
                })
                .or_else(|| object_at(name).map(|(pos, level, _)| (pos, level, 1))),
        };
        let Some((to, level, layer)) = spot else {
            continue;
        };
        // The hero's own (#1280): under the mode a step of its queue, which it takes as a
        // creature does (seen: `annehmen2003`'s run, then its teleport); outside it, an
        // `NPC_Goto`'s walk at once, its teleport the scripts' own.
        if moved.name == HERO {
            let Ok((entity, mut body)) = bodies.single_mut() else {
                continue;
            };
            if moved.queued {
                let step = if walks {
                    Queued::Walk {
                        to,
                        onto: (layer > 0).then_some(level),
                        orders: 0,
                        noted: heroes.iter().next().map_or(to, |at| at.translation),
                        strolls,
                    }
                } else {
                    let arrival = match &whither {
                        Whither::Cell(_) => hero::Arrival::On(u8::try_from(layer).ok()),
                        Whither::Creature(_) => hero::Arrival::Nearest,
                    };
                    Queued::Land {
                        to,
                        arrival,
                        heading: turn,
                    }
                };
                match queues.get_mut(entity) {
                    Ok(mut queue) => queue.0.push_back(step),
                    Err(_) => queued.entry(entity).or_default().push(step),
                }
            } else if walks {
                match (layer > 0).then_some(level) {
                    Some(level) => body.send_onto(to, level),
                    None => body.send(to),
                }
            }
            bevy::log::info!(
                "npcs: the scripts {} the hero to {:?}{}",
                if walks { "send" } else { "put" },
                whither,
                if moved.queued { " in its turn" } else { "" }
            );
            continue;
        }
        let mut in_world = false;
        for (entity, _, _, mut transform, mind, way, _, _, layered, (_, own_horse, _, ridden)) in
            creatures
                .iter_mut()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
        {
            in_world = true;
            // Under the anim mode, a step of its queue, in its turn (#1220): a walk to a cell
            // of no floor onto the creature's own level (`0x49E210`; docs/decisions/netscript.md,
            // "Queue's walk onto the level it sets out on"), a teleport's floor 0 the ground.
            if moved.queued {
                let step = if walks {
                    Queued::Walk {
                        to,
                        onto: (layer > 0).then_some(level),
                        orders: 0,
                        noted: transform.translation,
                        strolls,
                    }
                } else {
                    Queued::Put {
                        to,
                        level,
                        heading: turn,
                    }
                };
                match queues.get_mut(entity) {
                    Ok(mut queue) => queue.0.push_back(step),
                    Err(_) => queued.entry(entity).or_default().push(step),
                }
                continue;
            }
            // Outside the mode the walk is the event 4, which a deaf one drops (`0x52EE6B`;
            // docs/re/ai.md, "The bit `0x10` of `+0x200`").
            if walks && mind.as_ref().is_some_and(|mind| mind.thinks.deaf()) {
                bevy::log::info!("npcs: {} is deaf to the scripts' walk", moved.name);
                continue;
            }
            if walks {
                // Runs by default and walks only with tag `0x66` (`strolls`, `0x49E210`), to a
                // cell of the floor 0 onto its own level as the record runs (#2481).
                let from = way.as_ref().and_then(|way| way.level);
                let onto = if layer > 0 { level } else { from };
                let walk = if strolls {
                    Walk::to(to, from, mind.as_ref().map_or(0.0, |mind| mind.speed))
                } else {
                    Walk::run(to, from, mind.as_ref().map_or(0.0, |mind| mind.run))
                };
                commands.entity(entity).insert(walk.onto(onto).idle());
            } else {
                // Lands directly on the cell (docs/decisions/netscript.md, "Creatures' script
                // teleports land on their cell"), refusing dungeon cells for a player-owned or
                // hero-ridden horse (`0x4921BE`–`0x49225B`; docs/re/horses.md, "Saves, loads and
                // teleports").
                let player_horse =
                    own_horse || ridden.is_some_and(|ridden| bodies.contains(ridden.rider));
                if player_horse
                    && dungeons
                        .as_deref()
                        .is_some_and(|dungeons| dungeons.holds(to.x, to.z))
                {
                    bevy::log::info!(
                        "npcs: script Teleport of {} refused: dungeon cell for player horse",
                        moved.name
                    );
                    continue;
                }
                let mut at = to;
                if let Some(y) = heights.standing(at.x, at.z, level) {
                    at.y = y;
                }
                transform.translation = at;
                if let Some(degrees) = turn {
                    transform.rotation = hero::facing(heading(f32::from(degrees)));
                }
                if let Some(mut way) = way {
                    way.level = level;
                }
                if let Some(mut layered) = layered {
                    *layered = buildings::Layered::at(&heights, at.x, at.z, level);
                }
                // Its next step tested (`0x492267`).
                commands.entity(entity).remove::<Walk>().insert(JustPlaced);
            }
        }
        // Under anim mode a dead creature queues `NPC_Goto` and `Teleport` too (`0x5375C0`,
        // `0x59A840`).
        if moved.queued {
            for (entity, _, transform, ..) in dying
                .iter()
                .filter(|(_, named, ..)| named.is_some_and(|named| named.0 == moved.name))
            {
                in_world = true;
                let step = if walks {
                    Queued::Walk {
                        to,
                        onto: (layer > 0).then_some(level),
                        orders: 0,
                        noted: transform.translation,
                        strolls,
                    }
                } else {
                    Queued::Put {
                        to,
                        level,
                        heading: turn,
                    }
                };
                match queues.get_mut(entity) {
                    Ok(mut queue) => queue.0.push_back(step),
                    Err(_) => queued.entry(entity).or_default().push(step),
                }
            }
        }
        // A teleport of one away from the world puts it there all the same, which its sector
        // places as it comes in (#2448): Prince Valor into Tyr-Fasul's fortress, quest 54.
        let away = !in_world
            && !walks
            && npcs.put_away(&moved.name, paths::cell_of(to.x, to.z), layer, turn);
        bevy::log::info!(
            "npcs: the scripts {} {} to {:?}{}{}",
            if walks { "send" } else { "put" },
            moved.name,
            whither,
            if moved.queued { " in its turn" } else { "" },
            if away { ", away from the world" } else { "" }
        );
    }
    for (entity, steps) in queued {
        commands.entity(entity).insert(ScriptQueue(steps.into()));
    }
}

/// Carries out the scripts' `GroupGoto` orders (`74`, `0x49FC50`; docs/re/netscript.md,
/// "`GroupGoto`") collected by [`script_records`], running after `place` so same-batch
/// `CreateNPC` members have joined `groups::Lists`.
pub(super) fn group_gotos(world: &mut bevy::prelude::World) {
    let orders = {
        let Some(mut pending) = world.get_resource_mut::<PendingGroupGotos>() else {
            return;
        };
        if pending.0.is_empty() {
            return;
        }
        std::mem::take(&mut pending.0)
    };
    let mut dice = world.remove_resource::<GroupGotoDice>().unwrap_or_default();
    for order in orders {
        let Some(members) = world
            .get_resource::<crate::groups::Lists>()
            .map(|lists| lists.members(order.group).to_vec())
        else {
            continue;
        };
        if members.is_empty() {
            continue;
        }
        // `0x49FDC8`–`0x49FDDE`: groups past 1,000 members clear their list and move nobody.
        if members.len() > GROUP_GOTO_CAP {
            if let Some(mut lists) = world.get_resource_mut::<crate::groups::Lists>() {
                lists.clear(order.group);
            }
            bevy::log::warn!(
                "npcs: GroupGoto cleared group {} with {} members (cap {})",
                order.group & !SCRIPT_GROUP,
                members.len(),
                GROUP_GOTO_CAP
            );
            continue;
        }
        if order.teleport {
            if let Some((wx, wz, explicit_floor)) = order.target {
                group_goto_teleport(world, &members, (wx, wz), explicit_floor);
            }
        } else if let Some((wx, wz, explicit_floor)) = order.target {
            group_goto_walk(world, &members, (wx, wz), explicit_floor, &mut dice.0);
        }
        // `0x4A0107`–`0x4A01BD`: tag `0x8A` spawns `FX_GENERIC` (`856`) variant 1 in
        // `0x000080FF` at each member (docs/re/effects.md, "The generic system's flashes").
        if order.fx {
            for &member in &members {
                let Some(at) = world
                    .get::<Transform>(member)
                    .map(|transform| transform.translation)
                else {
                    continue;
                };
                if let Some(burst) = opensacred_rules::particles::generic_ring(
                    opensacred_rules::particles::RISING_RING,
                    GROUP_GOTO_FX_COLOUR,
                    &mut dice.0,
                ) {
                    crate::puffs::spawn_in(world, burst, at, crate::puffs::On::LayerOf(member));
                }
            }
        }
        bevy::log::info!(
            "npcs: GroupGoto {} group {} ({} members)",
            if order.teleport { "teleports" } else { "sends" },
            order.group & !SCRIPT_GROUP,
            members.len()
        );
    }
    world.insert_resource(dice);
}

/// Walk-mode `GroupGoto` (`0x7B` absent, `0x49FF40`–`0x4A00FF`): sends member `0` to `(wx, wz)`
/// and `i >= 1` to isometric ring offsets, always running, capturing member 0's floor when
/// `explicit_floor` is `None`, and mirroring `cCreature::receive` event `4` (`0x52EE60`–
/// `0x52F19A`).
fn group_goto_walk(
    world: &mut bevy::prelude::World,
    members: &[Entity],
    (wx, wz): (f32, f32),
    explicit_floor: Option<i32>,
    rng: &mut opensacred_rules::spawning::Rng,
) {
    let mut captured_floor: Level = None;
    let mut floor_captured = false;
    for (index, &member) in members.iter().enumerate() {
        if world.get_entity(member).is_err()
            || world.get::<hero::Body>(member).is_some()
            || world.get::<ObjectName>(member).is_some()
        {
            continue;
        }
        // `0x49FFF6`: when `floor < 0` (`0x04` literal / `DefPos`), the first member's floor is
        // written back to the shared local and reused for all later members.
        if explicit_floor.is_none() && !floor_captured {
            captured_floor = world
                .get::<crowd::InTheWay>(member)
                .map(|way| way.level)
                .or_else(|| {
                    world
                        .get::<Stashed>(member)
                        .map(|stashed| stashed.way.level)
                })
                .flatten();
            floor_captured = true;
        }
        let deg = if index == 0 { 0 } else { rng.below(360) };
        let [tx, tz] = group_goto_walk_point([wx, wz], index, deg);
        // `0x52E62B` (dead) and `0x52EE6B` (deaf): drop event 4.
        if world.get::<Dies>(member).is_some()
            || world
                .get::<ai::Mind>(member)
                .is_some_and(|mind| mind.thinks.deaf())
        {
            continue;
        }
        // `0x52EF87`–`0x52EFE9`: a mounted rider forwards event 4 to its mount.
        let mover = world
            .get::<crate::riding::Seat>(member)
            .and_then(crate::riding::Seat::ridden)
            .unwrap_or(member);
        if mover != member
            && (world.get_entity(mover).is_err()
                || world.get::<Dies>(mover).is_some()
                || world
                    .get::<ai::Mind>(mover)
                    .is_some_and(|mind| mind.thinks.deaf()))
        {
            continue;
        }
        let Some(here) = world
            .get::<Transform>(mover)
            .map(|transform| transform.translation)
        else {
            continue;
        };
        let from_level = world
            .get::<crowd::InTheWay>(mover)
            .and_then(|way| way.level);
        let walking = world.get::<Walk>(mover).is_some();
        let is_horse = world.get::<crate::riding::Horse>(mover).is_some()
            || world
                .get::<ai::Mind>(mover)
                .is_some_and(|mind| mind.class == 4);
        let run_speed = world.get::<ai::Mind>(mover).map_or(0.0, |mind| mind.run);
        // `0x52F03F`–`0x52F074`: a horse drops a point within `< 60` along both axes.
        if is_horse && group_goto_close_turn(tx - here.x, tz - here.z, true) {
            continue;
        }
        // `0x52F07A`–`0x52F0E9`: a standing creature within `< 30` along each axis turns in place
        // toward `(tx, tz)` without walking.
        if !walking && group_goto_close_turn(tx - here.x, tz - here.z, false) {
            if let Some(dir) = Vec3::new(tx - here.x, 0.0, tz - here.z).try_normalize()
                && let Ok(mut entity) = world.get_entity_mut(mover)
                && let Some(mut transform) = entity.get_mut::<Transform>()
            {
                transform.rotation = hero::facing(dir);
            }
            continue;
        }
        let (onto, y) = match world.get_resource::<Heights>() {
            Some(heights) => {
                let onto = match explicit_floor {
                    Some(floor) => usize::try_from(floor)
                        .ok()
                        .filter(|&floor| floor > 0)
                        .and_then(|floor| heights.on_floor(paths::cell_of(tx, tz), floor)),
                    None => captured_floor,
                };
                let y = heights.standing(tx, tz, onto).unwrap_or(here.y);
                (onto, y)
            }
            None => (captured_floor, here.y),
        };
        let to = Vec3::new(tx, y, tz);
        if let Ok(mut entity) = world.get_entity_mut(mover) {
            // `0x52F13D`: event 4 sets AI state 2 (interrupting idle or combat) while leaving
            // `ScriptQueue` and `home` untouched.
            if let Some(mut mind) = entity.get_mut::<ai::Mind>() {
                mind.stop();
            }
            entity.insert(Walk::run(to, from_level, run_speed).onto(onto).idle());
        }
    }
}

/// Teleport-mode `GroupGoto` (`0x7B`, `0x49FE64`–`0x49FF3B`): places member `i` onto its 3-wide
/// grid slot or 5 × 5 fallback cell via `sdk_ENGINE_TP` semantics, syncing followers and mounts
/// and stamping fog explored.
fn group_goto_teleport(
    world: &mut bevy::prelude::World,
    members: &[Entity],
    (wx, wz): (f32, f32),
    explicit_floor: Option<i32>,
) {
    let floor_num = usize::try_from(explicit_floor.unwrap_or(0))
        .ok()
        .filter(|&floor| floor > 0);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "world coordinate divided by CELL fits easily in i32"
    )]
    let center = (
        (wx / iso::CELL).trunc() as i32,
        (wz / iso::CELL).trunc() as i32,
    );
    for (index, &member) in members.iter().enumerate() {
        if world.get_entity(member).is_err()
            || world.get::<hero::Body>(member).is_some()
            || world.get::<ObjectName>(member).is_some()
        {
            continue;
        }
        // `sdk_ENGINE_TP` (`0x54D9D0`) delegates a mounted rider to its mount.
        let mover = world
            .get::<crate::riding::Seat>(member)
            .and_then(crate::riding::Seat::ridden)
            .unwrap_or(member);
        if world.get_entity(mover).is_err() {
            continue;
        }
        let player_horse = world.get::<crate::riding::OwnHorse>(mover).is_some()
            || world
                .get::<crate::riding::Ridden>(mover)
                .is_some_and(|ridden| world.get::<hero::Body>(ridden.rider).is_some());
        let landed = group_goto_teleport_cell(center, index, |cell| {
            if let Some(heights) = world.get_resource::<Heights>()
                && heights.loaded(cell)
            {
                let level = floor_num.and_then(|floor| heights.on_floor(cell, floor));
                if floor_num.is_some() && level.is_none() {
                    return false;
                }
                if !heights.walkable_on(cell, level) {
                    return false;
                }
            }
            if player_horse {
                let point = iso::ground(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5);
                if world
                    .get_resource::<daynight::Dungeons>()
                    .is_some_and(|dungeons| dungeons.holds(point.x, point.z))
                {
                    return false;
                }
            }
            true
        });
        let Some(cell) = landed else {
            continue;
        };
        let (at, level, layered) = match world.get_resource::<Heights>() {
            Some(heights) => {
                let level = floor_num.and_then(|floor| heights.on_floor(cell, floor));
                let mut at = iso::ground(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5);
                if let Some(y) = heights.standing(at.x, at.z, level) {
                    at.y = y;
                }
                let layered = buildings::Layered::at(heights, at.x, at.z, level);
                (at, level, Some(layered))
            }
            None => (
                iso::ground(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5),
                None,
                None,
            ),
        };
        let mut rotation = Quat::IDENTITY;
        if let Ok(mut entity) = world.get_entity_mut(mover) {
            if let Some(mut transform) = entity.get_mut::<Transform>() {
                transform.translation = at;
                rotation = transform.rotation;
            }
            if let Some(mut way) = entity.get_mut::<crowd::InTheWay>() {
                way.level = level;
            }
            if let (Some(layered), Some(mut current)) =
                (layered, entity.get_mut::<buildings::Layered>())
            {
                *current = layered;
            }
            if let Some(mut mind) = entity.get_mut::<ai::Mind>() {
                mind.stop();
            }
            entity.remove::<Walk>().insert(JustPlaced);
        }
        // `0x5997C0`: `sdk_ENGINE_TP` stamps fog explored about the landing cell.
        if world.contains_resource::<crate::explored::Land>() {
            world.resource_scope(
                |world, mut land: bevy::prelude::Mut<crate::explored::Land>| {
                    crate::explored::stamp_about(
                        &mut land,
                        cell,
                        world.get_resource::<daynight::Clock>(),
                        world.get_resource::<daynight::Dungeons>(),
                    );
                },
            );
        }
        sync_teleported_party(world, mover, at, rotation, level);
    }
}

/// Carries out the scripts' `SetObjState`s (`0x48AE90`, #952): each names an object, whose
/// trigger it bars or unbars and opens or closes, its doors in the world turning with it. The
/// state goes to the trigger by the object's name whether the object is in the world or gone
/// with its sector, and the next object made under that name takes it
/// (docs/decisions/netscript.md, "Object states kept for a gone object's name"). A state of
/// the tag `0x3C` signals the FX objects of the name (`0x48B8C4`; `forge_elements`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources, queries and message writers as arguments"
)]
pub(super) fn script_states(
    mut commands: Commands,
    states: Option<ResMut<crate::scripts::ObjStates>>,
    mut signals: MessageWriter<crate::forge_elements::Signal>,
    mut npcs: ResMut<Npcs>,
    mut heights: ResMut<Heights>,
    doors: Query<(Entity, &Door)>,
    containers: Query<(Entity, &crate::containers::Container)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    speed: Option<Res<hero::GameSpeed>>,
    (mut sounds, settings, mut dice): (
        MessageWriter<sfx::Play>,
        Option<Res<crate::settings::Settings>>,
        bevy::prelude::Local<Option<crate::spawning::Rng>>,
    ),
) {
    let Some(mut states) = states else {
        return;
    };
    for state in std::mem::take(&mut states.0) {
        if state.signal {
            signals.write(crate::forge_elements::Signal(state.name.clone()));
        }
        // A `SetTriggerState` names a registered trigger (`+0x765C`, `0x4968A0`, #2450), a
        // `SetObjState` its object.
        let trigger = if state.trigger {
            npcs.registered
                .contains(&state.name)
                .then(|| state.name.clone())
        } else {
            npcs.named.get(&state.name).cloned()
        };
        let Some(trigger) = trigger else {
            if state.barred.is_none() && state.open.is_none() {
                continue;
            }
            if !state.trigger {
                // Keep the first pending state for an object not yet registered (`0x48AE90`,
                // `this+0x7520`; docs/decisions/netscript.md, "Object states kept for a gone
                // object's name").
                npcs.pending_obj_states
                    .entry(state.name.clone())
                    .or_insert((state.barred, state.open));
                bevy::log::debug!(
                    "npcs: kept pending SetObjState of {} (barred {:?}, open {:?})",
                    state.name,
                    state.barred,
                    state.open
                );
            } else {
                bevy::log::debug!(
                    "npcs: SetTriggerState of {}, which names no trigger",
                    state.name
                );
            }
            continue;
        };
        // Every `SetObjState` targeting a live palisade gate (`5676..=5679`) with a trigger sets
        // trigger flag `0x04` and clears `0x08` (`0x48B079`), arming the 1,000 ms `0x4000` latch
        // on subsequent bit-0 state changes (`0x415F00`, `0x416280`).
        if !state.trigger
            && doors.iter().any(|(_, door)| {
                door.trigger.as_deref() == Some(trigger.as_str())
                    && PALISADE_GATES.contains(&door.kind)
            })
        {
            npcs.latching.insert(trigger.clone());
        }
        if state.barred.is_none() && state.open.is_none() {
            continue;
        }
        bevy::log::info!(
            "npcs: the scripts set {}'s trigger {trigger}: barred {:?}, open {:?}",
            state.name,
            state.barred,
            state.open
        );
        match state.barred {
            Some(true) => {
                npcs.locked.insert(trigger.clone());
            }
            Some(false) => {
                npcs.locked.remove(&trigger);
            }
            None => {}
        }
        let Some(open) = state.open else {
            continue;
        };
        // `SetTriggerState` (`0x4968A0`) resets `cur_state` via `0x416280` before calling
        // `0x415F00(target, 1)`: when closed (`bit 0 == 0`), passing `0x4000` clears the latch
        // without re-arming it.
        if state.trigger && !npcs.opened.contains(&trigger) {
            npcs.latched.remove(&trigger);
        }
        let mut turned = false;
        for (entity, door) in &doors {
            if door.trigger.as_deref() == Some(trigger.as_str()) {
                commands.entity(entity).insert(Swing::by_script(open));
                turned = true;
            }
        }
        if !turned {
            // Scripted `SetObjState` / `SetTriggerState` on a container plays its open or close
            // clip and `0x695800` sound (`0x48AE90`, `0x48B278`, `0x4968A0`).
            let quiet = crate::settings::low_sound(settings.as_deref());
            let play_speed = speed.as_deref().map_or(1.0, |speed| speed.0);
            let rng = dice.get_or_insert_with(|| crate::seed::dice(0x6958));
            for (entity, container) in &containers {
                if container.trigger() != Some(trigger.as_str()) {
                    continue;
                }
                if let Some((clip, player)) = container.clip(open)
                    && let Ok((mut player, mut transitions)) = players.get_mut(player)
                {
                    transitions
                        .play(&mut player, clip, Duration::ZERO)
                        .set_speed(play_speed);
                }
                if !quiet
                    && let Some(sound) =
                        crate::containers::sound(container.kind(), open, rng.below(2) == 0)
                {
                    sounds.write(sfx::Play {
                        sound,
                        at: Some(entity),
                        rate: (0.45, sfx::Roll::Tenths),
                    });
                }
            }
            if !npcs.latched.contains_key(&trigger) {
                let was_open = npcs.opened.contains(&trigger);
                open_trigger(&mut npcs, &mut heights, &trigger, open);
                if was_open != open && npcs.latching.contains(&trigger) {
                    npcs.latched.insert(trigger, LATCH_SECONDS);
                }
            }
        }
    }
}

/// An NPC that `ai` puts at a place on a level at once, as the client puts the townsfolk far from
/// the hero into a house at dusk (`0x54D9D0`).
#[derive(Component)]
pub struct PutAt {
    pub at: Vec3,
    pub level: Level,
}

/// Puts each NPC that `ai` sends somewhere at once there ([`put_now`]), skipping still water
/// creatures (`minds::Mind::still`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their components"
)]
pub(super) fn put(
    mut commands: Commands,
    heights: Res<Heights>,
    mut npcs: Query<(
        (Entity, &PutAt, Option<&ai::Mind>),
        (
            &mut Transform,
            &mut crowd::InTheWay,
            &mut buildings::Layered,
        ),
    )>,
) {
    for ((entity, put, mind), (mut transform, mut way, mut layered)) in &mut npcs {
        if mind.is_none_or(|mind| !mind.still) {
            put_now(
                &heights,
                (&mut transform, &mut way, &mut layered),
                put.at,
                put.level,
            );
        }
        commands.entity(entity).remove::<PutAt>();
    }
}

/// Puts a creature at `at` on `level` at once, as `sdk_ENGINE_TP` moves one: its place on its
/// level's heights, its level and its layer.
pub fn put_now(
    heights: &Heights,
    (transform, way, layered): (
        &mut Transform,
        &mut crowd::InTheWay,
        &mut bevy::prelude::Mut<buildings::Layered>,
    ),
    mut at: Vec3,
    level: Level,
) {
    if let Some(y) = heights.standing(at.x, at.z, level) {
        at.y = y;
    }
    transform.translation = at;
    way.level = level;
    layered.set_if_neq(buildings::Layered::at(heights, at.x, at.z, level));
}

#[cfg(test)]
mod tests {
    use opensacred_data::netscript::{Body, Operand, Record, Value};

    use super::*;

    #[test]
    fn script_teleport_blocks_dungeon_cells_for_player_owned_or_ridden_horses() {
        // docs/re/horses.md, "Saves, loads and teleports" (`0x4921BE`–`0x49225B`): script
        // `Teleport` (both immediate and queued) refuses dungeon cells for `OwnHorse` or
        // hero-`Ridden` mounts while allowing outdoor teleports and ordinary NPC dungeon teleports.
        let dungeon_cell = (100_u32, 10_u32); // sector (1, 0)
        let outdoor_cell = (10_u32, 10_u32); // sector (0, 0)
        let dungeon_at = iso::ground(dungeon_cell.0 as f32 + 0.5, dungeon_cell.1 as f32 + 0.5);
        let outdoor_at = iso::ground(outdoor_cell.0 as f32 + 0.5, outdoor_cell.1 as f32 + 0.5);
        let start = iso::ground(5.5, 5.5);

        let make_app = || {
            let mut app = App::new();
            app.add_plugins(bevy::prelude::MinimalPlugins)
                .insert_resource(Npcs::bare(&[]))
                .insert_resource(Heights::default())
                .insert_resource(Streamer::empty(std::sync::Arc::new(
                    crate::sectors::Shared {
                        assets: std::path::PathBuf::new(),
                        world: opensacred_data::world::World {
                            sectors: Vec::new(),
                            sheets: Vec::new(),
                            atlases: Vec::new(),
                            assembled_from: Vec::new(),
                        },
                        sprites: opensacred_data::world::Sprites {
                            sprites: Vec::new(),
                        },
                        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                        shadows: None,
                    },
                )))
                .insert_resource(crate::daynight::Dungeons::with_sectors([
                    crate::music::sector_of(dungeon_at.x, dungeon_at.z),
                ]))
                .init_resource::<AreaChanges>()
                .init_resource::<Morphs>()
                .init_resource::<ScriptAttacks>()
                .init_resource::<crate::creature_casts::PendingCasts>()
                .init_resource::<fight::Experience>()
                .init_resource::<crate::scripts::WorldRecords>()
                .init_resource::<WorldTick>()
                .add_message::<crate::scripts::ScriptLine>()
                .add_message::<crate::pickup::Taken>()
                .add_message::<sfx::Play>()
                .add_systems(Update, (script_records, take_steps).chain());
            app
        };

        let tp_record = |name: &str, cell: (u32, u32)| Record {
            kind: TELEPORT,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x01,
                    value: Value::Str(name.to_owned()),
                },
                Operand {
                    tag: 0x04,
                    value: Value::I32x3([
                        i32::try_from(cell.0).unwrap(),
                        i32::try_from(cell.1).unwrap(),
                        0,
                    ]),
                },
            ]),
        };

        // 1. Immediate `script_records`: dungeon blocks `OwnHorse` and hero-`Ridden`, allows NPC;
        //    outdoor allows both horses.
        let mut app = make_app();
        let hero = app
            .world_mut()
            .spawn((hero::Body::standing(), Transform::from_translation(start)))
            .id();
        let own = app
            .world_mut()
            .spawn((
                ScriptName("own".into()),
                Transform::from_translation(start),
                crate::riding::OwnHorse,
            ))
            .id();
        let ridden = app
            .world_mut()
            .spawn((
                ScriptName("ridden".into()),
                Transform::from_translation(start),
                crate::riding::Ridden::by(hero, None),
            ))
            .id();
        let npc = app
            .world_mut()
            .spawn((ScriptName("npc".into()), Transform::from_translation(start)))
            .id();
        app.world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![
            tp_record("own", dungeon_cell),
            tp_record("ridden", dungeon_cell),
            tp_record("npc", dungeon_cell),
        ];
        app.update();
        assert_eq!(
            app.world().get::<Transform>(own).unwrap().translation,
            start
        );
        assert_eq!(
            app.world().get::<Transform>(ridden).unwrap().translation,
            start
        );
        assert_eq!(
            app.world().get::<Transform>(npc).unwrap().translation,
            dungeon_at
        );
        // Outdoor teleport succeeds for both `OwnHorse` and hero-`Ridden`.
        app.world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![
            tp_record("own", outdoor_cell),
            tp_record("ridden", outdoor_cell),
        ];
        app.update();
        assert_eq!(
            app.world().get::<Transform>(own).unwrap().translation,
            outdoor_at
        );
        assert_eq!(
            app.world().get::<Transform>(ridden).unwrap().translation,
            outdoor_at
        );

        // 2. Queued `take_steps` (`Queued::Put`): dungeon blocks `OwnHorse` and hero-`Ridden`,
        //    allows ordinary NPC.
        let mut app = make_app();
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        let hero = app
            .world_mut()
            .spawn((hero::Body::standing(), Transform::from_translation(start)))
            .id();
        let own = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                crate::riding::OwnHorse,
                ScriptQueue(std::collections::VecDeque::from([Queued::Put {
                    to: dungeon_at,
                    level: None,
                    heading: None,
                }])),
            ))
            .id();
        let ridden = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                crate::riding::Ridden::by(hero, None),
                ScriptQueue(std::collections::VecDeque::from([Queued::Put {
                    to: dungeon_at,
                    level: None,
                    heading: None,
                }])),
            ))
            .id();
        let npc = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                ScriptQueue(std::collections::VecDeque::from([Queued::Put {
                    to: dungeon_at,
                    level: None,
                    heading: None,
                }])),
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Transform>(own).unwrap().translation,
            start
        );
        assert_eq!(
            app.world().get::<Transform>(ridden).unwrap().translation,
            start
        );
        assert_eq!(
            app.world().get::<Transform>(npc).unwrap().translation,
            dungeon_at
        );
    }

    #[test]
    fn script_records_checks_backpack_room_before_consuming_key() {
        let filler = || opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item: 5171,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let run_case = |pack: crate::pickup::Pack| {
            let mut npcs = Npcs::bare(&[]);
            npcs.makers.items.insert(
                9014,
                opensacred_data::tables::Item {
                    slot: 9014,
                    kind: 34,
                    class: 1,
                    subclass: 8,
                    name: "key.grn".into(),
                    texture: 0,
                    sprite: 0,
                    byte_03: 0,
                    words_08: [0; 2],
                    words_14: [0, 0, 0, 0, 0, 0, u32::from(KEY) << 16, 0],
                    bytes_34: [0; 3],
                    byte_57: 0,
                    words_58: [0; 10],
                },
            );
            npcs.makers
                .models
                .insert("KEY.GRN".to_owned(), "models/key.glb".to_owned());

            let mut app = App::new();
            app.add_plugins(bevy::prelude::MinimalPlugins)
                .insert_resource(npcs)
                .insert_resource(Heights::default())
                .insert_resource(Streamer::empty(std::sync::Arc::new(
                    crate::sectors::Shared {
                        assets: std::path::PathBuf::new(),
                        world: opensacred_data::world::World {
                            sectors: Vec::new(),
                            sheets: Vec::new(),
                            atlases: Vec::new(),
                            assembled_from: Vec::new(),
                        },
                        sprites: opensacred_data::world::Sprites {
                            sprites: Vec::new(),
                        },
                        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                        shadows: None,
                    },
                )))
                .insert_resource(crate::drops::Tables::of_items(&[(9014, KEY, 0)]))
                .insert_resource(pack)
                .init_resource::<AreaChanges>()
                .init_resource::<Morphs>()
                .init_resource::<ScriptAttacks>()
                .init_resource::<crate::creature_casts::PendingCasts>()
                .init_resource::<fight::Experience>()
                .init_resource::<crate::scripts::WorldRecords>()
                .init_resource::<WorldTick>()
                .add_message::<crate::scripts::ScriptLine>()
                .add_message::<crate::pickup::Taken>()
                .add_message::<sfx::Play>()
                .add_systems(Update, script_records);

            app.world_mut()
                .resource_mut::<crate::scripts::WorldRecords>()
                .0 = vec![Record {
                kind: CREATE_OBJ,
                body: Body::Operands(vec![
                    Operand {
                        tag: 0x01,
                        value: Value::Str("quest_key".into()),
                    },
                    Operand {
                        tag: 0x02,
                        value: Value::I32(9014),
                    },
                    Operand {
                        tag: 0x04,
                        value: Value::I32x3([10, 10, 0]),
                    },
                    Operand {
                        tag: TO_PACK,
                        value: Value::Marker,
                    },
                ]),
            }];
            app.update();
            let taken = app.world().resource::<Npcs>().taken.contains(&0);
            let grid_len = app
                .world()
                .resource::<crate::pickup::Pack>()
                .grid
                .items
                .len();
            (taken, grid_len)
        };

        // Full backpack: key is NOT consumed into `npcs.taken` (stays in world).
        let mut full = crate::pickup::Pack::default();
        while full.take(filler(), (1, 1)) {}
        let full_count = full.grid.items.len();
        assert_eq!(run_case(full), (false, full_count));

        // Backpack with a free 1×1 cell: key IS consumed into `npcs.taken` without occupying a
        // grid cell.
        let mut spare = crate::pickup::Pack::default();
        assert!(spare.take(filler(), (1, 1)));
        assert_eq!(run_case(spare), (true, 1));
    }

    #[test]
    fn group_goto_walks_teleports_spawns_fx_and_enforces_cap() {
        // docs/re/netscript.md, "`GroupGoto`" (`74`, `0x49FC50`): immediate execution even inside
        // `SetAnimMode`, walk-mode spread/run/close-turn/dead/deaf/combat-stop/floor-capture,
        // `CPOS:HERO` explicit floor, mounted-rider delegation, teleport-mode (`0x7B`) 3-wide grid
        // + 5×5 fallback + explored stamp + follower sync, `0x8A` ring burst, and `> 1000` cap.
        let build = |heights: Heights| {
            let mut app = App::new();
            app.add_plugins((bevy::prelude::MinimalPlugins, crate::groups::GroupsPlugin))
                .insert_resource(Npcs::bare(&[]))
                .insert_resource(heights)
                .insert_resource(Streamer::empty(std::sync::Arc::new(
                    crate::sectors::Shared {
                        assets: std::path::PathBuf::new(),
                        world: opensacred_data::world::World {
                            sectors: Vec::new(),
                            sheets: Vec::new(),
                            atlases: Vec::new(),
                            assembled_from: Vec::new(),
                        },
                        sprites: opensacred_data::world::Sprites {
                            sprites: Vec::new(),
                        },
                        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                        shadows: None,
                    },
                )))
                .init_resource::<AreaChanges>()
                .init_resource::<Morphs>()
                .init_resource::<ScriptAttacks>()
                .init_resource::<PendingGroupGotos>()
                .init_resource::<crate::creature_casts::PendingCasts>()
                .init_resource::<crate::explored::Land>()
                .init_resource::<fight::Experience>()
                .init_resource::<crate::scripts::WorldRecords>()
                .init_resource::<WorldTick>()
                .add_message::<crate::scripts::ScriptLine>()
                .add_message::<crate::pickup::Taken>()
                .add_message::<sfx::Play>()
                .add_systems(Update, (script_records, group_gotos).chain());
            app
        };

        // 1. Walk mode inside `SetAnimMode` (must execute immediately, never queue):
        //    member 0 exact target, member 1 spread offset, dead & deaf skipped, close member
        //    turns in place, fighting member stopped, home & ScriptQueue preserved, `0x66` ignored.
        let mut app = build(Heights::row(&[0x40; 30]));
        let group = SCRIPT_GROUP | 1002;
        let spawn_guard = |app: &mut App, pos: Vec3| {
            let mut mind =
                ai::Mind::new(pos, 0, (false, false), Some(group), [70.0, 180.0], (280, 7));
            mind.home = minds::Spot::new(pos.x, pos.z);
            let layered =
                buildings::Layered::at(app.world().resource::<Heights>(), pos.x, pos.z, None);
            app.world_mut()
                .spawn((
                    Transform::from_translation(pos),
                    mind,
                    crowd::InTheWay::object(None),
                    layered,
                    crate::groups::Listed::default(),
                ))
                .id()
        };
        let g0 = spawn_guard(&mut app, iso::ground(1.5, 0.5));
        let g1 = spawn_guard(&mut app, iso::ground(2.5, 0.5));
        let g_dead = spawn_guard(&mut app, iso::ground(3.5, 0.5));
        app.world_mut().entity_mut(g_dead).insert(Dies::fallen());
        let g_deaf = spawn_guard(&mut app, iso::ground(4.5, 0.5));
        app.world_mut()
            .get_mut::<ai::Mind>(g_deaf)
            .unwrap()
            .waits(true, false);
        // Member 0 fighting + holding a ScriptQueue: combat stops, queue and home stay intact.
        app.world_mut()
            .get_mut::<ai::Mind>(g0)
            .unwrap()
            .send_at_hero();
        app.world_mut()
            .entity_mut(g0)
            .insert(ScriptQueue::non_empty());

        let target_cell = (20_i32, 0_i32);
        let target_pt = iso::ground(target_cell.0 as f32 + 0.5, target_cell.1 as f32 + 0.5);
        app.world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![
            Record {
                kind: SET_ANIM_MODE,
                body: Body::Operands(Vec::new()),
            },
            Record {
                kind: GROUP_GOTO,
                body: Body::Operands(vec![
                    Operand {
                        tag: 0x11,
                        value: Value::I32(1002),
                    },
                    Operand {
                        tag: 0x04,
                        value: Value::I32x3([target_cell.0, target_cell.1, 0]),
                    },
                    Operand {
                        tag: STROLLS,
                        value: Value::Marker,
                    },
                ]),
            },
            Record {
                kind: SET_PLAY_MODE,
                body: Body::Operands(Vec::new()),
            },
        ];
        app.update();

        // Member 0 runs to exact truncated target, combat stopped, queue & home kept.
        let w0 = app.world().get::<Walk>(g0).expect("g0 walks");
        assert!(w0.runs(), "GroupGoto always runs and ignores 0x66");
        assert_eq!(w0.target().x, target_pt.x.trunc());
        assert_eq!(w0.target().z, target_pt.z.trunc());
        assert!(!app.world().get::<ai::Mind>(g0).unwrap().fighting());
        assert!(!app.world().get::<ScriptQueue>(g0).unwrap().is_empty());
        assert_eq!(
            app.world().get::<ai::Mind>(g0).unwrap().home,
            minds::Spot::new(iso::ground(1.5, 0.5).x, iso::ground(1.5, 0.5).z)
        );
        // Member 1 runs with ring-0 offset (radius 20 * sqrt(2) ≈ 28.28 u from target).
        let w1 = app.world().get::<Walk>(g1).expect("g1 walks");
        assert!(w1.runs());
        let dist1 = (w1.target() - Vec3::new(target_pt.x.trunc(), 0.0, target_pt.z.trunc()))
            .xz()
            .length();
        assert!((25.0..=32.0).contains(&dist1), "spread dist {dist1}");
        // Dead and deaf members drop event 4.
        assert!(app.world().get::<Walk>(g_dead).is_none());
        assert!(app.world().get::<Walk>(g_deaf).is_none());

        // Mounted rider forwards walk-mode `GroupGoto` to its mount (`0x52EF87`).
        let mut ride_app = build(Heights::row(&[0x40; 20]));
        let ride_group = SCRIPT_GROUP | 1004;
        let mount = ride_app
            .world_mut()
            .spawn((
                Transform::from_translation(iso::ground(1.5, 0.5)),
                ai::Mind::new(
                    iso::ground(1.5, 0.5),
                    0,
                    (false, false),
                    None,
                    [90.0, 240.0],
                    (7, 4),
                ),
                crate::riding::Horse { class: 0 },
                crowd::InTheWay::object(None),
            ))
            .id();
        let rider = ride_app
            .world_mut()
            .spawn((
                Transform::from_translation(iso::ground(1.5, 0.5)),
                ai::Mind::new(
                    iso::ground(1.5, 0.5),
                    0,
                    (false, false),
                    Some(ride_group),
                    [70.0, 180.0],
                    (280, 7),
                ),
                crate::riding::Seat::Riding {
                    horse: mount,
                    speeds: [90.0, 240.0],
                    offset: Vec3::ZERO,
                },
                crowd::InTheWay::object(None),
                crate::groups::Listed::default(),
            ))
            .id();
        ride_app
            .world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![Record {
            kind: GROUP_GOTO,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x11,
                    value: Value::I32(1004),
                },
                Operand {
                    tag: 0x04,
                    value: Value::I32x3([15, 0, 0]),
                },
            ]),
        }];
        ride_app.update();
        assert!(ride_app.world().get::<Walk>(rider).is_none());
        assert!(ride_app.world().get::<Walk>(mount).is_some());

        // `CPOS:HERO` keeps the hero's explicit floor while literal `0x04` captures member 0's
        // floor (`0x49FFF6`).
        let mut floor_app = build(Heights::built_house());
        let floor1 = floor_app
            .world()
            .resource::<Heights>()
            .on_floor((5, 5), 1)
            .expect("built_house has floor 1 at (5, 5)");
        let hero_at = iso::ground(5.5, 5.5);
        floor_app.world_mut().spawn((
            hero::Body::standing_on(Some(floor1)),
            Transform::from_translation(hero_at),
        ));
        let fg = SCRIPT_GROUP | 15031;
        let spider = floor_app
            .world_mut()
            .spawn((
                Transform::from_translation(iso::ground(1.5, 1.5)),
                ai::Mind::new(
                    iso::ground(1.5, 1.5),
                    0,
                    (false, false),
                    Some(fg),
                    [70.0, 180.0],
                    (71, 2),
                ),
                crowd::InTheWay::object(None),
                crate::groups::Listed::default(),
            ))
            .id();
        floor_app
            .world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![Record {
            kind: GROUP_GOTO,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x11,
                    value: Value::I32(15031),
                },
                Operand {
                    tag: 0x04,
                    value: Value::Str("CPOS:HERO".into()),
                },
            ]),
        }];
        floor_app.update();
        assert_eq!(
            floor_app
                .world()
                .get::<Walk>(spider)
                .expect("spider walks to CPOS:HERO")
                .onto_level(),
            Some(Some(floor1))
        );

        // Explicit close-turn check on member 0 standing 10 u from target.
        let mut close_app = build(Heights::row(&[0x40; 10]));
        let close_group = SCRIPT_GROUP | 1003;
        let close_start = iso::ground(5.5, 0.5) - Vec3::X * 10.0;
        let close_layered = buildings::Layered::at(
            close_app.world().resource::<Heights>(),
            close_start.x,
            close_start.z,
            None,
        );
        let close_npc = close_app
            .world_mut()
            .spawn((
                Transform::from_translation(close_start),
                ai::Mind::new(
                    close_start,
                    0,
                    (false, false),
                    Some(close_group),
                    [70.0, 180.0],
                    (280, 7),
                ),
                crowd::InTheWay::object(None),
                close_layered,
                crate::groups::Listed::default(),
            ))
            .id();
        close_app
            .world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![Record {
            kind: GROUP_GOTO,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x11,
                    value: Value::I32(1003),
                },
                Operand {
                    tag: 0x04,
                    value: Value::I32x3([5, 0, 0]),
                },
            ]),
        }];
        close_app.update();
        assert!(close_app.world().get::<Walk>(close_npc).is_none());
        let facing = close_app
            .world()
            .get::<Transform>(close_npc)
            .unwrap()
            .rotation
            * Vec3::X;
        assert!(facing.x > 0.9, "expected facing +X, got {facing}");

        // 2. Teleport mode (`0x7B`) + FX (`0x8A`): 3-wide grid, 5×5 fallback around blocked cell,
        //    explored stamp, follower sync, and `puffs::Unmade` burst in `0x000080FF`.
        let mut tp_app = build(Heights::row(&[
            0x40, 0x40, 0x40, 0x40, 0x41, 0x40, 0x40, 0x40,
        ]));
        let tp_group = SCRIPT_GROUP | 3101;
        let tp_layered = |app: &App, pos: Vec3| {
            buildings::Layered::at(app.world().resource::<Heights>(), pos.x, pos.z, None)
        };
        let m0_start = iso::ground(0.5, 0.5);
        let m1_start = iso::ground(1.5, 0.5);
        let m0_layer = tp_layered(&tp_app, m0_start);
        let m1_layer = tp_layered(&tp_app, m1_start);
        let fol_layer = tp_layered(&tp_app, m0_start);
        let m0 = tp_app
            .world_mut()
            .spawn((
                Transform::from_translation(m0_start),
                ai::Mind::new(
                    m0_start,
                    0,
                    (false, false),
                    Some(tp_group),
                    [70.0, 180.0],
                    (280, 7),
                ),
                crowd::InTheWay::object(None),
                m0_layer,
                crate::groups::Listed::default(),
            ))
            .id();
        let m1 = tp_app
            .world_mut()
            .spawn((
                Transform::from_translation(m1_start),
                ai::Mind::new(
                    m1_start,
                    0,
                    (false, false),
                    Some(tp_group),
                    [70.0, 180.0],
                    (280, 7),
                ),
                crowd::InTheWay::object(None),
                m1_layer,
                crate::groups::Listed::default(),
            ))
            .id();
        let follower = tp_app
            .world_mut()
            .spawn((
                Transform::from_translation(m0_start),
                crate::followers::Follower::of(m0),
                crowd::InTheWay::object(None),
                fol_layer,
            ))
            .id();
        // Cell (4, 0) is blocked (0x41) and target center is (4, 1):
        // m0 (i=0) -> base (3, 0) open; m1 (i=1) -> base (4, 0) blocked -> 5×5 fallback skips it.
        tp_app
            .world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![Record {
            kind: GROUP_GOTO,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x11,
                    value: Value::I32(3101),
                },
                Operand {
                    tag: 0x04,
                    value: Value::I32x3([4, 1, 0]),
                },
                Operand {
                    tag: opensacred_rules::quests::npcs::GROUP_GOTO_TELEPORT,
                    value: Value::Marker,
                },
                Operand {
                    tag: opensacred_rules::quests::npcs::GROUP_GOTO_FX,
                    value: Value::Marker,
                },
            ]),
        }];
        tp_app.update();
        let m0_pos = tp_app.world().get::<Transform>(m0).unwrap().translation;
        let m1_pos = tp_app.world().get::<Transform>(m1).unwrap().translation;
        assert_eq!(paths::cell_of(m0_pos.x, m0_pos.z), (3, 0));
        assert_ne!(
            paths::cell_of(m1_pos.x, m1_pos.z),
            (4, 0),
            "blocked cell (4, 0) must be skipped by 5x5 fallback"
        );
        assert!(tp_app.world().get::<JustPlaced>(m0).is_some());
        assert!(tp_app.world().get::<JustPlaced>(m1).is_some());
        assert!(
            tp_app
                .world()
                .resource::<crate::explored::Land>()
                .explored((3, 0))
        );
        // Follower moved near m0.
        let fol_pos = tp_app
            .world()
            .get::<Transform>(follower)
            .unwrap()
            .translation;
        assert!((fol_pos - m0_pos).xz().length() < iso::CELL * 4.0);
        // `0x8A` spawned one `puffs::Unmade` burst per member (2 total) with light 150 and alpha 0.
        let bursts: Vec<_> = tp_app
            .world_mut()
            .query::<&crate::puffs::Unmade>()
            .iter(tp_app.world())
            .map(|u| (u.burst().light, u.burst().ramp.0[0]))
            .collect();
        assert_eq!(bursts.len(), 2);
        for (light, rgba) in bursts {
            assert_eq!(light, 150.0);
            assert_eq!(rgba[3], 0.0);
            assert!(rgba[2] > 0.9);
        }

        // 3. Over-1000 cap clears the group list and moves nobody (`0x49FDC8`).
        let mut cap_app = build(Heights::row(&[0x40; 10]));
        let cap_group = SCRIPT_GROUP | 9999;
        let mut entities = Vec::with_capacity(GROUP_GOTO_CAP + 1);
        for _ in 0..=GROUP_GOTO_CAP {
            entities.push(
                cap_app
                    .world_mut()
                    .spawn((
                        Transform::from_translation(iso::ground(0.5, 0.5)),
                        ai::Mind::new(
                            iso::ground(0.5, 0.5),
                            0,
                            (false, false),
                            Some(cap_group),
                            [70.0, 180.0],
                            (280, 7),
                        ),
                        crowd::InTheWay::object(None),
                        crate::groups::Listed::default(),
                    ))
                    .id(),
            );
        }
        assert_eq!(
            cap_app
                .world()
                .resource::<crate::groups::Lists>()
                .members(cap_group)
                .len(),
            GROUP_GOTO_CAP + 1
        );
        cap_app
            .world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![Record {
            kind: GROUP_GOTO,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x11,
                    value: Value::I32(9999),
                },
                Operand {
                    tag: 0x04,
                    value: Value::I32x3([5, 0, 0]),
                },
            ]),
        }];
        cap_app.update();
        assert!(
            cap_app
                .world()
                .resource::<crate::groups::Lists>()
                .members(cap_group)
                .is_empty()
        );
        assert!(cap_app.world().get::<Walk>(entities[0]).is_none());
    }
}
