//! The impact list of a diff, both ways: for the code it changes, the documents' and the comments'
//! passages that cite the items changed, the notes and rows those items cite, and the notes' lines
//! of the addresses they follow; for the notes and the decisions' rows it changes, the code that
//! names the changed lines' addresses or cites their sections and rows. [`impact`] lists them for
//! the [`Change`]s that [`parse`] reads from a diff (docs/03 §3.4).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use crate::checks::{addresses, quoted};
use crate::index::{braces, code_paths, module_path, unexposed};
use crate::{lead, plain};

/// The most places listed for one finding; the rest are counted.
const SHOWN: usize = 12;

/// The most characters of a heading shown beside a place.
const HEADING: usize = 80;

/// The words that begin an item's declaration, after its visibility and its qualifiers.
const KINDS: [&str; 11] = [
    "fn",
    "struct",
    "enum",
    "trait",
    "type",
    "const",
    "static",
    "mod",
    "union",
    "impl",
    "macro_rules!",
];

/// The documents whose sections and rows the code cites by title.
const CITED: [&str; 2] = ["docs/re/", "docs/decisions/"];

/// A line that a diff changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    /// Its number in the file after the diff, from 1; a removed line's is that of the line it
    /// stood after, 0 at the file's start.
    pub line: usize,
    /// Its text.
    pub text: String,
    /// Whether the diff adds it, rather than removes it.
    pub added: bool,
}

/// A file that a diff changes, and its changed lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Its path from the checkout's root: after the diff, or before it for a file removed.
    pub path: String,
    /// Its lines added and removed.
    pub lines: Vec<Changed>,
}

/// The first line and the count of a hunk's range, `+12,3` or `-7`: the line after which its
/// removals stood where it has no lines of its own.
fn range(text: Option<&str>) -> usize {
    let text = text.unwrap_or_default().trim_start_matches(['-', '+']);
    let (first, count) = text.split_once(',').unwrap_or((text, "1"));
    let first = first.parse().unwrap_or(0);
    if count == "0" { first + 1 } else { first }
}

/// The changes of a unified `diff`, as `git diff` writes it, with any context.
#[must_use]
pub fn parse(diff: &str) -> Vec<Change> {
    let mut changes: Vec<Change> = Vec::new();
    let mut header = false;
    let mut before = String::new();
    let mut new = 0;
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            header = true;
            before.clear();
            continue;
        }
        if header {
            if let Some(path) = line.strip_prefix("--- ") {
                before = path.strip_prefix("a/").unwrap_or(path).to_owned();
            } else if let Some(path) = line.strip_prefix("+++ ") {
                let path = match path.strip_prefix("b/") {
                    Some(after) => after.to_owned(),
                    None => before.clone(),
                };
                changes.push(Change {
                    path,
                    lines: Vec::new(),
                });
            } else if let Some(hunk) = line.strip_prefix("@@ ") {
                header = false;
                new = range(hunk.split(' ').nth(1));
            }
            continue;
        }
        let Some(change) = changes.last_mut() else {
            continue;
        };
        if let Some(hunk) = line.strip_prefix("@@ ") {
            new = range(hunk.split(' ').nth(1));
        } else if let Some(text) = line.strip_prefix('+') {
            change.lines.push(Changed {
                line: new,
                text: text.to_owned(),
                added: true,
            });
            new += 1;
        } else if let Some(text) = line.strip_prefix('-') {
            change.lines.push(Changed {
                line: new.saturating_sub(1),
                text: text.to_owned(),
                added: false,
            });
        } else if line.starts_with(' ') {
            new += 1;
        }
    }
    changes
}

/// An item of a Rust source and its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Item {
    /// Its name; an `impl`'s is its type's.
    name: String,
    /// The type whose `impl` or trait holds it.
    owner: Option<String>,
    /// Whether it is an `impl`, a trait or a `mod`, which holds items.
    holder: bool,
    /// Its first line, its docs and attributes included, from 1.
    start: usize,
    /// The line of its keyword.
    declared: usize,
    /// Its last line.
    end: usize,
}

/// The first identifier of `text`, a raw one's `r#` left out.
fn first_identifier(text: &str) -> Option<String> {
    let text = text.trim_start();
    let text = text.strip_prefix("r#").unwrap_or(text);
    let length = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(text.len());
    (length > 0).then(|| text[..length].to_owned())
}

