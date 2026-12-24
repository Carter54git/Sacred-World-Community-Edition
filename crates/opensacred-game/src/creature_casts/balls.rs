//! The creatures' own fire bolt and the goblin mages' ball (docs/re/arts.md, "The creatures' own
//! spells"): the bolt ([`fire_bolt`]) and the ball thrown in the traps' arc ([`ball`], [`Ball`],
//! [`throw`]), whose ring heals ([`ball_heals`]).

use super::*;

/// A creature's own fire bolt toward its target as its cast acts.
pub(super) fn fire_bolt(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { launches, .. } = acts;
    let Caster { entity, .. } = *caster;
    let Spelled {
        damages, direction, ..
    } = *spelled;
    launches.write(crate::bolts::Launch {
        shooter: entity,
        direction,
        course: crate::bolts::Course::fire_bolt(),
        damages,
        wait: 0.0,
    });
}

/// A goblin mage's ball thrown as its cast acts ([`Ball`]).
pub(super) fn ball(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands,
        children,
        bones,
        worn,
        heights,
        sounds,
        dice,
        ..
    } = acts;
    let Caster {
        entity,
        cast,
        mind,
        way,
        arts,
        ..
    } = *caster;
    let Spelled { damages, here, .. } = *spelled;
    // Thrown to the order's point in the traps' arc (`0x527949`), the goblin mage
    // 127's jittered by up to 100 along each axis, onto a point a creature may stand
    // on (#1869).
    let mut to = cast.point;
    if mind.creature == 127 {
        let mut jitter = || i16::try_from(dice.0.below(201)).unwrap_or(100) - 100;
        let jitter = (jitter(), jitter());
        let stands =
            |(x, z): (f32, f32)| heights.walkable_on(crate::paths::cell_of(x, z), way.level);
        let (x, z) = casts::goblin_point((to.x, to.z), jitter, stands);
        to = Vec3::new(x, to.y, z);
    }
    // From its right hand (the bone 2, `0x5A55B2`, #2112).
    let from = crate::making::bone(entity, &[BALL_HAND], children, (bones, worn))
        .unwrap_or(here + Vec3::Y * crate::bolts::HEIGHT);
    commands.spawn((
        Ball {
            caster: entity,
            from,
            to,
            flown: 0.0,
            damages,
            level: way.level,
            heal: arts.as_ref().and_then(|arts| {
                arts.tables
                    .spells
                    .iter()
                    .find(|s| s.id == spells::HEALING)
                    .cloned()
            }),
        },
        crate::trap_balls::Thrown(BALL),
        Transform::from_translation(from),
        Visibility::Inherited,
        DespawnOnExit(AppState::InGame),
    ));
    sounds.write(crate::sfx::Play {
        sound: crate::sfx::Of::Id(BALL_SOUND),
        at: Some(entity),
        rate: (0.5, crate::sfx::Roll::None),
    });
}

/// The ball's sound as it starts (`SOUND_FX_DELF_WURFCAST`).
pub(super) const BALL_SOUND: u32 = 2057;

/// A goblin mage's ball (the spell 53's `FX_BALL`, 867; docs/re/arts.md, "The creatures' own
/// spells"): it flies the traps' arc from its caster to its point over 2/3 s, and landing strikes
/// once each within its size 20 and theirs, on its level, hostile to its caster, the hero and her
/// followers (#3167), with its damages, its impact cracking the ground under each (786,
/// `0x5AED3E`), and heals each creature there not hostile to its caster, the hero too, by the
/// spell 7 at a quarter of its caster's level (784, `0x5A7336`); landing on no creature, it traces
/// its ring there and summons its caster's creature (`0x5A7531`, `goblin_impacts`).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "CreatureBall")]
pub struct Ball {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) from: Vec3,
    pub(super) to: Vec3,
    pub(super) flown: f32,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    /// The spell 7's record, which its heal takes.
    pub(super) heal: Option<opensacred_data::tables::Spell>,
}

/// A ball's size, and the bone it leaves.
pub(super) const BALL_SIZE: f32 = 20.0;
pub(super) const BALL_HAND: &str = "Bip01 R Hand";

/// Heals `whom`, of its `health`, by a ball's spell 7 `record` at a quarter of its `caster`'s
/// level, no magic lore, with its sight and its cures (`0x5A7336`); none without the record.
pub(super) fn ball_heals(
    commands: &mut Commands,
    (whom, health): (Entity, &mut crate::fight::Health),
    record: Option<&opensacred_data::tables::Spell>,
    caster: &Mind,
) {
    let Some(record) = record else {
        return;
    };
    let level = opensacred_rules::particles::ball_heal_level(caster.level);
    let heals = spells::healing(record, level, 0.0);
    health.current = health.current.saturating_add(heals).min(health.most);
    debug!("creature_casts: a ball heals {whom} by {heals}");
    crate::healings::heal(commands, whom, false);
    crate::effects::heal_cures(commands, whom);
}

