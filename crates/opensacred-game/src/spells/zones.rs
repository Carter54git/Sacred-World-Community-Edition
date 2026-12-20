//! The zones of the ring of frost and the banishing circle: [`Frosting`] and its run, [`frost`];
//! [`Banishing`], those it sends away ([`Banished`], [`inside`]), its run, [`banish`], and the
//! fear's symbol ([`fear`]) (docs/re/arts.md, "The Mage's other spells"; docs/re/effects.md, "The
//! ring of frost", "The banishing circle's runes"). A zone counts on apart from its look, by the
//! frame's time, on its caster's floor alone, and a save keeps it (docs/decisions/arts.md,
//! "Spells' zones counted by the frame's time", "Spells' zones on their caster's floor",
//! "Spells' zones' countdown without its double loss", "Spells' zones kept through a load").

use super::*;

/// A zone of the banishing circle (the kind 2, `0xAD2530`): its centre and cell, its level, and
/// its time left.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Banishing {
    pub(super) centre: Vec3,
    pub(super) cell: (i32, i32),
    pub(super) level: Level,
    pub(super) left: f32,
}

/// A zone of the ring of frost (the kind 3, `0xAD2530`): its cell, its level, the ring's level
/// in play, and its time left.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Frosting {
    pub(super) cell: (i32, i32),
    pub(super) level: Level,
    pub(super) spell: u32,
    pub(super) left: f32,
}

/// A creature that a banishing circle about `from` sends away (`0x539F60`).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Banished {
    pub(super) from: Vec3,
}

/// Whether a creature at world point `at` on level `level` stands in `zone`: on its level, within
/// 4 cells of its cell along each axis (`opensacred_rules::spells::in_zone`; docs/decisions/arts.md,
/// "Spells' zones on their caster's floor").
pub(super) fn inside(zone: &Banishing, at: Vec3, level: Level) -> bool {
    level == zone.level && spells::in_zone(crate::paths::cell_of(at.x, at.z), zone.cell)
}

/// Counts each banishing circle down, and sends away anew each hostile creature on its level at
/// each cell it steps onto within one, whatever its level or rank (a creature's step, `0x5941A0`,
/// `0x597D73`); each banished creature leaves its fight and runs 700 beyond its place away from
/// the circle's centre (`0x539F60`, `opensacred_rules::spells::banished_to`;
/// docs/decisions/arts.md, "Banished run away from the circle's centre"), where it comes on again
/// as it will.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn banish(
    mut commands: Commands,
    time: Res<Time>,
    mut cells: Local<std::collections::HashMap<Entity, (i32, i32)>>,
    mut zones: Query<(Entity, &mut Banishing)>,
    mut creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &mut ai::Mind,
            Option<&Banished>,
        ),
        (Without<Body>, Without<Dies>),
    >,
) {
    let dt = time.delta_secs();
    if zones.is_empty() {
        cells.clear();
    }
    // A hostile creature's step onto another cell within a zone sends it away anew and makes the
    // fear's symbol at its feet (`0x597206` to `0x597216`, `0x597D73`, `0x597D87`).
    for (creature, at, way, mind, _) in creatures.iter().filter(|_| !zones.is_empty()) {
        let cell = crate::paths::cell_of(at.translation.x, at.translation.z);
        let moved = cells
            .insert(creature, cell)
            .is_some_and(|last| last != cell);
        if !moved || !mind.hostile() {
            continue;
        }
        if let Some((_, zone)) = zones
            .iter()
            .find(|(_, zone)| inside(zone, at.translation, way.level))
        {
            commands.spawn(fear(creature));
            commands
                .entity(creature)
                .insert(Banished { from: zone.centre });
        }
    }
    for (entity, mut zone) in &mut zones {
        zone.left -= dt;
        if zone.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
    for (creature, at, way, mut mind, banished) in &mut creatures {
        let Some(banished) = banished else {
            continue;
        };
        let here = at.translation;
        let [x, z] = spells::banished_to([here.x, here.z], [banished.from.x, banished.from.z]);
        debug!("spells: {creature} is banished to {x:.0},{z:.0}");
        mind.called_off();
        commands
            .entity(creature)
            .remove::<(Banished, crate::npcs::Strikes)>()
            .insert(crate::npcs::Walk::run(
                Vec3::new(x, here.y, z),
                way.level,
                mind.run,
            ));
    }
}

/// The fear's symbol at the feet of the creature `bearer` that the banishing circle takes, as it
/// follows it and fades (the object 864 of the event's `+0x3C` 16; docs/re/arts.md, "The Mage's
/// other spells").
pub(super) fn fear(bearer: Entity) -> impl Bundle {
    crate::dark_sights::sight(crate::dark_sights::Sight {
        bearer,
        kind: opensacred_rules::particles::DarkSightKind::Fear,
        seconds: 0.0,
        bone: None,
        follows: true,
    })
}

/// Counts each ring of frost's zone down, and gives each hostile creature on its level that stands
/// in it the effect 15 keyed by the ring for 1 s, again while it stays, whose value is its time's
/// factor (`0x59F960`, `0x5941A0`, `opensacred_rules::spells::frost_slow`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn frost(
    mut commands: Commands,
    time: Res<Time>,
    mut zones: Query<(Entity, &mut Frosting)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&fight::Ranked>,
            Option<&Effects>,
        ),
        (Without<Body>, Without<Dies>),
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut zone) in &mut zones {
        zone.left -= dt;
        if zone.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Not followed (#5415): a creature off the timer in an idle sector does not step, and
        // the zone acts on none there until the sector is back.
        for (creature, at, way, mind, health, rank, effects) in &creatures {
            let cell = crate::paths::cell_of(at.translation.x, at.translation.z);
            let inside = spells::in_zone(cell, zone.cell);
            let slowed = effects.is_some_and(|effects| effects.holds_any(&[spells::FROST_RING]));
            if !inside || slowed || way.level != zone.level || !mind.hostile() {
                continue;
            }
            let boss = rank.is_some_and(|rank| rank.0 == fight::Rank::Boss);
            let value = spells::frost_slow(zone.spell, health.level, boss, mind.class == 10);
            let effect = Effect {
                art: u32::from(spells::FROST_RING),
                ..Effect::new(opensacred_rules::fight::TIME, value)
            };
            debug!("spells: the frost slows {creature} to {value:.2}");
            commands
                .entity(creature)
                .entry::<Effects>()
                .or_default()
                .and_modify(move |mut effects| effects.add(effect, spells::FROST_SLOWS_FOR));
        }
    }
}
