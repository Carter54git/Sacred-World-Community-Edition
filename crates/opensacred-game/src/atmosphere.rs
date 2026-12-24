//! The atmosphere: the ambient loop of the peace stream's ambient phase (`music`, #1177), as the
//! sound manager chooses it (`0x696A90`, `opensacred_rules::music::ambient_loop`;
//! docs/re/sound.md, "The atmosphere by the region"; #1093): by the region's music and the nature
//! of the hero's sector (`sectors.keyx +0x1D8`), the last sector's of music in a sector without,
//! the loops of the night in the dusk and by night (the phase of the day at `+0xA34`,
//! docs/re/daynight.md). Where the choice gives none, the loop that plays stays. It plays on a
//! channel of its own, rising as the music falls and falling as it rises, over the stream's
//! crossfade of 7 s; in its phase the loop changes as soon as the place calls for another
//! (docs/decisions/sound.md, "Peace stream's ambient and spot loops"). A loop left keeps its
//! place in the fights' calm and comes back there, in the music's table of places, as the
//! region's music does (`music::Music::leave`; docs/re/sound.md, "The tracks' places"; #3067).

use crate::sfx::PlayMiles;
use std::collections::HashMap;
use std::time::Duration;

use bevy::log::debug;
use bevy::prelude::{
    App, AssetServer, Assets, Handle, IntoScheduleConfigs, OnExit, Plugin, Res, ResMut, Resource,
    Update, resource_exists,
};
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, AudioTween,
};

use crate::daynight::{Clock, Phase};
use crate::events::{PlayNoted, Played};
use crate::fixed_step::LoadTracked as _;
use crate::frame::{Playing, Unpaused};
use crate::game::AppState;
use bevy_kira_audio::AudioApp;

/// The peace stream's crossfade (`0x69C4BB`).
const FADE: Duration = Duration::from_secs(7);
/// The channel of the ambient loops.
#[derive(Resource)]
pub struct Channel;

/// Maximum number of decoded ambient loops kept strongly referenced in [`Atmosphere::loaded`]:
/// each uncompressed stereo PCM loop can occupy tens of megabytes in RAM.
const MAX_LOADED_LOOPS: usize = 4;

#[derive(Resource, Default)]
pub struct Atmosphere {
    /// The loop file playing, relative to the asset directory, and whether it is a music that the
    /// place takes for its loop (the pub's, the undead siege's), at the music's volume.
    playing: Option<String>,
    music: bool,
    /// The loop playing: its sound id, its instance and its source.
    heard: Option<(u32, Handle<AudioInstance>, Handle<AudioSource>)>,
    /// Recently played ambient loops (`(last_use, handle)`), capped at [`MAX_LOADED_LOOPS`] and
    /// cleared when leaving `AppState::InGame`.
    loaded: HashMap<String, (u64, Handle<AudioSource>)>,
    /// Monotonic counter used for LRU eviction in `loaded`.
    load_tick: u64,
}

/// The loop playing left as its fade-out begins, its place kept in calm (`music::Music::leave`).
fn leave_loop(
    atmosphere: &mut Atmosphere,
    music: Option<&mut crate::music::Music>,
    (instances, sources): (&Assets<AudioInstance>, &Assets<AudioSource>),
) {
    if let Some((id, instance, source)) = atmosphere.heard.take()
        && let Some(music) = music
    {
        music.leave(id, (instances.get(&instance), sources.get(&source)));
    }
}

/// The fade-out duration when leaving the ambient loop: instant (`Duration::ZERO`) on a
/// fight-music cut-in (`0x695E70`), else the peace stream's 7 s crossfade (`0x694510`).
fn stop_fade_duration(cutting: bool) -> Duration {
    if cutting { Duration::ZERO } else { FADE }
}

/// The stop tween when leaving the ambient loop ([`stop_fade_duration`]).
fn stop_fade(cutting: bool) -> AudioTween {
    let duration = stop_fade_duration(cutting);
    if duration.is_zero() {
        AudioTween::default()
    } else {
        AudioTween::linear(duration)
    }
}

