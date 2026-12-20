//! The index of the code's items: the names that each source file of `crates/` declares, by its
//! module's path, found by a scan of its lines with no parser, so that a code path that a document
//! or a comment names in backticks (`fight::Hit`, `opensacred_rules::minds::Mind::pursue`) is
//! looked up ([`Index::resolves`]).
//!
//! The scan is lenient: it takes for a declaration whatever looks like one (an item after its
//! keyword, a line that begins as an enum's variant or a struct's field does, a name a `use`
//! brings in), so that a path it cannot judge is passed rather than reported.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

/// The keywords after which a line declares a name.
const KEYWORDS: [&str; 9] = [
    "fn", "struct", "enum", "trait", "type", "const", "static", "mod", "union",
];

/// The methods that a derive or a common trait gives a type, which no line of ours declares.
const DERIVED: [&str; 24] = [
    "default",
    "clone",
    "from",
    "into",
    "try_from",
    "try_into",
    "eq",
    "ne",
    "cmp",
    "partial_cmp",
    "fmt",
    "hash",
    "deref",
    "deref_mut",
    "drop",
    "as_ref",
    "as_mut",
    "borrow",
    "to_owned",
    "to_string",
    "iter",
    "into_iter",
    "serialize",
    "deserialize",
];

/// The language's own types, whose associated items (`f32::EPSILON`) are none of ours.
const PRIMITIVES: [&str; 17] = [
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

/// A source file of `crates/`: its module's path, its crate first (`opensacred_rules`, `fight`,
/// `magic`), the names it declares, and those its `use` lines bring in, which it may export again.
struct Module {
    path: Vec<String>,
    names: BTreeSet<String>,
    imported: BTreeSet<String>,
    /// Whether it brings in its parent's names whole (`use super::*;`), as a module split into
    /// files does.
    globs_parent: bool,
    /// The names that its parent declares, where it brings them in whole, and those its parent
    /// inherits so.
    inherited: BTreeSet<String>,
}

impl Module {
    fn has(&self, name: &str) -> bool {
        self.names.contains(name) || self.imported.contains(name) || self.inherited.contains(name)
    }
}

/// The code's items, by module.
pub struct Index {
    modules: Vec<Module>,
    /// Every name that a file declares, but not those it brings in from elsewhere.
    names: BTreeSet<String>,
    /// The crates' names, as a path writes them (`opensacred_rules`).
    crates: BTreeSet<String>,
    /// The modules' own names, a path's last segment each.
    module_names: BTreeSet<String>,
    /// The `use` statements' aliases, each with the paths it stands for.
    aliases: BTreeMap<String, Vec<String>>,
}

/// The module's path of the source at `path`, its crate first: `crates/opensacred-rules/src/fight/magic.rs`
/// is `opensacred_rules::fight::magic`, a crate's `lib.rs` or `main.rs` and a `mod.rs` the module
/// that holds them, a test target of `tests/` a module of its crate, a shader (`veil.wesl`) the
/// module its name gives.
pub(crate) fn module_path(path: &str) -> Option<Vec<String>> {
    let rest = path.strip_prefix("crates/")?;
    let (krate, rest) = rest.split_once('/')?;
    let rest = rest
        .strip_suffix(".rs")
        .or_else(|| rest.strip_suffix(".wesl"))?;
    let inner = rest
        .strip_prefix("src/")
        .or_else(|| rest.strip_prefix("tests/"))
        .or_else(|| rest.strip_prefix("benches/"))
        .or_else(|| rest.strip_prefix("examples/"))?;
    let mut segments = vec![krate.replace('-', "_")];
    segments.extend(
        inner
            .split('/')
            .filter(|part| !matches!(*part, "lib" | "main" | "mod"))
            .map(str::to_owned),
    );
    Some(segments)
}

/// Whether `word` is an identifier.
fn identifier(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `line` without its visibility (`pub `, `pub(crate) `).
pub(crate) fn unexposed(line: &str) -> &str {
    let Some(rest) = line.strip_prefix("pub") else {
        return line;
    };
    let rest = match rest.strip_prefix('(') {
        Some(inner) => inner.split_once(')').map_or("", |(_, after)| after),
        None => rest,
    };
    if rest.starts_with(' ') {
        rest.trim_start()
    } else {
        line
    }
}

/// The opening and the closing braces of a source's `line`, those of its strings, its characters
/// and its comment left out; `in_string` tells whether a string runs on into the line, and is left
/// telling whether one runs on out of it.
pub(crate) fn braces(line: &str, in_string: &mut bool) -> (i32, i32) {
    let (mut opens, mut closes) = (0, 0);
    let mut previous = ' ';
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if previous != '\\' => *in_string = !*in_string,
            '\'' if !*in_string => {
                // A character literal of a brace or a quote, `'{'` or `'"'`, counts for none.
                if matches!(chars.peek(), Some('{' | '}' | '"')) {
                    chars.next();
                }
            }
            '/' if !*in_string && chars.peek() == Some(&'/') => break,
            '{' if !*in_string => opens += 1,
            '}' if !*in_string => closes += 1,
            _ => {}
        }
        previous = if previous == '\\' && c == '\\' {
            ' '
        } else {
            c
        };
    }
    (opens, closes)
}

