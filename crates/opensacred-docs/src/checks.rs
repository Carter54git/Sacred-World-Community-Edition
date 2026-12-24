//! The documents' debt, held by ratchets: what the rules of `AGENTS.md`, "Documentation" and
//! "Code conventions" forbid and the tree still holds, counted by kind ([`Check`]) and by file, and
//! compared with the counts that [`BASELINE`] allows. A count above its baseline is new debt and
//! fails; one below it fails until the baseline is lowered, so that the debt paid stays paid; a
//! kind whose baseline holds nothing is strict.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use crate::index::{Index, code_paths};
use crate::{IMPLEMENTED, MAP, files, mapped, plain, prose};

/// The counts of debt allowed, a line each: the kind, the file, the count.
pub const BASELINE: &str = "crates/opensacred-docs/baseline.txt";

/// The variable that writes [`BASELINE`] again from the tree, as long as no kind's whole count
/// grows.
pub const UPDATE: &str = "UPDATE_DOCS_BASELINE";

/// The longest header (`//!`, a shader's first `//` lines), in bytes.
pub const HEADER_BUDGET: usize = 1_200;

/// The longest line of a note of `docs/re/`, in characters.
pub const LINE_BUDGET: usize = 400;

/// The largest source file, in bytes.
pub const FILE_BUDGET: usize = 200_000;

/// The largest `AGENTS.md` or agent skill/role file, in bytes: every session and subagent loads
/// `AGENTS.md`, and the same per-file cap holds uniformly across all agents (Antigravity's cap,
/// with no exception for Codex or other tools; docs/03 §3.1).
pub const AGENTS_BUDGET: usize = 24_000;

/// The largest `README.md`, in bytes: the player reads it first, and the rest is in other documents.
pub const README_BUDGET: usize = 3_000;

/// The lowest and the highest address of the original's image that a comment's hexadecimal
/// number of six or seven digits is taken for.
const IMAGE: std::ops::Range<u32> = 0x40_0000..0x200_0000;

/// The words that tell how a passage came to be, each before an issue's number.
const HISTORY: [&str; 3] = ["since #", "before #", "until #"];

/// The words of a passage read once more.
const READ_AGAIN: &str = "read again";

/// The words of a gap's marker, which [`crate::gaps::MARKER`] goes on to the issues it names.
const GAP: &str = "Not followed";

/// The words of a note's line that tell what our game does not do, beside [`GAP`]'s.
const GAME_GAP: &str = "the game does not";

/// The marks of a claim seen in the running original.
const SEEN: [&str; 2] = ["**seen**", "**Seen**"];

/// The words of a head that names the status of the claims under it, each of which cites its
/// run itself: "(**seen** where marked)" and the like.
const SEEN_HEADS: [&str; 5] = [
    "where marked",
    "where said",
    "marked **seen**",
    "**seen** was seen",
    "**Seen** unless",
];

/// What the rules forbid and a ratchet counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Check {
    /// A code path in backticks, of a document or a comment, that names no item of ours.
    Path,
    /// A row of `docs/decisions/` that no comment of `crates/` cites.
    Row,
    /// An address of the original in a comment of `crates/` that no document of `docs/` holds.
    Address,
    /// A date, a "since #N" or a [`READ_AGAIN`] in a note of `docs/re/` (not its evidence), a
    /// table of `docs/decisions/` or a comment of `crates/`.
    Phrasing,
    /// A header longer than [`HEADER_BUDGET`].
    Header,
    /// A line of a note of `docs/re/` longer than [`LINE_BUDGET`], but for its evidence and its
    /// generated line `Implemented in …`.
    Line,
    /// A source file larger than [`FILE_BUDGET`].
    Size,
    /// A line of a note of `docs/re/`, but for its evidence, that marks a claim **seen** and
    /// cites no run after the mark ([`uncited_seen`]).
    Seen,
    /// A gap told in a comment of `crates/` that names no issue: a [`GAP`] in any case that is no
    /// marker of [`crate::gaps::MARKER`] and an issue's number ([`unnumbered_gaps`]).
    Gap,
    /// A line of a note of `docs/re/`, but for its evidence, that tells a gap of our game, which
    /// its issue and its code's marker tell alone ([`tells_a_gap`]).
    NoteGap,
}

