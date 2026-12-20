//! The preservation check of a change to the documents that hold the original's facts: the
//! addresses and offsets, the numbers and the claims' status marks that a note held before the
//! change and holds no more, and those it holds new, a note counted together with its evidence
//! journal ([`preserved`]), so that a pull request that shrinks the notes lists every token it
//! lost or changed for its reader (docs/03 §3.4).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The documents whose addresses and numbers are the original's, by the start of their paths.
pub const KEPT: [&str; 3] = ["docs/re/", "docs/decisions/", "docs/02-data-formats.md"];

/// The claims' status marks, as `CLAUDE.md`, "Documentation" lists them.
pub const MARKS: [&str; 6] = [
    "confirmed",
    "seen",
    "oracle",
    "hypothesis",
    "estimate",
    "community-reported",
];

/// A document's text before the change and after it, an empty one where it was not or is no more.
pub struct Side {
    /// Its path from the repository's root.
    pub path: String,
    /// Its text before.
    pub before: String,
    /// Its text after.
    pub after: String,
}

/// What a text holds that the check follows.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    /// Its hexadecimal numbers, each as `0x` and its value's upper-case digits.
    pub hexes: BTreeSet<String>,
    /// Its decimal numbers, those of a date, an issue (`#12`), a section (`§3.4`), a path or a
    /// word (`M6`, `u32`) left out.
    pub numbers: BTreeSet<String>,
    /// How many of each of [`MARKS`] it holds in bold, in any case.
    pub marks: BTreeMap<&'static str, usize>,
}

/// Whether `c` may stand in a word, so that a number beside it is part of the word.
fn worded(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether `text` begins with a date, `YYYY-MM-DD`.
fn dated(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 10
        && (0..10).all(|at| {
            if at == 4 || at == 7 {
                bytes[at] == b'-'
            } else {
                bytes[at].is_ascii_digit()
            }
        })
        && !text[10..].starts_with(worded)
}

/// Whether `text` begins with a comma and a number's next three digits, `,649`, and no fourth.
fn thousands(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 4
        && bytes[0] == b','
        && bytes[1..4].iter().all(u8::is_ascii_digit)
        && !bytes.get(4).is_some_and(u8::is_ascii_digit)
}

/// The tokens of `text` that the check follows.
#[must_use]
pub fn tokens(text: &str) -> Tokens {
    let mut found = Tokens::default();
    let mut previous = ' ';
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        let alone = !worded(previous);
        let mut length = c.len_utf8();
        if alone && (rest.starts_with("0x") || rest.starts_with("0X")) {
            let digits = rest[2..]
                .find(|c: char| !c.is_ascii_hexdigit())
                .unwrap_or(rest.len() - 2);
            length = 2 + digits;
            if digits > 0 && !rest[length..].starts_with(worded) {
                let written = &rest[2..length];
                found
                    .hexes
                    .insert(u64::from_str_radix(written, 16).map_or_else(
                        |_| format!("0x{}", written.to_uppercase()),
                        |value| format!("0x{value:X}"),
                    ));
            }
        } else if alone && dated(rest) {
            length = 10;
        } else if alone && c.is_ascii_digit() {
            length = rest
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(rest.len());
            // Thousands set apart by commas, `2,649`: one number.
            if length <= 3 {
                while thousands(&rest[length..]) {
                    length += 4;
                }
            }
            let number = rest[..length].trim_end_matches('.');
            let after = &rest[length..];
            let part = matches!(previous, '#' | '§' | '/' | '.' | '-')
                || after.starts_with(worded)
                || after.starts_with('/')
                || number.matches('.').count() > 1;
            if !part {
                found.numbers.insert(number.to_owned());
            }
        } else if let Some(bold) = rest.strip_prefix("**") {
            let word = bold.split("**").next().unwrap_or_default();
            if let Some(mark) = MARKS.iter().find(|mark| mark.eq_ignore_ascii_case(word)) {
                *found.marks.entry(mark).or_default() += 1;
                length = 4 + word.len();
            } else {
                length = 2;
            }
        }
        previous = text[..at + length].chars().next_back().unwrap_or(' ');
        at += length;
    }
    found
}

