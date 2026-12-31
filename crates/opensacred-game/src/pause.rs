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
//! and the choice of the hero in its export mode ([`Exporting`], #2554), over the paused game
//! (docs/decisions/interface.md, "Export screen pauses the game").

use std::time::Duration;

use bevy::ecs::message::signal_message_update_system;
use bevy::ecs::schedule::ScheduleCleanupPolicy;
use bevy::prelude::*;
use bevy::window::WindowFocused;
use bevy_kira_audio::prelude::{
    Audio, AudioChannel, AudioControl, AudioInstance, AudioTween, PlaybackState,
};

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

/// The choice of the hero in its export mode over the paused game (`choice`, #2554; `0x70E8A0`'s
/// mode 5 while a game runs; docs/decisions/interface.md, "Export screen pauses the game"): the
/// menu over the game's Export hides the menu and shows it while the game stays paused; its Back
/// resumes the game (`0x70D6E0`'s action 0, `0x7325C0`), and Esc brings the menu back over the
/// still-paused game (docs/re/underworld.md, "When the original writes one").
#[derive(SubStates, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[source(Play = Play::Paused)]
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

    /// A held script pause (`GameActive 0`) for modal-gating tests.
    #[cfg(test)]
    pub(crate) fn for_test_held() -> Self {
        Self {
            asked: None,
            held: true,
        }
    }
}

/// Pauses world time, [`Unpaused`] systems, and audio when an interactive window loses OS focus
/// (`WM_ACTIVATEAPP` flag `0x20000`, `0x812BF0`, `0x60E350`, `0x757060`; docs/re/window.md, "The
/// window procedure and the focus"). Automated runs leave `enabled` false so they keep running
/// unfocused.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusPause {
    enabled: bool,
    paused: bool,
}

impl FocusPause {
    /// Enables focus-loss pausing for an interactive player window.
    pub fn interactive() -> Self {
        Self {
            enabled: true,
            paused: false,
        }
    }

    /// Whether focus loss currently holds world simulation and audio paused.
    pub fn paused(&self) -> bool {
        self.paused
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

/// Identifies every entry in `PlaybackState::Stopping` and passes it to `finish` (which shortens
/// its fade-out and detaches it so `bevy_kira_audio`'s `AudioOutput::resume` cannot cancel the
/// stop and resurrect it).
fn drain_stopping<K: Copy>(
    entries: impl IntoIterator<Item = (K, PlaybackState)>,
    mut finish: impl FnMut(K),
) {
    let stopping: Vec<K> = entries
        .into_iter()
        .filter_map(|(id, state)| matches!(state, PlaybackState::Stopping { .. }).then_some(id))
        .collect();
    for id in stopping {
        finish(id);
    }
}

/// Finishes any sound already fading out (`PlaybackState::Stopping`) and removes its
/// `AudioInstance` asset before pausing or resuming audio channels: `bevy_kira_audio`'s
/// `AudioOutput::resume` also resumes `Stopping` instances, which would otherwise cancel a track's
/// 7 s fade-out and leave an orphaned looped track playing forever.
pub(crate) fn finish_stopping(instances: &mut Assets<AudioInstance>, fade: AudioTween) {
    #[expect(
        clippy::disallowed_methods,
        reason = "AudioOutput::resume checks Kira's live PlaybackState directly; steers nothing of \
                  the play"
    )]
    let entries: Vec<_> = instances
        .iter()
        .map(|(id, instance)| (id, instance.state()))
        .collect();
    drain_stopping(entries, |id| {
        if let Some(mut instance) = instances.get_mut(id) {
            instance.stop(fade);
        }
        instances.remove(id);
    });
}

