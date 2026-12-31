//! `opensacred-scripts`: the runtime of the scripts translated into Luau (#725, part of #720;
//! ADR-13, `opensacred-convert`'s `luau`).
//!
//! A [`Runtime`] holds one tree's functions: it loads a function's file from its bytecode as the
//! function is first called, through the tree's index (`opensacred_data::luau::Index`), and keeps
//! it. Luau runs sandboxed (`Lua::sandbox`): the built-ins are read-only, each file has an
//! environment of its own in which a global written fails, and no state outlives a call but the
//! loaded files; the host owns the functions marked done ([`Host::is_done`], [`Host::mark_done`]).
//! An interrupt bounds the work of a call and fails it, naming the tree, the file and the function.
//!
//! The translator writes a record as a call of its type's name with its operands' table; the
//! runtime hands each to its [`Host`], which `opensacred-game` implements: an action done, a
//! condition's answer, or a record that has no meaning yet, which the runtime reports once
//! ([`Runtime::unknown`]) and answers with nothing, so that an action is skipped and a condition
//! fails; a record may also fail its call, or ask for functions to run in its middle
//! ([`Handled::Run`]). `call("name", …)` runs another function of the tree, at once unless the
//! host keeps it to run later ([`Host::defer`]), `var("name")` reads a variable of the host, and
//! `truncated()` stands for a payload past its record's end. A call answers how its function
//! ended (`0x46BA90`, [`Outcome`]): run to its end, stopped, marked done, never to run again, or
//! refused by its name ([`refused`]); one that asks to start again (`ToBegin`) runs again. The
//! host hears each function that runs begin and end ([`Host::begins`], [`Host::ends`]), as the
//! runner's index of the running function follows them (`0x94E07C`).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::c_void;
use std::rc::Rc;

use mlua::chunk::ChunkMode;
use mlua::{Function, Lua, MultiValue, Table, Value, VmState};
use opensacred_data::luau::{Entry, Index};

mod record;

pub use opensacred_data::luau::{Operand, expand};
pub use record::record;

/// How a translated function's call ends (the walker's answer, `0x46BA90`; `opensacred-convert`'s
/// `flow::Ending`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It ran to its end (`return true`).
    Ran,
    /// A record stopped it (`return false`).
    Stopped,
    /// Already marked done by an earlier run (`DeleteFunktionBlock`) and skipped without running.
    Done,
    /// The runner refuses it by its name ([`refused`]), so that it never runs.
    Refused,
}

impl Outcome {
    /// Whether the function ran to its end.
    pub fn ran(self) -> bool {
        self == Self::Ran
    }
}

/// What the host makes of a record's call.
#[derive(Clone, Debug, PartialEq)]
pub enum Handled {
    /// An action, done.
    Done,
    /// A condition's answer.
    Answer(bool),
    /// A record that has no meaning yet: reported once and answered with nothing.
    Unknown,
    /// The record failed, and the call with it.
    Failed(String),
    /// Run the function named, now, its records reaching the host, and hand the record to the
    /// host again with whether it ran to its end, false for a function the tree lacks: a quest's
    /// transition runs its section functions in the middle of its record (`SetUpQuest`,
    /// `TriggerQuest`, `opensacred_rules::quests`).
    Run(String),
}

/// What the scripts' calls reach: the game.
pub trait Host {
    /// The record `name` (its type's call, `opensacred_data::luau::call_name`) with its operands,
    /// and the answers
    /// of the functions it asked to run so far ([`Handled::Run`]), none at first.
    fn record(&mut self, name: &str, operands: &[Operand], ran: &[bool]) -> Handled;
    /// The value of the variable `name` (`var("name")`), or `None` when never set.
    fn var(&mut self, name: &str) -> Option<i32>;
    /// Whether the function `function` (its canonical name in the tree's index) may run
    /// (`0x46BA90`'s quest `SET_UP` guard): by default it may; returning false refuses the call
    /// ([`Outcome::Refused`]) without loading its file or calling [`Host::begins`].
    fn may_run(&mut self, _function: &str) -> bool {
        true
    }
    /// The function `function` begins to run, one neither done nor refused: the runner makes its
    /// index the running function's (`0x94E07C`, at `0x46BD0D`).
    fn begins(&mut self, _function: &str) {}
    /// The function that began last ends, however it ends: the runner leaves no function running
    /// (`0x94E07C` at −1, `0x46BDAD`, `0x46BF20`), until the next begins, though the function that
    /// called it runs on.
    fn ends(&mut self) {}
    /// A `CallFunktion` of `function`, with its operands after the name: whether the host keeps it
    /// to run later, as one naming a creature under the scripts' anim mode waits its turn in that
    /// creature's queue (`0x4813D0`, the step `0x59CE5B`; #1278). By default it does not, and the
    /// function runs at once.
    fn defer(&mut self, _function: &str, _operands: &[Operand]) -> bool {
        false
    }
    /// Whether the function `done` (`(file, key)`) was already marked done by
    /// `DeleteFunktionBlock` (`0x46BD87`) and should be skipped without running.
    fn is_done(&self, _done: &Done) -> bool {
        false
    }
    /// Marks the function `done` (`(file, key)`) done (`DeleteFunktionBlock`, `0x46BA90`), so
    /// later calls skip its body ([`Outcome::Done`]).
    fn mark_done(&mut self, _done: Done) {}
}

/// A call's failure, naming its tree, its file and its function.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{tree}: no function {function} in its index")]
    NoFunction { tree: String, function: String },
    #[error("{tree}: no bytecode of {file}")]
    NoFile { tree: String, file: String },
    #[error("{tree}: {file}: {function}: interrupted after {steps} of the interrupt's checks")]
    Interrupted {
        tree: String,
        file: String,
        function: String,
        steps: u64,
    },
    #[error("{tree}: {function}: started again more than {AGAIN_MOST} times")]
    Again { tree: String, function: String },
    #[error("{tree}: {function}: call depth exceeded {depth}")]
    CallDepth {
        tree: String,
        function: String,
        depth: usize,
    },
    #[error("{tree}: {file}: {function}: {message}")]
    Failed {
        tree: String,
        file: String,
        function: String,
        message: String,
    },
}

/// The bytecode of the Luau `source`, as the converter's stage B compiles a tree's sources (for
/// the tests of a host, which write their scripts of their own).
pub fn compile(source: &str) -> Result<Vec<u8>, String> {
    mlua::chunk::Compiler::new()
        .compile(source)
        .map_err(|e| e.to_string())
}

/// How many of the interrupt's checks (at the calls and the loops' back edges) a call may take
/// before it is interrupted (**estimate**: far above any function of the scripts).
pub const STEPS: u64 = 1_000_000;
/// How many times a function may start again (`ToBegin`) within a call: the original sets no
/// bound, and the scripts' loops run so up to 195 times (`grabsteindialogvars`, a start script's,
/// #726); the interrupt bounds a call's work besides.
pub const AGAIN_MOST: u32 = 10_000;
/// Maximum Luau VM heap memory (128 MiB) per [`Runtime`], giving ample headroom for loading all
/// sector files of a full campaign tree while stopping single-step OOM allocations such as
/// `string.rep` or `table.create` (#7047).
pub const MEMORY_LIMIT: usize = 128 * 1024 * 1024;
/// Maximum nested Rust-to-Luau script call depth ([`Inner::running`]), preventing Rust stack
/// overflow from recursive `call(...)` or `Handled::Run` loops (#7047).
pub const CALL_DEPTH: usize = 64;
/// Maximum nesting depth of Luau tables converted into [`Operand`] trees (#7047).
pub const OPERAND_DEPTH: usize = 16;
/// Maximum number of record-call closures cached per [`Runtime`], bounding memory against scripts
/// probing unbounded synthetic global names (#7047).
pub const CACHE_LIMIT: usize = 2048;

