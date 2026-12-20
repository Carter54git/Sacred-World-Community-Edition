//! What an audit targets, as reports that never fail: the documents' debt by kind and file, the
//! hypotheses that the code rests on, the notes' addresses that no code follows, the addresses
//! that comments in several files follow, the functions of `opensacred-game` whose signatures name
//! no engine type (rules that may belong in `opensacred-rules`), and the largest source files.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use crate::checks::{self, Check};
use crate::files;

/// The lines a report's list shows at most.
const SHOWN: usize = 20;

/// The words of a signature that name an engine's type, of Bevy or of the game's frame.
const ENGINE: [&str; 36] = [
    "Query",
    "Res<",
    "ResMut",
    "Commands",
    "World",
    "Entity",
    "Message",
    "Event",
    "On<",
    "Trigger",
    "Assets",
    "Handle",
    "Transform",
    "App",
    "Local<",
    "Single<",
    "Populated",
    "Time",
    "ButtonInput",
    "Gizmos",
    "Mut<",
    "Ref<",
    "Bundle",
    "Window",
    "Camera",
    "Animation",
    "Children",
    "ChildOf",
    "Node",
    "Image",
    "Mesh",
    "Material",
    "Visibility",
    "Plugin",
    "SystemParam",
    "Schedule",
];

/// The comment lines of `text`.
fn comments(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("//"))
}

/// The addresses of the original's image in `text`, by value.
fn values(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("0x").map(|at| from + at) {
        from = at + 2;
        let digits = text[from..]
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(text.len() - from);
        if (6..=7).contains(&digits) {
            found.insert(text[from..from + digits].to_ascii_uppercase());
        }
        from += digits;
    }
    found
}

/// The functions of a source's `text` whose signatures name none of [`ENGINE`], up to its tests.
fn engine_free(text: &str) -> usize {
    let mut count = 0;
    let mut signature: Option<String> = None;
    for line in text.lines() {
        let line = line.trim_start();
        if line.starts_with("#[cfg(test)]") {
            break;
        }
        if signature.is_none() && !line.starts_with("//") && line.split(' ').any(|w| w == "fn") {
            signature = Some(String::new());
        }
        let Some(open) = signature.as_mut() else {
            continue;
        };
        open.push_str(line);
        if line.contains('{') || line.ends_with(';') {
            if !ENGINE.iter().any(|word| open.contains(word)) {
                count += 1;
            }
            signature = None;
        }
    }
    count
}

/// `counts` as a list, the largest first, at most [`SHOWN`] lines.
fn ranked(report: &mut String, counts: &BTreeMap<String, usize>) {
    let mut sorted: Vec<(&String, &usize)> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (name, count) in sorted.into_iter().take(SHOWN) {
        let _ = writeln!(report, "  {count:6}  {name}");
    }
}

/// The reports of the checkout at `root`.
///
/// # Errors
///
/// A file that cannot be read.
pub fn report(root: &Path) -> io::Result<String> {
    let all = files(root)?;
    let mut report = String::new();

    let findings = checks::findings(root)?;
    let counts = findings.counts();
    report.push_str("# The documents' debt, by kind (CLAUDE.md, \"Documentation\")\n");
    for check in Check::ALL {
        let of_kind: BTreeMap<String, usize> = counts
            .iter()
            .filter(|((kind, _), _)| *kind == check)
            .map(|((_, path), count)| (path.clone(), *count))
            .collect();
        let total: usize = of_kind.values().sum();
        let _ = writeln!(
            report,
            "\n## {}: {total} in {} files",
            check.name(),
            of_kind.len()
        );
        ranked(&mut report, &of_kind);
    }

    let mut hypotheses = BTreeMap::new();
    let mut followed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut free = BTreeMap::new();
    let mut sizes = BTreeMap::new();
    for path in all
        .iter()
        .filter(|path| path.starts_with("crates/") && path.ends_with(".rs"))
    {
        let text = fs::read_to_string(root.join(path))?;
        let resting = comments(&text)
            .filter(|line| line.to_lowercase().contains("hypothesis"))
            .count();
        if resting > 0 {
            hypotheses.insert(path.clone(), resting);
        }
        for line in comments(&text) {
            for value in values(line) {
                followed.entry(value).or_default().insert(path.clone());
            }
        }
        if path.starts_with("crates/opensacred-game/") && !path.ends_with("/tests.rs") {
            let count = engine_free(&text);
            if count > 0 {
                free.insert(path.clone(), count);
            }
        }
        if text.len() > 100_000 {
            sizes.insert(path.clone(), text.len() / 1_000);
        }
    }

    let _ = writeln!(
        report,
        "\n# The comments that name a hypothesis: {} lines in {} files",
        hypotheses.values().sum::<usize>(),
        hypotheses.len()
    );
    ranked(&mut report, &hypotheses);

    let mut unfollowed = BTreeMap::new();
    let mut sections: BTreeMap<String, usize> = BTreeMap::new();
    for note in all.iter().filter(|path| {
        path.starts_with("docs/re/")
            && path.ends_with(".md")
            && !path.starts_with("docs/re/evidence/")
    }) {
        let text = fs::read_to_string(root.join(note))?;
        let mut section = String::new();
        for line in text.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                section = heading.to_owned();
            }
            for value in values(line) {
                if !followed.contains_key(&value) {
                    *unfollowed.entry(note.clone()).or_default() += 1;
                    *sections
                        .entry(format!("{note}, \"{section}\""))
                        .or_default() += 1;
                }
            }
        }
    }
    let _ = writeln!(
        report,
        "\n# The notes' addresses that no comment of crates/ names: {} (by note, then by section)",
        unfollowed.values().sum::<usize>()
    );
    ranked(&mut report, &unfollowed);
    report.push('\n');
    ranked(&mut report, &sections);

    let shared: BTreeMap<String, usize> = followed
        .iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|(value, paths)| (format!("0x{value}"), paths.len()))
        .collect();
    let _ = writeln!(
        report,
        "\n# The addresses named by the comments of two files or more: {} (by the files' count)",
        shared.len()
    );
    ranked(&mut report, &shared);

    let _ = writeln!(
        report,
        "\n# The functions of opensacred-game whose signature names no engine type: {} in {} files (an upper bound: rules that may belong in opensacred-rules)",
        free.values().sum::<usize>(),
        free.len()
    );
    ranked(&mut report, &free);

    let _ = writeln!(
        report,
        "\n# The source files over 100 KB: {} (KB)",
        sizes.len()
    );
    ranked(&mut report, &sizes);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_free_functions_are_counted_up_to_the_tests() {
        let text = "fn pure(a: u32) -> u32 {\n}\nfn system(\n    query: Query<&Health>,\n) {\n}\n// fn hidden() {}\npub fn also_pure(\n    level: u16,\n) -> u16 {\n}\n#[cfg(test)]\nfn test_pure() {}\n";
        assert_eq!(engine_free(text), 2);
    }

    #[test]
    fn values_are_the_upper_case_digits() {
        assert_eq!(
            values("`0x4dbc60` and 0x182EE44, +0x3FE"),
            BTreeSet::from(["182EE44".to_owned(), "4DBC60".to_owned()])
        );
    }
}
