use super::*;

#[test]
fn an_audits_commit_names_its_subsystem() {
    assert!(audited(
        "Audit: fight, the text and the verdicts (#5) (#6)",
        "fight"
    ));
    assert!(audited("Audit: fight", "fight"));
    assert!(audited("Audit: ai: the melee (#5) (#6)", "ai"));
    assert!(!audited("Audit: fights (#5) (#6)", "fight"));
    assert!(!audited("Audit: fight-club (#5) (#6)", "fight"));
    assert!(!audited("Audit: effects (#5) (#6)", "fight"));
    assert!(!audited("Fight: the audit's bug (#5) (#6)", "fight"));
    assert!(audited(
        "docs/re/fight.md: the pilot audit's text, the runs to the journal (#4344) (#4419)",
        "fight"
    ));
    assert!(!audited(
        "docs/re/fight.md: the health's rounding (#5) (#6)",
        "fight"
    ));
    assert!(!audited("docs/re/fight.md: the audit (#5) (#6)", "ai"));
}

#[test]
fn the_subsystems_are_the_notes() {
    let all = [
        "docs/re/README.md",
        "docs/re/ai.md",
        "docs/re/evidence/ai.md",
        "docs/re/evidence/README.md",
        "docs/re/fight.md",
        "docs/decisions/fight.md",
        "docs/re/fight.txt",
    ]
    .map(str::to_owned);
    assert_eq!(subsystems(&all), ["ai", "fight"]);
}

#[test]
fn the_changed_lines_sum_both_columns() {
    assert_eq!(changed_lines(""), 0);
    assert_eq!(
        changed_lines("3\t4\tdocs/re/fight.md\n-\t-\tframe.png\n10\t0\tcrates/a.rs\n"),
        17
    );
}

#[test]
fn the_most_changed_comes_first() {
    let churn = |subsystem: &str, changed, last: Option<&str>| Churn {
        subsystem: subsystem.to_owned(),
        last: last.map(str::to_owned),
        changed,
        files: 2,
    };
    let table = ranked(vec![
        churn("ai", 40, Some("abc1234 Audit: ai (#5) (#6)")),
        churn("fight", 900, None),
        churn("arts", 40, None),
    ]);
    assert_eq!(
        table,
        "| Subsystem | Lines changed | Files | Last audit |\n|---|---|---|---|\n\
         | fight | 900 | 2 | never |\n\
         | ai | 40 | 2 | abc1234 Audit: ai (#5) (#6) |\n\
         | arts | 40 | 2 | never |\n"
    );
}

/// A note of eight lines, 10 bytes each with their ends: a heading every third line from the
/// first.
const NOTE: &str =
    "# Head  1\nclaim   2\nclaim   3\n## Two  4\nclaim   5\nclaim   6\n## Thr  7\nclaim   8\n";

#[test]
fn a_slice_ends_at_the_heading_past_its_budget() {
    let slice = |first, last| Slice { first, last };
    assert_eq!(slices(NOTE, 25), [slice(1, 3), slice(4, 6), slice(7, 8)]);
    assert_eq!(slices(NOTE, 31), [slice(1, 3), slice(4, 6), slice(7, 8)]);
    assert_eq!(slices(NOTE, 60), [slice(1, 6), slice(7, 8)]);
    assert_eq!(slices(NOTE, 10), [slice(1, 3), slice(4, 6), slice(7, 8)]);
    assert_eq!(slices(NOTE, 1_000), [slice(1, 8)]);
    assert_eq!(slices("", 10), []);
}

#[test]
fn a_section_over_the_budget_is_cut_after_its_empty_lines() {
    let note = "# Head\nlong line one\n\nlong line two\n\nlong line three\n";
    // Its paragraphs hold 22, 15 and 16 bytes.
    let slice = |first, last| Slice { first, last };
    assert_eq!(slices(note, 10), [slice(1, 3), slice(4, 5), slice(6, 6)]);
    assert_eq!(slices(note, 40), [slice(1, 5), slice(6, 6)]);
    assert_eq!(slices(note, 53), [slice(1, 6)]);
}

#[test]
fn a_slice_is_a_change_that_adds_its_lines() {
    let slice = Slice { first: 4, last: 5 };
    let change = as_change("docs/re/fight.md", NOTE, slice);
    assert_eq!(change.path, "docs/re/fight.md");
    assert_eq!(
        change.lines,
        [
            Changed {
                line: 4,
                text: "## Two  4".to_owned(),
                added: true
            },
            Changed {
                line: 5,
                text: "claim   5".to_owned(),
                added: true
            }
        ]
    );
    assert_eq!(
        headings(NOTE, Slice { first: 2, last: 8 }),
        [(4, "## Two  4".to_owned()), (7, "## Thr  7".to_owned())]
    );
}