/// The aliases of a `use` statement's tree under `prefix`, each its name and its path:
/// `opensacred_rules::arts::{self as rules, FORM}` gives `rules` for `opensacred_rules::arts`.
fn aliases(prefix: &str, tree: &str, found: &mut Vec<(String, String)>) {
    let tree = tree.trim();
    if let Some(open) = tree.find('{') {
        let head = format!("{prefix}{}", &tree[..open]);
        let inner = tree[open + 1..].trim_end().trim_end_matches('}');
        let mut depth = 0_i32;
        let mut start = 0;
        for (at, c) in inner.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    aliases(&head, &inner[start..at], found);
                    start = at + 1;
                }
                _ => {}
            }
        }
        aliases(&head, &inner[start..], found);
    } else if let Some((path, alias)) = tree.split_once(" as ") {
        let path = path.trim();
        let target = if path == "self" {
            prefix.trim_end_matches(':').to_owned()
        } else {
            format!("{prefix}{path}")
        };
        found.push((alias.trim().to_owned(), target));
    }
}

/// What a source declares and brings in.
#[derive(Default)]
struct Declared {
    /// The names it declares, by [`Index`]'s lenient reading.
    names: BTreeSet<String>,
    /// The names its `use` statements bring in.
    imported: BTreeSet<String>,
    /// Its `use` statements' aliases, each its name and its path.
    aliases: Vec<(String, String)>,
    /// Whether a `use super::*;` brings in its parent's names.
    globs_parent: bool,
}

/// What the source `text` declares and brings in.
fn declared(text: &str) -> Declared {
    let mut declared = Declared::default();
    let mut statement: Option<String> = None;
    let mut depth = 0;
    let mut enum_depth: Option<i32> = None;
    let mut enum_pending = false;
    let mut in_string = false;
    for line in text.lines() {
        let line = line.trim_start();
        if !in_string && (line.starts_with("//") || line.starts_with('#')) {
            continue;
        }
        let words: Vec<&str> = line
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|word| !word.is_empty())
            .collect();
        let bare = unexposed(line);
        if statement.is_some() || bare.starts_with("use ") {
            declared
                .imported
                .extend(words.iter().map(|word| (*word).to_owned()));
            let whole = statement.get_or_insert_with(String::new);
            whole.push_str(bare.strip_prefix("use ").unwrap_or(bare));
            whole.push(' ');
            if let Some(tree) = whole.trim_end().strip_suffix(';') {
                aliases("", tree, &mut declared.aliases);
                // At the file's top level: an inline `mod tests`' glob is its own.
                declared.globs_parent |= depth == 0 && tree.trim() == "super::*";
                statement = None;
            }
            continue;
        }
        for pair in words.windows(2) {
            let declares = KEYWORDS.contains(&pair[0]) || pair[0] == "macro_rules";
            if declares && !KEYWORDS.contains(&pair[1]) && identifier(pair[1]) {
                declared.names.insert(pair[1].to_owned());
                enum_pending |= pair[0] == "enum";
            }
        }
        let (opens, closes) = braces(line, &mut in_string);
        let first = bare
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(bare, |at| &bare[..at]);
        if identifier(first) {
            let after = bare[first.len()..].trim_start();
            // A variant directly inside an enum's body (`Name,`, `Name(…)`, `Name {`, `Name = 4,`).
            let variant = enum_depth == Some(depth - 1)
                && first.starts_with(|c: char| c.is_ascii_uppercase())
                && (after.is_empty()
                    || after.starts_with([',', '(', '{'])
                    || (after.starts_with('=') && !after.starts_with("==")));
            // A field (`name: Type,`), or anything that looks like one.
            let field = after.starts_with(':') && !after.starts_with("::");
            if variant || field {
                declared.names.insert(first.to_owned());
            }
        }
        if enum_pending && opens > 0 {
            enum_depth = Some(depth);
            enum_pending = false;
        }
        depth += opens - closes;
        if enum_depth.is_some_and(|at| depth <= at) {
            enum_depth = None;
        }
    }
    declared
}

