//! The spider 71's leap at its target (#4686; docs/re/ai.md, "The other marks", the mark `0x40`):
//! its model set at the world's height [`casts::SPIDER_LEAP_HEIGHT`] and thrown at its target as
//! the throws fly ([`Hops`], [`hop`]), its melee deciding nothing until, at its first tick above
//! [`casts::SPIDER_STRIKES_ABOVE`] over the ground, it strikes its target and then itself, each a
//! plain blow with no clip ([`strike`]); it decides again at its next tick, its flight going on.

use bevy::prelude::*;
use opensacred_rules::{arts, casts};

use crate::crowd::InTheWay;
use crate::frame::{Step, Unpaused};
use crate::game::AppState;
use crate::terrain::Heights;

/// A spider in its leap, the melee's sub-state 14 (`0x4E3F78`–`0x4E401E`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Hops {
    /// Its throw (`0x44DED0`), its height over the ground set at its first frame.
    flight: arts::Flight,
    /// Its spin about the world's axes across the ground and up, in radians a second
    /// (**hypothesis**), and how far it has turned so.
    spin: [f32; 3],
    turned: [f32; 3],
    /// Its heading as its leap began, which it takes back as it lands.
    heading: Option<Quat>,
    /// Its target, the hero where none.
    #[serde(with = "crate::names::optional")]
    target: Option<Entity>,
    /// Whether it has struck, its melee deciding again.
    struck: bool,
    /// Whether it still flies.
    flies: bool,
}

impl Hops {
    /// Whether its melee waits for its strike.
    pub(crate) fn waits(&self) -> bool {
        !self.struck
    }
}

impl bevy::ecs::entity::MapEntities for Hops {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        if let Some(target) = &mut self.target {
            *target = mapper.get_mapped(*target);
        }
    }
}

/// A spider in its leap, which a save keeps with its target by its name.
impl crate::doings::Saves for Hops {
    type Saved = Hops;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// The spider `spider` leaps at `target`, the hero where none, at the velocity on the ground
/// `velocity`, spinning by `spin` (`opensacred_rules::minds::Pursues::Hops`): its walk ends.
pub(crate) fn leap(
    commands: &mut Commands,
    spider: Entity,
    target: Option<Entity>,
    (velocity, spin): ([f32; 2], [f32; 3]),
) {
    commands
        .entity(spider)
        .remove::<crate::npcs::Walk>()
        .insert(Hops {
            flight: arts::Flight::new(velocity, casts::SPIDER_LEAP_RISE),
            spin,
            turned: [0.0; 3],
            heading: None,
            target,
            struck: false,
            flies: true,
        });
}

/// Flies each spider in its leap a frame on (`0x44DFE0`): from the world's height
/// [`casts::SPIDER_LEAP_HEIGHT`] at its first frame, turning by its spin, until it lands, its
/// heading back. One whose ground stands higher than that height is set on it, its flight over
/// at once, and never strikes (**hypothesis**, docs/re/ai.md, "The other marks"); one that lands
/// before it strikes stands in its leap's wait.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their optional components and filters"
)]
fn hop(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut hopping: Query<
        (
            Entity,
            &mut Transform,
            &mut Hops,
            &InTheWay,
            Option<&mut crate::shadows::Plane>,
        ),
        Without<crate::sectors::OffTimer>,
    >,
) {
    let unit = crate::iso::height(crate::iso::PIXELS_PER_MODEL_HEIGHT);
    for (entity, mut transform, mut hops, way, plane) in &mut hopping {
        let at = transform.translation;
        if hops.heading.is_none() {
            let forward = transform.rotation * Vec3::X;
            hops.heading = Some(crate::hero::facing(Vec3::new(forward.x, 0.0, forward.z)));
            let ground = heights.standing(at.x, at.z, way.level).unwrap_or(at.y);
            let start = casts::SPIDER_LEAP_HEIGHT - ground / unit;
            if start < 0.0 {
                transform.translation.y = ground;
                hops.flies = false;
                commands.entity(entity).remove::<crate::shadows::Plane>();
            } else {
                hops.flight.height = start;
            }
        }
        if !hops.flies {
            continue;
        }
        let dt = time.delta_secs();
        let ground =
            crate::backbreaker::fly(&mut transform, &mut hops.flight, &heights, way.level, dt);
        let spin = hops.spin;
        for (turned, spin) in hops.turned.iter_mut().zip(spin) {
            *turned += spin * dt;
        }
        let heading = hops.heading.unwrap_or(transform.rotation);
        let [across, along, up] = hops.turned;
        transform.rotation = heading * Quat::from_euler(EulerRot::YXZ, up, across, along);
        if hops.flight.landed() {
            transform.translation.y = ground;
            transform.rotation = heading;
            hops.flies = false;
            commands.entity(entity).remove::<crate::shadows::Plane>();
            if hops.struck {
                commands.entity(entity).remove::<Hops>();
            }
        } else if let Some(mut plane) = plane {
            plane.0 = ground;
        } else {
            commands
                .entity(entity)
                .insert(crate::shadows::Plane(ground));
        }
    }
}

/// Strikes, at each tick, the target of each spider in its leap that stands above
/// [`casts::SPIDER_STRIKES_ABOVE`] over the ground, then the spider itself, each a plain blow with
/// no clip (`0x4E3FB4`, `0x4EA3F0`): its melee decides again at its next tick.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn strike(
    mut hopping: Query<
        (Entity, &mut Hops),
        (
            Without<crate::npcs::Dies>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    heroes: Query<Entity, With<crate::hero::Body>>,
    mut hits: MessageWriter<crate::fight::Hit>,
) {
    for (spider, mut hops) in &mut hopping {
        if hops.struck || hops.flight.height <= casts::SPIDER_STRIKES_ABOVE {
            continue;
        }
        hops.struck = true;
        let target = hops.target.or_else(|| heroes.iter().next());
        for target in target.into_iter().chain([spider]) {
            hits.write(crate::fight::Hit {
                attacker: spider,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: None,
                kind: crate::fight::Kind::Plain,
                word: crate::fight::Word::None,
                ward: false,
                object: false,
                weapon: None,
            });
        }
    }
}

/// The spider's leap and its strikes.
pub struct SpiderLeapsPlugin;

impl Plugin for SpiderLeapsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            hop.after(crate::npcs::Updated)
                .in_set(Unpaused)
                .in_set(Step::Npcs)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            strike
                .after(crate::ai::Thinks)
                .in_set(Step::Crowd)
                .run_if(crate::frame::ticked),
        );
    }
}

#[cfg(test)]
mod tests;