impl Check {
    /// Every kind, in the baseline's order.
    pub const ALL: [Self; 10] = [
        Self::Path,
        Self::Row,
        Self::Address,
        Self::Phrasing,
        Self::Header,
        Self::Line,
        Self::Size,
        Self::Seen,
        Self::Gap,
        Self::NoteGap,
    ];

    /// The kind's word in [`BASELINE`].
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Path => "path",
            Self::Row => "row",
            Self::Address => "address",
            Self::Phrasing => "phrasing",
            Self::Header => "header",
            Self::Line => "line",
            Self::Size => "size",
            Self::Seen => "seen",
            Self::Gap => "gap",
            Self::NoteGap => "note-gap",
        }
    }

    fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|check| check.name() == word)
    }
}

/// The debt found: a count and its findings for each kind and file.
#[derive(Default)]
pub struct Findings {
    /// Each finding of a kind in a file, told in a line.
    pub found: BTreeMap<(Check, String), Vec<String>>,
}

impl Findings {
    fn add(&mut self, check: Check, path: &str, finding: String) {
        self.found
            .entry((check, path.to_owned()))
            .or_default()
            .push(finding);
    }

    /// The count of each kind in each file.
    #[must_use]
    pub fn counts(&self) -> BTreeMap<(Check, String), usize> {
        self.found
            .iter()
            .map(|(key, findings)| (key.clone(), findings.len()))
            .collect()
    }
}

/// Whether the file at `path` is a source of `crates/`, whose comments the rules govern.
fn source(path: &str) -> bool {
    path.starts_with("crates/") && (path.ends_with(".rs") || path.ends_with(".wesl"))
}

/// The comment lines of a source's `text`, each with its number from 1, without its marker.
fn comment_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().filter_map(|(at, line)| {
        let line = line.trim_start();
        ["//!", "///", "//"]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))
            .map(|body| (at + 1, body))
    })
}

/// The runs of consecutive comment lines of a source's `text` ([`comment_lines`]), each joined
/// into one text, its lines' bodies trimmed and parted by a space, so that a phrase broken over
/// two lines reads whole; with each line's number from 1 and the offset where its body starts.
pub(crate) fn comment_runs(text: &str) -> Vec<(String, Vec<(usize, usize)>)> {
    let mut runs: Vec<(String, Vec<(usize, usize)>)> = Vec::new();
    let mut last = 0;
    for (number, body) in comment_lines(text) {
        let body = body.trim();
        match runs.last_mut() {
            Some((joined, starts)) if number == last + 1 => {
                joined.push(' ');
                starts.push((number, joined.len()));
                joined.push_str(body);
            }
            _ => runs.push((body.to_owned(), vec![(number, 0)])),
        }
        last = number;
    }
    runs
}

/// The number of the line of a run of [`comment_runs`], given its `starts`, that holds the
/// offset `at` of its joined text.
pub(crate) fn line_at(starts: &[(usize, usize)], at: usize) -> usize {
    starts
        .iter()
        .rev()
        .find(|&&(_, start)| start <= at)
        .map_or(0, |&(number, _)| number)
}

/// Whether `c` may stand in a word, so that a number beside it is part of the word.
fn worded(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The addresses of the original's image in `text`: its hexadecimal numbers of six or seven
/// digits within [`IMAGE`], each as written and as its value.
pub(crate) fn addresses(text: &str) -> Vec<(&str, u32)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("0x").map(|at| from + at) {
        from = at + 2;
        if text[..at].chars().next_back().is_some_and(worded) {
            continue;
        }
        let digits = text[from..]
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(text.len() - from);
        let end = from + digits;
        if (6..=7).contains(&digits)
            && !text[end..].chars().next().is_some_and(worded)
            && let Ok(value) = u32::from_str_radix(&text[from..end], 16)
            && IMAGE.contains(&value)
        {
            found.push((&text[at..end], value));
        }
        from = end;
    }
    found
}

