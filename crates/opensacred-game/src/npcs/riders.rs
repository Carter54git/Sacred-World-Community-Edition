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

/// Builds a fill's black horse's rider placement and level (`FillSector` at `0x47E863`–`0x47EFA5`,
/// #2288): a 256 at `cell` and `heading`, a hostile boss of the undead's side at the run's level
/// `shared` held as a boss's (`0x564D60(L, 1, 0)`), holding the magic short bow or the tribal
/// axe by a coin, with `made` matching whether the run was inside an `Enter`.
pub(super) fn build_black_rider(
    npcs: &mut Npcs,
    (cell, heading, made): ((u32, u32), f32, (bool, bool)),
    (shared, values, rng): (u32, Option<&spawning::SpawnValues>, &mut spawning::Rng),
) -> Option<(Placement, u32)> {
    if !npcs.templates.contains_key(&minds::BLACK_RIDER) {
        let assets_dir = npcs.makers.assets.clone();
        let _ = npcs.template(minds::BLACK_RIDER, &assets_dir);
    }
    let mut rider = npcs.templates.get(&minds::BLACK_RIDER)?.clone();
    rider.cell = cell;
    rider.heading = heading;
    rider.made = made;
    let coin = usize::try_from(rng.below(2)).unwrap_or(0);
    let weapon = BLACK_RIDER_WEAPONS[coin.min(1)];
    if let Some(gear) = npcs.gear.get(&weapon) {
        let held_items = [(weapon, gear.category, gear.kind)];
        rider.holding = InHand::of(held_items);
        rider.equipment = gear
            .model
            .clone()
            .zip(hands(&held_items).first().copied().flatten())
            .map(|(model, hand)| Held {
                item: weapon,
                model,
                texture: gear.texture.clone(),
                hand,
                mount: Mount::held(weapon, gear.parent, gear.category),
                slot: None,
            })
            .into_iter()
            .collect();
        rider.held = held_class(&held_items);
        rider.ranged = ranged(&held_items);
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
    let level = fight::Rank::Boss.held(shared, values, minds::BLACK_RIDER, big, &npcs.fight);
    Some((rider, level))
}

/// Makes a fill's black horse's rider (`FillSector` at `0x47E863`–`0x47EFA5`, #2288;
/// docs/decisions/spawning.md, "Black riders carried by their horses"): built by
/// [`build_black_rider`], spawned and seated on `horse` ([`seat_rider`]), persisted as `Filled`
/// (inside an `Enter`) or `RegionFilled` (from `FillRegion`).
pub(super) fn black_rider(
    commands: &mut Commands,
    (npcs, streamer): (&mut Npcs, &mut Streamer),
    (at, cell, heading, horse, persistent): ((u32, u32), (u32, u32), f32, Entity, bool),
    (shared, values, rng): (u32, Option<&spawning::SpawnValues>, &mut spawning::Rng),
    (heights, states, assets): (&Heights, &buildings::Buildings, &AssetServer),
) {
    let made = (!persistent, false);
    let Some((rider, level)) =
        build_black_rider(npcs, (cell, heading, made), (shared, values, rng))
    else {
        return;
    };
    let entity = spawn(
        commands,
        &rider,
        heights,
        states,
        assets,
        (
            level,
            &npcs.fight,
            (&npcs.items, &npcs.sockets),
            &npcs.horses,
        ),
    );
    let source = if persistent {
        Source::RegionFilled(Box::new(rider))
    } else {
        Source::Filled(Box::new(rider))
    };
    let placed = Placed { at, source };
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
/// #2288; docs/decisions/spawning.md, "Black riders carried by their horses"): its model's `Bip01`
/// on the horse's `horse_bone` (`riding::Seat`), at the horse's
/// place, its moves at the horse's speeds by its class's pace, and the horse out of the way
/// under it, carried ([`carry_riders`]).
pub(crate) fn seat_rider(world: &mut bevy::prelude::World, rider: Entity, horse: Entity) {
    let (Some(at), Some(kind), Some((creature, horse_speeds))) = (
        world.get::<Transform>(horse).copied(),
        world.get::<crate::riding::Horse>(horse).copied(),
        world.get::<ai::Mind>(horse).map(|mind| {
            let live =
                world.get::<fight::Combat>(horse).is_some() || mind.speed > 0.0 || mind.run > 0.0;
            (mind.creature, live.then_some([mind.speed, mind.run]))
        }),
    ) else {
        return;
    };
    let Some(npcs) = world.get_resource::<Npcs>() else {
        return;
    };
    let speeds = horse_speeds.unwrap_or_else(|| {
        let pace = npcs.horse_row(kind.class).pace_factor();
        npcs.speeds_of(creature).map(|s| f32::from(s) * pace)
    });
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

/// Carries each NPC's horse under its rider (the rider's moves handed to its horse, `0x4F4770`;
/// docs/decisions/spawning.md, "Black riders carried by their horses"),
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
    mut riders: Query<
        (
            Entity,
            &Transform,
            &crate::riding::Seat,
            (
                Option<&mut Walk>,
                Option<&mut ai::Mind>,
                Has<Dies>,
                Has<GetsOff>,
            ),
            (&Placed, Option<&fight::Health>, &crowd::InTheWay),
        ),
        (Without<hero::Body>, Without<crate::riding::Horse>),
    >,
    mut horses: Query<
        (
            &mut Transform,
            &mut Steered,
            Option<&crate::riding::Ridden>,
            Option<&ai::Mind>,
            Option<&fight::Combat>,
            Has<Dies>,
        ),
        With<crate::riding::Horse>,
    >,
) {
    for (rider, at, seat, (mut walk, mut rider_mind, dying, gets_off), (placed, health, way)) in
        &mut riders
    {
        let Some(horse) = seat.ridden() else {
            continue;
        };
        let alive = matches!(horses.get(horse), Ok((.., false)));
        if dying {
            // Its horse let go, back in the way.
            if let Ok((_, _, Some(ridden), ..)) = horses.get(horse) {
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
                    horses.get(horse).ok().and_then(|(_, _, ridden, ..)| {
                        ridden.and_then(crate::riding::Ridden::way).copied()
                    }),
                    off,
                ),
                (&heights, &states, &assets),
            );
            continue;
        }
        if let Ok((mut transform, mut steered, _, horse_mind, horse_combat, _)) =
            horses.get_mut(horse)
        {
            if let Some(horse_mind) =
                horse_mind.filter(|m| horse_combat.is_some() || m.speed > 0.0 || m.run > 0.0)
            {
                if let Some(mind) = rider_mind.as_deref_mut() {
                    mind.thinks.speed = horse_mind.speed;
                    mind.thinks.run = horse_mind.run;
                }
                if let Some(walk) = walk.as_deref_mut() {
                    let next = if walk.runs {
                        horse_mind.run
                    } else {
                        horse_mind.speed
                    };
                    if (walk.speed - next).abs() > f32::EPSILON {
                        walk.speed = next;
                    }
                }
            }
            transform.translation = at.translation;
            transform.rotation = at.rotation;
            let gait = walk
                .as_deref()
                .filter(|walk| walk.moved)
                .map(|walk| walk.runs);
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
    let (placement, persistent) = match &placed.source {
        Source::Filled(placement) => (placement, false),
        Source::RegionFilled(placement) => (placement, true),
        Source::Kept(_) => {
            commands.entity(rider).remove::<crate::riding::Seat>();
            return;
        }
    };
    let mut placement = (**placement).clone();
    on_foot(&mut placement, &npcs.slots);
    let horse_at = off.map_or(*at, |(horse_at, _)| horse_at);
    let spot = dismount_spot(&horse_at, placement.creature.0, &placement.model);
    let spot = walkable_dismount_spot(heights, way.level, spot, horse_at.translation);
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
        (&npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
    );
    let mut landed = spot;
    if let Some(y) = heights.standing(landed.translation.x, landed.translation.z, way.level) {
        landed.translation.y = y;
    }
    commands.entity(entity).insert(landed);
    let source = if persistent {
        Source::RegionFilled(Box::new(placement))
    } else {
        Source::Filled(Box::new(placement))
    };
    let standing = crate::music::sector_of(landed.translation.x, landed.translation.z);
    let sector = if streamer.is_loaded(standing) || !streamer.is_loaded(placed.at) {
        standing
    } else {
        placed.at
    };
    commands
        .entity(entity)
        .insert(Placed { at: sector, source });
    streamer.adopt(commands, sector, entity);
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
/// horse's own centre for [`opensacred_rules::horses::by_start_bone`] riders, else the point by it
/// that [`opensacred_rules::horses::point_by`] gives its dismount
/// ([`opensacred_rules::horses::place_by`]), turned across the horse (`0x59A3E0`).
pub(super) fn dismount_spot(horse: &Transform, rider: u32, model: &str) -> Transform {
    let facing = (horse.rotation * Vec3::X).with_y(0.0).normalize_or(Vec3::X);
    if opensacred_rules::horses::by_start_bone(rider) {
        return Transform::from_translation(horse.translation)
            .with_rotation(hero::facing(Vec3::new(-facing.z, 0.0, facing.x)));
    }
    let ([x, z], [hx, hz]) = opensacred_rules::horses::point_by(
        [horse.translation.x, horse.translation.z],
        [facing.x, facing.z],
        opensacred_rules::horses::place_by(rider, &crate::riding::grn_name(model), true),
    );
    Transform::from_xyz(x, horse.translation.y, z)
        .with_rotation(hero::facing(Vec3::new(hx, 0.0, hz)))
}

/// Checks that `spot` lies on a walkable cell of `heights` on `level`, falling back to `fallback`
/// (the horse's own place, `0x551E40`) when it does not.
pub(super) fn walkable_dismount_spot(
    heights: &Heights,
    level: crate::terrain::Level,
    mut spot: Transform,
    fallback: Vec3,
) -> Transform {
    if !heights.walkable_on(
        crate::paths::cell_of(spot.translation.x, spot.translation.z),
        level,
    ) {
        spot.translation.x = fallback.x;
        spot.translation.z = fallback.z;
    }
    spot
}

/// The level of the crabs and fish, which no level's setter raises (`Placement::plain`).
pub(super) const PLAIN_LEVEL: u32 = 1;
/// Their most health, the stats' own (seen in the original, #575).
pub(super) const PLAIN_HEALTH: u32 = 100;

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn start_bone_npc_dismounts_at_horse_centre_and_blocked_cell_falls_back() {
        let horse = Transform::from_xyz(100.0, 3.0, 200.0);
        let start_bone = dismount_spot(&horse, 309, "models/6651-blackrider.glb");
        assert!((start_bone.translation - horse.translation).length() < 1e-4);
        assert!((start_bone.rotation * Vec3::X - hero::facing(Vec3::Z) * Vec3::X).length() < 1e-4);
        let non_start_bone = dismount_spot(&horse, 256, "models/6651-blackrider.glb");
        assert!((non_start_bone.translation - Vec3::new(95.0, 3.0, 200.0)).length() < 1e-4);
        let fallback =
            walkable_dismount_spot(&Heights::default(), None, non_start_bone, horse.translation);
        assert!((fallback.translation - horse.translation).xz().length() < 1e-4);
    }

    #[test]
    fn carry_riders_updates_mounted_npc_speeds_from_live_horse_mind() {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ));
        let world = app.world_mut();
        world.insert_resource(Npcs::bare(&[]));
        let streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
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
        }));
        world.insert_resource(streamer);
        world.insert_resource(Heights::default());
        world.insert_resource(buildings::Buildings::default());
        let mut horse_mind = ai::Mind::new(
            Vec3::ZERO,
            1,
            (false, false),
            None,
            [110.0, 220.0],
            (261, 4),
        );
        horse_mind.speed = 110.0;
        horse_mind.run = 220.0;
        let horse = world
            .spawn((
                Transform::default(),
                crate::riding::Horse { class: 1 },
                Steered::default(),
                horse_mind,
            ))
            .id();
        let rider = world
            .spawn((
                Transform::default(),
                ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (256, 2)),
                Walk::run(Vec3::new(300.0, 0.0, 0.0), None, 300.0),
                Placed {
                    at: (0, 0),
                    source: Source::Filled(Box::default()),
                },
                crowd::InTheWay::of(0, 0, None),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [150.0, 300.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world.run_system_once(carry_riders).unwrap();
        let mind = world.get::<ai::Mind>(rider).unwrap();
        assert_eq!(mind.thinks.speed, 110.0);
        assert_eq!(mind.thinks.run, 220.0);
        assert_eq!(world.get::<Walk>(rider).unwrap().speed, 220.0);
    }

    #[test]
    fn throw_rider_on_horse_death_uses_dismount_spot_with_walkability_fallback() {
        // docs/re/horses.md, "Getting off and being thrown off" (`0x53ECA0`, `0x551E40`,
        // `0x59A3E0`): thrown NPC riders land at `dismount_spot`, falling back to the horse's
        // centre when that cell is unwalkable.
        use bevy::asset::AssetApp;
        use bevy::ecs::system::SystemState;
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

        let run = |heights: Heights| -> Transform {
            let mut app = App::new();
            app.add_plugins((
                bevy::prelude::MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
            ))
            .init_asset::<Gltf>()
            .init_asset::<GltfNode>()
            .init_asset::<WorldAsset>()
            .init_asset::<Image>();
            let world = app.world_mut();
            let npcs = Npcs::bare(&[]);
            let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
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
            }));
            let states = buildings::Buildings::default();
            let horse_at = Transform::from_translation(crate::iso::ground(10.5, 10.5));
            let horse = world.spawn(horse_at).id();
            let mut placement = Placement {
                creature: (256, 0, 0),
                model: "models/6651-blackrider.glb".to_owned(),
                rides: true,
                ..Placement::default()
            };
            placement.speed = [70.0, 180.0];
            let placed = Placed {
                at: (0, 0),
                source: Source::Filled(Box::new(placement)),
            };
            let health = fight::Health {
                current: 100,
                most: 100,
                level: 1,
            };
            let way = crowd::InTheWay::of(0, 0, None);
            let rider = world.spawn(horse_at).id();
            let mut state = SystemState::<(Commands, Res<AssetServer>)>::new(world);
            let (mut commands, assets) = state.get_mut(world).expect("throw_rider state");
            throw_rider(
                &mut commands,
                (&npcs, &mut streamer),
                (rider, &horse_at, &placed, Some(&health), &way),
                (horse, None, None),
                (&heights, &states, &assets),
            );
            state.apply(world);
            world
                .query_filtered::<&Transform, With<Placed>>()
                .single(world)
                .copied()
                .expect("respawned rider")
        };

        let horse_at = Transform::from_translation(crate::iso::ground(10.5, 10.5));
        let expected = dismount_spot(&horse_at, 256, "models/6651-blackrider.glb");
        // Walkable cell: lands at `dismount_spot` (`-5` along X), not `THROWN_BESIDE` (`+60` Z).
        let on_open = run(open_heights());
        assert!(
            (on_open.translation - expected.translation).xz().length() < 1e-2,
            "open: actual={:?} expected={:?}",
            on_open.translation,
            expected.translation
        );
        // Unwalkable cell: falls back to the horse's own centre (`0x551E40`).
        let on_blocked = run(Heights::default());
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
