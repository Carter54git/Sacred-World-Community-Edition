//! The Vampiress's death's kiss: its skull sent ([`kiss()`], [`Skull`]), its flight on its target
//! ([`skulls()`]), and the skulls a save keeps ([`SavedSkull`], [`saved_skulls`], [`skulls_again`])
//! (docs/re/effects.md, "The flying skull").

use super::*;

/// The death's kiss's skull 905 (`FX_FLYINGSKULL`, `0x7A6370`): its caster, the creature it homes
/// on, its direction, its curse's value and its bleeding's, its time left, and its level.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
pub(crate) struct Skull {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    #[serde(with = "crate::names::optional")]
    pub(super) target: Option<Entity>,
    pub(super) direction: Vec3,
    pub(super) curse: f32,
    pub(super) bleeds: f32,
    pub(super) left: f32,
    pub(super) level: Level,
}

impl bevy::ecs::entity::MapEntities for Skull {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.caster = mapper.get_mapped(self.caster);
        self.target = self.target.map(|target| mapper.get_mapped(target));
    }
}

/// A skull in flight as a save keeps it (#3769): its flight, its caster and its target by their
/// names, and where it is; a load sends it on again there, its look and its loop anew.
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, bevy::ecs::entity::MapEntities,
)]
pub struct SavedSkull {
    #[entities]
    pub(super) skull: Skull,
    pub(super) at: Vec3,
    /// Its look as it was (#3779).
    pub(super) look: Option<crate::flying_skulls::SavedLook>,
}

/// The skulls in flight in `world` as a save keeps them (#3769).
pub(crate) fn saved_skulls(world: &mut World) -> Vec<SavedSkull> {
    let mut skulls = world.query::<(Entity, &Skull, &Transform)>();
    skulls
        .iter(world)
        .map(|(entity, skull, at)| SavedSkull {
            skull: skull.clone(),
            at: at.translation,
            look: crate::flying_skulls::saved_look(world, entity),
        })
        .collect()
}

