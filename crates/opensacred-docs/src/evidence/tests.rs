use super::*;

/// The journal of the notes of these tests, which the tree has not.
const JOURNAL: &str = "docs/re/evidence/ai.md";

/// A note of two sections: a paragraph's observation, a list item's over two lines, and one with
/// no date.
const NOTE: &str = "\
# AI

## Dormant and awake

A creature sleeps (**seen**).
**Seen** 2026-11-21 (#3303, the driver): it woke at `0x542B20`.

- **Swooping** flies.
  **Seen** 2026-11-23: it swooped
  twice at 90.
- Another.

## The look

**Seen** in the original: it looked.
";

fn passage(from: usize, to: usize) -> Passage {
    Passage {
        from,
        to,
        heading: None,
    }
}

#[test]
fn an_argument_names_a_line_or_lines_and_a_heading() {
    assert_eq!(Passage::parse("26"), Ok(passage(26, 26)));
    assert_eq!(
        Passage::parse("74-75=The pause's ticks"),
        Ok(Passage {
            from: 74,
            to: 75,
            heading: Some("The pause's ticks".to_owned()),
        })
    );
    for wrong in ["0", "5-3", "x", "3-", ""] {
        assert!(Passage::parse(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_notes_journal_stands_beside_it_in_evidence() {
    assert_eq!(journal_path("docs/re/ai.md").as_deref(), Some(JOURNAL));
    for other in [
        JOURNAL,
        "docs/decisions/ai.md",
        "docs/re/README.md",
        "docs/re/ai.txt",
    ] {
        assert_eq!(journal_path(other), None, "{other}");
    }
}

#[test]
fn passages_move_verbatim_and_leave_their_citations() {
    let moved = move_passages(
        "docs/re/ai.md",
        NOTE,
        None,
        &[passage(15, 15), passage(6, 6), passage(9, 10)],
    )
    .unwrap();
    assert_eq!(
        moved.note,
        format!(
            "\
# AI

## Dormant and awake

A creature sleeps (**seen**).
**Seen**: {JOURNAL}, \"Dormant and awake (2026-11-21)\".

- **Swooping** flies.
  **Seen**: {JOURNAL}, \"Dormant and awake (2026-11-23)\".
- Another.

## The look

**Seen**: {JOURNAL}, \"The look\".
"
        )
    );
    assert_eq!(
        moved.journal,
        "\
# The evidence of docs/re/ai.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Dormant and awake (2026-11-21)

**Seen** 2026-11-21 (#3303, the driver): it woke at `0x542B20`.

The claims it bears: docs/re/ai.md, \"Dormant and awake\".

## Dormant and awake (2026-11-23)

**Seen** 2026-11-23: it swooped
twice at 90.

The claims it bears: docs/re/ai.md, \"Dormant and awake\".

## The look

**Seen** in the original: it looked.

The claims it bears: docs/re/ai.md, \"The look\".
"
    );
    assert_eq!(
        moved.headings,
        [
            "Dormant and awake (2026-11-21)",
            "Dormant and awake (2026-11-23)",
            "The look",
        ]
    );
}

#[test]
fn a_list_items_marker_stays_in_the_note() {
    let note = "# Fight\n\n- **Seen** 2026-10-25: a pig stepped away.\n";
    let moved = move_passages("docs/re/fight.md", note, None, &[passage(3, 3)]).unwrap();
    assert!(
        moved
            .note
            .ends_with("\n- **Seen**: docs/re/evidence/fight.md, \"Fight (2026-10-25)\".\n"),
        "{}",
        moved.note
    );
    assert!(
        moved
            .journal
            .contains("\n## Fight (2026-10-25)\n\n**Seen** 2026-10-25: a pig stepped away.\n"),
        "{}",
        moved.journal
    );
}

#[test]
fn a_heading_the_journal_has_is_counted_on_or_refused() {
    let journal = "# AI: the evidence\n\n## Dormant and awake (2026-11-21)\n\nEarlier.\n";
    let moved = move_passages("docs/re/ai.md", NOTE, Some(journal), &[passage(6, 6)]).unwrap();
    assert_eq!(moved.headings, ["Dormant and awake (2026-11-21, 2)"]);
    assert!(moved.journal.starts_with(journal), "{}", moved.journal);
    let given = Passage {
        heading: Some("Dormant and awake (2026-11-21)".to_owned()),
        ..passage(6, 6)
    };
    assert!(move_passages("docs/re/ai.md", NOTE, Some(journal), &[given]).is_err());
}

#[test]
fn a_passage_outside_the_note_over_another_or_with_a_wrong_heading_is_refused() {
    let refused = |passages: &[Passage]| move_passages("docs/re/ai.md", NOTE, None, passages);
    assert!(refused(&[passage(15, 16)]).is_err());
    assert!(refused(&[passage(5, 6), passage(6, 7)]).is_err());
    let quoted = Passage {
        heading: Some("The \"look\"".to_owned()),
        ..passage(15, 15)
    };
    assert!(refused(&[quoted]).is_err());
    assert!(move_passages("docs/decisions/ai.md", NOTE, None, &[passage(6, 6)]).is_err());
}

#[test]
fn a_long_section_is_cut_at_a_word_to_fit_the_budget() {
    let section = "The frames of the offsets about a point, ".repeat(4);
    let heading = made_heading(section.trim(), Some("2026-12-03"), &BTreeSet::new());
    assert!(heading.len() <= HEADING_BUDGET, "{heading}");
    assert_eq!(
        heading,
        "The frames of the offsets about a point, The frames of the offsets about a point (2026-12-03)"
    );
}

#[test]
fn the_notes_own_titles_are_qualified_by_its_path() {
    let titles: BTreeSet<String> = ["the look", "swooping", "health"].map(str::to_owned).into();
    let line = "It woke (\"The look\", \"Swooping\" and \"x\"; docs/re/fight.md, \"Health\"), \"Health\", \"y\".";
    assert_eq!(
        qualified(line, "docs/re/ai.md", &titles),
        "It woke (docs/re/ai.md, \"The look\", \"Swooping\" and \"x\"; docs/re/fight.md, \"Health\"), docs/re/ai.md, \"Health\", \"y\"."
    );
}
