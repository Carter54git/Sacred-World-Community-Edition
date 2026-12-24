//! The pause (docs/10 §4): Esc in the game stops it under the original's Esc menu (`esc_menu`), and
//! again goes
//! on; P under the busy dialog's pause window (`busy_dialog`, #1687). Bevy's virtual time stops, so
//! that everything on the game's time stands still: the hero,
//! the NPCs and their clips, the clock, the liquids. The world takes no keys or clicks
//! (`frame::Unpaused`), and the sound pauses, fading out, to go on from where it stopped: paused
//! rather than muted, so that no track runs on unheard.
//!
//! The module also keeps the pauses that show no menu, a still frame's, a movie's and the world
//! map's ([`Still`]) and the scripts' `GameActive`'s ([`Halt`], #2425), which ends only its own;
//! and the choice of the hero in its export mode ([`Exporting`], #2554), under which the game runs
//! on.

use std::time::Duration;

use bevy::prelude::*;
use bevy_kira_audio::prelude::{Audio, AudioChannel, AudioControl, AudioTween};

use crate::frame::Unpaused;
use crate::game::AppState;
use crate::{atmosphere, music};

/// How a game goes: on, or paused.
#[derive(SubStates, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[source(AppState = AppState::InGame)]
pub enum Play {
    #[default]
    Running,
    Paused,
}

/// The choice of the hero in its export mode over the game (`choice`, #2554; `0x70E8A0`'s mode 5
/// while a game runs): the menu over the game's Export hides the menu and shows it, the game's
/// time running under it; its Back returns to the game, and Esc to the menu, the time standing
/// again (`0x70D6E0`'s action 0, `0x7325C0`; docs/re/underworld.md, "When the original writes
/// one").
#[derive(SubStates, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[source(AppState = AppState::InGame)]
pub enum Exporting {
    #[default]
    Hidden,
    Shown,
}

/// A pause without the pause's menu: a still frame's (the command `pause on`), a movie's
/// (`movies`) and the world map's (`world_map`).
#[derive(Resource, Default)]
pub struct Still(pub bool);

/// A pause under the busy dialog's pause window instead of the menu, the key P's (`busy_dialog`,
/// #1687), which Esc leaves alone.
#[derive(Resource, Default)]
pub struct Busy(pub bool);

/// The scripts' `GameActive` (131, the record walker's `0x475D50`; #2425; docs/re/netscript.md,
/// "Dialogues"): `asked` what the last of them asked and not yet done, `false` to stand the game's
/// time without entering [`Play::Paused`] or pausing audio, `true` to let it run; and `held`
/// whether the scripts currently hold the game's time paused, so opening and closing the Esc menu
/// over `GameActive 0` preserves it.
#[derive(Resource, Default)]
pub struct Halt {
    pub asked: Option<bool>,
    held: bool,
}

impl Halt {
    /// Whether the scripts' `GameActive 0` currently holds the game's time paused.
    pub(crate) fn held(&self) -> bool {
        self.held
    }
}

/// How long the sound takes to fade out and in.
const FADE: Duration = Duration::from_millis(200);

/// The channels of the sound: the music's, the ambient loops' and the effects', if the game has
/// its sound.
type Channels<'w> = (
    (
        Option<Res<'w, AudioChannel<music::Channel>>>,
        Option<Res<'w, AudioChannel<music::Once>>>,
    ),
    Option<Res<'w, AudioChannel<atmosphere::Channel>>>,
    (
        Option<Res<'w, AudioChannel<crate::ambience::Tiny>>>,
        Option<Res<'w, AudioChannel<crate::ambience::Normal>>>,
        Option<Res<'w, AudioChannel<crate::ambience::Big>>>,
    ),
    Option<Res<'w, AudioChannel<crate::skies::RainLoop>>>,
    Option<Res<'w, AudioChannel<crate::volumes::Speech>>>,
    Option<Res<'w, Audio>>,
);

