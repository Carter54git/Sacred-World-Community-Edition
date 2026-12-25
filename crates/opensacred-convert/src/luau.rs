//! NetScript translated into Luau (#723; docs/re/netscript.md, docs/02 §7): each tree's scripts
//! and function blocks as Luau sources, the masters that stage B compiles into the game's
//! bytecode.
//!
//! A tree's sources lie in a directory of its own: `start.luau` holds the start script and the
//! starting quest flags (`StartCode`, `QuestCode`); `sectors/<n>.luau` a sector's `Sector<n>Init`
//! and `…Enter`; `regions/<n>.luau` a region's `Region<n>Init`; `quests/<id>.luau` the functions
//! of a quest; `functions/<shape>.luau` the other functions of one name's shape, the name with its
//! numbers taken out (`fillchest_chestR.luau` for every `fillchest_chestR<n>_<m>`), shapes that
//! differ in case alone sharing the first's file (`Help45` and `help46` in `Help.luau`, #1043),
//! which a file system blind to case would otherwise make one. Each file returns a table of its
//! functions by their names, and `index.ron` names the file of every
//! function, by which the engine loads a function as it is first called.
//!
//! A function's flow is structured as the walker runs it (`flow`): its conditions and guards
//! become tests (`if test { … } then`, `if not group_is_dead { … } then return false end`), a
//! block 41 `if block(n) then`, its ends `return true`, `return false`, `return "done"` and
//! `return "again"`. Every other record is a call named by its type's keyword in snake case
//! (`CreateNPC` → `create_npc`), a German keyword by a name in English (`Gewinn` → `prize`,
//! #1388), and `type39`, `type47` and `dialog_entry` for the types without one,
//! its operands a table keyed by their tags (`_01`, `_2A`), a tag that repeats a list of its
//! values in their order, a record of two markers or more `marks`, their tags in their order
//! (#993), and an `Attack` whose valued operands' tags do not rise `order`, those tags in their
//! order (#1835); `CallFunktion` is `call("name", { … })` where it names one,
//! `call_function { … }` where it does not. A value is a
//! number, a string,
//! `true` for a marker, a list for a tuple, `var("name")` for a variable, and a number's
//! expression (`A+VAR(B)`), whose value the client looks up in the variables, `var("A+Var(B)",
//! n)`; a string built at run time (`Res:…+VAR(…)`) stays the string the engine expands;
//! a payload the client reads from past its record's end is `truncated()`. The translation is
//! strict: a record of no type it knows, an expression it cannot read or a flow that does not
//! structure fails it, naming the tree, the function and the record.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use opensacred_data::netscript::{Body, Operand, Record, Tree, Value};

use crate::flow::{Ending, Stmt, Test, structure};

pub use opensacred_data::luau::{BYTECODE, Entry, INDEX, Index, Lead, MARKS, ORDER, ORDERED};

/// The Luau bytecode of `source` (`mlua`'s compiler, Luau's own); an error where it does not
/// compile.
pub fn compile(source: &str) -> Result<Vec<u8>> {
    mlua::chunk::Compiler::new()
        .compile(source)
        .map_err(|e| anyhow::anyhow!("compiling Luau: {e}"))
}

/// The name of the start script and of the starting quest flags among a tree's functions.
pub const START: &str = "StartCode";
pub const QUEST_FLAGS: &str = "QuestCode";

/// The record types the translation writes as the flow, not as calls.
const IF: u16 = 58;
const ELSE: u16 = 59;
const ELSEIF: u16 = 66;
const BLOCK: u16 = 41;
const BLOCK_END: u16 = 42;
const CALL: u16 = 22;

/// The Luau name of a record type: its keyword in snake case or a German one's in English,
/// `type<n>` or `dialog_entry` for the types without one (`opensacred_data::luau::call_name`);
/// none for those of the flow.
fn call_name(kind: u16) -> Result<String> {
    if matches!(kind, IF | ELSE | ELSEIF | BLOCK | BLOCK_END | 0) {
        bail!("the record type {kind} is the flow's, not a call");
    }
    opensacred_data::luau::call_name(kind).with_context(|| format!("no record type {kind}"))
}

/// A Luau string literal of `text`.
fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A list of the numbers `values`.
fn list<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("{{ {} }}", items.join(", "))
}

/// The Luau expression of a number's expression `A+VAR(B)…` (the operand reader `0x473C48`):
/// validates the parts and emits `var(expr, default)` so the runtime expands `+Var(…)` via
/// `ConstructVar` (`0x460720`, deleting unset inner variables) and keeps `default` when the outer
/// variable is unset.
fn expression(text: &str, default: i32) -> Result<String> {
    for part in text.split('+') {
        let upper = part.to_ascii_uppercase();
        if upper.starts_with("VAR(") && part.ends_with(')') {
            continue;
        }
        if !part.is_empty() && !part.contains(['(', ')']) {
            continue;
        }
        bail!("the expression {text:?} does not read as names and VAR(…)");
    }
    Ok(format!("var({}, {default})", string(text)))
}

/// The Luau value of an operand's payload.
fn value(value: &Value) -> Result<String> {
    Ok(match value {
        Value::Marker => "true".to_owned(),
        Value::U8(v) => v.to_string(),
        Value::U16(v) => v.to_string(),
        Value::I32(v) => v.to_string(),
        Value::U16x2(v) => list(v),
        Value::U16x4(v) => list(v),
        Value::I32x2(v) => list(v),
        Value::I32x3(v) => list(v),
        Value::I32x4(v) => list(v),
        Value::Str(s) | Value::Name(s) => string(s),
        Value::Strs(a, b) => format!("{{ {}, {} }}", string(a), string(b)),
        Value::NumStr {
            number,
            text,
            expression: None,
        } => format!("{{ {number}, {} }}", string(text)),
        Value::NumStr {
            number,
            text,
            expression: Some(e),
        } => format!("{{ {}, {} }}", expression(e, *number)?, string(text)),
        Value::Variable(name) => format!("var({})", string(name)),
        Value::Flag { flag, text: None } => flag.to_string(),
        Value::Flag {
            flag,
            text: Some(text),
        } => format!("{{ {flag}, {} }}", string(text)),
        // The payload the client reads from past the record's end, for the engine: the 11
        // `TriggerPatch` records' last 0x2A (docs/re/netscript.md, "Operand reader
        // `FUN_00472BC0`", the truncated operands), which the repairs give their cell before the
        // translation (`script_repairs::CELLS`), so that the release's trees hold none.
        Value::Truncated => "truncated()".to_owned(),
    })
}

