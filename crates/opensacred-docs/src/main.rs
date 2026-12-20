//! `opensacred-docs`' command: `report` prints what an audit of the documents and the code
//! targets ([`opensacred_docs::report`]), `impact` the impact list of the work tree's diff against
//! a base, or of a diff's file ([`opensacred_docs::impact`]), `seen` moves a note's passages into
//! its evidence journal ([`opensacred_docs::evidence`]), `preserved` prints what the work tree's
//! change to the documents lost and added against a base ([`opensacred_docs::preserved`]), and
//! `gaps` fails while the tree keeps a gap marker of an issue that a text closes
//! ([`opensacred_docs::gaps`]), and `audit` ranks the subsystems by their churn since their last
//! audit or writes a subsystem's slices with their anchored code ([`opensacred_docs::audit`]).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read as _};
use std::path::Path;
use std::process::{Command, ExitCode};

use opensacred_docs::audit::{
    Churn, EMPTY_TREE, SLICE, Slice, as_change, audited, changed_lines, headings, ranked, slices,
    subsystems,
};
use opensacred_docs::evidence::{Passage, journal_path, move_passages};
use opensacred_docs::gaps::{closed, markers};
use opensacred_docs::impact::{Change, impact, parse};
use opensacred_docs::implemented::citing;
use opensacred_docs::preserved::{KEPT, Side, group, members, preserved};

/// The usage, printed on a wrong command.
const USAGE: &str = "usage: cargo run -p opensacred-docs -- report
       cargo run -p opensacred-docs -- impact [BASE | --diff FILE]           (BASE: origin/main)
       cargo run -p opensacred-docs -- seen NOTE LINE[-LINE][=HEADING]...   (NOTE: docs/re/<subsystem>.md)
       cargo run -p opensacred-docs -- preserved [BASE]                     (BASE: origin/main)
       cargo run -p opensacred-docs -- gaps [FILE]                          (FILE: a pull request's title and body, else the input)
       cargo run -p opensacred-docs -- audit                                (the subsystems ranked by their churn since their last audit)
       cargo run -p opensacred-docs -- audit SUBSYSTEM DIR [BYTES]          (its slices and their anchored code written into DIR)";

/// The output of `git` with `args` in the checkout, or what failed.
fn git(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(opensacred_docs::root())
        .args(args)
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|error| format!("git {}: {error}", args.join(" ")))
}

/// The diff that `impact`'s arguments name: a file's, or the work tree's against the merge base of
/// the base and `HEAD`.
fn diff(arguments: &[String]) -> Result<String, String> {
    if let [flag, file] = arguments
        && flag == "--diff"
    {
        return fs::read_to_string(file).map_err(|error| format!("{file}: {error}"));
    }
    let base = arguments.first().map_or("origin/main", String::as_str);
    let merge_base = git(&["merge-base", base, "HEAD"])?;
    git(&[
        "diff",
        "--no-color",
        "--no-renames",
        "--no-ext-diff",
        "--unified=0",
        merge_base.trim(),
    ])
}

/// The text of the file at `path` of the checkout, empty where there is none.
fn read(path: &str) -> Result<String, String> {
    match fs::read_to_string(opensacred_docs::root().join(path)) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("{path}: {error}")),
    }
}

/// `seen`: the passages that `arguments` name moved from their note into its journal, the
/// entries' headings printed.
fn seen(arguments: &[String]) -> Result<String, String> {
    let [note, passages @ ..] = arguments else {
        return Err(USAGE.to_owned());
    };
    if passages.is_empty() {
        return Err(USAGE.to_owned());
    }
    let passages = passages
        .iter()
        .map(|argument| Passage::parse(argument))
        .collect::<Result<Vec<_>, _>>()?;
    let journal = journal_path(note).ok_or_else(|| format!("{note} is not a note of docs/re/"))?;
    let root = opensacred_docs::root();
    let text = fs::read_to_string(root.join(note)).map_err(|error| format!("{note}: {error}"))?;
    let existing = read(&journal)?;
    let moved = move_passages(
        note,
        &text,
        (!existing.is_empty()).then_some(existing.as_str()),
        &passages,
    )?;
    fs::write(root.join(&journal), &moved.journal)
        .map_err(|error| format!("{journal}: {error}"))?;
    fs::write(root.join(note), &moved.note).map_err(|error| format!("{note}: {error}"))?;
    Ok(moved
        .headings
        .iter()
        .map(|heading| format!("{journal}, \"{heading}\"\n"))
        .collect())
}

