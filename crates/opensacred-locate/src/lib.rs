//! Finding the installation of Sacred Gold 2.28 (#1496, #1494, #1556): the GOG release by the
//! key that its installer writes into the registry, the Steam release by Steam's libraries, each
//! library's manifest of the game naming its directory under `steamapps\common`.
//!
//! The converter's `locate` checks each place found against the manifests and takes the first
//! that passes, GOG's before Steam's; its other commands take the first place that holds a
//! `Sacred.exe` when no `--game-dir` is given and `OriginalGame/` is not there ([`resolve`]).
//! The development tools and the tests on the game files take the developer's installation
//! ([`original`], [`resolve_original`]): the repository's `OriginalGame/`, else the GOG one that
//! the registry names, the GOG release alone (#1484); they find the checkout they run from by
//! [`checkout`].

use std::path::{Path, PathBuf};

use serde::Serialize;

/// The default `--game-dir`, the developer's installation in the repository.
pub const DEFAULT_GAME_DIR: &str = "OriginalGame";

/// The checkout that a development tool or a test runs from: two directories above the crate
/// that Cargo or nextest names in the run's `CARGO_MANIFEST_DIR`, else above the crate that this
/// one was compiled in. A target that another worktree built keeps that worktree's path in its
/// binaries; the run's variable names the checkout being built (#4526).
#[must_use]
pub fn checkout() -> PathBuf {
    checkout_of(std::env::var_os("CARGO_MANIFEST_DIR"))
}

/// [`checkout`] of the run's `CARGO_MANIFEST_DIR`, `run`.
fn checkout_of(run: Option<std::ffi::OsString>) -> PathBuf {
    let manifest = run.map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    manifest
        .ancestors()
        .nth(2)
        .map_or_else(|| manifest.clone(), Path::to_path_buf)
}

/// Makes `path` absolute and collapses `.` and `..` components without adding Windows verbatim
/// (`\\?\`) prefixes, so Unix and Windows resolve relative Git metadata (`gitdir:`, `commondir`)
/// identically.
fn normalize_path(path: &Path) -> Option<PathBuf> {
    let abs = std::path::absolute(path).ok()?;
    let mut normalized = PathBuf::new();
    for component in abs.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    Some(normalized)
}

/// The root of the Git checkout or linked worktree containing `dir`, found by walking ancestors
/// for a `.git` directory or file.
#[must_use]
pub fn worktree_root(dir: &Path) -> Option<PathBuf> {
    let abs = normalize_path(dir)?;
    abs.ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
        .map(Path::to_path_buf)
}

/// Resolves the `.git` directory of `worktree`: `worktree/.git` when it is a directory, or the
/// `gitdir:` target read from the `.git` file of a linked worktree.
fn git_dir(worktree: &Path) -> Option<PathBuf> {
    let dot_git = worktree.join(".git");
    if dot_git.is_dir() {
        return normalize_path(&dot_git);
    }
    if !dot_git.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(&dot_git).ok()?;
    let target = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("gitdir:"))?
        .trim();
    if target.is_empty() {
        return None;
    }
    let path = PathBuf::from(target);
    let resolved = if path.is_absolute() {
        path
    } else {
        worktree.join(path)
    };
    normalize_path(&resolved)
}

/// The main repository checkout for `worktree`: `worktree` itself for a main checkout, or the
/// parent of the shared `.git` directory (`commondir`) for a linked worktree.
#[must_use]
pub fn main_checkout(worktree: &Path) -> Option<PathBuf> {
    let dot_git = worktree.join(".git");
    if dot_git.is_dir() {
        return normalize_path(worktree);
    }
    let dir = git_dir(worktree)?;
    let common = std::fs::read_to_string(dir.join("commondir"))
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .map(|rel| {
            let path = PathBuf::from(rel);
            if path.is_absolute() {
                path
            } else {
                dir.join(path)
            }
        })
        .and_then(|path| normalize_path(&path))
        .or_else(|| {
            // Fallback for `<main>/.git/worktrees/<name>` if `commondir` is absent.
            dir.ancestors().nth(2).map(Path::to_path_buf)
        })?;
    common.parent().map(Path::to_path_buf)
}

