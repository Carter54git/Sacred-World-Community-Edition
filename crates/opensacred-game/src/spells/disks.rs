//! The disks that fly on their targets: the Daemon's hell disk, the Mage's purgatory and the Wood
//! Elf's lost souls ([`Disk`], [`Flight`], [`HellDisk`]), the purgatory made ([`purgatory()`]),
//! their flights ([`disk`], [`hell_disk`], [`disk_way`], [`homing`], [`homed`]) and the purgatory's
//! end at a cell it may not pass ([`quench`]) (docs/re/effects.md, "The hell disk", "The
//! purgatory").

use super::*;

/// The bone a soul turns toward, its target's or its caster's, else the root: `0x44CBB0`'s bone of
/// the kind 3, the neck, its second argument 1 asking for no jitter of its own (#4229).
pub(super) const SOUL_AIM: [&str; 1] = [crate::making::NECK];

/// The Daemon's hell disk, the Mage's purgatory or a lost soul of the Wood Elf's: its caster, the
/// creature it homes on, the one it struck last, its damages, its level, its time left, its
/// cooldown, its speed, how near it strikes a creature with the creature's size, whether it
/// strikes every creature within its reach rather than the first it touches (the purgatory's),
/// and how it flies.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
pub(super) struct Disk {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    #[serde(with = "crate::names::optional")]
    pub(super) target: Option<Entity>,
    #[serde(with = "crate::names::optional")]
    pub(super) last: Option<Entity>,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    pub(super) left: f32,
    pub(super) cooldown: f32,
    pub(super) speed: f32,
    pub(super) reach: f32,
    pub(super) all: bool,
    pub(super) flight: Flight,
}

/// How a [`Disk`] flies: homing over the ground at once (the purgatory's), along a soul's heading
/// in three dimensions turning at its turn a second (#2058), or along the hell disk's, turning
/// past its slack toward its target's neck or a point over its caster's (#2115).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "DiskFlight")]
pub(super) enum Flight {
    Homes,
    Soul { heading: Vec3, turn: f32 },
    HellDisk { heading: Vec3 },
}

/// The Daemon's hell disk (1005, `0x527BA9`); its look is `hell_disks`'.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct HellDisk;

/// The Mage's objects' loops while they live: the purgatory's `MAGE_HELLFIRE_LOOP`
/// (`cParticleSystem_hellFire`, 820, `0x776860`) and the fire spiral's `MAGE_FIRECIRCLE_LOOP`,
/// which the first of its five flames alone starts (`cParticleSystem_fireCircle`, 790, `0x775DF0`,
/// the event's `+0x38` 0).
pub(super) const HELLFIRE_LOOP: u32 = 2006;
/// Makes the purgatory's disk at `point`, the Mage's (`hero`) or a creature's (#1854): it flies
/// among what is hostile to its caster on the level `on` for the record's value 0 in seconds,
/// striking all it touches once a second, its loop at it ([`HELLFIRE_LOOP`]), its look its system's
/// on the ground under it (`purgatories`).
pub(crate) fn purgatory(
    commands: &mut Commands,
    hero: bool,
    (record, level): (&opensacred_data::tables::Spell, u32),
    (caster, on): (Entity, Level),
    point: Vec3,
    damages: [f32; 4],
) {
    commands.spawn((
        Disk {
            caster,
            target: None,
            last: None,
            damages,
            level: on,
            left: fight_seconds(spells::value(record, 0, level)),
            cooldown: 0.0,
            speed: spells::PURGATORY_SPEED,
            reach: spells::DISK_REACH,
            all: true,
            flight: Flight::Homes,
        },
        Transform::from_translation(point),
        Visibility::Inherited,
        crate::hums::Hum(HELLFIRE_LOOP),
        crate::purgatories::Look { hero, level: on },
        DespawnOnExit(AppState::InGame),
    ));
}

/// A hell disk's move of `dt` seconds at `speed` along its `heading` in three dimensions on its
/// `level` (`0x5A7F4B`, #2115), toward `aim`, its target's neck, else its root, else 50 of the
/// models' frame over its caster's neck, where it `hovers`, slowing within 10 and stopping within
/// 6, or a point of its way there ([`disk_way`]); its heading turns toward its aim once more than
/// its slack off it. Its speed, its turns and
/// its distances are the effects' frame's ([`homing`], #4234). A cell it may not pass
/// turns it back about the vertical and undoes its move; at or below the ground the vertical part
/// of its heading flips (`0x5A7F4B`), here only while it goes down, so that it does not flip back
/// and forth below the ground. Its new heading.
pub(super) fn hell_disk(
    transform: &mut Transform,
    heading: Vec3,
    (aim, hovers): (Vec3, bool),
    (speed, dt): (f32, f32),
    level: Level,
    heights: &crate::terrain::Heights,
) -> Vec3 {
    let to = aim - transform.translation;
    let travel = if hovers {
        speed * dt * spells::disk_slows(Vec3::from(crate::iso::in_flight_3d(to)).length())
    } else {
        speed * dt
    };
    let (turned, step) = homing(heading, to, |angle| spells::disk_turns(angle, dt), travel);
    let mut heading = turned;
    let next = transform.translation + step;
    if heights.passes(crate::paths::cell_of(next.x, next.z), level) {
        transform.translation = next;
    } else {
        heading = Vec3::new(-heading.x, heading.y, -heading.z);
    }
    let here = transform.translation;
    if heading.y < 0.0
        && heights
            .standing(here.x, here.z, level)
            .is_some_and(|ground| here.y <= ground)
    {
        heading.y = -heading.y;
    }
    heading
}

