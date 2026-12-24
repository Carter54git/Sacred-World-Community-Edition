//! The saves' layouts (#2306, #4097): every structure that a save holds traced from its types
//! (`trace`) into `serde-reflection`'s registry, the layout of each version since the RON saves
//! (#4095) recorded as text in `saves-layouts/<version>.ron` beside the crate's manifest, and
//! sample saves made of each recorded layout alone read with today's types, so that a change that
//! would leave the saves of an earlier layout unread fails here, with its structure and field
//! named.
//!
//! The rule that keeps them reading, which the header of `saves` tells: a field added to a saved
//! structure is an `Option`, or takes `#[serde(default)]` where its type's default is the state
//! that an older save stands for, else `#[serde(default = "…")]`; a renamed field or variant keeps
//! its old name by `#[serde(alias = "…")]`; a removed field is passed over by the read. A removed
//! variant, a changed type, or a new field with no right state for older saves is a deliberate
//! break: it removes the recorded layouts that it cannot read, and its pull request names it.
//!
//! The layout knows a type by its name alone: two saved types of one name and of two formats fail
//! the trace, and one takes a name of its own (`#[serde(rename = "…")]`, which RON does not write).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde_reflection::{ContainerFormat, Format, Named, Registry, VariantFormat};

use super::{Character, Header, Hero, Live, Scripts, VERSION, World};

mod trace;

use trace::{layout_of, root};

/// How many times a sample takes a type within itself before the lists, maps and `Option`s
/// within it are left empty.
const DEPTH: usize = 2;

/// What a test that fails tells: the rule that keeps older saves reading.
const RULE: &str = "keep the saves of the layouts before it reading: a new field an Option, or \
    #[serde(default)] where its type's default is the state an older save stands for, else \
    #[serde(default = \"…\")]; a renamed field or variant #[serde(alias = \"…\")]. A deliberate \
    break (a removed variant, a changed type, a new field with no right state for older saves) \
    removes the layouts it cannot read from saves-layouts/ and is named in its pull request";

/// A sample's read with a type of today, which tells where it fails.
type Read = fn(&str) -> Result<(), String>;

/// A save's parts: the name of each one's type in a layout, and its read with today's type.
const PARTS: [(&str, Read); 6] = [
    ("Header", read::<Header>),
    ("Character", read::<Character>),
    ("Hero", read::<Hero>),
    ("SavedScripts", read::<Scripts>),
    ("World", read::<World>),
    ("Live", read::<Live>),
];

/// The parts that a layout of before them lacked, and what a save of it reads them from: the
/// name of that part's type and the read of its sample (#4192).
const OLDER: [(&str, &str, Read); 1] = [("Character", "Hero", read_older_character)];

/// A `hero.ron` of the version 92 or older read as a character, as a load reads one
/// (`Character::older`), its name and class the header's.
fn read_older_character(text: &str) -> Result<(), String> {
    Character::older(text, ("a", crate::game::Class::default()))
        .map(|_| ())
        .map_err(|error| format!("{error:#}"))
}

/// A sample read with today's type `T`: RON's error and the sample's line where it stands.
fn read<T: DeserializeOwned>(text: &str) -> Result<(), String> {
    ron::from_str::<T>(text).map(|_| ()).map_err(|error| {
        let line = text
            .lines()
            .nth(error.span.start.line.saturating_sub(1))
            .unwrap_or_default();
        format!("{} at `{}`", error.code, line.trim())
    })
}

/// The directory of the recorded layouts, a file each named by its version.
fn directory() -> PathBuf {
    opensacred_locate::checkout()
        .join("crates/opensacred-game")
        .join("saves-layouts")
}

/// The layout of every structure that a save holds, traced from their types: each container's
/// fields in order with their formats, each enum's variants.
fn layout() -> Registry {
    layout_of(|trace| {
        root::<Header>(trace)?;
        root::<Character>(trace)?;
        root::<Hero>(trace)?;
        root::<Scripts>(trace)?;
        root::<World>(trace)?;
        root::<Live>(trace)
    })
}

/// A layout's text as its file records it: a RON map of the containers by their names, one a
/// line.
fn text_of(layout: &Registry) -> String {
    let mut text = String::from("{\n");
    for (name, container) in layout {
        let name = ron::to_string(name).expect("a name writes");
        let container = ron::to_string(container).expect("a container writes");
        writeln!(text, "    {name}: {container},").expect("a string takes text");
    }
    text + "}\n"
}

