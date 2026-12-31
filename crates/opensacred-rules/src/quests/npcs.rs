//! Engine-free NetScript NPC record, `SetNPCState` and `GroupGoto` decoders ([`NpcState`],
//! [`GroupGoto`], [`GroupGotoTarget`], [`Hire`], [`Given`], [`script_spell`], [`created_spell`],
//! [`ruled_spell`], [`stated_spell`], [`world_to_cell`], [`group_goto_walk_point`],
//! [`group_goto_teleport_cell`], [`group_goto_close_turn`], [`hire_of`], [`rises_of`],
//! [`dialogue_table`], [`dialogues_from_index`], [`trade`], [`trader_of`], [`level_tag`],
//! [`script_group`]; docs/re/netscript.md, "`SetNPCState`", "`GroupGoto`", "The tree's load and
//! its tables"; docs/re/ai.md, "The creatures' spells"; docs/decisions/netscript.md, "Tag 0x0A
//! always clears creature dialogues").

use opensacred_data::netscript::{Body, Operand, Record, Value};
use serde::{Deserialize, Serialize};

use super::{MERCHANT, SMITH, TRADER, WIZARD};
use crate::ways;

/// World units per cell (`CreateNPC` `0x482E9D`; docs/02 §5.1).
pub const CELL: f32 = 53.665_63;

/// Side assigned by `SetNPCState` tag `0x85` before any `0x08`/`0x0E` hostility tag (`0x46176A`,
/// `0x48343C`; docs/re/netscript.md, "`SetNPCState`").
pub const RAISED_SIDE: u8 = 2;

/// Operand tag for a creature's dialogue name (`0x48BB40`).
pub const DIALOGUE: u8 = 0x09;
/// Operand tag for a creature's dialogue number, which always clears the dialogue (`0x476A05`).
pub const DIALOGUE_NUMBER: u8 = 0x0A;
/// Operand tag for a creature's home cell and floor (`0x461540`, `+0x2B9`).
pub const HOME: u8 = 0x4D;
/// Operand tag for a creature's death function (`0x461FBC`).
pub const ON_DEATH: u8 = 0x05;
/// Operand tag for a creature's sight function (`0x46204B`).
pub const ON_SIGHT: u8 = 0x60;
/// Operand tag for a creature's script group (`0x4A9EF0`, `+0x249`).
pub const GROUP: u8 = 0x11;
/// Bit separating script group ids from sector-fill pack ids.
pub const SCRIPT_GROUP: u32 = 0x8000_0000;
/// Operand tag for a creature's level tag (`0x482510`).
pub const LEVEL: u8 = 0x1F;
/// Operand tag for the trader whose horse stock a creature joins (`0x4624FC`).
pub const STOCK: u8 = 0x63;
/// Operand tag for a creature's spell/art name (`+0xA880`).
pub const ART: u8 = 0x67;
/// Operand tag for the follower rise-again flag (`0x48BB40`, `+0x2B7` bit `0x08`).
pub const RISES: u8 = 0x6B;
/// Operand tag for white butterflies over a creature's head (`0x462180`).
pub const BUTTERFLIES: u8 = 0x7F;
/// Operand tag releasing a held creature body (`0x461540`).
pub const RELEASES: u8 = 0x80;
/// Operand tag marking a creature as a vision (`0x48290F`).
pub const VISION: u8 = 0xA1;
/// Tag of a trader whose dialogue `CreateNPC`/`SetNPCState` stamps (`0x484326`).
pub const STAMPED: u8 = 0x64;
/// Operand tag of `GroupGoto` that teleports group members instead of walking them (`0x49FD59`).
pub const GROUP_GOTO_TELEPORT: u8 = 0x7B;
/// Operand tag of `GroupGoto` that spawns `FX_GENERIC` variant 1 at each member (`0x49FD60`).
pub const GROUP_GOTO_FX: u8 = 0x8A;
/// ARGB colour passed by `GroupGoto` tag `0x8A` to `FX_GENERIC` variant 1 (`0x4A0120`).
pub const GROUP_GOTO_FX_COLOUR: u32 = 0x0000_80FF;
/// Maximum group size before `GroupGoto` clears the group list and returns (`0x49FDC8`).
pub const GROUP_GOTO_CAP: usize = 1000;
/// `GroupGoto` walk-mode ring radii in world units (`0x49FF40`–`0x4A00FF`): indices `1..=4`,
/// `5..=12`, and `13..`.
const GROUP_GOTO_RADII: [f32; 3] = [20.0, 40.0, 60.0];
/// Degrees-to-radians pi constant read by `GroupGoto` (`0x890E18`).
#[expect(
    clippy::approx_constant,
    reason = "matches Sacred.exe 0x890E18 literal"
)]
const GROUP_GOTO_PI: f32 = 3.1415;
/// Per-axis world-unit threshold below which event `4` turns a standing creature in place instead
/// of walking (`0x52EE60`–`0x52F19A`), and its wider value for horses.
pub const GROUP_GOTO_CLOSE: f32 = 30.0;
pub const GROUP_GOTO_HORSE_CLOSE: f32 = 60.0;

/// The tags of `CreateNPC`/`SetNPCState` that make a trader and their `+0x200` bits (`0x484326`).
pub const TRADES: [(u8, u32); 4] = [
    (0x23, SMITH),
    (0x24, MERCHANT),
    (0x25, WIZARD),
    (0x64, TRADER),
];