/// The phrasings of `line` that tell when or how a passage came to be: its dates (`YYYY-MM-DD`),
/// its "since #N", "before #N" and "until #N", and its [`READ_AGAIN`].
fn phrasings(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = line.as_bytes();
    for at in 0..bytes.len().saturating_sub(9) {
        let date = &bytes[at..at + 10];
        let digits = |range: std::ops::Range<usize>| date[range].iter().all(u8::is_ascii_digit);
        if date.starts_with(b"20")
            && digits(0..4)
            && date[4] == b'-'
            && digits(5..7)
            && date[7] == b'-'
            && digits(8..10)
            && (at == 0 || !bytes[at - 1].is_ascii_digit())
            && bytes.get(at + 10).is_none_or(|next| !next.is_ascii_digit())
        {
            found.push(String::from_utf8_lossy(date).into_owned());
        }
    }
    let lower = line.to_lowercase();
    for word in HISTORY {
        let mut from = 0;
        while let Some(at) = lower[from..].find(word).map(|at| from + at) {
            from = at + word.len();
            let alone = lower[..at].chars().next_back().is_none_or(|c| !worded(c));
            let digits = lower[from..]
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(lower.len() - from);
            if alone && digits > 0 {
                found.push(lower[at..from + digits].to_owned());
            }
        }
    }
    found.extend(lower.matches(READ_AGAIN).map(str::to_owned));
    found
}

/// Whether `line` of a note marks a claim **seen** and cites no run after one of its marks: an
/// entry of a journal (`docs/re/evidence/<file>.md, "…"`) or another note's heading or section
/// (`docs/re/<file>.md, "…"`, `docs/re/<file>.md §N`), on the mark's own line; a head of
/// [`SEEN_HEADS`] is none.
fn uncited_seen(line: &str) -> bool {
    if SEEN_HEADS.iter().any(|head| line.contains(head)) {
        return false;
    }
    SEEN.iter().any(|mark| {
        line.match_indices(mark)
            .any(|(at, _)| !cites_a_run(&line[at + mark.len()..]))
    })
}