/// The table of `operands`, keyed by their tags, a tag that repeats a list of its values; and, for
/// a record of two markers or more, `marks`, the markers' tags in their order (#993): the table's
/// keys keep none, and `CreateNPC` and `SetNPCState` take the last of their mode's and their
/// hostility's markers (`0x482510`, `0x4839F6`). Where `ordered` and the operands' tags (valued
/// and markers alike) do not follow one another upwards, `order`, those tags in their order
/// (#1835, #6006).
fn operands_table(operands: &[Operand], ordered: bool) -> Result<String> {
    let mut by_tag: BTreeMap<u8, Vec<String>> = BTreeMap::new();
    for operand in operands {
        by_tag
            .entry(operand.tag)
            .or_default()
            .push(value(&operand.value).with_context(|| format!("its tag {:02X}", operand.tag))?);
    }
    if by_tag.is_empty() {
        return Ok("{}".to_owned());
    }
    let mut fields: Vec<String> = by_tag
        .into_iter()
        .map(|(tag, values)| match <[String; 1]>::try_from(values) {
            Ok([one]) => format!("_{tag:02X} = {one}"),
            Err(values) => format!("_{tag:02X} = {{ {} }}", values.join(", ")),
        })
        .collect();
    let marks: Vec<String> = operands
        .iter()
        .filter(|operand| operand.value == Value::Marker)
        .map(|operand| format!("0x{:02X}", operand.tag))
        .collect();
    if marks.len() > 1 {
        fields.push(format!("{MARKS} = {{ {} }}", marks.join(", ")));
    }
    let all: Vec<u8> = operands.iter().map(|operand| operand.tag).collect();
    if ordered && !all.is_sorted() {
        let order: Vec<String> = all.iter().map(|tag| format!("0x{tag:02X}")).collect();
        fields.push(format!("{ORDER} = {{ {} }}", order.join(", ")));
    }
    Ok(format!("{{ {} }}", fields.join(", ")))
}

/// The call of a record run for what it does, or tested for its result.
fn call(record: &Record) -> Result<String> {
    match &record.body {
        // A `CallFunktion` that names its function first; the 22 that name none stay as they are.
        Body::Operands(operands)
            if record.kind == CALL
                && matches!(
                    operands.first(),
                    Some(Operand {
                        value: Value::Str(_),
                        ..
                    })
                ) =>
        {
            let (name, rest) = match operands.split_first() {
                Some((
                    Operand {
                        value: Value::Str(name),
                        ..
                    },
                    rest,
                )) => (name, rest),
                _ => bail!("a CallFunktion names no function first"),
            };
            if rest.is_empty() {
                Ok(format!("call({})", string(name)))
            } else {
                Ok(format!(
                    "call({}, {})",
                    string(name),
                    operands_table(rest, false)?
                ))
            }
        }
        Body::Operands(operands) if matches!(record.kind, IF | ELSEIF) => {
            Ok(format!("test {}", operands_table(operands, false)?))
        }
        Body::Operands(operands) => Ok(format!(
            "{} {}",
            call_name(record.kind)?,
            operands_table(operands, ORDERED.contains(&record.kind))?
        )),
        Body::Dialog { name, values } => Ok(format!(
            "dialog_entry {{ name = {}, values = {} }}",
            string(name),
            list(values)
        )),
        Body::Block(selector) => Ok(format!("block({selector})")),
    }
}

/// The Luau of a function's end.
fn ending(ending: Ending) -> &'static str {
    match ending {
        Ending::Ran => "return true",
        Ending::Stopped => "return false",
        Ending::Done => "return \"done\"",
        Ending::Again => "return \"again\"",
    }
}

/// Writes the statements `stmts` of the function of `records`, indented by `depth`.
fn statements(out: &mut String, depth: usize, records: &[Record], stmts: &[Stmt]) -> Result<()> {
    let indent = "    ".repeat(depth);
    let test = |test: &Test| {
        let (Test::Condition(i) | Test::Guard(i) | Test::Block(i)) = *test;
        call(&records[i]).with_context(|| format!("its record {i}"))
    };
    for (n, stmt) in stmts.iter().enumerate() {
        match stmt {
            Stmt::Run(i) => {
                let line = call(&records[*i]).with_context(|| format!("its record {i}"))?;
                let _ = writeln!(out, "{indent}{line}");
            }
            Stmt::Return(end) => {
                let _ = writeln!(out, "{indent}{}", ending(*end));
                // Luau allows nothing after a return in its block.
                if n + 1 < stmts.len() {
                    bail!("a statement follows a return");
                }
            }
            Stmt::If {
                test: tested,
                then,
                otherwise,
            } => {
                let (head, then, otherwise) = if then.is_empty() {
                    ("if not ", otherwise, then)
                } else {
                    ("if ", then, otherwise)
                };
                let _ = writeln!(out, "{indent}{head}{} then", test(tested)?);
                statements(out, depth + 1, records, then)?;
                let mut rest = otherwise;
                // A test alone in an `else` is an `elseif`.
                while let [
                    Stmt::If {
                        test: tested,
                        then,
                        otherwise,
                    },
                ] = rest.as_slice()
                    && !then.is_empty()
                {
                    let _ = writeln!(out, "{indent}elseif {} then", test(tested)?);
                    statements(out, depth + 1, records, then)?;
                    rest = otherwise;
                }
                if !rest.is_empty() {
                    let _ = writeln!(out, "{indent}else");
                    statements(out, depth + 1, records, rest)?;
                }
                let _ = writeln!(out, "{indent}end");
            }
        }
    }
    Ok(())
}

/// Writes the function `name` of `records` into a file's table.
fn function(out: &mut String, name: &str, records: &[Record]) -> Result<()> {
    let stmts = structure(records)?;
    let _ = writeln!(out, "F[{}] = function()", string(name));
    statements(out, 1, records, &stmts)?;
    let _ = writeln!(out, "end\n");
    Ok(())
}

