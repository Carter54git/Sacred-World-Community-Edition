//! The menus' sound (docs/re/menus.md, "The sound"; #1128): `SOUND_FX_MENU_ADDON` as their music,
//! looping from their start through all their screens; each drop's sound as it falls into the water (`ripples::Fallen`), a cave's on the choices of the
//! hero; and the idle sounds, a roll every half a second, the woods' or the dungeons' by the last
//! drop's water, as the original's sound manager plays them in its menus' state (`0x69B770`).
//! A drop's and an idle sound play at the effects' volume, panned and at a rate at random; the
//! choices' figures speak their classes' introductions (`choice`).

use crate::sfx::PlayMiles;
use bevy::prelude::*;
use bevy_kira_audio::AudioApp;
use bevy_kira_audio::prelude::{Audio, AudioChannel, AudioControl, AudioSource};

use crate::events::{PlayNoted, Played};
use crate::fixed_step::LoadTracked as _;
use crate::game::AppState;
use crate::music;
use crate::ripples::Fallen;
use crate::sfx::Sfx;
use crate::sound;

/// `SOUND_FX_MENU_ADDON`, the menus' music (`mp3/MENU_ADDON.mp3`).
const MUSIC: u32 = 6700;
/// The drops' sounds, `SOUND_FX_WATERDRIPPLE01` and `02`, and the caves' (`_CAVE01`, `_CAVE02`).
const DRIPS: [u32; 2] = [7015, 7016];
const CAVE_DRIPS: [u32; 2] = [7017, 7018];
/// How often the idle sounds roll, in seconds, and the odds that a roll plays one.
const IDLE_EVERY: f32 = 0.5;
const IDLE_ODDS: u32 = 5;
/// The idle sounds' runs, their first id and how many: `SOUND_FX_IDLEFX_WOOD01` to `20`,
/// `_GLOBAL01` to `10` and `_DUNGEON01` to `16`; the main menu takes the woods' one roll in four,
/// the choices the dungeons' one in three, the rest the global ones.
const WOOD: (u32, u32) = (16160, 20);
const GLOBAL: (u32, u32) = (16120, 10);
const DUNGEON: (u32, u32) = (16220, 16);
const WOOD_ODDS: u32 = 4;
const DUNGEON_ODDS: u32 = 3;
/// The drops' pans, 0.1 and up to 0.8 more of 0 to 1, the idle sounds' 0.3 and up to 0.4 more,
/// and both's rate factor, 0.3 and up to 0.4 more, which the client plays at the sample's rate
/// times the factor + 0.5 (`0x693510`).
const DRIP_PAN: (f32, f32) = (0.1, 0.8);
const IDLE_PAN: (f32, f32) = (0.3, 0.4);
const RATE: (f32, f32) = (0.3, 0.4);

/// The channel of the figures' introductions on the choice of the hero (`choice`), which one stop
/// silences whether it plays or still loads, at the speech's volume (`0x67E466`, `volumes`).
#[derive(Resource)]
pub struct Introductions;

/// The idle sounds' clock and whether the last drop fell into a cave's water, which chooses
/// them, as the sound manager keeps it from the drop's event (`+0x88`).
#[derive(Resource, Default)]
struct Idle {
    since: f32,
    cave: bool,
    /// The menus' music, held while it plays.
    music: Option<Handle<AudioSource>>,
}

/// Plays the sample of the sound `id` at the effects' volume, at the pan of `pan` and the rate of
/// `rate`, each a base and up to a span more of a roll, the pan from 0 left to 1 right.
fn play(
    (sfx, (audio, played), assets): (&mut Sfx, (&Audio, &Played), &AssetServer),
    id: u32,
    pan: (f32, f32),
    rate: (f32, f32),
) {
    let Some((id, file)) = sfx.with_id(id) else {
        return;
    };
    let pan = pan.0 + pan.1 * sfx.share();
    let rate = rate.0 + rate.1 * sfx.share() + 0.5;
    let sample = sfx.sample(id, file, assets);
    audio
        .play_noted(sample, played)
        .miles(1.0, pan * 2.0 - 1.0)
        .with_playback_rate(f64::from(rate));
    debug!("menu: sound {id}, panned {pan:.2}, at a rate of {rate:.2}");
}

/// Each drop's sound as it falls, one of its water's two at even odds.
fn drip(
    mut fallen: MessageReader<Fallen>,
    mut idle: ResMut<Idle>,
    mut sfx: ResMut<Sfx>,
    (audio, played): (Res<Audio>, Res<Played>),
    assets: Res<AssetServer>,
) {
    for drop in fallen.read() {
        idle.cave = drop.cave;
        let drips = if drop.cave { CAVE_DRIPS } else { DRIPS };
        let id = drips[usize::try_from(sfx.dice.below(2)).unwrap_or(0)];
        play((&mut sfx, (&audio, &played), &assets), id, DRIP_PAN, RATE);
    }
}

