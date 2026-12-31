//! Remote control (docs/10 §8): with `--remote [PORT]`, Bevy's Remote Protocol, JSON-RPC 2.0 over
//! HTTP on the loopback alone (`127.0.0.1`, port 15702 by default), so that agent sessions and
//! scripts drive a running game. Off unless the command line asks, and never from the settings.
//!
//! Inside a Git checkout or worktree, `--remote` without a port listens on a port that the system
//! gives and records it in `%LOCALAPPDATA%\OpenSacred\remote\wt-<hash>.port` keyed by the
//! canonical worktree root for `tools/game/remote.py`, so that parallel worktrees never drive each
//! other's games (#1397, #5873); the record goes as the game ends.
//!
//! The game's own methods, beside Bevy's (`rpc.discover`, `world.query`, …):
//!
//! - `opensacred/exec {"line": …, "format": "text"}`: runs a command (`command`) and gives its
//!   output lines, or with `"format": "json"` its output as one JSON value where the command makes
//!   one (`command::Outcome::json`), else its lines as an array;
//! - `opensacred/exec-batch {"lines": […], "format": "text", "stop_on_error": false}`: runs a
//!   sequence of commands in one round-trip and returns each command's `ok`, `output` or `error`;
//! - `opensacred/state`: the overlay's values (`overlay::Snapshot`);
//! - `opensacred/input {…}`: the player's input as if from the system, one of `{"key": "F11"}`
//!   (or keys held together, `{"key": "Control+V"}`, held `hold` frames, 1 by default),
//!   `{"text": "zoom 2"}`, `{"move": [x, y]}`, `{"click": [x, y], "button": "left", "hold": 2}`
//!   or `{"wheel": 1}`, in the window's pixels: the keys and clicks go through the game's own code,
//!   the menus' and the console's too, and the system's cursor stays where it is;
//! - `opensacred/screenshot {"path": …}`: saves the next frame; the client waits for the file;
//! - `opensacred/logs {"after": n}`: the log's records numbered `n` and later;
//! - `opensacred/events {"after": n, "kinds": […], "limit": m}`: the number of the channel's last
//!   event, and its events numbered `n` and later of the kinds named, all by default, at most `m`
//!   (`events`); the plugin turns on [`events::Kind::REMOTE`].
//!
//! Bevy's `world.mutate_components` goes through the game's `mutate_components`, which answers an
//! error for an entity that is gone instead of ending the game (#456).

use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;

use anyhow::anyhow;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::remote::builtin_methods::{
    BRP_MUTATE_COMPONENTS_METHOD, BrpMutateComponentsParams, parse_some,
    process_remote_mutate_components_request,
};
use bevy::remote::http::{HostPort, RemoteHttpPlugin};
use bevy::remote::{BrpError, BrpResult, RemotePlugin, error_codes};
use bevy::render::RenderApp;
use bevy::window::PrimaryWindow;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::journal::Journal;
use crate::overlay::Probe;
use crate::sent_input::{self, Message, Pending};
use crate::{command, events, screenshot};

/// A failure of the game's, as the protocol gives it.
fn failure(message: impl Into<String>) -> BrpError {
    BrpError {
        code: error_codes::INTERNAL_ERROR,
        message: message.into(),
        data: None,
    }
}

/// The parameters of a method.
fn parameters<T: DeserializeOwned>(params: Option<Value>) -> Result<T, BrpError> {
    serde_json::from_value(params.unwrap_or(Value::Null)).map_err(|e| BrpError {
        code: error_codes::INVALID_PARAMS,
        message: e.to_string(),
        data: None,
    })
}

#[derive(Deserialize)]
struct Line {
    line: String,
    #[serde(default)]
    format: Format,
}

/// What `opensacred/exec` gives of a command's output.
#[derive(Deserialize, Default, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Format {
    /// Its lines.
    #[default]
    Text,
    /// Its JSON value, else its lines.
    Json,
}