/// The tags of `CreateNPC` and `SetNPCState` that hire their creature as the hero's follower or
/// let it go (`0x48BB40`; `(tag, sets, clears)`): `0x100` hires, `0x200` keeps the follower
/// fighting, `0x400` lets it go.
pub const HIRES: [(u8, u32, u32); 5] = [
    (0x37, 0x100, 0),
    (0x4B, 0x300, 0),
    (0x71, 0x900, 0),
    (0x39, 0x400, 0x300),
    (0x65, 0x400, 0x200),
];

/// No-spell name (`0x473306`).
pub const NO_SPELL: &str = "ecs_nospell";
/// Teleport art name (`PHASEN`, reader value `1`).
pub const TELEPORTS: &str = "ecs_teleport";
/// Reader value for [`NO_SPELL`] (`0x473306`).
pub const NO_SPELL_VALUE: i32 = -1;
/// Big summon prefix (`0x473306`, reader value `3`).
pub const SUMMONS: &str = "ecs_bigsummon";
/// Reader value for an unrecognized spell name (`0x4732B0`).
pub const UNKNOWN_SPELL: u8 = 0xFF;

/// The spells that the records' reader gives the names of [`ART`] (`0x473306` on), each name
/// whole and case aside; [`NO_SPELL`] is [`NO_SPELL_VALUE`].
pub const SPELL_NAMES: [(&str, u8); 26] = [
    ("ecs_teleport", 1),
    ("ecs_superfluid", 4),
    ("ecs_firestrike", 5),
    ("ecs_pentagrammkiller", 6),
    ("ecs_kugelblitz", 8),
    ("ecs_firecircle", 11),
    ("ecs_groundpoison", 12),
    ("ecs_lightning_strike", 13),
    ("ecs_freeze", 14),
    ("ecs_holylight", 15),
    ("ecs_holyshield", 22),
    ("ecs_meteor", 26),
    ("ecs_twister", 28),
    ("ecs_windstrike", 29),
    ("ecs_flash", 33),
    ("ecs_icebullets", 34),
    ("ecs_circleofice", 35),
    ("ecs_changeling", 36),
    ("ecs_bubbletrap", 38),
    ("ecs_killerplants", 39),
    ("ecs_plantcage", 40),
    ("ecs_lostsouls", 41),
    ("ecs_naturehealing", 42),
    ("ecs_reanimate", 43),
    ("ecs_healing", 7),
    ("ecs_fireskin", 24),
];

/// The value that the records' reader gives an [`ART`] named `name` (`0x473306` on): the summon's
/// 3, [`SPELL_NAMES`]', [`NO_SPELL_VALUE`] for [`NO_SPELL`], else [`UNKNOWN_SPELL`].
pub fn script_spell(name: &str) -> i32 {
    if name
        .get(..SUMMONS.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(SUMMONS))
    {
        return 3;
    }
    if name.eq_ignore_ascii_case(NO_SPELL) {
        return NO_SPELL_VALUE;
    }
    SPELL_NAMES
        .iter()
        .find(|(known, _)| name.eq_ignore_ascii_case(known))
        .map_or(i32::from(UNKNOWN_SPELL), |&(_, spell)| i32::from(spell))
}

/// What a creature keeps of the spell given it (docs/re/ai.md, "The creatures' spells").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Given {
    /// Its spell (`+0x2B6`), the low byte of the reader's value: 255 a magician's chooser takes
    /// for a spell of none (`casts::mage_spell`).
    Spell(u8),
    /// Its mark cleared (`+0x25F` 0): it runs no specials and fights hand to hand.
    Unmarked,
}

fn low_byte(value: i32) -> u8 {
    value.to_le_bytes()[0]
}

/// What a creature keeps of a `CreateNPC`'s [`ART`] of the reader's value `value`: the mark
/// cleared for [`NO_SPELL_VALUE`] (`0x483D01`), else the value's low byte (`0x483D0A`).
pub fn created_spell(value: i32) -> Given {
    if value == NO_SPELL_VALUE {
        Given::Unmarked
    } else {
        Given::Spell(low_byte(value))
    }
}

/// What a creature that a `MakeGroup` rule equips keeps of the rule's spell of the reader's value
/// `value` (`0x4AB940`): the mark cleared for [`UNKNOWN_SPELL`] (`0x47F08A`), else the value's
/// low byte, 255 for [`NO_SPELL_VALUE`] (`0x47F09B`).
pub fn ruled_spell(value: i32) -> Given {
    if value == i32::from(UNKNOWN_SPELL) {
        Given::Unmarked
    } else {
        Given::Spell(low_byte(value))
    }
}

/// What a creature keeps of a `SetNPCState`'s [`ART`] of the reader's value `value`
/// (`0x461F23`–`0x461F83`): [`NO_SPELL_VALUE`] clears `+0x25F` and `+0x2B6`, `0` writes nothing,
/// and any other value writes its low byte to `+0x2B6` before the unconditional `val & 1` guard
/// (`0x461F72`–`0x461F7C`) zeroes `+0x2B6` for odd values.
pub fn stated_spell(value: i32) -> Option<Given> {
    if value == NO_SPELL_VALUE {
        Some(Given::Unmarked)
    } else if value == 0 {
        None
    } else if value & 1 != 0 {
        Some(Given::Spell(0))
    } else {
        Some(Given::Spell(low_byte(value)))
    }
}

/// Converts raw tag `0x20` world coordinates `(x, y, layer)` into `(cell_x, cell_y, layer)` by
/// the `Teleport`/`Attack` formula `__ftol(coord / 53.66563 + 0.5)` (`0x491E3B`, `0x4A2D1A`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "world coordinate divided by CELL fits easily in i32"
)]
pub fn world_to_cell(x: i32, y: i32, layer: i32) -> (i32, i32, i32) {
    let cell = |coord: i32| ((f64::from(coord) / f64::from(CELL)) + 0.5).trunc() as i32;
    (cell(x), cell(y), layer)
}

