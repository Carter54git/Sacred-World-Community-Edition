//! The flames that burst as a wave comes to them (docs/re/arts.md, "The creatures' own spells"):
//! Anducar's demon's rings ([`rings`]) and the demon prince's fan ([`fan_of_flames`]), each flame
//! a [`Flame`] that burns the foes in it ([`burn`]).

use super::*;

/// The demon prince's fan of flames as its cast acts ([`Flame`]).
pub(super) fn fan_of_flames(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands,
        heights,
        sounds,
        ..
    } = acts;
    let Caster {
        entity, mind, way, ..
    } = *caster;
    let Spelled {
        spell,
        damages,
        here,
        target,
        direction,
        ..
    } = *spelled;
    if target.is_none() {
        return;
    }
    // Its rows along the line to the target, each flame where it may be walked on,
    // bursting as the wave from the prince comes to it; its act plays 2095 and 2064.
    for &id in crate::art_sounds::act(spell) {
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(id),
            at: Some(entity),
            rate: (0.5, crate::sfx::Roll::None),
        });
    }
    let damages = casts::fan_damages(mind.creature, damages);
    for fanned in casts::fan_flames() {
        let turned = Vec2::from_angle(fanned.turn).rotate(direction);
        let at = here + Vec3::new(turned.x, 0.0, turned.y) * fanned.along;
        if !heights.walkable_on(crate::paths::cell_of(at.x, at.z), way.level) {
            continue;
        }
        let mut flame = commands.spawn((
            Flame {
                caster: entity,
                wait: fanned.wait,
                left: casts::FAN_LIFE,
                cooldown: 0.0,
                damages,
                level: way.level,
                size: casts::FAN_SIZE,
                moving_only: false,
            },
            Transform::from_translation(at + Vec3::Y * crate::bolts::HEIGHT),
            Visibility::Hidden,
            DespawnOnExit(AppState::InGame),
        ));
        // Its spikes, the wave from the prince, in his type's glow (`spikes`).
        flame.insert(crate::spikes::Raise {
            kind: SpikesKind::Prince,
            ground: Vec3::new(
                at.x,
                heights.standing(at.x, at.z, way.level).unwrap_or(at.y),
                at.z,
            ),
            origin: here,
            glow: SpikesKind::prince_glow(mind.creature),
        });
    }
}

/// Anducar's demon's rings of flames about the target's place as its cast acts ([`Flame`]).
pub(super) fn rings(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands, heights, ..
    } = acts;
    let Caster { entity, way, .. } = *caster;
    let Spelled {
        damages, target, ..
    } = *spelled;
    // Its flames about its target's place on the cells that may be walked on, each
    // bursting as the wave from that place comes to it (`0x528B72`).
    let Some(place) = target else {
        return;
    };
    for (radius, count) in casts::RINGS_OF_FLAMES {
        for k in 0..count {
            let angle = std::f32::consts::TAU * f32::from(k) / f32::from(count);
            let at = place + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius;
            if !heights.walkable_on(crate::paths::cell_of(at.x, at.z), way.level) {
                continue;
            }
            let mut flame = commands.spawn((
                Flame {
                    caster: entity,
                    wait: radius / casts::FLAMES_WAVE,
                    left: casts::FLAMES_LIFE,
                    cooldown: 0.0,
                    damages,
                    level: way.level,
                    size: casts::FLAMES_SIZE,
                    moving_only: true,
                },
                Transform::from_translation(at + Vec3::Y * crate::bolts::HEIGHT),
                Visibility::Hidden,
                DespawnOnExit(AppState::InGame),
            ));
            // Its spikes, the wave from its target's place, in white (`spikes`).
            flame.insert(crate::spikes::Raise {
                kind: SpikesKind::Demon,
                ground: Vec3::new(
                    at.x,
                    heights.standing(at.x, at.z, way.level).unwrap_or(at.y),
                    at.z,
                ),
                origin: place,
                glow: [1.0; 4],
            });
        }
    }
}

/// A flame of Anducar's demon's rings (`FX_ANDUCAR_DEMON`, 1163, of the spell 69) or of the demon
/// prince's fan (`FX_DAEMONENFUERST`, 1166, of 71): it waits for its wave, then for its life
/// strikes once a second each foe of its caster within its size and the foe's, on its level, the
/// rings' only one that walks or fights (`0x5B1947`, `0x5B1AF0`).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "CreatureFlame")]
pub struct Flame {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) wait: f32,
    pub(super) left: f32,
    pub(super) cooldown: f32,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    pub(super) size: f32,
    pub(super) moving_only: bool,
}

/// Burns each flame of the rings and of the fan ([`Flame`]): its caster's foes
/// (`fight::object_foes`), the rings' where they walk or fight: the hero moving, attacking or
/// striking, a creature walking or in a fight (its action 1, or `0x4EB890`'s target).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn burn(
    mut commands: Commands,
    time: Res<Time>,
    mut flames: Query<(Entity, &mut Flame, &Transform, &mut Visibility)>,
    heroes: Query<
        (
            Entity,
            &GlobalTransform,
            &Body,
            &crate::fight::Health,
            Has<crate::attack::Attack>,
            Has<crate::attack::Striking>,
        ),
        Without<Dies>,
    >,
    (minds, creatures): (Query<&Mind>, Foes),
    mut hits: MessageWriter<crate::fight::Hit>,
) {
    let dt = time.delta_secs();
    for (entity, mut flame, at, mut visibility) in &mut flames {
        if flame.wait > 0.0 {
            flame.wait -= dt;
            continue;
        }
        *visibility = Visibility::Inherited;
        flame.left -= dt;
        if flame.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        flame.cooldown = (flame.cooldown - dt).max(0.0);
        if flame.cooldown > 0.0 {
            continue;
        }
        let moves = |target| {
            heroes.get(target).map_or_else(
                |_| {
                    creatures
                        .get(target)
                        .is_ok_and(|(.., mind, _, _, walks)| walks || mind.fighting())
                },
                |(_, _, body, _, attacks, strikes)| body.moving().is_some() || attacks || strikes,
            )
        };
        let here = at.translation.xz();
        let struck: Vec<Entity> = foes_of(
            (
                flame.caster,
                heroes.contains(flame.caster),
                minds.get(flame.caster).ok(),
            ),
            heroes
                .iter()
                .map(|(hero, place, body, health, ..)| (hero, place.translation(), body, health)),
            &creatures,
            flame.level,
        )
        .into_iter()
        .filter(|&(target, place, size)| {
            (place - here).length() < flame.size + size && (!flame.moving_only || moves(target))
        })
        .map(|(target, ..)| target)
        .collect();
        for &target in &struck {
            debug!(
                "creature_casts: a flame of {} strikes {target}",
                flame.caster
            );
            hits.write(crate::fight::Hit {
                attacker: flame.caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(flame.damages),
                kind: crate::fight::Kind::Plain,
                word: crate::fight::Word::None,
                ward: false,
                object: true,
                weapon: None,
            });
        }
        if !struck.is_empty() {
            flame.cooldown = 1.0;
        }
    }
}