/// The current Git branch name of `worktree` read from `HEAD`, or the short commit hash when
/// detached.
#[must_use]
pub fn git_branch(worktree: &Path) -> Option<String> {
    let dir = git_dir(worktree)?;
    let head = std::fs::read_to_string(dir.join("HEAD")).ok()?;
    let line = head.trim();
    if let Some(reference) = line.strip_prefix("ref:") {
        let reference = reference.trim();
        return Some(
            reference
                .strip_prefix("refs/heads/")
                .unwrap_or(reference)
                .to_owned(),
        );
    }
    (!line.is_empty()).then(|| line.chars().take(10).collect())
}

/// The main checkout's `assets/` directory when `from` lies inside a linked worktree whose main
/// checkout holds `assets/`.
#[must_use]
pub fn main_assets(from: &Path) -> Option<PathBuf> {
    let worktree = worktree_root(from)?;
    let main = main_checkout(&worktree)?;
    let assets = main.join("assets");
    assets.is_dir().then_some(assets)
}

/// The developer's installation, for the development tools and the tests on the game files: the
/// repository's `OriginalGame/` where it holds a `Sacred.exe`, else the first GOG installation
/// that the registry names and that holds one, else `OriginalGame/` still, which the tools then
/// report missing.
pub fn original() -> PathBuf {
    let repository = checkout().join(DEFAULT_GAME_DIR);
    if repository.join("Sacred.exe").is_file() {
        return repository;
    }
    gog_dirs()
        .into_iter()
        .find(|dir| dir.join("Sacred.exe").is_file())
        .unwrap_or(repository)
}

/// A development tool's `--game-dir` `given`: itself where it is there or was named on the
/// command line, else, for the default that is not there, the developer's installation that the
/// registry names ([`original`]'s GOG one).
pub fn resolve_original(given: PathBuf) -> PathBuf {
    if given.exists() || given != Path::new(DEFAULT_GAME_DIR) {
        return given;
    }
    gog_dirs()
        .into_iter()
        .find(|dir| dir.join("Sacred.exe").is_file())
        .unwrap_or(given)
}

/// GOG's id of Sacred Gold, the name of its registry key.
#[cfg(windows)]
const GOG_ID: &str = "1207658688";
/// Steam's id of Sacred Gold, in the name of its manifest in a library.
const STEAM_ID: &str = "12320";

/// The release of an installation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Release {
    Gog,
    Steam,
}

impl Release {
    pub fn name(self) -> &'static str {
        match self {
            Release::Gog => "GOG",
            Release::Steam => "Steam",
        }
    }
}

/// A place where an installation may lie, and the release that put it there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub release: Release,
    pub dir: PathBuf,
}

/// The places that the registry and Steam's libraries name, GOG's first, each once.
pub fn places() -> Vec<Place> {
    let gog = gog_dirs().into_iter().map(|dir| Place {
        release: Release::Gog,
        dir,
    });
    let steam = steam_roots()
        .into_iter()
        .flat_map(|root| steam_dirs(&root))
        .map(|dir| Place {
            release: Release::Steam,
            dir,
        });
    let mut found: Vec<Place> = Vec::new();
    for place in gog.chain(steam) {
        if !found.iter().any(|seen| same_dir(&seen.dir, &place.dir)) {
            found.push(place);
        }
    }
    found
}

/// The installation directory to take for `given`: itself where it is there or was named on the
/// command line, else, for the default that is not there, the first place found that holds a
/// `Sacred.exe`, with what it found for the log.
pub fn resolve(given: PathBuf) -> (PathBuf, Option<Place>) {
    if given.exists() || given != Path::new(DEFAULT_GAME_DIR) {
        return (given, None);
    }
    match places()
        .into_iter()
        .find(|place| place.dir.join("Sacred.exe").is_file())
    {
        Some(place) => (place.dir.clone(), Some(place)),
        None => (given, None),
    }
}