impl Index {
    /// The index of every Rust source of `crates/` among `all`, the checkout's files at `root`.
    ///
    /// # Errors
    ///
    /// A source that cannot be read.
    pub fn read(root: &Path, all: &[String]) -> io::Result<Self> {
        let mut modules = Vec::new();
        let mut aliases = Vec::new();
        for path in all {
            let Some(module) = module_path(path) else {
                continue;
            };
            let text = fs::read_to_string(root.join(path))?;
            let found = declared(&text);
            aliases.extend(found.aliases);
            modules.push(Module {
                path: module,
                names: found.names,
                imported: found.imported,
                globs_parent: found.globs_parent,
                inherited: BTreeSet::new(),
            });
        }
        Ok(Self::of(modules, aliases))
    }

    fn of(mut modules: Vec<Module>, aliases: Vec<(String, String)>) -> Self {
        // A module that brings in its parent's names whole inherits the names its parent declares,
        // not those its parent imports, which would pass paths that name nothing; a parent first,
        // so that a child's child inherits its grandparent's too.
        let mut order: Vec<usize> = (0..modules.len()).collect();
        order.sort_by_key(|&at| modules[at].path.len());
        for at in order {
            if !modules[at].globs_parent {
                continue;
            }
            let parent = &modules[at].path[..modules[at].path.len() - 1];
            let inherited: Vec<String> = modules
                .iter()
                .filter(|module| module.path == parent)
                .flat_map(|module| module.names.iter().chain(&module.inherited).cloned())
                .collect();
            modules[at].inherited.extend(inherited);
        }
        let mut aliased: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (alias, target) in aliases {
            aliased.entry(alias).or_default().push(target);
        }
        let names = modules
            .iter()
            .flat_map(|module| module.names.iter().cloned())
            .collect();
        let crates = modules
            .iter()
            .map(|module| module.path[0].clone())
            .collect();
        let module_names = modules
            .iter()
            .filter_map(|module| module.path.last().cloned())
            .collect();
        Self {
            modules,
            names,
            crates,
            module_names,
            aliases: aliased,
        }
    }

    /// Whether `name` is declared by the module at `path` or by one beneath it.
    fn declares(&self, path: &[String], name: &str) -> bool {
        DERIVED.contains(&name)
            || self
                .modules
                .iter()
                .any(|module| module.path.starts_with(path) && module.has(name))
    }

    /// Whether the code path `path` names one of our items, or names none of ours to judge: a path
    /// whose first segment is no crate, module or item of ours (`std::…`, `Vec3::ZERO`, the
    /// original's `cEngine::simThread`), or a relative one (`self::`, `super::`, `Self::`), is
    /// passed; one that begins with a `use` statement's alias (`rules::countdown` after
    /// `use opensacred_rules::arts::{self as rules}`) is looked up by what the alias stands for.
    #[must_use]
    pub fn resolves(&self, path: &str) -> bool {
        let (first, rest) = path.split_once("::").unwrap_or((path, ""));
        let Some(targets) = self.aliases.get(first) else {
            return self.resolves_as_written(path);
        };
        let ours = self.module_names.contains(first) || self.names.contains(first);
        targets
            .iter()
            .any(|target| self.resolves_as_written(&format!("{target}::{rest}")))
            || (ours && self.resolves_as_written(path))
    }