/// Pauses the channel `channel`, fading it out, or where not `pausing` goes on with it, fading it
/// in.
fn hold<T: Resource>(channel: Option<&AudioChannel<T>>, pausing: bool) {
    let Some(channel) = channel else {
        return;
    };
    let tween = AudioTween::linear(FADE);
    if pausing {
        channel.pause().fade_out(tween);
    } else {
        channel.resume().fade_in(tween);
    }
}

/// Pauses every channel of the game's sound, or where not `pausing` goes on with each (#2823):
/// the music and its once-stream, the atmosphere, the three of the waters' loops, the rain's
/// loop, the speech and the effects'.
fn hold_all(channels: &Channels, pausing: bool) {
    let ((music, once), atmosphere, (tiny, normal, big), rain, speech, effects) = channels;
    hold(music.as_deref(), pausing);
    hold(once.as_deref(), pausing);
    hold(atmosphere.as_deref(), pausing);
    hold(tiny.as_deref(), pausing);
    hold(normal.as_deref(), pausing);
    hold(big.as_deref(), pausing);
    hold(rain.as_deref(), pausing);
    hold(speech.as_deref(), pausing);
    hold(effects.as_deref(), pausing);
}

/// Esc pauses the game, and again goes on, but from the key P's pause.
pub(crate) fn toggle(
    keys: crate::controls::Keys,
    (play, busy): (Res<State<Play>>, Res<Busy>),
    mut next: ResMut<NextState<Play>>,
) {
    if keys.just_pressed(crate::controls::Action::Back) && !busy.0 {
        next.set(match play.get() {
            Play::Running => Play::Paused,
            Play::Paused => Play::Running,
        });
    }
}

/// Carries out what the scripts' `GameActive` asked: holds the game's virtual time and
/// [`Unpaused`] systems without entering [`Play::Paused`], setting [`Still`], or pausing audio, so
/// pressing Esc during `GameActive 0` opens the Esc menu and closing it restores `GameActive 0`
/// (`0x475D50`; docs/re/netscript.md, "Dialogues").
fn halt(mut halt: ResMut<Halt>, play: Res<State<Play>>, mut time: ResMut<Time<Virtual>>) {
    let Some(active) = halt.asked.take() else {
        return;
    };
    if !active {
        halt.held = true;
        time.pause();
    } else if halt.held {
        halt.held = false;
        if *play.get() == Play::Running {
            time.unpause();
        }
    }
}

/// Stops the game's time at the end of the frame that asks for the pause, wherever it is asked
/// from: Bevy advances the virtual time at a frame's start, before the pause's state is entered,
/// so that the pause's first frame would advance the clips by a frame that the world, standing
/// from it (`frame::Unpaused`), never runs. A pause asked as the game ends is left to its end.
fn stop_now(
    (next, leaving): (Res<NextState<Play>>, Res<NextState<AppState>>),
    mut time: ResMut<Time<Virtual>>,
) {
    let asked = matches!(
        *next,
        NextState::Pending(Play::Paused) | NextState::PendingIfDifferent(Play::Paused)
    );
    if asked && matches!(*leaving, NextState::Unchanged) {
        time.pause();
    }
}

fn pause(mut time: ResMut<Time<Virtual>>, channels: Channels) {
    time.pause();
    hold_all(&channels, true);
}

fn resume(halt: Res<Halt>, mut time: ResMut<Time<Virtual>>, channels: Channels) {
    if !halt.held {
        time.unpause();
    }
    hold_all(&channels, false);
}

