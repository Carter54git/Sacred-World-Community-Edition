//! The homing fires (docs/re/arts.md, "The creatures' own spells"): the big demons' fire
//! ([`demon_fire`]) and Anducar's guard's ([`guards_fire`]), each charging at its caster's hand,
//! then homing on its target ([`HomingFire`], [`home`]).

use super::*;

/// A homing fire of a creature (the big demons' `FX_DAEMONFIRE`, 910, of the spell 50, and
/// Anducar's guard's, of 70; docs/re/arts.md, "The creatures' own spells"): held at its caster
/// for its charge, then flying at [`casts::HOMING_SPEED`] toward its target's neck in the effects'
/// frame, turning by at most [`casts::HOMING_TURN`] radians a second, for [`casts::HOMING_FLIGHT`] seconds; at its first
/// contact with the hero, on its level and within its size and the hero's, it bursts and strikes
/// it once with its damages. The big demons' flies too
/// (docs/decisions/arts.md, "Big demons' fire flies to its target").
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HomingFire {
    /// Its caster, at whose hand it charges.
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    /// The creature it homes on.
    #[serde(with = "crate::names::required")]
    pub(super) target: Entity,
    /// Its charge's seconds left.
    pub(super) charge: f32,
    /// Its flight's seconds left.
    pub(super) left: f32,
    /// Its heading's part along the ground, a unit.
    pub(super) direction: Vec2,
    /// Its heading's rise, the world heading's upward part, which its flight keeps from one move
    /// to the next as the original's keeps its heading in three dimensions (`0x5A7DBF` to
    /// `0x5A853E`; docs/re/effects.md, "The homing fires"); 0 in a save made before it was kept.
    #[serde(default)]
    pub(super) rise: f32,
    /// Its size, within which and the hero's it strikes.
    pub(super) size: f32,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
}

impl HomingFire {
    /// Its heading in the world, a unit: its part along the ground and its rise.
    pub(super) fn heading(&self) -> Vec3 {
        let rise = self.rise.clamp(-1.0, 1.0);
        let along = self.direction.normalize_or(Vec2::X) * (1.0 - rise * rise).sqrt();
        Vec3::new(along.x, rise, along.y)
    }

    /// Keeps the heading `heading` of the world for its next move: its part along the ground,
    /// the one before where it points straight up or down, and its rise.
    pub(super) fn keep(&mut self, heading: Vec3) {
        let heading = heading.normalize_or(self.heading());
        self.direction = heading.xz().normalize_or(self.direction);
        self.rise = heading.y;
    }
}

/// Anducar's guard's homing fire as its cast acts ([`HomingFire`]).
pub(super) fn guards_fire(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands, sounds, ..
    } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        damages,
        here,
        direction,
        ..
    } = *spelled;
    // The guard's fire charging at its hand, then homing (`0x528E97`), and its sound
    // as it starts (`SOUND_FX_TORCH_HIT01`).
    let mut fire = commands.spawn((
        HomingFire {
            caster: entity,
            target: cast.target,
            charge: GUARDS_FIRE_CHARGE,
            left: casts::HOMING_FLIGHT,
            direction,
            rise: 0.0,
            size: GUARDS_FIRE_SIZE,
            damages,
            level: way.level,
        },
        Transform::from_translation(here + Vec3::Y * crate::bolts::HEIGHT),
        Visibility::Inherited,
        DespawnOnExit(AppState::InGame),
    ));
    fire.insert(crate::homing_fires::Flames(
        opensacred_rules::particles::HomingKind::Guard,
    ));
    sounds.write(crate::sfx::Play {
        sound: crate::sfx::Of::Id(GUARDS_FIRE_SOUND),
        at: Some(entity),
        rate: (0.4, crate::sfx::Roll::Share(0.2)),
    });
}

/// A big demon's homing fire as its cast acts ([`HomingFire`]).
pub(super) fn demon_fire(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands,
        weather,
        sounds,
        small_fires,
        ..
    } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        damages,
        here,
        target,
        direction,
        ..
    } = *spelled;
    if target.is_none() {
        return;
    }
    // A small fire at its feet that strikes nothing (`0x527669`, #2898).
    small_fires.write(crate::fx::SmallFire {
        caster: None,
        at: here,
        object: None,
        level: way.level,
        breath: false,
    });
    // Its fire charging at its hand, a jolt of the screen and its sound (`0x5274ED`).
    let mut fire = commands.spawn((
        HomingFire {
            caster: entity,
            target: cast.target,
            charge: casts::DEMON_FIRE_CHARGE,
            left: casts::HOMING_FLIGHT,
            direction,
            rise: 0.0,
            size: casts::DEMON_FIRE_SIZE,
            damages,
            level: way.level,
        },
        Transform::from_translation(here + Vec3::Y * crate::bolts::HEIGHT),
        Visibility::Inherited,
        DespawnOnExit(AppState::InGame),
    ));
    fire.insert(crate::homing_fires::Flames(
        opensacred_rules::particles::HomingKind::Demon,
    ));
    if let Some(weather) = weather.as_mut() {
        weather.set(opensacred_rules::weather::Event::Jolt(DEMON_FIRE_JOLT));
    }
    sounds.write(crate::sfx::Play {
        sound: crate::sfx::Of::Id(DEMON_FIRE_SOUND),
        at: Some(entity),
        rate: (0.49, crate::sfx::Roll::Share(0.02)),
    });
}