/// The type that an `impl` line names, after its `for` if it has one: `impl<T> Trait for a::Type<T> {`
/// gives `Type`.
fn implemented_type(rest: &str) -> Option<String> {
    let mut rest = rest.trim_start();
    if rest.starts_with('<') {
        let mut depth = 0;
        let mut end = 0;
        for (at, c) in rest.char_indices() {
            match c {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                end = at + 1;
                break;
            }
        }
        rest = &rest[end..];
    }
    let target = rest.split(['{']).next().unwrap_or_default();
    let target = target.split(" where").next().unwrap_or_default();
    let target = target.rsplit(" for ").next().unwrap_or_default();
    let target = target.split('<').next().unwrap_or_default().trim();
    let target = target
        .trim_start_matches(['&', '!'])
        .trim_start_matches("dyn ");
    first_identifier(target.rsplit("::").next().unwrap_or_default())
}

/// The kind and the name of the item that `line` declares, if it declares one.
fn declaration(line: &str) -> Option<(&'static str, String)> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") {
        return None;
    }
    let mut rest = unexposed(trimmed);
    for qualifier in ["default ", "async ", "unsafe ", "extern \"C\" ", "extern "] {
        rest = rest.strip_prefix(qualifier).unwrap_or(rest);
    }
    if let Some(after) = rest.strip_prefix("const fn ") {
        return first_identifier(after).map(|name| ("fn", name));
    }
    let kind = KINDS.iter().copied().find(|kind| {
        rest.strip_prefix(kind)
            .is_some_and(|after| after.starts_with([' ', '<']))
    })?;
    let after = &rest[kind.len()..];
    let name = if kind == "impl" {
        implemented_type(after)?
    } else {
        first_identifier(after)?
    };
    Some((kind, name))
}

/// The last line of the item declared at `from` (from 0) of `lines`: where its braces close, or
/// the `;` that ends it.
fn end(lines: &[&str], from: usize, kind: &str) -> usize {
    let value = matches!(kind, "const" | "static" | "type");
    let mut depth = 0;
    let mut opened = false;
    let mut in_string = false;
    for (at, line) in lines.iter().enumerate().skip(from) {
        let (opens, closes) = braces(line, &mut in_string);
        depth += opens - closes;
        opened |= opens > 0;
        let ended = !in_string && line.trim_end().ends_with(';') && depth <= 0;
        if (value && ended) || (!value && ((opened && depth <= 0) || (!opened && ended))) {
            return at;
        }
    }
    lines.len().saturating_sub(1)
}

/// The items of a Rust source's `text`, in the order they begin.
fn items(text: &str) -> Vec<Item> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found: Vec<(Item, &str)> = Vec::new();
    let mut in_string = false;
    for (at, line) in lines.iter().enumerate() {
        // A line inside a string that runs on over lines declares nothing.
        let quoted = in_string;
        braces(line, &mut in_string);
        let Some((kind, name)) = declaration(line).filter(|_| !quoted) else {
            continue;
        };
        let mut start = at;
        while start > 0 {
            let above = lines[start - 1].trim_start();
            let attached = above.starts_with("///")
                || above.starts_with("#[")
                || (above.starts_with("//") && !above.starts_with("//!"));
            if !attached {
                break;
            }
            start -= 1;
        }
        found.push((
            Item {
                name,
                owner: None,
                holder: matches!(kind, "impl" | "trait" | "mod"),
                start: start + 1,
                declared: at + 1,
                end: end(&lines, at, kind) + 1,
            },
            kind,
        ));
    }
    let owners: Vec<(usize, usize, String)> = found
        .iter()
        .filter(|(_, kind)| matches!(*kind, "impl" | "trait"))
        .map(|(item, _)| (item.declared, item.end, item.name.clone()))
        .collect();
    found
        .into_iter()
        .map(|(mut item, _)| {
            item.owner = owners
                .iter()
                .filter(|(from, to, _)| *from < item.declared && item.declared <= *to)
                .max_by_key(|(from, ..)| *from)
                .map(|(.., name)| name.clone());
            item
        })
        .collect()
}

/// The item that holds `line` of a source: the innermost that is not an `impl`, a trait or a
/// `mod`, else the innermost of those.
fn holding(items: &[Item], line: usize) -> Option<&Item> {
    let holds = |item: &&Item| item.start <= line && line <= item.end;
    items
        .iter()
        .filter(holds)
        .filter(|item| !item.holder)
        .max_by_key(|item| item.start)
        .or_else(|| items.iter().filter(holds).max_by_key(|item| item.start))
}