/// Plays the place's loop in the stream's ambient phase, where it was last left in calm, and lets
/// it fall in the other (docs/decisions/sound.md, "Music crossfades use Kira's linear tween").
pub fn choose(
    mut atmosphere: ResMut<Atmosphere>,
    mut music: Option<ResMut<crate::music::Music>>,
    (channel, played): (Res<AudioChannel<Channel>>, Res<Played>),
    (assets, instances, sources): (
        Res<AssetServer>,
        Res<Assets<AudioInstance>>,
        Res<Assets<AudioSource>>,
    ),
    clock: Res<Clock>,
) {
    // The music's phase, a fight's music, or a spot loop: the loop falls (at once on cut-ins).
    let cutting = music.as_deref().is_some_and(crate::music::Music::cutting);
    let Some(music) = music.as_deref_mut().filter(|music| music.ambient()) else {
        if atmosphere.playing.take().is_some() {
            leave_loop(
                &mut atmosphere,
                music.as_deref_mut(),
                (&instances, &sources),
            );
            channel.stop().fade_out(stop_fade(cutting));
        }
        return;
    };
    // The scripts hold the stream: no loop changes (`0x694616`).
    if music.holds() {
        return;
    }
    let night = matches!(clock.phase(), Phase::Dusk | Phase::Night);
    let Some((id, file)) = music.place_loop(night) else {
        return;
    };
    if atmosphere.playing.as_deref() == Some(file) {
        return;
    }
    debug!("atmosphere: {file}");
    let track = atmosphere.cache_loop(file, || assets.load_tracked(file.to_owned()));
    // At its factor, at the effects' volume; a music that the choice takes for a loop (the
    // pub's, the undead siege's) at the music's (`volumes`).
    let volume = music.factor(id);
    let file = file.to_owned();
    atmosphere.music = !music.atmo(id);
    leave_loop(&mut atmosphere, Some(music), (&instances, &sources));
    let place = music.place(id);
    channel.stop().fade_out(AudioTween::linear(FADE));
    let mut playing = channel.play_noted(track.clone(), &played);
    playing
        .looped()
        .miles(volume, 0.0)
        .fade_in(AudioTween::linear(FADE));
    if let Some(place) = place {
        debug!("atmosphere: {id} opens at {place:.1} s");
        playing.start_from(place);
    }
    atmosphere.heard = Some((id, playing.handle(), track));
    atmosphere.playing = Some(file);
}

impl Atmosphere {
    /// Whether its channel plays a music that the place takes for its loop, at the music's
    /// volume (`volumes`).
    pub fn plays_music(&self) -> bool {
        self.playing.is_some() && self.music
    }

    /// Returns a cached ambient loop handle or loads it, evicting the least-recently-used
    /// non-playing entry past [`MAX_LOADED_LOOPS`].
    fn cache_loop(
        &mut self,
        file: &str,
        load: impl FnOnce() -> Handle<AudioSource>,
    ) -> Handle<AudioSource> {
        self.load_tick = self.load_tick.wrapping_add(1);
        let tick = self.load_tick;
        if let Some((used, handle)) = self.loaded.get_mut(file) {
            *used = tick;
            return handle.clone();
        }
        let handle = load();
        if self.loaded.len() >= MAX_LOADED_LOOPS
            && let Some(oldest) = self
                .loaded
                .iter()
                .filter(|(key, _)| self.playing.as_deref() != Some(key.as_str()))
                .min_by_key(|(_, (used, _))| *used)
                .map(|(key, _)| key.clone())
        {
            self.loaded.remove(&oldest);
        }
        self.loaded.insert(file.to_owned(), (tick, handle.clone()));
        handle
    }
}

/// Stops the ambient loop of the game left and releases its cached audio handles.
pub fn leave(channel: Res<AudioChannel<Channel>>, atmosphere: Option<ResMut<Atmosphere>>) {
    channel.stop();
    if let Some(mut atmosphere) = atmosphere {
        atmosphere.playing = None;
        atmosphere.heard = None;
        atmosphere.loaded.clear();
    }
}