/// Anducar's guard's fire's charge, size and sound as it starts (`0x7BFA90`).
pub(super) const GUARDS_FIRE_CHARGE: f32 = 0.9;
pub(super) const GUARDS_FIRE_SIZE: f32 = 50.0;
pub(super) const GUARDS_FIRE_SOUND: u32 = 708;

/// The sounds of Anducar's guard's fire in its run (`0x7BF720`), at the fire: as its charge ends
/// and it leaves (`SPELL_FIRESTRIKE`) and as it bursts (`MAGE_FEUERBALL_HIT`; docs/re/effects.md,
/// "The homing fires").
pub(super) const GUARDS_FIRE_LEAVES: u32 = 2091;
pub(super) const GUARDS_FIRE_BURSTS: u32 = 2001;

/// The jolt of the screen as a big demon's fire leaves (`0x527716`) and its sound
/// (`SOUND_FX_VAMP_SPRUNG_HIT`).
pub(super) const DEMON_FIRE_JOLT: u32 = 18;
pub(super) const DEMON_FIRE_SOUND: u32 = 2084;

/// Flies each homing fire a frame on (the object update's flag `0x10000`, `0x5A7DBF`): held at its
/// caster while it charges, then toward its target's neck while its target lives, else toward the
/// nearest foe of its caster within the hunters' reach (`0x600570`,
/// `opensacred_rules::shaddar::nearest`), else toward its caster's jittered, turning by at most
/// its turn a second, its speed and its turn the effects' frame's in three dimensions
/// (`spells::homing`, #4234), ending at its time, at a cell it may not pass, as it bursts on its
/// caster's foes within its size and theirs (`0x5B1A3D`), or at once with no burst where its target
/// is taken out of the world; Anducar's guard's sounds as it leaves and as it bursts.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn home(
    mut commands: Commands,
    (time, heights, entities): (Res<Time>, Res<Heights>, &bevy::ecs::entity::Entities),
    mut fires: Query<(
        Entity,
        &mut HomingFire,
        &mut Transform,
        Option<&crate::homing_fires::Flames>,
    )>,
    places: Query<&GlobalTransform, Without<HomingFire>>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (heroes, minds, creatures, dying, mut dice): (
        Query<(Entity, &GlobalTransform, &Body, &crate::fight::Health), Without<Dies>>,
        Query<&Mind>,
        Foes,
        Query<(), With<Dies>>,
        ResMut<crate::spells::Dice>,
    ),
    (mut hits, mut bursts, (mut sounds, mut points)): (
        MessageWriter<crate::fight::Hit>,
        MessageWriter<crate::homing_fires::Bursts>,
        (
            MessageWriter<crate::sfx::Play>,
            MessageWriter<crate::sfx::PlayAt>,
        ),
    ),
) {
    let dt = time.delta_secs();
    for (entity, mut fire, mut transform, flames) in &mut fires {
        let guards =
            flames.is_some_and(|flames| flames.0 == opensacred_rules::particles::HomingKind::Guard);
        // Its rate's factor 0.4 and up to 0.2 more, as its start's.
        let rate = (0.4, crate::sfx::Roll::Share(0.2));
        let mut burst = |at: Vec3| {
            bursts.write(crate::homing_fires::Bursts { fire: entity, at });
            if guards {
                points.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(GUARDS_FIRE_BURSTS),
                    point: at,
                    rate,
                    factor: 1.0,
                });
            }
        };
        if fire.charge > 0.0 {
            fire.charge -= dt;
            if fire.charge <= 0.0 && guards {
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(GUARDS_FIRE_LEAVES),
                    at: Some(entity),
                    rate,
                });
            }
            // In its caster's right hand (the bone 14, `0x5A3840`'s cases `0x7A` and `0xA8`).
            let hand = crate::making::bone(fire.caster, &FIRE_HAND, &children, (&bones, &worn))
                .or_else(|| {
                    places
                        .get(fire.caster)
                        .ok()
                        .map(|at| at.translation() + Vec3::Y * crate::bolts::HEIGHT)
                });
            if let Some(hand) = hand {
                transform.translation = hand;
            }
            continue;
        }
        // Its target's object destroyed, its stamp `+0x64` is another's (`0x5A7E16`–`0x5A7E29`):
        // it ends at once, bursting not, where one whose target dies flies on.
        if !entities.contains(fire.target) {
            debug!(
                "creature_casts: the fire of {} ends, its target {} gone",
                fire.caster, fire.target
            );
            commands.entity(entity).despawn();
            continue;
        }
        fire.left -= dt;
        let here = transform.translation;
        let caster = (
            fire.caster,
            heroes.contains(fire.caster),
            minds.get(fire.caster).ok(),
        );
        let foes = |on| {
            foes_of(
                caster,
                heroes
                    .iter()
                    .map(|(hero, place, body, health)| (hero, place.translation(), body, health)),
                &creatures,
                on,
            )
        };
        // Its target dead, the nearest foe of its caster within the hunters' reach of it becomes
        // its target (`0x600570`).
        if dying.contains(fire.target)
            && let Some(next) = opensacred_rules::shaddar::nearest(
                foes(fire.level)
                    .into_iter()
                    .map(|(foe, place, _)| (foe, (place - here.xz()).length_squared())),
            )
        {
            debug!(
                "creature_casts: the fire of {} turns from {} to {next}",
                fire.caster, fire.target
            );
            fire.target = next;
        }
        // Toward its target's neck, else its root, in three dimensions of the effects' frame
        // (`0x44CBB0` of the kind 3 with no jitter; #4229), its heading's rise kept from one move
        // to the next (`HomingFire::heading`); its target dead, toward its caster's, jittered by
        // `100·U − 50` along the frame's two axes on the ground, its height kept.
        let (seeks, jitter) = if dying.contains(fire.target) {
            let [x, y] = [0; 2].map(|_| 100.0 * dice.0.unit() - 50.0);
            (fire.caster, crate::iso::flight_3d([x, y, 0.0]))
        } else {
            (fire.target, Vec3::ZERO)
        };
        let aim = crate::making::bone(seeks, &[crate::making::NECK], &children, (&bones, &worn))
            .or_else(|| places.get(seeks).ok().map(GlobalTransform::translation))
            .map(|aim| aim + jitter);
        let heading = fire.heading();
        let (turned, step) = match aim {
            Some(aim) => crate::spells::homing(
                heading,
                aim - here,
                |angle| angle.min(casts::HOMING_TURN * dt),
                casts::HOMING_SPEED * dt,
            ),
            None => (
                heading,
                crate::iso::flight_3d(
                    (Vec3::from(crate::iso::in_flight_3d(heading)).normalize_or(Vec3::X)
                        * casts::HOMING_SPEED
                        * dt)
                        .into(),
                ),
            ),
        };
        fire.keep(turned);
        let next = here + step;
        let ground = next.xz();
        let cell = crate::paths::cell_of(ground.x, ground.y);
        if fire.left <= 0.0 || !heights.passes(cell, fire.level) {
            // A cell that stops it bursts it (its word `+0x74`'s bit `0x2`); its flight's end does
            // not.
            if fire.left > 0.0 {
                burst(transform.translation);
            }
            commands.entity(entity).despawn();
            continue;
        }
        // Never under the ground.
        let height = heights
            .standing(ground.x, ground.y, fire.level)
            .map_or(next.y, |floor| next.y.max(floor));
        transform.translation = Vec3::new(ground.x, height, ground.y);
        let struck: Vec<Entity> = foes(fire.level)
            .into_iter()
            .filter(|&(_, place, size)| (place - ground).length() < fire.size + size)
            .map(|(foe, ..)| foe)
            .collect();
        if struck.is_empty() {
            continue;
        }
        for target in struck {
            debug!(
                "creature_casts: the fire of {} bursts on {target}",
                fire.caster
            );
            hits.write(crate::fight::Hit {
                attacker: fire.caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(fire.damages),
                kind: crate::fight::Kind::Plain,
                word: crate::fight::Word::None,
                ward: false,
                object: true,
                weapon: None,
            });
        }
        burst(transform.translation);
        commands.entity(entity).despawn();
    }
}

/// The bone in whose hand a homing fire charges (`Bip01 R Finger31`, the bone 14 of `0x44CBB0`'s
/// table).
pub(super) const FIRE_HAND: [&str; 1] = ["Bip01 R Finger31"];
