//! The game's settings, `settings.toml` in the user's configuration directory (docs/06 §6,
//! docs/10 §3): the display, borderless full screen on the monitor or a window of a given size,
//! which F11 switches between; the graphics, the interface, the sound, the movies, the gameplay
//! and the multiplayer's data flow, their keys the original's of `Settings.cfg`, most of them set
//! by the options window (#2340); and which debug panels show.
//!
//! The file is read once, at the start. A key the game sets is written back at once, alone, into
//! the document as it was read, so that the user's comments, order and unknown keys stay; a file
//! that does not read is never written.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};
use bevy::prelude::*;
use bevy::window::{
    CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode, WindowPosition,
};
use serde::{Deserialize, Serialize};
use toml_edit::{DocumentMut, Item, TableLike};

/// The settings file's name in the configuration directory.
const FILE: &str = "settings.toml";
/// The game's directory in the user's configuration directory.
const DIRECTORY: &str = "OpenSacred";

/// How the game shows on the screen (docs/re/window.md; docs/decisions/interface.md, "Borderless
/// fullscreen and resizable physical-pixel window").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Borderless full screen on the monitor the window is on, at its resolution.
    #[default]
    Borderless,
    /// A window of the display's width and height.
    Windowed,
}

impl Mode {
    /// The other mode, which F11 switches to.
    pub fn toggled(self) -> Self {
        match self {
            Mode::Borderless => Mode::Windowed,
            Mode::Windowed => Mode::Borderless,
        }
    }
}

/// `[display]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    pub mode: Mode,
    /// The window's width in physical pixels, for [`Mode::Windowed`] only.
    pub width: u32,
    /// The window's height in physical pixels, for [`Mode::Windowed`] only.
    pub height: u32,
}

impl Default for Display {
    fn default() -> Self {
        Self {
            mode: Mode::Borderless,
            width: 1920,
            height: 1080,
        }
    }
}

impl Display {
    /// Bevy's window mode for these settings, full screen on `monitor`: the primary one when the
    /// window is created, which has no monitor of its own yet, and its own after.
    pub fn window_mode(&self, monitor: MonitorSelection) -> WindowMode {
        match self.mode {
            Mode::Borderless => WindowMode::BorderlessFullscreen(monitor),
            Mode::Windowed => WindowMode::Windowed,
        }
    }
}

/// `[debug]`: the panels that the function keys show.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Panels {
    /// The debug overlay at the upper left (F7).
    pub overlay: bool,
    /// The log's last records at the lower left (F12).
    pub log: bool,
}

/// `[interface]`: what the interface over the world shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Interface {
    /// The foe's panel at the bottom while the cursor is over one, the original's
    /// `SHOW_ENEMYINFO` of `Settings.cfg`, on as the installation's (#1459).
    pub enemy_info: bool,
    /// The share of the most health, in percent, below which the hero's falling health raises
    /// the red alarm about its portrait, the original's `WARNING_LEVEL` of `Settings.cfg`, 25 as
    /// the installation's (`0x81D2E0`, #1463).
    pub warning_level: u8,
    /// The overview map's transparency, 0 to 254: its sectors drawn at the alpha 255 less it, the
    /// original's `MINIMAP_ALPHA`, 127 as the installation's and its default (`0x81B8A0`; the
    /// options window, #2340).
    pub map_alpha: u8,
    /// Whether the overview map's unexplored ground is opaque, the original's `EXPLOREMAP`, on as
    /// the installation's and its default (`0x81B540`; the options window).
    pub explore_map: bool,
    /// Whether the cursor follows the foe as the view scrolls by the hero walking to it, the
    /// original's `AUTOTRACKENEMY`, on as `loadSettings` writes it when missing (`0x813CB0`,
    /// `0x81A330`; the options window).
    pub follow_foe: bool,
    /// Active sort mode for the hero's backpack sort button (docs/decisions/interface.md, "Town
    /// stash sort button and right-click sort modes").
    pub backpack_sort: opensacred_rules::inventory::SortMode,
    /// Active sort mode for the town stash sort button (docs/decisions/interface.md, "Town stash
    /// sort button and right-click sort modes").
    pub stash_sort: opensacred_rules::inventory::SortMode,
}

