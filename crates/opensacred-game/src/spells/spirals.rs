//! The Mage's fire spiral: its flames made ([`spiral_flames()`], [`Flame`]) and turned about their
//! centre, striking what they pass, [`spiral`] (docs/re/effects.md, "The fire spiral").

use super::*;

/// A flame of the Mage's fire spiral: its caster, its centre, its index, its angle and growth,
/// its damages, its level, its time left, its cooldown, and whether a blocking cell has stopped
/// it.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "SpiralFlame")]
pub(super) struct Flame {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) centre: Vec3,
    pub(super) index: u8,
    pub(super) angle: f32,
    pub(super) grows: f32,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    pub(super) left: f32,
    pub(super) cooldown: f32,
    /// Whether a cell that stops flight ended this flame (`0x636D70`, `0x636D20`; `0x775A70`),
    /// after which it neither moves nor strikes again while its remaining particles burn out.
    #[serde(default)]
    pub(super) stopped: bool,
}

/// The fire spiral's `MAGE_FIRECIRCLE_LOOP` while it lives, which the first of its five flames
/// alone starts (`cParticleSystem_fireCircle`, 790, `0x775DF0`, the event's `+0x38` 0).
pub(super) const FIRE_CIRCLE_LOOP: u32 = 2019;
/// Makes the fire spiral's [`spells::SPIRAL_FLAMES`] flames about `centre` on the level `on`
/// (`0x523EDA`), the Mage's (`hero`) or a creature's (#4760), burning for the record's value 0 at
/// `level` in seconds, a creature's for [`spells::SPIRAL_CREATURE_SECONDS`] (`0x775DF0`), each
/// striking with `damages` (`spiral`), the first with its loop ([`FIRE_CIRCLE_LOOP`]).
pub(crate) fn spiral_flames(
    commands: &mut Commands,
    hero: bool,
    (record, level): (&opensacred_data::tables::Spell, u32),
    (caster, centre, on): (Entity, Vec3, Level),
    damages: [f32; 4],
) {
    let left = if hero {
        fight_seconds(spells::value(record, 0, level))
    } else {
        spells::SPIRAL_CREATURE_SECONDS
    };
    for index in 0..spells::SPIRAL_FLAMES {
        let mut made = commands.spawn((
            Flame {
                caster,
                centre,
                index,
                angle: 0.0,
                grows: 0.0,
                damages,
                level: on,
                left,
                cooldown: 0.0,
                stopped: false,
            },
            // At the height of the caster's place as it goes (`0x5A6B1E`), its flames as its
            // system's (`fire_skins`).
            Transform::from_translation(centre),
            Visibility::Inherited,
            crate::fire_skins::Look::Spiral { creature: !hero },
            DespawnOnExit(AppState::InGame),
        ));
        if index == 0 {
            made.insert(crate::hums::Hum(FIRE_CIRCLE_LOOP));
        }
    }
}

/// Turns each flame of the fire spiral about its centre, its radius growing, and strikes what it
/// touches once a second (`0x5A6B1E`, `0x5ACB9C`): its caster's foes, the hero's the creatures
/// hostile to him, a creature's the hero and its followers among them ([`fight::object_foes`]). Its time over, it leaves no more
/// flames and lives on while its last burn out ([`opensacred_rules::particles::FIRE_CIRCLE_LIVES`]), as its object
/// ends with its system (`0x775A70`, `0x5A6210`). Its caster gone from the world, it ends at once
/// ([`fight::caster_here`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn spiral(
    mut commands: Commands,
    time: Res<Time>,
    heights: Option<Res<crate::terrain::Heights>>,
    mut flames: Query<(Entity, &mut Flame, &mut Transform)>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Flame>, Without<Dies>),
    >,
    (heroes, minds): (
        Query<(Entity, &GlobalTransform, &Body, &Health), Without<Dies>>,
        Query<&ai::Mind>,
    ),
    mut hits: MessageWriter<fight::Hit>,
) {
    let dt = time.delta_secs();
    for (entity, mut flame, mut transform) in &mut flames {
        let before = flame.left;
        flame.left -= dt;
        let caster = (
            heroes.contains(flame.caster),
            minds.get(flame.caster).ok().map(|mind| &mind.thinks),
        );
        if flame.left <= -opensacred_rules::particles::FIRE_CIRCLE_LIVES
            || !fight::caster_here(caster)
        {
            commands.entity(entity).despawn();
            continue;
        }
        if flame.stopped {
            continue;
        }
        if before > 0.0 && flame.left <= 0.0 {
            commands.entity(entity).remove::<crate::fire_skins::Look>();
        }
        flame.angle += spells::SPIRAL_TURNS * dt;
        flame.grows = (flame.grows + spells::SPIRAL_GROWS * dt).min(spells::SPIRAL_MOST);
        let radius = spells::spiral_radius(flame.grows, flame.angle);
        let at = flame.angle
            + std::f32::consts::TAU * f32::from(flame.index) / f32::from(spells::SPIRAL_FLAMES);
        // At `(−r·sin θ, r·cos θ)` in the effects' frame about its centre, which its flight takes
        // to the ground, the first flame toward the viewer (`0x7CBB00` at `0x5A6B1E` to
        // `0x5A6C00`, `0x5AA330`; docs/re/effects.md, "The fire spiral").
        let place = flame.centre + crate::iso::flight([-radius * at.sin(), radius * at.cos()]);
        transform.translation = place.with_y(transform.translation.y);
        flame.cooldown = (flame.cooldown - dt).max(0.0);
        if flame.cooldown <= 0.0 {
            let caster = (
                flame.caster,
                heroes.contains(flame.caster),
                minds.get(flame.caster).ok(),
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
                flame.level,
            )
            .into_iter()
            .filter(|&(_, at, size)| (at - place.xz()).length() < spells::SPIRAL_REACH + size)
            .map(|(target, ..)| target)
            .collect();
            for &target in &struck {
                hits.write(fight::Hit {
                    attacker: flame.caster,
                    target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(flame.damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: true,
                    object: true,
                    weapon: None,
                });
            }
            if !struck.is_empty() {
                flame.cooldown = BEAT;
            }
        }
        // After the tick's move and strikes, a cell that stops flight (`0x636D70`, `0x636D20`)
        // ends the flame so it neither moves nor strikes again while its last particles burn out
        // (`0x775A70`).
        let cell = crate::paths::cell_of(place.x, place.z);
        if heights
            .as_deref()
            .is_some_and(|heights| !heights.flies_through(cell, flame.level))
        {
            flame.stopped = true;
            flame.left = flame.left.min(0.0);
            commands.entity(entity).remove::<crate::fire_skins::Look>();
        }
    }
}
