//! Repository policy checks enforced in CI (#5874; AGENTS.md, "Prohibitions", "Language";
//! docs/03 §3.4): allowlist for `.agents/`, ban on tracked tool-specific configs and pinned
//! `CLAUDE.md` ([`agent_config_errors`]), ban on committed game files, converted assets, dumps and
//! unapproved media ([`prohibited_file_errors`]), ban on AI model names and model/effort pins in
//! agent instructions ([`model_name_errors`]), and an English-only check on tracked prose and
//! comments ([`non_english_errors`]).

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Exact bytes required in `CLAUDE.md` so it stays a one-line import of `AGENTS.md`.
pub const CLAUDE_IMPORT: &str = "@AGENTS.md\n";

/// Tracked directory prefixes under the repository root that belong to one agent tool and must not
/// be committed (docs/03 §3.4).
const BANNED_AGENT_DIRS: [&str; 7] = [
    ".claude/", ".agent/", "_agents/", "_agent/", ".cursor/", ".codex/", ".gemini/",
];

/// Tracked root files belonging to a single agent tool that must not be committed.
const BANNED_AGENT_FILES: [&str; 2] = [".mcp.json", "GEMINI.md"];

/// Allowed subdirectories under `.agents/`.
const ALLOWED_AGENTS_DIRS: [&str; 2] = [".agents/skills/", ".agents/roles/"];

/// Top-level directory names (compared case-insensitively) that hold game files, converter outputs
/// or HD packs and must never be committed (AGENTS.md, "Prohibitions").
const BANNED_CONTENT_DIRS: [&str; 4] = ["originalgame", "assets", "assets-src", "assets-hd"];

/// File extensions (lowercase, without leading dot) of game archives, dumps, media recordings and
/// images that must not be committed outside [`ALLOWED_TEST_MEDIA`] and
/// [`ALLOWED_SCREENSHOT_DIR`] (docs/08 §3).
const BANNED_EXTENSIONS: [&str; 31] = [
    "7z", "bin", "bmp", "dll", "dmp", "exe", "flac", "gif", "glb", "gltf", "gpr", "grn", "jpeg",
    "jpg", "ktx2", "mkv", "mp3", "mp4", "ogg", "opus", "pak", "pax", "png", "sav", "so", "tar",
    "tga", "wav", "webm", "webp", "zip",
];

/// Directory holding approved synthetic GPU screenshot references (guarded by `Merge guard`).
const ALLOWED_SCREENSHOT_DIR: &str = "crates/opensacred-game/tests/screenshots/";

/// Explicit synthetic media fixtures allowed in the repository's tests.
const ALLOWED_TEST_MEDIA: [&str; 2] = [
    "crates/opensacred-game/tests/sound/tone.opus",
    "crates/opensacred-game/tests/video/colours.webm",
];

/// Standalone words (case-insensitive, word-bounded) that name AI models rather than codecs or
/// game concepts.
const MODEL_WORDS: [&str; 3] = ["sonnet", "haiku", "mythos"];

/// Prefixed AI model identifiers (case-insensitive, left-word-bounded) forbidden in repository
/// rules and agent instructions so model selection stays in each developer's local settings.
/// Bare `opus` is intentionally omitted because `docs/03-toolchain.md` names the Ogg Opus audio
/// codec.
const MODEL_PREFIXES: [&str; 30] = [
    "claude-opus",
    "claude opus",
    "claude-sonnet",
    "claude sonnet",
    "claude-haiku",
    "claude haiku",
    "claude-3",
    "claude 3",
    "claude-4",
    "claude 4",
    "claude-5",
    "claude 5",
    "opus-4",
    "opus 4",
    "opus-5",
    "opus 5",
    "gpt-3",
    "gpt-4",
    "gpt-5",
    "o1-mini",
    "o1-pro",
    "o3-mini",
    "o3-pro",
    "o4-mini",
    "gemini-2",
    "gemini-3",
    "gemini pro",
    "gemini flash",
    "gemini neon",
    "gemini carbon",
];