/// Every recorded layout, by its version.
fn recorded() -> BTreeMap<u32, Registry> {
    let mut layouts = BTreeMap::new();
    for entry in fs::read_dir(directory()).expect("saves-layouts/ lists") {
        let path = entry.expect("saves-layouts/ lists").path();
        let version = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.parse().ok())
            .unwrap_or_else(|| panic!("{}: not named by a version", path.display()));
        let text = fs::read_to_string(&path).expect("a layout reads");
        let layout = ron::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        layouts.insert(version, layout);
    }
    layouts
}

/// The samples of a layout's container `name`, made of the layout alone: one for each variant of
/// its enum of the most variants, in which each enum takes its variant of that number, counted
/// round its variants.
fn samples(layout: &Registry, name: &str) -> Vec<String> {
    let most = layout
        .values()
        .map(|container| match container {
            ContainerFormat::Enum(variants) => variants.len(),
            _ => 1,
        })
        .max()
        .unwrap_or(1);
    (0..most)
        .map(|variant| {
            let mut sampler = Sampler {
                layout,
                variant,
                within: Vec::new(),
            };
            sampler
                .container(name)
                .unwrap_or_else(|| panic!("{name}: no sample of it"))
        })
        .collect()
}

/// A sample of a layout's values in RON, as a save writes them: every list and map with an
/// element, every `Option` `Some`, each enum's variant [`Sampler::variant`], every number 1 and
/// every string `"a"`, each field of a structure on a line of its own. A type within itself
/// [`DEPTH`] times makes none, so that the lists, maps and `Option`s about it are left empty,
/// and an enum takes the next variant that makes one.
struct Sampler<'a> {
    layout: &'a Registry,
    variant: usize,
    /// The types being made, outermost first.
    within: Vec<&'a str>,
}

impl<'a> Sampler<'a> {
    fn format(&mut self, format: &'a Format) -> Option<String> {
        Some(match format {
            Format::Variable(_) => return None,
            Format::TypeName(name) => return self.container(name),
            Format::Unit => "()".to_owned(),
            Format::Bool => "true".to_owned(),
            Format::I8
            | Format::I16
            | Format::I32
            | Format::I64
            | Format::I128
            | Format::U8
            | Format::U16
            | Format::U32
            | Format::U64
            | Format::U128 => "1".to_owned(),
            Format::F32 | Format::F64 => "1.0".to_owned(),
            Format::Char => "'a'".to_owned(),
            Format::Str => "\"a\"".to_owned(),
            Format::Bytes => "b\"a\"".to_owned(),
            Format::Option(inner) => self
                .format(inner)
                .map_or_else(|| "None".to_owned(), |value| format!("Some({value})")),
            Format::Seq(inner) => format!("[{}]", self.format(inner).unwrap_or_default()),
            Format::Map { key, value } => match (self.format(key), self.format(value)) {
                (Some(key), Some(value)) => format!("{{{key}: {value}}}"),
                _ => "{}".to_owned(),
            },
            Format::Tuple(formats) => format!("({})", self.all(formats)?),
            Format::TupleArray { content, size } => {
                let value = self.format(content)?;
                format!("({})", vec![value; *size].join(", "))
            }
        })
    }

    fn all(&mut self, formats: &'a [Format]) -> Option<String> {
        let values: Option<Vec<String>> =
            formats.iter().map(|format| self.format(format)).collect();
        Some(values?.join(", "))
    }

    fn fields(&mut self, fields: &'a [Named<Format>]) -> Option<String> {
        let mut text = String::from("(\n");
        for field in fields {
            let value = self.format(&field.value)?;
            writeln!(text, "{}: {value},", field.name).expect("a string takes text");
        }
        Some(text + ")")
    }

    fn container(&mut self, name: &'a str) -> Option<String> {
        if self.within.iter().filter(|within| **within == name).count() >= DEPTH {
            return None;
        }
        let container = self
            .layout
            .get(name)
            .unwrap_or_else(|| panic!("{name}: not in the layout"));
        self.within.push(name);
        let value = match container {
            ContainerFormat::UnitStruct => Some("()".to_owned()),
            ContainerFormat::NewTypeStruct(format) => {
                self.format(format).map(|value| format!("({value})"))
            }
            ContainerFormat::TupleStruct(formats) => {
                self.all(formats).map(|values| format!("({values})"))
            }
            ContainerFormat::Struct(fields) => self.fields(fields),
            ContainerFormat::Enum(variants) => self.enumerated(variants),
        };
        self.within.pop();
        value
    }

