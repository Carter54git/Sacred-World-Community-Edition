//! The riders on their horses (docs/re/horses.md): a fill's black horse's rider
//! ([`black_rider`]), a rider seated and carried ([`seat_rider`], [`carry_riders`]), and one thrown
//! off its dead or lost horse ([`throw_rider`], [`dismount_spot`]).

use super::*;

/// The rider's slots on horseback: the ride, the idle and the death (docs/re/horses.md).
pub(super) const RIDE: u16 = 166;
pub(super) const RIDE_IDLE: u16 = 169;
pub(super) const RIDING_DEATH: u16 = 168;

/// A fill's black rider's horse and the rider that it brings (`minds::BLACK_HORSE`,
/// `minds::BLACK_RIDER`), the undead's side that both take and the rider's weapons by a coin, the
/// magic short bow and the tribal axe (`FillSector` at `0x47E863`–`0x47EFA5`, #2288).
pub(super) const UNDEAD_SIDE: u8 = 5;
pub(super) const BLACK_RIDER_WEAPONS: [u32; 2] = [1811, 1778];

/// Makes a fill's black horse's rider (`FillSector` at `0x47E863`–`0x47EFA5`, #2288): a 256 at
/// the horse's cell `cell` and heading, a hostile boss of the undead's side at the run's level
/// `shared` held as a boss's (`0x564D60(L, 1, 0)`), holding the magic short bow or the tribal
/// axe by a coin, made at its level brought to bronze's scale on the run's difficulty
/// (`0x5522D0` at `0x47EAFE`, the item maker's `0x5D5080`, as [`spawn`] makes every held item,
/// #2338, #4322), seated on the horse `horse` ([`seat_rider`]); no `MakeGroup` items, spells or
/// group.
pub(super) fn black_rider(
    commands: &mut Commands,
    (npcs, streamer): (&mut Npcs, &mut Streamer),
    (at, cell, heading, horse): ((u32, u32), (u32, u32), f32, Entity),
    (shared, values, rng): (u32, &spawning::SpawnValues, &mut spawning::Rng),
    (heights, states, assets): (&Heights, &buildings::Buildings, &AssetServer),
) {
    let Some(mut rider) = npcs.templates.get(&minds::BLACK_RIDER).cloned() else {
        return;
    };
    rider.cell = cell;
    rider.heading = heading;
    let coin = usize::try_from(rng.below(2)).unwrap_or(0);
    let weapon = BLACK_RIDER_WEAPONS[coin.min(1)];
    if let Some(gear) = npcs.gear.get(&weapon) {
        let categories = [(gear.category, gear.kind)];
        rider.holding = InHand::of([(weapon, gear.category, gear.kind)]);
        rider.equipment = gear
            .model
            .clone()
            .zip(hands(&categories).first().copied().flatten())
            .map(|(model, hand)| Held {
                item: weapon,
                model,
                texture: gear.texture.clone(),
                hand,
                mount: Mount::held(gear.category),
                slot: None,
            })
            .into_iter()
            .collect();
        rider.held = held_class(&categories);
        rider.ranged = ranged(&categories);
    }
    if let Some(slots) = npcs.slots.get(&rider.model) {
        rider.clips = ClipNames::riding(slots, rider.held);
    }
    // Hostile and a boss, its flags word `0x80001` alone, of the undead's side.
    rider.creature.2 = crowd::constructed(minds::BLACK_RIDER, rider.creature.1) | crowd::HOSTILE;
    rider.side = UNDEAD_SIDE;
    rider.rank = fight::Rank::Boss;
    rider.rides = true;
    rider.bronze_arms = true;
    let big = rider.creature.1 & crowd::BIG != 0;
    let level = fight::Rank::Boss.held(shared, Some(values), minds::BLACK_RIDER, big, &npcs.fight);
    let entity = spawn(
        commands,
        &rider,
        heights,
        states,
        assets,
        (level, &npcs.fight, &npcs.items, &npcs.horses),
    );
    let placed = Placed {
        at,
        source: Source::Filled(Box::new(rider)),
    };
    npcs.kept.spawned(&placed);
    commands.entity(entity).insert(placed);
    streamer.adopt(commands, at, entity);
    commands.queue(move |world: &mut bevy::prelude::World| seat_rider(world, entity, horse));
}

/// A rider's placement on foot: no rider's any more, its clips its feet's.
pub(super) fn on_foot(placement: &mut Placement, slots: &HashMap<String, motions::Slots>) {
    placement.rides = false;
    if let Some(slots) = slots.get(&placement.model) {
        placement.clips = ClipNames::of(slots, placement.held);
    }
}

