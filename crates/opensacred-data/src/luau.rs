//! The scripts translated into Luau (#723, #720): the index of a tree's functions, by which the
//! runtime (`opensacred-scripts`) loads a function's file as it is first called, the names of
//! the files that the converter writes, and the calls of the record types ([`call_name`]), by
//! which the converter writes a record and the runtime takes it back ([`kind_of`]), with the keys
//! of a call's operands that keep their order ([`MARKS`], [`ORDER`]) and the list of the calls
//! that the game checks its scripts against ([`CALLS`], #1399).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A record's operand as script evaluation sees it: the translator's values (`opensacred-convert`'s
/// `luau`), shared between `opensacred-scripts` and `opensacred-rules`.
#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Nil,
    Bool(bool),
    Number(f64),
    Text(String),
    /// A tuple, or the values of a tag that repeats.
    List(Vec<Operand>),
    /// A record's operands by their tags (`_01`, `_2A`).
    Tags(BTreeMap<String, Operand>),
}

/// Expands `+Var(NAME)` in `name` with `var` (`ConstructVar` `0x460720`, from `0x472C4D` and
/// `0x4751C4`; docs/re/netscript.md, "Operand reader `FUN_00472BC0`"): each `+Var(NAME)` (case
/// aside) becomes the decimal value when `var` answers `Some(value)` and empty when `None`
/// (`0x460851`–`0x46092A`); a bare `+` without `Var(` is stripped (`0x46092C`–`0x46095B`), and
/// an unclosed `+Var(` stays as written (docs/decisions/netscript.md, "Unclosed +Var( left as
/// written").
pub fn expand(name: &str, mut var: impl FnMut(&str) -> Option<i32>) -> String {
    const MARK: &str = "var(";
    let mut out = String::new();
    let mut rest = name;
    while let Some((before, after_plus)) = rest.split_once('+') {
        out.push_str(before);
        if after_plus
            .get(..MARK.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(MARK))
        {
            let after = &after_plus[MARK.len()..];
            let Some((var_name, tail)) = after.split_once(')') else {
                out.push('+');
                out.push_str(after_plus);
                return out;
            };
            if let Some(value) = var(var_name) {
                out.push_str(&value.to_string());
            }
            rest = tail;
        } else {
            rest = after_plus;
        }
    }
    out.push_str(rest);
    out
}

/// The index of a tree's functions, `index.ron` in its directory: for each name the functions of
/// that name in the tree's order, a name that several share (the quests' `ToDo:-1.1`, 1,986
/// functions of 142 names in a campaign tree) by each of them (the client's lookup by name,
/// `0x460590`, takes the first; docs/re/netscript.md, "Quests").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Index {
    pub functions: BTreeMap<String, Vec<Entry>>,
    /// The tree's files whose bytecode another tree's directory holds, each by the tree, in the
    /// game's assets alone (#2648): `build` packs a file that several trees share at one path, the
    /// same source, once, in the first of them by name, and the others' indices name it here.
    /// The masters' indices have none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shared: BTreeMap<String, String>,
    /// Where each function whose first record is a `Teleport` (46) leads, by the function's
    /// name, the first function of a name alone (#3419): by which the compass's markers find the
    /// way across a dungeon's mouth among the base triggers' functions (`0x4A5420`, `0x4A4E20`;
    /// docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)"), which the game
    /// cannot read from their bytecode. None in an index written before it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub leads: BTreeMap<String, Lead>,
    /// The places that the tree's `DefPos`s (23) define, as its load keeps them before any record
    /// runs, whatever the flow (`0x46F9B0`, `0x45F220`; docs/re/netscript.md, "The tree's load and
    /// its tables"): by each name lower-cased the numbers of its last definition in the start's
    /// and then the functions' order, which the game cannot read from their bytecode. None in an
    /// index written before it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub places: BTreeMap<String, Vec<i32>>,
    /// The quests' ids by their lower-cased names (`0xAABF18`; docs/re/netscript.md, "Quests"),
    /// excluding quest 0: used by `ExitQuest` and `LoseQuest` (`0x48EE20`) when a `0x01` operand
    /// names a quest. None in an index written before it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quest_names: BTreeMap<String, u32>,
    /// The dialogues' table entries (type 40, `Body::Dialog`) of `StartCode` and then `FunkCode`
    /// in file order (`0x46F9B0`; docs/re/netscript.md, "The tree's load and its tables"): each
    /// entry's name and icon (`values[1]`), without the doubled slot 0, which the game prepends
    /// on load. None in an index written before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dialogues: Vec<(String, i32)>,
    /// The `TriggerPatch` (50, `0x496F20`) cells of `StartCode` and then `FunkCode` in file order
    /// (`0x46F9B0`; docs/re/netscript.md, "The tree's load and its tables"): each trigger's
    /// lower-cased name and `(x, y, floor)` cell. None in an index written before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trigger_patches: Vec<(String, (i32, i32, i32))>,
    /// The base triggers' bound functions from `StartCode` type-39 records (`0x4918B0`,
    /// `0xAB44AC`; docs/re/netscript.md, "Base triggers") in `StartCode` order: each trigger's
    /// lower-cased name and its function's name. None in an index written before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers: Vec<(String, String)>,
}