/// How a script hires a creature as the hero's follower or lets it go (`0x48BB40`: `0x37`, `0x4B`,
/// `0x71`, `0x39`, `0x65`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hire {
    /// Follower fights alongside the hero (`0x4B`, bit `0x200`).
    Fights,
    /// Escorted follower that does not pick fights (`0x37`, `0x71`, flag 4).
    Escorts,
    /// Releases the follower from the hero (`0x39`, `0x65`, bit `0x400`).
    LetsGo,
}

/// What the tags of a `CreateNPC` or `SetNPCState` of operands `ops` do about the hero's
/// followers ([`HIRES`], `0x462A99`, `0x462BB9`).
pub fn hire_of(ops: &[Operand]) -> Option<Hire> {
    let bits = ops.iter().fold(0, |bits, op| {
        match HIRES.iter().find(|(tag, ..)| *tag == op.tag) {
            Some(&(_, sets, clears)) => bits & !clears | sets,
            None => bits,
        }
    });
    if bits & 0x100 != 0 {
        Some(if bits & 0x200 != 0 {
            Hire::Fights
        } else {
            Hire::Escorts
        })
    } else if bits & 0x400 != 0 {
        Some(Hire::LetsGo)
    } else {
        None
    }
}

/// The bits of `+0x200` of the trade that `tag` gives ([`TRADES`]), 0 for none.
pub fn trade(tag: u8) -> u32 {
    TRADES
        .iter()
        .find(|(traded, _)| *traded == tag)
        .map_or(0, |&(_, bit)| bit)
}

/// The rise-again flag of the last `0x6B` operand in `ops` (`0x48BB40`, `0x461540`;
/// docs/re/netscript.md, "`SetNPCState`"): `Some(true)` above 0, `Some(false)` for 0, and `None`
/// when absent or negative (`-1` sentinel).
pub fn rises_of(ops: &[Operand]) -> Option<bool> {
    let mut value: i32 = -1;
    for op in ops {
        if op.tag != RISES {
            continue;
        }
        match op.value {
            Value::I32(n) => value = n,
            Value::U16(n) => value = i32::from(n),
            Value::U8(n) => value = i32::from(n),
            Value::Marker => value = 0,
            _ => {}
        }
    }
    match value {
        1.. => Some(true),
        0 => Some(false),
        _ => None,
    }
}

/// The trader of a stable's horse named by `name` (`0x63`, `SetOwner:`; `0x4624FC`): `None` for
/// an empty name or `hero` (docs/decisions/netscript.md, "SetNPCState 0x84, 0x8C and 0x63 hero
/// branches omitted").
pub fn trader_of(name: &str) -> Option<String> {
    (!name.is_empty() && !name.eq_ignore_ascii_case("hero")).then(|| name.to_owned())
}

/// A `CreateNPC` or `SetNPCState` record's last [`LEVEL`] operand (`0x482510`); 0 when absent or
/// non-positive.
pub fn level_tag(ops: &[Operand]) -> u32 {
    ops.iter()
        .rev()
        .find_map(|o| match (o.tag, &o.value) {
            (LEVEL, Value::I32(v)) => Some(u32::try_from(*v).unwrap_or(0)),
            (LEVEL, _) => Some(0),
            _ => None,
        })
        .unwrap_or(0)
}

/// The script group of `ops` (`0x4A9EF0`): its last [`GROUP`] operand's non-zero number tagged with
/// [`SCRIPT_GROUP`].
pub fn script_group(ops: &[Operand]) -> Option<u32> {
    ops.iter()
        .rev()
        .find_map(|o| match (o.tag, &o.value) {
            (GROUP, Value::I32(v)) => Some(u32::try_from(*v).unwrap_or(0)),
            _ => None,
        })
        .filter(|&n| n != 0)
        .map(|n| SCRIPT_GROUP | (n & !SCRIPT_GROUP))
}

/// The dialogues' table built from preloaded `Index::dialogues` `(name, icon)` pairs (`0x46F9B0`;
/// docs/re/netscript.md, "The tree's load and its tables"): doubles the first entry with an empty
/// name at index 0 so the n-th entry stands at index n.
pub fn dialogues_from_index(entries: &[(String, i32)]) -> (Vec<String>, Vec<i32>) {
    let mut names = Vec::with_capacity(entries.len() + usize::from(!entries.is_empty()));
    let mut icons = Vec::with_capacity(entries.len() + usize::from(!entries.is_empty()));
    for (name, icon) in entries {
        if names.is_empty() {
            names.push(String::new());
            icons.push(*icon);
        }
        names.push(name.clone());
        icons.push(*icon);
    }
    (names, icons)
}

/// The dialogues' table of `records` by name (`0x46F9B0`; docs/re/netscript.md, "The tree's load
/// and its tables"): type-40 entries in order, doubling the first entry with an empty name at
/// index 0 so no name matches slot 0, and keeping each entry's icon (`values[1]`).
pub fn dialogue_table(records: &[&Record]) -> (Vec<String>, Vec<i32>) {
    let mut table = (Vec::new(), Vec::new());
    for record in records {
        if let Body::Dialog { name, values } = &record.body {
            if table.0.is_empty() {
                table.0.push(String::new());
                table.1.push(values[1]);
            }
            table.0.push(name.clone());
            table.1.push(values[1]);
        }
    }
    table
}

