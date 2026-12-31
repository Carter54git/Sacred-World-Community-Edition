//! The scripts' `Morph`s and their `Attack`s without an art: a creature turned into another type
//! ([`Morph`], [`morphs`], [`morph`]), and one set on another ([`ScriptAttack`],
//! [`script_attacks`]).

use super::*;

/// The type that a `Morph` of the operands `ops` turns its creature into, its `0x02`; none for 0.
pub(super) fn morphed_type(ops: &[opensacred_data::netscript::Operand]) -> Option<u32> {
    ops.iter()
        .find_map(|o| match (o.tag, &o.value) {
            (0x02, Value::I32(n)) => u32::try_from(*n).ok(),
            (0x02, Value::U16(n)) => Some(u32::from(*n)),
            _ => None,
        })
        .filter(|&creature| creature > 0)
}

/// A creature that a `Morph` turns into another type ([`morph`]; `0x4A15A0`, #1829), and what
/// becomes of its level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Morph {
    pub(super) name: String,
    pub(super) creature: u32,
    pub(super) level: Morphed,
    /// The operands of the `SetNPCState`s of the same name after it in its run, which `npcs`
    /// applies to the placements before the `Morph` turns the creature, and which the creature of
    /// the new type takes again, its side by its new type among them.
    pub(super) stated: Vec<Vec<opensacred_data::netscript::Operand>>,
}

/// The level of a creature that a `Morph` turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Morphed {
    /// At once: the level's setter with the level 1 (`0x586C00`, `0x564D60(1, 0, 0)`), as a
    /// `CreateNPC`'s level tag of 1 makes it, its health whole.
    Reset,
    /// At once, a `SetNPCState` of the same run giving it a level after: made at the level 1 as
    /// [`Morphed::Reset`], its items with it, then given that level, its items as they are
    /// ([`morphed_placements`]).
    Stated,
    /// At its turn in its queue (the step `0x59F266`): its level and health kept.
    Kept,
}

/// The `Morph`s of `records` that act now ([`morph`]): those outside the anim mode, and those
/// whose turn came in their creature's queue ([`QUEUED_MORPH`]); a `Morph` of no name, of the hero
/// or of no type does nothing (`0x4A15A0`; docs/decisions/netscript.md, "QUESTNPC and QUESTFELLOW
/// dynamic-quest names omitted").
pub(super) fn morphs(records: &[Record]) -> Vec<Morph> {
    let mut queued = false;
    let mut morphs = Vec::new();
    for (index, record) in records.iter().enumerate() {
        match record.kind {
            SET_ANIM_MODE | SET_CINEMA_MODE => queued = true,
            SET_PLAY_MODE => queued = false,
            _ => {}
        }
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        if record.kind != MORPH {
            continue;
        }
        let (Some(name), Some(creature)) =
            (name_of(ops).filter(|name| name != HERO), morphed_type(ops))
        else {
            continue;
        };
        let turned = ops.iter().any(|o| o.tag == QUEUED_MORPH);
        if queued && !turned {
            continue;
        }
        let stated: Vec<Vec<opensacred_data::netscript::Operand>> = records[index + 1..]
            .iter()
            .filter(|later| later.kind == SET_NPC_STATE)
            .filter_map(|later| match &later.body {
                Body::Operands(ops) if name_of(ops).as_ref() == Some(&name) => Some(ops.clone()),
                _ => None,
            })
            .collect();
        let level = if turned {
            Morphed::Kept
        } else if stated.iter().any(|ops| level_tag(ops) > 0) {
            Morphed::Stated
        } else {
            Morphed::Reset
        };
        morphs.push(Morph {
            name,
            creature,
            level,
            stated,
        });
    }
    morphs
}

/// An `Attack`'s attacker or target (`0x4A2B40`): the hero (`HERO`, case aside), the creature of
/// a name, or the members of a scripts' group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Party {
    Hero,
    Named(String),
    Group(u32),
}

/// A script's `Attack` without an art, which `script_attacks` carries out (#1830): its attacker,
/// its first `0x01` or `0x11`, and its target, the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScriptAttack {
    pub attacker: Party,
    pub target: Party,
}