/// Where a hell disk at `from` heads on its way to `aim` over the cells it may pass (`passes`):
/// `aim` itself while the line to it on the ground crosses only those, else the centre of the
/// farthest cell of the way of the fewest steps to a cell beside `aim`'s
/// (`opensacred_rules::ways::path_beside`, within its window of 64 cells about the disk's) that the
/// line from the disk reaches, at `aim`'s height, so that it flies round a wall or a fence that
/// the original's beats against (#4330; docs/decisions/arts.md, "Hell disk finds its way round
/// what blocks it"); `aim` itself again where the way's end is reached and `aim`'s own cell may
/// not be passed. `None` where no way leads there.
pub(super) fn disk_way(
    from: Vec3,
    aim: Vec3,
    passes: impl Fn(crate::paths::Cell) -> bool,
) -> Option<Vec3> {
    let (here, there) = (from.xz(), aim.xz());
    if crate::paths::clear(here, there, &passes) {
        return Some(aim);
    }
    let way = crate::paths::path_beside(
        (crate::paths::cell_of(here.x, here.y), ()),
        crate::paths::cell_of(there.x, there.y),
        |()| true,
        |(cell, ())| {
            crate::paths::around(cell, &passes)
                .map(|next| (next, ()))
                .collect()
        },
    )?;
    let point = way
        .iter()
        .skip(1)
        .rev()
        .map(|&(cell, ())| crate::paths::centre(cell))
        .find(|&point| crate::paths::clear(here, point, &passes));
    Some(point.map_or(aim, |point| Vec3::new(point.x, aim.y, point.y)))
}

/// How long a hell disk that found no way to a creature leaves it be (#4330): a foe it may not
/// reach is not taken again, nor a way to its caster searched again, for so many seconds.
pub(super) const UNREACHED: f32 = 1.0;

/// A homing flight's turn toward the world's line `to` and its step of `travel` in the effects'
/// frame ([`opensacred_rules::flight::homing`]): its new heading and its step, both the world's.
pub(crate) fn homing(
    heading: Vec3,
    to: Vec3,
    turn: impl Fn(f32) -> f32,
    travel: f32,
) -> (Vec3, Vec3) {
    let (heading, step) = flight::homing(
        iso::fx_frame(),
        iso::point(heading),
        iso::point(to),
        turn,
        travel,
    );
    (iso::from_point(heading), iso::from_point(step))
}