/// The note that the document at `path` is counted with: a journal's note, else itself.
#[must_use]
pub fn group(path: &str) -> String {
    path.strip_prefix("docs/re/evidence/")
        .filter(|name| *name != "README.md")
        .map_or_else(|| path.to_owned(), |name| format!("docs/re/{name}"))
}

/// The documents that the group of `note` counts: the note, and its journal where it is one.
#[must_use]
pub fn members(note: &str) -> Vec<String> {
    let mut members = vec![note.to_owned()];
    if let Some(name) = note
        .strip_prefix("docs/re/")
        .filter(|name| !name.contains('/') && *name != "README.md")
    {
        members.push(format!("docs/re/evidence/{name}"));
    }
    members
}

/// `tokens` as a list, each in a code span, followed by where it stands now when `elsewhere` has
/// it.
fn listed(tokens: &BTreeSet<&String>, elsewhere: &BTreeMap<&String, BTreeSet<&str>>) -> String {
    tokens
        .iter()
        .map(|token| match elsewhere.get(token) {
            Some(groups) => format!(
                "`{token}` (in {} now)",
                groups.iter().copied().collect::<Vec<_>>().join(", ")
            ),
            None => format!("`{token}`"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The check of the documents `sides` of [`KEPT`], each group of a note and its journal counted as
/// one: per group, the hexadecimal and the decimal numbers it lost and those it holds new (a lost
/// one that another group holds new named with it), and the status marks it holds fewer of.
#[must_use]
pub fn preserved(sides: &[Side]) -> String {
    let mut groups: BTreeMap<String, (String, String)> = BTreeMap::new();
    for side in sides
        .iter()
        .filter(|side| KEPT.iter().any(|kept| side.path.starts_with(kept)))
    {
        let (before, after) = groups.entry(group(&side.path)).or_default();
        for (text, own) in [(before, &side.before), (after, &side.after)] {
            text.push_str(own);
            text.push('\n');
        }
    }
    let counted: Vec<(&String, Tokens, Tokens)> = groups
        .iter()
        .map(|(name, (before, after))| (name, tokens(before), tokens(after)))
        .collect();
    let mut gained: BTreeMap<&String, BTreeSet<&str>> = BTreeMap::new();
    for (name, before, after) in &counted {
        for token in after
            .hexes
            .difference(&before.hexes)
            .chain(after.numbers.difference(&before.numbers))
        {
            gained.entry(token).or_default().insert(name.as_str());
        }
    }
    let mut out = String::from("# What the change of the documents lost and added\n");
    let mut any = false;
    for (name, before, after) in &counted {
        let elsewhere: BTreeMap<&String, BTreeSet<&str>> = gained
            .iter()
            .filter_map(|(token, groups)| {
                let others: BTreeSet<&str> = groups
                    .iter()
                    .copied()
                    .filter(|group| *group != name.as_str())
                    .collect();
                (!others.is_empty()).then_some((*token, others))
            })
            .collect();
        let none = BTreeMap::new();
        let mut lines = Vec::new();
        for (kind, was, is) in [
            ("addresses and offsets", &before.hexes, &after.hexes),
            ("numbers", &before.numbers, &after.numbers),
        ] {
            let lost: BTreeSet<&String> = was.difference(is).collect();
            let new: BTreeSet<&String> = is.difference(was).collect();
            if !lost.is_empty() {
                lines.push(format!("- {kind} lost: {}", listed(&lost, &elsewhere)));
            }
            if !new.is_empty() {
                lines.push(format!("- {kind} new: {}", listed(&new, &none)));
            }
        }
        let fewer: Vec<String> = MARKS
            .iter()
            .filter_map(|mark| {
                let was = before.marks.get(mark).copied().unwrap_or(0);
                let is = after.marks.get(mark).copied().unwrap_or(0);
                (is < was).then(|| format!("**{mark}** {was} → {is}"))
            })
            .collect();
        if !fewer.is_empty() {
            lines.push(format!("- status marks fewer: {}", fewer.join(", ")));
        }
        if lines.is_empty() {
            continue;
        }
        any = true;
        let counted_with = members(name)
            .into_iter()
            .skip(1)
            .map(|journal| format!(", with {journal}"))
            .collect::<String>();
        let _ = write!(out, "\n## {name}{counted_with}\n\n{}\n", lines.join("\n"));
    }
    if !any {
        out.push_str("\nNothing.\n");
    }
    out
}

#[cfg(test)]
mod tests;