/// The `Attack`s without an art that the scripts ran outside the anim mode, in order.
#[derive(Resource, Default)]
pub(crate) struct ScriptAttacks(pub Vec<ScriptAttack>);

/// The `Attack`s of `records` that act at once (`0x4A2B40`): outside the anim mode, of no art
/// (#1831's), each of an attacker and a target in their operands' order (#1835): the first
/// `0x01` or `0x11` the attacker, the next the target, a later name the target again. The hero
/// never attacks (no record names it first); under the mode a creature's waits its turn and, of
/// no art, never fights ([`QUEUED_OTHERS`]).
pub(super) fn script_attacks(records: &[Record]) -> Vec<ScriptAttack> {
    let mut queued = false;
    let mut attacks = Vec::new();
    for record in records {
        match record.kind {
            SET_ANIM_MODE | SET_CINEMA_MODE => queued = true,
            SET_PLAY_MODE => queued = false,
            _ => {}
        }
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        if record.kind != ATTACK || queued {
            continue;
        }
        let art = ops.iter().any(|o| {
            o.tag == ART
                && !matches!(&o.value, Value::Str(name) if name.eq_ignore_ascii_case(NO_SPELL))
        });
        if art {
            continue;
        }
        let mut parties = Vec::new();
        for op in ops {
            let party = match (op.tag, &op.value) {
                (0x01, Value::Str(name)) if name.eq_ignore_ascii_case(HERO) => Party::Hero,
                (0x01, Value::Str(name)) => Party::Named(name.to_ascii_lowercase()),
                (0x11, Value::I32(group)) => match u32::try_from(*group) {
                    Ok(group) => Party::Group(group),
                    Err(_) => continue,
                },
                _ => continue,
            };
            if parties.len() < 2 {
                parties.push(party);
            } else if let Some(target) = parties.last_mut() {
                *target = party;
            }
        }
        if let [attacker, target] =
            <[Party; 2]>::try_from(parties).unwrap_or([Party::Hero, Party::Hero])
            && attacker != Party::Hero
            && !matches!(&attacker, Party::Named(name) if !attack_finds(name))
            && !matches!(&target, Party::Named(name) if !attack_finds(name))
        {
            attacks.push(ScriptAttack { attacker, target });
        }
    }
    attacks
}

/// The `Morph`s that the scripts ran, which [`morph`] carries out.
#[derive(Resource, Default)]
pub(crate) struct Morphs(pub(super) Vec<Morph>);

/// The placements of a creature that `morphed` turns, from its placement `placement` remade of
/// the new type: the one kept for it, its `SetNPCState`s of the run applied, and the one it is
/// made of now; and the level tag that those `SetNPCState`s give it once made
/// ([`state_level`]). Of [`Morphed::Stated`], the creature is made at the `Morph`'s level 1 and
/// rank, so that the items that an `EquipNPC` between them gives are made at that level, and the
/// `SetNPCState`'s level comes after with its items as they are (`0x586C00`, then `0x5D5080` at
/// the creature's level `+0x3FE`, then `0x461540`; docs/re/motions.md, "Who strikes with the slot
/// 79's clip as a stand-in", Anducar's demon).
pub(super) fn morphed_placements(
    morphed: &Morph,
    mut placement: Placement,
    dialogues: &[String],
) -> (Placement, Placement, Option<u32>) {
    if morphed.level != Morphed::Kept {
        placement.tag = 1;
    }
    let (tag, rank) = (placement.tag, placement.rank);
    for ops in &morphed.stated {
        State::of(ops, dialogues).apply(&mut placement);
    }
    let mut made = placement.clone();
    let stated = (morphed.level == Morphed::Stated).then(|| {
        made.tag = tag;
        made.rank = rank;
        placement.tag
    });
    (placement, made, stated)
}