/// The ambient loops, in a game whose music is on (`game`).
pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.add_audio_channel::<Channel>()
            .add_systems(
                Update,
                choose
                    .after(crate::music::fight)
                    .before(crate::music::play)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(resource_exists::<Atmosphere>),
            )
            .add_systems(OnExit(AppState::InGame), leave);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loaded_loops_evict_lru_past_cap_and_clear_on_leave() {
        let mut atmo = Atmosphere::default();
        for idx in 0..MAX_LOADED_LOOPS {
            atmo.cache_loop(&format!("loop_{idx}.ogg"), Handle::default);
        }
        assert_eq!(atmo.loaded.len(), MAX_LOADED_LOOPS);
        // Protect loop_0 as active and refresh loop_1 so loop_2 is evicted next.
        atmo.playing = Some("loop_0.ogg".into());
        atmo.cache_loop("loop_1.ogg", Handle::default);
        atmo.cache_loop("loop_new.ogg", Handle::default);
        assert_eq!(atmo.loaded.len(), MAX_LOADED_LOOPS);
        assert!(atmo.loaded.contains_key("loop_0.ogg"));
        assert!(atmo.loaded.contains_key("loop_1.ogg"));
        assert!(!atmo.loaded.contains_key("loop_2.ogg"));
        assert!(atmo.loaded.contains_key("loop_new.ogg"));

        let mut app = App::new();
        app.init_resource::<AudioChannel<Channel>>()
            .insert_resource(atmo)
            .add_systems(Update, leave);
        app.update();
        let atmo = app.world().resource::<Atmosphere>();
        assert!(atmo.loaded.is_empty());
        assert!(atmo.playing.is_none());
        assert!(atmo.heard.is_none());
    }

    #[test]
    fn stop_fade_is_instant_on_cut_in_and_choose_runs_between_fight_and_play() {
        use bevy::asset::AssetApp;
        use bevy::state::app::AppExtStates;
        use opensacred_data::sound::{Music as Track, Sound, SoundName};
        use opensacred_data::world::{SectorEntry, World};
        assert_eq!(stop_fade_duration(true), Duration::ZERO);
        assert_eq!(stop_fade_duration(false), FADE);

        // Verify schedule ordering: in a single frame where `music::fight` starts a cut-in
        // (`fighting = Some(..), cut = true`), `atmosphere::choose` runs after `music::fight` and
        // before `music::play`, observing `music.cutting() == true` and clearing `playing`/`heard`.
        #[derive(Resource, Default)]
        struct Observed(Option<bool>);

        let names = [
            (0x1980, "MUSIC_WOOD01"),
            (6514, "ATMO_WOOD_DAY"),
            (6530, "MUSIC_FIGHT01"),
            (6531, "MUSIC_FIGHT02"),
            (6532, "MUSIC_FIGHT03"),
            (6533, "MUSIC_FIGHT04"),
            (6534, "MUSIC_FIGHT05"),
            (6535, "MUSIC_FIGHT06"),
            (6536, "MUSIC_FIGHT07"),
            (6537, "MUSIC_FIGHT08"),
            (6538, "MUSIC_FIGHT09"),
        ];
        let sound = Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: names
                .iter()
                .map(|&(id, name)| Track {
                    id: Some(id),
                    name: name.to_owned(),
                })
                .collect(),
            names: names
                .iter()
                .map(|&(id, name)| SoundName {
                    id,
                    name: format!("SOUND_FX_{name}"),
                })
                .collect(),
        };
        let world = World {
            sectors: vec![SectorEntry {
                x: 50,
                y: 39,
                id: 1,
                file: String::new(),
                area: 1,
                music: 0x1980,
                dungeon: false,
                weather: Vec::new(),
                nature: 0x40,
                reach: None,
            }],
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let music = crate::music::Music::new(&world, &sound);
        // Put the hero in a sector with music and ambient phase, with an active ambient loop.
        let start = crate::iso::ground(50.0 * 64.0 + 10.0, 39.0 * 64.0 + 10.0);
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::state::app::StatesPlugin,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .init_asset::<AudioSource>()
        .insert_state(AppState::InGame)
        .insert_state(crate::pause::Play::Running)
        .add_plugins((crate::music::MusicPlugin, AtmospherePlugin))
        .insert_resource(music)
        .insert_resource(Atmosphere {
            playing: Some("sound/atmo_wood_day.ogg".into()),
            heard: Some((6514, Handle::default(), Handle::default())),
            ..Atmosphere::default()
        })
        .insert_resource(Clock::at(12, 0))
        .insert_resource(crate::voices::Engaged(9))
        .init_resource::<Observed>()
        .add_message::<crate::scripts::ScriptSound>()
        .add_message::<crate::fight::Hit>()
        .add_systems(
            Update,
            (|music: Res<crate::music::Music>, mut seen: ResMut<Observed>| {
                seen.0 = Some(music.cutting());
            })
            .after(crate::music::fight)
            .before(choose),
        );
        app.world_mut().spawn((
            crate::hero::Body::standing(),
            bevy::prelude::Transform::from_translation(start),
            bevy::prelude::GlobalTransform::from_translation(start),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        for _ in 0..9 {
            app.world_mut().spawn((
                bevy::prelude::GlobalTransform::from_translation(start),
                crate::ai::Mind::new(start, 0, (false, false), None, [100.0, 200.0], (33, 8)),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ));
        }
        // Frame 1 starts the peace stream; advance > 1 s so `fight` weighs and cuts in on frame 2.
        // Run `Update` directly so `bevy_kira_audio`'s `PostUpdate` audio-output system is skipped
        // in headless tests while exercising the exact `MusicPlugin` + `AtmospherePlugin` ordering.
        app.world_mut().run_schedule(Update);
        app.world_mut()
            .resource_mut::<bevy::prelude::Time>()
            .advance_by(Duration::from_secs(2));
        app.world_mut().run_schedule(Update);
        assert_eq!(app.world().resource::<Observed>().0, Some(true));
        let atmo = app.world().resource::<Atmosphere>();
        assert!(atmo.playing.is_none());
        assert!(atmo.heard.is_none());
        // `music::play` ran after `choose` and consumed `cut`.
        assert!(!app.world().resource::<crate::music::Music>().cutting());
    }
}
