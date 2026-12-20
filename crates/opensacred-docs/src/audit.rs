//! The recurring audit's tools, which the skill `audit` runs: [`audited`] tells a commit that
//! closed a subsystem's audit, [`ranked`] orders the subsystems by the lines changed since their
//! last audit, and [`slices`] cuts a note into the reviewers' slices at its headings
//! (docs/03 §3.4).

use std::cmp::Reverse;
use std::fmt::Write as _;

use crate::impact::{Change, Changed};

/// The bytes of a note that a slice holds before it ends at the next heading: the pilot's
/// reviewers read about this much of `docs/re/fight.md` each, with its anchored code.
pub const SLICE: usize = 40_000;

/// The scope that an audit's pull request takes in its title, before the subsystem's name.
pub const SCOPE: &str = "Audit: ";

/// Git's empty tree, against which a subsystem never audited counts every line it holds.
pub const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Whether a character may stand inside a subsystem's name.
fn of_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Whether `subject`, a commit's first line on `main`, closed an audit of `subsystem`: it begins
/// with [`SCOPE`] and the subsystem's name, or, as the pilot's pull requests were titled, with the
/// note's path as its scope and the word `audit` after it.
#[must_use]
pub fn audited(subject: &str, subsystem: &str) -> bool {
    let named = |rest: &str| {
        rest.strip_prefix(subsystem)
            .is_some_and(|after| !after.starts_with(of_name))
    };
    if subject.strip_prefix(SCOPE).is_some_and(named) {
        return true;
    }
    subject
        .strip_prefix(&format!("docs/re/{subsystem}.md: "))
        .is_some_and(|rest| rest.contains("audit"))
}

/// The subsystems of the checkout's files `all`: the names of the notes `docs/re/<subsystem>.md`,
/// their evidence and the README left out.
#[must_use]
pub fn subsystems(all: &[String]) -> Vec<String> {
    all.iter()
        .filter_map(|path| path.strip_prefix("docs/re/")?.strip_suffix(".md"))
        .filter(|name| name.chars().all(of_name) && *name != "README")
        .map(str::to_owned)
        .collect()
}

/// The lines that `git diff --numstat`'s output adds and removes, a binary file's counted as
/// none.
#[must_use]
pub fn changed_lines(numstat: &str) -> usize {
    numstat
        .lines()
        .flat_map(|line| line.split('\t').take(2))
        .filter_map(|count| count.parse::<usize>().ok())
        .sum()
}

/// What an audit of one subsystem would read, and how much of it changed since the last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Churn {
    /// The subsystem's name, its note's file name without `.md`.
    pub subsystem: String,
    /// The commit that closed its last audit, as `<hash> <subject>`, or `None` where none did.
    pub last: Option<String>,
    /// The lines added and removed since that commit, or all the lines where there was none, in
    /// its note, its decisions' table and the source files that cite the note.
    pub changed: usize,
    /// The files counted: the note, the table where there is one, the citing sources.
    pub files: usize,
}

/// The table of `churns`, the most changed first, then by name: the audit takes its top row.
#[must_use]
pub fn ranked(mut churns: Vec<Churn>) -> String {
    churns.sort_by(|a, b| {
        (Reverse(a.changed), &a.subsystem).cmp(&(Reverse(b.changed), &b.subsystem))
    });
    let mut out =
        String::from("| Subsystem | Lines changed | Files | Last audit |\n|---|---|---|---|\n");
    for churn in &churns {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} |",
            churn.subsystem,
            churn.changed,
            churn.files,
            churn.last.as_deref().unwrap_or("never")
        );
    }
    out
}

/// A slice of a note for one reviewer: its lines, from 1, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slice {
    /// Its first line.
    pub first: usize,
    /// Its last line.
    pub last: usize,
}

/// The bytes of `lines` with their ends.
fn bytes(lines: &[&str]) -> usize {
    lines.iter().map(|line| line.len() + 1).sum()
}

/// The runs of `lines` as ranges of their indices, a new one beginning at each index after the
/// first of which `begins` holds.
fn runs(lines: &[&str], begins: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = 0;
    for index in 1..lines.len() {
        if begins(index) {
            found.push((start, index));
            start = index;
        }
    }
    if start < lines.len() {
        found.push((start, lines.len()));
    }
    found
}

/// The slices of the note `text`, in order and covering it: each holds whole sections, from a
/// heading to the next, up to `budget` bytes; a section of more is cut after its empty lines, and
/// a slice holds more than `budget` only where one section's paragraph does.
#[must_use]
pub fn slices(text: &str, budget: usize) -> Vec<Slice> {
    let lines: Vec<&str> = text.lines().collect();
    let mut pieces = Vec::new();
    for (start, end) in runs(&lines, |index| lines[index].starts_with('#')) {
        let section = &lines[start..end];
        if bytes(section) <= budget {
            pieces.push((start, end));
        } else {
            let paragraphs = runs(section, |index| section[index - 1].trim().is_empty());
            pieces.extend(paragraphs.into_iter().map(|(a, b)| (start + a, start + b)));
        }
    }
    let mut found = Vec::new();
    let mut held: Option<(usize, usize)> = None;
    for (start, end) in pieces {
        held = match held {
            Some((first, _)) if bytes(&lines[first..end]) <= budget => Some((first, end)),
            Some((first, last)) => {
                found.push(Slice {
                    first: first + 1,
                    last,
                });
                Some((start, end))
            }
            None => Some((start, end)),
        };
    }
    if let Some((first, last)) = held {
        found.push(Slice {
            first: first + 1,
            last,
        });
    }
    found
}

/// The lines `slice` of the document at `path`, whose text is `text`, as a change that adds them,
/// for the impact list's notes' side: the code that names their addresses or cites their sections
/// and rows.
#[must_use]
pub fn as_change(path: &str, text: &str, slice: Slice) -> Change {
    Change {
        path: path.to_owned(),
        lines: text
            .lines()
            .enumerate()
            .skip(slice.first - 1)
            .take(slice.last + 1 - slice.first)
            .map(|(index, line)| Changed {
                line: index + 1,
                text: line.to_owned(),
                added: true,
            })
            .collect(),
    }
}

/// The headings of `slice` in `text`, each with its line.
#[must_use]
pub fn headings(text: &str, slice: Slice) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .skip(slice.first - 1)
        .take(slice.last + 1 - slice.first)
        .filter(|(_, line)| line.starts_with('#'))
        .map(|(index, line)| (index + 1, line.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests;
