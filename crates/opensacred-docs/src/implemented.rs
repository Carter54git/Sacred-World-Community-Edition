//! The notes' `Implemented in …` lines, made from the code's own citations: a note of `docs/re/`
//! is implemented by the modules whose comments cite it, and tested by the test targets that do,
//! so that its line is never written by hand and never stale.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use crate::{IMPLEMENTED, prose};

/// The crate that the generation leaves out: it cites the notes as its examples.
const SELF: &str = "opensacred-docs";

/// What cites a note: its crates' modules, and the test targets.
#[derive(Default)]
struct Citers {
    modules: BTreeMap<String, BTreeSet<String>>,
    tests: BTreeSet<String>,
}

/// The module of `crates/<crate>/src/<rest>` as a note names it: `fight` for `fight.rs`,
/// `fight/mod.rs` or `fight/tests.rs`, `drops/quality` for `drops/quality.rs`, a shader by its
/// whole name.
fn module(rest: &str) -> String {
    let Some(stem) = rest.strip_suffix(".rs") else {
        return rest.to_owned();
    };
    stem.strip_suffix("/mod")
        .or_else(|| stem.strip_suffix("/tests"))
        .unwrap_or(stem)
        .to_owned()
}

/// The notes of `docs/re/` (not their evidence) that `text` cites.
fn cited_notes(text: &str) -> BTreeSet<String> {
    const NOTES: &str = "docs/re/";
    let mut notes = BTreeSet::new();
    for (at, _) in text.match_indices(NOTES) {
        let rest = &text[at + NOTES.len()..];
        let Some(length) = rest.find(".md") else {
            continue;
        };
        let name = &rest[..length];
        if !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            notes.insert(format!("{NOTES}{name}.md"));
        }
    }
    notes
}

/// The sources of `crates/` among `all`, the checkout's files at `root`, whose comments cite each
/// note of `docs/re/`, this crate's left out.
///
/// # Errors
///
/// A source that cannot be read.
pub fn citing(root: &Path, all: &[String]) -> io::Result<BTreeMap<String, BTreeSet<String>>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for path in all {
        let Some((krate, _)) = path
            .strip_prefix("crates/")
            .and_then(|rest| rest.split_once('/'))
        else {
            continue;
        };
        let code = path.ends_with(".rs") || path.ends_with(".wesl");
        if krate == SELF || !code {
            continue;
        }
        let text = fs::read_to_string(root.join(path))?;
        for note in cited_notes(&prose(path, &text)) {
            found.entry(note).or_default().insert(path.clone());
        }
    }
    Ok(found)
}

/// The line `Implemented in …` of each note that the code of `all`, the checkout's files at
/// `root`, cites.
///
/// # Errors
///
/// A source that cannot be read.
pub fn lines(root: &Path, all: &[String]) -> io::Result<BTreeMap<String, String>> {
    let mut citers: BTreeMap<String, Citers> = BTreeMap::new();
    for (note, paths) in citing(root, all)? {
        let entry = citers.entry(note).or_default();
        for path in paths {
            let Some((krate, rest)) = path
                .strip_prefix("crates/")
                .and_then(|rest| rest.split_once('/'))
            else {
                continue;
            };
            if let Some(inner) = rest.strip_prefix("src/") {
                entry
                    .modules
                    .entry(krate.to_owned())
                    .or_default()
                    .insert(module(inner));
            } else {
                entry.tests.insert(path);
            }
        }
    }
    Ok(citers
        .into_iter()
        .map(|(note, citers)| (note, line(&citers)))
        .collect())
}