/// Pauses every channel of the game's sound, or where not `pausing` goes on with each (#2823):
/// the music and its once-stream, the atmosphere, the three of the waters' loops, the rain's
/// loop, the speech and the effects'. Any sound already fading out (`Stopping`) is finished and
/// detached first ([`finish_stopping`]) so resuming never resurrects it.
fn hold_all(channels: &Channels, instances: Option<&mut Assets<AudioInstance>>, pausing: bool) {
    if let Some(instances) = instances {
        let fade = if pausing {
            AudioTween::linear(FADE)
        } else {
            AudioTween::default()
        };
        finish_stopping(instances, fade);
    }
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

/// Esc pauses the game, and again goes on, but from the key P's pause or a modal saves dialog.
pub(crate) fn toggle(
    keys: crate::controls::Keys,
    (play, busy): (Res<State<Play>>, Res<Busy>),
    saves_questions: Query<(), With<crate::saves_window::Question>>,
    mut next: ResMut<NextState<Play>>,
) {
    if keys.just_pressed(crate::controls::Action::Back) && !busy.0 && saves_questions.is_empty() {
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
fn halt(
    mut halt: ResMut<Halt>,
    play: Res<State<Play>>,
    focus: Res<FocusPause>,
    mut time: ResMut<Time<Virtual>>,
) {
    let Some(active) = halt.asked.take() else {
        return;
    };
    if !active {
        halt.held = true;
        time.pause();
    } else if halt.held {
        halt.held = false;
        if *play.get() == Play::Running && !focus.paused {
            time.unpause();
        }
    }
}

/// Pauses virtual time and all audio channels when an interactive window loses focus, and resumes
/// them on focus restore without overriding an active [`Play::Paused`] or [`Halt`] pause
/// (`WM_ACTIVATEAPP`, `0x812BF0`, `0x60E350`, `0x757060`; docs/re/window.md, "The window
/// procedure and the focus").
fn focus(
    mut events: MessageReader<WindowFocused>,
    mut state: ResMut<FocusPause>,
    play: Option<Res<State<Play>>>,
    halt: Res<Halt>,
    mut time: ResMut<Time<Virtual>>,
    channels: Channels,
    mut instances: Option<ResMut<Assets<AudioInstance>>>,
) {
    if !state.enabled {
        events.clear();
        return;
    }
    let Some(focused) = events.read().last().map(|event| event.focused) else {
        return;
    };
    if !focused && !state.paused {
        state.paused = true;
        time.pause();
        hold_all(&channels, instances.as_deref_mut(), true);
    } else if focused && state.paused {
        state.paused = false;
        let user_paused = play.is_some_and(|play| *play.get() == Play::Paused);
        if !user_paused {
            if !halt.held {
                time.unpause();
            }
            hold_all(&channels, instances.as_deref_mut(), false);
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

fn pause(
    mut time: ResMut<Time<Virtual>>,
    channels: Channels,
    mut instances: Option<ResMut<Assets<AudioInstance>>>,
) {
    time.pause();
    hold_all(&channels, instances.as_deref_mut(), true);
}

fn resume(
    halt: Res<Halt>,
    focus: Res<FocusPause>,
    mut time: ResMut<Time<Virtual>>,
    channels: Channels,
    mut instances: Option<ResMut<Assets<AudioInstance>>>,
) {
    if !halt.held && !focus.paused {
        time.unpause();
    }
    if !focus.paused {
        hold_all(&channels, instances.as_deref_mut(), false);
    }
}

/// The pause: its state, Esc, the time and the sound.
pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<WindowFocused>()
            .add_sub_state::<Play>()
            .add_sub_state::<Exporting>()
            .init_resource::<Still>()
            .init_resource::<Busy>()
            .init_resource::<Halt>()
            .init_resource::<FocusPause>()
            .configure_sets(
                Update,
                Unpaused
                    .run_if(in_state(Play::Running))
                    .run_if(|halt: Res<Halt>| !halt.held)
                    .run_if(|focus: Res<FocusPause>| !focus.paused()),
            )
            .configure_sets(
                PostUpdate,
                Unpaused
                    .run_if(in_state(Play::Running))
                    .run_if(|halt: Res<Halt>| !halt.held)
                    .run_if(|focus: Res<FocusPause>| !focus.paused()),
            )
            .add_systems(Update, focus.before(crate::frame::Menus).before(Unpaused))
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
                |mut halt: ResMut<Halt>,
                 mut still: ResMut<Still>,
                 mut busy: ResMut<Busy>,
                 focus: Res<FocusPause>,
                 mut time: ResMut<Time<Virtual>>| {
                    *halt = Halt::default();
                    still.0 = false;
                    busy.0 = false;
                    if !focus.paused {
                        time.unpause();
                    }
                },
            );
        // Bevy's `TimePlugin` ties `MessageRegistry` rotation to `FixedPostUpdate`, which stops
        // while `Time<Virtual>` is paused. OpenSacred has no `FixedUpdate` systems, so signal
        // message rotation once per non-held frame in `Last` instead of letting input and window
        // messages accumulate across pauses.
        let _ = app.remove_systems_in_set(
            FixedPostUpdate,
            signal_message_update_system,
            ScheduleCleanupPolicy::RemoveSystemsOnly,
        );
        app.add_systems(
            Last,
            signal_message_update_system.run_if(crate::fixed_step::on_step),
        );
    }

    fn finish(&self, app: &mut App) {
        let _ = app.remove_systems_in_set(
            FixedPostUpdate,
            signal_message_update_system,
            ScheduleCleanupPolicy::RemoveSystemsOnly,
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

    #[test]
    fn esc_does_not_unpause_while_saves_window_question_is_open() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>();
        app.update();
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        let question = app.world_mut().spawn(crate::saves_window::Question).id();
        app.update();

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);

        // Once the question is gone, Esc resumes play.
        app.world_mut().entity_mut(question).despawn();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::Escape);
        keys.clear();
        keys.press(KeyCode::Escape);
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Running);
    }

    #[test]
    fn focus_loss_pauses_interactive_window_and_preserves_user_and_script_pauses() {
        #[derive(Resource, Default)]
        struct Ticks(u32);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .insert_resource(FocusPause::interactive())
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Ticks>()
            .add_systems(
                Update,
                (|mut ticks: ResMut<Ticks>| ticks.0 += 1).in_set(Unpaused),
            );
        app.update();
        let before = app.world().resource::<Ticks>().0;
        assert!(before > 0);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());

        // Losing focus pauses virtual time and halts `Unpaused` systems.
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: false,
        });
        app.update();
        assert!(app.world().resource::<FocusPause>().paused());
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        let stopped = app.world().resource::<Ticks>().0;
        app.update();
        assert_eq!(app.world().resource::<Ticks>().0, stopped);

        // Regaining focus resumes simulation.
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: true,
        });
        app.update();
        assert!(!app.world().resource::<FocusPause>().paused());
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        assert!(app.world().resource::<Ticks>().0 > stopped);

        // User `Play::Paused` stays paused across focus loss and regain.
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: false,
        });
        app.update();
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: true,
        });
        app.update();
        assert!(!app.world().resource::<FocusPause>().paused());
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
    }

    #[test]
    fn automated_window_stays_unpaused_when_unfocused() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>();
        app.update();
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: false,
        });
        app.update();
        assert!(!app.world().resource::<FocusPause>().paused());
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    }

    #[test]
    fn exiting_in_game_clears_still_and_busy() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .init_resource::<ButtonInput<KeyCode>>();
        app.update();
        app.world_mut().resource_mut::<Still>().0 = true;
        app.world_mut().resource_mut::<Busy>().0 = true;
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert!(!app.world().resource::<Still>().0);
        assert!(!app.world().resource::<Busy>().0);
    }

    #[test]
    fn drain_stopping_prevents_channel_resume_from_resurrecting_fading_out_tracks() {
        use kira::backend::mock::{MockBackend, MockBackendSettings};
        use kira::sound::PlaybackState as KiraState;
        use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
        use kira::{AudioManager, AudioManagerSettings, Frame, Tween};
        use std::collections::HashMap;
        use std::sync::Arc;

        const SAMPLE_RATE: u32 = 44_100;
        let settings = AudioManagerSettings::<MockBackend> {
            backend_settings: MockBackendSettings {
                sample_rate: SAMPLE_RATE,
            },
            ..Default::default()
        };
        let mut manager = AudioManager::new(settings).unwrap();
        let looped_sound = || StaticSoundData {
            sample_rate: SAMPLE_RATE,
            frames: Arc::from(vec![Frame::from_mono(0.5); SAMPLE_RATE as usize / 10]),
            settings: StaticSoundSettings::new().loop_region(0.0..),
            slice: None,
        };
        let render = |manager: &mut AudioManager<MockBackend>, duration: Duration| {
            let buffers = usize::try_from(
                duration.as_millis().saturating_mul(u128::from(SAMPLE_RATE)) / (1_000 * 128) + 1,
            )
            .unwrap();
            let backend = manager.backend_mut();
            for _ in 0..buffers {
                backend.on_start_processing();
                backend.process();
            }
        };
        let to_bevy_state = |state: KiraState| match state {
            KiraState::Playing => PlaybackState::Playing { position: 0.0 },
            KiraState::Pausing => PlaybackState::Pausing { position: 0.0 },
            KiraState::Paused => PlaybackState::Paused { position: 0.0 },
            KiraState::WaitingToResume => PlaybackState::WaitingToResume { position: 0.0 },
            KiraState::Resuming => PlaybackState::Resuming { position: 0.0 },
            KiraState::Stopping => PlaybackState::Stopping { position: 0.0 },
            KiraState::Stopped => PlaybackState::Stopped,
        };

        // Start a battle track and a peace track; battle begins a 7 s fade-out (`Stopping`).
        let mut battle = manager.play(looped_sound()).unwrap();
        let peace = manager.play(looped_sound()).unwrap();
        let battle_late = manager.play(looped_sound()).unwrap();
        battle.stop(Tween {
            duration: Duration::from_secs(7),
            ..Default::default()
        });
        render(&mut manager, Duration::from_millis(20));
        assert_eq!(battle.state(), KiraState::Stopping);
        assert_eq!(peace.state(), KiraState::Playing);

        let mut tracked = HashMap::from([(1_u8, battle), (2_u8, peace), (3_u8, battle_late)]);

        // Pause: `drain_stopping` shortens `battle` to `FADE` and removes it from `tracked`, while
        // `peace` and `battle_late` stay tracked and pause.
        let mut detached = Vec::new();
        let pause_fade: Tween = AudioTween::linear(FADE).into();
        let entries: Vec<_> = tracked
            .iter()
            .map(|(&id, handle)| (id, to_bevy_state(handle.state())))
            .collect();
        drain_stopping(entries, |id| {
            let mut handle = tracked.remove(&id).unwrap();
            handle.stop(pause_fade);
            detached.push((id, handle));
        });
        assert_eq!(detached.len(), 1);
        assert_eq!(detached[0].0, 1);
        for handle in tracked.values_mut() {
            if handle.state() == KiraState::Playing {
                handle.pause(pause_fade);
            }
        }
        // Simulate a late `stop(7s)` arriving on `battle_late` (same-frame stop/pause race where
        // Kira processes `stop` after `pause` and leaves it `Stopping`).
        tracked.get_mut(&3).unwrap().stop(Tween {
            duration: Duration::from_secs(7),
            ..Default::default()
        });
        render(&mut manager, Duration::from_millis(250));
        assert_eq!(detached[0].1.state(), KiraState::Stopped);
        assert_eq!(tracked[&2].state(), KiraState::Paused);
        assert_eq!(tracked[&3].state(), KiraState::Stopping);

        // Resume: `drain_stopping` detaches `battle_late` before `AudioOutput::resume`'s loop runs
        // (which resumes `Paused | Pausing | Stopping`).
        let resume_stop_fade: Tween = AudioTween::default().into();
        let entries: Vec<_> = tracked
            .iter()
            .map(|(&id, handle)| (id, to_bevy_state(handle.state())))
            .collect();
        drain_stopping(entries, |id| {
            let mut handle = tracked.remove(&id).unwrap();
            handle.stop(resume_stop_fade);
            detached.push((id, handle));
        });
        let resume_fade: Tween = AudioTween::linear(FADE).into();
        for handle in tracked.values_mut() {
            if matches!(
                handle.state(),
                KiraState::Paused | KiraState::Pausing | KiraState::Stopping
            ) {
                handle.resume(resume_fade);
            }
        }
        render(&mut manager, Duration::from_millis(250));
        assert_eq!(detached[0].1.state(), KiraState::Stopped);
        assert_eq!(detached[1].1.state(), KiraState::Stopped);
        assert_eq!(tracked[&2].state(), KiraState::Playing);
    }

    #[test]
    fn pause_and_resume_run_with_audio_instances_resource() {
        use bevy::asset::AssetApp;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .insert_state(AppState::InGame)
        .add_plugins(PausePlugin)
        .insert_resource(FocusPause::interactive())
        .init_resource::<ButtonInput<KeyCode>>();
        app.update();

        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);

        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Running);
        app.update();
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Running);
    }

    #[test]
    fn messages_rotate_while_virtual_time_is_paused() {
        #[derive(Message)]
        struct Ping;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .add_message::<Ping>()
            .insert_resource(FocusPause::interactive())
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(16),
            ));
        app.update();

        // User pause (`Play::Paused`) stops `Time<Virtual>`, yet messages still rotate out.
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        app.world_mut().write_message(Ping);
        app.update();
        app.update();
        assert!(app.world().resource::<Messages<Ping>>().is_empty());

        // Script halt (`GameActive 0`) and focus loss likewise rotate messages while paused.
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Running);
        app.world_mut().resource_mut::<Halt>().asked = Some(false);
        app.update();
        assert!(app.world().resource::<Halt>().held());
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        app.world_mut().write_message(Ping);
        app.update();
        app.update();
        assert!(app.world().resource::<Messages<Ping>>().is_empty());

        app.world_mut().resource_mut::<Halt>().asked = Some(true);
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: false,
        });
        app.update();
        assert!(app.world().resource::<FocusPause>().paused());
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        app.world_mut().write_message(Ping);
        app.update();
        app.update();
        assert!(app.world().resource::<Messages<Ping>>().is_empty());
    }

    #[test]
    fn messages_stay_buffered_during_held_fixed_step_frames() {
        #[derive(Message)]
        struct Ping;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_plugins(PausePlugin)
            .add_message::<Ping>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(crate::fixed_step::Steps::default());
        app.update();

        // While `--fixed-step` holds frames (`on_step == false`), messages stay buffered.
        app.world_mut().write_message(Ping);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(app.world().resource::<Messages<Ping>>().len(), 1);

        // Once active steps resume (`on_step == true`), messages rotate out normally.
        app.insert_resource(crate::fixed_step::Steps::active_for_test());
        app.update();
        app.update();
        app.update();
        assert!(app.world().resource::<Messages<Ping>>().is_empty());
    }
}
