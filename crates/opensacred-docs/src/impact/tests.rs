use std::fs;

use super::*;

/// A diff of two files: a line changed and two added in one, a line removed from the other's
/// start, a removed line that begins as a file's header does, and a new file.
const DIFF: &str = "\
diff --git a/crates/a/src/fight.rs b/crates/a/src/fight.rs
index 1111111..2222222 100644
--- a/crates/a/src/fight.rs
+++ b/crates/a/src/fight.rs
@@ -10 +10 @@ fn strike() {
-    let damage = 1;
+    let damage = 2;
@@ -20,0 +21,2 @@ fn strike() {
+    // one
+    // two
@@ -30,2 +32,0 @@
--- a comment that began with two dashes
-gone
diff --git a/docs/re/fight.md b/docs/re/fight.md
--- a/docs/re/fight.md
+++ b/docs/re/fight.md
@@ -1 +0,0 @@
-# Gone
diff --git a/docs/new.md b/docs/new.md
new file mode 100644
--- /dev/null
+++ b/docs/new.md
@@ -0,0 +1 @@
+New.
";

#[test]
fn a_diff_gives_each_files_lines_with_their_places_after_it() {
    let changes = parse(DIFF);
    let paths: Vec<&str> = changes.iter().map(|change| change.path.as_str()).collect();
    assert_eq!(
        paths,
        ["crates/a/src/fight.rs", "docs/re/fight.md", "docs/new.md"]
    );
    let lines: Vec<(usize, &str, bool)> = changes[0]
        .lines
        .iter()
        .map(|changed| (changed.line, changed.text.as_str(), changed.added))
        .collect();
    assert_eq!(
        lines,
        [
            (9, "    let damage = 1;", false),
            (10, "    let damage = 2;", true),
            (21, "    // one", true),
            (22, "    // two", true),
            (32, "-- a comment that began with two dashes", false),
            (32, "gone", false),
        ]
    );
    assert_eq!(changes[1].lines[0].line, 0);
    assert_eq!(changes[2].lines[0].line, 1);
}

/// A source with a documented function, a type and its `impl`, a constant over several lines and
/// a module of tests.
const SOURCE: &str = "\
//! A header.

/// Strikes.
#[must_use]
pub fn strike() -> u32 {
    let table = { 1 };
    table
}

pub struct Hit;

impl Default for Hit {
    /// Makes one.
    fn default() -> Self {
        Hit
    }
}

const TABLE: [(u32, u32); 2] = [
    (1, 2),
    (3, 4),
];

#[cfg(test)]
mod tests {
    fn helper() {}
}
";

#[test]
fn a_sources_items_take_their_docs_and_end_where_their_braces_close() {
    let found = items(SOURCE);
    let spans: Vec<(&str, Option<&str>, usize, usize)> = found
        .iter()
        .map(|item| {
            (
                item.name.as_str(),
                item.owner.as_deref(),
                item.start,
                item.end,
            )
        })
        .collect();
    assert_eq!(
        spans,
        [
            ("strike", None, 3, 8),
            ("Hit", None, 10, 10),
            ("Hit", None, 12, 17),
            ("default", Some("Hit"), 13, 16),
            ("TABLE", None, 19, 22),
            ("tests", None, 24, 27),
            ("helper", None, 26, 26),
        ]
    );
    let name = |line| holding(&found, line).map(|item| named(&["a".into(), "fight".into()], item));
    assert_eq!(name(6).as_deref(), Some("fight::strike"));
    assert_eq!(name(15).as_deref(), Some("Hit::default"));
    assert_eq!(name(12).as_deref(), Some("fight::Hit"));
    assert_eq!(name(21).as_deref(), Some("fight::TABLE"));
    assert_eq!(name(2), None);
}

#[test]
fn a_string_over_lines_declares_nothing_and_its_braces_count_for_none() {
    let source = "const TEXT: &str = \"\\\npub fn inside() {\n\";\n\n// A brace in a comment: {\nfn after() -> char {\n    '\"'\n}\n";
    let found = items(source);
    let spans: Vec<(&str, usize, usize)> = found
        .iter()
        .map(|item| (item.name.as_str(), item.start, item.end))
        .collect();
    assert_eq!(spans, [("TEXT", 1, 3), ("after", 5, 8)]);
}

#[test]
fn an_impl_names_the_type_after_its_for() {
    assert_eq!(
        declaration("impl<T: Copy> fmt::Display for a::Wrapper<T> {"),
        Some(("impl", "Wrapper".to_owned()))
    );
    assert_eq!(
        declaration("    pub(crate) const fn len(&self) -> usize {"),
        Some(("fn", "len".to_owned()))
    );
    assert_eq!(declaration("    // fn not_this() {}"), None);
    assert_eq!(declaration("    let value = 1;"), None);
}

#[test]
fn a_citation_may_run_on_to_the_next_line_whose_own_are_left_to_it() {
    let line = "As docs/re/fight.md, \"Health\" and";
    let text = format!("{line} \"The hit\" say; docs/decisions/ai.md, \"Calm\"");
    let cited = citations(&text, line.len());
    assert_eq!(
        cited,
        [
            ("docs/re/fight.md".to_owned(), "Health".to_owned()),
            ("docs/re/fight.md".to_owned(), "The hit".to_owned()),
        ]
    );
}

#[test]
fn a_citation_broken_at_its_slash_names_its_code_site() {
    let checkout = Checkout::new(
        "impact-split",
        &[
            (
                "crates/opensacred-a/src/fight.rs",
                "//! The fight.\n\n/// The strike (docs/re/\n/// fight.md, \"Health\").\npub fn strike() -> u32 {\n    1\n}\n",
            ),
            (
                "docs/re/fight.md",
                "# Fight\n\n## Health\n\nThe strike takes health.\n",
            ),
        ],
    );
    let diff = "\
diff --git a/docs/re/fight.md b/docs/re/fight.md
--- a/docs/re/fight.md
+++ b/docs/re/fight.md
@@ -5 +5 @@
-The strike takes life.
+The strike takes health.
";
    let list = impact(&checkout.0, &parse(diff)).unwrap();
    let wanted = "- \"health\": crates/opensacred-a/src/fight.rs:3 `fight::strike`";
    assert!(list.contains(wanted), "{wanted} missing from:\n{list}");
}

/// The checkout of `files` in a directory of its own under the system's temporary one, removed
/// when it drops.
struct Checkout(std::path::PathBuf);

impl Checkout {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root =
            std::env::temp_dir().join(format!("opensacred-docs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Self(root)
    }
}

impl Drop for Checkout {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_changed_function_and_a_changed_note_list_each_other() {
    let checkout = Checkout::new(
        "impact",
        &[
            (
                "crates/opensacred-a/src/fight.rs",
                "//! The fight.\n\n/// The strike (`0x4A1B20`; docs/re/fight.md,\n/// \"Health\").\npub fn strike() -> u32 {\n    1\n}\n",
            ),
            (
                "crates/opensacred-a/src/other.rs",
                "//! Calls [`fight::strike`].\n",
            ),
            (
                "docs/re/fight.md",
                "# Fight\n\n## Health\n\nThe strike, `0x4A1B20`, takes health.\n",
            ),
            (
                "docs/decisions/fight.md",
                "| Decision | Ours |\n|---|---|\n| Strikes kept | `fight::strike` |\n",
            ),
        ],
    );
    let diff = "\
diff --git a/crates/opensacred-a/src/fight.rs b/crates/opensacred-a/src/fight.rs
--- a/crates/opensacred-a/src/fight.rs
+++ b/crates/opensacred-a/src/fight.rs
@@ -6 +6 @@
-    0
+    1
diff --git a/docs/re/fight.md b/docs/re/fight.md
--- a/docs/re/fight.md
+++ b/docs/re/fight.md
@@ -5 +5 @@
-The strike takes health.
+The strike, `0x4A1B20`, takes health.
";
    let list = impact(&checkout.0, &parse(diff)).unwrap();
    for wanted in [
        "### crates/opensacred-a/src/fight.rs:3–7 `fight::strike`",
        "- named by crates/opensacred-a/src/other.rs:1, docs/decisions/fight.md:3",
        "- cites docs/re/fight.md, \"Health\"",
        "- follows `0x4A1B20`: docs/re/fight.md:5 (\"Health\")",
        "### docs/re/fight.md",
        "- \"health\": crates/opensacred-a/src/fight.rs:3 `fight::strike`",
        "- `0x4A1B20`: crates/opensacred-a/src/fight.rs:3 `fight::strike`",
    ] {
        assert!(list.contains(wanted), "{wanted} missing from:\n{list}");
    }
}

#[test]
fn a_citation_names_a_passage_by_its_beginning_only_where_no_title_is_it_whole() {
    let mut tree = Tree::default();
    tree.titles.insert(
        "docs/re/arts.md".to_owned(),
        titles("### The Daemon's\n\n#### The Daemon's spells\n\n**The hell disk** flies.\n"),
    );
    assert!(tree.names(
        "docs/re/arts.md",
        "the daemon's spells",
        "the daemon's spells"
    ));
    assert!(!tree.names("docs/re/arts.md", "the daemon's", "the daemon's spells"));
    assert!(tree.names("docs/re/arts.md", "the hell", "the hell disk"));
}