/// Every half a second of the menus, one chance in five of an idle sound: the woods' one in four
/// on the main menu, the dungeons' one in three on the choices, else a global one.
fn murmur(
    time: Res<Time<Real>>,
    mut idle: ResMut<Idle>,
    mut sfx: ResMut<Sfx>,
    (audio, played): (Res<Audio>, Res<Played>),
    assets: Res<AssetServer>,
) {
    idle.since += time.delta_secs();
    if idle.since <= IDLE_EVERY {
        return;
    }
    idle.since = 0.0;
    if sfx.dice.below(IDLE_ODDS) != 1 {
        return;
    }
    let (own, odds) = if idle.cave {
        (DUNGEON, DUNGEON_ODDS)
    } else {
        (WOOD, WOOD_ODDS)
    };
    let (first, count) = if sfx.dice.below(odds) == 0 {
        own
    } else {
        GLOBAL
    };
    let id = first + sfx.dice.below(count);
    play((&mut sfx, (&audio, &played), &assets), id, IDLE_PAN, RATE);
}

/// The menus' music from their start, looping; the menus' start closes whatever music played (the
/// sound event (12, 2, 0), `0x67A7A0`).
fn start(
    mut idle: ResMut<Idle>,
    (channel, played): (Res<AudioChannel<music::Channel>>, Res<Played>),
    index: Option<Res<sound::Index>>,
    assets: Res<AssetServer>,
) {
    channel.stop();
    let Some(file) = index.as_deref().and_then(|index| {
        index
            .0
            .music
            .iter()
            .find(|music| music.id == Some(MUSIC))
            .map(sound::music_file)
    }) else {
        return;
    };
    debug!("menu: music {file}");
    let track = assets.load_tracked(file);
    // At the music's volume, its factor 1 (`MENU_ADDON`, `volumes`).
    channel
        .play_noted(track.clone(), &played)
        .looped()
        .miles(1.0, 0.0);
    idle.music = Some(track);
}

/// Stops the menus' music as a game starts, whose own music follows.
fn stop(mut idle: ResMut<Idle>, channel: Res<AudioChannel<music::Channel>>) {
    channel.stop();
    idle.music = None;
}

/// Whether water drops sound: in the menus (`AppState::Menu`) or during the in-game Export screen
/// (`Exporting::Shown`), where `cConsoleFX` plays cave water drips (`docs/re/menus.md`, "The sound").
fn dripping(
    app: Option<Res<State<AppState>>>,
    exporting: Option<Res<State<crate::pause::Exporting>>>,
) -> bool {
    app.is_some_and(|app| {
        *app.get() == AppState::Menu
            || (*app.get() == AppState::InGame
                && exporting.is_some_and(|export| *export.get() == crate::pause::Exporting::Shown))
    })
}

/// The menus' music, the drops' and the idle sounds.
pub struct MenuSoundPlugin;

impl Plugin for MenuSoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.init_resource::<Idle>()
            .add_audio_channel::<Introductions>()
            .add_systems(OnEnter(AppState::Menu), start)
            .add_systems(OnExit(AppState::Menu), stop)
            .add_systems(
                Update,
                drip.run_if(dripping)
                    .run_if(resource_exists::<Sfx>)
                    // None under a movie, whose channels stand (`movies`).
                    .run_if(not(resource_exists::<crate::movies::Movie>)),
            )
            .add_systems(
                Update,
                murmur
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_exists::<Sfx>)
                    .run_if(not(resource_exists::<crate::movies::Movie>)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pause::Exporting;
    use bevy_kira_audio::prelude::MainTrack;
    use std::time::Duration;

    #[test]
    fn in_game_export_plays_cave_water_drips_without_running_menu_murmur() {
        let mut samples = vec![7017, 7018];
        samples.extend(GLOBAL.0..GLOBAL.0 + GLOBAL.1);
        samples.extend(DUNGEON.0..DUNGEON.0 + DUNGEON.1);
        samples.extend(WOOD.0..WOOD.0 + WOOD.1);
        let sound = opensacred_data::sound::Sound {
            samples,
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        };
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_state(AppState::InGame)
        .insert_state(Exporting::Shown)
        .init_resource::<crate::events::Played>()
        .init_resource::<Idle>()
        .insert_resource(AudioChannel::<MainTrack>::default())
        .insert_resource(AudioChannel::<music::Channel>::default())
        .insert_resource(Sfx::new(&sound))
        .add_message::<Fallen>()
        .add_systems(
            Update,
            (
                drip.run_if(dripping)
                    .run_if(resource_exists::<Sfx>)
                    .run_if(not(resource_exists::<crate::movies::Movie>)),
                murmur
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_exists::<Sfx>)
                    .run_if(not(resource_exists::<crate::movies::Movie>)),
            ),
        );

        app.world_mut().resource_mut::<Idle>().since = IDLE_EVERY + 1.0;
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_secs(1));
        app.world_mut().write_message(Fallen { cave: true });
        app.update();

        let played = app.world().resource::<crate::events::Played>();
        assert_eq!(
            played.count(),
            1,
            "Exporting::Shown must play the cave drip alone without running menu murmur"
        );
        assert!(
            app.world().resource::<Idle>().since > IDLE_EVERY,
            "menu idle murmur must not run during InGame Export"
        );
    }
}