/// The names that read the built-ins rather than a record's call.
const BUILT_INS: [&str; 12] = [
    "math", "string", "table", "type", "tostring", "tonumber", "pairs", "ipairs", "select", "next",
    "error", "assert",
];

/// What loads a file's bytecode by its name.
type Loader = Box<dyn Fn(&str) -> Option<Vec<u8>>>;

/// What the runtime's Rust and Luau sides share.
struct Inner {
    tree: String,
    index: Index,
    /// The index's names by their ASCII lower-cased, the first in its order of those that differ
    /// only by their case ([`Inner::found`]).
    names: HashMap<String, String>,
    load: Loader,
    files: RefCell<BTreeMap<String, Table>>,
    running: RefCell<Vec<Done>>,
    unknown: RefCell<BTreeSet<String>>,
    steps: Rc<Cell<u64>>,
    budget: Rc<Cell<u64>>,
    /// The table whose `call` the calls of a running call reach, set for each call.
    bridge: Table,
    /// The files' environments' metatable.
    environment: Table,
}

impl Inner {
    /// The functions of the name `function` and their own name, found by the name case aside,
    /// as the client's search of its table compares the names (`0x859690`, `_stricmp`, and their
    /// lengths; `CallFunktion` `0x4813D0`, the runner's search `0x46BF40`, #2222): the name as
    /// written first, else the first of the index's order whose name differs only by its case.
    fn found(&self, function: &str) -> Option<(&str, &Vec<Entry>)> {
        let functions = &self.index.functions;
        functions
            .get_key_value(function)
            .or_else(|| {
                let name = self.names.get(&function.to_ascii_lowercase())?;
                functions.get_key_value(name)
            })
            .map(|(name, entries)| (name.as_str(), entries))
    }
}

/// The index's names by their ASCII lower-cased, the first of its order kept where two differ
/// only by their case.
fn names_of(index: &Index) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for name in index.functions.keys() {
        names
            .entry(name.to_ascii_lowercase())
            .or_insert_with(|| name.clone());
    }
    names
}

/// One tree's scripts in Luau.
pub struct Runtime {
    lua: Lua,
    inner: Rc<Inner>,
}

impl Runtime {
    /// The runtime of the tree `tree` of the index `index`, which loads a file's bytecode by its
    /// name through `load`.
    pub fn new(
        tree: &str,
        index: Index,
        load: impl Fn(&str) -> Option<Vec<u8>> + 'static,
    ) -> Result<Self, Error> {
        let failed = |e: mlua::Error| Error::Failed {
            tree: tree.to_owned(),
            file: String::new(),
            function: String::new(),
            message: e.to_string(),
        };
        let lua = Lua::new();
        lua.sandbox(true).map_err(failed)?;
        lua.set_memory_limit(MEMORY_LIMIT).map_err(failed)?;
        let bridge = lua.create_table().map_err(failed)?;
        let environment = lua.create_table().map_err(failed)?;
        let cache = lua.create_table().map_err(failed)?;
        let cache_meta = lua.create_table().map_err(failed)?;
        let globals = lua.globals();
        let cached = Rc::new(Cell::new(0usize));
        // A name of the built-ins reads them; any other is a record's call through the bridge.
        // Cached in the shared `cache` table (attached via `environment.__index`) up to
        // `CACHE_LIMIT` entries so repeated calls resolve in Luau without allocating a closure,
        // while each file's own environment stays empty and rejects global writes via `__newindex`.
        let reads = {
            let bridge = bridge.clone();
            let cached = Rc::clone(&cached);
            lua.create_function(move |lua, (cache, name): (Table, String)| {
                if BUILT_INS.contains(&name.as_str()) {
                    let value: Value = globals.get(name.as_str())?;
                    cache.raw_set(name, value.clone())?;
                    return Ok(value);
                }
                let count = cached.get();
                if count >= CACHE_LIMIT {
                    return Err(mlua::Error::runtime(format!(
                        "record closure cache limit ({CACHE_LIMIT}) exceeded"
                    )));
                }
                let bridge = bridge.clone();
                let key = name.clone();
                let call = lua.create_function(move |_, args: MultiValue| {
                    let call: Function = bridge.raw_get("call")?;
                    call.call::<Value>((name.clone(), args))
                })?;
                cache.raw_set(key, call.clone())?;
                cached.set(count + 1);
                Ok(Value::Function(call))
            })
            .map_err(failed)?
        };
        let writes = lua
            .create_function(|_, (_, name): (Value, Value)| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("a global written: {name:?}")))
            })
            .map_err(failed)?;
        cache_meta.raw_set("__index", reads).map_err(failed)?;
        cache.set_metatable(Some(cache_meta)).map_err(failed)?;
        environment.raw_set("__index", cache).map_err(failed)?;
        environment.raw_set("__newindex", writes).map_err(failed)?;
        let steps = Rc::new(Cell::new(0));
        let budget = Rc::new(Cell::new(STEPS));
        {
            let (steps, budget) = (Rc::clone(&steps), Rc::clone(&budget));
            lua.set_interrupt(move |_| {
                let taken = steps.get() + 1;
                steps.set(taken);
                if taken > budget.get() {
                    Err(mlua::Error::runtime("interrupted"))
                } else {
                    Ok(VmState::Continue)
                }
            });
        }
        Ok(Self {
            lua,
            inner: Rc::new(Inner {
                tree: tree.to_owned(),
                names: names_of(&index),
                index,
                load: Box::new(load),
                files: RefCell::new(BTreeMap::new()),
                running: RefCell::new(Vec::new()),
                unknown: RefCell::new(BTreeSet::new()),
                steps,
                budget,
                bridge,
                environment,
            }),
        })
    }

    /// The interrupt's checks a call may take, [`STEPS`] by default.
    pub fn set_budget(&mut self, steps: u64) {
        self.inner.budget.set(steps);
    }

    /// Sets the Luau VM heap memory limit in bytes, [`MEMORY_LIMIT`] by default (#7047).
    pub fn set_memory_limit(&mut self, bytes: usize) -> Result<(), Error> {
        self.lua
            .set_memory_limit(bytes)
            .map(|_| ())
            .map_err(|e| Error::Failed {
                tree: self.inner.tree.clone(),
                file: String::new(),
                function: String::new(),
                message: e.to_string(),
            })
    }

    /// Current Luau VM heap usage in bytes.
    pub fn used_memory(&self) -> usize {
        self.lua.used_memory()
    }

    /// Runs the function `function`, its records reaching `host`: how it ended.
    pub fn call(&self, function: &str, host: &mut dyn Host) -> Result<Outcome, Error> {
        self.call_entry(function, 0, host)
    }

    /// How many functions of the name `function` the tree holds, in their order: more than one
    /// where the compiler wrote a name again (`Region2Init` and `Region2Init#2`), 0 for none.
    pub fn entries(&self, function: &str) -> usize {
        self.inner
            .found(function)
            .map_or(0, |(_, entries)| entries.len())
    }

    /// The canonical name in the tree's index of the function matching `function`, case aside
    /// (`0x859690`), none where the tree lacks it.
    pub fn canonical<'a>(&'a self, function: &str) -> Option<&'a str> {
        self.inner.found(function).map(|(name, _)| name)
    }

    /// Runs the function of the name `function` that stands `entry`-th of those of its name
    /// ([`Self::entries`]), its records reaching `host`: how it ended. A call by the name alone
    /// runs the first, as the client's search of its table finds it (`0x859690`).
    pub fn call_entry(
        &self,
        function: &str,
        entry: usize,
        host: &mut dyn Host,
    ) -> Result<Outcome, Error> {
        let inner = &self.inner;
        inner.steps.set(0);
        let host = RefCell::new(host);
        let ran = self.lua.scope(|scope| {
            let reach = scope.create_function(|lua, (name, args): (String, MultiValue)| {
                dispatch(lua, inner, &host, &name, args)
            })?;
            inner.bridge.raw_set("call", reach)?;
            let ran = run(&self.lua, inner, &host, function, entry);
            inner.bridge.raw_set("call", Value::Nil)?;
            Ok(ran)
        });
        match ran {
            Ok(ran) => ran,
            Err(e) => Err(Error::Failed {
                tree: inner.tree.clone(),
                file: String::new(),
                function: function.to_owned(),
                message: e.to_string(),
            }),
        }
    }

    /// The index of the tree's functions.
    pub fn index(&self) -> &Index {
        &self.inner.index
    }

    /// The records that had no meaning, each reported once.
    pub fn unknown(&self) -> Vec<String> {
        self.inner.unknown.borrow().iter().cloned().collect()
    }

    /// How many files are loaded.
    pub fn files(&self) -> usize {
        self.inner.files.borrow().len()
    }
}

