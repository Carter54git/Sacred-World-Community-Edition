//! The world's weather (#1072, docs/re/weather.md): the rain, the fog and the snow that the sector
//! the hero is in chooses by its weather entries (`world.ron`), on timers of real time that every
//! sector shares, and their levels moving toward what the choice wants as the game runs
//! (`opensacred_rules::weather`), the rolls `Sacred.exe`'s (`tables/weather_rolls.ron`). `skies`
//! draws and plays it (#1073); the overlay (F7) and `state` show it, and the console's
//! `setrain`, `setfog` and `setsnow` set it, as the original's do (`0x614230`). It takes the
//! screen's quakes and jolts too, which the arts, the spells and the steps send
//! ([`Weather::set`]), dropped while the settings' `[graphics] screen_quake` is off (#1096),
//! counts the storm's lightnings and the quakes for `skies`, sends `fliers` the crow or the bat
//! due over the camera by the sector's nature, and tells `butterflies` the sector's entries of
//! them. The item set 39 worn whole snows too ([`set_snow`], #2911).

use std::collections::HashMap;

use bevy::prelude::{
    App, IntoScheduleConfigs, MessageWriter, OnEnter, OnExit, Plugin, Query, Real, Res, ResMut,
    Resource, Time, Transform, Update, With, World,
};
use opensacred_data::tables::WEATHER_ROLLS;
use opensacred_data::world::{SIDE, SectorWeather, WeatherKind};
use opensacred_rules::spawning::Rng;
use opensacred_rules::weather::{self, Event};

use crate::frame::Playing;
use crate::game::{AppState, Data};
use crate::{hero, paths};

/// The seed of the storm's lightning's `rand()` (**estimate**: any).
const SEED: usize = 0x5C;

/// The rolls of `tables/weather_rolls.ron`, empty when the file is absent: `Weather::roll` then
/// returns `0`, so weather runs at its shortest durations and least intensity
/// (docs/decisions/weather.md, "Weather times span their range").
#[derive(Resource, Default)]
pub struct Rolls(Vec<u8>);

impl Rolls {
    /// Reads `tables/weather_rolls.ron` through `tables`, falling back to an empty list when the
    /// file is absent.
    pub fn read(tables: &crate::tables::Tables) -> anyhow::Result<Self> {
        match tables.weather_rolls()? {
            Some(rolls) => Ok(Self(rolls.to_vec())),
            None => {
                bevy::log::warn!(
                    "weather: no {}; weather runs at shortest durations and least intensity",
                    tables.path(WEATHER_ROLLS).display()
                );
                Ok(Self::default())
            }
        }
    }

    /// The loaded roll bytes.
    #[cfg(test)]
    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

/// The weather of a game played: the renderer's state of it, the sectors' entries by their
/// places and ids, and the lightning's dice.
#[derive(Resource)]
pub struct Weather {
    pub state: weather::Weather,
    /// Each sector's id, weather entries and nature, by which the fliers come.
    sectors: HashMap<(u32, u32), (u32, Vec<SectorWeather>, u8)>,
    dice: Rng,
    /// The lightnings come since `skies` last drew them.
    pub lightnings: u32,
    /// The quakes sent since `skies` last heard them.
    pub quakes: u32,
    /// Whether the screen quakes and jolts, the settings' `[graphics] screen_quake`
    /// ([`follow_settings`]).
    pub screen_quake: bool,
    /// Last seen `(set_39_snows, hero_sector)` for [`set_snow`], kept on the per-game resource so
    /// new games and save loads start fresh.
    set_snow: (bool, Option<(i32, i32)>),
}

impl Weather {
    /// The weather of a new game in the world `world`, of no weather yet.
    pub fn new(world: &opensacred_data::world::World) -> Self {
        Self {
            state: weather::Weather::default(),
            sectors: world
                .sectors
                .iter()
                .map(|entry| {
                    (
                        (entry.x, entry.y),
                        (entry.id, entry.weather.clone(), entry.nature),
                    )
                })
                .collect(),
            dice: crate::seed::dice(SEED),
            lightnings: 0,
            quakes: 0,
            screen_quake: true,
            set_snow: (false, None),
        }
    }

    /// The weather takes `event`: the console's `setrain`, `setfog`, `setsnow` (`0x614230`) and
    /// `setquake`, their kinds' events of their values, at most 100, and the quakes and jolts
    /// that the arts, the spells and the steps send. A quake or a jolt is dropped, its sound with
    /// it, while the screen quakes not (`SCREEN_QUAKE` off, `0x81DDE0` at `0x419CD1` and
    /// `0x419D42`).
    pub fn set(&mut self, event: Event) {
        if !self.screen_quake && matches!(event, Event::Quake(_) | Event::Jolt(_)) {
            return;
        }
        if matches!(event, Event::Quake(value) if value > 0) {
            self.quakes += 1;
        }
        self.state.event(event, &mut self.dice);
    }