/// The record type `DefPos`.
const DEF_POS: u16 = 23;

/// The places that the `DefPos`s of `tree`'s start and then its functions define, each by its
/// first name (`0x01`) lower-cased, as a run of the record keeps them (`0x478780`): its numbers
/// the first four of its `0x0B`s other than −1, or, of a second name, that place's first three so
/// far, a number it lacks and the level −1, the record dropped where it gives no x and y or none
/// is named so; a name defined again
/// takes its later numbers, as the tree's load reads `StartCode.bin` and then `FunkCode.bin`
/// through (`0x45F220`; docs/re/netscript.md, "The tree's load and its tables").
fn places(tree: &Tree) -> BTreeMap<String, Vec<i32>> {
    let mut places: BTreeMap<String, Vec<i32>> = BTreeMap::new();
    let records = tree
        .start
        .iter()
        .chain(tree.functions.iter().flat_map(|function| &function.records));
    for record in records.filter(|record| record.kind == DEF_POS) {
        let Body::Operands(operands) = &record.body else {
            continue;
        };
        let names: Vec<String> = operands
            .iter()
            .filter_map(|operand| match (operand.tag, &operand.value) {
                (0x01, Value::Str(name)) => Some(name.to_lowercase()),
                _ => None,
            })
            .collect();
        let numbers = match names.as_slice() {
            [] => continue,
            [_] => {
                let numbers: Vec<i32> = operands
                    .iter()
                    .filter(|operand| operand.tag == 0x0B)
                    .flat_map(|operand| match &operand.value {
                        Value::I32(n) => vec![*n],
                        Value::I32x2(n) => n.to_vec(),
                        Value::I32x3(n) => n.to_vec(),
                        Value::I32x4(n) => n.to_vec(),
                        _ => Vec::new(),
                    })
                    .filter(|&n| n != -1)
                    .take(4)
                    .collect();
                if numbers.len() < 2 {
                    continue;
                }
                numbers
            }
            [_, like, ..] => {
                let Some(numbers) = places.get(like) else {
                    continue;
                };
                (0..3)
                    .map(|i| numbers.get(i).copied().unwrap_or(-1))
                    .chain([-1])
                    .collect()
            }
        };
        places.insert(names[0].clone(), numbers);
    }
    places
}

/// The record type `TriggerPatch` and `StartCode` base-trigger binding (type 39, `0x4918B0`).
const TRIGGER_PATCH: u16 = 50;
const TRIGGER_BIND: u16 = 39;

/// The base triggers' bound functions from `tree.start`'s type-39 records (`0x4918B0`, `0xAB44AC`;
/// docs/re/netscript.md, "Base triggers"), preserving `StartCode` order: `(lower_cased_trigger,
/// function_name)`.
fn triggers(tree: &Tree) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for record in tree
        .start
        .iter()
        .filter(|record| record.kind == TRIGGER_BIND)
    {
        let Body::Operands(operands) = &record.body else {
            continue;
        };
        let Some(trigger) =
            operands
                .iter()
                .find_map(|operand| match (operand.tag, &operand.value) {
                    (0x01, Value::Str(name) | Value::Name(name)) => Some(name.to_lowercase()),
                    _ => None,
                })
        else {
            continue;
        };
        let Some(function) =
            operands
                .iter()
                .find_map(|operand| match (operand.tag, &operand.value) {
                    (0x0B, Value::I32(index)) => usize::try_from(*index)
                        .ok()
                        .and_then(|index| tree.functions.get(index))
                        .map(|function| function.name.clone()),
                    _ => None,
                })
        else {
            continue;
        };
        out.push((trigger, function));
    }
    out
}

/// The dialogues' table entries (type 40, `Body::Dialog`) of `tree`'s start and then its
/// functions, in file order (`0x46F9B0`; docs/re/netscript.md, "The tree's load and its tables").
fn dialogues(tree: &Tree) -> Vec<(String, i32)> {
    tree.start
        .iter()
        .chain(tree.functions.iter().flat_map(|function| &function.records))
        .filter_map(|record| match &record.body {
            Body::Dialog { name, values } => Some((name.clone(), values[1])),
            _ => None,
        })
        .collect()
}

/// The `TriggerPatch` (50, `0x496F20`) cells of `tree`'s start and then its functions, in file
/// order (`0x46F9B0`; docs/re/netscript.md, "The tree's load and its tables"): each trigger's
/// lower-cased name and its `(x, y, floor)` cells.
fn trigger_patches(tree: &Tree) -> Vec<(String, (i32, i32, i32))> {
    let mut out = Vec::new();
    let records = tree
        .start
        .iter()
        .chain(tree.functions.iter().flat_map(|function| &function.records));
    for record in records.filter(|record| record.kind == TRIGGER_PATCH) {
        let Body::Operands(operands) = &record.body else {
            continue;
        };
        let Some(name) = operands
            .iter()
            .find_map(|operand| match (operand.tag, &operand.value) {
                (0x01, Value::Str(name)) => Some(name.to_lowercase()),
                _ => None,
            })
        else {
            continue;
        };
        for operand in operands {
            if let (0x2A, Value::I32x3([x, y, floor])) = (operand.tag, &operand.value) {
                out.push((name.clone(), (*x, *y, *floor)));
            }
        }
    }
    out
}

/// The record type `Teleport`.
const TELEPORT: u16 = 46;
/// A `Teleport`'s tags of a cell or a place's name, and of a place in world units.
const CELL_TAGS: [u8; 3] = [0x04, 0x0C, 0x0D];
const POINT_TAG: u8 = 0x20;

