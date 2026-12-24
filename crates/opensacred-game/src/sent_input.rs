//! The player's input sent as if from the system ([`Pending`]): the keys', the mouse buttons', the
//! cursor's and the wheel's messages, each in its frame, before Bevy reads the frame's input, which
//! remote control's `opensacred/input` and the command `ui press` send (docs/10 §8).

use std::collections::VecDeque;

use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::input::{ButtonState, InputSystems};
use bevy::prelude::*;
use bevy::window::WindowEvent;

/// A message of input waiting for its frame.
pub enum Message {
    Key(KeyboardInput),
    Button(MouseButtonInput),
    Moved(CursorMoved),
    Wheel(MouseWheel),
}

/// The input sent and the frames before each message, so that a key or a button is held at least
/// a frame, as the game's systems read a button held.
#[derive(Resource, Default)]
pub struct Pending(pub VecDeque<(u32, Message)>);

/// A click of `button` at `at`, in the window's pixels: the cursor moved there a frame before the
/// press, so that what lies under it is known, and the button let go `hold` frames after the press,
/// at least 1.
pub fn click(window: Entity, at: Vec2, button: MouseButton, hold: u32) -> [(u32, Message); 3] {
    let press = |state| {
        Message::Button(MouseButtonInput {
            button,
            state,
            window,
        })
    };
    [
        (
            0,
            Message::Moved(CursorMoved {
                window,
                position: at,
                delta: None,
            }),
        ),
        (1, press(ButtonState::Pressed)),
        (1 + hold.max(1), press(ButtonState::Released)),
    ]
}

/// Sends the input whose frame has come, before Bevy reads the frame's input: the mouse's as the
/// window's events too, which Bevy's picking reads alone, so that the interface's nodes see it
/// (`bevy_picking::input::mouse_pick_events`, #1121).
fn send(
    mut pending: ResMut<Pending>,
    mut keys: MessageWriter<KeyboardInput>,
    mut buttons: MessageWriter<MouseButtonInput>,
    mut moves: MessageWriter<CursorMoved>,
    mut wheels: MessageWriter<MouseWheel>,
    mut events: MessageWriter<WindowEvent>,
) {
    let mut later = VecDeque::new();
    for (frames, message) in pending.0.drain(..) {
        if frames > 0 {
            later.push_back((frames - 1, message));
            continue;
        }
        match message {
            Message::Key(key) => {
                keys.write(key);
            }
            Message::Button(button) => {
                events.write(WindowEvent::MouseButtonInput(button));
                buttons.write(button);
            }
            Message::Moved(moved) => {
                events.write(WindowEvent::CursorMoved(moved.clone()));
                moves.write(moved);
            }
            Message::Wheel(wheel) => {
                events.write(WindowEvent::MouseWheel(wheel));
                wheels.write(wheel);
            }
        }
    }
    pending.0 = later;
}

/// The queue of the input sent, and its sending.
pub struct SentInputPlugin;

impl Plugin for SentInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pending>()
            // A press sent into a held frame of the fixed step would be cleared before the
            // play read it.
            .add_systems(
                PreUpdate,
                send.before(InputSystems).run_if(crate::fixed_step::on_step),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouse_reaches_the_window_events_that_the_picking_reads() {
        let mut app = App::new();
        app.add_message::<KeyboardInput>()
            .add_message::<MouseButtonInput>()
            .add_message::<CursorMoved>()
            .add_message::<MouseWheel>()
            .add_message::<WindowEvent>()
            .init_resource::<Pending>()
            .add_systems(Update, send);
        let window = Entity::PLACEHOLDER;
        app.world_mut().resource_mut::<Pending>().0.extend([
            (
                0,
                Message::Moved(CursorMoved {
                    window,
                    position: Vec2::new(512.0, 287.0),
                    delta: None,
                }),
            ),
            (
                1,
                Message::Button(MouseButtonInput {
                    button: MouseButton::Left,
                    state: ButtonState::Pressed,
                    window,
                }),
            ),
        ]);
        let events = |app: &mut App| {
            app.update();
            let messages = app.world().resource::<Messages<WindowEvent>>();
            messages
                .iter_current_update_messages()
                .map(|event| match event {
                    WindowEvent::CursorMoved(moved) => format!("moved {}", moved.position),
                    WindowEvent::MouseButtonInput(button) => format!("{:?}", button.state),
                    _ => "other".to_owned(),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(events(&mut app), ["moved [512, 287]"]);
        assert_eq!(events(&mut app), ["Pressed"]);
    }
}