/// Lists every path tracked in Git at `root`, using `/` separators.
///
/// # Errors
///
/// Fails if `git ls-files` cannot be executed or returns a non-zero status or non-UTF-8 output.
pub fn tracked_files(root: &Path) -> io::Result<Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let listing = String::from_utf8(output.stdout)
        .map_err(|error| io::Error::other(format!("git ls-files output is not UTF-8: {error}")))?;
    Ok(listing
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Checks `.agents/` allowlist, bans tracked tool-specific configuration paths, and checks that
/// `CLAUDE.md` is verbatim [`CLAUDE_IMPORT`].
///
/// # Errors
///
/// Returns an I/O error if `CLAUDE.md` exists and cannot be read.
pub fn agent_config_errors(root: &Path, tracked: &[String]) -> io::Result<Vec<String>> {
    let mut errors = Vec::new();
    for path in tracked {
        if path.starts_with(".agents/")
            && !ALLOWED_AGENTS_DIRS
                .iter()
                .any(|allowed| path.starts_with(allowed))
        {
            errors.push(format!(
                "{path}: only `.agents/skills/` and `.agents/roles/` are allowed under `.agents/`"
            ));
        }
        if BANNED_AGENT_DIRS.iter().any(|dir| path.starts_with(dir))
            || BANNED_AGENT_FILES.contains(&path.as_str())
        {
            errors.push(format!(
                "{path}: tool-specific agent configuration must stay outside Git (docs/03 §3.4)"
            ));
        }
    }
    let claude = root.join("CLAUDE.md");
    match fs::read_to_string(&claude) {
        Ok(text) if text == CLAUDE_IMPORT => {}
        Ok(text) => errors.push(format!(
            "CLAUDE.md must be verbatim `{}` (got {} bytes)",
            CLAUDE_IMPORT.trim_end(),
            text.len()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            errors.push("CLAUDE.md is missing (must be verbatim `@AGENTS.md`)".to_owned());
        }
        Err(error) => return Err(error),
    }
    Ok(errors)
}

/// Checks `tracked` for committed game files, converter outputs, dumps, and unapproved binary or
/// media files (AGENTS.md, "Prohibitions"; docs/08 §3).
#[must_use]
pub fn prohibited_file_errors(tracked: &[String]) -> Vec<String> {
    let mut errors = Vec::new();
    for path in tracked {
        let first = path
            .split('/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if BANNED_CONTENT_DIRS.contains(&first.as_str()) {
            errors.push(format!(
                "{path}: game files and converter outputs must never be committed (AGENTS.md, \"Prohibitions\")"
            ));
            continue;
        }
        if ALLOWED_TEST_MEDIA.contains(&path.as_str()) {
            continue;
        }
        if path.starts_with(ALLOWED_SCREENSHOT_DIR) && path.ends_with(".png") {
            continue;
        }
        if let Some((_, ext)) = path.rsplit_once('.')
            && !ext.contains('/')
            && BANNED_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
        {
            errors.push(format!(
                "{path}: binary, dump or media file `.{ext}` must not be committed (docs/08 §3)"
            ));
        }
    }
    errors
}

/// Finds AI model names or model/effort frontmatter pins in `text`, returning `(line, matched)`.
#[must_use]
pub fn model_mentions(path: &str, text: &str) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    let check_frontmatter = path.starts_with(".agents/");
    let mut in_frontmatter = check_frontmatter && text.starts_with("---\n");
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if in_frontmatter {
            if index > 0 && line.trim() == "---" {
                in_frontmatter = false;
            } else if index > 0 {
                let trimmed = line.trim_start();
                if trimmed.starts_with("model:") || trimmed.starts_with("effort:") {
                    hits.push((number, trimmed.to_owned()));
                }
            }
        }
        let lower = line.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        for word in MODEL_WORDS {
            for (at, _) in lower.match_indices(word) {
                let before_ok = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
                let after = at + word.len();
                let after_ok = after == bytes.len() || !bytes[after].is_ascii_alphanumeric();
                if before_ok && after_ok {
                    hits.push((number, word.to_owned()));
                }
            }
        }
        for prefix in MODEL_PREFIXES {
            for (at, _) in lower.match_indices(prefix) {
                let before_ok = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
                if before_ok {
                    hits.push((number, prefix.to_owned()));
                }
            }
        }
    }
    hits
}

/// Checks `AGENTS.md`, every tracked file under `.agents/`, and `docs/03-toolchain.md` for AI
/// model names and frontmatter `model:` / `effort:` pins.
///
/// # Errors
///
/// Returns an I/O error if a checked file cannot be read.
pub fn model_name_errors(root: &Path, tracked: &[String]) -> io::Result<Vec<String>> {
    let mut errors = Vec::new();
    for path in tracked {
        if !(path == "AGENTS.md" || path.starts_with(".agents/") || path == "docs/03-toolchain.md")
        {
            continue;
        }
        let Ok(text) = fs::read_to_string(root.join(path)) else {
            continue;
        };
        for (line, found) in model_mentions(path, &text) {
            errors.push(format!(
                "{path}:{line}: names an AI model or pin (`{found}`): keep model and effort choices in local settings (docs/03 §3.3)"
            ));
        }
    }
    Ok(errors)
}