/// A record's call from a running function: `call`, `var` and `truncated` the runtime's, any
/// other the host's.
fn dispatch(
    lua: &Lua,
    inner: &Inner,
    host: &RefCell<&mut dyn Host>,
    name: &str,
    args: MultiValue,
) -> mlua::Result<Value> {
    let first = || args.front().cloned().unwrap_or(Value::Nil);
    match name {
        "call" => {
            let callee = match first() {
                Value::String(callee) => callee.to_string_lossy(),
                other => {
                    return Err(mlua::Error::runtime(format!(
                        "call of no function's name: {other:?}"
                    )));
                }
            };
            // Its name built at run time, each `+Var(NAME)` the variable's value (#2468).
            let callee = expand(&callee, |name| host.borrow_mut().var(name));
            let rest: Vec<Operand> = args
                .iter()
                .skip(1)
                .map(operand)
                .collect::<mlua::Result<Vec<_>>>()?;
            if host.borrow_mut().defer(&callee, &rest) {
                return Ok(Value::Boolean(true));
            }
            // A function that the tree lacks runs nothing, and its caller goes on with its next
            // record (`0x4813D0`, #2466): the Underworld's start calls `rg24_goodie1`, which no
            // file of its tree defines.
            match run(lua, inner, host, &callee, 0) {
                Ok(outcome) => Ok(Value::Boolean(outcome.ran())),
                Err(Error::NoFunction { .. }) => Ok(Value::Boolean(false)),
                Err(e) => Err(mlua::Error::external(e)),
            }
        }
        "var" => {
            let var = match first() {
                Value::String(var) => var.to_string_lossy(),
                _ => String::new(),
            };
            // A two-argument `var(expr, default)` carries a `NumStr` expression (`0x473C48`):
            // expand `+Var(…)` through `ConstructVar` (`0x460720`, deleting unset inner vars) and
            // fall back to `default` when the outer variable is missing.
            let fallback = match args.get(1) {
                Some(Value::Integer(n)) => i32::try_from(*n).ok(),
                Some(Value::Number(n)) => record::int(*n),
                _ => None,
            };
            let key = if fallback.is_some() {
                expand(&var, |name| host.borrow_mut().var(name))
            } else {
                var
            };
            let value = host.borrow_mut().var(&key).or(fallback).unwrap_or(0);
            Ok(Value::Number(f64::from(value)))
        }
        "truncated" => Ok(Value::Nil),
        // `DeleteFunktionBlock` (14, `0x46BA90`) with string operands marks each named function
        // done (case aside, expanding `+Var(...)`), and with `0x0B` marks the running function
        // done.
        "delete_function_block" => {
            if let Operand::Tags(tags) = operand(&first())? {
                if tags.contains_key("_0B")
                    && let Some(current) = inner.running.borrow().last().cloned()
                {
                    host.borrow_mut().mark_done(current);
                }
                let mut names = Vec::new();
                if let Some(op) = tags.get("_01") {
                    match op {
                        Operand::Text(name) => names.push(name.as_str()),
                        Operand::List(list) => {
                            for item in list {
                                if let Operand::Text(name) = item {
                                    names.push(name.as_str());
                                }
                            }
                        }
                        _ => {}
                    }
                }
                for raw in names {
                    let expanded = expand(raw, |name| host.borrow_mut().var(name));
                    if let Some((_, entries)) = inner.found(&expanded)
                        && let Some(entry) = entries.first()
                    {
                        host.borrow_mut().mark_done(done_of(entry));
                    }
                }
            }
            Ok(Value::Nil)
        }
        _ => {
            let operands: Vec<Operand> =
                args.iter().map(operand).collect::<mlua::Result<Vec<_>>>()?;
            // The host's borrow ends with each answer, so that a function it asks to run reaches
            // it in turn.
            let mut ran = Vec::new();
            loop {
                let handled = host.borrow_mut().record(name, &operands, &ran);
                match handled {
                    Handled::Run(function) => {
                        let through = inner.found(&function).is_some()
                            && run(lua, inner, host, &function, 0)
                                .map_err(mlua::Error::external)?
                                .ran();
                        ran.push(through);
                    }
                    Handled::Done => return Ok(Value::Nil),
                    Handled::Answer(answer) => return Ok(Value::Boolean(answer)),
                    Handled::Unknown => {
                        inner.unknown.borrow_mut().insert(name.to_owned());
                        return Ok(Value::Nil);
                    }
                    Handled::Failed(message) => return Err(mlua::Error::runtime(message)),
                }
            }
        }
    }
}

/// Whether the runner refuses the function `name` (`0x46BA90`, at `0x46BB72` to `0x46BC0A`;
/// #1051): a name that begins with `InitRg`, case aside, and holds `Pools` or `(DQ_Quest)`, and
/// one that begins with `DQTrgRegion` or `DQStartRegion`, case aside, the functions that would
/// start the dynamic quests, which never run in the release.
pub fn refused(name: &str) -> bool {
    let begins = |prefix: &str| {
        name.get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    };
    (begins("InitRg") && (name.contains("Pools") || name.contains("(DQ_Quest)")))
        || begins("DQTrgRegion")
        || begins("DQStartRegion")
}

/// Runs the `nth` function of the name `function` of the tree: its file loaded as it is first
/// called, a function marked done not run, one that starts again run again, one of a name that
/// the runner refuses never. Each is marked done by its file and its key in it ([`Done`]), the
/// name itself for the first of its name in the file. The host hears that a function that runs begins and ends
/// ([`Host::begins`]).
fn run(
    lua: &Lua,
    inner: &Inner,
    host: &RefCell<&mut dyn Host>,
    function: &str,
    nth: usize,
) -> Result<Outcome, Error> {
    if refused(function) {
        return Ok(Outcome::Refused);
    }
    let (function, entry) = inner
        .found(function)
        .and_then(|(name, entries)| Some((name, entries.get(nth)?)))
        .ok_or_else(|| Error::NoFunction {
            tree: inner.tree.clone(),
            function: function.to_owned(),
        })?;
    let key = done_of(entry);
    if host.borrow().is_done(&key) {
        return Ok(Outcome::Done);
    }
    if !host.borrow_mut().may_run(function) {
        return Ok(Outcome::Refused);
    }
    if inner.running.borrow().len() >= CALL_DEPTH {
        return Err(Error::CallDepth {
            tree: inner.tree.clone(),
            function: function.to_owned(),
            depth: CALL_DEPTH,
        });
    }
    host.borrow_mut().begins(function);
    inner.running.borrow_mut().push(key);
    let outcome = run_entry(lua, inner, host, entry, function);
    inner.running.borrow_mut().pop();
    host.borrow_mut().ends();
    outcome
}