/// Whether two directories are the same, by their names, case aside on Windows (the registry
/// writes GOG's in lower case) and their separators aside, or, on Linux, by where they lead.
fn same_dir(a: &Path, b: &Path) -> bool {
    let key = |path: &Path| {
        let text = path.to_string_lossy().replace('\\', "/");
        let text = text.trim_end_matches('/').to_owned();
        if cfg!(windows) {
            text.to_lowercase()
        } else {
            text
        }
    };
    key(a) == key(b) || same_target(a, b)
}

/// Whether two directories that are there lead to one: Linux Steam reaches one library through
/// symbolic links too (#3854).
#[cfg(target_os = "linux")]
fn same_target(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

#[cfg(not(target_os = "linux"))]
fn same_target(_: &Path, _: &Path) -> bool {
    false
}

/// The directories that GOG's installer wrote into the registry, its 32-bit view's first.
#[cfg(windows)]
fn gog_dirs() -> Vec<PathBuf> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    [
        format!(r"SOFTWARE\WOW6432Node\GOG.com\Games\{GOG_ID}"),
        format!(r"SOFTWARE\GOG.com\Games\{GOG_ID}"),
    ]
    .iter()
    .filter_map(|key| registry_string(HKEY_LOCAL_MACHINE, key, "path"))
    .map(PathBuf::from)
    .collect()
}

#[cfg(not(windows))]
fn gog_dirs() -> Vec<PathBuf> {
    Vec::new()
}

/// Steam's own directories: the user's `SteamPath` and the machine's `InstallPath` on Windows;
/// elsewhere `~/.local/share/Steam` and `~/.steam/steam`, and on Linux also Flatpak Steam's
/// `~/.var/app/com.valvesoftware.Steam/.local/share/Steam` and `…/data/Steam` (#3854) and
/// Snap Steam's `~/snap/steam/common/.local/share/Steam` (#3876). A directory that is not there
/// gives no library.
#[cfg(windows)]
fn steam_roots() -> Vec<PathBuf> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    [
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
    ]
    .iter()
    .filter_map(|&(root, key, value)| registry_string(root, key, value))
    // The user's `SteamPath` is written with forward slashes.
    .map(|text| PathBuf::from(text.replace('/', "\\")))
    .collect()
}

#[cfg(not(windows))]
fn steam_roots() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    [
        ".local/share/Steam",
        ".steam/steam",
        #[cfg(target_os = "linux")]
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        #[cfg(target_os = "linux")]
        ".var/app/com.valvesoftware.Steam/data/Steam",
        #[cfg(target_os = "linux")]
        "snap/steam/common/.local/share/Steam",
    ]
    .iter()
    .map(|path| home.join(path))
    .collect()
}

/// A string value of the registry, none where the key or the value is not there or it is blank.
#[cfg(windows)]
fn registry_string(root: winreg::HKEY, key: &str, value: &str) -> Option<String> {
    winreg::RegKey::predef(root)
        .open_subkey(key)
        .ok()?
        .get_value::<String, _>(value)
        .ok()
        .filter(|text| !text.trim().is_empty())
}

/// Sacred Gold's directory in each library of the Steam at `root` that holds its manifest: the
/// root's own library and those of its `steamapps\libraryfolders.vdf`.
fn steam_dirs(root: &Path) -> Vec<PathBuf> {
    let listed = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf"))
        .map(|text| libraries(&text))
        .unwrap_or_default();
    let mut found: Vec<PathBuf> = Vec::new();
    for library in std::iter::once(root.to_path_buf()).chain(listed) {
        let steamapps = library.join("steamapps");
        let manifest = steamapps.join(format!("appmanifest_{STEAM_ID}.acf"));
        let Some(dir) = std::fs::read_to_string(manifest)
            .ok()
            .and_then(|text| install_dir(&text))
        else {
            continue;
        };
        let dir = steamapps.join("common").join(dir);
        if !found.iter().any(|seen| same_dir(seen, &dir)) {
            found.push(dir);
        }
    }
    found
}

