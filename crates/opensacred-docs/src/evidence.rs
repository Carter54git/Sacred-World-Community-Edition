//! The evidence journal's mover: a note's passages of what a run of the original showed, moved
//! verbatim into the note's journal `docs/re/evidence/<subsystem>.md` but for the note's own
//! titles they cite, which the note's path then leads, each an entry under a heading of its own,
//! and a line in each one's place that cites its entry ([`move_passages`]), so that the
//! observations leave the notes with no word of them retyped (docs/re/evidence/README.md, "An
//! entry").

use std::collections::BTreeSet;

use crate::plain;

/// The longest heading of an entry, in bytes: the citations' reader takes no longer a title.
pub const HEADING_BUDGET: usize = 100;

/// A passage to move: the note's lines from [`Passage::from`] to [`Passage::to`], counted from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    /// Its first line.
    pub from: usize,
    /// Its last line.
    pub to: usize,
    /// Its entry's heading, or `None` for one made from the note's section above it and the first
    /// date of its text.
    pub heading: Option<String>,
}

impl Passage {
    /// The passage that `argument` names: a line (`26`), or lines (`74-75`), with its heading
    /// after an `=` (`26=The pause's ticks`).
    ///
    /// # Errors
    ///
    /// An argument that names no line.
    pub fn parse(argument: &str) -> Result<Self, String> {
        let (lines, heading) = match argument.split_once('=') {
            Some((lines, heading)) => (lines, Some(heading.trim().to_owned())),
            None => (argument, None),
        };
        let number = |text: &str| {
            text.trim()
                .parse::<usize>()
                .ok()
                .filter(|&line| line > 0)
                .ok_or_else(|| format!("`{argument}` names no line"))
        };
        let (from, to) = match lines.split_once('-') {
            Some((from, to)) => (number(from)?, number(to)?),
            None => (number(lines)?, number(lines)?),
        };
        if to < from {
            return Err(format!("`{argument}` ends before it begins"));
        }
        Ok(Self { from, to, heading })
    }
}

/// The note and its journal after a move.
#[derive(Debug, PartialEq, Eq)]
pub struct Moved {
    /// The note, each passage replaced by its line of citation.
    pub note: String,
    /// The journal, its new entries after its old ones.
    pub journal: String,
    /// The new entries' headings, in the note's order.
    pub headings: Vec<String>,
}

/// The journal of the note at `note`: `docs/re/evidence/<subsystem>.md` for `docs/re/<subsystem>.md`.
#[must_use]
pub fn journal_path(note: &str) -> Option<String> {
    let name = note.strip_prefix("docs/re/")?;
    (name.ends_with(".md") && !name.contains('/') && name != "README.md")
        .then(|| format!("docs/re/evidence/{name}"))
}

/// The heading text of a Markdown heading's `line`, or `None` for another line.
fn heading_text(line: &str) -> Option<&str> {
    let text = line.strip_prefix('#')?.trim_start_matches('#');
    text.starts_with(' ').then(|| text.trim())
}