/// A function marked done, by its file and its key in the file's table: a key is the function's
/// own within its file alone, which another file's function of the same name shares (#2810).
pub type Done = (String, String);

/// The function of the index's entry `entry` as it is marked done ([`Done`]).
fn done_of(entry: &opensacred_data::luau::Entry) -> Done {
    (entry.file.clone(), entry.key.clone())
}

/// Runs the function `function` of the index's entry `entry` ([`run`]).
fn run_entry(
    lua: &Lua,
    inner: &Inner,
    host: &RefCell<&mut dyn Host>,
    entry: &opensacred_data::luau::Entry,
    function: &str,
) -> Result<Outcome, Error> {
    let failed = |e: mlua::Error| {
        if inner.steps.get() > inner.budget.get() {
            Error::Interrupted {
                tree: inner.tree.clone(),
                file: entry.file.clone(),
                function: function.to_owned(),
                steps: inner.budget.get(),
            }
        } else {
            Error::Failed {
                tree: inner.tree.clone(),
                file: entry.file.clone(),
                function: function.to_owned(),
                message: e.to_string(),
            }
        }
    };
    let table = file(lua, inner, &entry.file).map_err(failed)?;
    let code: Function = table.get(entry.key.as_str()).map_err(failed)?;
    for _ in 0..=AGAIN_MOST {
        match code.call::<Value>(()).map_err(failed)? {
            Value::Boolean(false) => return Ok(Outcome::Stopped),
            Value::String(end) if end.to_string_lossy() == "done" => {
                host.borrow_mut().mark_done(done_of(entry));
                return Ok(Outcome::Ran);
            }
            Value::String(end) if end.to_string_lossy() == "again" => {}
            _ => return Ok(Outcome::Ran),
        }
    }
    Err(Error::Again {
        tree: inner.tree.clone(),
        function: function.to_owned(),
    })
}

/// The table of the file `name`'s functions, loaded from its bytecode in an environment of its
/// own as first asked for, and kept.
fn file(lua: &Lua, inner: &Inner, name: &str) -> mlua::Result<Table> {
    if let Some(table) = inner.files.borrow().get(name) {
        return Ok(table.clone());
    }
    let bytes =
        (inner.load)(name).ok_or_else(|| mlua::Error::runtime(format!("no bytecode of {name}")))?;
    let environment = lua.create_table()?;
    environment.set_metatable(Some(inner.environment.clone()))?;
    let table: Table = lua
        .load(&bytes[..])
        .set_mode(ChunkMode::Binary)
        .set_name(name)
        .set_environment(environment)
        .eval()?;
    // Freeze the returned module table so cached functions cannot mutate shared module slots across
    // calls (#7047).
    table.set_readonly(true);
    inner
        .files
        .borrow_mut()
        .insert(name.to_owned(), table.clone());
    Ok(table)
}

/// A Luau value as an operand, rejecting cyclic tables and nesting beyond [`OPERAND_DEPTH`]
/// (#7047).
fn operand(value: &Value) -> mlua::Result<Operand> {
    let mut visiting = Vec::new();
    operand_inner(value, 0, &mut visiting)
}

