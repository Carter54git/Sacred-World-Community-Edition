//! The land explored (#1568; docs/re/maps.md, "The lens and the fog of war"): as the hero steps
//! into a cell, the cells about it explored by the stamp of the time and the place
//! (`opensacred_rules::explored`, `0x5997C0`): a disc 29 cells across by day, 15 at night, a
//! smaller patch in a dungeon; the world map's lens shows the rest under its fog (`minimap`). A
//! creature's teleport stamps the land about its arrival so too ([`stamp_about`]).

use bevy::prelude::*;
use opensacred_rules::explored::{Explored, Sectors, Stamp};

use crate::daynight::{Clock, Dungeons};
use crate::game::AppState;
use crate::hero::Body;
use crate::paths;

/// The land the hero has explored.
#[derive(Resource, Default, Debug, Deref, DerefMut)]
pub struct Land(pub Explored);

/// The sectors the hero has seen, entered, and visited (`0x1000`, `0x6263B0`), which drive the
/// world map's names, frontier, portals, and `entered_count`.
#[derive(Resource, Default, Debug, Deref, DerefMut)]
pub struct MapSectors(pub Sectors);

/// The areas initialised by the sectors seen (`opensacred_rules::explored::Sectors::initialised`),
/// each sector's area the streamer's; none without the streamer.
pub(crate) fn initialised(
    sectors: &MapSectors,
    streamer: Option<&crate::sectors::Streamer>,
) -> std::collections::BTreeSet<u8> {
    streamer.map_or_else(Default::default, |streamer| {
        sectors.initialised(|(x, y)| streamer.area((u32::from(x), u32::from(y))))
    })
}

/// The last cell stamped by [`stamp`] (`0xAD4404`), cleared on [`AppState::InGame`] entry so a
/// new game or load starting on the previous game's last cell still stamps and enters its sector.
#[derive(Resource, Default, Debug)]
struct LastCell(Option<paths::Cell>);

/// Stamps the cells about the hero as it steps into a cell, the last one kept (`0xAD4404`).
fn stamp(
    heroes: Query<&GlobalTransform, With<Body>>,
    (clock, dungeons): (Option<Res<Clock>>, Option<Res<Dungeons>>),
    (mut land, mut sectors, mut last): (ResMut<Land>, ResMut<MapSectors>, ResMut<LastCell>),
) {
    let Some(hero) = heroes.iter().next() else {
        return;
    };
    let at = hero.translation();
    let cell = paths::cell_of(at.x, at.z);
    if last.0 == Some(cell) {
        return;
    }
    last.0 = Some(cell);
    let sector = (
        u32::try_from(cell.0.div_euclid(64)).unwrap_or(0),
        u32::try_from(cell.1.div_euclid(64)).unwrap_or(0),
    );
    // The sector entered, as its cell's first step into it marks it (`0x6263B0`).
    if let (Ok(x), Ok(y)) = (u16::try_from(sector.0), u16::try_from(sector.1))
        && !sectors.entered((x, y))
    {
        sectors.enter((x, y));
    }
    stamp_about(&mut land, cell, clock.as_deref(), dungeons.as_deref());
}

/// Stamps the cells about `cell` explored by the stamp of the time on `clock` (noon without one)
/// and of the place, a dungeon's where `dungeons` holds its sector (`0x5997C0`).
pub(crate) fn stamp_about(
    land: &mut Land,
    cell: paths::Cell,
    clock: Option<&Clock>,
    dungeons: Option<&Dungeons>,
) {
    let sector = (
        u32::try_from(cell.0.div_euclid(64)).unwrap_or(0),
        u32::try_from(cell.1.div_euclid(64)).unwrap_or(0),
    );
    let dungeon = dungeons.is_some_and(|dungeons| dungeons.sector(sector));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the minutes of a day, below 1,440"
    )]
    let minute = clock.map_or(12 * 60, |clock| clock.minutes() as u32);
    land.stamp(cell, Stamp::at(minute, dungeon));
}

/// Reveals the fog of war and marks every sector of `world` entered, visited, and seen
/// (the console's `reveal-map`). Returns how many sectors were revealed.
pub(crate) fn reveal_all(
    world: &opensacred_data::world::World,
    land: &mut Land,
    sectors: &mut MapSectors,
) -> usize {
    let mut count = 0;
    for entry in &world.sectors {
        if let (Ok(x), Ok(y)) = (u16::try_from(entry.x), u16::try_from(entry.y)) {
            land.0.reveal_sector((x, y));
            sectors.0.enter((x, y));
            count += 1;
        }
    }
    count
}

/// A new game's land, unexplored, and its sectors those of its first walk
/// (`Sectors::new_game`); a load puts its own back after it (`saves`).
fn reset(mut land: ResMut<Land>, mut sectors: ResMut<MapSectors>, mut last: ResMut<LastCell>) {
    *land = Land::default();
    *sectors = MapSectors(Sectors::new_game());
    last.0 = None;
}

/// The land explored.
pub struct ExploredPlugin;

impl Plugin for ExploredPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Land>()
            .init_resource::<MapSectors>()
            .init_resource::<LastCell>()
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(
                Update,
                stamp
                    .after(crate::frame::Step::HeroMove)
                    .before(crate::frame::Step::Follow)
                    .in_set(crate::frame::Playing),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn starting_a_second_game_at_the_same_cell_stamps_fog_and_enters_sector() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Land>()
            .init_resource::<MapSectors>()
            .init_resource::<LastCell>()
            .add_systems(Update, stamp);

        let cell = (3241, 2511);
        let at = paths::centre(cell);
        app.world_mut().spawn((
            Body::standing(),
            GlobalTransform::from_translation(Vec3::new(at.x, 0.0, at.y)),
        ));

        app.update();
        assert!(app.world().resource::<Land>().explored(cell));
        assert!(app.world().resource::<MapSectors>().entered((50, 39)));

        // Re-entering `AppState::InGame` runs `reset`, which must clear `LastCell` so the next
        // game starting at the same cell still stamps fog and enters sector (50, 39).
        app.world_mut().run_system_once(reset).unwrap();
        assert!(!app.world().resource::<Land>().explored(cell));
        assert!(!app.world().resource::<MapSectors>().entered((50, 39)));

        app.update();
        assert!(app.world().resource::<Land>().explored(cell));
        assert!(app.world().resource::<MapSectors>().entered((50, 39)));
    }
}