/// Where a function of the records `records` leads, where its first is a `Teleport`: its last
/// operand of a cell, a place's name or a place in world units, in the record's order, as the
/// markers' way in reads it (`0x472BC0`, `0x4A5938`; docs/re/interface.md, "The markers
/// (`sdk_MARKER_RESOLVE`, `0x4A5980`)"; docs/decisions/interface.md, "Compass points at the way
/// out of a dungeon"). A `Teleport` without a destination operand yields `None`.
fn lead(records: &[Record]) -> Option<Lead> {
    let first = records.first().filter(|r| r.kind == TELEPORT)?;
    let Body::Operands(operands) = &first.body else {
        return None;
    };
    operands.iter().rev().find_map(|operand| {
        let cell = CELL_TAGS.contains(&operand.tag);
        match &operand.value {
            Value::I32x3([x, y, layer]) if cell => Some(Lead::Cell(*x, *y, *layer)),
            Value::I32x2([x, y]) if cell => Some(Lead::Cell(*x, *y, 0)),
            Value::U16x2([x, y]) if cell => Some(Lead::Cell(i32::from(*x), i32::from(*y), 0)),
            Value::Str(name) | Value::Name(name) if cell => Some(Lead::Place(name.clone())),
            Value::I32x3([x, y, layer]) if operand.tag == POINT_TAG => {
                Some(Lead::Point(*x, *y, *layer))
            }
            _ => None,
        }
    })
}

/// The file of the function `name` of the quest `quest` (−1 for none) within a tree's directory.
fn file_of(name: &str, quest: i32) -> String {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if let Some(n) = name
        .strip_prefix("Sector")
        .and_then(|rest| {
            rest.strip_suffix("Init")
                .or_else(|| rest.strip_suffix("Enter"))
        })
        .filter(|n| digits(n))
    {
        return format!("sectors/{n}.luau");
    }
    if let Some(n) = name
        .strip_prefix("Region")
        .and_then(|rest| rest.strip_suffix("Init"))
        .filter(|n| digits(n))
    {
        return format!("regions/{n}.luau");
    }
    if quest >= 0 {
        return format!("quests/{quest}.luau");
    }
    // The name's shape: its numbers out, what a file's name cannot hold made `_`, one `_` at a
    // time.
    let mut shape = String::new();
    for c in name.chars() {
        match c {
            c if c.is_ascii_digit() => {}
            c if c.is_ascii_alphanumeric() || c == '_' => shape.push(c),
            _ => {
                if !shape.ends_with('_') {
                    shape.push('_');
                }
            }
        }
    }
    let parts: Vec<&str> = shape.split('_').filter(|part| !part.is_empty()).collect();
    let shape = if parts.is_empty() {
        "_".to_owned()
    } else {
        parts.join("_")
    };
    format!("functions/{shape}.luau")
}