/// Where a `Teleport` leads, as its record names it: its last operand of the tags `0x04`,
/// `0x0C`, `0x0D` and `0x20` in the record's order (`0x472BC0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub enum Lead {
    /// A cell and its layer, of `0x04`, `0x0C` or `0x0D`, the layer 0 where it is missing.
    Cell(i32, i32, i32),
    /// The place of a `DefPos` name, of `0x04`, `0x0C` or `0x0D`, which the play resolves.
    Place(String),
    /// A place in world units on the ground and its layer, `0x20`.
    Point(i32, i32, i32),
}

/// A function in a tree's sources: its file and its key in the file's table, its name or, for a
/// name that the file holds already, the name and `#<n>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Entry {
    pub file: String,
    pub key: String,
}

/// The index's file in a tree's directory.
pub const INDEX: &str = "index.ron";

/// The extension of a source's bytecode, which stage B compiles.
pub const BYTECODE: &str = "luauc";

/// The key of a record's operands that lists its markers' tags in their order, for a record of
/// two markers or more (#993): the operands' table keeps no order of its keys.
pub const MARKS: &str = "marks";

/// The key of a record's operands that lists the tags of its operands (valued and markers alike)
/// in their order, a tag for each, for a record of [`ORDERED`] whose order differs from its
/// tags' (#1835, #6006).
pub const ORDER: &str = "order";

/// The record types whose handlers read their operands in stream order across tags, so that their
/// calls keep it ([`ORDER`]): `SetNPCState` (3, `0x48BB40`, `0x7F`/`0x80` sharing `+0x14C`),
/// `SetBaseTrigger` (4, `0x4819A0`, mixed `0x0C`/`0x04` corners), `SetTriggerState` (49,
/// `0x4968A0`, state markers and `0x0B`), `Attack` (92, `0x4A2B40`, whose first `0x01` or
/// `0x11` is the attacker and the next the target; #1835), `AutoSave` (121, `0x4AC740`,
/// `0x16`/`0x1D`/`0x1E` last read), and `MachVersteck` (140, `0x4B0C00`, `0x01`/`0x1D`/`0x1E`
/// sharing its 5 name slots).
pub const ORDERED: [u16; 6] = [3, 4, 49, 92, 121, 140];

/// The record type of the dialogues' table's entries, whose call is [`DIALOG_ENTRY`].
pub const DIALOG: u16 = 40;
/// The call of a dialogues' table's entry, `dialog_entry { name = …, values = { … } }`.
pub const DIALOG_ENTRY: &str = "dialog_entry";