/// Sends a loaded save's skulls on again (#3769); one whose target the load finds not seeks
/// another.
pub(crate) fn skulls_again(world: &mut World, skulls: Vec<SavedSkull>) {
    for saved in skulls {
        let skull = Skull {
            target: crate::names::found(saved.skull.target),
            ..saved.skull
        };
        let mut made = world.spawn((
            skull,
            Transform::from_translation(saved.at),
            Visibility::Inherited,
            crate::hums::Hum(SOULS_LOOP),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(look) = saved.look {
            made.insert(crate::fx::Resumes(look));
        }
    }
}

impl Skull {
    /// Its heading, a unit vector of the world; its look turns to it (`flying_skulls`).
    pub(crate) fn heading(&self) -> Vec3 {
        self.direction
    }

    /// Its seconds left.
    pub(crate) fn seconds(&self) -> f32 {
        self.left
    }
}

/// Sends the death's kiss's skull of `caster` at `target` from `from`, her neck, with its curse's
/// value and its bleeding's, for `life` seconds on `level` (`0x51042C`, the FX event `0x75`): it
/// leaves her going straight up.
pub fn kiss(
    commands: &mut Commands,
    (caster, target): (Entity, Entity),
    from: Vec3,
    (curse, bleeds): (f32, f32),
    life: f32,
    level: Level,
) {
    commands.spawn((
        Skull {
            caster,
            target: (target != caster).then_some(target),
            direction: Vec3::Y,
            curse,
            bleeds,
            left: life,
            level,
        },
        Transform::from_translation(from),
        Visibility::Inherited,
        crate::hums::Hum(SOULS_LOOP),
        DespawnOnExit(AppState::InGame),
    ));
}

/// Flies each skull at 150 a second, turning toward its aim by at most 3 radians a second, its
/// speed and its turn the effects' frame's as a soul's ([`homing`], #4222): its target's neck,
/// else the nearest hostile creature's within about 316, else its caster's within 50 at random
/// along each of the frame's axes on the ground, rolled anew at each run (`0x5A6680` with the flag
/// `0x10000`, `0x5A7DBF`); each hostile creature it touches (20 and its
/// size) that holds no effect keyed by 1033 takes the effects 2 and 1 of its curse and 23 of its
/// bleeding for 5 s keyed by 1033, and the skull turns to the nearest other one so uncursed within
/// 1,000, ending without one (`0x5ABD80` at `0x5AF091`; docs/decisions/arts.md, "The kiss's skull
/// goes on to the nearest"); past its life or at a cell that it may
/// not pass (`Heights::passes`, `0x636D20`) it ends, and at once without its caster or where its
/// target is taken out of the world, its target's stamp another's (`0x5A7E16`–`0x5A7E29`;
/// docs/re/arts.md, "The Vampiress's", 1033).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn skulls(
    (mut commands, time, mut dice, heights, entities): (
        Commands,
        Res<Time>,
        ResMut<Dice>,
        Res<crate::terrain::Heights>,
        &bevy::ecs::entity::Entities,
    ),
    mut skulls: Query<(Entity, &mut Skull, &mut Transform)>,
    casters: Query<&Transform, (With<Body>, Without<Skull>)>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&Effects>,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Dies>, Without<Skull>),
    >,
) {
    let dt = time.delta_secs();
    let cursed =
        |effects: Option<&Effects>| effects.is_some_and(|effects| effects.holds_any(&[1033]));
    // The creatures cursed in this frame, whose effects the commands have not given yet.
    let mut given: Vec<Entity> = Vec::new();
    for (entity, mut skull, mut transform) in &mut skulls {
        // Without its caster, or its target taken out of the world, it ends; a target that dies is
        // left for the nearest (docs/re/arts.md, "The Vampiress's", 1033).
        if !casters.contains(skull.caster)
            || skull
                .target
                .is_some_and(|target| !entities.contains(target))
        {
            debug!("spells: the skull {entity} ends, its caster or target gone");
            commands.entity(entity).despawn();
            continue;
        }
        skull.left -= dt;
        let here = transform.translation;
        let level = skull.level;
        let foe = |target: Entity| {
            creatures
                .get(target)
                .ok()
                .filter(|(_, _, way, mind, health, ..)| {
                    way.level == level && mind.hostile() && health.current > 0
                })
        };
        let nearest = |within: f32, uncursed: bool, given: &[Entity]| {
            creatures
                .iter()
                .filter(|(target, at, way, mind, health, effects, _)| {
                    way.level == level
                        && mind.hostile()
                        && health.current > 0
                        && (!uncursed || (!cursed(*effects) && !given.contains(target)))
                        && (at.translation - here).length() < within
                })
                .min_by(|a, b| {
                    let d = |at: &Transform| (at.translation - here).length();
                    d(a.1).total_cmp(&d(b.1))
                })
                .map(|(target, ..)| target)
        };
        if skull.target.and_then(foe).is_none() {
            skull.target = nearest(opensacred_rules::arts::SKULL_LOOKS, false, &given);
        }
        // Its aim: its target's neck, else about its caster's, ±50 along each of the frame's axes
        // on the ground.
        let target = skull.target.and_then(foe).map(|(target, ..)| target);
        let whom = target.unwrap_or(skull.caster);
        let Some(mut aim) = crate::making::bone(whom, &SOUL_AIM, &children, (&bones, &worn))
            .or_else(|| match target {
                Some(_) => creatures.get(whom).ok().map(|(_, at, ..)| at.translation),
                None => casters.get(whom).ok().map(|at| at.translation),
            })
        else {
            commands.entity(entity).despawn();
            continue;
        };
        if target.is_none() {
            let mut jitter = || dice.0.unit() * 100.0 - 50.0;
            let (x, y) = (jitter(), jitter());
            aim += crate::iso::flight([x, y]);
        }
        let (turned, step) = homing(
            skull.direction,
            aim - here,
            |angle| angle.min(opensacred_rules::arts::SKULL_TURNS * dt),
            opensacred_rules::arts::SKULL_SPEED * dt,
        );
        skull.direction = turned;
        let next = here + step;
        transform.translation = next;
        let cell = crate::paths::cell_of(next.x, next.z);
        if skull.left <= 0.0 || !heights.passes(cell, level) {
            commands.entity(entity).despawn();
            continue;
        }
        let touched: Vec<(Entity, f32)> = creatures
            .iter()
            .filter(|(target, at, way, mind, health, effects, size)| {
                let reach = opensacred_rules::arts::SKULL_REACH
                    + size.map_or(arrows::size(0), |size| size.0);
                way.level == level
                    && mind.hostile()
                    && health.current > 0
                    && !cursed(*effects)
                    && !given.contains(target)
                    && (at.translation - next).xz().length() < reach
            })
            .map(|(target, .., size)| (target, size.map_or(arrows::size(0), |size| size.0)))
            .collect();
        if touched.is_empty() {
            continue;
        }
        let effect = |id, value| Effect {
            art: 1033,
            level: 1,
            ..Effect::new(id, value)
        };
        let curse = [
            (
                effect(opensacred_rules::fight::effects::DEFENCE, skull.curse),
                opensacred_rules::arts::CURSE_SECONDS,
            ),
            (
                effect(opensacred_rules::fight::effects::ATTACK, skull.curse),
                opensacred_rules::arts::CURSE_SECONDS,
            ),
            (
                effect(opensacred_rules::arts::BLEEDS, skull.bleeds),
                opensacred_rules::arts::CURSE_SECONDS,
            ),
        ];
        let caster = skull.caster;
        for (target, size) in touched {
            debug!("spells: the skull {entity} curses {target}");
            // Its effects from her, by whom its bleeding strikes (`0x5604F5`).
            commands
                .entity(target)
                .entry::<Effects>()
                .or_default()
                .and_modify(move |mut effects| {
                    for (effect, seconds) in curse {
                        effects.add_from(effect, seconds, caster);
                    }
                });
            // Its object 862 (`FX_VAMP_SM_HIT`) at the target, looping `VAMP_BLUTKUSS` while it
            // lives (`bite_sights`, #2028, #3062).
            crate::bite_sights::curse(&mut commands, target, size);
            given.push(target);
        }
        // On to the nearest uncursed hostile creature within 1,000, else it ends.
        skull.target = nearest(opensacred_rules::arts::SKULL_NEXT, true, &given);
        if skull.target.is_none() {
            commands.entity(entity).despawn();
        }
    }
}