/// The words `items` joined as a list: `a`, `a and b`, `a, b and c`.
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// The line of a note that `citers` cite.
fn line(citers: &Citers) -> String {
    let crates: Vec<String> = citers
        .modules
        .iter()
        .map(|(krate, modules)| {
            let modules: Vec<String> = modules.iter().map(|module| format!("`{module}`")).collect();
            format!("`{krate}` ({})", modules.join(", "))
        })
        .collect();
    let tests: Vec<String> = citers
        .tests
        .iter()
        .map(|test| format!("`{test}`"))
        .collect();
    let mut line = format!("{IMPLEMENTED}{}", listed(&crates));
    if crates.is_empty() {
        line.push_str("no module");
    }
    if !tests.is_empty() {
        line.push_str(&format!("; tested in {}", listed(&tests)));
    }
    line.push_str(" (generated from the code's citations of this note).");
    line
}

/// The note's text with its line `Implemented in …` made `wanted`, or `None` where it has no such
/// line.
#[must_use]
pub fn rewritten(text: &str, wanted: &str) -> Option<String> {
    let mut found = false;
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| {
            if !found && line.starts_with(IMPLEMENTED) {
                found = true;
                wanted
            } else {
                line
            }
        })
        .collect();
    found.then(|| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{files, root};

    #[test]
    fn a_notes_citers_make_its_line() {
        assert_eq!(module("fight/mod.rs"), "fight");
        assert_eq!(module("fight/tests.rs"), "fight");
        assert_eq!(module("drops/quality.rs"), "drops/quality");
        assert_eq!(module("night.wesl"), "night.wesl");
        assert_eq!(
            cited_notes("see docs/re/fight.md, docs/re/<subsystem>.md and docs/re/evidence/ai.md"),
            BTreeSet::from(["docs/re/fight.md".to_owned()])
        );
        let mut citers = Citers::default();
        citers.modules.insert(
            "opensacred-game".to_owned(),
            BTreeSet::from(["attack".to_owned()]),
        );
        citers.modules.insert(
            "opensacred-rules".to_owned(),
            BTreeSet::from(["fight".to_owned(), "minds".to_owned()]),
        );
        citers
            .tests
            .insert("crates/opensacred-rules/tests/oracle.rs".to_owned());
        assert_eq!(
            line(&citers),
            "Implemented in `opensacred-game` (`attack`) and `opensacred-rules` (`fight`, `minds`); tested in `crates/opensacred-rules/tests/oracle.rs` (generated from the code's citations of this note)."
        );
        assert_eq!(
            rewritten(
                "# Note\n\nImplemented in old.\nImplemented in kept.\n",
                "Implemented in new."
            )
            .unwrap(),
            "# Note\n\nImplemented in new.\nImplemented in kept.\n"
        );
        assert!(rewritten("# Note\n", "Implemented in new.").is_none());
    }

    /// Each note's line `Implemented in …` is what the code's citations give;
    /// `UPDATE_CODE_MAP=1` writes them, as it writes the map.
    #[test]
    fn the_notes_lines_are_current() {
        let root = root();
        let all = files(&root).unwrap();
        let wanted = lines(&root, &all).unwrap();
        let update = std::env::var_os("UPDATE_CODE_MAP").is_some();
        let mut stale = Vec::new();
        for note in all.iter().filter(|path| {
            path.starts_with("docs/re/")
                && path.ends_with(".md")
                && !path.starts_with("docs/re/evidence/")
        }) {
            let text = fs::read_to_string(root.join(note)).unwrap();
            let line = wanted
                .get(note)
                .cloned()
                .unwrap_or_else(|| line(&Citers::default()));
            let Some(new) = rewritten(&text, &line) else {
                stale.push(format!("{note}: no line `{IMPLEMENTED}…` below its title"));
                continue;
            };
            if new != text {
                if update {
                    fs::write(root.join(note), new).unwrap();
                } else {
                    stale.push(format!("{note}: its line is not `{line}`"));
                }
            }
        }
        assert!(
            stale.is_empty(),
            "the notes' lines `{IMPLEMENTED}…` are not what the code's citations give: run `UPDATE_CODE_MAP=1 cargo nextest run -p opensacred-docs` and commit them\n{}",
            stale.join("\n")
        );
    }
}