/// Whether `c` belongs to a non-English alphabetic script (Cyrillic, Hebrew, Arabic, Devanagari,
/// Hiragana, Katakana, CJK Ideographs, or Hangul). Legitimate Unicode punctuation, Greek math
/// symbols and Latin diacritics return `false`.
#[must_use]
pub fn is_non_english_script(c: char) -> bool {
    matches!(
        c,
        '\u{0400}'..='\u{052F}'
            | '\u{2DE0}'..='\u{2DFF}'
            | '\u{A640}'..='\u{A69F}'
            | '\u{0590}'..='\u{05FF}'
            | '\u{0600}'..='\u{06FF}'
            | '\u{0900}'..='\u{097F}'
            | '\u{3040}'..='\u{30FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{AC00}'..='\u{D7AF}'
    )
}

/// Strips inline backtick code spans (`` `...` ``) from `line` so quoted non-ASCII key glyphs such
/// as `` `Ё` `` are ignored while surrounding prose is checked.
fn outside_backticks(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for (index, part) in line.split('`').enumerate() {
        if index % 2 == 0 {
            out.push_str(part);
        }
    }
    out
}

/// Returns `(line_number, character)` for each prose or comment line of `text` at `path`
/// containing a non-English script character outside inline backticks.
#[must_use]
pub fn non_english_lines(path: &str, text: &str) -> Vec<(usize, char)> {
    enum Kind {
        Whole,
        SlashComments,
        HashComments,
        Skip,
    }
    let kind = match path.rsplit('.').next().unwrap_or_default() {
        "md" | "ftl" | "txt" => Kind::Whole,
        "rs" | "wesl" | "js" | "java" => Kind::SlashComments,
        "py" => Kind::HashComments,
        _ => Kind::Skip,
    };
    if matches!(kind, Kind::Skip) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let body = match kind {
            Kind::Whole => Some(raw),
            Kind::SlashComments => {
                let trimmed = raw.trim_start();
                ["//!", "///", "//"]
                    .iter()
                    .find_map(|marker| trimmed.strip_prefix(marker))
            }
            Kind::HashComments => raw.trim_start().strip_prefix('#'),
            Kind::Skip => None,
        };
        let Some(body) = body else {
            continue;
        };
        let prose = outside_backticks(body);
        if let Some(found) = prose.chars().find(|&c| is_non_english_script(c)) {
            hits.push((index + 1, found));
        }
    }
    hits
}

