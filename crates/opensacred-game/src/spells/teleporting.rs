//! The hero's teleport: [`Teleporting`] and its arrival, [`teleport`] (docs/re/effects.md, "The
//! teleport").

use super::*;

/// The hero teleporting: where to, how long until it is put there, and the caster's level kept
/// for `0x5FCCB0` at arrival (docs/re/movement.md, "The first step after a placement").
#[derive(Component, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Teleporting {
    /// Target world position.
    pub(super) to: Vec3,
    /// Seconds remaining until the arrival fires.
    pub(super) left: f32,
    /// Caster's level at cast time, resolved through `0x5FCCB0` on arrival.
    #[serde(default)]
    pub(super) level: crate::terrain::Level,
}

impl bevy::ecs::entity::MapEntities for Teleporting {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The hero teleporting, which a save keeps (#3767).
impl crate::doings::Saves for Teleporting {
    type Saved = Teleporting;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Puts each teleporting hero at its point as its departure's sight's hold ends
/// (`teleports::Arrives`, #4079), or `teleports::LATE` past its time should that sight be gone,
/// and counts the water form down (docs/decisions/spawning.md, "Following effects go with their
/// bearers").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their components"
)]
pub(super) fn teleport(
    mut commands: Commands,
    time: Res<Time>,
    heights: Option<Res<crate::terrain::Heights>>,
    mut heroes: Query<(
        Entity,
        &mut Transform,
        &mut Body,
        Option<&mut Teleporting>,
        Option<&mut Unseen>,
    )>,
    mut arrives: MessageReader<crate::teleports::Arrives>,
) {
    let dt = time.delta_secs();
    let arrived: Vec<Entity> = arrives.read().map(|arrives| arrives.0).collect();
    for (hero, mut transform, mut body, teleporting, unseen) in &mut heroes {
        if let Some(mut teleporting) = teleporting {
            teleporting.left -= dt;
            if arrived.contains(&hero) || teleporting.left <= -crate::teleports::LATE {
                debug!("spells: the hero teleports to {}", teleporting.to);
                if let Some(heights) = heights.as_deref() {
                    body.teleport_at(&mut transform, teleporting.to, teleporting.level, heights);
                } else {
                    body.teleport(&mut transform, teleporting.to);
                }
                commands.entity(hero).remove::<Teleporting>();
            }
        }
        if let Some(mut unseen) = unseen {
            if unseen.after > 0.0 {
                unseen.after -= dt;
                // Its look as its strike ends, for the spell's seconds, then its blink (the
                // action 6's overlay of the state 1, `0x44AB44`).
                if unseen.after <= 0.0 {
                    let seconds = (unseen.left - spells::WATER_AFTER).max(0.0);
                    commands
                        .entity(hero)
                        .insert(crate::skins::Asked(crate::skins::Overlay::Water, seconds));
                }
            } else {
                unseen.left -= dt;
                if unseen.left <= 0.0 {
                    commands.entity(hero).remove::<Unseen>();
                }
            }
        }
    }
}
