//! The burns of the effect 62 (#760; docs/re/arts.md, "The Daemon's"), which the Daemon's 1101 and
//! the like give: their caster keeps them, one a target, each striking its target about once a
//! second, at once the first time, with its damage in its kind for its seconds
//! (`opensacred_rules::arts::Burn`), the fight's hit of fixed damages, which always lands; a burn
//! ends with its seconds or with its target gone or dead. A burn in fire sets its target ablaze as
//! it is added, about a third of its bones burning (`burning_bones`, #4098); a blow of a burn in
//! poison glows green at its target (`group_looks::poison_glows`).

use bevy::prelude::*;
use opensacred_rules::arts::Burn;

use crate::fight::{self, Health};
use crate::frame::{Playing, Step};
use crate::npcs::Dies;

/// The damage kind of a burn that sets its target ablaze (`0x584E17`).
const FIRE: usize = 1;
/// The damage kind of a burn whose blows glow green at its target (`0x563A4B`).
const POISON: usize = 3;

/// A caster's burns: each its target and its burn, and the targets of those in fire added since
/// the last run with their seconds, to set ablaze.
#[derive(Component, Clone, Debug, Default)]
pub struct Burns {
    burns: Vec<(Entity, Burn)>,
    ablaze: Vec<(Entity, f32)>,
}

impl Burns {
    /// Adds `burn` on `target`, refused where a burn of the caster's holds on that target
    /// already (the adder `0x584DDB`): whether it was added.
    pub fn add(&mut self, target: Entity, burn: Burn) -> bool {
        if self.burns.iter().any(|&(on, _)| on == target) {
            return false;
        }
        if burn.kind == FIRE {
            self.ablaze.push((target, burn.left));
        }
        self.burns.push((target, burn));
        true
    }

    /// Its burns, each with its target, for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn burning(&self) -> &[(Entity, Burn)] {
        &self.burns
    }
}

/// Sets each target of a burn in fire just added ablaze, where it is a creature
/// (`0x584E17`, #4098), then steps each caster's burns and strikes as they come due (`0x562730` at
/// `0x563786`); a blow of the poison's kind glows green at its target and at its horse where it
/// rides, as a poison's strike does (`0x563A4B`, `0x563B36`; `group_looks::poison_glows`).
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    mut casters: Query<(Entity, &mut Burns)>,
    targets: Query<&Health, Without<Dies>>,
    mut hits: MessageWriter<fight::Hit>,
) {
    let dt = time.delta_secs();
    for (caster, mut burns) in &mut casters {
        for (target, seconds) in std::mem::take(&mut burns.ablaze) {
            if targets.contains(target) {
                crate::burning_bones::blaze(&mut commands, target, seconds);
            }
        }
        burns.burns.retain_mut(|(target, burn)| {
            let Ok(health) = targets.get(*target) else {
                return false;
            };
            if health.current == 0 {
                return false;
            }
            if burn.step(dt) {
                debug!("burns: {caster} burns {target} for {:?}", burn.damages());
                if burn.kind == POISON {
                    let target = *target;
                    commands.queue(move |world: &mut World| {
                        crate::group_looks::poison_glows(world, target);
                    });
                }
                hits.write(fight::Hit {
                    attacker: caster,
                    target: *target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(burn.damages()),
                    kind: fight::Kind::Plain,
                    word: fight::Word::Burn,
                    ward: false,
                    object: false,
                    weapon: None,
                });
            }
            !burn.over()
        });
    }
}

/// The burns.
pub struct BurnsPlugin;

impl Plugin for BurnsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, burn.after(Step::Npcs).in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn a_burns_blow_of_the_poisons_kind_glows_at_its_target_and_the_horse_it_rides() {
        let mut app = App::new();
        app.add_plugins(crate::group_looks::GroupLooksPlugin)
            .add_message::<fight::Hit>();
        let world = app.world_mut();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        let health = Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let horse = world.spawn(GlobalTransform::from_xyz(30.0, 0.0, 0.0)).id();
        let seat = crate::riding::Seat::Riding {
            horse,
            speeds: [0.0; 2],
            offset: Vec3::ZERO,
        };
        let poisoned = world
            .spawn((GlobalTransform::from_xyz(10.0, 0.0, 0.0), health, seat))
            .id();
        let struck = world
            .spawn((GlobalTransform::from_xyz(20.0, 0.0, 0.0), health))
            .id();
        let mut burns = Burns::default();
        assert!(burns.add(poisoned, Burn::new(5.0, POISON, 3.0)));
        assert!(burns.add(struck, Burn::new(5.0, 0, 3.0)));
        world.spawn(burns);
        world.run_system_once(burn).unwrap();
        // Both strike at once with second word 18 (`Word::Burn`, `0x56387E`); the poison's blow
        // glows at its target and at its horse alone.
        let emitted: Vec<fight::Hit> = world
            .resource_mut::<Messages<fight::Hit>>()
            .drain()
            .collect();
        assert_eq!(emitted.len(), 2);
        assert!(emitted.iter().all(|hit| hit.word == fight::Word::Burn));
        let mut glows = world.query_filtered::<&Transform, With<crate::puffs::Unmade>>();
        let mut at: Vec<f32> = glows.iter(world).map(|at| at.translation.x).collect();
        at.sort_by(f32::total_cmp);
        assert_eq!(at, [10.0, 30.0]);
    }
}