/// Throws any rider off a ridden horse `horse` at once without a dismount clip (`0x4A15A0`;
/// docs/re/netscript.md, "`Morph`"): a hero via [`crate::riding::throw_off`], and an NPC rider
/// by detaching its seat, restoring its own speeds and stepping it beside the horse.
pub(super) fn dismount_ridden(world: &mut bevy::prelude::World, horse: Entity) {
    let Some(ridden) = world.get::<crate::riding::Ridden>(horse).cloned() else {
        return;
    };
    let rider = ridden.rider;
    let way = ridden.way().copied();
    if world.get::<hero::Body>(rider).is_some() {
        if matches!(
            world.get::<crate::riding::Seat>(rider),
            Some(crate::riding::Seat::Riding { horse: mounted, .. }) if *mounted == horse
        ) {
            crate::riding::throw_off(world, rider);
            return;
        }
        if let Ok(mut hero_entity) = world.get_entity_mut(rider) {
            hero_entity.remove::<crate::riding::Seat>();
        }
    } else {
        let horse_at = world.get::<Transform>(horse).copied();
        let rider_creature = world.get::<ai::Mind>(rider).map_or(0, |mind| mind.creature);
        let rider_model = world
            .get::<Npc>(rider)
            .map(|npc| npc.model.clone())
            .or_else(|| world.get::<Arms>(rider).map(|arms| arms.model.clone()))
            .unwrap_or_default();
        let level = world
            .get::<crowd::InTheWay>(rider)
            .and_then(|way| way.level)
            .or_else(|| way.and_then(|way| way.level));
        let landed = horse_at.map(|at| {
            let spot = dismount_spot(&at, rider_creature, &rider_model);
            world.get_resource::<Heights>().map_or(spot, |heights| {
                walkable_dismount_spot(heights, level, spot, at.translation)
            })
        });
        let own_speeds = world
            .get::<ai::Mind>(rider)
            .map(|mind| mind.creature)
            .zip(world.get_resource::<Npcs>())
            .map(|(creature, npcs)| {
                let speeds = npcs.speeds_of(creature).map(f32::from);
                let names = world.get::<Arms>(rider).and_then(|arms| {
                    let slots = npcs.slots.get(&arms.model)?;
                    let in_hands: Vec<InHand> =
                        arms.holding.iter().map(|&(held, _)| held).collect();
                    Some(ClipNames::of(slots, class_of(&in_hands)).of_creature(creature))
                });
                match names {
                    Some(names) => names.speeds(speeds),
                    None => world
                        .get::<Npc>(rider)
                        .map_or(speeds, |npc| npc.names.speeds(speeds)),
                }
            });
        let scale = world
            .get::<Npc>(rider)
            .map_or(1.0, |npc| npc.pace * npc.time);
        if let Ok(mut rider_entity) = world.get_entity_mut(rider) {
            rider_entity.remove::<crate::riding::Seat>();
            if let Some(mut mind) = rider_entity.get_mut::<ai::Mind>() {
                mind.thinks.rides = false;
                if let Some(speeds) = own_speeds {
                    if scale <= f32::EPSILON {
                        mind.thinks.speed = 0.0;
                        mind.thinks.run = 0.0;
                    } else {
                        mind.thinks.speed = speeds[0] * scale;
                        mind.thinks.run = speeds[1] * scale;
                    }
                }
            }
            if let Some(speeds) = own_speeds
                && scale <= f32::EPSILON
                && let Some(mut npc) = rider_entity.get_mut::<Npc>()
                && let Some((before, ref mut stilled)) = npc.stilled
            {
                *stilled = [speeds[0] * before, speeds[1] * before, stilled[2]];
            }
            if let (Some(spot), Some(mut transform)) = (landed, rider_entity.get_mut::<Transform>())
            {
                *transform = spot;
            }
        }
    }
    if let Ok(mut horse_entity) = world.get_entity_mut(horse) {
        horse_entity.remove::<(crate::riding::Ridden, Steered)>();
        if let Some(way) = way {
            horse_entity.insert(way);
        }
    }
}