/// The pause: its state, Esc, the time and the sound.
pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<Play>()
            .add_sub_state::<Exporting>()
            .init_resource::<Still>()
            .init_resource::<Busy>()
            .init_resource::<Halt>()
            .configure_sets(
                Update,
                Unpaused
                    .run_if(in_state(Play::Running))
                    .run_if(|halt: Res<Halt>| !halt.held),
            )
            .add_systems(
                Update,
                (
                    toggle.in_set(crate::frame::Menus),
                    halt.after(crate::frame::Menus),
                )
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(Last, stop_now.run_if(in_state(AppState::InGame)))
            .add_systems(OnEnter(Play::Paused), pause)
            .add_systems(
                OnExit(Play::Paused),
                (
                    resume,
                    |(mut still, mut busy): (ResMut<Still>, ResMut<Busy>)| {
                        still.0 = false;
                        busy.0 = false;
                    },
                ),
            )
            .add_systems(
                OnExit(AppState::InGame),
                |mut halt: ResMut<Halt>, mut time: ResMut<Time<Virtual>>| {
                    *halt = Halt::default();
                    time.unpause();
                },
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_stops_the_games_time_and_its_controls_and_again_goes_on() {
        #[derive(Resource, Default)]
        struct Steered(u32);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Steered>()
            .add_systems(
                Update,
                (|mut steered: ResMut<Steered>| steered.0 += 1).in_set(Unpaused),
            );
        let press = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::Escape);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::Escape);
            keys.clear();
            app.update();
        };
        app.update();
        let before = app.world().resource::<Steered>().0;
        assert!(before > 0);
        press(&mut app);
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        let paused = app.world().resource::<Steered>().0;
        app.update();
        assert_eq!(app.world().resource::<Steered>().0, paused);
        press(&mut app);
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Running);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        assert!(app.world().resource::<Steered>().0 > paused);
    }

    #[test]
    fn the_pauses_first_frame_advances_the_games_time_no_more_than_the_world() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(16),
            ));
        app.update();
        app.update();
        let elapsed = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
        // Esc asks for the pause in one frame; the next, the pause's first, stands its time.
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Escape);
        app.update();
        let asked = elapsed(&app);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::Escape);
        keys.clear();
        app.update();
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
        assert_eq!(elapsed(&app), asked);
    }

    #[test]
    fn a_pause_asked_as_the_game_ends_leaves_its_time_running() {
        #[derive(Resource, Default)]
        struct Leave(bool);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Leave>()
            .add_systems(
                Update,
                |leave: Res<Leave>,
                 mut play: ResMut<NextState<Play>>,
                 mut state: ResMut<NextState<AppState>>| {
                    if leave.0 {
                        play.set(Play::Paused);
                        state.set(AppState::Menu);
                    }
                },
            );
        app.update();
        app.world_mut().resource_mut::<Leave>().0 = true;
        app.update();
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    }

    #[test]
    fn the_scripts_game_active_stands_the_game_and_esc_menu_round_trips_over_it() {
        #[derive(Resource, Default)]
        struct Steered(u32);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Steered>()
            .add_systems(
                Update,
                (|mut steered: ResMut<Steered>| steered.0 += 1).in_set(Unpaused),
            );
        app.update();
        let ask = |app: &mut App, active: bool| {
            app.world_mut().resource_mut::<Halt>().asked = Some(active);
            app.update();
            app.update();
            *app.world().resource::<State<Play>>().get()
        };
        let press_esc = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::Escape);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::Escape);
            keys.clear();
            app.update();
        };
        // `GameActive 0` pauses virtual time and `Unpaused` systems without entering `Play::Paused`
        // (so audio is not paused and `Still` is not set).
        assert_eq!(ask(&mut app, false), Play::Running);
        assert!(app.world().resource::<Halt>().held());
        assert!(!app.world().resource::<Still>().0);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        let stopped = app.world().resource::<Steered>().0;
        app.update();
        assert_eq!(app.world().resource::<Steered>().0, stopped);
        // Pressing Esc during `GameActive 0` opens the Esc menu (`Play::Paused` with `Still(false)`).
        press_esc(&mut app);
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
        assert!(!app.world().resource::<Still>().0);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        // Closing the Esc menu restores `GameActive 0` (`Play::Running`, time still paused,
        // `Unpaused` still halted).
        press_esc(&mut app);
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Running);
        assert!(app.world().resource::<Halt>().held());
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        app.update();
        assert_eq!(app.world().resource::<Steered>().0, stopped);
        // `GameActive 1` lets the game run again.
        assert_eq!(ask(&mut app, true), Play::Running);
        assert!(!app.world().resource::<Halt>().held());
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        assert!(app.world().resource::<Steered>().0 > stopped);
        // A pause of the player's `GameActive 1` leaves alone.
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        assert_eq!(ask(&mut app, true), Play::Paused);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
    }
}
