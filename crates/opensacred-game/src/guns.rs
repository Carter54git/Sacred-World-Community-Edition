//! The Dwarf's mortar shells (#759; docs/re/arts.md, "The Dwarf's"): his 1086 throws one to its
//! point (`making`), and [`opensacred_rules::arts::MORTAR_DELAY`] later, whatever the distance, it
//! strikes every hostile creature alive within [`opensacred_rules::arts::MORTAR_REACH`] and its
//! size of the point with its damages (the impact 1020's, `0x5B05E3`), the fight's hit of fixed
//! damages, which lands, and sounds the impact's `DWARF_MOERSER_EINSCHLAG` there
//! (`0x7B7622`). Its burst at the muzzle is `dwarf_fires`', its impact's look `grenade_impacts`'.

use bevy::prelude::*;
use opensacred_rules::arts::{MORTAR_DELAY, MORTAR_REACH};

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
}

/// Strikes about each shell's point as its time comes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn explode(
    mut commands: Commands,
    time: Res<Time>,
    mut shells: Query<(Entity, &mut Shell)>,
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
    for (entity, mut shell) in &mut shells {
        shell.left -= time.delta_secs();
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
        for (target, at, way, mind, health, size) in &creatures {
            let size = size.map_or(crate::arrows::size(0), |size| size.0);
            if way.creature
                && way.level == shell.level
                && mind.hostile()
                && health.current > 0
                && (at.translation.xz() - shell.at).length() < MORTAR_REACH + size
            {
                debug!("guns: {entity} of {} strikes {target}", shell.by);
                hits.write(fight::Hit {
                    attacker: shell.by,
                    target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(shell.damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: true,
                    object: false,
                });
            }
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