/// Carries out the scripts' `Morph`s (`0x464170`, #1829): each creature of the name in the world
/// is made again of the new type where it stands, on its floor, with its placement's side (a
/// `SetNPCState` of the same run already in it), its group, its dialogue, its death's functions
/// and its hire, a follower hired again by its master (#2839), its sector's still and its
/// placement changed with it, as a `RegionChange` makes one (#1064); at once at the level that
/// the level's setter gives the level 1, its health whole, a `SetNPCState` after it giving it its
/// level then ([`morphed_placements`]); at its turn in its queue at its level and its share of
/// health. The original keeps the same object, its type and model swapped; the creature made
/// again keeps what the game keeps of one
/// (docs/decisions/netscript.md, "Morph made again"), and what a run ordered the creature before
/// it, its scripts' cast and its queue's steps (#3704). The hero never changes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn morph(
    mut commands: Commands,
    mut morphs: ResMut<Morphs>,
    mut npcs: ResMut<Npcs>,
    mut streamer: ResMut<Streamer>,
    (heights, states, assets): (Res<Heights>, Res<buildings::Buildings>, Res<AssetServer>),
    (experience, played, holding): (
        Res<fight::Experience>,
        Res<drops::Survival>,
        Query<&fight::Holding, With<hero::Body>>,
    ),
    creatures: Query<(
        Entity,
        (&ScriptName, &Transform, Option<&crowd::InTheWay>),
        (&fight::Health, Option<&ai::Mind>),
        (Option<&Dies>, Option<&Stashed>, Option<&Corpse>),
        (
            Option<&Placed>,
            Option<&Remakes>,
            Option<&OnDeath>,
            Option<&Talk>,
            (
                Option<&crate::followers::Hired>,
                Option<&crate::followers::Follower>,
            ),
            (
                Option<&crate::creature_casts::ScriptCast>,
                Option<&ScriptQueue>,
            ),
        ),
    )>,
) {
    if morphs.0.is_empty() {
        return;
    }
    let npcs = &mut *npcs;
    let side = u32::try_from(SIDE).unwrap_or(64);
    let hero = experience.level;
    let time = played.time(holding.iter().next());
    for morphed in std::mem::take(&mut morphs.0) {
        for (
            entity,
            (named, at, way),
            (health, mind),
            (dies, stashed, corpse),
            (placed, remakes, on_death, talk, (hired, follower), (cast, queue)),
        ) in &creatures
        {
            if named.0 != morphed.name {
                continue;
            }
            let mind_ref = mind.or_else(|| stashed.map(|stashed| &stashed.mind));
            let old_creature = mind_ref
                .map(|mind| mind.creature)
                .or_else(|| corpse.map(|corpse| corpse.creature))
                .unwrap_or(0);
            let floor_level = way
                .map(|way| way.level)
                .or_else(|| stashed.map(|stashed| stashed.way.level))
                .or_else(|| corpse.map(|corpse| corpse.level))
                .flatten();
            let placement = match (placed.map(|placed| &placed.source), remakes) {
                (Some(Source::Kept(index)), _) => npcs.placements.get(*index).cloned(),
                (Some(Source::Filled(placement) | Source::RegionFilled(placement)), _) => {
                    Some((**placement).clone())
                }
                (None, Some(remakes)) => Some((*remakes.0).clone()),
                (None, None) => None,
            };
            let Some(placement) = placement else {
                bevy::log::debug!("npcs: {} has no placement to morph", morphed.name);
                continue;
            };
            let items = placement.items.clone();
            let mut placement =
                match npcs
                    .makers
                    .remade(&placement, morphed.creature, &items, &mut npcs.slots)
                {
                    Ok(Some(placement)) => placement,
                    Ok(None) => continue,
                    Err(e) => {
                        bevy::log::warn!("npcs: {e:#}");
                        continue;
                    }
                };
            placement.creature.0 = morphed.creature;
            let (placement, made_of, stated) =
                morphed_placements(&morphed, placement, &npcs.dialogues);
            let (x, y) = paths::cell_of(at.translation.x, at.translation.z);
            let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
                continue;
            };
            if let Some(Source::Kept(index)) = placed.map(|placed| &placed.source)
                && let Some(kept) = npcs.placements.get_mut(*index)
            {
                *kept = placement.clone();
            }
            let mut there = made_of;
            there.cell = (x, y);
            there.layer = heights
                .floor(floor_level)
                .map_or(0, |(_, floor)| i32::from(floor));
            there.walk = None;
            there.health_share = None;
            there.group = mind_ref.and_then(|mind| mind.group);
            there.on_death = on_death
                .map(|on_death| on_death.0.clone())
                .unwrap_or_default();
            there.talk = talk.map(|talk| talk.0.clone());
            let sector = (x / side, y / side);
            let level = match morphed.level {
                Morphed::Kept => health.level,
                Morphed::Reset | Morphed::Stated => {
                    let values = npcs.values.get(&sector).copied().unwrap_or_default();
                    let level = npcs.scripted_level(&there, hero, time);
                    let big = there.creature.1 & crowd::BIG != 0;
                    there
                        .rank
                        .level(level, (hero, time), &values, big, &npcs.fight)
                }
            };
            bevy::log::info!(
                "npcs: the scripts morph {}, a {}, into a {} of level {level}",
                morphed.name,
                old_creature,
                morphed.creature
            );
            let made = spawn(
                &mut commands,
                &there,
                &heights,
                &states,
                &assets,
                (
                    level,
                    &npcs.fight,
                    (&npcs.items, &npcs.sockets),
                    &npcs.horses,
                ),
            );
            if morphed.level == Morphed::Kept {
                commands
                    .entity(made)
                    .insert(health_kept(*health, &there, &npcs.fight));
            }
            // A dead creature morphed stays dead in slot 173 (`choice = 0`, `Dies::fallen()`,
            // `0x464170`, #6021).
            if let Some(dies) = dies {
                commands.entity(made).insert(Dies {
                    choice: 0,
                    lain: dies.lain,
                    ..Dies::fallen()
                });
                if morphed.level != Morphed::Kept {
                    commands.entity(made).queue(
                        |mut creature: bevy::ecs::world::EntityWorldMut| {
                            if let Some(mut health) = creature.get_mut::<fight::Health>() {
                                health.current = 0;
                            }
                        },
                    );
                }
            }
            // Its `SetNPCState`'s level after its making, its items as they are.
            if let Some(tag) = stated {
                commands.queue(move |world: &mut bevy::prelude::World| {
                    state_level(world, made, tag);
                });
            }
            if let Some(hired) = hired {
                commands.entity(made).insert(*hired);
            }
            // What a run ordered it before its `Morph`, a cast and its queue's steps, goes on with
            // the creature made again, as with the original's same object (`refresh_a`'s meteor,
            // #3704).
            if let Some(&cast) = cast {
                commands.entity(made).insert(cast);
            }
            if let Some(queue) = queue {
                commands.entity(made).insert(queue.clone());
            }
            // A follower stays its master's (#2839).
            if let Some(&follower) = follower {
                commands.queue(move |world: &mut bevy::prelude::World| {
                    crate::followers::rehire(
                        world,
                        made,
                        follower.master,
                        (follower.escorted(), follower.listed()),
                    );
                });
            }
            match placed {
                Some(placed) => {
                    let source = match &placed.source {
                        Source::Kept(index) => Source::Kept(*index),
                        Source::Filled(_) => Source::Filled(Box::new(placement)),
                        Source::RegionFilled(_) => Source::RegionFilled(Box::new(placement)),
                    };
                    commands.entity(made).insert(Placed {
                        at: placed.at,
                        source,
                    });
                }
                None => {
                    commands.entity(made).insert(Remakes(Box::new(placement)));
                }
            }
            commands.queue(move |world: &mut bevy::prelude::World| {
                dismount_ridden(world, entity);
            });
            made_again(&mut commands, entity, made);
            streamer.disown(entity);
            streamer.adopt(&mut commands, sector, made);
        }
    }
}

