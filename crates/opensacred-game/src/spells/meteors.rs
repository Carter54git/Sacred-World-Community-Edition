//! The hail of meteors: the meteors made ([`meteors()`], [`Meteor`]) and each one's landing,
//! [`meteor`] (docs/re/effects.md, "The hail of meteors").

use super::*;

/// A meteor of the Mage's hail: its caster, where it lands, its damages, its level, and how long
/// until it lands.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
// Named apart from the particles' meteor (`opensacred_rules::particles::Meteor`), which the saves'
// layouts trace by name (#4097); RON writes no names.
#[serde(rename = "SpellMeteor")]
pub(super) struct Meteor {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) at: Vec3,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    pub(super) lands: f32,
}

/// Makes a hail of meteors, the hero's or a creature's (#1852): the record's count at the
/// spell's level `level`, each about `point` within its scatter, falling after a wait at random
/// (`0x524A83`), striking with `damages` on the level `on` what is hostile to its caster; each
/// looks as its system (`meteors`).
pub(crate) fn meteors(
    commands: &mut Commands,
    dice: &mut Dice,
    (record, level): (&opensacred_data::tables::Spell, u32),
    (caster, on): (Entity, Level),
    point: Vec3,
    damages: [f32; 4],
) {
    for _ in 0..spells::count(record, level) {
        let mut off = || {
            let span = u32::try_from(2 * spells::METEOR_SCATTER + 1).unwrap_or(1);
            let roll = i32::try_from(dice.0.below(span)).unwrap_or(0);
            f32::from(i16::try_from(spells::METEOR_SCATTER - roll).unwrap_or(0))
        };
        let (dx, dz) = (off(), off());
        let wait = fight_seconds(dice.0.below(spells::METEOR_WAIT + 1)) / 1000.0;
        crate::meteors::fall(commands, point + Vec3::new(dx, 0.0, dz), on, wait, caster);
        commands.spawn((
            Meteor {
                caster,
                at: point + Vec3::new(dx, 0.0, dz),
                damages,
                level: on,
                lands: wait + spells::METEOR_FALLS,
            },
            Transform::from_translation(point + Vec3::new(dx, 500.0, dz)),
            Visibility::Hidden,
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// A meteor's sounds as it starts to fall (`cParticleSystem_meteor`, 823, `0x7866C0`'s state 0):
/// `MAGE_METEOREINSCHLAG02` where a coin is even, else `01`, at a rate's factor of
/// `0.4 + (rand() % 10) / 45`, rolled first.
pub(super) const METEOR_SOUNDS: [u32; 2] = [2025, 2024];

/// Lands each meteor after its wait, striking once the creatures within its reach and their
/// size (`0x5ACDC6`); it sounds as it starts to fall ([`METEOR_SOUNDS`]), and strikes none where
/// its caster is gone from the world as it lands ([`fight::caster_here`]), as the original's
/// first gathering of its targets, the first that heeds its caster, ends its system
/// (`0x5AB508`; docs/re/effects.md, "Its landing's frames"). It strikes once at any frame rate,
/// where the original's strikes again at a world's tick that falls between its landing's frame
/// and the next (docs/decisions/arts.md, "Meteor strikes each foe in its reach once").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn meteor(
    mut commands: Commands,
    time: Res<Time>,
    mut meteors: Query<(Entity, &mut Meteor, &mut Transform, &mut Visibility)>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Meteor>, Without<Dies>),
    >,
    (heroes, minds): (
        Query<(Entity, &GlobalTransform, &Body, &Health), (Without<Meteor>, Without<Dies>)>,
        Query<&ai::Mind>,
    ),
    (mut hits, mut sounds, mut dice): (
        MessageWriter<fight::Hit>,
        MessageWriter<crate::sfx::Play>,
        ResMut<Dice>,
    ),
) {
    let dt = time.delta_secs();
    for (entity, mut meteor, mut transform, mut visibility) in &mut meteors {
        meteor.lands -= dt;
        if meteor.lands > spells::METEOR_FALLS {
            continue;
        }
        if meteor.lands + dt > spells::METEOR_FALLS {
            let tenths = f32::from(u16::try_from(dice.0.below(10)).unwrap_or(0));
            let coin = usize::try_from(dice.0.below(2)).unwrap_or(0);
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(METEOR_SOUNDS[coin]),
                at: Some(entity),
                rate: (0.4 + tenths / 45.0, crate::sfx::Roll::None),
            });
        }
        if meteor.lands > 0.0 {
            // Falling from 500 at 800 a second.
            *visibility = Visibility::Inherited;
            transform.translation =
                meteor.at + Vec3::Y * (meteor.lands / spells::METEOR_FALLS * 500.0);
            continue;
        }
        if !fight::caster_here((
            heroes.contains(meteor.caster),
            minds.get(meteor.caster).ok().map(|mind| &mind.thinks),
        )) {
            commands.entity(entity).despawn();
            continue;
        }
        // Its caster's foes: the hero's the creatures hostile to the hero, a creature's (#1852)
        // the hero and its followers among them.
        let centre = meteor.at.xz();
        let caster = (
            meteor.caster,
            heroes.contains(meteor.caster),
            minds.get(meteor.caster).ok(),
        );
        let struck: Vec<Entity> = fight::object_foes(
            caster,
            heroes
                .iter()
                .map(|(hero, at, body, health)| (hero, at.translation(), body, health)),
            creatures
                .iter()
                .map(|(target, at, way, mind, health, size)| {
                    (target, at.translation(), way, mind, health, size)
                }),
            meteor.level,
        )
        .into_iter()
        .filter(|&(_, at, size)| (at - centre).length() < spells::METEOR_REACH + size)
        .map(|(target, ..)| target)
        .collect();
        for target in struck {
            hits.write(fight::Hit {
                attacker: meteor.caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(meteor.damages),
                kind: fight::Kind::Plain,
                word: fight::Word::None,
                ward: true,
                object: true,
                weapon: None,
            });
        }
        commands.entity(entity).despawn();
    }
}