    /// [`Index::resolves`] with no alias taken for its path.
    fn resolves_as_written(&self, path: &str) -> bool {
        let mut segments: Vec<&str> = path.split("::").collect();
        if segments.iter().any(|segment| !identifier(segment)) {
            return true;
        }
        if matches!(segments[0], "self" | "super" | "Self") || PRIMITIVES.contains(&segments[0]) {
            return true;
        }
        if segments[0] == "crate" {
            segments.remove(0);
        }
        let krate = if self.crates.contains(segments[0]) {
            Some(segments.remove(0))
        } else {
            None
        };
        let Some(&first) = segments.first() else {
            return true;
        };
        if krate.is_none() && !self.module_names.contains(first) && !self.names.contains(first) {
            return true;
        }
        let in_crate = |module: &Module| {
            krate.is_none_or(|krate| module.path.first().is_some_and(|c| c == krate))
        };
        // A module's path, longest first, then the items in it or beneath it.
        for cut in (1..segments.len()).rev() {
            let (prefix, rest) = segments.split_at(cut);
            for module in self.modules.iter().filter(|module| in_crate(module)) {
                if module.path.len() > prefix.len()
                    && module.path[module.path.len() - prefix.len()..]
                        .iter()
                        .zip(prefix)
                        .all(|(have, want)| have.as_str() == *want)
                    && rest.iter().all(|name| self.declares(&module.path, name))
                {
                    return true;
                }
            }
        }
        // Items at a crate's root or beneath it, or a type's (`Mind::pursue`) in one file.
        self.modules
            .iter()
            .filter(|module| in_crate(module))
            .any(|module| {
                segments
                    .iter()
                    .all(|name| DERIVED.contains(name) || module.has(name))
            })
            || krate.is_some_and(|krate| {
                segments
                    .iter()
                    .all(|name| self.declares(&[krate.to_owned()], name))
            })
    }
}