#[cfg(test)]
mod tests {
    use opensacred_data::netscript::Operand;

    use super::*;

    #[test]
    fn a_morph_makes_its_creature_at_the_level_1_and_a_stated_level_comes_after_its_items() {
        // docs/re/motions.md, Anducar's demon (#5114): the `Morph` sets the level 1, the
        // `EquipNPC` after it makes the weapon at that level, and the `SetNPCState` of 1000 makes
        // the creature a boss after; with no level stated it is made at the level 1 alone.
        let op = |tag, value| Operand { tag, value };
        let boss = vec![
            op(0x01, Value::Str("res:17810".into())),
            op(LEVEL, Value::I32(1000)),
        ];
        let placement = Placement {
            tag: 30,
            rank: fight::Rank::Champion,
            ..Placement::default()
        };
        let morph = |level, stated: Vec<Vec<Operand>>| Morph {
            name: "res:17810".into(),
            creature: 183,
            level,
            stated,
        };
        let (kept, made, stated) =
            morphed_placements(&morph(Morphed::Stated, vec![boss]), placement.clone(), &[]);
        assert_eq!((kept.tag, kept.rank), (1000, fight::Rank::Boss));
        assert_eq!((made.tag, made.rank), (1, fight::Rank::Champion));
        assert_eq!(stated, Some(1000));
        let (kept, made, stated) =
            morphed_placements(&morph(Morphed::Reset, Vec::new()), placement.clone(), &[]);
        assert_eq!((kept.tag, made.tag, stated), (1, 1, None));
        // At its turn in its queue: its tag as it was, its level kept.
        let (kept, made, stated) =
            morphed_placements(&morph(Morphed::Kept, Vec::new()), placement, &[]);
        assert_eq!((kept.tag, made.tag, stated), (30, 30, None));
    }