/// Seats the rider `rider` on the horse `horse` (`0x55C640` both ways, slot 18, `0x555300(18)`,
/// #2288): its model's `Bip01` on the horse's `horse_bone` (`riding::Seat`), at the horse's
/// place, its moves at the horse's speeds by its class's pace, and the horse out of the way
/// under it, carried ([`carry_riders`]).
pub(crate) fn seat_rider(world: &mut bevy::prelude::World, rider: Entity, horse: Entity) {
    let (Some(at), Some(kind), Some(creature)) = (
        world.get::<Transform>(horse).copied(),
        world.get::<crate::riding::Horse>(horse).copied(),
        world.get::<ai::Mind>(horse).map(|mind| mind.creature),
    ) else {
        return;
    };
    let Some(npcs) = world.get_resource::<Npcs>() else {
        return;
    };
    let pace = npcs.horse_row(kind.class).pace_factor();
    let speeds = npcs.speeds_of(creature).map(|s| f32::from(s) * pace);
    if let Ok(mut entity) = world.get_entity_mut(horse) {
        let way = entity.take::<crowd::InTheWay>();
        entity.insert((crate::riding::Ridden::by(rider, way), Steered(None)));
    }
    let Ok(mut entity) = world.get_entity_mut(rider) else {
        return;
    };
    if let Some(mut mind) = entity.get_mut::<ai::Mind>() {
        mind.thinks.speed = speeds[0];
        mind.thinks.run = speeds[1];
        mind.thinks.rides = true;
    }
    if let Some(mut transform) = entity.get_mut::<Transform>() {
        transform.translation = at.translation;
        transform.rotation = at.rotation;
    }
    entity.insert(crate::riding::Seat::Riding {
        horse,
        speeds,
        offset: Vec3::ZERO,
    });
    bevy::log::debug!("npcs: {rider} rides {horse}");
}

/// Carries each NPC's horse under its rider (the rider's moves handed to its horse, `0x4F4770`),
/// its walk or its run playing as the rider moves; a rider that dies lets its horse go, and one
/// whose horse dies or is gone is thrown off at once (`0x53ECA0`, #2288): beside the horse, made
/// again on foot with its health, its clips its feet's and its speeds its own, its record no
/// rider's. One that a door gets off ([`GetsOff`]) is made again so at its dismount's point by
/// the horse, playing its dismount ([`throw_rider`], #4405).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn carry_riders(
    mut commands: Commands,
    (npcs, mut streamer, heights, states, assets): (
        Res<Npcs>,
        ResMut<Streamer>,
        Res<Heights>,
        Res<buildings::Buildings>,
        Res<AssetServer>,
    ),
    settings: Option<Res<crate::settings::Settings>>,
    riders: Query<
        (
            Entity,
            &Transform,
            &crate::riding::Seat,
            (Option<&Walk>, Has<Dies>, Has<GetsOff>),
            (&Placed, Option<&fight::Health>, &crowd::InTheWay),
        ),
        (Without<hero::Body>, Without<crate::riding::Horse>),
    >,
    mut horses: Query<
        (
            &mut Transform,
            &mut Steered,
            Option<&crate::riding::Ridden>,
            Has<Dies>,
        ),
        With<crate::riding::Horse>,
    >,
) {
    for (rider, at, seat, (walk, dying, gets_off), (placed, health, way)) in &riders {
        let Some(horse) = seat.ridden() else {
            continue;
        };
        let alive = matches!(horses.get(horse), Ok((.., false)));
        if dying {
            // Its horse let go, back in the way.
            if let Ok((_, _, Some(ridden), _)) = horses.get(horse) {
                let back = ridden.way().copied();
                let mut entity = commands.entity(horse);
                entity.remove::<(crate::riding::Ridden, Steered)>();
                if let Some(back) = back {
                    entity.insert(back);
                }
            }
            commands.entity(rider).remove::<crate::riding::Seat>();
            continue;
        }
        // Dead or lost, it throws its rider; a door in the rider's way gets it off, its horse
        // left standing (#2293).
        if !alive || gets_off {
            let off = horses
                .get(horse)
                .ok()
                .filter(|_| alive && gets_off)
                .map(|(transform, ..)| (*transform, crate::pickup::animated(settings.as_deref())));
            throw_rider(
                &mut commands,
                (&npcs, &mut streamer),
                (rider, at, placed, health, way),
                (
                    horse,
                    horses.get(horse).ok().and_then(|(_, _, ridden, _)| {
                        ridden.and_then(crate::riding::Ridden::way).copied()
                    }),
                    off,
                ),
                (&heights, &states, &assets),
            );
            continue;
        }
        if let Ok((mut transform, mut steered, ..)) = horses.get_mut(horse) {
            transform.translation = at.translation;
            transform.rotation = at.rotation;
            let gait = walk.filter(|walk| walk.moved).map(|walk| walk.runs);
            if steered.0 != gait {
                steered.0 = gait;
            }
        }
    }
}