/// The code paths that `text` names in backticks, each as written (`fight::Hit`): a span that
/// begins with a path of two segments or more, `::{A, b}` naming each of its members, a call's
/// parentheses or a type's parameters after it left out, and a pattern (`fight::RING_*`) passed.
#[must_use]
pub fn code_paths(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for span in text.split('`').skip(1).step_by(2) {
        let span = span.trim().trim_start_matches(['&', '*']);
        let span = span.strip_prefix("::").unwrap_or(span);
        let length = span
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
            .unwrap_or(span.len());
        let head = &span[..length];
        let rest = &span[length..];
        if let (Some(base), Some(group)) = (head.strip_suffix("::"), rest.strip_prefix('{')) {
            let Some((members, _)) = group.split_once('}') else {
                continue;
            };
            for member in members.split(',').map(str::trim) {
                let member = member.split(' ').next().unwrap_or_default();
                if member == "self" {
                    found.push(base.to_owned());
                } else if identifier(member) {
                    found.push(format!("{base}::{member}"));
                }
            }
            continue;
        }
        let head = head.trim_end_matches(':');
        if !rest.starts_with('*') && head.contains("::") && head.split("::").all(identifier) {
            found.push(head.to_owned());
        }
    }
    found.retain(|path| path.contains("::"));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        let sources = [
            (
                "crates/opensacred-rules/src/minds.rs",
                "pub struct Mind {\n    pub fighting: bool,\n}\nimpl Mind {\n    pub fn pursue(&self) {}\n}\npub const REACH: u32 = 1;\n",
            ),
            (
                "crates/opensacred-rules/src/fight/mod.rs",
                "pub use hit::Hit;\npub(crate) fn resolve() {}\n",
            ),
            (
                "crates/opensacred-rules/src/fight/hit.rs",
                "#[derive(Default)]\npub struct Hit;\nenum Phase {\n    Ordered,\n    InBand = 4,\n}\nfn f() {\n    Entity(x)\n}\n",
            ),
            (
                "crates/opensacred-game/src/attack.rs",
                "use bevy::prelude::{Entity, Vec3};\nuse opensacred_rules::{\n    minds::{self as rules, Mind},\n};\nfn strike() {}\n",
            ),
            (
                "crates/opensacred-game/src/veil.wesl",
                "fn toward(a: f32) -> f32 {}\n",
            ),
            (
                "crates/opensacred-game/src/herds.rs",
                "mod gathered;\npub use gathered::*;\npub struct Herd;\n",
            ),
            (
                "crates/opensacred-game/src/herds/gathered.rs",
                "use super::*;\nimpl Herd {\n    pub fn gather(&self) {}\n}\npub struct Bleat;\n",
            ),
            (
                "crates/opensacred-game/src/main.rs",
                "mod shelf;\nmod pointer;\n",
            ),
            (
                "crates/opensacred-game/src/pointer.rs",
                "pub fn box_of() {}\nmod tests {\n    use super::*;\n}\n",
            ),
        ];
        let mut modules = Vec::new();
        let mut aliases = Vec::new();
        for (path, text) in sources {
            let found = declared(text);
            aliases.extend(found.aliases);
            modules.push(Module {
                path: module_path(path).unwrap(),
                names: found.names,
                imported: found.imported,
                globs_parent: found.globs_parent,
                inherited: BTreeSet::new(),
            });
        }
        Index::of(modules, aliases)
    }

    #[test]
    fn a_files_module_path_begins_with_its_crate() {
        assert_eq!(
            module_path("crates/opensacred-rules/src/fight/magic.rs").unwrap(),
            ["opensacred_rules", "fight", "magic"]
        );
        assert_eq!(
            module_path("crates/opensacred-rules/src/lib.rs").unwrap(),
            ["opensacred_rules"]
        );
        assert_eq!(
            module_path("crates/opensacred-game/src/fight/mod.rs").unwrap(),
            ["opensacred_game", "fight"]
        );
        assert_eq!(
            module_path("crates/opensacred-game/src/night.wesl").unwrap(),
            ["opensacred_game", "night"]
        );
        assert!(module_path("docs/re/fight.md").is_none());
    }

    #[test]
    fn declarations_are_read_leniently() {
        let names = declared(
            "pub(crate) const fn reach() {}\nmacro_rules! line {}\nenum E {\n    A,\n    B(u8),\n    C { x: u8 },\n}\n// fn hidden() {}\nlet same = a == b;\n",
        )
        .names;
        for name in ["reach", "line", "E", "A", "B", "C"] {
            assert!(names.contains(name), "{name}");
        }
        assert!(!names.contains("hidden") && !names.contains("same"));
    }

    #[test]
    fn a_type_whose_methods_a_child_module_holds_resolves() {
        let index = index();
        for path in [
            "Herd::gather",
            "herds::Herd::gather",
            "herds::Bleat",
            "herds::gather",
        ] {
            assert!(index.resolves(path), "{path}");
        }
        // A glob of an inline module's is not its file's: `pointer` takes no names of the crate's.
        for path in ["Herd::scatter", "herds::Herd::scatter", "shelf::box_of"] {
            assert!(!index.resolves(path), "{path}");
        }
    }

    #[test]
    fn our_paths_resolve_and_others_pass() {
        let index = index();
        for path in [
            "minds::Mind::pursue",
            "opensacred_rules::minds::Mind::pursue",
            "Mind::pursue",
            "minds::REACH",
            "fight::Hit",
            "fight::resolve",
            "opensacred_rules::fight::Hit",
            "Hit::default",
            "Phase::InBand",
            "crate::minds::Mind",
            "attack::strike",
            // Not ours to judge.
            "std::vec::Vec",
            "Vec3::ZERO",
            "cEngine::simThread",
            "Self::pursue",
            "Entity::PLACEHOLDER",
            "f32::EPSILON",
            "veil::toward",
            "rules::pursue",
            "rules::Mind",
        ] {
            assert!(index.resolves(path), "{path}");
        }
        for path in [
            "minds::Mind::flee",
            "minds::RANGE",
            "opensacred_rules::Missing",
            "fight::Miss",
            "Mind::flee",
            "opensacred_game::fight::Hit",
            "rules::flee",
        ] {
            assert!(!index.resolves(path), "{path}");
        }
    }

    #[test]
    fn code_paths_are_read_from_backticks() {
        assert_eq!(
            code_paths(
                "the `fight::Hit` and `opensacred_rules::particles::{Riser, vertex_sparks}`, `Mind::pursue(a, b)`, `Query<&Health>`, `0x4DBC60`, `fight`, `&mut minds::Mind`, `fight::RING_*`"
            ),
            [
                "fight::Hit",
                "opensacred_rules::particles::Riser",
                "opensacred_rules::particles::vertex_sparks",
                "Mind::pursue",
            ]
        );
    }
}
