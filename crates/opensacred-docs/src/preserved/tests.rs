use super::*;

#[test]
fn a_text_gives_its_numbers_but_those_of_dates_issues_sections_paths_and_words() {
    let found = tokens(
        "At `0x5a7f4b` (+0x14) the 2 hits of 0.3 s, 2026-12-04, #4108, §3.4, docs/03, M6, u32, \
         v1.2.3, **Seen** and **hypothesis**, **seen**, **bold**; it is 0.3, 2,649 ticks at 4133,2657 and (3241, 2510).",
    );
    assert_eq!(
        found.hexes.iter().map(String::as_str).collect::<Vec<_>>(),
        ["0x14", "0x5A7F4B"]
    );
    assert_eq!(
        found.numbers.iter().map(String::as_str).collect::<Vec<_>>(),
        ["0.3", "2", "2,649", "2510", "2657", "3241", "4133"]
    );
    assert_eq!(
        found.marks.into_iter().collect::<Vec<_>>(),
        [("hypothesis", 1), ("seen", 2)]
    );
}

#[test]
fn a_journal_counts_with_its_note() {
    assert_eq!(group("docs/re/evidence/ai.md"), "docs/re/ai.md");
    assert_eq!(
        group("docs/re/evidence/README.md"),
        "docs/re/evidence/README.md"
    );
    assert_eq!(group("docs/decisions/ai.md"), "docs/decisions/ai.md");
    assert_eq!(
        members("docs/re/ai.md"),
        ["docs/re/ai.md", "docs/re/evidence/ai.md"]
    );
    assert_eq!(members("docs/re/README.md"), ["docs/re/README.md"]);
    assert_eq!(members("docs/decisions/ai.md"), ["docs/decisions/ai.md"]);
}

fn side(path: &str, before: &str, after: &str) -> Side {
    Side {
        path: path.to_owned(),
        before: before.to_owned(),
        after: after.to_owned(),
    }
}

#[test]
fn what_a_note_lost_is_listed_with_where_it_went() {
    let list = preserved(&[
        side(
            "docs/re/ai.md",
            "A `0x537DB1` of 0.117 s (**hypothesis**), and **hypothesis** again.\n",
            "A tick of 0.12 s (**hypothesis**).\n",
        ),
        side("docs/re/evidence/ai.md", "", "It woke at `0x537DB1`.\n"),
        side("docs/re/fight.md", "Fight.\n", "Fight of 0.117 s.\n"),
        side("docs/11-code-map.md", "`0x537DB1`", ""),
    ]);
    for wanted in [
        "## docs/re/ai.md, with docs/re/evidence/ai.md\n",
        "- numbers lost: `0.117` (in docs/re/fight.md now)\n",
        "- numbers new: `0.12`\n",
        "- status marks fewer: **hypothesis** 2 → 1\n",
        "## docs/re/fight.md, with docs/re/evidence/fight.md\n\n- numbers new: `0.117`\n",
    ] {
        assert!(list.contains(wanted), "{wanted} missing from:\n{list}");
    }
    for unwanted in ["addresses and offsets", "11-code-map"] {
        assert!(!list.contains(unwanted), "{unwanted} in:\n{list}");
    }
}

#[test]
fn a_change_that_keeps_every_token_lists_nothing() {
    let list = preserved(&[side(
        "docs/re/ai.md",
        "At `0x537DB1`, 0.3 s (**seen**).\nAgain 0.3 s.\n",
        "At `0x537DB1`, 0.3 s (**seen**).\n",
    )]);
    assert!(list.ends_with("\nNothing.\n"), "{list}");
}