/// The Luau sources of a tree from `source`, by their paths within its directory, and its
/// index; an error names the function and the record that do not translate.
pub fn translate(source: &str, tree: &Tree) -> Result<(BTreeMap<String, String>, Index)> {
    let mut groups: BTreeMap<String, Vec<(String, &[Record])>> = BTreeMap::new();
    // Each file by its name lower-cased, the first spelling kept for the later ones (#1043).
    let mut spelt: BTreeMap<String, String> = BTreeMap::new();
    let mut quest_names: BTreeMap<String, u32> = BTreeMap::new();
    for quest in &tree.quests {
        if quest.id != 0 && !quest.name.is_empty() {
            quest_names
                .entry(quest.name.to_lowercase())
                .or_insert(quest.id);
        }
    }
    let mut index = Index {
        places: places(tree),
        quest_names,
        dialogues: dialogues(tree),
        trigger_patches: trigger_patches(tree),
        triggers: triggers(tree),
        ..Index::default()
    };
    let named = [(START, -1, &tree.start), (QUEST_FLAGS, -1, &tree.quest)]
        .into_iter()
        .chain(
            tree.functions
                .iter()
                .map(|f| (f.name.as_str(), f.quest, &f.records)),
        );
    for (name, quest, records) in named {
        let file = if matches!(name, START | QUEST_FLAGS) && quest < 0 {
            "start.luau".to_owned()
        } else {
            file_of(name, quest)
        };
        let file = spelt
            .entry(file.to_ascii_lowercase())
            .or_insert(file)
            .clone();
        let group = groups.entry(file.clone()).or_default();
        let same = group
            .iter()
            .filter(|(key, _)| key.split('#').next() == Some(name))
            .count();
        let key = if same == 0 {
            name.to_owned()
        } else {
            format!("{name}#{}", same + 1)
        };
        group.push((key.clone(), records));
        let entries = index.functions.entry(name.to_owned()).or_default();
        if entries.is_empty()
            && !matches!(name, START | QUEST_FLAGS)
            && let Some(lead) = lead(records)
        {
            index.leads.insert(name.to_owned(), lead);
        }
        entries.push(Entry { file, key });
    }
    let mut files = BTreeMap::new();
    for (file, functions) in groups {
        let mut out = String::new();
        // The file's path within its tree's directory alone, not the tree's: a file the same in
        // several trees is then the same source, which `build` packs once (#2648).
        let _ = writeln!(
            out,
            "-- {}, translated from NetScript by opensacred-convert (#723).\n",
            file.trim_end_matches(".luau")
        );
        let _ = writeln!(out, "local F = {{}}\n");
        for (name, records) in functions {
            function(&mut out, &name, records)
                .with_context(|| format!("translating {source}'s function {name:?}"))?;
        }
        let _ = writeln!(out, "return F");
        files.insert(file, out);
    }
    Ok((files, index))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use opensacred_data::netscript::Function;

    use super::*;
    use crate::flow::tests::{Dice, Event, walk};

    /// The calls that test and so take an outcome.
    const TESTS: [&str; 8] = [
        "test",
        "block",
        "group_is_dead",
        "del_dlg",
        "quest_done",
        "quest_not_done",
        "quest_in_progress",
        "quest_not_in_progress",
    ];

    /// What a run made: its calls' names and its return.
    type Run = (Vec<String>, String);

    /// A Luau state whose every global it lacks records its calls and, for a test, answers the
    /// next outcome; `var` and `truncated` answer 0 and nil unrecorded.
    struct Recorder {
        lua: mlua::Lua,
        calls: Rc<RefCell<Vec<String>>>,
        outcomes: Rc<RefCell<Vec<bool>>>,
    }

    impl Recorder {
        fn new() -> Self {
            let lua = mlua::Lua::new();
            let calls = Rc::new(RefCell::new(Vec::new()));
            let outcomes = Rc::new(RefCell::new(Vec::new()));
            let (c, o) = (Rc::clone(&calls), Rc::clone(&outcomes));
            let index = lua
                .create_function(move |lua, (_, name): (mlua::Table, String)| {
                    let (calls, outcomes) = (Rc::clone(&c), Rc::clone(&o));
                    lua.create_function(move |_, _: mlua::MultiValue| {
                        Ok(match name.as_str() {
                            "var" => mlua::Value::Integer(0),
                            "truncated" => mlua::Value::Nil,
                            name => {
                                calls.borrow_mut().push(name.to_owned());
                                if TESTS.contains(&name) {
                                    let next = outcomes.borrow_mut().pop().unwrap_or(false);
                                    mlua::Value::Boolean(next)
                                } else {
                                    mlua::Value::Nil
                                }
                            }
                        })
                    })
                })
                .unwrap();
            let meta = lua.create_table().unwrap();
            meta.set("__index", index).unwrap();
            lua.globals().set_metatable(Some(meta)).unwrap();
            Self {
                lua,
                calls,
                outcomes,
            }
        }

        /// The table of functions of the source `text`.
        fn load(&self, text: &str) -> mlua::Table {
            self.lua.load(text).eval().unwrap()
        }

        /// Runs `table`'s function `key` with `outcomes`, the first first.
        fn run(&self, table: &mlua::Table, key: &str, outcomes: &[bool]) -> Run {
            self.calls.borrow_mut().clear();
            *self.outcomes.borrow_mut() = outcomes.iter().rev().copied().collect();
            let function: mlua::Function = table.get(key).unwrap();
            let ended: mlua::Value = function.call(()).unwrap();
            let ended = match ended {
                mlua::Value::Boolean(b) => b.to_string(),
                mlua::Value::String(s) => s.to_str().unwrap().to_string(),
                other => format!("{other:?}"),
            };
            (self.calls.borrow().clone(), ended)
        }
    }

    /// What the walker makes of `records` with `outcomes`, named as the translation calls.
    fn walked(records: &[Record], outcomes: &[bool]) -> Run {
        let mut next = outcomes.iter().copied();
        let events = walk(records, &mut || next.next().unwrap_or(false));
        let name = |i: usize| match &records[i].body {
            Body::Operands(ops)
                if records[i].kind == CALL
                    && matches!(
                        ops.first(),
                        Some(Operand {
                            value: Value::Str(_),
                            ..
                        })
                    ) =>
            {
                "call".to_owned()
            }
            Body::Block(_) => "block".to_owned(),
            _ => call_name(records[i].kind).unwrap_or_default(),
        };
        let mut calls = Vec::new();
        let mut ended = String::new();
        for event in events {
            match event {
                Event::Run(i) => calls.push(name(i)),
                Event::Test(Test::Condition(_), _) => calls.push("test".to_owned()),
                Event::Test(Test::Guard(i) | Test::Block(i), _) => calls.push(name(i)),
                Event::End(end) => {
                    ended = match end {
                        Ending::Ran => "true",
                        Ending::Stopped => "false",
                        Ending::Done => "done",
                        Ending::Again => "again",
                    }
                    .to_owned();
                }
            }
        }
        (calls, ended)
    }

    /// Whether every function of `tree` from `source` runs in Luau as the walker runs it, for
    /// `tries` sets of outcomes each; the functions run.
    fn runs_as_walked(source: &str, tree: &Tree, tries: u32) -> usize {
        let (files, index) = translate(source, tree).unwrap();
        let recorder = Recorder::new();
        let tables: BTreeMap<&str, mlua::Table> = files
            .iter()
            .map(|(file, text)| (file.as_str(), recorder.load(text)))
            .collect();
        let named = [(START, &tree.start), (QUEST_FLAGS, &tree.quest)]
            .into_iter()
            .chain(tree.functions.iter().map(|f| (f.name.as_str(), &f.records)));
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        let mut dice = Dice::new(7);
        let mut runs = 0;
        for (name, records) in named {
            let n = seen.entry(name).or_default();
            let entry = &index.functions[name][*n];
            *n += 1;
            let table = &tables[entry.file.as_str()];
            for _ in 0..tries {
                let outcomes: Vec<bool> = (0..64).map(|_| dice.below(2) == 1).collect();
                let expected = walked(records, &outcomes);
                let got = recorder.run(table, &entry.key, &outcomes);
                assert_eq!(got, expected, "{source} {name} with {outcomes:?}");
                runs += 1;
            }
        }
        runs
    }

    #[test]
    fn the_translation_runs_as_the_walker_runs_it() {
        let tree = Tree {
            start: vec![
                record(1, vec![op(0x9F, Value::Variable("x".into()))]),
                record(IF, vec![op(0x52, Value::Str("a".into()))]),
                record(21, Vec::new()),
                record(ELSEIF, Vec::new()),
                record(IF, Vec::new()),
                record(2, Vec::new()),
                record(ELSE, Vec::new()),
                record(3, Vec::new()),
                record(24, Vec::new()),
                record(CALL, vec![op(0x01, Value::Str("f".into()))]),
                record(111, Vec::new()),
            ],
            quest: Vec::new(),
            functions: vec![Function {
                name: "f".into(),
                quest: -1,
                region: 0,
                records: vec![
                    Record {
                        kind: BLOCK,
                        body: Body::Block(2),
                    },
                    record(5, Vec::new()),
                    record(BLOCK_END, Vec::new()),
                    record(14, Vec::new()),
                ],
            }],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        assert_eq!(runs_as_walked("bin/Test", &tree, 64), 3 * 64);
    }

    /// Every function and script of the 20 trees runs in Luau as the walker runs it, for two
    /// sets of outcomes each.
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn every_translated_function_runs_as_the_walker_runs_it() {
        use rayon::prelude::*;
        let game = opensacred_locate::original();
        let runs: usize = crate::netscript::trees()
            .unwrap()
            .par_iter()
            .map(|source| {
                let tree = crate::netscript::tree(&game, source).unwrap();
                runs_as_walked(source, &tree, 2)
            })
            .sum();
        assert_eq!(runs, 2 * 403_900);
    }

    fn record(kind: u16, operands: Vec<Operand>) -> Record {
        Record {
            kind,
            body: Body::Operands(operands),
        }
    }

    fn op(tag: u8, value: Value) -> Operand {
        Operand { tag, value }
    }

    #[test]
    fn keywords_become_snake_case_calls() {
        assert_eq!(opensacred_data::luau::snake("CreateNPC"), "create_npc");
        assert_eq!(opensacred_data::luau::snake("SetNPCState"), "set_npc_state");
        assert_eq!(opensacred_data::luau::snake("NPC_TalkTo"), "npc_talk_to");
        assert_eq!(opensacred_data::luau::snake("SetRG"), "set_rg");
        assert_eq!(opensacred_data::luau::snake("DelOBJ"), "del_obj");
        assert_eq!(opensacred_data::luau::snake("NPC_Goto"), "npc_goto");
        assert_eq!(call_name(1).unwrap(), "create_npc");
        // A German keyword's call is English (#1388): `Toete_NPC`, `Gewinn`.
        assert_eq!(call_name(101).unwrap(), "kill_npc");
        assert_eq!(call_name(125).unwrap(), "prize");
        assert_eq!(call_name(39).unwrap(), "type39");
        assert!(call_name(IF).is_err() && call_name(200).is_err());
    }

    #[test]
    fn operands_are_a_table_by_their_tags() {
        let create = record(
            1,
            vec![
                op(0x01, Value::Str("res:1".into())),
                op(0x04, Value::I32x3([1098, 905, 0])),
                op(0x0E, Value::Marker),
                op(0x9F, Value::Variable("dq_level".into())),
                op(
                    0x48,
                    Value::NumStr {
                        number: -1,
                        text: "Q".into(),
                        expression: Some("MaxVerstecke_r+Var(RNr)".into()),
                    },
                ),
                op(0x19, Value::I32x3([76, 100, 1])),
                op(0x19, Value::I32x3([77, 50, 1])),
            ],
        );
        assert_eq!(
            call(&create).unwrap(),
            "create_npc { _01 = \"res:1\", _04 = { 1098, 905, 0 }, _0E = true, \
             _19 = { { 76, 100, 1 }, { 77, 50, 1 } }, \
             _48 = { var(\"MaxVerstecke_r+Var(RNr)\", -1), \"Q\" }, _9F = var(\"dq_level\") }"
        );
        // The markers' order beside the keys: the start's captain's `0E 46 13` (#993).
        let captain = record(
            1,
            vec![
                op(0x04, Value::Str("hauptmann3".into())),
                op(0x0E, Value::Marker),
                op(0x46, Value::Marker),
                op(0x13, Value::Marker),
            ],
        );
        assert_eq!(
            call(&captain).unwrap(),
            "create_npc { _04 = \"hauptmann3\", _0E = true, _13 = true, _46 = true, \
             marks = { 0x0E, 0x46, 0x13 } }"
        );
        // An `Attack`'s attacker and target in their order beside the keys: `malorka_ok`'s group
        // attacks the hero (#1835); in the tags' order, or of another record, none.
        let group = op(0x11, Value::I32(60000));
        let hero = op(0x01, Value::Str("HERO".into()));
        assert_eq!(
            call(&record(92, vec![group.clone(), hero.clone()])).unwrap(),
            "attack { _01 = \"HERO\", _11 = 60000, order = { 0x11, 0x01 } }"
        );
        assert_eq!(
            call(&record(92, vec![hero.clone(), group.clone()])).unwrap(),
            "attack { _01 = \"HERO\", _11 = 60000 }"
        );
        assert!(
            !call(&record(1, vec![group, hero]))
                .unwrap()
                .contains("order")
        );
        let called = record(
            CALL,
            vec![
                op(0x01, Value::Str("sprich_10".into())),
                op(0x01, Value::Str("res:18103".into())),
            ],
        );
        assert_eq!(
            call(&called).unwrap(),
            "call(\"sprich_10\", { _01 = \"res:18103\" })"
        );
        assert_eq!(
            call(&record(50, vec![op(0x2A, Value::Truncated)])).unwrap(),
            "trigger_patch { _2A = truncated() }"
        );
        assert!(expression("A+VAR(B", -1).is_err());
        assert_eq!(expression("OUTER", -1).unwrap(), "var(\"OUTER\", -1)");
        assert_eq!(string("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        let tree = Tree {
            quests: vec![
                opensacred_data::netscript::Quest {
                    id: 0,
                    name: "Zero".into(),
                    values: [0; 8],
                },
                opensacred_data::netscript::Quest {
                    id: 5,
                    name: "Main_Five".into(),
                    values: [0; 8],
                },
                opensacred_data::netscript::Quest {
                    id: 6,
                    name: "main_five".into(),
                    values: [0; 8],
                },
            ],
            ..Tree {
                functions: Vec::new(),
                start: Vec::new(),
                quest: Vec::new(),
                quests: Vec::new(),
                regions: Vec::new(),
            }
        };
        let (_, index) = translate("test", &tree).unwrap();
        assert_eq!(index.quest_names.get("zero"), None);
        assert_eq!(index.quest_names.get("main_five"), Some(&5));
    }

    #[test]
    fn functions_go_to_their_sector_region_quest_or_shape() {
        assert_eq!(file_of("Sector3250511Init", -1), "sectors/3250511.luau");
        assert_eq!(file_of("Sector3250511Enter", -1), "sectors/3250511.luau");
        assert_eq!(file_of("Region12Init", -1), "regions/12.luau");
        assert_eq!(file_of("QIS_OnEnter7609", 7609), "quests/7609.luau");
        assert_eq!(
            file_of("fillchest_chestR12_3", -1),
            "functions/fillchest_chestR.luau"
        );
        assert_eq!(file_of("ToDo:-1.2", -1), "functions/ToDo.luau");
        assert_eq!(
            file_of("Dialog:DLG_17_START", -1),
            "functions/Dialog_DLG_START.luau"
        );
        assert_eq!(file_of("123", -1), "functions/_.luau");
    }

    /// Every tree translates, each function in the index once, and every file compiles.
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn every_tree_translates_into_files_that_compile() {
        use rayon::prelude::*;
        let game = opensacred_locate::original();
        let sources = crate::netscript::trees().unwrap();
        let counts: Vec<(usize, usize)> = sources
            .par_iter()
            .map(|source| {
                let tree = crate::netscript::tree(&game, source).unwrap();
                let (files, index) =
                    translate(source, &tree).unwrap_or_else(|e| panic!("{source}: {e:#}"));
                let entries: usize = index.functions.values().map(Vec::len).sum();
                assert_eq!(entries, tree.functions.len() + 2, "{source}");
                let compiler = mlua::chunk::Compiler::new();
                for (file, text) in &files {
                    compiler
                        .compile(text)
                        .unwrap_or_else(|e| panic!("{source} {file}: {e}"));
                }
                (files.len(), entries)
            })
            .collect();
        let functions: usize = counts.iter().map(|&(_, f)| f).sum();
        assert_eq!(functions, 403_900);
    }

    #[test]
    fn a_tree_translates_into_files_that_compile() {
        let tree = Tree {
            start: vec![
                record(1, vec![op(0x01, Value::Str("res:1".into()))]),
                record(IF, vec![op(0x52, Value::Str("TYPE_NPC_ZWERG".into()))]),
                record(21, vec![op(0x0B, Value::I32(7609))]),
                record(ELSE, Vec::new()),
                record(21, vec![op(0x0B, Value::I32(7625))]),
            ],
            quest: Vec::new(),
            functions: vec![
                Function {
                    name: "Sector3250511Enter".into(),
                    quest: -1,
                    region: 0,
                    records: vec![
                        record(24, vec![op(0x01, Value::Str("goblins".into()))]),
                        Record {
                            kind: BLOCK,
                            body: Body::Block(3),
                        },
                        record(
                            CALL,
                            vec![op(0x01, Value::Str("fillchest_chestR1_2".into()))],
                        ),
                        record(BLOCK_END, Vec::new()),
                    ],
                },
                Function {
                    name: "fillchest_chestR1_2".into(),
                    quest: -1,
                    region: 0,
                    records: vec![record(111, Vec::new())],
                },
                // Two shapes that differ in case alone share one file (#1043).
                Function {
                    name: "FillChest_chestR7".into(),
                    quest: -1,
                    region: 0,
                    records: vec![record(111, Vec::new())],
                },
            ],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        let (files, index) = translate("bin/Test", &tree).unwrap();
        assert_eq!(
            files.keys().collect::<Vec<_>>(),
            [
                "functions/fillchest_chestR.luau",
                "sectors/3250511.luau",
                "start.luau"
            ]
        );
        assert_eq!(
            index.functions["fillchest_chestR1_2"],
            [Entry {
                file: "functions/fillchest_chestR.luau".into(),
                key: "fillchest_chestR1_2".into()
            }]
        );
        assert_eq!(
            index.functions["FillChest_chestR7"],
            [Entry {
                file: "functions/fillchest_chestR.luau".into(),
                key: "FillChest_chestR7".into()
            }]
        );
        let start = &files["start.luau"];
        assert!(start.contains("if test { _52 = \"TYPE_NPC_ZWERG\" } then\n        set_up_quest { _0B = 7609 }\n    else\n        set_up_quest { _0B = 7625 }\n    end\n    return true\n"), "{start}");
        let sector = &files["sectors/3250511.luau"];
        assert!(sector.contains("    if not group_is_dead { _01 = \"goblins\" } then\n        return false\n    end\n"), "{sector}");
        for (file, text) in &files {
            mlua::chunk::Compiler::new()
                .compile(text)
                .unwrap_or_else(|e| panic!("{file}: {e}\n{text}"));
        }
    }

    #[test]
    fn the_index_tells_where_the_functions_that_begin_with_a_teleport_lead() {
        let function = |name: &str, records| Function {
            name: name.into(),
            quest: -1,
            region: 0,
            records,
        };
        let teleport = |operands| record(TELEPORT, operands);
        let tree = Tree {
            start: Vec::new(),
            quest: Vec::new(),
            functions: vec![
                // A dungeon's exit, as the start's are written: its heading, then a place's name.
                function(
                    "OMO-1tpraus17.3",
                    vec![teleport(vec![
                        op(0x03, Value::I32(270)),
                        op(0x04, Value::Str("tprausz17.3".into())),
                    ])],
                ),
                // The last of the tags that give a cell.
                function(
                    "OMO-1cell",
                    vec![teleport(vec![
                        op(0x04, Value::Str("before".into())),
                        op(0x0C, Value::I32x3([3463, 71, 0])),
                    ])],
                ),
                function(
                    "OMO-1point",
                    vec![teleport(vec![op(0x20, Value::I32x3([20_000, 30_000, 1]))])],
                ),
                // A teleport after another record leads nowhere for the markers.
                function(
                    "OMO-1later",
                    vec![
                        record(111, Vec::new()),
                        teleport(vec![op(0x04, Value::I32x3([1, 2, 0]))]),
                    ],
                ),
                // The first function of a name alone.
                function(
                    "OMO-1twice",
                    vec![teleport(vec![op(0x04, Value::I32x2([5, 6]))])],
                ),
                function(
                    "OMO-1twice",
                    vec![teleport(vec![op(0x04, Value::I32x2([7, 8]))])],
                ),
            ],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        let (_, index) = translate("bin/Test", &tree).unwrap();
        assert_eq!(
            index.leads,
            BTreeMap::from([
                ("OMO-1cell".into(), Lead::Cell(3463, 71, 0)),
                ("OMO-1point".into(), Lead::Point(20_000, 30_000, 1)),
                ("OMO-1tpraus17.3".into(), Lead::Place("tprausz17.3".into())),
                ("OMO-1twice".into(), Lead::Cell(5, 6, 0)),
            ])
        );
    }

    #[test]
    fn the_index_holds_the_places_that_the_trees_load_keeps() {
        // docs/re/netscript.md, "The tree's load and its tables": the start's and then the
        // functions' `DefPos`s, whatever the flow, a name defined again its later numbers.
        let def_pos = |name: &str, numbers: &[i32]| {
            record(
                DEF_POS,
                std::iter::once(op(0x01, Value::Str(name.into())))
                    .chain(numbers.iter().map(|&n| op(0x0B, Value::I32(n))))
                    .collect(),
            )
        };
        // A place of another's cell and radius, none where that is not named yet.
        let like = |name: &str, other: &str| {
            record(
                DEF_POS,
                vec![
                    op(0x01, Value::Str(name.into())),
                    op(0x01, Value::Str(other.into())),
                ],
            )
        };
        let function = |name: &str, records| Function {
            name: name.into(),
            quest: -1,
            region: 0,
            records,
        };
        let tree = Tree {
            start: vec![def_pos("pos_Start", &[1, 2]), def_pos("again", &[3, 4])],
            quest: vec![def_pos("questcode", &[9, 9])],
            functions: vec![
                function(
                    "Region20Init",
                    vec![
                        def_pos("pos_arena2002_1", &[3205, 2910, 0, 1, 7]),
                        def_pos("AGAIN", &[5, 6]),
                    ],
                ),
                function(
                    "QIS_OnEnter2600",
                    vec![
                        like("LOC_RG1_DUNGEONZIEL1", "pos_arena2002_1"),
                        like("LOC_RG1_DUNGEONZIEL2", "nowhere"),
                    ],
                ),
                // No x and y, so none kept: the start's stays.
                function("QIS_OnEnter5", vec![def_pos("pos_start", &[7])]),
            ],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        let (_, index) = translate("bin/Test", &tree).unwrap();
        assert_eq!(
            index.places,
            BTreeMap::from([
                ("again".into(), vec![5, 6]),
                ("loc_rg1_dungeonziel1".into(), vec![3205, 2910, 0, -1]),
                ("pos_arena2002_1".into(), vec![3205, 2910, 0, 1]),
                ("pos_start".into(), vec![1, 2]),
            ])
        );
    }

    #[test]
    fn ordered_records_preserve_full_operand_order_and_index_preloads_dialogues_and_patches() {
        // #6005: `SetBaseTrigger` (4) emits `order` when `_0C` precedes `_04`.
        let base = record(
            4,
            vec![
                op(0x01, Value::Str("t".into())),
                op(0x0C, Value::I32x3([10, 20, 1])),
                op(0x04, Value::I32x3([12, 22, 2])),
            ],
        );
        let base_call = call(&base).unwrap();
        assert!(
            base_call.contains("order = { 0x01, 0x0C, 0x04 }"),
            "{base_call}"
        );

        // #6006: `SetTriggerState` (49) emits `order` across both markers and `_0B`.
        let trig_markers = record(
            49,
            vec![
                op(0x01, Value::Str("tr".into())),
                op(0x0F, Value::Marker),
                op(0x06, Value::Marker),
            ],
        );
        let trig_call = call(&trig_markers).unwrap();
        assert!(
            trig_call.contains("order = { 0x01, 0x0F, 0x06 }"),
            "{trig_call}"
        );
        let trig_mixed = record(
            49,
            vec![
                op(0x01, Value::Str("tr".into())),
                op(0x0F, Value::Marker),
                op(0x0B, Value::I32(0)),
            ],
        );
        let mixed_call = call(&trig_mixed).unwrap();
        assert!(
            mixed_call.contains("order = { 0x01, 0x0F, 0x0B }"),
            "{mixed_call}"
        );

        // #6020: `SetNPCState` (3) preserves marker-vs-valued order (`0x80` before `0x7F`).
        let npc_state = record(
            3,
            vec![
                op(0x01, Value::Str("n".into())),
                op(0x80, Value::Marker),
                op(0x7F, Value::I32(20)),
            ],
        );
        let npc_call = call(&npc_state).unwrap();
        assert!(
            npc_call.contains("order = { 0x01, 0x80, 0x7F }"),
            "{npc_call}"
        );

        // #6011: `Index::dialogues` and `Index::trigger_patches` scan both `StartCode` and
        // `FunkCode` in file order.
        let tree = Tree {
            start: vec![Record {
                kind: 40,
                body: Body::Dialog {
                    name: "start_dlg".into(),
                    values: [-1, 3],
                },
            }],
            quest: Vec::new(),
            functions: vec![Function {
                name: "later_fn".into(),
                quest: 5,
                region: 0,
                records: vec![
                    Record {
                        kind: 40,
                        body: Body::Dialog {
                            name: "fn_dlg".into(),
                            values: [-1, 7],
                        },
                    },
                    record(
                        TRIGGER_PATCH,
                        vec![
                            op(0x01, Value::Str("Tür_X".into())),
                            op(0x2A, Value::I32x3([100, 200, 1])),
                        ],
                    ),
                ],
            }],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        let (_, index) = translate("bin/Test", &tree).unwrap();
        assert_eq!(
            index.dialogues,
            vec![("start_dlg".into(), 3), ("fn_dlg".into(), 7)]
        );
        assert_eq!(index.trigger_patches, vec![("tür_x".into(), (100, 200, 1))]);

        // #6301: `Index::triggers` preserves `StartCode` type-39 order for multi-function triggers.
        let trigger_tree = Tree {
            start: vec![
                record(
                    TRIGGER_BIND,
                    vec![
                        op(0x01, Value::Str("GateA".into())),
                        op(0x0B, Value::I32(1)),
                    ],
                ),
                record(
                    TRIGGER_BIND,
                    vec![
                        op(0x01, Value::Str("gatea".into())),
                        op(0x0B, Value::I32(0)),
                    ],
                ),
            ],
            quest: Vec::new(),
            functions: vec![
                Function {
                    name: "OMO-1GateA_alpha".into(),
                    quest: -1,
                    region: 0,
                    records: Vec::new(),
                },
                Function {
                    name: "OMO-1GateA_zeta".into(),
                    quest: -1,
                    region: 0,
                    records: Vec::new(),
                },
            ],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        let (_, trig_index) = translate("bin/TrigTest", &trigger_tree).unwrap();
        assert_eq!(
            trig_index.triggers,
            vec![
                ("gatea".into(), "OMO-1GateA_zeta".into()),
                ("gatea".into(), "OMO-1GateA_alpha".into()),
            ]
        );
    }

    #[test]
    fn auto_save_emits_order_when_operand_tags_are_out_of_order() {
        let autosave = record(
            121,
            vec![op(0x1E, Value::I32(30001)), op(0x16, Value::I32(30002))],
        );
        let rendered = call(&autosave).unwrap();
        assert!(
            rendered.contains("order = { 0x1E, 0x16 }"),
            "expected stream-order tag list in `{rendered}`"
        );
    }
}
