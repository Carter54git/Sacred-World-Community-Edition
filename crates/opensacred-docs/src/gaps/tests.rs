use std::fs;

use super::*;

#[test]
fn a_closing_keyword_closes_the_issue_after_it_even_in_a_sentence() {
    let text = "Closes #12\nfixes: #14, and Resolved #15; FIXED#16.\n\
                It is not closed: #20 is still open; closest #21, preclosed #22, closes #23a, \
                closes 24, #25 closes.";
    assert_eq!(closed(text), [12, 14, 15, 16, 20].into());
}

#[test]
fn a_marker_names_one_issue_or_several() {
    assert_eq!(named("#12): the hop."), [12]);
    assert_eq!(named("#12, #14): the hop."), [12, 14]);
    assert_eq!(named("#N): the form."), Vec::<u32>::new());
}

#[test]
fn the_markers_of_the_issues_closed_are_found_in_the_sources_and_the_notes() {
    let root = std::env::temp_dir().join(format!("opensacred-docs-gaps-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in [
        (
            "crates/opensacred-a/src/fight.rs",
            "//! The fight.\n\n// Not followed (#12): the hop.\nfn hop() {}\n// Not followed (#13, #14): the fall.\n\n    // The leap. Not followed\n    // (#12): its height.\n",
        ),
        (
            "docs/re/fight.md",
            "# Fight\n\nNot followed (#14): in a note.\n",
        ),
        ("tools/a.py", "# Not followed (#12): a tool.\n"),
    ] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let found = markers(&root, &[12, 14].into()).unwrap();
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        found,
        [
            ("crates/opensacred-a/src/fight.rs".to_owned(), 3, 12),
            ("crates/opensacred-a/src/fight.rs".to_owned(), 5, 14),
            ("crates/opensacred-a/src/fight.rs".to_owned(), 7, 12),
            ("docs/re/fight.md".to_owned(), 3, 14),
        ]
    );
}