    fn enumerated(&mut self, variants: &'a BTreeMap<u32, Named<VariantFormat>>) -> Option<String> {
        let variants: Vec<&Named<VariantFormat>> = variants.values().collect();
        (0..variants.len()).find_map(|step| {
            let variant = variants[(self.variant + step) % variants.len()];
            let name = &variant.name;
            match &variant.value {
                VariantFormat::Variable(_) => None,
                VariantFormat::Unit => Some(name.clone()),
                VariantFormat::NewType(format) => {
                    self.format(format).map(|value| format!("{name}({value})"))
                }
                VariantFormat::Tuple(formats) => {
                    self.all(formats).map(|values| format!("{name}({values})"))
                }
                VariantFormat::Struct(fields) => {
                    self.fields(fields).map(|values| format!("{name}{values}"))
                }
            }
        })
    }
}

/// The samples of every recorded layout that do not read with today's types: the version, the
/// part, the sample's number and the error.
fn unread(layouts: &BTreeMap<u32, Registry>) -> Vec<String> {
    use std::collections::HashMap;

    use rayon::prelude::*;

    struct Check {
        version: u32,
        what: String,
        number: usize,
        reader: usize,
        sample: String,
    }
    let readers: Vec<Read> = PARTS
        .iter()
        .map(|(_, read)| *read)
        .chain(OLDER.iter().map(|(.., read)| *read))
        .collect();
    let checks: Vec<Check> = layouts
        .iter()
        .flat_map(|(&version, layout)| {
            let older = OLDER
                .into_iter()
                .enumerate()
                .filter(|(_, (part, ..))| !layout.contains_key(*part))
                .map(|(i, (part, from, _))| {
                    (from, PARTS.len() + i, format!("{part} of its {from}"))
                });
            let parts = PARTS
                .into_iter()
                .enumerate()
                .filter(|(_, (part, _))| layout.contains_key(*part))
                .map(|(i, (part, _))| (part, i, part.to_owned()));
            parts
                .chain(older)
                .flat_map(move |(part, reader, what)| {
                    samples(layout, part)
                        .into_iter()
                        .enumerate()
                        .map(move |(number, sample)| Check {
                            version,
                            what: what.clone(),
                            number,
                            reader,
                            sample,
                        })
                })
                .collect::<Vec<_>>()
        })
        .collect();
    // Deduplicate identical `(reader, sample)` pairs across versions and variants so each distinct
    // RON sample is deserialized once, in parallel.
    let unique: Vec<(usize, &str)> = checks
        .iter()
        .map(|check| (check.reader, check.sample.as_str()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let results: HashMap<(usize, &str), Option<String>> = unique
        .into_par_iter()
        .map(|(reader, sample)| ((reader, sample), (readers[reader])(sample).err()))
        .collect();
    checks
        .iter()
        .filter_map(|check| {
            let error = results
                .get(&(check.reader, check.sample.as_str()))
                .and_then(Option::as_ref)?;
            Some(format!(
                "{}.ron's {}, sample {}: {error}",
                check.version, check.what, check.number
            ))
        })
        .collect()
}

#[test]
fn the_saves_layout_is_recorded_for_its_version() {
    let layout = layout();
    if std::env::var_os("UPDATE_SAVES_LAYOUT").is_some() {
        fs::write(directory().join(format!("{VERSION}.ron")), text_of(&layout))
            .expect("saves-layouts/ takes the layout");
    }
    let layouts = recorded();
    let newest = layouts.keys().next_back().copied();
    assert_eq!(
        newest,
        Some(VERSION),
        "saves-layouts/ holds no layout of a version later than VERSION, and holds its own"
    );
    let differ: BTreeSet<&String> = layout
        .keys()
        .chain(layouts[&VERSION].keys())
        .filter(|name| layout.get(*name) != layouts[&VERSION].get(*name))
        .collect();
    assert!(
        differ.is_empty(),
        "the saved structures {differ:?} differ from saves-layouts/{VERSION}.ron: {RULE}; then raise \
         VERSION and record its layout with UPDATE_SAVES_LAYOUT=1 (only the layout written again, \
         the version kept, where nothing but a type's name changed, which a save's text holds not)"
    );
}

#[test]
fn every_recorded_layouts_samples_read_with_todays_types() {
    let layouts = recorded();
    assert!(
        layouts.contains_key(&VERSION),
        "saves-layouts/ holds VERSION's layout"
    );
    let unread = unread(&layouts);
    assert!(
        unread.is_empty(),
        "a save of a recorded layout would not load: {RULE}.\n{}",
        unread.join("\n")
    );
}

/// The samples of a layout that one type traced, read with another: the test of the guard
/// itself, on the mistakes that it catches and the changes that it lets pass.
#[expect(
    dead_code,
    reason = "the guard's types are read by serde alone: the tests tell which of them read"
)]
mod guard {
    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize)]
    struct Save {
        count: u32,
        kind: Kind,
        items: Vec<Item>,
        best: Option<Item>,
        tree: Tree,
    }

    #[derive(Deserialize)]
    enum Kind {
        Plain,
        Rich(u8),
        Grand { level: u32 },
    }

    #[derive(Deserialize)]
    struct Item {
        name: String,
        at: [f32; 2],
    }

    /// A type within itself, which the samples leave empty at their depth.
    #[derive(Deserialize)]
    struct Tree {
        children: Vec<Tree>,
        parent: Option<Box<Tree>>,
    }

    /// The layout of [`Save`].
    fn traced() -> Registry {
        layout_of(root::<Save>)
    }

    /// The samples of [`Save`]'s layout read with `T`.
    fn reads<T: DeserializeOwned>() -> Result<(), String> {
        samples(&traced(), "Save")
            .iter()
            .try_for_each(|sample| read::<T>(sample))
    }

    #[test]
    fn the_same_types_read_their_samples_every_variant_among_them() {
        let layout = traced();
        let samples = samples(&layout, "Save");
        assert_eq!(samples.len(), 3);
        for variant in [
            "kind: Plain,",
            "kind: Rich(1),",
            "kind: Grand(\nlevel: 1,\n),",
        ] {
            assert!(
                samples.iter().any(|sample| sample.contains(variant)),
                "{variant}"
            );
        }
        assert_eq!(reads::<Save>(), Ok(()));
        // The text recorded reads back as the layout.
        let back: Registry = ron::from_str(&text_of(&layout)).unwrap();
        assert_eq!(back, layout);
    }

    #[test]
    fn a_field_added_reads_older_saves_as_an_option_or_with_a_default() {
        fn one() -> f32 {
            1.0
        }
        #[derive(Deserialize)]
        struct Added {
            count: u32,
            extra: Option<u32>,
            #[serde(default)]
            more: Vec<u32>,
            #[serde(default = "one")]
            zoom: f32,
        }
        assert_eq!(reads::<Added>(), Ok(()));
        #[derive(Deserialize)]
        struct Required {
            count: u32,
            extra: u32,
        }
        let error = reads::<Required>().unwrap_err();
        assert!(error.contains("`extra`"), "{error}");
    }

    #[test]
    fn a_renamed_field_reads_older_saves_by_its_alias_alone() {
        #[derive(Deserialize)]
        struct Aliased {
            #[serde(alias = "count")]
            number: u32,
        }
        assert_eq!(reads::<Aliased>(), Ok(()));
        #[derive(Deserialize)]
        struct Renamed {
            number: u32,
        }
        let error = reads::<Renamed>().unwrap_err();
        assert!(error.contains("`number`"), "{error}");
    }

    #[test]
    fn a_removed_field_is_passed_over_and_a_changed_type_is_refused_by_its_line() {
        #[derive(Deserialize)]
        struct Removed {
            items: Vec<Item>,
        }
        assert_eq!(reads::<Removed>(), Ok(()));
        #[derive(Deserialize)]
        struct Retyped {
            count: String,
        }
        let error = reads::<Retyped>().unwrap_err();
        assert!(error.contains("`count: 1,`"), "{error}");
    }

    #[test]
    fn a_removed_variant_is_refused_by_its_name_and_an_added_one_reads() {
        #[derive(Deserialize)]
        enum Fewer {
            Plain,
            Rich(u8),
        }
        #[derive(Deserialize)]
        struct Removed {
            kind: Fewer,
        }
        let error = reads::<Removed>().unwrap_err();
        assert!(error.contains("`Grand`"), "{error}");
        #[derive(Deserialize)]
        enum More {
            Plain,
            Rich(u8),
            Grand { level: u32 },
            New,
        }
        #[derive(Deserialize)]
        struct Added {
            kind: More,
        }
        assert_eq!(reads::<Added>(), Ok(()));
    }
}