/// The path by which documents and comments name `item` of the module `module`: `fight::strike`,
/// `Mind::pursue` for a method.
fn named(module: &[String], item: &Item) -> String {
    match &item.owner {
        Some(owner) if *owner != item.name => format!("{owner}::{}", item.name),
        _ => {
            let last = module.last().map_or("", String::as_str);
            format!("{last}::{}", item.name)
        }
    }
}

/// A place in the checkout: a file and a line from 1.
type Place = (String, usize);

/// What the checkout's documents and sources offer to the lists.
#[derive(Default)]
struct Tree {
    /// Each code path that a document or a comment names, by each of its endings of two segments
    /// or more, with the places that name it.
    paths: BTreeMap<String, Vec<Place>>,
    /// The lines of the notes (`docs/re/`, `docs/02-data-formats.md`) that hold an address, by
    /// its value.
    noted: BTreeMap<u32, Vec<Place>>,
    /// The lines of the sources that name an address, by its value.
    coded: BTreeMap<u32, Vec<Place>>,
    /// The sources' citations of a note's section or a decision's row, by the document and the
    /// title made [`plain`].
    cited: BTreeMap<(String, String), Vec<Place>>,
    /// The titles that a citation of each of the [`CITED`] documents may name, made [`plain`]:
    /// its headings', with their numbers and without, its paragraphs' bold words and its rows'.
    titles: BTreeMap<String, BTreeSet<String>>,
    /// The text of every document and source, by its path.
    texts: BTreeMap<String, String>,
}

/// Whether the file at `path` is a note of the original.
fn note(path: &str) -> bool {
    (path.starts_with("docs/re/") || path == "docs/02-data-formats.md") && path.ends_with(".md")
}

/// The titles that `text` cites in each of the [`CITED`] documents by a name that begins before
/// `within`, each as its document's path and the title as written.
fn citations(text: &str, within: usize) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for prefix in CITED {
        for (at, _) in text.match_indices(prefix).filter(|(at, _)| *at < within) {
            let rest = &text[at..];
            let Some(length) = rest.find(".md") else {
                continue;
            };
            let document = &rest[..length + 3];
            if !document[prefix.len()..]
                .trim_end_matches(".md")
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/'))
            {
                continue;
            }
            for title in quoted(&rest[length + 3..]) {
                found.push((document.to_owned(), title.to_owned()));
            }
        }
    }
    found
}

/// The heading of a document's `line`, its `#`s left out, if it is one.
fn heading_of(line: &str) -> Option<&str> {
    line.strip_prefix('#')
        .map(|heading| heading.trim_start_matches('#').trim())
}

/// A heading's titles: itself, and without its number where it has one (`3.4 The price`).
fn heading_titles(heading: &str) -> Vec<&str> {
    let mut found = vec![heading];
    if let Some((number, bare)) = heading.split_once(' ')
        && number
            .trim_end_matches('.')
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.')
    {
        found.push(bare);
    }
    found
}

/// The titles that a citation of the document `text` may name, made [`plain`].
fn titles(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in text.lines() {
        if let Some(heading) = heading_of(line) {
            found.extend(heading_titles(heading).into_iter().map(plain));
        } else if let Some(row) = line.strip_prefix("| ") {
            if let Some((name, _)) = row.split_once(" |") {
                found.insert(plain(name));
            }
        } else if let Some(lead) = lead(line) {
            found.insert(plain(lead));
        }
    }
    found
}

impl Tree {
    /// Whether a citation of `cited` in the document at `path` names the passage of `title`: the
    /// title itself, or its beginning where no title of the document is the citation whole.
    fn names(&self, path: &str, cited: &str, title: &str) -> bool {
        cited == title
            || (!cited.is_empty()
                && title.starts_with(cited)
                && !self
                    .titles
                    .get(path)
                    .is_some_and(|titles| titles.contains(cited)))
    }