impl Default for Interface {
    fn default() -> Self {
        Self {
            enemy_info: true,
            warning_level: 25,
            map_alpha: 127,
            explore_map: true,
            follow_foe: true,
            backpack_sort: opensacred_rules::inventory::SortMode::Category,
            stash_sort: opensacred_rules::inventory::SortMode::Category,
        }
    }
}

/// `[graphics]`: the options window's graphic settings (#2340).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    /// The detail, 0 low, 1 medium and 2 high, the original's `DETAILLEVEL`, 2 as the
    /// installation's.
    pub detail: u8,
    /// The original's `FSAA_FILTER`, off as the installation's and `0x81C870`'s default: its
    /// client's ground tiles' texture inset against the anti-aliasing's seams, which the game's
    /// ground does not show, so kept for the window alone (`0x81C870`;
    /// docs/decisions/interface.md, "Options' FSAA filter and data flow change nothing").
    pub fsaa_filter: bool,
    /// Whether the screen quakes and jolts (the weather's kinds 7 and 12, docs/re/weather.md),
    /// the earthquake's sound with them, the original's `SCREEN_QUAKE` of `Settings.cfg`, on as
    /// the installation's; no control of the options window writes it (`0x81DDE0`, #1096).
    pub screen_quake: bool,
    /// Preferred GPU adapter name (case-insensitive substring), empty for automatic selection
    /// (`gpu`). Overridden by `--gpu` and `WGPU_ADAPTER_NAME`.
    pub gpu: String,
}

impl Default for Graphics {
    fn default() -> Self {
        Self {
            detail: 2,
            fsaa_filter: false,
            screen_quake: true,
            gpu: String::new(),
        }
    }
}

/// `[sound]`: the options window's sound (#2340).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    /// Whether the game plays its sound, the original's `SOUND`, on as the installation's.
    pub on: bool,
    /// The sound's quality, 0 the low effects, 1 all the effects and 2 the 3D sound, the
    /// original's `SOUNDQUALITY`, 1 as the installation's.
    pub quality: u8,
    /// The effects', the speech's and the music's volumes, 0 to 125, the original's `SFXVOLUME`,
    /// `VOICEVOLUME` and `MUSICVOLUME`, 64 as the installation's and their defaults.
    pub effects: u8,
    pub speech: u8,
    pub music: u8,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            on: true,
            quality: 1,
            effects: 64,
            speech: 64,
            music: 64,
        }
    }
}

/// What the bar's Collect takes up (`PICKUPAUTO`, the filter `0x4EC330`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Collect {
    /// Every item (0).
    #[default]
    All,
    /// Gold, the runes, some potions and the items above a bar of quality by the hero's level (1).
    Valuables,
    /// Gold alone (2).
    Gold,
}

/// `[network]`: the multiplayer's data flow, kept for the window alone until the multiplayer
/// (M9).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Network {
    /// The original's `NETWORK_SPEEDSETTINGS`: 2 for DSL, cable or a LAN, as the installation's,
    /// and 1 for a modem (docs/decisions/interface.md, "Options' FSAA filter and data flow change
    /// nothing").
    pub speed: NetworkSpeed,
}

/// The data flow's two choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkSpeed {
    #[default]
    Fast,
    Slow,
}

/// `[movies]`: whether the movies play, and the campaigns' extros seen (`movies`, #1946).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Movies {
    /// Whether the start's logos and the scripts' movies play, the original's `SHOWMOVIE` of
    /// `Settings.cfg`, on as its default (`0x81C6C0`); the Extras play theirs whatever it says.
    pub show: bool,
    /// Whether the Ancaria campaign's and the Underworld's extros have played, the original's
    /// `SHOWEXTRO` and `SHOWEXTRO_UW` (`0x81A840`, `0x81AA90`): the Extras offer each once it has.
    pub extro: bool,
    pub extro_underworld: bool,
}

impl Default for Movies {
    fn default() -> Self {
        Self {
            show: true,
            extro: false,
            extro_underworld: false,
        }
    }
}

