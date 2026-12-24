//! The Dwarf's mortar shells (#759; docs/re/arts.md, "The Dwarf's"): his 1086 throws one to its
//! point (`making`), and [`opensacred_rules::arts::MORTAR_DELAY`] later, whatever the distance, it
//! strikes every hostile creature alive within [`opensacred_rules::arts::MORTAR_REACH`] and its
//! size of the point with its damages (the impact 1020's, `0x5B05E3`), the fight's hit of fixed
//! damages, which lands, and sounds the impact's `DWARF_MOERSER_EINSCHLAG` there
//! (`0x7B7622`). Its burst at the muzzle is `dwarf_fires`', its impact's look `grenade_impacts`'.

use bevy::prelude::*;
use opensacred_rules::arts::MORTAR_DELAY;

use crate::ai::Mind;
use crate::crowd::InTheWay;
use crate::fight::{self, Health};
use crate::frame::{Playing, Step};
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::Dies;
use crate::terrain::Level;

/// The impact 1020's sound as it starts at the shell's point (`0x7B7622`).
const IMPACT_SOUND: u32 = 2115;

/// Seconds from the impact 1020's start within which it waits for its first update with targets
/// (`0x5B05C1`–`0x5B05DD`).
const IMPACT_WINDOW: f32 = 0.3;

/// A shell on its way: its thrower, its point, the level it falls on, its damages and how long
/// until it strikes.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shell {
    #[serde(with = "crate::names::required")]
    by: Entity,
    at: Vec2,
    level: Level,
    damages: [f32; 4],
    left: f32,
}

/// A landed mortar impact 1020 waiting up to [`IMPACT_WINDOW`] for its first update with hostile
/// targets (docs/re/arts.md, "The Dwarf's", 1086).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Impact {
    /// The thrower credited with the strike.
    by: Entity,
    /// The ground point of the impact.
    at: Vec2,
    /// The level of the impact.
    level: Level,
    /// The fixed damages of the impact.
    damages: [f32; 4],
    /// Seconds elapsed since the impact landed.
    elapsed: f32,
}

impl bevy::ecs::entity::MapEntities for Shell {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.by = mapper.get_mapped(self.by);
    }
}

/// The shells on their way in `world` as a save keeps them (#3769), their throwers by their
/// names.
pub(crate) fn saved(world: &mut World) -> Vec<Shell> {
    let mut shells = world.query::<&Shell>();
    shells.iter(world).cloned().collect()
}

/// Sends a loaded save's shells on their way again (#3769), each striking as its time comes.
pub(crate) fn again(world: &mut World, shells: Vec<Shell>) {
    for shell in shells {
        world.spawn((shell, DespawnOnExit(AppState::InGame)));
    }
}

impl Shell {
    /// A shell of `by` to the point `at` on `level`, of `damages`, gone as the game ends.
    pub fn thrown(by: Entity, at: Vec2, level: Level, damages: [f32; 4]) -> impl Bundle {
        (
            Self {
                by,
                at,
                level,
                damages,
                left: MORTAR_DELAY,
            },
            DespawnOnExit(AppState::InGame),
        )
    }

    /// The level on which the shell lands.
    #[cfg(test)]
    pub(crate) fn level(&self) -> Level {
        self.level
    }
}

/// Strikes about each shell's point once it lands, and for [`IMPACT_WINDOW`] after where the
/// landing frame found no targets (docs/re/arts.md, "The Dwarf's", 1086).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn explode(
    mut commands: Commands,
    time: Res<Time>,
    mut shells: Query<(Entity, &mut Shell)>,
    mut impacts: Query<(Entity, &mut Impact)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &Mind,
            &Health,
            Option<&crate::arrows::Size>,
        ),
        (Without<Body>, Without<Dies>),
    >,
    (mut hits, mut points, heights): (
        MessageWriter<fight::Hit>,
        MessageWriter<crate::sfx::PlayAt>,
        Res<crate::terrain::Heights>,
    ),
) {
    let dt = time.delta_secs();
    let mut strike = |entity: Entity, by: Entity, at: Vec2, level: Level, damages: [f32; 4]| {
        let mut struck = false;
        for (target, place, way, mind, health, size) in &creatures {
            let size = size.map_or(crate::arrows::size(0), |size| size.0);
            let flat = |v: Vec2| opensacred_rules::minds::Spot::new(v.x, v.y);
            if opensacred_rules::arts::shell_strikes(
                (flat(place.translation.xz()), size),
                way.creature && way.level == level && mind.hostile() && health.current > 0,
                flat(at),
            ) {
                debug!("guns: {entity} of {by} strikes {target}");
                hits.write(fight::Hit {
                    attacker: by,
                    target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: true,
                    object: false,
                    weapon: None,
                });
                struck = true;
            }
        }
        struck
    };
    for (entity, mut impact) in &mut impacts {
        impact.elapsed += dt;
        if impact.elapsed > IMPACT_WINDOW {
            commands.entity(entity).despawn();
            continue;
        }
        if strike(entity, impact.by, impact.at, impact.level, impact.damages) {
            commands.entity(entity).despawn();
        }
    }
    for (entity, mut shell) in &mut shells {
        shell.left -= dt;
        if shell.left > 0.0 {
            continue;
        }
        let ground = heights
            .standing(shell.at.x, shell.at.y, shell.level)
            .unwrap_or(0.0);
        let point = Vec3::new(shell.at.x, ground, shell.at.y);
        points.write(crate::sfx::PlayAt {
            sound: crate::sfx::Of::Id(IMPACT_SOUND),
            point,
            rate: (0.5, crate::sfx::Roll::None),
            factor: 1.0,
        });
        // Its look at the point on the ground (1020, `grenade_impacts`).
        crate::grenade_impacts::land(&mut commands, point);
        if !strike(entity, shell.by, shell.at, shell.level, shell.damages) {
            commands.spawn((
                Impact {
                    by: shell.by,
                    at: shell.at,
                    level: shell.level,
                    damages: shell.damages,
                    elapsed: 0.0,
                },
                DespawnOnExit(AppState::InGame),
            ));
        }
        commands.entity(entity).despawn();
    }
}