    fn read(root: &Path, all: &[String]) -> io::Result<Self> {
        let mut tree = Self::default();
        for path in all {
            let document = path.starts_with("docs/") && path.ends_with(".md");
            let source = path.starts_with("crates/") && path.ends_with(".rs");
            if !(document || source || path == "PLAN.md") {
                continue;
            }
            let text = fs::read_to_string(root.join(path))?;
            // A comment's body, its marker left out, by its line: a citation may run on to the next.
            let bodies: Vec<Option<&str>> = text
                .lines()
                .map(|line| {
                    let line = line.trim_start();
                    ["//!", "///", "//"]
                        .iter()
                        .find_map(|marker| line.strip_prefix(marker))
                        .map(str::trim)
                })
                .collect();
            for (at, line) in text.lines().enumerate() {
                let place = (path.clone(), at + 1);
                let comment = line.trim_start().starts_with("//");
                if !source || comment {
                    for cited in code_paths(line) {
                        let segments: Vec<&str> = cited.split("::").collect();
                        for from in 0..segments.len().saturating_sub(1) {
                            let ending = segments[from..].join("::");
                            tree.paths.entry(ending).or_default().push(place.clone());
                        }
                    }
                }
                if note(path) {
                    for (_, value) in addresses(line) {
                        tree.noted.entry(value).or_default().push(place.clone());
                    }
                }
                if source {
                    for (_, value) in addresses(line) {
                        tree.coded.entry(value).or_default().push(place.clone());
                    }
                    if let Some(body) = bodies[at] {
                        let next = bodies.get(at + 1).copied().flatten().unwrap_or_default();
                        let space = if crate::joins(body) { "" } else { " " };
                        let joined = format!("{body}{space}{next}");
                        for (document, title) in citations(&joined, body.len()) {
                            let cited = (document, plain(&title));
                            tree.cited.entry(cited).or_default().push(place.clone());
                        }
                    }
                }
            }
            if CITED.iter().any(|prefix| path.starts_with(prefix)) {
                tree.titles.insert(path.clone(), titles(&text));
            }
            tree.texts.insert(path.clone(), text);
        }
        for places in tree
            .paths
            .values_mut()
            .chain(tree.noted.values_mut())
            .chain(tree.coded.values_mut())
            .chain(tree.cited.values_mut())
        {
            places.dedup();
        }
        Ok(tree)
    }

    /// The titles of the passage of the document at `path` that holds `line`: its heading's,
    /// with its number and without, and the bold words that begin its paragraph.
    fn passage(&self, path: &str, line: usize) -> Vec<String> {
        let Some(text) = self.texts.get(path) else {
            return Vec::new();
        };
        let lines: Vec<&str> = text.lines().collect();
        let mut titles = Vec::new();
        let upto = line.min(lines.len());
        for above in lines[..upto].iter().rev() {
            if above.trim().is_empty() {
                break;
            }
            if let Some(lead) = lead(above) {
                titles.push(lead.to_owned());
                break;
            }
        }
        if let Some(heading) = lines[..upto]
            .iter()
            .rev()
            .find_map(|above| heading_of(above))
        {
            titles.extend(heading_titles(heading).into_iter().map(str::to_owned));
        }
        titles
    }

    /// The heading over `line` of the document at `path`, for a place's label.
    fn heading(&self, path: &str, line: usize) -> Option<String> {
        let text = self.texts.get(path)?;
        let lines: Vec<&str> = text.lines().collect();
        let heading = lines[..line.min(lines.len())]
            .iter()
            .rev()
            .find_map(|above| heading_of(above))?;
        Some(match heading.char_indices().nth(HEADING) {
            Some((at, _)) => format!("{}…", &heading[..at]),
            None => heading.to_owned(),
        })
    }
}

/// `places` as a list's text, `path:line` each, at most [`SHOWN`] of them and the rest counted.
fn listed(places: &[Place], tree: &Tree, headed: bool) -> String {
    let mut shown: Vec<String> = places
        .iter()
        .take(SHOWN)
        .map(|(path, line)| {
            let heading = headed
                .then(|| tree.heading(path, *line))
                .flatten()
                .map(|heading| format!(" (\"{heading}\")"))
                .unwrap_or_default();
            format!("{path}:{line}{heading}")
        })
        .collect();
    if places.len() > SHOWN {
        shown.push(format!("and {} more", places.len() - SHOWN));
    }
    shown.join(", ")
}