/// The calls of the record types whose keywords are German words, by names of the project's own
/// in English (#1388), each after the original's keyword.
pub const ENGLISH: &[(u16, &str)] = &[
    (14, "delete_function_block"), // DeleteFunktionBlock
    (22, "call_function"),         // CallFunktion
    (27, "max_open"),              // MaxOffen
    (29, "rescue_mission"),        // Rettungsmission
    (30, "to_do_blocks"),          // ToDoBloecke
    (32, "rewards"),               // Belohnungen
    (34, "treasure_hunt"),         // Schatzsuche
    (36, "add_trade"),             // AddHandel
    (63, "quest_compass_pos"),     // QuestKompassPos
    (64, "quest_compass_obj"),     // QuestKompassObj
    (99, "particles"),             // Partikel
    (101, "kill_npc"),             // Toete_NPC
    (102, "escort"),               // Begleite
    (114, "weapon_pool"),          // Waffenpool
    (123, "penalties"),            // Strafen
    (124, "free_region"),          // RegionFrei
    (125, "prize"),                // Gewinn
    (140, "make_hiding_place"),    // MachVersteck
];

/// The English call of a record type of a German keyword ([`ENGLISH`]).
fn english(kind: u16) -> Option<&'static str> {
    ENGLISH
        .iter()
        .find(|&&(k, _)| k == kind)
        .map(|&(_, call)| call)
}

/// The call of a record type in Luau: its first keyword in snake case
/// ([`crate::netscript::name`]) or, for a German one, its English name ([`ENGLISH`]), `type<n>`
/// for the types 39 and 47, which have none, and [`DIALOG_ENTRY`] for the dialogues' entries; none
/// for any other: the flow's types 0, 41 and 42, which have no keyword, and a number of no type.
/// The flow's `IF`, `ELSE` and `ELSEIF` have keywords and so calls here (`if`, `else`, `elseif`),
/// which the translation, writing them as Luau's flow, never makes.
pub fn call_name(kind: u16) -> Option<String> {
    match (kind, crate::netscript::name(kind)) {
        (DIALOG, _) => Some(DIALOG_ENTRY.to_owned()),
        (39 | 47, _) => Some(format!("type{kind}")),
        (_, Some(keyword)) => Some(english(kind).map_or_else(|| snake(keyword), str::to_owned)),
        (_, None) => None,
    }
}

/// The record type of a call in Luau ([`call_name`]); a German keyword in snake case names none.
pub fn kind_of(call: &str) -> Option<u16> {
    match call {
        DIALOG_ENTRY => Some(DIALOG),
        "type39" => Some(39),
        "type47" => Some(47),
        _ => ENGLISH
            .iter()
            .find(|&&(_, english)| english == call)
            .map(|&(kind, _)| kind)
            .or_else(|| {
                crate::netscript::KEYWORDS
                    .iter()
                    .find(|&&(keyword, kind)| english(kind).is_none() && snake(keyword) == call)
                    .map(|&(_, kind)| kind)
            }),
    }
}

/// The file beside the trees (`netscript/calls.ron`) that lists the calls the converter translated
/// the scripts with ([`calls`]), which the game compares with its own as it loads them (#1399).
pub const CALLS: &str = "calls.ron";

/// The call of every record type that has one ([`call_name`]), by its type.
pub fn calls() -> BTreeMap<u16, String> {
    crate::netscript::KEYWORDS
        .iter()
        .map(|&(_, kind)| kind)
        .chain([DIALOG, 39, 47])
        .filter_map(|kind| call_name(kind).map(|call| (kind, call)))
        .collect()
}

/// The record types whose calls differ between `ours` and `theirs`: each with its call on either
/// side, none where that side has none.
pub fn differing_calls<'a>(
    ours: &'a BTreeMap<u16, String>,
    theirs: &'a BTreeMap<u16, String>,
) -> Vec<(u16, Option<&'a str>, Option<&'a str>)> {
    let kinds: std::collections::BTreeSet<u16> =
        ours.keys().chain(theirs.keys()).copied().collect();
    kinds
        .into_iter()
        .filter_map(|kind| {
            let (a, b) = (ours.get(&kind), theirs.get(&kind));
            (a != b).then(|| (kind, a.map(String::as_str), b.map(String::as_str)))
        })
        .collect()
}