/// Flies each hell disk on its target at its speed, the nearest hostile creature within its
/// look else, hovering over its caster with none ([`hell_disk`]), round what blocks its line by
/// a way over the cells it may pass, leaving a foe that no way reaches for a moment
/// ([`disk_way`], [`UNREACHED`]); once a second it strikes the
/// first creature it touches and turns to the nearest other, else the same (`0x5A7DEC`,
/// `0x5AF93F`). A soul flies along its heading, which turns toward its target's neck, else its
/// caster's within 50 at random along each of the effects' frame's axes on the ground, rolled anew
/// at each run, at its turn a second at most (`0x5A7DBF`, #2058), its speed and its turn the
/// frame's ([`homing`], #4234). The purgatory homes over the ground. A creature's flies at the
/// nearest of its foes within its look, else over its caster, and strikes each it touches
/// ([`fight::object_foes`]; docs/re/arts.md, "The Mage's other spells"). Each ends with its time,
/// or at once with its caster gone from the world ([`fight::caster_here`]); a soul and a hell disk
/// end at once too where their target is taken out of the world, its stamp another's
/// (`0x5A7E16`–`0x5A7E29`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn disk(
    (mut commands, time, mut dice, mut hits, heights): (
        Commands,
        Res<Time>,
        ResMut<Dice>,
        MessageWriter<fight::Hit>,
        Res<crate::terrain::Heights>,
    ),
    mut disks: Query<(Entity, &mut Disk, &mut Transform)>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (casters, minds, entities): (
        Query<&GlobalTransform, Without<Disk>>,
        Query<&ai::Mind>,
        &bevy::ecs::entity::Entities,
    ),
    bodies: Query<(Entity, &GlobalTransform, &Body, &Health), Without<Dies>>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Disk>, Without<Dies>),
    >,
    mut unreached: Local<std::collections::HashMap<(Entity, Entity), f32>>,
) {
    let dt = time.delta_secs();
    unreached.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    for (entity, mut disk, mut transform) in &mut disks {
        disk.left -= dt;
        disk.cooldown = (disk.cooldown - dt).max(0.0);
        let caster = (
            bodies.contains(disk.caster),
            minds.get(disk.caster).ok().map(|mind| &mind.thinks),
        );
        // The homing flight's (the flag `0x10000`, a soul's and a hell disk's), not the
        // purgatory's way to its target.
        let target_gone = disk.flight != Flight::Homes
            && disk.target.is_some_and(|target| !entities.contains(target));
        if disk.left <= 0.0 || !fight::caster_here(caster) || target_gone {
            commands.entity(entity).despawn();
            continue;
        }
        let here = transform.translation.xz();
        let level = disk.level;
        // A creature's (#1854) flies at the nearest of its foes within its look, the hero and its
        // followers among them, else over its caster, and strikes those it touches.
        if !bodies.contains(disk.caster) {
            let caster = (disk.caster, false, minds.get(disk.caster).ok());
            let foes = fight::object_foes(
                caster,
                bodies
                    .iter()
                    .map(|(hero, at, body, health)| (hero, at.translation(), body, health)),
                creatures
                    .iter()
                    .map(|(target, at, way, mind, health, size)| {
                        (target, at.translation(), way, mind, health, size)
                    }),
                level,
            );
            let toward = foes
                .iter()
                .map(|&(_, at, _)| at)
                .filter(|&at| (at - here).length() < spells::DISK_LOOKS)
                .min_by(|a, b| (*a - here).length().total_cmp(&(*b - here).length()))
                .or_else(|| {
                    casters
                        .get(disk.caster)
                        .ok()
                        .map(|at| at.translation().xz())
                });
            if let Some(toward) = toward {
                let next = homed(here, toward, disk.speed * dt);
                transform.translation = Vec3::new(next.x, transform.translation.y, next.y);
            }
            if disk.cooldown > 0.0 {
                continue;
            }
            let here = transform.translation.xz();
            for (target, at, size) in foes {
                if (at - here).length() < disk.reach + size {
                    debug!("spells: {entity} of {} strikes {target}", disk.caster);
                    hits.write(fight::Hit {
                        attacker: disk.caster,
                        target,
                        share: 1.0,
                        ranged: false,
                        art: None,
                        fixed: Some(disk.damages),
                        kind: fight::Kind::Plain,
                        word: fight::Word::None,
                        ward: true,
                        object: true,
                    });
                    disk.cooldown = BEAT;
                }
            }
            continue;
        }
        // The foes it found no way to lately, which it leaves be ([`UNREACHED`]).
        let unreachable: Vec<Entity> = unreached
            .keys()
            .filter(|&&(disk, _)| disk == entity)
            .map(|&(_, target)| target)
            .collect();
        let live = |target: Entity| {
            creatures
                .get(target)
                .ok()
                .filter(|(_, _, way, mind, health, _)| {
                    !unreachable.contains(&target)
                        && way.creature
                        && way.level == level
                        && mind.hostile()
                        && health.current > 0
                })
        };
        let nearest = |not: Option<Entity>| {
            creatures
                .iter()
                .filter(|(target, at, way, mind, health, _)| {
                    Some(*target) != not
                        && !unreachable.contains(target)
                        && way.creature
                        && way.level == level
                        && mind.hostile()
                        && health.current > 0
                        && (at.translation().xz() - here).length() < spells::DISK_LOOKS
                })
                .min_by(|a, b| {
                    let d = |at: &GlobalTransform| (at.translation().xz() - here).length();
                    d(a.1).total_cmp(&d(b.1))
                })
                .map(|(target, ..)| target)
        };
        if disk.target.and_then(live).is_none() {
            disk.target = nearest(None);
        }
        let goal = disk.target.and_then(live).map(|(target, ..)| target);
        let toward = match goal {
            Some(target) => casters.get(target).ok().map(|at| at.translation().xz()),
            None => casters
                .get(disk.caster)
                .ok()
                .map(|at| at.translation().xz()),
        };
        match disk.flight {
            Flight::Soul { heading, turn } => {
                let whom = goal.unwrap_or(disk.caster);
                let neck = crate::making::bone(whom, &SOUL_AIM, &children, (&bones, &worn))
                    .or_else(|| casters.get(whom).ok().map(GlobalTransform::translation));
                if let Some(mut point) = neck {
                    if goal.is_none() {
                        // Along each of the frame's axes on the ground, its height kept.
                        let mut jitter = || dice.0.unit() * 100.0 - 50.0;
                        let (x, y) = (jitter(), jitter());
                        point += crate::iso::flight([x, y]);
                    }
                    let (turned, step) = homing(
                        heading,
                        point - transform.translation,
                        |angle| angle.min(turn * dt),
                        disk.speed * dt,
                    );
                    transform.translation += step;
                    disk.flight = Flight::Soul {
                        heading: turned,
                        turn,
                    };
                }
            }
            Flight::HellDisk { heading } => {
                let at = |whom: Entity| casters.get(whom).ok().map(GlobalTransform::translation);
                let neck = |whom: Entity| {
                    crate::making::bone(whom, &[crate::making::NECK], &children, (&bones, &worn))
                        .or_else(|| at(whom))
                };
                let aim = match goal {
                    Some(target) => neck(target),
                    None => neck(disk.caster)
                        .map(|neck| neck + Vec3::Y * spells::DISK_HOVERS * crate::iso::MODEL_SCALE),
                };
                if let Some(aim) = aim {
                    // Round what blocks the line to it, by a way over the cells it may pass; a
                    // foe that no way reaches is left for another, and with no way to its caster
                    // it flies straight on, as the original's does (#4330).
                    let whom = goal.unwrap_or(disk.caster);
                    let toward = match unreached.entry((entity, whom)) {
                        std::collections::hash_map::Entry::Occupied(_) => aim,
                        std::collections::hash_map::Entry::Vacant(left) => {
                            disk_way(transform.translation, aim, |cell| {
                                heights.passes(cell, level)
                            })
                            .unwrap_or_else(|| {
                                debug!("spells: {entity} finds no way to {whom}");
                                left.insert(UNREACHED);
                                aim
                            })
                        }
                    };
                    let heading = hell_disk(
                        &mut transform,
                        heading,
                        (toward, goal.is_none() && toward == aim),
                        (disk.speed, dt),
                        level,
                        &heights,
                    );
                    disk.flight = Flight::HellDisk { heading };
                }
            }
            Flight::Homes => {
                if let Some(toward) = toward {
                    let next = homed(here, toward, disk.speed * dt);
                    transform.translation = Vec3::new(next.x, transform.translation.y, next.y);
                }
            }
        }
        if disk.cooldown > 0.0 {
            continue;
        }
        let here = transform.translation.xz();
        let touched: Vec<Entity> = creatures
            .iter()
            .filter(|(_, at, way, mind, health, size)| {
                way.creature
                    && way.level == level
                    && mind.hostile()
                    && health.current > 0
                    && (at.translation().xz() - here).length()
                        < disk.reach + size.map_or(arrows::size(0), |size| size.0)
            })
            .map(|(target, ..)| target)
            .take(if disk.all { usize::MAX } else { 1 })
            .collect();
        let Some(&struck) = touched.first() else {
            continue;
        };
        for &target in &touched {
            debug!("spells: {entity} strikes {target} for {:?}", disk.damages);
            hits.write(fight::Hit {
                attacker: disk.caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(disk.damages),
                kind: fight::Kind::Plain,
                word: fight::Word::None,
                ward: true,
                object: true,
            });
        }
        disk.cooldown = BEAT;
        disk.last = Some(struck);
        disk.target = nearest(Some(struck)).or(Some(struck));
    }
}