/// The code's side of the list: for each item that `change` of a source changes, what cites it,
/// what it cites, and the notes' lines of the addresses it follows.
fn code_side(change: &Change, tree: &Tree, out: &mut String) {
    let Some(module) = module_path(&change.path) else {
        return;
    };
    let Some(text) = tree.texts.get(&change.path) else {
        return;
    };
    let found = items(text);
    let lines: Vec<&str> = text.lines().collect();
    let changed: BTreeSet<usize> = change
        .lines
        .iter()
        .filter_map(|changed| holding(&found, changed.line.max(1)))
        .map(|item| item.start)
        .collect();
    for item in found.iter().filter(|item| changed.contains(&item.start)) {
        let name = named(&module, item);
        let span = item.start..=item.end;
        let citing: Vec<Place> = tree
            .paths
            .get(&name)
            .into_iter()
            .flatten()
            .filter(|(path, line)| *path != change.path || !span.contains(line))
            .cloned()
            .collect();
        let body = lines[item.start - 1..item.end.min(lines.len())].join("\n");
        let prose = crate::prose(&change.path, &body);
        let cites: BTreeSet<String> = citations(&prose, prose.len())
            .into_iter()
            .map(|(document, title)| format!("{document}, \"{title}\""))
            .collect();
        let mut follows: Vec<(String, Vec<Place>)> = Vec::new();
        let mut seen = BTreeSet::new();
        for (written, value) in addresses(&body) {
            if seen.insert(value) {
                let places = tree.noted.get(&value).cloned().unwrap_or_default();
                follows.push((written.to_owned(), places));
            }
        }
        if citing.is_empty() && cites.is_empty() && follows.is_empty() {
            continue;
        }
        let _ = writeln!(
            out,
            "\n### {}:{}–{} `{name}`\n",
            change.path, item.start, item.end
        );
        if !citing.is_empty() {
            let _ = writeln!(out, "- named by {}", listed(&citing, tree, false));
        }
        for cited in &cites {
            let _ = writeln!(out, "- cites {cited}");
        }
        for (written, places) in &follows {
            if places.is_empty() {
                let _ = writeln!(out, "- follows `{written}`, which no note holds");
            } else {
                let _ = writeln!(out, "- follows `{written}`: {}", listed(places, tree, true));
            }
        }
    }
}

/// The notes' side of the list: for each changed line of a note or a decisions' table, the code
/// that names its addresses or cites its passage or row.
fn note_side(change: &Change, tree: &Tree, out: &mut String) {
    let decisions = change.path.starts_with("docs/decisions/") && change.path.ends_with(".md");
    if !(note(&change.path) || decisions) {
        return;
    }
    let mut found: BTreeMap<String, BTreeSet<Place>> = BTreeMap::new();
    for changed in &change.lines {
        for (written, value) in addresses(&changed.text) {
            for place in tree.coded.get(&value).into_iter().flatten() {
                found
                    .entry(format!("`{written}`"))
                    .or_default()
                    .insert(place.clone());
            }
        }
        let titles = if decisions {
            changed
                .text
                .strip_prefix("| ")
                .and_then(|row| row.split(" |").next())
                .map(|name| vec![name.trim().to_owned()])
                .unwrap_or_default()
        } else {
            tree.passage(&change.path, changed.line.max(1))
        };
        for title in titles {
            let title = plain(&title);
            for ((document, cited), places) in &tree.cited {
                if *document == change.path && tree.names(document, cited, &title) {
                    found
                        .entry(format!("\"{cited}\""))
                        .or_default()
                        .extend(places.iter().cloned());
                }
            }
        }
    }
    if found.is_empty() {
        return;
    }
    let _ = writeln!(out, "\n### {}\n", change.path);
    for (what, places) in found {
        let places: Vec<Place> = places.into_iter().collect();
        let labelled: Vec<String> = places
            .iter()
            .take(SHOWN)
            .map(|(path, line)| {
                let item = tree
                    .texts
                    .get(path)
                    .and_then(|text| {
                        let module = module_path(path)?;
                        let found = items(text);
                        holding(&found, *line).map(|item| format!(" `{}`", named(&module, item)))
                    })
                    .unwrap_or_default();
                format!("{path}:{line}{item}")
            })
            .collect();
        let more = places
            .len()
            .checked_sub(SHOWN)
            .filter(|more| *more > 0)
            .map(|more| format!(", and {more} more"))
            .unwrap_or_default();
        let _ = writeln!(out, "- {what}: {}{more}", labelled.join(", "));
    }
}

/// The impact list of `changes` in the checkout at `root`: the code changed with what tells of
/// it, then the notes and rows changed with the code built on them.
///
/// # Errors
///
/// A file of the checkout that cannot be read.
pub fn impact(root: &Path, changes: &[Change]) -> io::Result<String> {
    let all = crate::files(root)?;
    let tree = Tree::read(root, &all)?;
    let mut code = String::new();
    let mut notes = String::new();
    for change in changes {
        code_side(change, &tree, &mut code);
        note_side(change, &tree, &mut notes);
    }
    let mut out = String::from("# The impact list of the diff\n");
    out.push_str("\n## The code changed: what names it, what it cites, what it follows\n");
    out.push_str(if code.is_empty() {
        "\nNothing.\n"
    } else {
        &code
    });
    out.push_str("\n## The notes and rows changed: the code built on them\n");
    out.push_str(if notes.is_empty() {
        "\nNothing.\n"
    } else {
        &notes
    });
    Ok(out)
}

#[cfg(test)]
mod tests;