/// A keyword in snake case: `CreateNPC` → `create_npc`, `NPC_TalkTo` → `npc_talk_to`.
pub fn snake(keyword: &str) -> String {
    let chars: Vec<char> = keyword.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let before = i.checked_sub(1).map(|j| chars[j]);
            let after = chars.get(i + 1).copied();
            let starts_word = match before {
                Some(b) if b.is_ascii_lowercase() || b.is_ascii_digit() => true,
                Some(b) if b.is_ascii_uppercase() => after.is_some_and(|a| a.is_ascii_lowercase()),
                _ => false,
            };
            if starts_word && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_type_and_its_call_name_each_other() {
        assert_eq!(snake("CreateNPC"), "create_npc");
        assert_eq!(snake("NPC_TalkTo"), "npc_talk_to");
        assert_eq!(snake("SetUpQuest"), "set_up_quest");
        for kind in [1, 3, 8, 20, 21, 23, 45, 48, 50, 51, 72, 100, 114, 115, 137] {
            let call = call_name(kind).unwrap();
            assert_eq!(kind_of(&call), Some(kind), "{call}");
        }
        assert_eq!(call_name(40).as_deref(), Some("dialog_entry"));
        assert_eq!(kind_of("type39"), Some(39));
        // `DelNPC` and `DelOBJ` share their type, called by the first.
        assert_eq!(call_name(55).as_deref(), Some("del_npc"));
        assert_eq!(call_name(58), Some("if".to_owned()));
        assert_eq!(kind_of("no_such_record"), None);
    }

    #[test]
    fn the_german_keywords_are_called_in_english() {
        assert_eq!(call_name(125).as_deref(), Some("prize"));
        assert_eq!(call_name(124).as_deref(), Some("free_region"));
        assert_eq!(call_name(101).as_deref(), Some("kill_npc"));
        for &(kind, call) in ENGLISH {
            let keyword = crate::netscript::name(kind).unwrap();
            assert_ne!(snake(keyword), call, "{keyword}");
            assert_eq!(kind_of(&snake(keyword)), None, "{keyword}");
            assert_eq!(kind_of(call), Some(kind), "{call}");
        }
        // Every call names its type back, and no two types share one.
        let mut calls = std::collections::BTreeSet::new();
        for kind in 0..141 {
            if let Some(call) = call_name(kind) {
                assert_eq!(kind_of(&call), Some(kind), "{call}");
                assert!(calls.insert(call));
            }
        }
    }

    #[test]
    fn the_calls_list_every_type_that_has_one() {
        let all = calls();
        let named: BTreeMap<u16, String> = (0..=u16::MAX)
            .filter_map(|kind| call_name(kind).map(|call| (kind, call)))
            .collect();
        assert_eq!(all, named);
        assert_eq!(all.get(&125).map(String::as_str), Some("prize"));
        assert_eq!(all.get(&DIALOG).map(String::as_str), Some(DIALOG_ENTRY));
        assert!(ORDERED.contains(&121));
        assert!(ORDERED.contains(&140));
        assert!(differing_calls(&all, &all).is_empty());
    }

    #[test]
    fn calls_that_differ_are_named_with_each_side() {
        let ours = calls();
        let mut theirs = ours.clone();
        theirs.insert(125, "gewinn".to_owned());
        theirs.remove(&124);
        theirs.insert(999, "new_call".to_owned());
        assert_eq!(
            differing_calls(&ours, &theirs),
            [
                (124, Some("free_region"), None),
                (125, Some("prize"), Some("gewinn")),
                (999, None, Some("new_call")),
            ]
        );
    }

    #[test]
    fn expand_substitutes_var_drops_unset_and_keeps_unclosed() {
        let lookup = |k: &str| match k {
            "GNr" => Some(11),
            "Neg" => Some(-3),
            _ => None,
        };
        assert_eq!(expand("plain", lookup), "plain");
        assert_eq!(expand("grab_+Var(GNr)_end", lookup), "grab_11_end");
        assert_eq!(expand("a_+VAR(Neg)_+var(Missing)!", lookup), "a_-3_!");
        assert_eq!(expand("a+b+Var(GNr)", lookup), "ab11");
        assert_eq!(expand("head+Var(Unclosed", lookup), "head+Var(Unclosed");
    }
}