/// The Dwarf's mortar shells.
pub struct GunsPlugin;

impl Plugin for GunsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, explode.after(Step::Npcs).in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::arts::MORTAR_REACH;

    use super::*;

    #[test]
    fn a_shell_strikes_the_hostiles_alive_within_its_reach_and_size_once_its_delay_has_run() {
        // docs/re/arts.md, "The Dwarf's", 1086: the impact, its delay after the throw whatever
        // the distance, sends the Dwarf's strike of the shell's damages to each creature within
        // its reach and its size, alive and hostile.
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Messages<fight::Hit>>();
        world.init_resource::<Messages<crate::sfx::PlayAt>>();
        world.insert_resource(crate::terrain::Heights::default());
        let dwarf = world.spawn_empty().id();
        let at = Vec2::new(1_000.0, 500.0);
        let damages = [31.0, 0.0, 31.0, 0.0];
        world.spawn(Shell::thrown(dwarf, at, None, damages));
        let reach = MORTAR_REACH + crate::arrows::size(0);
        let mut creature = |off: f32, hostile: bool, health: u32| {
            let mut mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 8));
            mind.turned = !hostile;
            let health = Health {
                current: health,
                most: 100,
                level: 1,
            };
            let place = Vec3::new(at.x + off, 0.0, at.y);
            world
                .spawn((
                    Transform::from_translation(place),
                    InTheWay::of(0, 0, None),
                    mind,
                    health,
                ))
                .id()
        };
        let near = creature(reach - 1.0, true, 40);
        // Beyond its reach, peaceful, dead: none is struck.
        creature(reach + 1.0, true, 40);
        creature(10.0, false, 40);
        creature(-10.0, true, 0);
        let mut run = |seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system_once(explode).expect("explode runs");
            world
                .resource_mut::<Messages<fight::Hit>>()
                .drain()
                .collect::<Vec<_>>()
        };
        assert!(run(MORTAR_DELAY - 0.05).is_empty());
        assert_eq!(
            run(0.1),
            [fight::Hit {
                attacker: dwarf,
                target: near,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(damages),
                kind: fight::Kind::Plain,
                word: fight::Word::None,
                ward: true,
                object: false,
                weapon: None,
            }]
        );
    }

    #[test]
    fn a_landed_impact_waits_within_its_window_and_strikes_once_at_the_first_update_with_targets() {
        // docs/re/arts.md, "The Dwarf's", 1086: within 0.3 s of its landing, at the first update
        // with hostile targets within reach, the impact strikes once and ends.
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Messages<fight::Hit>>();
        world.init_resource::<Messages<crate::sfx::PlayAt>>();
        world.insert_resource(crate::terrain::Heights::default());
        let dwarf = world.spawn_empty().id();
        let at = Vec2::new(1_000.0, 500.0);
        let damages = [31.0, 0.0, 31.0, 0.0];
        let reach = MORTAR_REACH + crate::arrows::size(0);
        let spawn_goblin = |world: &mut World, off: f32| {
            let mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 8));
            let health = Health {
                current: 40,
                most: 100,
                level: 1,
            };
            let place = Vec3::new(at.x + off, 0.0, at.y);
            world
                .spawn((
                    Transform::from_translation(place),
                    InTheWay::of(0, 0, None),
                    mind,
                    health,
                ))
                .id()
        };
        let goblin = spawn_goblin(&mut world, reach + 50.0);
        world.spawn(Shell::thrown(dwarf, at, None, damages));
        let run = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system_once(explode).expect("explode runs");
            world
                .resource_mut::<Messages<fight::Hit>>()
                .drain()
                .collect::<Vec<_>>()
        };
        // Landing with nobody in reach: sound played, no hit yet, Impact spawned.
        assert!(run(&mut world, MORTAR_DELAY + 0.01).is_empty());
        assert_eq!(
            world
                .resource_mut::<Messages<crate::sfx::PlayAt>>()
                .drain()
                .count(),
            1
        );
        // 0.1 s later the goblin walks within reach: struck once and the impact ends.
        world.get_mut::<Transform>(goblin).unwrap().translation.x = at.x + reach - 10.0;
        let struck = run(&mut world, 0.1);
        assert_eq!(struck.len(), 1);
        assert_eq!(struck[0].target, goblin);
        // A second update does not strike again.
        assert!(run(&mut world, 0.05).is_empty());

        // An impact that sees no target within IMPACT_WINDOW expires without striking.
        world.get_mut::<Transform>(goblin).unwrap().translation.x = at.x + reach + 50.0;
        world.spawn(Shell::thrown(dwarf, at, None, damages));
        assert!(run(&mut world, MORTAR_DELAY + 0.01).is_empty());
        assert!(run(&mut world, IMPACT_WINDOW + 0.05).is_empty());
        world.get_mut::<Transform>(goblin).unwrap().translation.x = at.x;
        assert!(run(&mut world, 0.05).is_empty());
    }
}