/// `[gameplay]`: how the game plays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gameplay {
    /// Whether the scripts' `AutoSave`s save the game (`saves`), the original's `AUTOSAVE` of
    /// `Settings.cfg`, off from the first test as it writes it where the file lacks it
    /// (`0x81B6F0`; docs/decisions/interface.md, "Autosave off from the first test").
    pub autosave: bool,
    /// Whether the creatures bleed as they die (`blood_fountains`, #1964; their bodies' puddles,
    /// `bodies`, #2516; a burst's body parts, `body_parts`, #1935) and a blow's bleed leaves its
    /// splashes on the ground (`blow_sights`, #2773), the original's `VIOLENCE` of
    /// `Settings.cfg`, off as the GOG installation's file holds it and as it reads where the file
    /// lacks it (`0x819FD0`; docs/decisions/interface.md, "Options' violence toggle always shown").
    pub violence: bool,
    /// Whether the hero takes items up, mounts and dismounts by its clips, the original's
    /// `PICKUPANIM` (the atmospheric animation), on as the installation's (`0x81A690`; the
    /// options window, #2340).
    pub pickup_animation: bool,
    /// What the bar's Collect takes up, the original's `PICKUPAUTO`, everything as the
    /// installation's (`0x81A4E0`; the options window).
    pub collect: Collect,
}

impl Default for Gameplay {
    fn default() -> Self {
        Self {
            autosave: false,
            violence: false,
            pickup_animation: true,
            collect: Collect::All,
        }
    }
}

/// Whether the options' sound quality is its lowest, 0, at which the original's sound manager
/// plays none of its silenced kinds (`+0x82`, `0x6780C0`; docs/re/sound.md, "The quality
/// (`SOUNDQUALITY`)", #3333): the creatures' voices with the hero's fight comments, critical hit
/// cry (`0x6852B0`), hero death (`MUSIC_DEATH`, `ENEMYKILLME`, fight-music end and peace-stream
/// turn at `0x6852E2`), the idle noises, the footsteps, the objects' opening and closing, the
/// fires' and the water's loops, the quake's rumble, the hero's breath and its comment on the
/// foes' flight, and `REJECTNQ`.
pub fn low_sound(settings: Option<&Settings>) -> bool {
    settings.is_some_and(|settings| settings.sound.quality == 0)
}

/// The detail of `settings` in force, 0 to 2, the high's 2 without them (`DETAILLEVEL`, the byte
/// `0x182EE78` that its readers take as they draw).
pub fn detail(settings: Option<&Settings>) -> u8 {
    settings.map_or(2, |settings| settings.graphics.detail.min(2))
}

/// The settings in force: the file's, with the command line's for this run.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub display: Display,
    pub graphics: Graphics,
    pub interface: Interface,
    pub sound: Sound,
    pub movies: Movies,
    pub gameplay: Gameplay,
    pub network: Network,
    pub debug: Panels,
}

/// The game's directory in the user's configuration directory: `%APPDATA%\OpenSacred` on Windows,
/// `$XDG_CONFIG_HOME/OpenSacred` (`~/.config/OpenSacred`) elsewhere.
pub fn config_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        env_dir("APPDATA")
    } else {
        env_dir("XDG_CONFIG_HOME").or_else(|| env_dir("HOME").map(|home| home.join(".config")))
    };
    base.map(|base| base.join(DIRECTORY))
}

/// The game's directory in the user's state directory, for what it leaves behind such as its
/// logs: `%LOCALAPPDATA%\OpenSacred` on Windows, `$XDG_STATE_HOME/OpenSacred`
/// (`~/.local/state/OpenSacred`) elsewhere.
pub fn state_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        env_dir("LOCALAPPDATA")
    } else {
        env_dir("XDG_STATE_HOME")
            .or_else(|| env_dir("HOME").map(|home| home.join(".local").join("state")))
    };
    base.map(|base| base.join(DIRECTORY))
}

/// The absolute directory in the environment variable `name`.
fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

/// The settings file as read: the document that the settings' keys are written back into.
#[derive(Resource)]
pub struct SettingsFile {
    /// `None` when there is no configuration directory: nothing is written.
    path: Option<PathBuf>,
    document: DocumentMut,
    /// Whether the file read (or did not exist), so that writing it loses nothing.
    writable: bool,
    /// What was wrong with the file, logged once the log is up.
    warnings: Vec<String>,
}