/// What a `SetNPCState` record changes in the creature its `0x01` names (`0x48BB40`, `0x461540`;
/// docs/re/netscript.md, "`SetNPCState`").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NpcState {
    /// Its level tag ([`LEVEL`]), the last; 0 for none.
    pub level: u32,
    /// The flags word that its operand-less tags make (`ways::state_word`), 0 for none.
    pub word: u32,
    /// The last of `0x08` (hostile) and `0x0E` (peaceful).
    pub hostile: Option<bool>,
    /// The trades that its tags `0x23`, `0x24`, `0x25` and `0x64` give it ([`TRADES`]).
    pub trades: u32,
    /// Whether `0x64` stamps its trader's dialogue.
    pub stamped: bool,
    /// Its home (`0x4D`, `+0x2B9`): the cell `(x, y)` and floor byte.
    pub home: Option<(u32, u32, u8)>,
    /// The dialogue it gives the creature, or `Some(None)` to clear it (`0x09`, `0x0A`).
    pub talk: Option<Option<String>>,
    /// Its death (`true`, `0x05`) and sight (`false`, `0x60`) functions in operand order.
    pub deaths: Vec<(bool, String)>,
    /// Its heading in degrees (`0x03`, `0x44DDC0`).
    pub heading: Option<f32>,
    /// Its script group (`0x11`, [`script_group`]).
    pub group: Option<u32>,
    /// Whether it joins a trader's stock of horses (`0x63`), which clears its dialogue.
    pub stocked: bool,
    /// The trader whose stock it joins, by script name.
    pub stock: Option<String>,
    /// Whether it hires its creature as the hero's follower or lets it go ([`hire_of`]).
    pub hire: Option<Hire>,
    /// Whether its `0x6B` sets or clears the rise-again bit ([`rises_of`]).
    pub rises: Option<bool>,
    /// Whether its `0xA1` marks the creature a vision.
    pub vision: bool,
    /// Whether its `0x80` releases the creature's held body.
    pub releases: bool,
    /// The seconds of white butterflies over the creature's head (`0x7F`).
    pub butterflies: Option<u32>,
    /// The spell given by its last `0x67` operand (`0x461F23`–`0x461F83`, [`stated_spell`]).
    pub spell: Option<Given>,
}

impl NpcState {
    /// Decodes a `SetNPCState` from `ops` against the current `dialogues` table (`0x48BB40`;
    /// docs/decisions/netscript.md, "Tag 0x0A always clears creature dialogues").
    pub fn of(ops: &[Operand], dialogues: &[String]) -> Self {
        let markers = ops
            .iter()
            .filter(|o| matches!(o.value, Value::Marker))
            .map(|o| o.tag);
        let mut state = Self {
            level: level_tag(ops),
            word: ways::state_word(markers),
            group: script_group(ops),
            hire: hire_of(ops),
            rises: rises_of(ops),
            vision: ops.iter().any(|op| op.tag == VISION),
            ..Self::default()
        };
        // `0x7F` and `0x80` share one field (`+0x14C`, default 0; `0x48BCD2`, `0x48BCC6`):
        // last wins, `0x80` writing -1.
        let mut effect_14c: i32 = 0;
        let mut spell_val: Option<i32> = None;
        for op in ops {
            match (op.tag, &op.value) {
                (DIALOGUE, Value::Str(name)) => {
                    let index = dialogues.iter().position(|d| d.eq_ignore_ascii_case(name));
                    let found = index.filter(|&i| i > 0).and_then(|i| dialogues.get(i));
                    state.talk = Some(found.cloned());
                }
                (DIALOGUE_NUMBER, _) => {
                    state.talk = Some(None);
                }
                (0x08, Value::Marker) => state.hostile = Some(true),
                (0x0E, Value::Marker) => state.hostile = Some(false),
                (tag, Value::Marker) if trade(tag) != 0 => {
                    state.trades |= trade(tag);
                    state.stamped |= tag == STAMPED;
                }
                (HOME, Value::I32x3([x, y, floor])) => {
                    if let (Ok(x), Ok(y)) = (u32::try_from(*x), u32::try_from(*y)) {
                        state.home = Some((x, y, u8::try_from(*floor).unwrap_or(0)));
                    }
                }
                (ON_DEATH, Value::Str(name)) => state.deaths.push((true, name.clone())),
                (ON_SIGHT, Value::Str(name)) => state.deaths.push((false, name.clone())),
                (0x03, Value::U16(degrees)) => state.heading = Some(f32::from(*degrees)),
                (STOCK, Value::Str(name)) => {
                    state.stock = trader_of(name);
                    state.stocked = state.stock.is_some();
                }
                (ART, Value::Str(name)) => spell_val = Some(script_spell(name)),
                (BUTTERFLIES, Value::I32(n)) => effect_14c = *n,
                (BUTTERFLIES, Value::U16(n)) => effect_14c = i32::from(*n),
                (BUTTERFLIES, Value::U8(n)) => effect_14c = i32::from(*n),
                (RELEASES, Value::Marker) => effect_14c = -1,
                _ => {}
            }
        }
        state.butterflies = u32::try_from(effect_14c).ok().filter(|&s| s > 0);
        state.releases = effect_14c < 0;
        state.spell = spell_val.and_then(stated_spell);
        state
    }

    /// Whether this record alters any tracked creature property (`0x461540`).
    pub fn restates(&self) -> bool {
        self.level > 0
            || self.word != 0
            || self.trades != 0
            || self.stamped
            || self.home.is_some()
            || !self.deaths.is_empty()
            || self.hostile.is_some()
            || self.heading.is_some()
            || self.group.is_some()
            || self.stocked
            || self.talk.is_some()
            || self.hire.is_some()
            || self.rises.is_some()
            || self.vision
            || self.releases
            || self.butterflies.is_some()
            || self.spell.is_some()
    }

