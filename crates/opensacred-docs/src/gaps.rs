//! The gaps of the issues that a pull request closes: the issues that a text's closing keywords
//! name, as GitHub reads them ([`closed`]), and the tree's markers of them, `Not followed (#N):`
//! ([`markers`]), of which a pull request that closes its issue leaves none (CLAUDE.md,
//! "Documentation").

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

/// The words by which GitHub closes the issue whose number follows them, in any case.
pub const KEYWORDS: [&str; 9] = [
    "close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved",
];

/// The start of a gap's marker, before the issues it names.
pub const MARKER: &str = "Not followed (";

/// Whether `c` may stand in a word.
fn worded(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The number at the start of `text` (after its `#`) and the text after it, where no word goes on.
fn number(text: &str) -> Option<(u32, &str)> {
    let digits = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let rest = &text[digits..];
    if digits == 0 || rest.starts_with(worded) {
        return None;
    }
    Some((text[..digits].parse().ok()?, rest))
}

/// The issues that `text` closes: each number that follows one of [`KEYWORDS`], a colon, spaces
/// and a `#` (`Closes #12`, `fixes: #12`).
#[must_use]
pub fn closed(text: &str) -> BTreeSet<u32> {
    let lower = text.to_ascii_lowercase();
    let mut found = BTreeSet::new();
    let mut previous = ' ';
    for (at, c) in lower.char_indices() {
        let starts = c.is_ascii_alphabetic() && !worded(previous);
        previous = c;
        if !starts {
            continue;
        }
        let word = &lower[at..];
        let length = word
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(word.len());
        if !KEYWORDS.contains(&&word[..length]) {
            continue;
        }
        let rest = &word[length..];
        let rest = rest.strip_prefix(':').unwrap_or(rest).trim_start();
        if let Some((issue, _)) = rest.strip_prefix('#').and_then(number) {
            found.insert(issue);
        }
    }
    found
}

/// The issues that a marker's text after [`MARKER`] names, `#12` or `#12, #14`, up to its `)`.
fn named(after: &str) -> Vec<u32> {
    let mut issues = Vec::new();
    let mut rest = after;
    while let Some((issue, after)) = rest.strip_prefix('#').and_then(number) {
        issues.push(issue);
        match after.strip_prefix(", ") {
            Some(next) => rest = next,
            None => break,
        }
    }
    issues
}

/// The markers in the checkout at `root` of the issues of `issues`, each as its file's path, its
/// line and the issue: in the sources of `crates/` and the documents of `docs/`.
///
/// # Errors
///
/// A file that cannot be read.
pub fn markers(root: &Path, issues: &BTreeSet<u32>) -> io::Result<Vec<(String, usize, u32)>> {
    let mut found = Vec::new();
    if issues.is_empty() {
        return Ok(found);
    }
    for path in crate::files(root)? {
        let kept = (path.starts_with("crates/")
            && (path.ends_with(".rs") || path.ends_with(".wesl")))
            || (path.starts_with("docs/") && path.ends_with(".md"));
        if !kept {
            continue;
        }
        let text = fs::read_to_string(root.join(&path))?;
        // Each line, and each run of a source's comment lines joined, for a marker broken over
        // two of them.
        let mut file = BTreeSet::new();
        for (number, line) in text.lines().enumerate() {
            for (at, _) in line.match_indices(MARKER) {
                file.extend(
                    named(&line[at + MARKER.len()..])
                        .into_iter()
                        .map(|issue| (number + 1, issue)),
                );
            }
        }
        if path.starts_with("crates/") {
            for (joined, starts) in crate::checks::comment_runs(&text) {
                for (at, _) in joined.match_indices(MARKER) {
                    let number = crate::checks::line_at(&starts, at);
                    file.extend(
                        named(&joined[at + MARKER.len()..])
                            .into_iter()
                            .map(|issue| (number, issue)),
                    );
                }
            }
        }
        found.extend(
            file.into_iter()
                .filter(|(_, issue)| issues.contains(issue))
                .map(|(number, issue)| (path.clone(), number, issue)),
        );
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