impl SettingsFile {
    /// Reads `path`, or `settings.toml` in the configuration directory. The settings take their
    /// defaults where the file says nothing, and wholly when it does not read.
    pub fn read(path: Option<PathBuf>) -> (Self, Settings) {
        let mut file = Self {
            path: path.or_else(|| config_dir().map(|dir| dir.join(FILE))),
            document: DocumentMut::new(),
            writable: false,
            warnings: Vec::new(),
        };
        let Some(path) = file.path.clone() else {
            file.warnings
                .push("no configuration directory: the settings are not kept".into());
            return (file, Settings::default());
        };
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                file.writable = true;
                return (file, Settings::default());
            }
            Err(e) => {
                file.warnings.push(format!(
                    "reading {}: {e}; the defaults, and the file is left alone",
                    path.display()
                ));
                return (file, Settings::default());
            }
        };
        let read = text
            .parse::<DocumentMut>()
            .map_err(anyhow::Error::from)
            .and_then(|document| {
                let settings = toml_edit::de::from_document::<Settings>(document.clone())?;
                Ok((document, settings))
            });
        match read {
            Ok((document, settings)) => {
                file.warnings.extend(
                    unknown_keys(&document)
                        .into_iter()
                        .map(|key| format!("{}: unknown key {key}", path.display())),
                );
                file.document = document;
                file.writable = true;
                (file, settings)
            }
            Err(e) => {
                file.warnings.push(format!(
                    "{}: {e}; the defaults, and the file is left alone",
                    path.display()
                ));
                (file, Settings::default())
            }
        }
    }

    /// The file, if there is a directory for it.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// Writes the keys `keys` (`section.key`) of `settings` into the file, leaving everything else
    /// in it as it is.
    pub fn save(&mut self, settings: &Settings, keys: &[&str]) -> Result<()> {
        let Some(path) = &self.path else {
            bail!("no configuration directory");
        };
        if !self.writable {
            bail!("{} did not read, so it is not written", path.display());
        }
        let values = toml_edit::ser::to_document(settings)?;
        for key in keys {
            let (section, name) = key
                .split_once('.')
                .ok_or_else(|| anyhow!("{key}: not section.key"))?;
            let value = values
                .get(section)
                .and_then(|table| table.get(name))
                .and_then(Item::as_value)
                .ok_or_else(|| anyhow!("no setting {key}"))?
                .clone();
            let table = self
                .document
                .entry(section)
                .or_insert(toml_edit::table())
                .as_table_like_mut()
                .ok_or_else(|| anyhow!("{}: {section} is not a table", path.display()))?;
            match table.get_mut(name).and_then(Item::as_value_mut) {
                // The old value's comments stay with the new one.
                Some(old) => {
                    let decor = old.decor().clone();
                    *old = value;
                    *old.decor_mut() = decor;
                }
                None => {
                    table.insert(name, Item::Value(value));
                }
            }
        }
        // Written to a unique sibling, synced to disk, and renamed, so a crash leaves the old
        // file or the new one whole.
        crate::files::write_atomic(path, self.document.to_string().as_bytes())
            .map_err(|e| anyhow!("writing {}: {e}", path.display()))
    }
}