    /// The dialogue left on a creature that previously had `talk`, cleared when stocked.
    pub fn talk_of(&self, talk: Option<String>) -> Option<String> {
        let talk = self.talk.clone().unwrap_or(talk);
        talk.filter(|_| !self.stocked)
    }

    /// The new flags word, the stated word (with `0x800` stripped if it cleared trades), and
    /// whether `0x800` cleared the creature's existing trades (`0x461540`).
    pub fn flags_of(&self, old: u32, trades: u32) -> (u32, u32, bool) {
        let mut stated = self.word;
        let untrades = stated & 0x800 != 0 && trades != 0;
        if untrades {
            stated &= !0x800;
        }
        (ways::stated_word(old, stated), stated, untrades)
    }

    /// Whether this record adds a sight function (`0x60`), setting `minds::SIGHT` (`0x461540`).
    pub fn sights(&self) -> bool {
        self.deaths.iter().any(|(replaces, _)| !replaces)
    }
}

/// Destination operand of a `GroupGoto` record (`74`, `0x49FC50`; docs/re/netscript.md,
/// "`GroupGoto`").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupGotoTarget {
    /// Cell `(x, y)` from tag `0x04` (`0x49FD02`), ignoring the record's floor.
    Cell(i32, i32),
    /// Named `DefPos` or `CPOS:<name>` from tag `0x04` (`0x47427D`, `0x49FD02`).
    Named(String),
    /// Raw world coordinates `(wx, wy, floor)` from tag `0x20` (`0x49FCE2`), keeping `floor`.
    World(i32, i32, i32),
}

/// Decoded `GroupGoto` record (`74`, `0x49FC50`; docs/re/netscript.md, "`GroupGoto`").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupGoto {
    /// Script group id tagged with [`SCRIPT_GROUP`] (`0x11`, `> 0`).
    pub group: u32,
    /// Destination from the last `0x04` or `0x20` operand, if present.
    pub target: Option<GroupGotoTarget>,
    /// Teleport mode (`0x7B`, `0x49FD59`).
    pub teleport: bool,
    /// Per-member `FX_GENERIC` variant 1 marker (`0x8A`, `0x49FD60`).
    pub fx: bool,
}

impl GroupGoto {
    /// Decodes a `GroupGoto` record from `ops` (`0x49FC78`–`0x49FD85`), returning `None` when
    /// `0x11` is absent or non-positive (`0x49FD89`).
    pub fn of(ops: &[Operand]) -> Option<Self> {
        let group = script_group(ops)?;
        let mut target = None;
        let mut teleport = false;
        let mut fx = false;
        for op in ops {
            match (op.tag, &op.value) {
                (0x04, Value::I32x3([x, y, _])) => target = Some(GroupGotoTarget::Cell(*x, *y)),
                (0x04, Value::Name(name) | Value::Str(name)) => {
                    target = Some(GroupGotoTarget::Named(name.clone()));
                }
                (0x20, Value::I32x3([x, y, floor])) => {
                    target = Some(GroupGotoTarget::World(*x, *y, *floor));
                }
                (GROUP_GOTO_TELEPORT, Value::Marker) => teleport = true,
                (GROUP_GOTO_FX, Value::Marker) => fx = true,
                _ => {}
            }
        }
        Some(Self {
            group,
            target,
            teleport,
            fx,
        })
    }
}

/// World-unit target `(x, z)` for member `index` of a walk-mode `GroupGoto` (`0x49FF40`–
/// `0x4A00FF`; docs/re/netscript.md, "`GroupGoto`"): member `0` goes to `target` truncated, while
/// `index >= 1` offsets along the isometric-rotated circle of radius 20 (`1..=4`), 40 (`5..=12`),
/// or 60 (`>= 13`) at `degrees` (`0..360`).
pub fn group_goto_walk_point(target: [f32; 2], index: usize, degrees: u32) -> [f32; 2] {
    if index == 0 {
        return [target[0].trunc(), target[1].trunc()];
    }
    let radius = if index <= 4 {
        GROUP_GOTO_RADII[0]
    } else if index <= 12 {
        GROUP_GOTO_RADII[1]
    } else {
        GROUP_GOTO_RADII[2]
    };
    let deg = f32::from(u16::try_from(degrees % 360).unwrap_or(0));
    let rad = deg * GROUP_GOTO_PI * (1.0_f32 / 180.0_f32);
    let (sin, cos) = rad.sin_cos();
    [
        (target[0] + radius * (cos - sin)).trunc(),
        (target[1] + radius * (sin + cos)).trunc(),
    ]
}

/// Landing cell for member `index` of a teleport-mode `GroupGoto` (`0x7B`, `0x49FE64`–`0x49FF3B`;
/// docs/re/netscript.md, "`GroupGoto`"): tries the 3-wide grid slot `(cx + i % 3 - 1,
/// cy + i / 3 - 1)`, then scans the 5 × 5 block centred on that slot (`dx` 0..5, `dy` 0..5) and
/// returns the first cell accepted by `can_land`.
pub fn group_goto_teleport_cell(
    center: (i32, i32),
    index: usize,
    mut can_land: impl FnMut((i32, i32)) -> bool,
) -> Option<(i32, i32)> {
    let idx = i32::try_from(index).ok()?;
    let base = (center.0 + (idx % 3) - 1, center.1 + (idx / 3) - 1);
    if can_land(base) {
        return Some(base);
    }
    for dx in 0..5 {
        for dy in 0..5 {
            let cell = (base.0 + dx - 2, base.1 + dy - 2);
            if can_land(cell) {
                return Some(cell);
            }
        }
    }
    None
}