/// `preserved`: the check of the documents of [`KEPT`] that the work tree changes against the
/// merge base of `HEAD` and the base that `arguments` name.
fn check(arguments: &[String]) -> Result<String, String> {
    let base = arguments.first().map_or("origin/main", String::as_str);
    let merge_base = git(&["merge-base", base, "HEAD"])?;
    let merge_base = merge_base.trim();
    let changed = git(&[
        "diff",
        "--name-only",
        "--no-renames",
        merge_base,
        "--",
        "docs/",
    ])?;
    let untracked = git(&["ls-files", "--others", "--exclude-standard", "--", "docs/"])?;
    let paths: BTreeSet<String> = changed
        .lines()
        .chain(untracked.lines())
        .filter(|path| path.ends_with(".md") && KEPT.iter().any(|kept| path.starts_with(kept)))
        .flat_map(|path| members(&group(path)))
        .collect();
    let mut sides = Vec::new();
    for path in paths {
        let before = git(&["show", &format!("{merge_base}:{path}")]).unwrap_or_default();
        let after = read(&path)?;
        sides.push(Side {
            path,
            before,
            after,
        });
    }
    Ok(preserved(&sides))
}

/// `gaps`: the issues that the text of the file `arguments` name, or of the input, closes, and the
/// tree's gap markers of them, a failure while there is one.
fn gaps(arguments: &[String]) -> Result<String, String> {
    let text = match arguments {
        [] => {
            let mut text = String::new();
            io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| format!("the input: {error}"))?;
            text
        }
        [file] => fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?,
        _ => return Err(USAGE.to_owned()),
    };
    let issues = closed(&text);
    let found = markers(&opensacred_docs::root(), &issues).map_err(|error| error.to_string())?;
    let named = issues
        .iter()
        .map(|issue| format!("#{issue}"))
        .collect::<Vec<_>>()
        .join(", ");
    if found.is_empty() {
        return Ok(format!("no gap marker of the issues closed ({named})\n"));
    }
    Err(found
        .iter()
        .map(|(path, line, issue)| {
            format!("{path}:{line}: a gap marker of #{issue}, which this text closes: remove it or correct it")
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

/// The subsystems' table of churn: for each, the lines changed in its note, its decisions' table
/// and the sources that cite the note, since the last commit of `HEAD`'s first parents that
/// closed its audit.
fn rank(root: &Path, all: &[String]) -> Result<String, String> {
    let citers = citing(root, all).map_err(|error| error.to_string())?;
    let log = git(&["log", "--first-parent", "--format=%h %s", "HEAD"])?;
    let mut churns = Vec::new();
    for subsystem in subsystems(all) {
        let note = format!("docs/re/{subsystem}.md");
        let table = format!("docs/decisions/{subsystem}.md");
        let mut paths = vec![note.clone()];
        if all.contains(&table) {
            paths.push(table);
        }
        paths.extend(citers.get(&note).into_iter().flatten().cloned());
        let last = log.lines().find(|line| {
            line.split_once(' ')
                .is_some_and(|(_, subject)| audited(subject, &subsystem))
        });
        let base = last
            .and_then(|line| line.split_once(' '))
            .map_or(EMPTY_TREE, |(hash, _)| hash);
        let mut arguments = vec!["diff", "--numstat", "--no-renames", base, "HEAD", "--"];
        arguments.extend(paths.iter().map(String::as_str));
        churns.push(Churn {
            changed: changed_lines(&git(&arguments)?),
            files: paths.len(),
            last: last.map(str::to_owned),
            subsystem,
        });
    }
    Ok(ranked(churns))
}

/// A subsystem's slices written into `dir`: for each slice `Snn` of its note, `Snn.md` with its
/// lines and headings and `Snn-anchored.md` with the code anchored to them, and `D.md` and
/// `D-anchored.md` for its decisions' table; their table printed.
fn slice(root: &Path, subsystem: &str, dir: &str, budget: usize) -> Result<String, String> {
    let note = format!("docs/re/{subsystem}.md");
    let text = fs::read_to_string(root.join(&note)).map_err(|error| format!("{note}: {error}"))?;
    let dir = Path::new(dir);
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut parts: Vec<(String, Change, String)> = Vec::new();
    for (index, slice) in slices(&text, budget).into_iter().enumerate() {
        let name = format!("S{:02}", index + 1);
        let mut head = format!(
            "# {name}: lines {}–{} of {note}\n\nIts headings:\n\n",
            slice.first, slice.last
        );
        for (line, heading) in headings(&text, slice) {
            let _ = writeln!(head, "- {line}: {heading}");
        }
        parts.push((name, as_change(&note, &text, slice), head));
    }
    let table = format!("docs/decisions/{subsystem}.md");
    if let Ok(rows) = fs::read_to_string(root.join(&table)) {
        let whole = Slice {
            first: 1,
            last: rows.lines().count().max(1),
        };
        let head = format!("# D: {table}, whole\n");
        parts.push(("D".to_owned(), as_change(&table, &rows, whole), head));
    }
    let mut out = String::from("| Slice | Lines | Bytes | Anchored bytes |\n|---|---|---|---|\n");
    for (name, change, head) in parts {
        let anchored =
            impact(root, std::slice::from_ref(&change)).map_err(|error| error.to_string())?;
        let write = |file: String, text: &str| {
            fs::write(dir.join(&file), text).map_err(|error| format!("{file}: {error}"))
        };
        write(format!("{name}.md"), &head)?;
        write(format!("{name}-anchored.md"), &anchored)?;
        let bytes: usize = change.lines.iter().map(|line| line.text.len() + 1).sum();
        let lines = match (change.lines.first(), change.lines.last()) {
            (Some(first), Some(last)) => format!("{}–{}", first.line, last.line),
            _ => String::new(),
        };
        let _ = writeln!(out, "| {name} | {lines} | {bytes} | {} |", anchored.len());
    }
    Ok(out)
}

/// `audit`: the subsystems ranked with no argument; with a subsystem and a directory, its slices
/// of `BYTES` (by default [`SLICE`]) written there.
fn audit(arguments: &[String]) -> Result<String, String> {
    let root = opensacred_docs::root();
    let all = opensacred_docs::files(&root).map_err(|error| error.to_string())?;
    match arguments {
        [] => rank(&root, &all),
        [subsystem, dir] => slice(&root, subsystem, dir, SLICE),
        [subsystem, dir, bytes] => {
            let budget = bytes
                .parse()
                .map_err(|error| format!("BYTES {bytes}: {error}"))?;
            slice(&root, subsystem, dir, budget)
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let root = opensacred_docs::root();
    let printed = match arguments.first().map(String::as_str) {
        Some("report") => opensacred_docs::report::report(&root).map_err(|error| error.to_string()),
        Some("impact") => diff(&arguments[1..])
            .and_then(|diff| impact(&root, &parse(&diff)).map_err(|error| error.to_string())),
        Some("seen") => seen(&arguments[1..]),
        Some("preserved") => check(&arguments[1..]),
        Some("gaps") => gaps(&arguments[1..]),
        Some("audit") => audit(&arguments[1..]),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match printed {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