    /// How many entries of the butterflies the sector at `at` has (`butterflies`).
    pub fn butterflies(&self, at: (u32, u32)) -> u32 {
        self.sectors.get(&at).map_or(0, |(_, entries, _)| {
            let count = entries
                .iter()
                .filter(|entry| entry.kind == WeatherKind::Butterflies)
                .count();
            u32::try_from(count).unwrap_or(0)
        })
    }

    /// What the overlay shows of it: the rain's drops, the fog's alpha and the snow's flakes now,
    /// none while no kind is on.
    pub fn levels(&self) -> Option<(u32, u32, u32)> {
        let state = &self.state;
        (state.flags & (weather::RAIN | weather::FOG | weather::SNOW) != 0).then_some((
            state.rain.now,
            state.fog.now,
            state.snow.now,
        ))
    }
}

/// The weather's choice and its levels, at each frame of a game (`0x625290`, `0x41A4F0`): the
/// sector the hero is in chooses by its entries at the time of real time, which runs on in the
/// pause, and the levels move by the game's time, which the pause holds; a flier due over the
/// camera by the sector's nature goes to `fliers`.
fn choose(
    real: Res<Time<Real>>,
    mut due: MessageWriter<crate::fliers::Due>,
    time: Res<Time>,
    rolls: Res<Rolls>,
    weather: Option<ResMut<Weather>>,
    heroes: Query<&Transform, With<hero::Body>>,
) {
    let (Some(mut weather), Some(at)) = (weather, heroes.iter().next()) else {
        return;
    };
    let weather = &mut *weather;
    let side = u32::try_from(SIDE).unwrap_or(64);
    let (x, y) = paths::cell_of(at.translation.x, at.translation.z);
    if let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y))
        && let Some((id, entries, nature)) = weather.sectors.get(&(x / side, y / side))
    {
        let now = real.elapsed_secs_f64() * 1_000.0;
        weather
            .state
            .choose(now, *id, entries, &rolls.0, &mut weather.dice);
        // docs/decisions/weather.md, "Fliers share the real-time clock with weather".
        if let Some(kind) = weather.state.fliers(now / 1_000.0, *nature, &rolls.0) {
            due.write(crate::fliers::Due(kind));
        }
    }
    let lightnings = weather.state.update(time.delta_secs(), &mut weather.dice);
    if lightnings > 0 {
        bevy::log::debug!("weather: a lightning");
        weather.lightnings += lightnings;
    }
}

/// The snow of the item set 39 worn whole (its flag `0x2`, `set_bonuses::SNOWS`, #2911): the
/// weather's snow at 100 as the flag comes, at 0 as it goes (`0x57D362`), and at 100 again at each
/// change of the hero's sector while it holds (`0x5FCB70`), after the sector's own choice; the
/// snow over the whole view, the weather's (seen).
fn set_snow(
    weather: Option<ResMut<Weather>>,
    heroes: Query<(&Transform, Option<&crate::fight::Holding>), With<hero::Body>>,
) {
    let (Some(mut weather), Some((at, holding))) = (weather, heroes.iter().next()) else {
        return;
    };
    let snows = holding.is_some_and(|holding| holding.0.sets.snows());
    let (x, y) = paths::cell_of(at.translation.x, at.translation.z);
    let side = i32::try_from(SIDE).unwrap_or(64);
    let sector = Some((x.div_euclid(side), y.div_euclid(side)));
    let (snowed, last) = weather.set_snow;
    if snows != snowed {
        bevy::log::info!(
            "weather: the set's snow {}",
            if snows { "comes" } else { "goes" }
        );
        weather.set(Event::Snow(if snows { 100 } else { 0 }));
    } else if snows && sector != last {
        weather.set(Event::Snow(100));
    }
    weather.set_snow = (snows, sector);
}

/// A new game's weather, of none yet.
fn begin(world: &mut World) {
    let Some(data) = world.get_resource::<Data>() else {
        return;
    };
    let weather = Weather::new(&data.0.world);
    world.insert_resource(weather);
}

fn end(world: &mut World) {
    world.remove_resource::<Weather>();
}

pub struct WeatherPlugin;