/// The gaps that a comment's `text` tells without an issue, each as its offset in `text`: each
/// [`GAP`] in any case that is not [`crate::gaps::MARKER`] followed by a `#` before a digit.
fn unnumbered_gaps(text: &str) -> Vec<usize> {
    text.to_ascii_lowercase()
        .match_indices(&GAP.to_ascii_lowercase())
        .map(|(at, _)| at)
        .filter(|&at| {
            !text[at..]
                .strip_prefix(crate::gaps::MARKER)
                .and_then(|rest| rest.strip_prefix('#'))
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
        .collect()
}

/// Whether `line` of a note tells a gap of our game: [`GAP`] or [`GAME_GAP`], in any case,
/// outside its code spans.
fn tells_a_gap(line: &str) -> bool {
    let prose = line
        .split('`')
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    prose.contains(&GAP.to_ascii_lowercase()) || prose.contains(GAME_GAP)
}

/// Whether `text` cites a journal's entry or a note's heading or section.
fn cites_a_run(text: &str) -> bool {
    const NOTES: &str = "docs/re/";
    text.match_indices(NOTES).any(|(at, _)| {
        let rest = &text[at + NOTES.len()..];
        let (rest, journal) = match rest.strip_prefix("evidence/") {
            Some(rest) => (rest, true),
            None => (rest, false),
        };
        let Some(length) = rest.find(".md") else {
            return false;
        };
        let name = &rest[..length];
        let after = &rest[length + 3..];
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
            && (after.starts_with(", \"") || !journal && after.starts_with(" §"))
    })
}

/// The titles in quotes that `after`, the text after a document's name, cites: `, "A"`,
/// `, "A" and "B"`.
pub(crate) fn quoted(after: &str) -> Vec<&str> {
    let mut titles = Vec::new();
    let mut rest = after.strip_prefix(')').unwrap_or(after);
    loop {
        let next = rest.trim_start_matches([',', ' ']);
        let next = next
            .strip_prefix("and ")
            .or(next.strip_prefix("or "))
            .unwrap_or(next);
        let Some(titled) = next.strip_prefix('"') else {
            return titles;
        };
        let Some(length) = titled.find('"').filter(|&length| length <= 100) else {
            return titles;
        };
        titles.push(&titled[..length]);
        rest = &titled[length + 1..];
    }
}

/// The decisions' rows that `text` cites, each as its file's name and its title made
/// [`plain`]: `docs/decisions/fight.md, "Bosses and champions levelled when made"`.
pub(crate) fn cited_rows(text: &str) -> Vec<(String, String)> {
    const DECISIONS: &str = "docs/decisions/";
    let mut found = Vec::new();
    for (at, _) in text.match_indices(DECISIONS) {
        let rest = &text[at + DECISIONS.len()..];
        let Some(length) = rest.find(".md") else {
            continue;
        };
        let file = &rest[..length];
        if !file.chars().all(|c| worded(c) || c == '-') {
            continue;
        }
        for title in quoted(&rest[length + 3..]) {
            found.push((format!("{file}.md"), plain(title)));
        }
    }
    found
}

/// The rows' names of a table of `docs/decisions/`.
fn rows(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| "))
        .filter_map(|row| row.split(" |").next())
        .map(str::trim)
        .filter(|name| *name != "Decision")
        .collect()
}

/// The bytes of the header of the source `text` at `path`: its leading `//!` lines, a shader's
/// `//` lines.
fn header_bytes(path: &str, text: &str) -> usize {
    let marker = if path.ends_with(".rs") { "//!" } else { "//" };
    text.lines()
        .take_while(|line| line.starts_with(marker))
        .map(|line| line.len() + 1)
        .sum()
}

/// The debt of the checkout at `root`.
///
/// # Errors
///
/// A file that cannot be read.
pub fn findings(root: &Path) -> io::Result<Findings> {
    let all = files(root)?;
    let index = Index::read(root, &all)?;
    let mut found = Findings::default();
    let mut known = BTreeSet::new();
    for path in all
        .iter()
        .filter(|path| path.starts_with("docs/") && path.ends_with(".md"))
    {
        let text = fs::read_to_string(root.join(path))?;
        known.extend(addresses(&text).into_iter().map(|(_, value)| value));
    }
    let mut cited = BTreeSet::new();
    let mut tables = Vec::new();
    for path in &all {
        let code = source(path);
        let document = path.ends_with(".md");
        if !(code || document) || path == MAP {
            continue;
        }
        let text = fs::read_to_string(root.join(path))?;
        let flat = prose(path, &text);
        for code_path in code_paths(&flat) {
            if !index.resolves(&code_path) {
                found.add(Check::Path, path, format!("`{code_path}` names no item"));
            }
        }
        if code {
            // This crate's comments cite the rows as examples, not as the code that departs.
            if !path.starts_with("crates/opensacred-docs/") {
                cited.extend(cited_rows(&flat));
            }
            for (number, line) in comment_lines(&text) {
                for (written, value) in addresses(line) {
                    if !known.contains(&value) {
                        found.add(
                            Check::Address,
                            path,
                            format!("line {number}: `{written}` is in no document of docs/"),
                        );
                    }
                }
                for phrasing in phrasings(line) {
                    found.add(
                        Check::Phrasing,
                        path,
                        format!("line {number}: `{phrasing}`"),
                    );
                }
            }
            // This crate's comments name the marker itself, `Not followed (#N):`.
            if !path.starts_with("crates/opensacred-docs/") {
                for (joined, starts) in comment_runs(&text) {
                    for at in unnumbered_gaps(&joined) {
                        let number = line_at(&starts, at);
                        found.add(
                            Check::Gap,
                            path,
                            format!("line {number}: a gap that names no issue"),
                        );
                    }
                }
            }
            let bytes = header_bytes(path, &text);
            if mapped(path) && bytes > HEADER_BUDGET {
                found.add(Check::Header, path, format!("a header of {bytes} bytes"));
            }
            if path.ends_with(".rs") && text.len() > FILE_BUDGET {
                found.add(Check::Size, path, format!("{} bytes", text.len()));
            }
            continue;
        }
        let note = path.starts_with("docs/re/") && !path.starts_with("docs/re/evidence/");
        let table = path.starts_with("docs/decisions/") && !path.ends_with("/README.md");
        if table {
            tables.push((path.clone(), text.clone()));
        }
        if note || table {
            for (at, line) in text.lines().enumerate() {
                for phrasing in phrasings(line) {
                    found.add(
                        Check::Phrasing,
                        path,
                        format!("line {}: `{phrasing}`", at + 1),
                    );
                }
                let length = line.chars().count();
                if note && length > LINE_BUDGET && !line.starts_with(IMPLEMENTED) {
                    found.add(
                        Check::Line,
                        path,
                        format!("line {}: {length} characters", at + 1),
                    );
                }
                if note && uncited_seen(line) {
                    found.add(
                        Check::Seen,
                        path,
                        format!("line {}: a claim marked seen cites no run", at + 1),
                    );
                }
                if note && tells_a_gap(line) {
                    found.add(
                        Check::NoteGap,
                        path,
                        format!("line {}: tells a gap of the game", at + 1),
                    );
                }
            }
        }
    }
    for (path, text) in &tables {
        let file = path.rsplit('/').next().unwrap_or_default();
        for row in rows(text) {
            let name = plain(row);
            let cites = cited
                .iter()
                .any(|(cited_file, title)| cited_file == file && name.starts_with(title.as_str()));
            if !cites {
                found.add(Check::Row, path, format!("\"{row}\" is cited by no code"));
            }
        }
    }
    Ok(found)
}

/// The counts that [`BASELINE`] allows; none where it is not there.
///
/// # Errors
///
/// A baseline that cannot be read, or a line of it that is not a kind, a file and a count.
pub fn baseline(root: &Path) -> io::Result<BTreeMap<(Check, String), usize>> {
    let text = match fs::read_to_string(root.join(BASELINE)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error),
    };
    let mut counts = BTreeMap::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let mut words = line.split(' ');
        let (Some(check), Some(path), Some(count), None) =
            (words.next(), words.next(), words.next(), words.next())
        else {
            return Err(io::Error::other(format!(
                "{BASELINE}: `{line}` is not `kind file count`"
            )));
        };
        let check = Check::named(check)
            .ok_or_else(|| io::Error::other(format!("{BASELINE}: no kind `{check}`")))?;
        let count = count
            .parse()
            .map_err(|_| io::Error::other(format!("{BASELINE}: `{count}` is no count")))?;
        counts.insert((check, path.to_owned()), count);
    }
    Ok(counts)
}