/// The first date (`YYYY-MM-DD`) of `text`.
fn first_date(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    (0..bytes.len().saturating_sub(9)).find_map(|at| {
        let shape = (0..10).all(|offset| {
            let byte = bytes[at + offset];
            if offset == 4 || offset == 7 {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        });
        let alone = |byte: Option<&u8>| !byte.is_some_and(u8::is_ascii_alphanumeric);
        (shape
            && alone(at.checked_sub(1).and_then(|before| bytes.get(before)))
            && alone(bytes.get(at + 10)))
        .then(|| &text[at..at + 10])
    })
}

/// The width of `line`'s indentation and list marker (`- `, `* `, `3. `).
fn prefix_width(line: &str) -> usize {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = &line[indent..];
    let marker = if rest.starts_with("- ") || rest.starts_with("* ") {
        2
    } else {
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
        if digits > 0 && rest[digits..].starts_with(". ") {
            digits + 2
        } else {
            0
        }
    };
    indent + marker
}

/// `line` without at most `width` spaces of indentation.
fn dedented(line: &str, width: usize) -> &str {
    let spaces = line.len() - line.trim_start_matches(' ').len();
    &line[spaces.min(width)..]
}

/// `text` cut so that it takes at most `budget` bytes: at a clause's end where one falls within
/// them, else at a word's.
fn cut(text: &str, budget: usize) -> &str {
    if text.len() <= budget {
        return text;
    }
    let mut end = budget;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let within = &text[..end];
    let end = [", ", "; ", ": "]
        .iter()
        .filter_map(|mark| within.rfind(mark))
        .max()
        .or_else(|| within.rfind(' '))
        .unwrap_or(end);
    text[..end].trim_end_matches([',', ';', ':', ' '])
}

/// A heading for an entry of the section `section` dated `date`, of at most [`HEADING_BUDGET`]
/// bytes, that `taken` has not.
fn made_heading(section: &str, date: Option<&str>, taken: &BTreeSet<String>) -> String {
    (1..)
        .map(|count| {
            let suffix = match (date, count) {
                (Some(date), 1) => format!(" ({date})"),
                (Some(date), _) => format!(" ({date}, {count})"),
                (None, 1) => String::new(),
                (None, _) => format!(" ({count})"),
            };
            format!("{}{suffix}", cut(section, HEADING_BUDGET - suffix.len()))
        })
        .find(|heading| !taken.contains(&plain(heading)))
        .unwrap_or_default()
}

/// `line` with each quoted title of the note at `path`, among its `titles`, that no path leads
/// qualified by that path, so that a citation within the note leads there from its journal too:
/// `("Dormant and awake")` becomes `(docs/re/ai.md, "Dormant and awake")`, and a run of titles
/// (`"A", "B"`, `"A" and "B"`) is qualified once, before its first.
fn qualified(line: &str, path: &str, titles: &BTreeSet<String>) -> String {
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    // The end of the last quotation of a citation, whose run a quotation after it may continue.
    let mut run: Option<usize> = None;
    while let Some(open) = line[at..].find('"').map(|found| at + found) {
        let Some(close) = line[open + 1..].find('"').map(|found| open + 1 + found) else {
            break;
        };
        let joined = run.is_some_and(|end| {
            matches!(
                line[end..open].trim(),
                "," | "and" | "or" | ", and" | ", or"
            )
        });
        let led = joined || line[..open].trim_end().ends_with(".md,");
        let title = titles.contains(&plain(&line[open + 1..close]));
        out.push_str(&line[at..open]);
        if title && !led {
            out.push_str(path);
            out.push_str(", ");
        }
        out.push_str(&line[open..=close]);
        run = (led || title).then_some(close + 1);
        at = close + 1;
    }
    out.push_str(&line[at..]);
    out
}

/// The note `note` at the path `path` and its journal `journal` (`None` when it has none yet)
/// after `passages` move: each passage's lines, without the indentation and the list marker of its
/// first and with the note's own titles they cite qualified ([`qualified`]), become an entry at the
/// journal's end under its heading, followed by a citation of the note's section above it, and one
/// line in its place cites the entry, behind the first line's indentation and list marker.
///
/// # Errors
///
/// A path that is not a note's, a passage outside the note or over another, a heading that the
/// journal has already, that holds a quotation mark or that is longer than [`HEADING_BUDGET`].
pub fn move_passages(
    path: &str,
    note: &str,
    journal: Option<&str>,
    passages: &[Passage],
) -> Result<Moved, String> {
    let journal_name =
        journal_path(path).ok_or_else(|| format!("{path} is not a note of docs/re/"))?;
    let lines: Vec<&str> = note.lines().collect();
    let mut passages = passages.to_vec();
    passages.sort_by_key(|passage| passage.from);
    for (at, passage) in passages.iter().enumerate() {
        if passage.to > lines.len() {
            return Err(format!("{path} has no line {}", passage.to));
        }
        if at > 0 && passages[at - 1].to >= passage.from {
            return Err(format!(
                "the passages at {} and {} overlap",
                passages[at - 1].from,
                passage.from
            ));
        }
    }
    let title = lines
        .iter()
        .find_map(|line| line.strip_prefix("# "))
        .map_or(path, str::trim);
    let mut journal = journal.map_or_else(
        || format!("# The evidence of {path}\n\nWhat runs of the original showed, as docs/re/evidence/README.md tells.\n"),
        str::to_owned,
    );
    let titles = crate::Document::read(note).titles;
    let mut taken: BTreeSet<String> = journal
        .lines()
        .filter_map(heading_text)
        .map(plain)
        .collect();
    let mut left = Vec::new();
    let mut headings = Vec::new();
    for passage in &passages {
        let moved = &lines[passage.from - 1..passage.to];
        let section = lines[..passage.from - 1]
            .iter()
            .rev()
            .find_map(|line| heading_text(line));
        let width = prefix_width(moved[0]);
        let body: Vec<String> = std::iter::once(&moved[0][width..])
            .chain(moved[1..].iter().map(|line| dedented(line, width)))
            .map(|line| qualified(line, path, &titles))
            .collect();
        let heading = match &passage.heading {
            Some(heading) => heading.clone(),
            None => made_heading(
                section.unwrap_or(title),
                first_date(&body.join("\n")),
                &taken,
            ),
        };
        if heading.is_empty() || heading.contains('"') || heading.len() > HEADING_BUDGET {
            return Err(format!(
                "the heading \"{heading}\" is empty, holds a quotation mark or is over {HEADING_BUDGET} bytes"
            ));
        }
        if !taken.insert(plain(&heading)) {
            return Err(format!(
                "{journal_name} has the heading \"{heading}\" already"
            ));
        }
        if !journal.ends_with('\n') {
            journal.push('\n');
        }
        journal.push_str(&format!("\n## {heading}\n\n{}\n", body.join("\n")));
        if let Some(section) = section.filter(|section| !section.contains('"')) {
            journal.push_str(&format!("\nThe claims it bears: {path}, \"{section}\".\n"));
        }
        left.push(format!(
            "{}**Seen**: {journal_name}, \"{heading}\".",
            &moved[0][..width]
        ));
        headings.push(heading);
    }
    let mut kept: Vec<&str> = Vec::with_capacity(lines.len());
    let mut next = passages.iter().zip(&left).peekable();
    let mut at = 0;
    while at < lines.len() {
        if let Some((passage, line)) = next.next_if(|(passage, _)| passage.from == at + 1) {
            kept.push(line);
            at = passage.to;
        } else {
            kept.push(lines[at]);
            at += 1;
        }
    }
    let mut note = kept.join("\n");
    note.push('\n');
    Ok(Moved {
        note,
        journal,
        headings,
    })
}

#[cfg(test)]
mod tests;