/// `opensacred/exec`: a command, logged under `remote`.
fn exec(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let Line { line, format } = parameters(params)?;
    info!(target: "remote", "> {line}");
    let result = command::run(world, &line);
    command::record(world, &line, &result);
    match result {
        Ok(outcome) if outcome.wait.is_some() => Err(failure(
            "wait is for scripts: poll opensacred/state instead",
        )),
        Ok(outcome) => {
            for line in &outcome.lines {
                info!(target: "remote", "{line}");
            }
            let output = match (format, outcome.json) {
                (Format::Json, Some(value)) => value,
                _ => json!(outcome.lines),
            };
            Ok(json!({ "output": output }))
        }
        Err(e) => Err(failure(e)),
    }
}

#[derive(Deserialize)]
struct Batch {
    /// Commands to run sequentially in one RPC round-trip.
    lines: Vec<String>,
    /// Output format for every command in the batch (`text` or `json`).
    #[serde(default)]
    format: Format,
    /// Stop executing remaining commands after the first error when true.
    #[serde(default)]
    stop_on_error: bool,
}

/// `opensacred/exec-batch`: runs multiple commands sequentially in one HTTP round-trip.
fn exec_batch(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let Batch {
        lines,
        format,
        stop_on_error,
    } = parameters(params)?;
    let mut results = Vec::with_capacity(lines.len());
    for line in lines {
        info!(target: "remote", "> {line}");
        let result = command::run(world, &line);
        command::record(world, &line, &result);
        match result {
            Ok(outcome) if outcome.wait.is_some() => {
                results.push(json!({
                    "line": line,
                    "ok": false,
                    "error": "wait is for scripts: poll opensacred/state instead",
                }));
                if stop_on_error {
                    break;
                }
            }
            Ok(outcome) => {
                for out_line in &outcome.lines {
                    info!(target: "remote", "{out_line}");
                }
                let output = match (format, outcome.json) {
                    (Format::Json, Some(value)) => value,
                    _ => json!(outcome.lines),
                };
                results.push(json!({
                    "line": line,
                    "ok": true,
                    "output": output,
                }));
            }
            Err(error) => {
                results.push(json!({
                    "line": line,
                    "ok": false,
                    "error": error,
                }));
                if stop_on_error {
                    break;
                }
            }
        }
    }
    Ok(json!({ "results": results }))
}

/// `opensacred/state`.
fn state(In(_): In<Option<Value>>, world: &mut World) -> BrpResult {
    let snapshot = world
        .run_system_cached(|probe: Probe| probe.snapshot())
        .map_err(|e| failure(e.to_string()))?;
    serde_json::to_value(snapshot).map_err(|e| failure(e.to_string()))
}

#[derive(Deserialize)]
struct Path {
    path: std::path::PathBuf,
}

/// `opensacred/screenshot`.
fn save(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let Path { path } = parameters(params)?;
    screenshot::save(world, path.clone());
    Ok(json!({ "path": path }))
}

#[derive(Deserialize, Default)]
struct After {
    #[serde(default)]
    after: u64,
}