/// Recursive helper for [`operand`] tracking table nesting `depth` and ancestor table pointers in
/// `visiting` so cycles and deeply nested tables fail cleanly rather than overflowing the stack.
fn operand_inner(
    value: &Value,
    depth: usize,
    visiting: &mut Vec<*const c_void>,
) -> mlua::Result<Operand> {
    match value {
        Value::Boolean(b) => Ok(Operand::Bool(*b)),
        Value::Number(n) => Ok(Operand::Number(*n)),
        Value::Integer(n) => Ok(Operand::Number(f64::from(
            i32::try_from(*n).unwrap_or(i32::MAX),
        ))),
        Value::String(text) => Ok(Operand::Text(text.to_string_lossy())),
        Value::Table(table) => {
            if depth >= OPERAND_DEPTH {
                return Err(mlua::Error::runtime(format!(
                    "operand table nesting exceeded {OPERAND_DEPTH}"
                )));
            }
            let ptr = table.to_pointer();
            if visiting.contains(&ptr) {
                return Err(mlua::Error::runtime("cyclic table in operand"));
            }
            visiting.push(ptr);
            let result = if table.raw_len() > 0 {
                let mut items = Vec::new();
                for item in table.sequence_values::<Value>() {
                    items.push(operand_inner(&item?, depth + 1, visiting)?);
                }
                Ok(Operand::List(items))
            } else {
                let mut tags = BTreeMap::new();
                for pair in table.pairs::<String, Value>() {
                    let (key, val) = pair?;
                    tags.insert(key, operand_inner(&val, depth + 1, visiting)?);
                }
                Ok(Operand::Tags(tags))
            };
            visiting.pop();
            result
        }
        _ => Ok(Operand::Nil),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use opensacred_data::luau::Entry;

    use super::*;

    /// A host that records what it is asked, answers a condition `ok` true, counts a variable
    /// `n` up, and knows no `mystery`; `set_up` runs `OnSetUp`, then `Trigger`, then, where the
    /// trigger ran through, `OnEnter`, as a quest's transitions do, and keeps their answers.
    #[derive(Default)]
    struct Recorder {
        records: Vec<(String, Vec<Operand>)>,
        n: i32,
        answers: Vec<Vec<bool>>,
        /// The records' names, and the functions' beginnings (`+Name`) and ends (`-`), in order.
        events: Vec<String>,
        done: BTreeSet<Done>,
    }

    impl Host for Recorder {
        fn record(&mut self, name: &str, operands: &[Operand], ran: &[bool]) -> Handled {
            if name == "set_up" {
                return match ran {
                    [] => Handled::Run("OnSetUp".to_owned()),
                    [_] => Handled::Run("Trigger".to_owned()),
                    [_, true] => Handled::Run("OnEnter".to_owned()),
                    _ => {
                        self.answers.push(ran.to_vec());
                        Handled::Done
                    }
                };
            }
            self.records.push((name.to_owned(), operands.to_vec()));
            self.events.push(name.to_owned());
            match name {
                "ok" => Handled::Answer(true),
                "broken" => Handled::Failed("it broke".to_owned()),
                "mystery" => Handled::Unknown,
                _ => Handled::Done,
            }
        }

        fn var(&mut self, name: &str) -> Option<i32> {
            if name == "n" {
                self.n += 1;
                return Some(self.n);
            }
            (name == "GNr").then_some(self.n)
        }

        fn begins(&mut self, function: &str) {
            self.events.push(format!("+{function}"));
        }

        fn defer(&mut self, function: &str, operands: &[Operand]) -> bool {
            // A call naming a creature, as the game's host defers one under the anim mode.
            let deferred =
                matches!(operands.first(), Some(Operand::Tags(tags)) if tags.contains_key("_01"));
            if deferred {
                self.events.push(format!("deferred {function}"));
            }
            deferred
        }

        fn ends(&mut self) {
            self.events.push("-".to_owned());
        }

        fn is_done(&self, done: &Done) -> bool {
            self.done.contains(done)
        }

        fn mark_done(&mut self, done: Done) {
            self.done.insert(done);
        }
    }

    /// A runtime of the files `sources` (name, Luau), each function indexed by its key (`t.Name`
    /// or `t["Name#2"]`, filed under its name before the `#`), and how many times each file was
    /// loaded.
    fn runtime(sources: &[(&str, &str)]) -> (Runtime, Rc<RefCell<BTreeMap<String, u32>>>) {
        let mut index = Index::default();
        let mut bytecode = BTreeMap::new();
        for &(file, source) in sources {
            bytecode.insert(
                file.to_owned(),
                mlua::chunk::Compiler::new()
                    .compile(source)
                    .expect("the test's source compiles"),
            );
            for key in source.lines().filter_map(|line| {
                let line = line.trim();
                match line.strip_prefix("t[\"") {
                    Some(rest) => rest.split_once('"').map(|(key, _)| key),
                    None => line
                        .strip_prefix("t.")
                        .and_then(|rest| rest.split_once(" ="))
                        .map(|(key, _)| key.trim()),
                }
            }) {
                let name = key.split_once('#').map_or(key, |(name, _)| name);
                index
                    .functions
                    .entry(name.to_owned())
                    .or_default()
                    .push(Entry {
                        file: file.to_owned(),
                        key: key.to_owned(),
                    });
            }
        }
        let loads = Rc::new(RefCell::new(BTreeMap::new()));
        let counted = Rc::clone(&loads);
        let runtime = Runtime::new("TEST", index, move |file| {
            *counted.borrow_mut().entry(file.to_owned()).or_insert(0) += 1;
            bytecode.get(file).cloned()
        })
        .expect("the runtime starts");
        (runtime, loads)
    }

    #[test]
    fn a_call_runs_its_records_through_the_host() {
        let (runtime, _) = runtime(&[(
            "start.luau",
            "local t = {}\n\
             t.Start = function()\n\
               create_npc({ _01 = \"novice\", _2A = { 3237, 2514, 0 } })\n\
               if ok({}) then go({ n = var(\"gold\") }) end\n\
               return true\n\
             end\n\
             return t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(runtime.call("Start", &mut host).ok(), Some(Outcome::Ran));
        let names: Vec<&str> = host.records.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["create_npc", "ok", "go"]);
        let Operand::Tags(tags) = &host.records[0].1[0] else {
            panic!("the operands are a table of tags");
        };
        assert_eq!(tags.get("_01"), Some(&Operand::Text("novice".to_owned())));
        assert_eq!(
            tags.get("_2A"),
            Some(&Operand::List(vec![
                Operand::Number(3237.0),
                Operand::Number(2514.0),
                Operand::Number(0.0)
            ]))
        );
    }

    #[test]
    fn a_call_that_the_host_defers_does_not_run() {
        let (runtime, _) = runtime(&[(
            "start.luau",
            "local t = {}\n\
             t.Outer = function()\n  call(\"Inner\", { _01 = \"novice\" })\n  call(\"Inner\")\n  return true\nend\n\
             t.Inner = function()\n  inside({})\n  return true\nend\n\
             return t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(runtime.call("Outer", &mut host).ok(), Some(Outcome::Ran));
        // The call naming a creature is the host's to run later; the other runs at once.
        assert_eq!(
            host.events,
            ["+Outer", "deferred Inner", "+Inner", "inside", "-", "-"]
        );
    }

    #[test]
    fn the_host_hears_each_function_that_runs_begin_and_end() {
        let (runtime, _) = runtime(&[(
            "start.luau",
            "local t = {}\n\
             t.Outer = function()\n  before({})\n  call(\"Inner\")\n  after({})\n  return true\nend\n\
             t.Inner = function()\n  inside({})\n  return \"done\"\nend\n\
             return t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(runtime.call("Outer", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(
            host.events,
            ["+Outer", "before", "+Inner", "inside", "-", "after", "-"]
        );
        // A function marked done neither begins nor ends.
        host.events.clear();
        assert_eq!(runtime.call("Inner", &mut host).ok(), Some(Outcome::Done));
        assert!(host.events.is_empty());
    }

    #[test]
    fn a_record_runs_the_functions_its_host_asks_for_in_its_middle() {
        let (quest, _) = runtime(&[
            (
                "start.luau",
                "local t = {}\nt.Start = function()\n  before({})\n  set_up({})\n  after({})\n  return true\nend\nreturn t",
            ),
            (
                "quest.luau",
                "local t = {}\n\
                 t.OnSetUp = function() made({}) return true end\n\
                 t.Trigger = function() if ok({}) then return true end return false end\n\
                 t.OnEnter = function() entered({}) return true end\n\
                 return t",
            ),
        ]);
        let mut host = Recorder::default();
        assert_eq!(quest.call("Start", &mut host).ok(), Some(Outcome::Ran));
        // The sections' records in the middle of the transition's, in the order run.
        let names: Vec<&str> = host.records.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["before", "made", "ok", "entered", "after"]);
        assert_eq!(host.answers, [vec![true, true, true]]);
        // A section the tree lacks answers false, and the transition goes on without it.
        let (lacking, _) = runtime(&[(
            "start.luau",
            "local t = {}\nt.Start = function()\n  set_up({})\n  return true\nend\nreturn t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(lacking.call("Start", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(host.answers, [vec![false, false]]);
    }

    #[test]
    fn a_call_of_another_file_loads_it_once() {
        let (runtime, loads) = runtime(&[
            (
                "a.luau",
                "local t = {}\nt.First = function()\n  call(\"Second\", {})\n  return true\nend\nreturn t",
            ),
            (
                "b.luau",
                "local t = {}\nt.Second = function()\n  touch({})\n  return true\nend\nreturn t",
            ),
        ]);
        let mut host = Recorder::default();
        for _ in 0..3 {
            assert_eq!(runtime.call("First", &mut host).ok(), Some(Outcome::Ran));
        }
        assert_eq!(host.records.len(), 3);
        assert_eq!(loads.borrow().get("b.luau"), Some(&1));
        assert_eq!(runtime.files(), 2);
    }

    #[test]
    fn a_call_of_a_function_that_the_tree_lacks_runs_nothing_and_its_caller_goes_on() {
        // The Underworld's start calls `rg24_goodie1`, which its tree lacks (#2466).
        let (runtime, _) = runtime(&[(
            "start.luau",
            "local t = {}\nt.StartCode = function()\n  touch({})\n  \
             call(\"rg24_goodie1\")\n  touch({})\n  return true\nend\nreturn t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(
            runtime.call("StartCode", &mut host).ok(),
            Some(Outcome::Ran)
        );
        assert_eq!(host.records.len(), 2);
    }

    #[test]
    fn a_calls_name_built_with_var_is_expanded() {
        // The gravestones' `grab_ok` calls `grab_+Var(GNr)` (#2468); `GNr` set to 0 expands to
        // `"0"`, while an unset variable expands to `""` (`ConstructVar`, `0x460720`, #5867).
        let (runtime, _) = runtime(&[(
            "grab.luau",
            "local t = {}\nt.grab_ok = function()\n  call(\"grab_+Var(GNr)\")\n  \
             call(\"grab_+Var(Unset)\")\n  return true\nend\n\
             t.grab_0 = function()\n  touch({})\n  return true\nend\n\
             t.grab_ = function()\n  touch({})\n  return true\nend\nreturn t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(runtime.call("grab_ok", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(host.records.len(), 2);
        assert!(host.events.iter().any(|event| event == "+grab_0"));
        assert!(host.events.iter().any(|event| event == "+grab_"));
        assert_eq!(expand("a+VAR(x)b+var(y)", |_| Some(7)), "a7b7");
        assert_eq!(
            expand("STATUE_POWERUP_0+Var(s)", |_| None),
            "STATUE_POWERUP_0"
        );
        assert_eq!(
            expand("STATUE_POWERUP_0+Var(s)", |_| Some(0)),
            "STATUE_POWERUP_00"
        );
        assert_eq!(expand("a+Var(neg)+b", |_| Some(-3)), "a-3b");
        assert_eq!(
            expand("POOL1_HQ_+Var(PoolDLG)+_+Var(Z)", |name| {
                (name == "Z").then_some(0)
            }),
            "POOL1_HQ__0"
        );
        assert_eq!(expand("no+var(end", |_| Some(7)), "no+var(end");
    }

    #[test]
    fn var_with_fallback_expands_inner_vars_and_preserves_default_when_outer_unset() {
        let (runtime, _) = runtime(&[(
            "expr.luau",
            "local t = {}\n\
             t.run = function()\n\
               touch({ a = var(\"A+Var(B)\", -1), b = var(\"OUTER\", -1), c = var(\"MISSING\") })\n\
               return true\n\
             end\nreturn t",
        )]);
        struct Vars(BTreeMap<String, i32>, Vec<Operand>);
        impl Host for Vars {
            fn record(&mut self, _name: &str, operands: &[Operand], _ran: &[bool]) -> Handled {
                self.1.extend(operands.iter().cloned());
                Handled::Done
            }
            fn var(&mut self, name: &str) -> Option<i32> {
                self.0.get(name).copied()
            }
        }
        let read = |vars: &[(&str, i32)]| -> (f64, f64, f64) {
            let mut host = Vars(
                vars.iter().map(|&(k, v)| (k.to_owned(), v)).collect(),
                Vec::new(),
            );
            assert_eq!(runtime.call("run", &mut host).ok(), Some(Outcome::Ran));
            let Operand::Tags(tags) = &host.1[0] else {
                panic!("expected tags");
            };
            let num = |k| match tags.get(k) {
                Some(Operand::Number(n)) => *n,
                other => panic!("expected number for {k}, got {other:?}"),
            };
            (num("a"), num("b"), num("c"))
        };
        // Unset inner `B` expands to "" (`"A"` = 5, not `"A0"`), unset literal `"OUTER"` keeps -1,
        // 1-arg `var("MISSING")` stays 0.
        assert_eq!(read(&[("A", 5), ("A0", 99)]), (5.0, -1.0, 0.0));
        // Set inner `B = 1` with unset outer `"A1"` keeps -1 (not 0); set `"OUTER"` returns 9.
        assert_eq!(read(&[("B", 1), ("OUTER", 9)]), (-1.0, 9.0, 0.0));
    }

    #[test]
    fn a_call_finds_its_function_by_its_name_case_aside() {
        // Quest 72's `AnimEnd72` calls `init73`, the function `Init73` (#2222).
        let (runtime, _) = runtime(&[
            (
                "quests/72.luau",
                "local t = {}\nt.AnimEnd72 = function()\n  call(\"init73\")\n  return true\nend\nreturn t",
            ),
            (
                "quests/73.luau",
                "local t = {}\nt.Init73 = function()\n  touch({})\n  return true\nend\nreturn t",
            ),
        ]);
        let mut host = Recorder::default();
        assert_eq!(
            runtime.call("AnimEnd72", &mut host).ok(),
            Some(Outcome::Ran)
        );
        assert_eq!(host.records.len(), 1);
        // The host hears the function's own name; the index counts its entries by either.
        assert!(host.events.iter().any(|event| event == "+Init73"));
        assert_eq!(
            (runtime.entries("INIT73"), runtime.entries("Init73")),
            (1, 1)
        );
        assert!(matches!(
            runtime.call("Init74", &mut host),
            Err(Error::NoFunction { .. })
        ));
    }

    /// A runtime of a region's `Init` written twice, the first marking itself done.
    fn runtime_of_region() -> (Runtime, Rc<RefCell<BTreeMap<String, u32>>>) {
        runtime(&[(
            "regions/2.luau",
            "local t = {}\n\
             t[\"Region2Init\"] = function() first({}) return \"done\" end\n\
             t[\"Region2Init#2\"] = function() second({}) return true end\n\
             return t",
        )])
    }

    #[test]
    fn a_function_marked_done_leaves_its_namesake_of_another_file_running() {
        // A dialogue's function and a quest's of one name, each the first of it in its file, so
        // that both have the name for their key (#2810).
        let (runtime, _) = runtime(&[
            (
                "dialogs/71.luau",
                "local t = {}\n\
                 t[\"Sprich71\"] = function() talked({}) return \"done\" end\n\
                 return t",
            ),
            (
                "quests/71.luau",
                "local t = {}\n\
                 t[\"Sprich71\"] = function() quest({}) return true end\n\
                 return t",
            ),
        ]);
        let mut host = Recorder::default();
        assert_eq!(runtime.entries("Sprich71"), 2);
        assert_eq!(runtime.call("Sprich71", &mut host).ok(), Some(Outcome::Ran));
        // The dialogue's marked done, the quest's still runs.
        assert_eq!(
            runtime.call_entry("Sprich71", 1, &mut host).ok(),
            Some(Outcome::Ran)
        );
        assert_eq!(
            runtime.call("Sprich71", &mut host).ok(),
            Some(Outcome::Done)
        );
        let names: Vec<&str> = host.records.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["talked", "quest"]);
        assert_eq!(
            host.done.iter().cloned().collect::<Vec<_>>(),
            [("dialogs/71.luau".to_owned(), "Sprich71".to_owned())]
        );
    }

    #[test]
    fn a_name_written_again_calls_each_of_its_functions_by_its_place() {
        let (runtime, _) = runtime_of_region();
        let mut host = Recorder::default();
        assert_eq!(runtime.entries("Region2Init"), 2);
        assert_eq!(runtime.entries("Region3Init"), 0);
        assert_eq!(
            runtime.call_entry("Region2Init", 1, &mut host).ok(),
            Some(Outcome::Ran)
        );
        // First run of `DeleteFunktionBlock` runs its body and answers `Ran` (`0x46BA90` returns
        // 1); later calls skip the body and answer `Done` (`0x46BD87` returns 0).
        let first = runtime.call("Region2Init", &mut host).ok();
        assert_eq!(first, Some(Outcome::Ran));
        assert!(first.unwrap().ran());
        // The first marked done, the second still runs.
        let second = runtime.call("Region2Init", &mut host).ok();
        assert_eq!(second, Some(Outcome::Done));
        assert!(!second.unwrap().ran());
        assert_eq!(
            runtime.call_entry("Region2Init", 1, &mut host).ok(),
            Some(Outcome::Ran)
        );
        let names: Vec<&str> = host.records.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["second", "first", "second"]);
        assert!(runtime.call_entry("Region2Init", 2, &mut host).is_err());
        // A runtime made anew honours the host's functions marked done directly.
        assert_eq!(
            host.done.iter().cloned().collect::<Vec<_>>(),
            [("regions/2.luau".to_owned(), "Region2Init".to_owned())]
        );
        let (again, _) = runtime_of_region();
        assert_eq!(
            again.call("Region2Init", &mut host).ok(),
            Some(Outcome::Done)
        );
    }

    #[test]
    fn a_global_written_fails_and_names_its_function() {
        let (runtime, _) = runtime(&[(
            "f.luau",
            "local t = {}\nt.Writes = function()\n  x = 1\n  return true\nend\nreturn t",
        )]);
        let error = runtime
            .call("Writes", &mut Recorder::default())
            .expect_err("a global written fails");
        let text = error.to_string();
        assert!(text.contains("TEST") && text.contains("f.luau") && text.contains("Writes"));
        assert!(text.contains("a global written"), "{text}");
    }

    #[test]
    fn a_runaway_loop_is_interrupted() {
        let (mut runtime, _) = runtime(&[(
            "loop.luau",
            "local t = {}\nt.Forever = function()\n  while true do end\n  return true\nend\nreturn t",
        )]);
        runtime.set_budget(10_000);
        let error = runtime
            .call("Forever", &mut Recorder::default())
            .expect_err("the loop is interrupted");
        assert!(matches!(error, Error::Interrupted { .. }), "{error}");
        assert!(error.to_string().contains("Forever"));
    }

    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn the_seraphims_start_and_her_starting_sector_load_and_run() {
        // The converter's Luau of the Seraphim's tree (`opensacred-convert netscript`).
        let tree = opensacred_locate::checkout().join("assets-src/netscript/type_npc_seraphim");
        let index: Index = ron::from_str(
            &std::fs::read_to_string(tree.join(opensacred_data::luau::INDEX))
                .expect("the tree's index is converted"),
        )
        .expect("the index reads");
        let compiling = Rc::new(Cell::new(std::time::Duration::ZERO));
        let spent = Rc::clone(&compiling);
        let runtime = Runtime::new("TYPE_NPC_SERAPHIM", index, move |file| {
            let source = std::fs::read_to_string(tree.join(file)).ok()?;
            let started = std::time::Instant::now();
            let bytes = mlua::chunk::Compiler::new().compile(source).ok();
            spent.set(spent.get() + started.elapsed());
            bytes
        })
        .expect("the runtime starts");
        /// A host that does every action and answers every condition false.
        struct Quiet(u32);
        impl Host for Quiet {
            fn record(&mut self, _: &str, _: &[Operand], _: &[bool]) -> Handled {
                self.0 += 1;
                Handled::Answer(false)
            }
            fn var(&mut self, _: &str) -> Option<i32> {
                None
            }
        }
        for function in ["StartCode", "Sector5039Init", "Sector5039Enter"] {
            let mut host = Quiet(0);
            let started = std::time::Instant::now();
            let ended = runtime.call(function, &mut host);
            let took = started.elapsed();
            println!(
                "{function}: {ended:?}, {} records in {:.1} ms with {:.1} ms of compiling",
                host.0,
                took.as_secs_f64() * 1000.0,
                compiling.take().as_secs_f64() * 1000.0
            );
            assert!(ended.is_ok(), "{function}: {ended:?}");
        }
    }

    #[test]
    fn a_call_answers_how_its_function_ended() {
        let (runtime, _) = runtime(&[(
            "ends.luau",
            "local t = {}\n\
             t.Stops = function() return false end\n\
             t.Once = function() touch({}) return \"done\" end\n\
             t.CallOnce = function() if call(\"Once\") then return true end return false end\n\
             t.Thrice = function() if var(\"n\") < 3 then return \"again\" end return true end\n\
             t.Fails = function() broken({}) return true end\n\
             t.Asks = function() mystery({}) if mystery({}) then return true end return false end\n\
             return t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(
            runtime.call("Stops", &mut host).ok(),
            Some(Outcome::Stopped)
        );
        // First call of a `DeleteFunktionBlock` function runs and reports `Ran` (`call()` true);
        // the second skips the body and reports `Done` (`call()` false).
        assert_eq!(runtime.call("CallOnce", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(
            runtime.call("CallOnce", &mut host).ok(),
            Some(Outcome::Stopped)
        );
        assert_eq!(runtime.call("Once", &mut host).ok(), Some(Outcome::Done));
        assert_eq!(host.records.len(), 1);
        // It starts again until its variable reaches 3.
        assert_eq!(runtime.call("Thrice", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(host.n, 3);
        assert!(runtime.call("Fails", &mut host).is_err());
        // A record without a meaning: an action skipped, a condition failing, reported once.
        assert_eq!(runtime.call("Asks", &mut host).ok(), Some(Outcome::Stopped));
        assert_eq!(runtime.unknown(), ["mystery"]);
        assert!(runtime.call("Missing", &mut host).is_err());
    }

    #[test]
    fn the_runner_refuses_the_dynamic_quests_functions() {
        let (runtime, _) = runtime(&[(
            "dq.luau",
            "local t = {}\n\
             t.DQStartRegion1 = function() touch({}) return true end\n\
             t.InitRg01Pools = function() touch({}) return true end\n\
             t.Region1Enter = function() if call(\"dqtrgregion1\") then touch({}) end return true end\n\
             return t",
        )]);
        let mut host = Recorder::default();
        assert_eq!(
            runtime.call("DQStartRegion1", &mut host).ok(),
            Some(Outcome::Refused)
        );
        assert_eq!(
            runtime.call("InitRg01Pools", &mut host).ok(),
            Some(Outcome::Refused)
        );
        // A call of one, missing or not, answers that it did not run.
        assert_eq!(
            runtime.call("Region1Enter", &mut host).ok(),
            Some(Outcome::Ran)
        );
        assert!(host.records.is_empty());
        assert!(refused("InitRg+VAR(DQ_Quest)+ZielEskortiereNPC"));
        assert!(refused("initrg5Pools"));
        // `Pools` and `(DQ_Quest)` are found as they are written.
        assert!(!refused("InitRg5pools"));
        assert!(!refused("InitRg12"));
        assert!(!refused("Region1Init"));
    }

    #[test]
    fn canonical_and_may_run_gate_top_level_and_nested_calls() {
        struct Gated {
            allowed: BTreeSet<String>,
            events: Vec<String>,
        }
        impl Host for Gated {
            fn record(&mut self, name: &str, _: &[Operand], ran: &[bool]) -> Handled {
                if name == "run_inner" {
                    return if ran.is_empty() {
                        Handled::Run("blocked".to_owned())
                    } else {
                        self.events.push(format!("ran={}", ran[0]));
                        Handled::Done
                    };
                }
                self.events.push(name.to_owned());
                Handled::Done
            }
            fn var(&mut self, _: &str) -> Option<i32> {
                None
            }
            fn may_run(&mut self, function: &str) -> bool {
                self.allowed.contains(function)
            }
            fn begins(&mut self, function: &str) {
                self.events.push(format!("+{function}"));
            }
            fn ends(&mut self) {
                self.events.push("-".to_owned());
            }
        }
        let (runtime, _) = runtime(&[(
            "gate.luau",
            "local t = {}\n\
             t.Outer = function()\n  call(\"BLOCKED\")\n  run_inner({})\n  return true\nend\n\
             t.blocked = function()\n  hit({})\n  return true\nend\n\
             return t",
        )]);
        assert_eq!(runtime.canonical("BLOCKED"), Some("blocked"));
        assert_eq!(runtime.canonical("missing"), None);
        let mut host = Gated {
            allowed: BTreeSet::from(["Outer".to_owned()]),
            events: Vec::new(),
        };
        assert_eq!(
            runtime.call("BLOCKED", &mut host).ok(),
            Some(Outcome::Refused)
        );
        assert!(host.events.is_empty());
        assert_eq!(runtime.call("outer", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(host.events, ["+Outer", "ran=false", "-"]);
    }

    #[test]
    fn delete_function_block_with_names_or_0x0b_marks_functions_done() {
        let (runtime, _) = runtime(&[(
            "del.luau",
            "local t = {}\n\
             t.disable_targets = function()\n\
               delete_function_block({ _01 = { \"TARGET_A\", \"target_+Var(GNr)\" } })\n\
               return false\n\
             end\n\
             t.target_a = function() hit({}) return true end\n\
             t.target_2 = function() hit({}) return true end\n\
             t.disable_self = function()\n\
               hit({})\n\
               delete_function_block({ _0B = 1 })\n\
               return false\n\
             end\n\
             return t",
        )]);
        let mut host = Recorder {
            n: 2,
            ..Recorder::default()
        };
        assert_eq!(
            runtime.call("disable_targets", &mut host).ok(),
            Some(Outcome::Stopped)
        );
        assert_eq!(
            runtime.call("target_a", &mut host).ok(),
            Some(Outcome::Done)
        );
        assert_eq!(
            runtime.call("target_2", &mut host).ok(),
            Some(Outcome::Done)
        );
        assert!(host.records.is_empty());

        assert_eq!(
            runtime.call("disable_self", &mut host).ok(),
            Some(Outcome::Stopped)
        );
        assert_eq!(host.records.len(), 1);
        assert_eq!(
            runtime.call("disable_self", &mut host).ok(),
            Some(Outcome::Done)
        );
        assert_eq!(host.records.len(), 1);
    }

    #[test]
    fn record_closures_are_cached_across_calls_while_global_writes_still_fail() {
        let (runtime, _) = runtime(&[
            (
                "a.luau",
                "local t = {}\n\
                 local saved\n\
                 t.First = function()\n\
                   saved = touch\n\
                   if touch == saved then ok({}) end\n\
                   return true\n\
                 end\n\
                 t.Second = function()\n\
                   if touch == saved then ok({}) end\n\
                   return true\n\
                 end\n\
                 t.WriteCached = function()\n\
                   touch = 1\n\
                   return true\n\
                 end\n\
                 t.WriteBuiltin = function()\n\
                   var = 1\n\
                   return true\n\
                 end\n\
                 return t",
            ),
            (
                "b.luau",
                "local t = {}\n\
                 t.Other = function()\n\
                   touch({})\n\
                   return true\n\
                 end\n\
                 return t",
            ),
        ]);
        let mut host = Recorder::default();
        assert_eq!(runtime.call("First", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(runtime.call("Second", &mut host).ok(), Some(Outcome::Ran));
        assert_eq!(runtime.call("Other", &mut host).ok(), Some(Outcome::Ran));
        let names: Vec<&str> = host.records.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["ok", "ok", "touch"]);
        for writer in ["WriteCached", "WriteBuiltin"] {
            let err = runtime
                .call(writer, &mut host)
                .expect_err("writing a cached or built-in global still fails");
            assert!(err.to_string().contains("a global written"), "{err}");
        }
    }

    #[test]
    fn sandbox_enforces_memory_limit_on_large_allocations() {
        let (mut runtime, _) = runtime(&[(
            "oom.luau",
            "local t = {}\n\
             t.StringBomb = function()\n\
               local _ = string.rep(\"a\", 5000000)\n\
               return true\n\
             end\n\
             t.TableBomb = function()\n\
               local _ = table.create(1000000, 1)\n\
               return true\n\
             end\n\
             t.ConcatBomb = function()\n\
               local s = \"aaaaaaaaaaaaaaaa\"\n\
               for _ = 1, 24 do\n\
                 s = s .. s\n\
               end\n\
               return true\n\
             end\n\
             return t",
        )]);
        // Use a tight 2 MiB limit in the unit test so the test stays fast and deterministic.
        runtime.set_memory_limit(2 * 1024 * 1024).unwrap();
        let mut host = Recorder::default();
        for fn_name in ["StringBomb", "TableBomb", "ConcatBomb"] {
            let err = runtime
                .call(fn_name, &mut host)
                .expect_err("oversized allocation must fail under memory limit");
            assert!(
                err.to_string().to_ascii_lowercase().contains("memory"),
                "{fn_name}: unexpected error {err}"
            );
        }
        assert!(runtime.used_memory() < MEMORY_LIMIT);
    }

    #[test]
    fn sandbox_rejects_cyclic_and_deeply_nested_operand_tables() {
        let (runtime, _) = runtime(&[(
            "cycle.luau",
            "local t = {}\n\
             t.CycleMap = function()\n\
               local a = {}\n\
               a._01 = a\n\
               touch(a)\n\
               return true\n\
             end\n\
             t.CycleSeq = function()\n\
               local a = {}\n\
               a[1] = a\n\
               touch(a)\n\
               return true\n\
             end\n\
             t.Deep = function()\n\
               local a = { _01 = 1 }\n\
               for _ = 1, 24 do\n\
                 a = { _01 = a }\n\
               end\n\
               touch(a)\n\
               return true\n\
             end\n\
             t.SharedDag = function()\n\
               local leaf = { _01 = 7 }\n\
               touch({ _01 = leaf, _02 = leaf })\n\
               return true\n\
             end\n\
             return t",
        )]);
        let mut host = Recorder::default();
        for fn_name in ["CycleMap", "CycleSeq"] {
            let err = runtime
                .call(fn_name, &mut host)
                .expect_err("cyclic operand table must fail cleanly");
            assert!(err.to_string().contains("cyclic table"), "{fn_name}: {err}");
        }
        let deep_err = runtime
            .call("Deep", &mut host)
            .expect_err("deeply nested operand table must fail cleanly");
        assert!(
            deep_err.to_string().contains("nesting exceeded"),
            "{deep_err}"
        );
        // A non-cyclic DAG reusing the same subtable in two fields remains valid.
        assert_eq!(
            runtime.call("SharedDag", &mut host).ok(),
            Some(Outcome::Ran)
        );
        assert_eq!(host.records.len(), 1);
    }

    #[test]
    fn sandbox_caps_recursive_call_depth_across_call_and_handled_run() {
        struct RecurHost;
        impl Host for RecurHost {
            fn record(&mut self, name: &str, _: &[Operand], ran: &[bool]) -> Handled {
                if name == "bounce" && ran.is_empty() {
                    Handled::Run("BounceSelf".to_owned())
                } else {
                    Handled::Done
                }
            }
            fn var(&mut self, _: &str) -> Option<i32> {
                None
            }
        }
        let (runtime, _) = runtime(&[(
            "depth.luau",
            "local t = {}\n\
             t.CallSelf = function()\n\
               call(\"CallSelf\")\n\
               return true\n\
             end\n\
             t.BounceSelf = function()\n\
               bounce({})\n\
               return true\n\
             end\n\
             return t",
        )]);
        let mut host = RecurHost;
        for fn_name in ["CallSelf", "BounceSelf"] {
            let err = runtime
                .call(fn_name, &mut host)
                .expect_err("unbounded script recursion must hit CALL_DEPTH");
            assert!(
                err.to_string().contains("call depth exceeded"),
                "{fn_name}: {err}"
            );
        }
    }

    #[test]
    fn sandbox_freezes_module_table_and_bounds_record_closure_cache() {
        let mut flood = String::from(
            "local t = {}\nt.MutateSelf = function()\n  t.Injected = 1\n  return true\nend\n",
        );
        // Generate functions referencing more than CACHE_LIMIT distinct record globals across
        // small chunks so Luau's constant table limit per function is not hit first.
        let per_fn = 100;
        let total_fns = (CACHE_LIMIT / per_fn) + 2;
        for f in 0..total_fns {
            flood.push_str(&format!("t.F{f} = function()\n"));
            for i in 0..per_fn {
                let id = f * per_fn + i;
                flood.push_str(&format!("  local _ = rec_{id}\n"));
            }
            flood.push_str("  return true\nend\n");
        }
        flood.push_str("return t");
        let (runtime, _) = runtime(&[("mod.luau", &flood)]);
        let mut host = Recorder::default();
        let ro_err = runtime
            .call("MutateSelf", &mut host)
            .expect_err("cached module table must be read-only");
        assert!(
            ro_err.to_string().to_ascii_lowercase().contains("readonly"),
            "{ro_err}"
        );
        let mut hit_limit = None;
        for f in 0..total_fns {
            if let Err(err) = runtime.call(&format!("F{f}"), &mut host) {
                hit_limit = Some(err);
                break;
            }
        }
        let err = hit_limit.expect("probing past CACHE_LIMIT must fail cleanly");
        assert!(
            err.to_string().contains("record closure cache limit"),
            "{err}"
        );
    }
}
