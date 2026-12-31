//! The assets converted for a player (#1494, #7071): where they lie, the explicit
//! [`ASSET_FORMAT_VERSION`] that keys reconversion on update, and the mark ([`Converted`]) that
//! the converter writes into them last, by which the game knows them whole and compatible.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The mark's file in the assets' directory, RON of [`Converted`].
pub const MARK: &str = "converted.ron";

/// Explicit schema and content version of the converted `assets/` directory (#7071).
///
/// Bump this constant whenever a change in `opensacred-data` or `opensacred-convert` alters the
/// on-disk layout or required contents of `assets/` so existing packaged installations reconvert
/// automatically on update. Pure gameplay or UI updates leave this unchanged.
pub const ASSET_FORMAT_VERSION: u32 = 1;

/// The game's directory under the user's data directory.
const DIRECTORY: &str = "OpenSacred";

/// What the converter writes into the assets as its last step (`opensacred-convert install`,
/// #1497, #7071): the explicit [`ASSET_FORMAT_VERSION`] that keys reconversion, the converter's
/// diagnostic version string, and the release of the installation they were made from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Converted {
    /// Explicit format version of the converted `assets/` tree ([`ASSET_FORMAT_VERSION`]); `0`
    /// for marks written before this field existed, triggering a one-time reconversion.
    #[serde(default)]
    pub asset_format: u32,
    /// `opensacred-convert --version`'s, from `git describe` (kept for diagnostics).
    pub version: String,
    /// `gog` or `steam`.
    pub release: String,
}

/// The game's directory in the user's data directory: `%LOCALAPPDATA%\OpenSacred` on Windows,
/// `$XDG_DATA_HOME/OpenSacred` (`~/.local/share/OpenSacred`) elsewhere.
pub fn data_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        env_dir("LOCALAPPDATA")
    } else {
        env_dir("XDG_DATA_HOME")
            .or_else(|| env_dir("HOME").map(|home| home.join(".local").join("share")))
    };
    base.map(|base| base.join(DIRECTORY))
}

/// The player's assets: `assets` in [`data_dir`].
pub fn assets_dir() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("assets"))
}

/// The absolute directory in the environment variable `name`.
fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