/// Takes the settings' `[graphics] screen_quake` into the weather as it changes (#1096).
fn follow_settings(
    settings: Option<Res<crate::settings::Settings>>,
    weather: Option<ResMut<Weather>>,
) {
    let (Some(settings), Some(mut weather)) = (settings, weather) else {
        return;
    };
    if weather.screen_quake != settings.graphics.screen_quake {
        weather.screen_quake = settings.graphics.screen_quake;
    }
}

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(OnExit(AppState::InGame), end)
            .add_systems(
                Update,
                (follow_settings, choose, set_snow).chain().in_set(Playing),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quake_and_a_jolt_are_dropped_while_the_screen_quakes_not() {
        let world = opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let mut weather = Weather::new(&world);
        weather.set(Event::Quake(30));
        weather.set(Event::Jolt(18));
        assert_eq!(weather.quakes, 1);
        assert!(weather.state.quake > 0.0 && weather.state.jolt > 0.0);
        let mut still = Weather::new(&world);
        still.screen_quake = false;
        still.set(Event::Quake(30));
        still.set(Event::Jolt(18));
        assert_eq!(still.quakes, 0);
        assert!(still.state.quake == 0.0 && still.state.jolt == 0.0);
    }

    #[test]
    fn the_set_39_worn_whole_snows_and_snows_again_in_each_new_sector() {
        use bevy::prelude::Vec3;
        let world = opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let mut app = App::new();
        app.insert_resource(Weather::new(&world))
            .add_systems(Update, set_snow);
        let holding = |flags| {
            crate::fight::Holding(opensacred_rules::fight::Holds {
                sets: opensacred_rules::set_bonuses::Stats {
                    flags,
                    ..Default::default()
                },
                ..Default::default()
            })
        };
        let hero = app
            .world_mut()
            .spawn((
                Transform::default(),
                hero::Body::standing(),
                holding(opensacred_rules::set_bonuses::SNOWS),
            ))
            .id();
        // The flakes wanted, 30 for each of the snow's value.
        let wanted = |app: &App| app.world().resource::<Weather>().state.snow.wanted;
        // The flag comes: the snow at 100.
        app.update();
        assert_eq!(wanted(&app), 3_000);
        // The sector's own choice stops it; in the same sector it stays so.
        app.world_mut()
            .resource_mut::<Weather>()
            .set(Event::Snow(0));
        app.update();
        assert_eq!(wanted(&app), 0);
        // A new sector: the snow at 100 again.
        let far = crate::iso::CELL * f32::from(u16::try_from(SIDE).unwrap_or(64)) * 1.5;
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = Vec3::new(far, 0.0, 0.0);
        app.update();
        assert_eq!(wanted(&app), 3_000);
        // The flag goes: the snow at 0.
        app.world_mut().entity_mut(hero).insert(holding(0));
        app.update();
        assert_eq!(wanted(&app), 0);
    }

    #[test]
    fn set_snow_state_resets_with_each_new_weather_resource() {
        let world = opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let holding = |flags| {
            crate::fight::Holding(opensacred_rules::fight::Holds {
                sets: opensacred_rules::set_bonuses::Stats {
                    flags,
                    ..Default::default()
                },
                ..Default::default()
            })
        };
        let mut app = App::new();
        app.insert_resource(Weather::new(&world))
            .add_systems(Update, set_snow);
        let hero = app
            .world_mut()
            .spawn((
                Transform::default(),
                hero::Body::standing(),
                holding(opensacred_rules::set_bonuses::SNOWS),
            ))
            .id();
        app.update();
        assert_eq!(app.world().resource::<Weather>().state.snow.wanted, 3_000);

        // Fresh Weather with the same set-39 hero in the same sector still starts set snow.
        app.insert_resource(Weather::new(&world));
        app.update();
        assert_eq!(app.world().resource::<Weather>().state.snow.wanted, 3_000);

        // Fresh Weather carrying saved snow with a non-set-39 hero preserves saved snow.
        let mut saved = Weather::new(&world);
        saved.set(Event::Snow(50));
        assert_eq!(saved.state.snow.wanted, 1_500);
        app.insert_resource(saved);
        app.world_mut().entity_mut(hero).insert(holding(0));
        app.update();
        assert_eq!(app.world().resource::<Weather>().state.snow.wanted, 1_500);
    }

    #[test]
    fn levels_ignores_quake_and_storm_flags_without_rain_fog_or_snow() {
        let world = opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let mut weather = Weather::new(&world);
        weather.set(Event::Quake(30));
        assert_eq!(weather.levels(), None);
        weather.set(Event::Fog(20));
        assert_eq!(weather.levels(), Some((0, 0, 0)));
        weather.set(Event::Fog(0));
        weather.state.update(0.5, &mut weather.dice);
        assert_eq!(weather.levels(), None);
        weather.state.flags = weather::STORM;
        assert_eq!(weather.levels(), None);
    }
}