/// Flies each ball along its arc, `start + (point − start)·s` and `60·(1 − 4(s − 0.5)²)` higher in
/// the models' frame (`opensacred_rules::arts::ball_rise`), and lands it at `s` 1 (the update at
/// `0x5A7179`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
pub(super) fn throw(
    mut commands: Commands,
    (time, heights): (Res<Time>, Res<Heights>),
    mut balls: Query<(Entity, &mut Ball, &mut Transform)>,
    mut heroes: Query<(Entity, &GlobalTransform, &Body, &mut crate::fight::Health), Without<Dies>>,
    (mut creatures, sizes, minds): (
        Query<
            (Entity, &GlobalTransform, &mut crate::fight::Health, &Mind),
            (Without<Body>, Without<Dies>),
        >,
        Query<&crate::arrows::Size>,
        Query<&Mind>,
    ),
    mut hits: MessageWriter<crate::fight::Hit>,
) {
    for (entity, mut ball, mut transform) in &mut balls {
        ball.flown = (ball.flown + opensacred_rules::arts::BALL_RATE * time.delta_secs()).min(1.0);
        let s = ball.flown;
        let at = ball.from.lerp(ball.to, s);
        let cell = crate::paths::cell_of(at.x, at.z);
        if !heights.passes(cell, ball.level) {
            debug!(
                "creature_casts: the ball of {} breaks at {cell:?}",
                ball.caster
            );
            commands.entity(entity).despawn();
            continue;
        }
        let rise = opensacred_rules::arts::ball_rise(s) * crate::iso::MODEL_SCALE;
        transform.translation = at + Vec3::Y * rise;
        if s < 1.0 {
            continue;
        }
        let caster = minds.get(ball.caster).ok().cloned();
        let mut gathered = false;
        for (hero, at, body, mut health) in &mut heroes {
            // The hero gathered, struck where its caster is hostile to her, or gone, else healed.
            if body.level() == ball.level
                && health.current > 0
                && (at.translation().xz() - ball.to.xz()).length()
                    < BALL_SIZE + opensacred_rules::arrows::size(0)
            {
                debug!(
                    "creature_casts: the ball of {} lands on {hero}",
                    ball.caster
                );
                gathered = true;
                if let Some(caster) = caster.as_ref().filter(|caster| !caster.hostile()) {
                    ball_heals(
                        &mut commands,
                        (hero, &mut health),
                        ball.heal.as_ref(),
                        caster,
                    );
                    continue;
                }
                crate::goblin_impacts::spawn(&mut commands, at.translation(), GoblinLanding::Hit);
                hits.write(crate::fight::Hit {
                    attacker: ball.caster,
                    target: hero,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(ball.damages),
                    kind: crate::fight::Kind::Plain,
                    word: crate::fight::Word::None,
                    ward: true,
                    object: true,
                    weapon: None,
                });
            }
        }
        // Each creature alive within its size and the creature's (`0x5AB8E0`) hostile to its
        // caster struck, its impact under it (`0x5AED3E`), and each not hostile healed by the
        // spell 7 at a quarter of the caster's level, no magic lore (`0x5A7336`); landing on
        // none, its ring at its place and its caster's creature summoned there once the ring's
        // turn passes π (`0x5A7531`, `0x774730`).
        for (creature, at, mut health, mind) in &mut creatures {
            let size = sizes
                .get(creature)
                .map_or(opensacred_rules::arrows::size(0), |size| size.0);
            if health.current == 0
                || (at.translation().xz() - ball.to.xz()).length() >= BALL_SIZE + size
            {
                continue;
            }
            gathered = true;
            let Some(caster) = caster.as_ref() else {
                continue;
            };
            if caster.hostile_to(mind) {
                debug!(
                    "creature_casts: the ball of {} lands on {creature}",
                    ball.caster
                );
                crate::goblin_impacts::spawn(&mut commands, at.translation(), GoblinLanding::Hit);
                hits.write(crate::fight::Hit {
                    attacker: ball.caster,
                    target: creature,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(ball.damages),
                    kind: crate::fight::Kind::Plain,
                    word: crate::fight::Word::None,
                    ward: true,
                    object: true,
                    weapon: None,
                });
                continue;
            }
            ball_heals(
                &mut commands,
                (creature, &mut health),
                ball.heal.as_ref(),
                caster,
            );
        }
        if !gathered && let Some(mind) = caster.as_ref() {
            let landing = GoblinLanding::missed_by(mind.creature);
            debug!(
                "creature_casts: the ball of {} lands on nobody: {landing:?}",
                ball.caster
            );
            crate::goblin_impacts::spawn(&mut commands, ball.to, landing);
            if let Some(creature) = landing.summoned() {
                commands.spawn((
                    Summoning {
                        caster: ball.caster,
                        creature,
                        level: mind.level,
                        side: mind.side,
                        floor: ball.level,
                        left: opensacred_rules::particles::GOBLIN_SUMMONS,
                        hired: true,
                    },
                    Transform::from_translation(ball.to),
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
        commands.entity(entity).despawn();
    }
}