/// Throws the rider `rider` off its dead or lost horse (`0x53ECA0`, #2288): its horse back in the
/// way where it lives, the rider made again on foot beside it with its health. One that a door
/// gets `off` its horse, standing at the place the pair gives, gets off as a rider's click on its
/// own horse gets it off (the AI's state 1, `0x53A170`, its sub-state 5, `0x551E40`;
/// docs/re/horses.md, "Getting off and being thrown off"): made again at its dismount's point by the
/// horse, turned across it (`0x59A3E0`, [`dismount_spot`]), it plays its dismount
/// ([`opensacred_rules::horses::DISMOUNT`]) where the pair's flag holds (the options' atmospheric animation,
/// `PICKUPANIM`), its new self thinking nothing while it plays.
pub(super) fn throw_rider(
    commands: &mut Commands,
    (npcs, streamer): (&Npcs, &mut Streamer),
    (rider, at, placed, health, way): (
        Entity,
        &Transform,
        &Placed,
        Option<&fight::Health>,
        &crowd::InTheWay,
    ),
    (horse, back, off): (Entity, Option<crowd::InTheWay>, Option<(Transform, bool)>),
    (heights, states, assets): (&Heights, &buildings::Buildings, &AssetServer),
) {
    if let Ok(mut entity) = commands.get_entity(horse) {
        entity.remove::<(crate::riding::Ridden, Steered)>();
        if let Some(back) = back {
            entity.insert(back);
        }
    }
    let Source::Filled(placement) = &placed.source else {
        commands.entity(rider).remove::<crate::riding::Seat>();
        return;
    };
    let mut placement = (**placement).clone();
    on_foot(&mut placement, &npcs.slots);
    let spot = match off {
        Some((horse_at, _)) => dismount_spot(&horse_at, placement.creature.0, &placement.model),
        None => Transform::from_translation(at.translation + at.rotation * Vec3::Z * THROWN_BESIDE),
    };
    let Some(stood) = health.and_then(|health| {
        stood_of(
            (&spot, way.level),
            Some(health),
            (false, false),
            Some(heights),
        )
    }) else {
        commands.entity(rider).remove::<crate::riding::Seat>();
        return;
    };
    let entity = respawn(
        commands,
        &placement,
        stood,
        (heights, states, assets),
        (&npcs.fight, &npcs.items, &npcs.horses),
    );
    commands.entity(entity).insert(Placed {
        at: placed.at,
        source: Source::Filled(Box::new(placement)),
    });
    streamer.adopt(commands, placed.at, entity);
    if off.is_some_and(|(_, clip)| clip) {
        commands.entity(entity).insert(ScriptClip::dismount());
    }
    // The rider made again leaves its place to its new self, as a `RegionChange`'s does.
    commands.entity(rider).insert(Remade).despawn();
    if off.is_some() {
        bevy::log::info!("npcs: {rider} gets off {horse} at a door, on foot as {entity}");
    } else {
        bevy::log::info!("npcs: {rider} is thrown off {horse}, on foot as {entity}");
    }
}

/// Where a rider of the type `rider` and the model `model` gets off the horse at `horse`: the
/// point by it that [`opensacred_rules::horses::point_by`] gives its dismount ([`opensacred_rules::horses::place_by`]), turned across
/// the horse (`0x59A3E0`), as the hero gets off a horse that takes no start bone.
pub(super) fn dismount_spot(horse: &Transform, rider: u32, model: &str) -> Transform {
    let facing = (horse.rotation * Vec3::X).with_y(0.0).normalize_or(Vec3::X);
    let ([x, z], [hx, hz]) = opensacred_rules::horses::point_by(
        [horse.translation.x, horse.translation.z],
        [facing.x, facing.z],
        opensacred_rules::horses::place_by(rider, &crate::riding::grn_name(model), true),
    );
    Transform::from_xyz(x, horse.translation.y, z)
        .with_rotation(hero::facing(Vec3::new(hx, 0.0, hz)))
}

/// The level of the crabs and fish, which no level's setter raises (`Placement::plain`).
pub(super) const PLAIN_LEVEL: u32 = 1;
/// Their most health, the stats' own (seen in the original, #575).
pub(super) const PLAIN_HEALTH: u32 = 100;