/// `opensacred/logs`.
fn logs(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let After { after } = if params.is_some() {
        parameters(params)?
    } else {
        After::default()
    };
    let records = world.resource::<Journal>().since(after);
    Ok(Value::Array(
        records
            .into_iter()
            .map(|record| {
                json!({
                    "sequence": record.sequence,
                    "seconds": record.seconds,
                    "level": record.level.to_string(),
                    "target": record.target,
                    "message": record.message,
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize, Default)]
struct EventsAsked {
    #[serde(default)]
    after: u64,
    #[serde(default)]
    kinds: Vec<events::Kind>,
    limit: Option<usize>,
}

/// `opensacred/events`.
fn events(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let EventsAsked {
        after,
        kinds,
        limit,
    } = if params.is_some() {
        parameters(params)?
    } else {
        EventsAsked::default()
    };
    let channel = world
        .get_resource::<events::Events>()
        .ok_or_else(|| failure("no channel of events"))?;
    let records: Vec<Value> = channel
        .since(after, &kinds)
        .take(limit.unwrap_or(usize::MAX))
        .map(events::Event::json)
        .collect();
    Ok(json!({ "last": channel.last(), "events": records }))
}

/// `world.mutate_components`, Bevy's own once its entity is found: `bevy_remote` 0.20 takes the
/// entity with `bevy_ecs::world::World::entity_mut`, which panics on one despawned (a sector
/// unloaded under the client), where its other methods answer `ENTITY_NOT_FOUND`, as this does.
/// Bevy's fix, bevyengine/bevy#26438, makes this redundant: the test
/// `bevys_own_mutate_components_still_panics_on_an_entity_that_is_gone` fails once a release
/// carries it.
fn mutate_components(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let BrpMutateComponentsParams { entity, .. } = parse_some(params.clone())?;
    if world.get_entity(entity).is_err() {
        return Err(BrpError::entity_not_found(entity));
    }
    process_remote_mutate_components_request(In(params), world)
}

/// The player's input of `opensacred/input`: one of these.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Input {
    /// A key, by its place: `F11`, `Escape`, `Enter`, `R`, `Backquote`, `ArrowUp`, …, or keys held
    /// together: `Control+V`, `Shift+R`.
    key: Option<String>,
    /// Text typed a character at a time, as the console takes it.
    text: Option<String>,
    /// The cursor moved to a pixel of the window.
    #[serde(rename = "move")]
    to: Option<[f32; 2]>,
    /// The cursor moved to a pixel of the window and a button pressed there, held `hold` frames.
    click: Option<[f32; 2]>,
    /// `left` (by default), `right` or `middle`.
    button: Option<String>,
    /// The frames a click's button is held, 2 by default, or a key's, 1 by default (Alt held over
    /// a screenshot, #1409).
    hold: Option<u32>,
    /// The wheel turned by lines, up positive.
    wheel: Option<f32>,
}

/// A key by its place on the keyboard, and what it means and types in an English layout.
fn key(name: &str) -> Option<(KeyCode, Key, Option<&'static str>)> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const LOWER: [&str; 26] = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
        "s", "t", "u", "v", "w", "x", "y", "z",
    ];
    const FUNCTIONS: [(KeyCode, Key); 12] = [
        (KeyCode::F1, Key::F1),
        (KeyCode::F2, Key::F2),
        (KeyCode::F3, Key::F3),
        (KeyCode::F4, Key::F4),
        (KeyCode::F5, Key::F5),
        (KeyCode::F6, Key::F6),
        (KeyCode::F7, Key::F7),
        (KeyCode::F8, Key::F8),
        (KeyCode::F9, Key::F9),
        (KeyCode::F10, Key::F10),
        (KeyCode::F11, Key::F11),
        (KeyCode::F12, Key::F12),
    ];
    let named = match name {
        "Escape" => Some((KeyCode::Escape, Key::Escape, None)),
        "Enter" => Some((KeyCode::Enter, Key::Enter, None)),
        "Tab" => Some((KeyCode::Tab, Key::Tab, None)),
        "Space" => Some((KeyCode::Space, Key::Space, Some(" "))),
        "Backspace" => Some((KeyCode::Backspace, Key::Backspace, None)),
        "Delete" => Some((KeyCode::Delete, Key::Delete, None)),
        "Home" => Some((KeyCode::Home, Key::Home, None)),
        "End" => Some((KeyCode::End, Key::End, None)),
        "PageUp" => Some((KeyCode::PageUp, Key::PageUp, None)),
        "PageDown" => Some((KeyCode::PageDown, Key::PageDown, None)),
        "ArrowUp" => Some((KeyCode::ArrowUp, Key::ArrowUp, None)),
        "ArrowDown" => Some((KeyCode::ArrowDown, Key::ArrowDown, None)),
        "ArrowLeft" => Some((KeyCode::ArrowLeft, Key::ArrowLeft, None)),
        "ArrowRight" => Some((KeyCode::ArrowRight, Key::ArrowRight, None)),
        "Backquote" => Some((KeyCode::Backquote, Key::Character("`".into()), Some("`"))),
        "Control" | "Ctrl" => Some((KeyCode::ControlLeft, Key::Control, None)),
        "Shift" => Some((KeyCode::ShiftLeft, Key::Shift, None)),
        "Alt" => Some((KeyCode::AltLeft, Key::Alt, None)),
        // The keypad's zoom (#1596).
        "NumpadAdd" => Some((KeyCode::NumpadAdd, Key::Character("+".into()), Some("+"))),
        "NumpadSubtract" => Some((
            KeyCode::NumpadSubtract,
            Key::Character("-".into()),
            Some("-"),
        )),
        "NumpadMultiply" => Some((
            KeyCode::NumpadMultiply,
            Key::Character("*".into()),
            Some("*"),
        )),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<usize>().ok())
        && let Some((code, key)) = n.checked_sub(1).and_then(|i| FUNCTIONS.get(i))
    {
        return Some((*code, key.clone(), None));
    }
    // The digits' row, by `Digit1` or `1` (the weapon sets' keys, #1348).
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit0,
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    const DIGIT_TEXTS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let letter = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .unwrap_or(name);
    let mut chars = letter.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => {
            let i = usize::from(u8::try_from(c.to_ascii_lowercase()).ok()? - b'a');
            Some((LETTERS[i], Key::Character(LOWER[i].into()), Some(LOWER[i])))
        }
        (Some(c), None) if c.is_ascii_digit() => {
            let i = usize::from(u8::try_from(c).ok()? - b'0');
            Some((
                DIGITS[i],
                Key::Character(DIGIT_TEXTS[i].into()),
                Some(DIGIT_TEXTS[i]),
            ))
        }
        _ => None,
    }
}

/// `opensacred/input`.
fn input(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let input: Input = parameters(params)?;
    let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows
        .iter(world)
        .next()
        .ok_or_else(|| failure("no window"))?;
    let mut sent = Vec::new();
    let keyboard = |code: KeyCode, logical: Key, text: Option<&str>, state: ButtonState| {
        Message::Key(KeyboardInput {
            key_code: code,
            logical_key: logical,
            state,
            text: (state == ButtonState::Pressed)
                .then_some(text)
                .flatten()
                .map(Into::into),
            repeat: false,
            window,
        })
    };
    if let Some(names) = &input.key {
        // `Control+V`: the keys pressed in order, and released together `hold` frames later.
        let mut chord = Vec::new();
        for name in names.split('+') {
            chord.push(key(name).ok_or_else(|| failure(format!("no key {name}")))?);
        }
        // A key held with Control or Alt types nothing.
        let typing = chord.len() == 1
            || chord[..chord.len() - 1]
                .iter()
                .all(|k| k.0 == KeyCode::ShiftLeft);
        for (code, logical, text) in &chord {
            let text = if typing { *text } else { None };
            sent.push((
                0,
                keyboard(*code, logical.clone(), text, ButtonState::Pressed),
            ));
        }
        let held = input.hold.unwrap_or(1).max(1);
        for (code, logical, text) in chord.into_iter().rev() {
            sent.push((held, keyboard(code, logical, text, ButtonState::Released)));
        }
    }
    if let Some(text) = &input.text {
        for c in text.chars() {
            let s = c.to_string();
            sent.push((
                0,
                keyboard(
                    KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
                    Key::Character(s.as_str().into()),
                    Some(&s),
                    ButtonState::Pressed,
                ),
            ));
        }
    }
    let moved = |[x, y]: [f32; 2]| {
        Message::Moved(CursorMoved {
            window,
            position: Vec2::new(x, y),
            delta: None,
        })
    };
    if let Some(to) = input.to {
        sent.push((0, moved(to)));
    }
    if let Some(at) = input.click {
        let button = match input.button.as_deref().unwrap_or("left") {
            "left" => MouseButton::Left,
            "right" => MouseButton::Right,
            "middle" => MouseButton::Middle,
            other => return Err(failure(format!("no button {other}"))),
        };
        sent.extend(sent_input::click(
            window,
            Vec2::from(at),
            button,
            input.hold.unwrap_or(2),
        ));
    }
    if let Some(lines) = input.wheel {
        sent.push((
            0,
            Message::Wheel(MouseWheel {
                unit: MouseScrollUnit::Line,
                x: 0.0,
                y: lines,
                window,
                phase: TouchPhase::Moved,
            }),
        ));
    }
    if sent.is_empty() {
        return Err(failure("no input: give key, text, move, click or wheel"));
    }
    let count = sent.len();
    world.resource_mut::<Pending>().0.extend(sent);
    Ok(json!({ "messages": count }))
}

/// The port of the remote control when `--remote` names none outside a Git checkout.
pub const PORT: u16 = 15702;

/// A worktree's record of its game's port (#1397, #5873), removed as the game ends unless a game
/// started later in the same worktree has taken its place.
#[derive(Resource)]
struct PortRecord {
    path: PathBuf,
    pid: u32,
}

impl Drop for PortRecord {
    fn drop(&mut self) {
        let ours = std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|record| record["pid"].as_u64() == Some(u64::from(self.pid)));
        if ours {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// FNV-1a of 64 bits, as `tools/game/remote.py` hashes a worktree root.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The name of a worktree's record for a game started in `worktree`: `wt-` followed by the hash of
/// the normalized worktree path, in lower case with backslashes and no trailing separator on
/// Windows, as `tools/game/remote.py` makes it.
fn record_key(worktree: &std::path::Path) -> String {
    let text = worktree.to_string_lossy();
    let normalized = if cfg!(windows) {
        let s = text.replace('/', "\\").to_lowercase();
        let trimmed = s.trim_end_matches('\\');
        if trimmed.ends_with(':') {
            format!("{trimmed}\\")
        } else {
            trimmed.to_owned()
        }
    } else {
        let trimmed = text.trim_end_matches('/');
        if trimmed.is_empty() && text.starts_with('/') {
            "/".to_owned()
        } else {
            trimmed.to_owned()
        }
    };
    format!("wt-{:016x}", fnv1a(normalized.as_bytes()))
}

/// A port of the loopback that the system gives, free when asked.
fn free_port() -> anyhow::Result<u16> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|e| anyhow!("a free port of 127.0.0.1: {e}"))
}

/// A port of `worktree`'s own for a game started there, recorded in a file of `records` with the
/// game's pid: the port and the file.
fn worktree_port(
    worktree: &std::path::Path,
    records: &std::path::Path,
) -> anyhow::Result<(u16, PathBuf)> {
    let port = free_port()?;
    std::fs::create_dir_all(records).map_err(|e| anyhow!("creating {}: {e}", records.display()))?;
    let path = records.join(format!("{}.port", record_key(worktree)));
    let record = json!({
        "port": port,
        "pid": std::process::id(),
        "dir": worktree.to_string_lossy(),
    });
    std::fs::write(&path, format!("{record}\n"))
        .map_err(|e| anyhow!("writing {}: {e}", path.display()))?;
    Ok((port, path))
}

/// Bevy's Remote Protocol on `port` of the loopback, with the game's methods.
pub struct RemoteControlPlugin {
    pub port: u16,
    /// The worktree's record of the port, which the game removes as it ends.
    record: Option<PathBuf>,
}

impl RemoteControlPlugin {
    /// The remote control on the port `--remote` names, else inside a Git checkout on a port of
    /// this worktree's own recorded for its clients, else on [`PORT`].
    pub fn new(port: Option<u16>) -> anyhow::Result<Self> {
        if let Some(port) = port {
            return Ok(Self::on(port));
        }
        #[cfg(not(feature = "packaged"))]
        let worktree = std::env::current_dir()
            .ok()
            .and_then(|dir| crate::worktree::worktree_root(&dir));
        #[cfg(feature = "packaged")]
        let worktree: Option<PathBuf> = None;
        match worktree {
            None => Ok(Self::on(PORT)),
            Some(worktree) => {
                let (port, path) = worktree_port(&worktree, &records_dir())?;
                Ok(Self {
                    port,
                    record: Some(path),
                })
            }
        }
    }

    /// The remote control on `port`, recorded nowhere.
    pub fn on(port: u16) -> Self {
        Self { port, record: None }
    }
}

/// Where worktree games record their ports.
fn records_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("OpenSacred")
        .join("remote")
}

impl Plugin for RemoteControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            RemotePlugin::default()
                .with_method_main("opensacred/exec", exec)
                .with_method_main("opensacred/exec-batch", exec_batch)
                .with_method_main("opensacred/state", state)
                .with_method_main("opensacred/input", input)
                .with_method_main("opensacred/screenshot", save)
                .with_method_main("opensacred/logs", logs)
                .with_method_main("opensacred/events", events)
                // Added after Bevy's methods, it takes the name's place among them.
                .with_method_main(BRP_MUTATE_COMPONENTS_METHOD, mutate_components),
            RemoteHttpPlugin::default().with_port(self.port),
        ));
        app.world_mut()
            .get_resource_or_init::<events::Events>()
            .turn(&events::Kind::REMOTE, true);
        // The plugin also serves the render sub-app, on 15703 unless told otherwise, which is the
        // original's driver's port (docs/03 §3.8, #528): on a port the system picks instead, as
        // nothing calls it.
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(HostPort(0));
        }
        match &self.record {
            Some(path) => {
                app.insert_resource(PortRecord {
                    path: path.clone(),
                    pid: std::process::id(),
                });
                info!(
                    "remote control on 127.0.0.1:{}, this worktree's port, recorded in {}",
                    self.port,
                    path.display()
                );
            }
            None => info!("remote control on 127.0.0.1:{}", self.port),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::time::{Duration, Instant};

    use bevy::window::WindowEvent;

    use super::*;
    use crate::game::AppState;

    /// The reason for the game's own [`mutate_components`]: Bevy's panics on an entity that is
    /// gone. This fails once the Bevy in use carries bevyengine/bevy#26438 and answers an error.
    #[test]
    fn bevys_own_mutate_components_still_panics_on_an_entity_that_is_gone() {
        let mut world = World::new();
        world.init_resource::<AppTypeRegistry>();
        world
            .resource::<AppTypeRegistry>()
            .write()
            .register::<Transform>();
        let gone = world.spawn(Transform::default()).id();
        world.despawn(gone);
        let params = json!({
            "entity": gone,
            "component": "bevy_transform::components::transform::Transform",
            "path": ".translation",
            "value": [1.0, 2.0, 3.0],
        });
        let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            process_remote_mutate_components_request(In(Some(params)), &mut world)
        }));
        let panic = match answer {
            Ok(answer) => panic!(
                "Bevy's world.mutate_components answers an entity that is gone itself \
                 ({answer:?}): remove the game's own `mutate_components`, its registration in \
                 `RemoteControlPlugin`, this test and docs/10 §8's paragraph on it (#4843)"
            ),
            Err(panic) => panic,
        };
        let message = panic.downcast_ref::<String>().map(String::as_str);
        assert!(
            message.is_some_and(|message| message.contains("despawned")),
            "not the panic of a despawned entity: {message:?}"
        );
    }

    #[test]
    fn keys_are_named_by_their_place() {
        assert_eq!(key("F11").map(|k| k.0), Some(KeyCode::F11));
        assert_eq!(
            key("R").map(|k| (k.0, k.2)),
            Some((KeyCode::KeyR, Some("r")))
        );
        assert_eq!(key("KeyQ").map(|k| k.0), Some(KeyCode::KeyQ));
        assert_eq!(key("Backquote").map(|k| k.0), Some(KeyCode::Backquote));
        assert_eq!(key("Control").map(|k| k.0), Some(KeyCode::ControlLeft));
        assert_eq!(key("F13"), None);
        assert_eq!(key("Ж"), None);
    }

    /// Posts a JSON-RPC request to the game and gives its answer.
    fn call(port: u16, method: &str, params: Value) -> Value {
        let body =
            json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
        let start = Instant::now();
        let mut stream = loop {
            match TcpStream::connect(("127.0.0.1", port)) {
                Ok(stream) => break stream,
                Err(e) if start.elapsed() < Duration::from_secs(20) => {
                    let _ = e;
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => panic!("connecting: {e}"),
            }
        };
        write!(
            stream,
            "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, mut rest) = answer.split_once("\r\n\r\n").unwrap();
        let mut body = String::new();
        if head.to_lowercase().contains("transfer-encoding: chunked") {
            // Chunks: a size in hexadecimal, then that many bytes, until a size of 0.
            while let Some((size, after)) = rest.split_once("\r\n") {
                let size = usize::from_str_radix(size.trim(), 16).unwrap();
                if size == 0 {
                    break;
                }
                body.push_str(&after[..size]);
                rest = &after[size + 2..];
            }
        } else {
            body.push_str(rest);
        }
        serde_json::from_str(body.trim()).unwrap_or_else(|e| panic!("{e}: {answer:?}"))
    }

    #[test]
    fn the_render_sub_app_keeps_off_the_originals_port() {
        let mut app = App::new();
        let mut render = SubApp::new();
        render.init_resource::<bevy::render::RenderScheduleOrder>();
        app.insert_sub_app(RenderApp, render);
        app.add_plugins(RemoteControlPlugin::on(15702));
        let render = app.sub_app(RenderApp).world();
        assert_eq!(render.resource::<HostPort>().0, 0);
        assert_eq!(app.world().resource::<HostPort>().0, 15702);
    }

    #[test]
    fn a_worktree_keys_its_record_as_its_client_does() {
        // tools/game/test_remote.py expects the same key.
        let key = record_key(std::path::Path::new(r"c:\users\dev\opensacred"));
        assert_eq!(key, "wt-6bacac6e8af29895");
        if cfg!(windows) {
            assert_eq!(
                record_key(std::path::Path::new("C:/Users/Dev/OpenSacred/")),
                key
            );
        }
    }

    #[test]
    fn a_worktree_gets_a_port_of_its_own_recorded_until_the_game_ends() {
        let records = std::env::temp_dir().join(format!(
            "opensacred-game-remote-records-{}",
            std::process::id()
        ));
        let directory = std::path::Path::new("worktree-of-the-test");
        let (port, path) = worktree_port(directory, &records).unwrap();
        assert_ne!(port, PORT);
        assert_eq!(
            path,
            records.join(format!("{}.port", record_key(directory)))
        );
        let record: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(record["port"], port);
        assert_eq!(record["pid"], std::process::id());
        assert_eq!(record["dir"], "worktree-of-the-test");
        // A record that a later game of the worktree took stays as that game wrote it.
        drop(PortRecord {
            path: path.clone(),
            pid: std::process::id() + 1,
        });
        assert!(path.exists());
        drop(PortRecord {
            path: path.clone(),
            pid: std::process::id(),
        });
        assert!(!path.exists());
        std::fs::remove_dir_all(&records).unwrap();
    }

    #[test]
    fn a_client_runs_commands_and_reads_the_state_over_http() {
        let port = 20_000 + u16::try_from(std::process::id() % 10_000).unwrap();
        let journal = Journal::new(None);
        journal.push(
            bevy::log::Level::INFO,
            "opensacred_game::sectors",
            "sector 50,39".into(),
        );
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            crate::overlay::OverlayPlugin,
            command::CommandPlugin,
            sent_input::SentInputPlugin,
        ))
        .insert_state(AppState::Menu)
        .insert_resource(journal)
        .add_plugins(bevy::input::InputPlugin)
        .add_message::<CursorMoved>()
        .add_message::<WindowEvent>()
        .add_plugins(RemoteControlPlugin::on(port));
        let (file, settings) = crate::settings::SettingsFile::read(Some(
            std::env::temp_dir().join(format!("opensacred-game-remote-{port}.toml")),
        ));
        app.insert_resource(file).insert_resource(settings);
        app.world_mut().resource_mut::<events::Events>().push(
            events::Kind::Fight,
            "death",
            1.5,
            json!({ "creature": "7v1" }),
        );
        app.world_mut().spawn((
            Camera3d::default(),
            Projection::Orthographic(OrthographicProjection::default_3d()),
        ));
        app.register_type::<Transform>();
        let here = app.world_mut().spawn(Transform::default()).id();
        // As a sector's object after the sector has unloaded (#456).
        let gone = app.world_mut().spawn(Transform::default()).id();
        app.world_mut().despawn(gone);
        let mutate = move |entity: Entity| {
            call(
                port,
                "world.mutate_components",
                json!({
                    "entity": entity,
                    "component": "bevy_transform::components::transform::Transform",
                    "path": ".translation",
                    "value": [1.0, 2.0, 3.0],
                }),
            )
        };
        let client = std::thread::spawn(move || {
            (
                (
                    call(port, "opensacred/exec", json!({ "line": "zoom 1.5" })),
                    call(
                        port,
                        "opensacred/exec",
                        json!({ "line": "zoom 1.25", "format": "json" }),
                    ),
                    call(
                        port,
                        "opensacred/exec",
                        json!({ "line": "creatures", "format": "json" }),
                    ),
                    call(
                        port,
                        "opensacred/exec",
                        json!({ "line": "zoom 1", "format": "xml" }),
                    ),
                    call(
                        port,
                        "opensacred/exec-batch",
                        json!({
                            "lines": ["zoom 1.5", "wait ready", "zoom 1.25"],
                            "format": "json",
                            "stop_on_error": false
                        }),
                    ),
                    call(
                        port,
                        "opensacred/exec-batch",
                        json!({
                            "lines": ["wait ready", "zoom 1.0"],
                            "format": "json",
                            "stop_on_error": true
                        }),
                    ),
                ),
                call(port, "opensacred/state", Value::Null),
                call(port, "opensacred/exec", json!({ "line": "wait ready" })),
                call(port, "opensacred/logs", json!({ "after": 0 })),
                (
                    call(port, "opensacred/events", json!({ "kinds": ["fight"] })),
                    call(port, "opensacred/events", json!({ "kinds": ["clip"] })),
                    call(port, "opensacred/events", json!({ "limit": 0 })),
                ),
                mutate(here),
                mutate(gone),
            )
        });
        let start = Instant::now();
        while !client.is_finished() {
            assert!(start.elapsed() < Duration::from_secs(30), "no answer");
            app.update();
            std::thread::sleep(Duration::from_millis(2));
        }
        let (
            (zoom, as_json, creatures, xml, batch_all, batch_stop),
            state,
            wait,
            logs,
            (fight, clip, last),
            moved,
            missed,
        ) = client.join().unwrap();
        assert_eq!(zoom["result"]["output"], json!(["zoom 1.50"]));
        // A command of no JSON of its own gives its lines as JSON too; one that makes JSON fails
        // as its text does outside a game; a format of neither kind is refused.
        assert_eq!(as_json["result"]["output"], json!(["zoom 1.25"]));
        assert!(creatures["error"]["message"].is_string(), "{creatures}");
        assert!(
            xml["error"]["message"].as_str().unwrap().contains("xml"),
            "{xml}"
        );
        let all_results = batch_all["result"]["results"].as_array().unwrap();
        assert_eq!(all_results.len(), 3, "{batch_all}");
        assert_eq!(all_results[0]["ok"], true);
        assert_eq!(all_results[0]["output"], json!(["zoom 1.50"]));
        assert_eq!(all_results[1]["ok"], false);
        assert_eq!(all_results[2]["ok"], true);
        assert_eq!(all_results[2]["output"], json!(["zoom 1.25"]));
        let stop_results = batch_stop["result"]["results"].as_array().unwrap();
        assert_eq!(stop_results.len(), 1, "{batch_stop}");
        assert_eq!(stop_results[0]["ok"], false);
        assert_eq!(state["result"]["state"], "menu");
        assert!(state["result"]["version"].is_string());
        assert!(
            wait["error"]["message"]
                .as_str()
                .unwrap()
                .starts_with("wait is for scripts")
        );
        let messages: Vec<&str> = logs["result"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|record| record["message"].as_str())
            .collect();
        assert!(messages.contains(&"sector 50,39"), "{messages:?}");
        assert_eq!(logs["result"][0]["level"], "INFO");
        assert_eq!(
            fight["result"],
            json!({
                "last": 1,
                "events": [{ "seq": 1, "time": 1.5, "kind": "fight", "name": "death", "creature": "7v1" }],
            }),
            "{fight}"
        );
        assert_eq!(clip["result"], json!({ "last": 1, "events": [] }), "{clip}");
        assert_eq!(last["result"], json!({ "last": 1, "events": [] }), "{last}");
        assert_eq!(moved["result"], Value::Null, "{moved}");
        assert_eq!(
            app.world().get::<Transform>(here).map(|t| t.translation),
            Some(Vec3::new(1.0, 2.0, 3.0))
        );
        assert_eq!(
            missed["error"]["code"],
            json!(error_codes::ENTITY_NOT_FOUND),
            "{missed}"
        );
    }
}