/// [`BASELINE`]'s text for `counts`.
#[must_use]
pub fn baseline_text(counts: &BTreeMap<(Check, String), usize>) -> String {
    let mut text = String::from(
        "# The documents' debt that opensacred-docs' ratchets allow: a kind, a file, a count.\n\
         # Generated: UPDATE_DOCS_BASELINE=1 cargo nextest run -p opensacred-docs writes it from the tree while no kind's count grows.\n",
    );
    for check in Check::ALL {
        for ((kind, path), count) in counts {
            if *kind == check && *count > 0 {
                let _ = writeln!(text, "{} {path} {count}", check.name());
            }
        }
    }
    text
}

/// The total of a kind's counts.
fn total(counts: &BTreeMap<(Check, String), usize>, check: Check) -> usize {
    counts
        .iter()
        .filter(|((kind, _), _)| *kind == check)
        .map(|(_, count)| count)
        .sum()
}

/// The kinds whose whole count `found` raises above `kept`.
#[must_use]
pub fn grown(
    found: &BTreeMap<(Check, String), usize>,
    kept: &BTreeMap<(Check, String), usize>,
) -> Vec<Check> {
    Check::ALL
        .into_iter()
        .filter(|&check| total(found, check) > total(kept, check))
        .collect()
}

/// What breaks the ratchets: a file whose debt of a kind grew, with its findings, and the files
/// whose debt fell below the baseline, which must be lowered.
#[must_use]
pub fn broken_ratchets(
    findings: &Findings,
    kept: &BTreeMap<(Check, String), usize>,
) -> Vec<String> {
    const SHOWN: usize = 30;
    let counts = findings.counts();
    let mut broken = Vec::new();
    for (key, &count) in &counts {
        let allowed = kept.get(key).copied().unwrap_or_default();
        if count > allowed {
            let (check, path) = key;
            let mut message = format!(
                "{} {path}: {count} where {allowed} are allowed (AGENTS.md, \"Documentation\"):",
                check.name()
            );
            for finding in findings.found[key].iter().take(SHOWN) {
                let _ = write!(message, "\n  {finding}");
            }
            broken.push(message);
        }
    }
    let fallen: Vec<String> = kept
        .iter()
        .filter(|(key, allowed)| counts.get(key).copied().unwrap_or_default() < **allowed)
        .map(|((check, path), _)| format!("{} {path}", check.name()))
        .collect();
    if !fallen.is_empty() {
        broken.push(format!(
            "the debt fell in {} places ({}): run `{UPDATE}=1 cargo nextest run -p opensacred-docs` and commit {BASELINE}",
            fallen.len(),
            fallen.join(", ")
        ));
    }
    broken
}

