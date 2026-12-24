//! The scripts' records carried out during the play: those that place, change and move the creatures
//! and objects ([`script_records`]), the objects' states ([`script_states`]), and the townsfolk put
//! into their houses at once ([`PutAt`], [`put`]).

use super::*;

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
    (mut heights, heroes, mut bodies, streamer, mut changes, crowd, passes): (
        ResMut<Heights>,
        Query<&Transform, With<hero::Body>>,
        Query<(Entity, &mut hero::Body)>,
        Res<Streamer>,
        ResMut<AreaChanges>,
        Option<Res<crowd::Crowd>>,
        hero::HeroPasses,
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
            ),
        ),
        (Without<Dies>, Without<hero::Body>, Without<ObjectName>),
    >,
    (mut queues, real, sounds, mut lines, mut states, mut morphed, mut attacks, mut pending): (
        Query<&mut ScriptQueue>,
        Res<Time<bevy::time::Real>>,
        Option<Res<sfx::Sfx>>,
        MessageWriter<crate::scripts::ScriptLine>,
        Option<ResMut<crate::scripts::ObjStates>>,
        ResMut<Morphs>,
        ResMut<ScriptAttacks>,
        ResMut<crate::creature_casts::PendingCasts>,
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
    let mut records = std::mem::take(&mut records.0);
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
                    let building = heights.building_on_floor(cell, floor)?;
                    heights.floor_level(building, floor)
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
            bevy::log::info!("npcs: the scripts give the key {item} to the hero's keys");
            npcs.taken.insert(index);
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
        for (entity, _, on_death, mut transform, mut mind, way, _, talk, _, (_, own_horse, _)) in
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
            for (_, _, _, _, mind, _, _, _, _, (_, _, follower)) in &mut creatures {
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
        for (entity, named, on_death, transform, mind, way, health, _, _, (called, _, _)) in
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
                    // negative numbers is the cell `|c| − 1`, on the ground (`0x522742`).
                    let unsigned = |c: i32| if c < 0 { -c - 1 } else { c };
                    let layer = if x < 0 || y < 0 { 0 } else { layer };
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
                let level = floor.and_then(|floor| {
                    let building = heights.building_on_floor((*x, *y), floor)?;
                    heights.floor_level(building, floor)
                });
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
        for (entity, _, _, mut transform, mind, way, _, _, layered, _) in creatures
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
                // teleports land on their cell").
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
        if state.barred.is_none() && state.open.is_none() {
            continue;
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
            open_trigger(&mut npcs, &mut heights, &trigger, open);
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

/// Puts each NPC that `ai` sends somewhere at once there ([`put_now`]).
pub(super) fn put(
    mut commands: Commands,
    heights: Res<Heights>,
    mut npcs: Query<(
        Entity,
        &PutAt,
        &mut Transform,
        &mut crowd::InTheWay,
        &mut buildings::Layered,
    )>,
) {
    for (entity, put, mut transform, mut way, mut layered) in &mut npcs {
        put_now(
            &heights,
            (&mut transform, &mut way, &mut layered),
            put.at,
            put.level,
        );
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