/// Whether a standing creature receiving event `4` (`0x52F07A`–`0x52F0E9`) is close enough along
/// both axes to turn in place toward the target instead of starting a walk.
pub fn group_goto_close_turn(dx: f32, dz: f32, is_horse: bool) -> bool {
    let limit = if is_horse {
        GROUP_GOTO_HORSE_CLOSE
    } else {
        GROUP_GOTO_CLOSE
    };
    dx.abs() < limit && dz.abs() < limit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(tag: u8, value: Value) -> Operand {
        Operand { tag, value }
    }

    #[test]
    fn spell_decoders_and_world_to_cell() {
        assert_eq!(script_spell("ECS_BIGSUMMON 76"), 3);
        assert_eq!(script_spell("ECS_NOSPELL"), NO_SPELL_VALUE);
        assert_eq!(script_spell("ECS_METEOR"), 26);
        assert_eq!(script_spell("ecs_healing"), 7);
        assert_eq!(script_spell("unknown"), i32::from(UNKNOWN_SPELL));

        assert_eq!(created_spell(NO_SPELL_VALUE), Given::Unmarked);
        assert_eq!(created_spell(26), Given::Spell(26));
        assert_eq!(ruled_spell(i32::from(UNKNOWN_SPELL)), Given::Unmarked);
        assert_eq!(ruled_spell(NO_SPELL_VALUE), Given::Spell(255));
        assert_eq!(ruled_spell(14), Given::Spell(14));

        assert_eq!(stated_spell(NO_SPELL_VALUE), Some(Given::Unmarked));
        assert_eq!(stated_spell(0), None);
        assert_eq!(stated_spell(13), Some(Given::Spell(0)));
        assert_eq!(stated_spell(14), Some(Given::Spell(14)));

        assert_eq!(world_to_cell(0, 0, 0), (0, 0, 0));
        assert_eq!(world_to_cell(54, 107, 2), (1, 2, 2));
        assert_eq!(world_to_cell(-54, -107, 1), (0, -1, 1));
    }

    #[test]
    fn hires_rises_dialogues_and_npc_state() {
        assert_eq!(hire_of(&[]), None);
        assert_eq!(hire_of(&[op(0x37, Value::Marker)]), Some(Hire::Escorts));
        assert_eq!(hire_of(&[op(0x4B, Value::Marker)]), Some(Hire::Fights));
        assert_eq!(
            hire_of(&[op(0x4B, Value::Marker), op(0x39, Value::Marker)]),
            Some(Hire::LetsGo)
        );
        assert_eq!(
            hire_of(&[op(0x71, Value::Marker), op(0x65, Value::Marker)]),
            Some(Hire::Escorts)
        );

        assert_eq!(rises_of(&[]), None);
        assert_eq!(rises_of(&[op(RISES, Value::I32(-1))]), None);
        assert_eq!(rises_of(&[op(RISES, Value::I32(0))]), Some(false));
        assert_eq!(rises_of(&[op(RISES, Value::Marker)]), Some(false));
        assert_eq!(rises_of(&[op(RISES, Value::U16(2))]), Some(true));
        assert_eq!(rises_of(&[op(RISES, Value::U8(1))]), Some(true));

        assert_eq!(trader_of(""), None);
        assert_eq!(trader_of("HERO"), None);
        assert_eq!(trader_of("StableGuy"), Some("StableGuy".into()));
        assert_eq!(level_tag(&[op(LEVEL, Value::I32(12))]), 12);
        assert_eq!(level_tag(&[op(LEVEL, Value::Marker)]), 0);
        assert_eq!(
            script_group(&[op(GROUP, Value::I32(5))]),
            Some(SCRIPT_GROUP | 5)
        );
        assert_eq!(script_group(&[op(GROUP, Value::I32(0))]), None);

        let d1 = Record {
            kind: 40,
            body: Body::Dialog {
                name: "First".into(),
                values: [0, 7],
            },
        };
        let d2 = Record {
            kind: 40,
            body: Body::Dialog {
                name: "Second".into(),
                values: [0, 9],
            },
        };
        let (names, icons) = dialogue_table(&[&d1, &d2]);
        assert_eq!(names, vec!["", "First", "Second"]);
        assert_eq!(icons, vec![7, 7, 9]);
        assert_eq!(
            dialogues_from_index(&[("First".into(), 7), ("Second".into(), 9)]),
            (names.clone(), icons)
        );

        let empty = NpcState::of(&[], &names);
        assert!(!empty.restates());
        assert!(!empty.sights());

        let state = NpcState::of(
            &[
                op(LEVEL, Value::I32(15)),
                op(0x08, Value::Marker),
                op(0x0E, Value::Marker),
                op(0x24, Value::Marker),
                op(STAMPED, Value::Marker),
                op(HOME, Value::I32x3([10, 20, 2])),
                op(DIALOGUE, Value::Str("second".into())),
                op(ON_DEATH, Value::Str("DieFn".into())),
                op(ON_SIGHT, Value::Str("SeeFn".into())),
                op(0x03, Value::U16(90)),
                op(GROUP, Value::I32(4)),
                op(ART, Value::Str("ecs_meteor".into())),
                op(BUTTERFLIES, Value::U16(12)),
                op(VISION, Value::Marker),
            ],
            &names,
        );
        assert!(state.restates());
        assert!(state.sights());
        assert_eq!(state.level, 15);
        assert_eq!(state.hostile, Some(false));
        assert_eq!(state.trades, MERCHANT | TRADER);
        assert!(state.stamped);
        assert_eq!(state.home, Some((10, 20, 2)));
        assert_eq!(state.talk, Some(Some("Second".into())));
        assert_eq!(state.talk_of(None), Some("Second".into()));
        assert_eq!(state.heading, Some(90.0));
        assert_eq!(state.group, Some(SCRIPT_GROUP | 4));
        assert_eq!(state.spell, Some(Given::Spell(26)));
        assert_eq!(state.butterflies, Some(12));
        assert!(!state.releases);
        assert!(state.vision);

        // `0x80` after `0x7F` wins, `0x0A` clears talk, `0x63` clears talk_of, `0x800` clears trades.
        let cleared = NpcState::of(
            &[
                op(DIALOGUE, Value::Str("First".into())),
                op(DIALOGUE_NUMBER, Value::I32(1)),
                op(BUTTERFLIES, Value::I32(10)),
                op(RELEASES, Value::Marker),
                op(STOCK, Value::Str("Trader1".into())),
            ],
            &names,
        );
        assert_eq!(cleared.talk, Some(None));
        assert_eq!(cleared.talk_of(Some("Old".into())), None);
        assert!(cleared.releases);
        assert_eq!(cleared.butterflies, None);
        assert!(cleared.stocked);

        let untrade_state = NpcState {
            word: 0x800,
            ..NpcState::default()
        };
        let (flags, stated, untrades) = untrade_state.flags_of(0, MERCHANT);
        assert!(untrades);
        assert_eq!(stated & 0x800, 0);
        assert_eq!(flags & 0x800, 0);
        let (_, stated_no_trade, untrades_none) = untrade_state.flags_of(0, 0);
        assert!(!untrades_none);
        assert_eq!(stated_no_trade & 0x800, 0x800);
        // Zero word never clears trades (`stated & 0x800 != 0`, not `|`).
        assert!(!NpcState::default().flags_of(0, MERCHANT).2);

        // Repeated hire tag keeps bit set (`|` not `^`).
        assert_eq!(
            hire_of(&[op(0x37, Value::Marker), op(0x37, Value::Marker)]),
            Some(Hire::Escorts)
        );
        // Trailing non-I32 `LEVEL` overrides earlier I32 level to 0.
        assert_eq!(
            level_tag(&[op(LEVEL, Value::I32(12)), op(LEVEL, Value::Marker)]),
            0
        );
        // `NpcState::of` fields: `word`, `hire`, `rises`, `vision` absent, `0x08` hostile,
        // `ON_DEATH` entry, `BUTTERFLIES` I32/U8, non-stamped trade, and index-0 empty dialogue.
        let s_misc = NpcState::of(
            &[
                op(0x08, Value::Marker),
                op(0x24, Value::Marker),
                op(0x12, Value::Marker),
                op(0x4B, Value::Marker),
                op(RISES, Value::U8(1)),
                op(DIALOGUE, Value::Str(String::new())),
                op(ON_DEATH, Value::Str("DieOnly".into())),
                op(BUTTERFLIES, Value::I32(7)),
            ],
            &names,
        );
        assert_ne!(s_misc.word, 0);
        assert_eq!(s_misc.hire, Some(Hire::Fights));
        assert_eq!(s_misc.rises, Some(true));
        assert!(!s_misc.vision);
        assert_eq!(s_misc.hostile, Some(true));
        assert!(!s_misc.stamped);
        assert_eq!(s_misc.talk, Some(None));
        assert_eq!(s_misc.deaths, vec![(true, "DieOnly".into())]);
        assert_eq!(s_misc.butterflies, Some(7));
        assert_eq!(
            NpcState::of(&[op(BUTTERFLIES, Value::U8(9))], &names).butterflies,
            Some(9)
        );

        // Every individual field of `NpcState` makes `restates()` true on its own.
        let cases: [NpcState; 17] = [
            NpcState {
                level: 1,
                ..NpcState::default()
            },
            NpcState {
                word: 1,
                ..NpcState::default()
            },
            NpcState {
                trades: MERCHANT,
                ..NpcState::default()
            },
            NpcState {
                stamped: true,
                ..NpcState::default()
            },
            NpcState {
                home: Some((1, 2, 0)),
                ..NpcState::default()
            },
            NpcState {
                deaths: vec![(true, "D".into())],
                ..NpcState::default()
            },
            NpcState {
                hostile: Some(true),
                ..NpcState::default()
            },
            NpcState {
                heading: Some(0.0),
                ..NpcState::default()
            },
            NpcState {
                group: Some(SCRIPT_GROUP | 1),
                ..NpcState::default()
            },
            NpcState {
                stocked: true,
                ..NpcState::default()
            },
            NpcState {
                talk: Some(None),
                ..NpcState::default()
            },
            NpcState {
                hire: Some(Hire::Escorts),
                ..NpcState::default()
            },
            NpcState {
                rises: Some(false),
                ..NpcState::default()
            },
            NpcState {
                vision: true,
                ..NpcState::default()
            },
            NpcState {
                releases: true,
                ..NpcState::default()
            },
            NpcState {
                butterflies: Some(1),
                ..NpcState::default()
            },
            NpcState {
                spell: Some(Given::Unmarked),
                ..NpcState::default()
            },
        ];
        for case in &cases {
            assert!(case.restates(), "expected restates() true for {case:?}");
        }
    }

    #[test]
    fn group_goto_decodes_and_computes_walk_teleport_and_close_turn() {
        // Missing or non-positive group returns `None`.
        assert_eq!(GroupGoto::of(&[]), None);
        assert_eq!(GroupGoto::of(&[op(GROUP, Value::I32(0))]), None);
        assert_eq!(GroupGoto::of(&[op(GROUP, Value::I32(-5))]), None);

        // Literal `0x04` cell, `DefPos`/`CPOS:` name, raw `0x20` world point, `0x7B`, `0x8A`,
        // last destination wins and unknown tags (`0x37`, `0x66`) are ignored.
        assert_eq!(
            GroupGoto::of(&[
                op(GROUP, Value::I32(1002)),
                op(0x04, Value::I32x3([1655, 2410, 2])),
                op(0x37, Value::Str(String::new())),
                op(0x66, Value::Marker),
            ]),
            Some(GroupGoto {
                group: SCRIPT_GROUP | 1002,
                target: Some(GroupGotoTarget::Cell(1655, 2410)),
                teleport: false,
                fx: false,
            })
        );
        assert_eq!(
            GroupGoto::of(&[
                op(GROUP, Value::I32(3101)),
                op(0x04, Value::Name("pos_kuh403".into())),
                op(GROUP_GOTO_TELEPORT, Value::Marker),
                op(GROUP_GOTO_FX, Value::Marker),
            ]),
            Some(GroupGoto {
                group: SCRIPT_GROUP | 3101,
                target: Some(GroupGotoTarget::Named("pos_kuh403".into())),
                teleport: true,
                fx: true,
            })
        );
        assert_eq!(
            GroupGoto::of(&[
                op(GROUP, Value::I32(15031)),
                op(0x04, Value::Str("CPOS:HERO".into())),
            ]),
            Some(GroupGoto {
                group: SCRIPT_GROUP | 15031,
                target: Some(GroupGotoTarget::Named("CPOS:HERO".into())),
                teleport: false,
                fx: false,
            })
        );
        assert_eq!(
            GroupGoto::of(&[
                op(GROUP, Value::I32(10)),
                op(0x04, Value::I32x3([1, 2, 0])),
                op(0x20, Value::I32x3([1000, 2000, 1])),
            ]),
            Some(GroupGoto {
                group: SCRIPT_GROUP | 10,
                target: Some(GroupGotoTarget::World(1000, 2000, 1)),
                teleport: false,
                fx: false,
            })
        );

        // Walk-mode target spread: member 0 exact truncated; ring radii 20 (1..=4), 40 (5..=12),
        // 60 (>= 13); isometric rotation at 0° (`cos=1, sin=0 -> (+r, +r)`) and 90° (`(-r, +r)`).
        assert_eq!(
            group_goto_walk_point([1000.9, 2000.7], 0, 123),
            [1000.0, 2000.0]
        );
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 1, 0),
            [1020.0, 2020.0]
        );
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 4, 0),
            [1020.0, 2020.0]
        );
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 5, 0),
            [1040.0, 2040.0]
        );
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 12, 0),
            [1040.0, 2040.0]
        );
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 13, 0),
            [1060.0, 2060.0]
        );
        // 90° (`rad = 90 * 3.1415 / 180` ≈ π/2): `cos - sin ≈ -1`, `sin + cos ≈ +1`.
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 1, 90),
            [980.0, 2020.0]
        );
        // Modulo 360 wraps cleanly.
        assert_eq!(
            group_goto_walk_point([1000.0, 2000.0], 1, 360),
            [1020.0, 2020.0]
        );

        // Teleport-mode 3-wide grid slots centered at (100, 200).
        let open = |_| true;
        assert_eq!(
            group_goto_teleport_cell((100, 200), 0, open),
            Some((99, 199))
        );
        assert_eq!(
            group_goto_teleport_cell((100, 200), 1, open),
            Some((100, 199))
        );
        assert_eq!(
            group_goto_teleport_cell((100, 200), 2, open),
            Some((101, 199))
        );
        assert_eq!(
            group_goto_teleport_cell((100, 200), 3, open),
            Some((99, 200))
        );
        assert_eq!(
            group_goto_teleport_cell((100, 200), 4, open),
            Some((100, 200))
        );
        // Blocked base slot falls back to first passable cell in 5×5 scan around base.
        assert_eq!(
            group_goto_teleport_cell((100, 200), 4, |c| c == (98, 198)),
            Some((98, 198))
        );
        assert_eq!(
            group_goto_teleport_cell((100, 200), 4, |c| c == (102, 202)),
            Some((102, 202))
        );
        // Outside 5×5 scan returns `None`.
        assert_eq!(
            group_goto_teleport_cell((100, 200), 4, |c| c == (103, 200)),
            None
        );
        // Exact scan order: `dx` outer, `dy` inner from `(base - 2, base - 2)`.
        let mut visited = Vec::new();
        assert_eq!(
            group_goto_teleport_cell((100, 200), 4, |c| {
                visited.push(c);
                false
            }),
            None
        );
        assert_eq!(visited.len(), 26);
        assert_eq!(visited[0], (100, 200));
        assert_eq!(visited[1], (98, 198));
        assert_eq!(visited[2], (98, 199));
        assert_eq!(visited[6], (99, 198));
        assert_eq!(visited[25], (102, 202));

        // Close-turn thresholds: < 30 for creatures, < 60 for horses, strict inequality.
        assert!(group_goto_close_turn(29.9, -29.9, false));
        assert!(!group_goto_close_turn(30.0, 0.0, false));
        assert!(!group_goto_close_turn(0.0, -30.0, false));
        assert!(group_goto_close_turn(-59.9, 59.9, true));
        assert!(!group_goto_close_turn(60.0, 0.0, true));
        assert!(!group_goto_close_turn(0.0, 60.0, true));
    }
}