/// Checks every tracked Markdown/text file and every comment line of tracked Rust, WESL, Python,
/// JavaScript and Java files for non-English scripts (AGENTS.md, "Language").
///
/// # Errors
///
/// Returns an I/O error if reading fails unexpectedly.
pub fn non_english_errors(root: &Path, tracked: &[String]) -> io::Result<Vec<String>> {
    let mut errors = Vec::new();
    for path in tracked {
        let Ok(text) = fs::read_to_string(root.join(path)) else {
            continue;
        };
        for (line, ch) in non_english_lines(path, &text) {
            errors.push(format!(
                "{path}:{line}: non-English character `{ch}` in tracked prose or comment (AGENTS.md, \"Language\")"
            ));
        }
    }
    Ok(errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::root;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-docs-policy-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn agent_config_allowlist_and_claude_pin() {
        let dir = scratch("agent-config");
        fs::write(dir.join("CLAUDE.md"), CLAUDE_IMPORT).unwrap();
        let ok = vec![
            ".agents/skills/pr/SKILL.md".to_owned(),
            ".agents/roles/researcher.md".to_owned(),
            "AGENTS.md".to_owned(),
            "CLAUDE.md".to_owned(),
        ];
        assert!(agent_config_errors(&dir, &ok).unwrap().is_empty());

        let bad = vec![
            ".agents/hooks.json".to_owned(),
            ".agents/plugins/foo/manifest.json".to_owned(),
            ".agents/agents/researcher.md".to_owned(),
            ".claude/settings.json".to_owned(),
            ".cursor/rules/a.mdc".to_owned(),
            ".codex/config.toml".to_owned(),
            ".gemini/settings.json".to_owned(),
            ".agent/rules.md".to_owned(),
            "_agents/x.md".to_owned(),
            "_agent/x.md".to_owned(),
            ".mcp.json".to_owned(),
            "GEMINI.md".to_owned(),
        ];
        let errors = agent_config_errors(&dir, &bad).unwrap();
        assert_eq!(errors.len(), bad.len(), "{errors:?}");

        fs::write(dir.join("CLAUDE.md"), "@AGENTS.md\nExtra line.\n").unwrap();
        let errors = agent_config_errors(&dir, &ok).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("CLAUDE.md"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn prohibited_game_and_media_files_are_refused() {
        let ok = vec![
            "crates/opensacred-game/tests/screenshots/scene.png".to_owned(),
            "crates/opensacred-game/tests/sound/tone.opus".to_owned(),
            "crates/opensacred-game/tests/video/colours.webm".to_owned(),
            "docs/02-data-formats.md".to_owned(),
        ];
        assert!(prohibited_file_errors(&ok).is_empty());

        let bad = vec![
            "OriginalGame/Sacred.exe".to_owned(),
            "assets/world/index.ron".to_owned(),
            "assets-src/tables/items.ron".to_owned(),
            "assets-hd/textures/a.ktx2".to_owned(),
            "docs/shot.png".to_owned(),
            "tools/capture.mp4".to_owned(),
            "tools/recording.mkv".to_owned(),
            "tools/dump.dmp".to_owned(),
            "ghidra/OpenSacred.gpr".to_owned(),
            "data/Items.pak".to_owned(),
            "data/hero.grn".to_owned(),
            "data/sample.flac".to_owned(),
        ];
        let errors = prohibited_file_errors(&bad);
        assert_eq!(errors.len(), bad.len(), "{errors:?}");
    }

    #[test]
    fn model_names_and_pins_are_refused_without_touching_ogg_opus() {
        // Audio codec Opus and generic prose must pass cleanly.
        let clean = "WMV -> AV1 + Opus in WebM; Ogg Opus via libopus.\n";
        assert!(model_mentions("docs/03-toolchain.md", clean).is_empty());

        for bad in [
            "Run this on Claude Opus 4.5.",
            "Prefer sonnet for small edits.",
            "Use haiku or gpt-5 for triage.",
            "Pin gemini-2.5-pro in settings.",
            "Select o3-mini here.",
        ] {
            assert!(
                !model_mentions("AGENTS.md", bad).is_empty(),
                "expected hit in {bad:?}"
            );
        }
        let fm = "---\nname: x\ndescription: y\nmodel: opus\neffort: high\n---\n";
        let hits = model_mentions(".agents/skills/x/SKILL.md", fm);
        assert_eq!(hits.len(), 2, "{hits:?}");
    }

    #[test]
    fn non_english_check_allows_math_symbols_backticks_and_code_fixtures() {
        let ok_md = "Section §3.4 — arrows →, times ×, en-dash –, ellipsis …, approx ≈, π·θ².\n\
                     Backticked key `Ё` on a Russian layout and German name König.\n";
        assert!(non_english_lines("docs/10-game-tools.md", ok_md).is_empty());

        let ok_rs = "//! `Ё` in a Russian layout.\nassert_eq!(key(\"Ж\"), None);\nassert_eq!(parts(\"ёлка\", 2), []);\n";
        assert!(non_english_lines("crates/opensacred-game/src/remote.rs", ok_rs).is_empty());

        let bad_md = "This paragraph slips into русский текст.\n";
        assert_eq!(non_english_lines("docs/03-toolchain.md", bad_md).len(), 1);

        let bad_rs = "// Комментарий на русском\nfn f() {}\n";
        assert_eq!(non_english_lines("crates/a/src/lib.rs", bad_rs).len(), 1);

        let bad_py = "# 日本語のコメント\nx = 'Привет'\n";
        assert_eq!(non_english_lines("tools/a.py", bad_py).len(), 1);
    }

    #[test]
    fn agent_configs_follow_the_allowlist() {
        let root = root();
        let tracked = tracked_files(&root).unwrap();
        let errors = agent_config_errors(&root, &tracked).unwrap();
        assert!(
            errors.is_empty(),
            "agent configuration policy errors:\n{}",
            errors.join("\n")
        );
    }

    #[test]
    fn no_prohibited_game_or_media_files_are_tracked() {
        let root = root();
        let tracked = tracked_files(&root).unwrap();
        let errors = prohibited_file_errors(&tracked);
        assert!(
            errors.is_empty(),
            "prohibited tracked files:\n{}",
            errors.join("\n")
        );
    }

    #[test]
    fn no_model_names_in_agent_docs() {
        let root = root();
        let tracked = tracked_files(&root).unwrap();
        let errors = model_name_errors(&root, &tracked).unwrap();
        assert!(
            errors.is_empty(),
            "model name policy errors:\n{}",
            errors.join("\n")
        );
    }

    #[test]
    fn tracked_prose_and_comments_are_english() {
        let root = root();
        let tracked = tracked_files(&root).unwrap();
        let errors = non_english_errors(&root, &tracked).unwrap();
        assert!(
            errors.is_empty(),
            "non-English text errors:\n{}",
            errors.join("\n")
        );
    }
}