/// The libraries that Steam's `libraryfolders.vdf` lists: each entry's `path`.
pub fn libraries(text: &str) -> Vec<PathBuf> {
    let Some(vdf::Value::Map(root)) = vdf::parse(text) else {
        return Vec::new();
    };
    root.iter()
        .filter(|(key, _)| key.eq_ignore_ascii_case("libraryfolders"))
        .flat_map(|(_, folders)| folders.entries())
        .filter_map(|(_, folder)| folder.get("path"))
        .map(PathBuf::from)
        .collect()
}

/// The directory under `steamapps\common` that a Steam app's manifest names, its `installdir`.
pub fn install_dir(text: &str) -> Option<String> {
    let vdf::Value::Map(root) = vdf::parse(text)? else {
        return None;
    };
    root.iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("AppState"))
        .and_then(|(_, state)| state.get("installdir"))
        .filter(|dir| !dir.is_empty())
        .map(str::to_owned)
}

/// Valve's KeyValues text (VDF) as Steam's libraries and manifests write it: quoted keys, each
/// with a quoted string or a block of further keys in braces, `\\` and `\"` escaped, `//`
/// comments.
mod vdf {
    /// A value: a string, or the keys of a block in their order.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Value {
        Text(String),
        Map(Vec<(String, Value)>),
    }

    impl Value {
        /// A block's keys and values, none of a string.
        pub fn entries(&self) -> &[(String, Value)] {
            match self {
                Value::Map(entries) => entries,
                Value::Text(_) => &[],
            }
        }

        /// The string of a block's key `name`, case aside.
        pub fn get(&self, name: &str) -> Option<&str> {
            self.entries()
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .and_then(|(_, value)| match value {
                    Value::Text(text) => Some(text.as_str()),
                    Value::Map(_) => None,
                })
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Token {
        Text(String),
        Open,
        Close,
    }

    fn tokens(text: &str) -> Option<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' => tokens.push(Token::Open),
                '}' => tokens.push(Token::Close),
                '"' => {
                    let mut word = String::new();
                    loop {
                        match chars.next()? {
                            '"' => break,
                            '\\' => match chars.next()? {
                                'n' => word.push('\n'),
                                't' => word.push('\t'),
                                other => word.push(other),
                            },
                            other => word.push(other),
                        }
                    }
                    tokens.push(Token::Text(word));
                }
                '/' if chars.peek() == Some(&'/') => {
                    for c in chars.by_ref() {
                        if c == '\n' {
                            break;
                        }
                    }
                }
                c if c.is_whitespace() => {}
                // An unquoted word.
                c => {
                    let mut word = c.to_string();
                    while let Some(&next) = chars.peek() {
                        if next.is_whitespace() || matches!(next, '{' | '}' | '"') {
                            break;
                        }
                        word.push(next);
                        chars.next();
                    }
                    tokens.push(Token::Text(word));
                }
            }
        }
        Some(tokens)
    }

    /// The file's top keys as a block, none where it does not parse.
    pub fn parse(text: &str) -> Option<Value> {
        let tokens = tokens(text)?;
        let mut at = 0;
        let entries = block(&tokens, &mut at)?;
        (at == tokens.len()).then_some(Value::Map(entries))
    }

    /// The keys from `at` to the end of their block (a closing brace, taken) or of the file.
    fn block(tokens: &[Token], at: &mut usize) -> Option<Vec<(String, Value)>> {
        let mut entries = Vec::new();
        while let Some(token) = tokens.get(*at) {
            *at += 1;
            let key = match token {
                Token::Close => return Some(entries),
                Token::Text(key) => key.clone(),
                Token::Open => return None,
            };
            let value = match tokens.get(*at)? {
                Token::Text(text) => {
                    *at += 1;
                    Value::Text(text.clone())
                }
                Token::Open => {
                    *at += 1;
                    Value::Map(block(tokens, at)?)
                }
                Token::Close => return None,
            };
            entries.push((key, value));
        }
        Some(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steam's `libraryfolders.vdf` as Steam writes it, two libraries, the second on another
    /// drive.
    const LIBRARIES: &str = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Games\\Steam"
		"label"		""
		"apps"
		{
			"12320"		"2844757257"
		}
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
		"apps"
		{
		}
	}
}
"#;

    /// An app's manifest, cut short.
    const MANIFEST: &str = r#""AppState"
{
	"appid"		"12320"
	"name"		"Sacred Gold"
	"installdir"		"Sacred Gold"
	"UserConfig"
	{
		"language"		"english"
	}
}
"#;

    #[test]
    fn steams_libraries_and_the_games_directory_read() {
        assert_eq!(
            libraries(LIBRARIES),
            [
                PathBuf::from(r"C:\Games\Steam"),
                PathBuf::from(r"D:\SteamLibrary")
            ]
        );
        assert_eq!(install_dir(MANIFEST).as_deref(), Some("Sacred Gold"));
        assert_eq!(install_dir(r#""AppState" { "installdir" "" }"#), None);
        // A file cut short or of unbalanced braces reads as nothing.
        assert!(libraries(r#""libraryfolders" { "0" { "path" "C:\\"#).is_empty());
        assert!(libraries("\"libraryfolders\" { } }").is_empty());
    }

    #[test]
    fn comments_escapes_and_unquoted_words() {
        let text = "// a comment\n\"a\" { b \"x \\\"y\\\"\" \"c\" { } }";
        let Some(vdf::Value::Map(root)) = vdf::parse(text) else {
            panic!("parsed");
        };
        assert_eq!(root.len(), 1);
        assert_eq!(root[0].1.get("b"), Some("x \"y\""));
        assert_eq!(root[0].1.get("B"), Some("x \"y\""));
        assert_eq!(root[0].1.get("c"), None);
    }

    /// Empty temporary directory, unique per test process.
    fn scratch_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("opensacred-locate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A library that holds Sacred Gold's manifest gives its directory; the root's own library
    /// and a listed one that is the same count once.
    #[test]
    fn a_steam_library_with_the_games_manifest_gives_its_directory() {
        let root = scratch_dir("steam");
        let steamapps = root.join("steamapps");
        std::fs::create_dir_all(&steamapps).unwrap();
        let listed = format!(
            "\"libraryfolders\" {{ \"0\" {{ \"path\" \"{}\" }} }}",
            root.display().to_string().replace('\\', "\\\\")
        );
        std::fs::write(steamapps.join("libraryfolders.vdf"), listed).unwrap();
        assert!(steam_dirs(&root).is_empty());
        std::fs::write(steamapps.join("appmanifest_12320.acf"), MANIFEST).unwrap();
        assert_eq!(
            steam_dirs(&root),
            [steamapps.join("common").join("Sacred Gold")]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_same_directory_by_its_name() {
        assert!(same_dir(
            Path::new("C:/Games/Sacred Gold/"),
            Path::new(r"C:\Games\Sacred Gold")
        ));
        assert_eq!(
            same_dir(
                Path::new(r"c:\games\sacred gold"),
                Path::new(r"C:\Games\Sacred Gold")
            ),
            cfg!(windows)
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_steam_library_aliases_name_one_installation() {
        let root = scratch_dir("steam-alias");
        let library = root.join("library");
        let alias = root.join("alias");
        std::fs::create_dir(&library).unwrap();
        std::os::unix::fs::symlink(&library, &alias).unwrap();
        assert!(same_dir(&library, &alias));
        assert!(!same_dir(&library, &root));
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The checkout is two directories above the run's crate where Cargo names one, whatever
    /// the binary was compiled in, and above the compiled crate where it does not.
    #[test]
    fn the_checkout_is_the_runs_before_the_compiled_one() {
        let elsewhere = Path::new("elsewhere")
            .join("crates")
            .join("opensacred-docs");
        assert_eq!(
            checkout_of(Some(elsewhere.into_os_string())),
            Path::new("elsewhere")
        );
        let compiled = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(checkout_of(None), compiled.ancestors().nth(2).unwrap());
        assert!(checkout().join("Cargo.toml").is_file());
        assert!(checkout().join("crates").join("opensacred-locate").is_dir());
    }

    /// A `--game-dir` named on the command line is taken as it is, there or not.
    #[test]
    fn a_named_directory_is_taken_as_it_is() {
        let named = PathBuf::from("no-such-installation");
        assert_eq!(resolve(named.clone()), (named.clone(), None));
        assert_eq!(resolve_original(named.clone()), named);
    }

    /// The developer's installation is the repository's link where it holds a `Sacred.exe`, else
    /// a GOG directory of the registry that does, else the link still; the default `--game-dir`
    /// that is not there takes the same GOG directory.
    #[test]
    fn the_developers_installation_is_the_link_else_the_registrys_gog_one() {
        let repository = checkout().join(DEFAULT_GAME_DIR);
        let gog = gog_dirs()
            .into_iter()
            .find(|dir| dir.join("Sacred.exe").is_file());
        let expected = if repository.join("Sacred.exe").is_file() {
            repository.clone()
        } else {
            gog.clone().unwrap_or(repository)
        };
        assert_eq!(original(), expected);
        if !Path::new(DEFAULT_GAME_DIR).exists() {
            assert_eq!(
                resolve_original(PathBuf::from(DEFAULT_GAME_DIR)),
                gog.unwrap_or_else(|| PathBuf::from(DEFAULT_GAME_DIR))
            );
        }
    }

    /// `worktree_root`, `main_checkout`, `git_branch` and `main_assets` resolve both a main
    /// checkout and a linked worktree without invoking `git`.
    #[test]
    fn worktree_and_main_checkout_are_resolved_from_git_metadata() {
        let root = scratch_dir("worktree");
        let main = root.join("main");
        let main_git = main.join(".git");
        let wt_git = main_git.join("worktrees").join("5873");
        let wt = main.join("worktrees").join("5873");
        let nested = wt.join("crates").join("opensacred-game");
        std::fs::create_dir_all(&wt_git).unwrap();
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(main.join("assets")).unwrap();
        std::fs::write(main_git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(wt.join(".git"), format!("gitdir: {}\n", wt_git.display())).unwrap();
        std::fs::write(wt_git.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            wt_git.join("HEAD"),
            "ref: refs/heads/infra/5873-session-isolation\n",
        )
        .unwrap();

        assert_eq!(worktree_root(&nested).as_deref(), Some(wt.as_path()));
        assert_eq!(worktree_root(&main).as_deref(), Some(main.as_path()));
        assert_eq!(worktree_root(&root), None);
        assert_eq!(main_checkout(&wt).as_deref(), Some(main.as_path()));
        assert_eq!(main_checkout(&main).as_deref(), Some(main.as_path()));
        assert_eq!(
            git_branch(&wt).as_deref(),
            Some("infra/5873-session-isolation")
        );
        assert_eq!(git_branch(&main).as_deref(), Some("main"));
        assert_eq!(
            main_assets(&nested).as_deref(),
            Some(main.join("assets").as_path())
        );

        // Relative `gitdir:` with `..` components must resolve identically on Unix and Windows.
        std::fs::write(wt.join(".git"), "gitdir: ../../.git/worktrees/5873\n").unwrap();
        assert_eq!(main_checkout(&wt).as_deref(), Some(main.as_path()));
        assert_eq!(
            git_branch(&wt).as_deref(),
            Some("infra/5873-session-isolation")
        );

        std::fs::write(
            wt_git.join("HEAD"),
            "0123456789abcdef0123456789abcdef01234567\n",
        )
        .unwrap();
        assert_eq!(git_branch(&wt).as_deref(), Some("0123456789"));

        std::fs::remove_dir_all(root).unwrap();
    }
}