    #[test]
    fn dismount_ridden_on_morph_uses_dismount_spot_with_walkability_fallback() {
        use opensacred_data::world::{Cell, SIDE, Sector};

        let open_heights = || {
            let cell = Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            let mut heights = Heights::default();
            heights.add(&Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0; 2],
                cells: vec![cell; SIDE * SIDE],
                statics: Vec::new(),
                layers: Vec::new(),
                buildings: Vec::new(),
            });
            heights
        };

        let horse_at = Transform::from_translation(crate::iso::ground(10.5, 10.5));
        let model = "models/6651-blackrider.glb";
        let run = |heights: Heights| -> (Transform, bool, bool, bool) {
            let mut world = bevy::prelude::World::new();
            world.insert_resource(heights);
            let mut mind = ai::Mind::new(
                horse_at.translation,
                0x1,
                (false, false),
                None,
                [100.0, 200.0],
                (256, 2),
            );
            mind.thinks.rides = true;
            let rider = world
                .spawn((
                    horse_at,
                    mind,
                    Arms {
                        base: fight::Base(opensacred_rules::fight::Base::default()),
                        plain: false,
                        model: model.to_owned(),
                        holding: Vec::new(),
                        worn: Vec::new(),
                        mounted: true,
                    },
                    crowd::InTheWay::of(0, 0, None),
                ))
                .id();
            let horse = world
                .spawn((
                    horse_at,
                    crate::riding::Ridden::by(rider, None),
                    Steered(None),
                ))
                .id();
            world.entity_mut(rider).insert(crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            });
            dismount_ridden(&mut world, horse);
            let at = *world.get::<Transform>(rider).expect("rider transform");
            let rides = world
                .get::<ai::Mind>(rider)
                .expect("rider mind")
                .thinks
                .rides;
            let has_seat = world.get::<crate::riding::Seat>(rider).is_some();
            let has_ridden = world.get::<crate::riding::Ridden>(horse).is_some();
            (at, rides, has_seat, has_ridden)
        };

        let expected = dismount_spot(&horse_at, 256, model);
        let (on_open, rides, has_seat, has_ridden) = run(open_heights());
        assert!(!rides && !has_seat && !has_ridden);
        assert!(
            (on_open.translation - expected.translation).xz().length() < 1e-2,
            "open: actual={:?} expected={:?}",
            on_open.translation,
            expected.translation
        );
        let (on_blocked, rides, has_seat, has_ridden) = run(Heights::default());
        assert!(!rides && !has_seat && !has_ridden);
        assert!(
            (on_blocked.translation - horse_at.translation)
                .xz()
                .length()
                < 1e-2,
            "blocked: actual={:?} horse={:?}",
            on_blocked.translation,
            horse_at.translation
        );
    }
}