/// Why a skill's `SKILL.md` frontmatter fails the Agent Skills requirements, or `None` when valid:
/// leading `---` YAML frontmatter with `name` matching `folder` (lowercase ASCII alphanumeric and
/// hyphens) and a non-empty `description`.
#[must_use]
pub fn skill_frontmatter_error(folder: &str, text: &str) -> Option<String> {
    let Some(rest) = text.strip_prefix("---\n") else {
        return Some("missing YAML frontmatter (`---`)".to_owned());
    };
    let Some(end) = rest.find("\n---").filter(|&at| {
        let after = &rest[at + "\n---".len()..];
        after.is_empty() || after.starts_with('\n')
    }) else {
        return Some("unterminated YAML frontmatter (`---`)".to_owned());
    };
    let block = &rest[..end];
    let mut name: Option<String> = None;
    let mut has_description = false;
    let lines: Vec<&str> = block.lines().collect();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if let Some(raw) = line.strip_prefix("name:") {
            let value = raw.trim().trim_matches(['"', '\'']).to_owned();
            name = Some(value);
            index += 1;
        } else if let Some(raw) = line.strip_prefix("description:") {
            let value = raw.trim();
            if matches!(value, ">" | ">-" | "|" | "|-") {
                index += 1;
                while index < lines.len()
                    && (lines[index].starts_with(' ')
                        || lines[index].starts_with('\t')
                        || lines[index].is_empty())
                {
                    if !lines[index].trim().is_empty() {
                        has_description = true;
                    }
                    index += 1;
                }
            } else {
                has_description = !value.trim_matches(['"', '\'']).is_empty();
                index += 1;
            }
        } else {
            index += 1;
        }
    }
    let Some(declared) = name else {
        return Some("frontmatter lacks `name`".to_owned());
    };
    let valid_name = !declared.is_empty()
        && declared
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !valid_name {
        return Some(format!(
            "frontmatter `name` ({declared:?}) must be lowercase ASCII letters, digits or hyphens"
        ));
    }
    if declared != folder {
        return Some(format!(
            "frontmatter `name` ({declared:?}) does not match folder `{folder}`"
        ));
    }
    if !has_description {
        return Some("frontmatter lacks a non-empty `description`".to_owned());
    }
    None
}