/// The keys of `document` that the settings do not have, as `section.key`.
fn unknown_keys(document: &DocumentMut) -> Vec<String> {
    fn walk(table: &dyn TableLike, known: &dyn TableLike, prefix: &str, out: &mut Vec<String>) {
        for (key, item) in table.iter() {
            let path = if prefix.is_empty() {
                key.to_owned()
            } else {
                format!("{prefix}.{key}")
            };
            match known.get(key) {
                None => out.push(path),
                Some(known) => {
                    if let (Some(table), Some(known)) =
                        (item.as_table_like(), known.as_table_like())
                    {
                        walk(table, known, &path, out);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(known) = toml_edit::ser::to_document(&Settings::default()) {
        walk(document.as_table(), known.as_table(), "", &mut out);
    }
    out
}

/// Logs what was wrong with the settings file.
fn report(file: Res<SettingsFile>) {
    for warning in &file.warnings {
        warn!("settings: {warning}");
    }
}

/// F11: borderless full screen or the window, kept in the file.
fn toggle(
    keys: crate::controls::Keys,
    mut settings: ResMut<Settings>,
    mut file: ResMut<SettingsFile>,
) {
    if !keys.just_pressed(crate::controls::Action::Window) {
        return;
    }
    settings.display.mode = settings.display.mode.toggled();
    if let Err(e) = file.save(&settings, &["display.mode"]) {
        warn!("settings: {e:#}");
    }
}

/// Puts the display's settings on the window when they change: the mode, and for a window its
/// size, centred on its monitor (docs/decisions/interface.md, "Borderless fullscreen and resizable
/// physical-pixel window").
fn display(
    settings: Res<Settings>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut last: Local<Option<Display>>,
) {
    if last.as_ref() == Some(&settings.display) {
        return;
    }
    *last = Some(settings.display.clone());
    let display = &settings.display;
    let size = (display.width, display.height);
    let sized = (
        window.resolution.physical_width(),
        window.resolution.physical_height(),
    ) == size;
    let borderless = matches!(window.mode, WindowMode::BorderlessFullscreen(_));
    match display.mode {
        Mode::Borderless if borderless => return,
        Mode::Windowed if window.mode == WindowMode::Windowed && sized => return,
        _ => {}
    }
    window.mode = display.window_mode(MonitorSelection::Current);
    match display.mode {
        Mode::Borderless => info!("display: borderless full screen"),
        Mode::Windowed => {
            window.resolution.set_physical_resolution(size.0, size.1);
            window.position = WindowPosition::Centered(MonitorSelection::Current);
            info!("display: a window of {} x {}", size.0, size.1);
        }
    }
}

/// Confines the pointer to the primary window while visible, focused, with a visible OS cursor,
/// and in borderless fullscreen, releasing it in windowed mode, when unfocused, or when the OS
/// cursor is hidden (`ClipCursor`, docs/re/window.md, "The window procedure and the focus"): on
/// Windows, `winit` replaces full-window confinement with a 1 × 1 center lock whenever both
/// `CursorGrabMode::Confined` and `CursorOptions::visible == false` hold together.
fn confine_cursor(mut windows: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>) {
    for (window, mut cursor) in &mut windows {
        let wanted = if window.visible
            && window.focused
            && cursor.visible
            && matches!(window.mode, WindowMode::BorderlessFullscreen(_))
        {
            CursorGrabMode::Confined
        } else {
            CursorGrabMode::None
        };
        if cursor.grab_mode != wanted {
            cursor.grab_mode = wanted;
        }
    }
}

/// Hands the options' detail to the particle systems as it changes: the systems started from
/// then on emit at its factor (`opensacred_rules::particles::set_detail`, #2352).
fn particles(settings: Res<Settings>) {
    if settings.is_changed() {
        opensacred_rules::particles::set_detail(detail(Some(&settings)));
    }
}

/// F11, the display's settings on the window and the detail of the particle systems; `Settings`
/// and `SettingsFile` come from `main`.
pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, report).add_systems(
            Update,
            ((toggle, display, confine_cursor).chain(), particles),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory for one test's file.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-game-settings-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn only_the_lowest_sound_quality_is_low() {
        let mut settings = Settings::default();
        assert!(!low_sound(None));
        assert!(!low_sound(Some(&settings)));
        settings.sound.quality = 0;
        assert!(low_sound(Some(&settings)));
        settings.sound.quality = 2;
        assert!(!low_sound(Some(&settings)));
    }

    #[test]
    fn no_file_gives_the_defaults_and_is_written_on_the_first_change() {
        let dir = scratch("none");
        let path = dir.join("nested").join(FILE);
        let (mut file, mut settings) = SettingsFile::read(Some(path.clone()));
        assert_eq!(settings, Settings::default());
        assert_eq!(settings.display.mode, Mode::Borderless);
        assert!(!settings.graphics.fsaa_filter);
        assert!(file.warnings.is_empty());
        assert!(!path.exists());
        settings.display.mode = Mode::Windowed;
        file.save(&settings, &["display.mode"]).unwrap();
        // Only the key that changed.
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[display]\nmode = \"windowed\"\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_settings_read_back_as_written() {
        let dir = scratch("round");
        let path = dir.join(FILE);
        let (mut file, _) = SettingsFile::read(Some(path.clone()));
        let settings = Settings {
            display: Display {
                mode: Mode::Windowed,
                width: 1280,
                height: 720,
            },
            graphics: Graphics {
                detail: 0,
                fsaa_filter: true,
                screen_quake: false,
                gpu: "RTX 4090".into(),
            },
            interface: Interface {
                enemy_info: false,
                warning_level: 40,
                map_alpha: 254,
                explore_map: false,
                follow_foe: false,
                backpack_sort: opensacred_rules::inventory::SortMode::Rarity,
                stash_sort: opensacred_rules::inventory::SortMode::Value,
            },
            sound: Sound {
                on: false,
                quality: 2,
                effects: 0,
                speech: 125,
                music: 7,
            },
            movies: Movies {
                show: false,
                extro: true,
                extro_underworld: true,
            },
            gameplay: Gameplay {
                autosave: true,
                violence: true,
                pickup_animation: false,
                collect: Collect::Gold,
            },
            network: Network {
                speed: NetworkSpeed::Slow,
            },
            debug: Panels {
                overlay: true,
                log: true,
            },
        };
        file.save(
            &settings,
            &[
                "display.mode",
                "display.width",
                "display.height",
                "graphics.detail",
                "graphics.fsaa_filter",
                "graphics.screen_quake",
                "graphics.gpu",
                "interface.enemy_info",
                "interface.warning_level",
                "interface.map_alpha",
                "interface.explore_map",
                "interface.follow_foe",
                "interface.backpack_sort",
                "interface.stash_sort",
                "sound.on",
                "sound.quality",
                "sound.effects",
                "sound.speech",
                "sound.music",
                "movies.show",
                "movies.extro",
                "movies.extro_underworld",
                "gameplay.autosave",
                "gameplay.violence",
                "gameplay.pickup_animation",
                "gameplay.collect",
                "network.speed",
                "debug.overlay",
                "debug.log",
            ],
        )
        .unwrap();
        let (file, read) = SettingsFile::read(Some(path));
        assert_eq!(read, settings);
        assert!(file.warnings.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_that_does_not_read_is_never_written() {
        let dir = scratch("broken");
        let path = dir.join(FILE);
        for text in ["[display\nmode = 1", "[display]\nmode = \"sideways\"\n"] {
            fs::write(&path, text).unwrap();
            let (mut file, mut settings) = SettingsFile::read(Some(path.clone()));
            assert_eq!(settings, Settings::default());
            assert_eq!(file.warnings.len(), 1, "{:?}", file.warnings);
            settings.display.mode = Mode::Windowed;
            assert!(file.save(&settings, &["display.mode"]).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn writing_a_key_keeps_the_comments_and_the_unknown_keys() {
        let dir = scratch("keep");
        let path = dir.join(FILE);
        let text = "# My settings\n\n[display]\n# How it shows\nmode = \"borderless\" # F11\nheight = 900\nbrightness = 2\n\n[other]\nanswer = 42\n";
        fs::write(&path, text).unwrap();
        let (mut file, mut settings) = SettingsFile::read(Some(path.clone()));
        assert_eq!(settings.display.height, 900);
        assert_eq!(settings.display.width, 1920);
        assert_eq!(file.warnings.len(), 2);
        assert!(file.warnings[0].ends_with("unknown key display.brightness"));
        assert!(file.warnings[1].ends_with("unknown key other"));
        settings.display.mode = settings.display.mode.toggled();
        file.save(&settings, &["display.mode"]).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            text.replace("\"borderless\"", "\"windowed\"")
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn f11_switches_the_window_and_the_file_keeps_its_mode() {
        let dir = scratch("f11");
        let path = dir.join(FILE);
        let (file, settings) = SettingsFile::read(Some(path.clone()));
        let mut app = App::new();
        app.add_plugins(SettingsPlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(file);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    mode: settings.display.window_mode(MonitorSelection::Primary),
                    resolution: bevy::window::WindowResolution::new(3840, 2160)
                        .with_scale_factor_override(1.0),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.insert_resource(settings);
        app.update();
        let press = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::F11);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::F11);
            keys.clear();
            app.update();
        };
        let mode = |app: &App| app.world().get::<Window>(window).unwrap().mode;
        assert!(matches!(mode(&app), WindowMode::BorderlessFullscreen(_)));
        press(&mut app);
        assert_eq!(mode(&app), WindowMode::Windowed);
        let resolution = &app.world().get::<Window>(window).unwrap().resolution;
        assert_eq!(
            (resolution.physical_width(), resolution.physical_height()),
            (1920, 1080)
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[display]\nmode = \"windowed\"\n"
        );
        press(&mut app);
        assert!(matches!(mode(&app), WindowMode::BorderlessFullscreen(_)));
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[display]\nmode = \"borderless\"\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_mode_is_bevys_window_mode() {
        let mut display = Display::default();
        assert_eq!(
            display.window_mode(MonitorSelection::Primary),
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        );
        display.mode = display.mode.toggled();
        assert_eq!(
            display.window_mode(MonitorSelection::Primary),
            WindowMode::Windowed
        );
    }

    #[test]
    fn unrelated_settings_change_keeps_manually_resized_window() {
        let settings = Settings {
            display: Display {
                mode: Mode::Windowed,
                width: 1920,
                height: 1080,
            },
            ..Settings::default()
        };
        let mut app = App::new();
        app.insert_resource(settings).add_systems(Update, display);
        let mut initial = Window {
            mode: WindowMode::Windowed,
            position: WindowPosition::At(IVec2::new(50, 60)),
            ..Window::default()
        };
        initial.resolution.set_physical_resolution(1920, 1080);
        let entity = app.world_mut().spawn((PrimaryWindow, initial)).id();
        app.update();

        // Player manually resizes and moves the window.
        {
            let mut win = app.world_mut().get_mut::<Window>(entity).unwrap();
            win.resolution.set_physical_resolution(1280, 720);
            win.position = WindowPosition::At(IVec2::new(80, 90));
        }

        // Toggling an unrelated setting leaves the manually resized window untouched.
        app.world_mut().resource_mut::<Settings>().debug.overlay = true;
        app.update();
        let win = app.world().get::<Window>(entity).unwrap();
        assert_eq!(
            (
                win.resolution.physical_width(),
                win.resolution.physical_height()
            ),
            (1280, 720)
        );
        assert_eq!(win.position, WindowPosition::At(IVec2::new(80, 90)));

        // Changing settings.display resizes and re-centres the window.
        app.world_mut().resource_mut::<Settings>().display.width = 1600;
        app.world_mut().resource_mut::<Settings>().display.height = 900;
        app.update();
        let win = app.world().get::<Window>(entity).unwrap();
        assert_eq!(
            (
                win.resolution.physical_width(),
                win.resolution.physical_height()
            ),
            (1600, 900)
        );
        assert_eq!(
            win.position,
            WindowPosition::Centered(MonitorSelection::Current)
        );
    }

    #[test]
    fn cursor_confines_only_when_visible_focused_and_borderless_fullscreen() {
        let mut app = App::new();
        app.add_systems(Update, confine_cursor);
        let entity = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                Window {
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                    focused: true,
                    visible: true,
                    ..Window::default()
                },
                CursorOptions::default(),
            ))
            .id();

        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::Confined
        );

        app.world_mut().get_mut::<Window>(entity).unwrap().focused = false;
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::None
        );

        app.world_mut().get_mut::<Window>(entity).unwrap().focused = true;
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::Confined
        );

        app.world_mut().get_mut::<Window>(entity).unwrap().mode = WindowMode::Windowed;
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::None
        );

        {
            let mut win = app.world_mut().get_mut::<Window>(entity).unwrap();
            win.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
            win.visible = false;
        }
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::None
        );

        // Hiding the OS cursor releases confinement so Windows winit does not lock to a 1x1 center.
        app.world_mut().get_mut::<Window>(entity).unwrap().visible = true;
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::Confined
        );

        app.world_mut()
            .get_mut::<CursorOptions>(entity)
            .unwrap()
            .visible = false;
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::None
        );

        app.world_mut()
            .get_mut::<CursorOptions>(entity)
            .unwrap()
            .visible = true;
        app.update();
        assert_eq!(
            app.world().get::<CursorOptions>(entity).unwrap().grab_mode,
            CursorGrabMode::Confined
        );
    }
}