/// The purgatory's place on the ground after it homes from `here` toward `toward` by `travel` of
/// the effects' frame, never past it ([`opensacred_rules::flight::homed`]).
pub(super) fn homed(here: Vec2, toward: Vec2, travel: f32) -> Vec2 {
    let next = flight::homed(iso::fx_frame(), iso::spot(here), iso::spot(toward), travel);
    iso::from_spot(next)
}

/// Ends each purgatory at once at a cell that it may not pass, after its move and its strikes,
/// the hero's and a creature's (`0x5A7B7F`, `0x636D20`): its look goes with it, its flames too
/// (`purgatories::Quenched`).
pub(super) fn quench(
    mut commands: Commands,
    heights: Res<crate::terrain::Heights>,
    disks: Query<(Entity, &Disk, &Transform)>,
    mut quenched: MessageWriter<crate::purgatories::Quenched>,
) {
    for (entity, disk, transform) in &disks {
        let at = transform.translation;
        if disk.flight == Flight::Homes
            && disk.left > 0.0
            && !heights.passes(crate::paths::cell_of(at.x, at.z), disk.level)
        {
            debug!("spells: the purgatory {entity} ends at a cell that it may not pass");
            quenched.write(crate::purgatories::Quenched(entity));
            commands.entity(entity).despawn();
        }
    }
}