/// Checks every file under `.agents/skills/` and `.agents/roles/` against the uniform
/// [`AGENTS_BUDGET`] per-file cap and validates each skill's `SKILL.md` frontmatter.
///
/// # Errors
///
/// A file or directory that cannot be read.
pub fn agent_file_errors(root: &Path) -> io::Result<Vec<String>> {
    let mut errors = Vec::new();
    let mut skill_dirs = BTreeSet::new();
    let mut skill_entries = BTreeSet::new();
    for path in files(root)? {
        if !(path.starts_with(".agents/skills/") || path.starts_with(".agents/roles/")) {
            continue;
        }
        let full = root.join(&path);
        let size = fs::metadata(&full)?.len();
        if !usize::try_from(size).is_ok_and(|bytes| bytes <= AGENTS_BUDGET) {
            errors.push(format!(
                "{path} is {size} bytes, above the uniform agent file budget of {AGENTS_BUDGET}"
            ));
        }
        if let Some(rest) = path.strip_prefix(".agents/skills/")
            && let Some((folder, tail)) = rest.split_once('/')
        {
            skill_dirs.insert(folder.to_owned());
            if tail == "SKILL.md" {
                skill_entries.insert(folder.to_owned());
                let text = fs::read_to_string(&full)?;
                if let Some(problem) = skill_frontmatter_error(folder, &text) {
                    errors.push(format!("{path}: {problem}"));
                }
            }
        }
    }
    for folder in skill_dirs.difference(&skill_entries) {
        errors.push(format!(".agents/skills/{folder}/ lacks `SKILL.md`"));
    }
    Ok(errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::root;

    #[test]
    fn addresses_are_the_images_numbers() {
        let found: Vec<&str> = addresses(
            "`0x4DBC60`, +0x3FE, bit 0x80000000, 0x182EE44 and a0x4DBC60, 0x123456, 0x4DBC60z",
        )
        .into_iter()
        .map(|(written, _)| written)
        .collect();
        assert_eq!(found, ["0x4DBC60", "0x182EE44"]);
    }

    #[test]
    fn phrasings_tell_how_a_passage_came() {
        assert_eq!(
            phrasings("Read again 2026-10-23 for #510, since #2513, not before #N; 12026-10-230"),
            ["2026-10-23", "since #2513", "read again"]
        );
        assert!(phrasings("ever since #a, the 2026th").is_empty());
    }

    #[test]
    fn a_gap_names_its_issue() {
        assert!(unnumbered_gaps(" Not followed (#12): the hop.").is_empty());
        assert!(unnumbered_gaps(" Not followed (#12, #14): the hop and the fall.").is_empty());
        assert_eq!(
            unnumbered_gaps(" Not followed: the hop. Not followed yet: the fall."),
            [1, 24]
        );
        assert_eq!(
            unnumbered_gaps(" Not followed (#N): a placeholder.").len(),
            1
        );
        assert_eq!(
            unnumbered_gaps(" Not followed (by choice): the hop.").len(),
            1
        );
        assert!(unnumbered_gaps(" The hop, followed.").is_empty());
        assert_eq!(
            unnumbered_gaps(" The hop is not followed; NOT FOLLOWED: the fall."),
            [12, 26]
        );
        assert_eq!(unnumbered_gaps(" not followed (#12): the hop.").len(), 1);
    }

    #[test]
    fn a_notes_line_tells_a_gap_of_the_game_in_any_case_outside_its_code() {
        for told in [
            "- The hop (`0x401000`), not followed.",
            "Not followed (#12): the hop.",
            "The game does not hop.",
            "- Where the game does not hop, it falls.",
        ] {
            assert!(tells_a_gap(told), "{told}");
        }
        for not_told in [
            "- The hop (`0x401000`), not traced further.",
            "- The hop's `not followed` flag.",
            "- The hop, followed by the fall.",
        ] {
            assert!(!tells_a_gap(not_told), "{not_told}");
        }
    }

    #[test]
    fn a_gap_broken_over_two_comment_lines_is_read_whole() {
        let text = "fn a() {}\n    // The hop. Not\n    // followed: the fall.\n/// Not followed\n\
            /// (#12): the leap.\n\n// Not followed: the rest.\n";
        let gaps: Vec<_> = comment_runs(text)
            .iter()
            .flat_map(|(joined, starts)| {
                unnumbered_gaps(joined)
                    .into_iter()
                    .map(|at| line_at(starts, at))
            })
            .collect();
        assert_eq!(gaps, [2, 7]);
    }

    #[test]
    fn a_run_of_comment_lines_is_joined_with_its_lines_starts() {
        let runs = comment_runs("//! A\n//! b.\nfn a() {}\n    // c\n");
        assert_eq!(
            runs,
            [
                ("A b.".to_owned(), vec![(1, 0), (2, 2)]),
                ("c".to_owned(), vec![(4, 0)]),
            ]
        );
        assert_eq!(line_at(&runs[0].1, 0), 1);
        assert_eq!(line_at(&runs[0].1, 1), 1);
        assert_eq!(line_at(&runs[0].1, 2), 2);
    }

    #[test]
    fn a_seen_mark_cites_its_run_after_it_on_its_line() {
        for cited in [
            "A (**seen**: docs/re/evidence/fight.md, \"Melee: the outlaws\").",
            "**Seen**, a thief dropped it (docs/re/movement.md, \"The straight way\").",
            "Its pace (**seen**, docs/re/inventory.md §7).",
            "The heads: (**seen** where marked), (**seen** where said).",
            "Read in Ghidra (**confirmed** by code).",
        ] {
            assert!(!uncited_seen(cited), "{cited}");
        }
        for uncited in [
            "A strike (**seen** in a probe).",
            "Cited before (docs/re/evidence/fight.md, \"A\"), then **seen** again.",
            "**Seen** in docs/re/evidence/fight.md alone, no heading.",
            "**seen** under docs/re/evidence/fight.md §2, a journal's section.",
            "One cited (**seen**: docs/re/ai.md, \"A\") and one not, **Seen** after it.",
            "**seen** by docs/re/Fight.md, \"A\", no note's name.",
        ] {
            assert!(uncited_seen(uncited), "{uncited}");
        }
    }

    #[test]
    fn rows_and_their_citations() {
        assert_eq!(
            rows(
                "| Decision | Ours |\n|---|---|\n| Bosses levelled | text |\n| `Doors` met | x |\n"
            ),
            ["Bosses levelled", "`Doors` met"]
        );
        assert_eq!(
            cited_rows(
                "see docs/decisions/fight.md, \"Bosses\" and \"`Doors`\"; docs/decisions/<file>.md"
            ),
            [
                ("fight.md".to_owned(), "bosses".to_owned()),
                ("fight.md".to_owned(), "doors".to_owned())
            ]
        );
        // Broken at its slash over two comment lines, it is read whole.
        assert_eq!(
            cited_rows(&crate::prose(
                "a.rs",
                "// docs/decisions/\n// arts.md, \"Banished run away\".\n"
            )),
            [("arts.md".to_owned(), "banished run away".to_owned())]
        );
    }

    #[test]
    fn a_ratchet_holds_both_ways() {
        let mut findings = Findings::default();
        findings.add(Check::Phrasing, "a.rs", "line 1: `2026-10-20`".to_owned());
        findings.add(Check::Phrasing, "a.rs", "line 2: `since #1`".to_owned());
        let mut kept = BTreeMap::new();
        kept.insert((Check::Phrasing, "a.rs".to_owned()), 2);
        assert!(broken_ratchets(&findings, &kept).is_empty());
        kept.insert((Check::Phrasing, "a.rs".to_owned()), 1);
        let broken = broken_ratchets(&findings, &kept);
        assert!(
            broken.len() == 1 && broken[0].contains("line 2: `since #1`"),
            "{broken:?}"
        );
        kept.insert((Check::Phrasing, "a.rs".to_owned()), 3);
        kept.insert((Check::Size, "b.rs".to_owned()), 1);
        let broken = broken_ratchets(&findings, &kept);
        assert!(
            broken.len() == 1 && broken[0].contains("2 places"),
            "{broken:?}"
        );
        assert_eq!(grown(&findings.counts(), &kept), []);
        let text = baseline_text(&findings.counts());
        assert!(text.ends_with("phrasing a.rs 2\n"), "{text}");
    }

    /// No kind of the documents' debt grows, and what was paid is taken off [`BASELINE`].
    /// `UPDATE_DOCS_BASELINE=1` writes the baseline while no kind's whole count grows.
    #[test]
    fn the_documents_debt_does_not_grow() {
        let root = root();
        let findings = findings(&root).unwrap();
        let mut kept = baseline(&root).unwrap();
        if std::env::var_os(UPDATE).is_some() {
            let grown = grown(&findings.counts(), &kept);
            assert!(
                grown.is_empty() || kept.is_empty(),
                "the debt grew in {grown:?}: the baseline is not raised by {UPDATE}"
            );
            fs::write(root.join(BASELINE), baseline_text(&findings.counts())).unwrap();
            kept = baseline(&root).unwrap();
        }
        let broken = broken_ratchets(&findings, &kept);
        assert!(broken.is_empty(), "{}", broken.join("\n"));
    }

    /// `AGENTS.md` and `README.md` stay within their budgets.
    #[test]
    fn the_rules_and_the_readme_keep_their_budgets() {
        for (name, budget) in [("AGENTS.md", AGENTS_BUDGET), ("README.md", README_BUDGET)] {
            let size = fs::metadata(root().join(name)).unwrap().len();
            assert!(
                usize::try_from(size).unwrap() <= budget,
                "{name} is {size} bytes, above its budget of {budget}"
            );
        }
    }

    #[test]
    fn a_skill_frontmatter_requires_matching_name_and_description() {
        assert_eq!(
            skill_frontmatter_error("pr", "---\nname: pr\ndescription: Steps.\n---\n# PR\n"),
            None
        );
        assert_eq!(
            skill_frontmatter_error(
                "my-skill",
                "---\nname: my-skill\ndescription: >-\n  Multi-line.\n---\n# Body\n"
            ),
            None
        );
        assert!(
            skill_frontmatter_error("pr", "---\nname: other\ndescription: Steps.\n---\n").is_some()
        );
        assert!(skill_frontmatter_error("pr", "---\nname: pr\ndescription: \n---\n").is_some());
        assert!(
            skill_frontmatter_error("pr", "---\nname: PR\ndescription: Steps.\n---\n").is_some()
        );
        assert!(skill_frontmatter_error("pr", "# No frontmatter\n").is_some());
        assert!(skill_frontmatter_error("pr", "---\nname: pr\ndescription: Steps.\n").is_some());
        assert!(skill_frontmatter_error("pr", "---\ndescription: Steps.\n---\n").is_some());
    }

    /// Every file under `.agents/skills/` and `.agents/roles/` keeps the uniform
    /// [`AGENTS_BUDGET`] per-file cap, and every skill has valid `SKILL.md` frontmatter.
    #[test]
    fn the_agent_skills_and_roles_keep_their_format_and_budget() {
        let errors = agent_file_errors(&root()).unwrap();
        assert!(
            errors.is_empty(),
            "agent skill/role errors:\n{}",
            errors.join("\n")
        );
    }
}
