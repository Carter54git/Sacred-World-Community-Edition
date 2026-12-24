//! The records that change the creatures and objects, read (docs/re/netscript.md): a
//! `SetNPCState`'s and a `SetGroupState`'s changes ([`State`], [`set_states`], [`GroupState`]), the
//! dialogues' icons and the regions' talks ([`set_icons`], [`region_talks`]), where an `NPC_Goto`
//! or a `Teleport` sends a creature ([`Whither`], [`mover`], [`goto_targets`]), a `PlayAnim`
//! ([`played`]), a `SetCV`'s value ([`set_value`]), the triggers' cells and states
//! ([`trigger_cells`], [`take_triggers`], [`trigger_states`]) and the records' positions
//! ([`position`]).

use super::*;

/// Side assigned by `SetNPCState` tag `0x85` before any `0x08`/`0x0E` hostility tag (`0x46176A`,
/// `0x48343C`; docs/re/netscript.md, "`SetNPCState`").
pub(super) const RAISED_SIDE: u8 = 2;

/// What a `SetNPCState` record changes in the creature its `01` names, of what the game keeps of a
/// creature (`0x48BB40`, which reads the record's tags, and `0x461540`, which applies them;
/// docs/re/netscript.md, "`SetNPCState`").
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct State {
    /// Its level tag ([`LEVEL`]), the last; 0 for none.
    pub(super) level: u32,
    /// The flags word that its operand-less tags make (`ways::state_word`), 0 for none.
    pub(super) word: u32,
    /// The last of `0x08` (hostile) and `0x0E` (peaceful).
    pub(super) hostile: Option<bool>,
    /// The trades that its tags `0x23`, `0x24`, `0x25` and `0x64` give it ([`TRADES`]), and
    /// whether `0x64` stamps its trader's dialogue.
    pub(super) trades: u32,
    pub(super) stamped: bool,
    /// Its home (`0x4D`, `+0x2B9`): the cell `(x, y)` whose centre it goes home to and its floor
    /// byte.
    pub(super) home: Option<(u32, u32, u8)>,
    /// The dialogue it gives the creature, by its name, or none where it takes its dialogue away:
    /// the last of a dialogue's name (`0x09`) found in the dialogues' table at an index above 0,
    /// or not, and of a dialogue's number (`0x0A`), which always takes it away (`0x476A05`; #1028).
    pub(super) talk: Option<Option<String>>,
    /// Its death's and sight functions, in their order: each `0x05`'s (`true`), which replaces
    /// those the creature has, and `0x60`'s, which adds a sight function (`0x461FBC`, `0x46204B`;
    /// #656, #1025).
    pub(super) deaths: Vec<(bool, String)>,
    /// Its heading in degrees (`0x03`), turned as `CreateNPC` turns it (`0x44DDC0`); its group
    /// (`0x11`, `+0x249`, `0x4A9EF0`; [`script_group`]); and whether it joins a trader's stock
    /// of horses (`0x63`, the list at `+0x79E8`), which takes its dialogue away (#658).
    pub(super) heading: Option<f32>,
    pub(super) group: Option<u32>,
    pub(super) stocked: bool,
    /// The trader whose stock it joins, by its script name (#2300).
    pub(super) stock: Option<String>,
    /// Whether it hires its creature as the hero's follower, or lets it go ([`hire_of`]; #657).
    pub(super) hire: Option<crate::followers::Hire>,
    /// Whether its `0x6B` sets `+0x2B7` bit `0x08`, above 0, or clears it, for 0 ([`RISES`]), which
    /// keeps a dead follower of the hero to rise ([`RisesAgain`], #2459).
    pub(super) rises: Option<bool>,
    /// Whether its `0xA1` marks the creature a vision ([`VISION`]; `0x461540` sets the bit and
    /// nothing of the record clears it).
    pub(super) vision: bool,
    /// Whether its `0x80` lets the creature's body go ([`RELEASES`]): the flags word's `0x2000`
    /// cleared, its talk taken away, and a dead one's stamp put back so that its body vanishes a
    /// second later (`bodies::Released`).
    pub(super) releases: bool,
    /// The seconds of the white butterflies that its `0x7F` shows over the creature's head
    /// ([`BUTTERFLIES`]), the last of them above 0; none for none.
    pub(super) butterflies: Option<u32>,
    /// The spell given by its last `0x67` operand (`0x461F23`–`0x461F83`, [`stated_spell`]).
    pub(super) spell: Option<Given>,
}

impl State {
    /// The state of a `SetNPCState` of operands `ops`, its dialogues' names looked up in the
    /// dialogues' table `dialogues` as it stands when the record runs (docs/decisions/netscript.md,
    /// "Tag 0x0A always clears creature dialogues").
    pub(super) fn of(ops: &[opensacred_data::netscript::Operand], dialogues: &[String]) -> Self {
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
                    state.stocked = true;
                    state.stock = trader_of(name);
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

    /// Whether it gives a creature made before what the game follows on one (`0x461540`): its
    /// level (`0x1F`), flags word, trades (`0x23`–`0x25`, `0x64`), home (`0x4D`), hostility,
    /// death's functions, heading, group, a trader's stock, a dialogue, a hire, its rise, a
    /// vision's mark, body release (`0x80`), butterflies (`0x7F`) or spell (`0x67`).
    pub(super) fn restates(&self) -> bool {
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

    /// The dialogue it leaves a creature that had `talk`: its own, or none for a horse it stocks.
    pub(super) fn talk_of(&self, talk: Option<String>) -> Option<String> {
        let talk = self.talk.clone().unwrap_or(talk);
        talk.filter(|_| !self.stocked)
    }

    /// The flags word it gives a creature of the word `old` that trades by `trades`, the word
    /// its side is weighed by, and whether it takes the trades away: the mode `0x800` of a
    /// trader takes its trades rather than standing in its word (`0x461540`).
    pub(super) fn flags_of(&self, old: u32, trades: u32) -> (u32, u32, bool) {
        let mut stated = self.word;
        let untrades = stated & 0x800 != 0 && trades != 0;
        if untrades {
            stated &= !0x800;
        }
        (ways::stated_word(old, stated), stated, untrades)
    }

    /// Gives the placement of a creature made before its flags word and its side by its
    /// hostility, as [`Self::apply`] gives them to one made with it (#2426).
    pub(super) fn restate_flags(&self, placement: &mut Placement) {
        let (creature, _, word) = &mut placement.creature;
        let (flags, stated, untrades) = self.flags_of(*word, placement.trades);
        *word = flags;
        if untrades {
            placement.trades = 0;
        }
        // `0x85` sets side 2 before `0x08`/`0x0E` (`0x46176A`; docs/re/netscript.md,
        // "`SetNPCState`"), so a same-record `0x0E` can turn it peaceful again.
        if stated & crate::followers::RAISED != 0 {
            placement.side = RAISED_SIDE;
        }
        if let Some(hostile) = self.hostile {
            placement.side = minds::stated_side(placement.side, *creature, stated, hostile);
        }
    }

    /// Gives `placement` its home, heading, dialogue, rise, death's functions, sight function's
    /// bit, level, butterflies (`0x7F`), release (`0x80`), trades (`0x23`–`0x25`, `0x64`), stock,
    /// group, vision mark and hire in the order of `0x461540` ([`Self::restates`]).
    pub(super) fn restate_placement(&self, placement: &mut Placement) {
        if let Some((x, y, floor)) = self.home {
            placement.home = Some((x, y));
            placement.home_layer = floor;
        }
        if let Some(heading) = self.heading {
            placement.heading = heading;
        }
        placement.talk = self.talk_of(placement.talk.take());
        if let Some(talk) = &self.talk {
            placement.dialogue = talk.is_some() && !self.stocked;
        }
        if let Some(rises) = self.rises {
            placement.rises = rises;
        }
        self.restate(&mut placement.on_death);
        // A sight function sets its bit with its entry (`0x4620EA`, #2475).
        if self.sights() {
            placement.creature.2 |= minds::SIGHT;
        }
        if self.level > 0 {
            placement.tag = self.level;
            if self.level == fight::BOSS_TAG {
                placement.rank = fight::Rank::Boss;
            }
        }
        if let Some(seconds) = self.butterflies {
            placement.butterflies = Some(seconds);
        }
        // `0x80` clears `LIES_ON` and takes the dialogue away (`0x462180`–`0x4622B6`).
        if self.releases {
            placement.creature.2 &= !opensacred_rules::undead::LIES_ON;
            placement.dialogue = false;
            placement.talk = None;
            placement.butterflies = None;
        }
        placement.trades |= self.trades;
        placement.dialogue |= self.stamped;
        if self.stocked {
            placement.dialogue = false;
        }
        if self.stock.is_some() {
            placement.stock.clone_from(&self.stock);
        }
        if self.group.is_some() {
            placement.group = self.group;
        }
        placement.vision |= self.vision;
        if self.hire.is_some() {
            placement.hire = self.hire;
        }
        match self.spell {
            Some(Given::Unmarked) => {
                placement.unmarked = true;
                placement.spell = 0;
            }
            Some(Given::Spell(spell)) => {
                placement.spell = spell;
            }
            None => {}
        }
    }

    /// Whether it gives its creature a sight function (`0x60`), which sets the flags word's
    /// [`minds::SIGHT`] (`0x4620EA`, #2475).
    pub(super) fn sights(&self) -> bool {
        self.deaths.iter().any(|(replaces, _)| !replaces)
    }

    /// Gives `functions` its death's functions ([`Self::deaths`]): `0x05` replacements run before
    /// `0x60` sight additions (`0x461FBC`, `0x46204B`; docs/re/netscript.md, "`SetNPCState`"), so
    /// a `0x05` after a `0x60` in the same record does not wipe the sight function.
    pub(super) fn restate(&self, functions: &mut DeathFunctions) {
        for (_, name) in self.deaths.iter().filter(|(replaces, _)| *replaces) {
            functions.set(name);
        }
        for (_, name) in self.deaths.iter().filter(|(replaces, _)| !*replaces) {
            functions.see(name);
        }
    }

    /// Applies it to `placement`, in the order of `0x461540`: flags word and hostility
    /// ([`Self::restate_flags`]), then home, dialogue, level, butterflies/release, trades, stock,
    /// group, vision and hire ([`Self::restate_placement`]).
    pub(super) fn apply(&self, placement: &mut Placement) {
        self.restate_flags(placement);
        self.restate_placement(placement);
    }
}

/// The bits of `+0x200` of the trade that the tag `tag` gives ([`TRADES`]), 0 for none.
pub(super) fn trade(tag: u8) -> u32 {
    TRADES
        .iter()
        .find(|(traded, _)| *traded == tag)
        .map_or(0, |&(_, bit)| bit)
}

/// The rise-again flag of the last `0x6B` operand in `ops` (`0x48BB40`, `0x461540`;
/// docs/re/netscript.md, "`SetNPCState`"): `Some(true)` above 0, `Some(false)` for 0, and `None`
/// when absent or negative (`-1` sentinel).
pub(super) fn rises_of(ops: &[opensacred_data::netscript::Operand]) -> Option<bool> {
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

/// The heading in degrees of a `Teleport`'s `0x03` operand (`0x491D40`, `0x44DDC0`;
/// docs/re/netscript.md, "Base triggers"), where present and non-negative.
pub(super) fn teleport_heading(ops: &[opensacred_data::netscript::Operand]) -> Option<u16> {
    ops.iter().rev().find_map(|o| match (o.tag, &o.value) {
        (0x03, Value::U16(degrees)) => Some(*degrees),
        (0x03, Value::I32(degrees)) => u16::try_from(*degrees).ok(),
        (0x03, Value::U8(degrees)) => Some(u16::from(*degrees)),
        _ => None,
    })
}

/// The kind-13 `Partikel` payload `(at, [x, y, colour, variant, floor])` for a deferred
/// `CreateObj`'s `0x79` sparks (`0x486FA1`, `0x4878CA`; docs/re/netscript.md, "The other kinds,
/// the waits and the cinema"), requiring `0x54 >= 0`, `0x79` with `variant > 0`, and a valid
/// `0x04` spot.
pub(super) fn made_partikel(record: &Record, named: &Places) -> Option<(String, Vec<i32>)> {
    if record.kind != CREATE_OBJ {
        return None;
    }
    let Body::Operands(ops) = &record.body else {
        return None;
    };
    let has_random = ops
        .iter()
        .find_map(|o| match (o.tag, &o.value) {
            (0x54, Value::I32(n)) => Some(*n >= 0),
            (0x54, Value::U16(_) | Value::U8(_)) => Some(true),
            _ => None,
        })
        .unwrap_or(false);
    if !has_random {
        return None;
    }
    let (colour, variant) = ops.iter().find_map(|o| match (o.tag, &o.value) {
        (0x79, Value::I32x2([c, v])) => Some((*c, *v)),
        (0x79, Value::I32x3([c, v, _])) => Some((*c, *v)),
        (0x79, Value::I32x4([c, v, _, _])) => Some((*c, *v)),
        _ => None,
    })?;
    let variant = u8::try_from(variant).ok().filter(|&v| v > 0)?;
    match whither(ops, 0x04, named)? {
        Whither::Cell((x, y, layer)) => {
            Some((String::new(), vec![x, y, colour, i32::from(variant), layer]))
        }
        Whither::Creature(None) => {
            Some((HERO.to_owned(), vec![-1, -1, colour, i32::from(variant)]))
        }
        Whither::Creature(Some(creature)) => {
            Some((creature, vec![-1, -1, colour, i32::from(variant)]))
        }
    }
}

/// Whether the operands `ops` carry a [`BY_RULES`] of 0 or more, the last of them counting.
pub(super) fn by_rules(ops: &[opensacred_data::netscript::Operand]) -> bool {
    ops.iter()
        .rfind(|op| op.tag == BY_RULES)
        .is_some_and(|op| matches!(op.value, Value::I32(v) if v >= 0))
}

/// The pair of the area `area`'s `RegionChange` list that a play's `CreateNPC` of the operands
/// `ops` took as it ran, as `scripts` marks it ([`AREA_TURN`]; #1063), none where it took none.
pub(super) fn area_turn(
    ops: &[opensacred_data::netscript::Operand],
    area: u8,
) -> Option<quests::Turn> {
    let from = ops.iter().find_map(|op| match (op.tag, &op.value) {
        (0x02, Value::I32(creature)) => u32::try_from(*creature).ok(),
        _ => None,
    })?;
    ops.iter().find_map(|op| match (op.tag, &op.value) {
        (AREA_TURN, Value::I32x3([turned, to, flags])) if *turned == i32::from(area) => {
            Some(quests::Turn {
                from,
                to: u32::try_from(*to).ok()?,
                flags: u16::try_from(*flags).ok()?,
            })
        }
        _ => None,
    })
}

/// What the tags of a `CreateNPC` or a `SetNPCState` of operands `ops` do about the hero's
/// followers (#657, [`HIRES`]): the bit `0x100` hires, keeping it fighting with `0x200` (`0x4B`)
/// and else of the flag 4 (`0x37`, `0x71`; `0x462A99`); without it, `0x400` lets it go
/// (`0x462BB9`).
pub(super) fn hire_of(
    ops: &[opensacred_data::netscript::Operand],
) -> Option<crate::followers::Hire> {
    use crate::followers::Hire;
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

/// The dialogues' table built from preloaded `Index::dialogues` `(name, icon)` pairs (`0x46F9B0`;
/// docs/re/netscript.md, "The tree's load and its tables"): doubles the first entry with an empty
/// name at index 0 so the n-th entry stands at index n.
pub(super) fn dialogues_from_index(entries: &[(String, i32)]) -> (Vec<String>, Vec<i32>) {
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

/// The dialogues' table of `records` by name, as the tree's load fills it before any record
/// runs (`0x46F9B0`; docs/re/netscript.md, "The tree's load and its tables"): their entries of
/// type 40 in their order, the first twice with the first copy's name cleared, so that the n-th
/// entry is the index n and no name finds the index 0; and each entry's icon, its body's second
/// value (`+0x48`, #1039).
pub(super) fn dialogue_table(records: &[&Record]) -> (Vec<String>, Vec<i32>) {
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

/// Gives the first entry of `dialogues` of each name of `changes`, case aside, its icon in
/// `icons`, in order (`0x4A1A50`); a name the table does not hold changes none.
pub(super) fn reicon(dialogues: &[String], icons: &mut [i32], changes: Vec<(String, i32)>) {
    for (name, icon) in changes {
        match dialogues.iter().position(|d| d.eq_ignore_ascii_case(&name)) {
            Some(index) => {
                if let Some(entry) = icons.get_mut(index) {
                    *entry = icon;
                }
            }
            None => bevy::log::debug!("npcs: SetIcon of a dialogue {name} not in the table"),
        }
    }
}

/// Each `SetIcon` of `records` (86, `0x4A1A50`; #1039), in order: its dialogue's name (`0x01`)
/// and its icon (`0x0B`). One without a name changes the running dialogue's, which `scripts`
/// names for it.
pub(super) fn set_icons<'a>(records: impl IntoIterator<Item = &'a Record>) -> Vec<(String, i32)> {
    let mut icons = Vec::new();
    for record in records {
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        if record.kind != SET_ICON {
            continue;
        }
        let name = ops.iter().find_map(|o| match (o.tag, &o.value) {
            (0x01, Value::Str(name)) => Some(name.clone()),
            _ => None,
        });
        let icon = ops.iter().find_map(|o| match (o.tag, &o.value) {
            (0x0B, Value::I32(icon)) => Some(*icon),
            _ => None,
        });
        if let (Some(name), Some(icon)) = (name, icon) {
            icons.push((name, icon));
        }
    }
    icons
}

/// The dialogue of each creature type that `records`' `SetRgnDialog`s give (106, `0x465280`;
/// docs/decisions/netscript.md, "SetRgnDialog read at load for global type dialogues alone"): its
/// `0x02`'s type and its `0x09`'s name, a later one of the type replacing an earlier.
pub(super) fn region_talks(records: &[&Record]) -> HashMap<u32, String> {
    let mut talks = HashMap::new();
    for record in records.iter().filter(|r| r.kind == SET_RGN_DIALOG) {
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        let creature = ops.iter().find_map(|o| match (o.tag, &o.value) {
            (0x02, Value::I32(t)) => u32::try_from(*t).ok(),
            _ => None,
        });
        let name = ops.iter().find_map(|o| match (o.tag, &o.value) {
            (DIALOGUE, Value::Str(name)) => Some(name.clone()),
            _ => None,
        });
        if let (Some(creature), Some(name)) = (creature, name) {
            talks.insert(creature, name);
        }
    }
    talks
}

/// A `SetGroupState`'s change of its group's creatures (73, `0x49E760`; #1021,
/// docs/re/netscript.md, "`SetGroupState`"; docs/decisions/netscript.md, "Group states without
/// carried bits"): its group, whether it removes its living members
/// (`0x51`), and else the flags word of its operand-less tags ([`ways::state_word`]), its
/// hostility, whether it gives a dialogue (an index above 0 by its `0x09`'s name; none, or a
/// `0x0A`, takes the members' away), its death's and sight functions, its level, the key of a
/// member of no name of its own and the rising again of its `0x6B` (#3148).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct GroupState {
    pub(super) group: Option<u32>,
    pub(super) removes: bool,
    pub(super) word: u32,
    pub(super) hostile: Option<bool>,
    pub(super) dialogue: bool,
    /// The dialogue it gives, by its name (#1028).
    pub(super) talk: Option<String>,
    pub(super) death: Option<String>,
    pub(super) sight: Option<String>,
    pub(super) level: u32,
    /// Its `0x01`'s number above 0: the key (`+0x3C`) of a member that bears no name of its own,
    /// its `sdk_REFKEY` its type's (`0x49F0F7`–`0x49F10E`): the name its label and its talk's
    /// window show ([`Called`]).
    pub(super) key: Option<u32>,
    /// Its `0x6B`: the `+0x2B7` bit 8 given ([`RisesAgain`]) by a number other than 0, taken by
    /// 0, left by none.
    pub(super) rises: Option<bool>,
}

impl GroupState {
    /// The change of a `SetGroupState` of operands `ops`, its dialogue looked up in the
    /// dialogues' table `dialogues` (docs/decisions/netscript.md, "Tag 0x0A always clears creature
    /// dialogues").
    pub(super) fn of(ops: &[opensacred_data::netscript::Operand], dialogues: &[String]) -> Self {
        let markers = ops
            .iter()
            .filter(|o| matches!(o.value, Value::Marker))
            .map(|o| o.tag);
        let mut state = Self {
            group: script_group(ops),
            word: ways::state_word(markers),
            level: level_tag(ops),
            key: ops
                .iter()
                .find_map(|o| match (o.tag, &o.value) {
                    (0x01, Value::Str(s)) => {
                        let text = if s
                            .get(..4)
                            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("res:"))
                        {
                            &s[4..]
                        } else {
                            s
                        };
                        text.parse().ok()
                    }
                    (0x01, Value::I32(v)) => u32::try_from(*v).ok(),
                    (0x01, Value::U16(v)) => Some(u32::from(*v)),
                    (0x01, Value::U8(v)) => Some(u32::from(*v)),
                    _ => None,
                })
                .filter(|&key| key > 0),
            rises: rises_of(ops),
            ..Self::default()
        };
        for op in ops {
            match (op.tag, &op.value) {
                (REMOVES, Value::Marker) => state.removes = true,
                (0x08, Value::Marker) => state.hostile = Some(true),
                (0x0E, Value::Marker) => state.hostile = Some(false),
                (ON_DEATH, Value::Str(name)) => state.death = Some(name.clone()),
                (ON_SIGHT, Value::Str(name)) => state.sight = Some(name.clone()),
                (DIALOGUE, Value::Str(name)) => {
                    state.talk = dialogues
                        .iter()
                        .position(|entry| entry.eq_ignore_ascii_case(name))
                        .filter(|&index| index > 0)
                        .and_then(|index| dialogues.get(index))
                        .cloned();
                    state.dialogue = state.talk.is_some();
                }
                (DIALOGUE_NUMBER, _) => {
                    state.dialogue = false;
                    state.talk = None;
                }
                _ => {}
            }
        }
        state
    }

    /// Gives a member's placement the change, in the order of `0x49E760`: the flags word, the
    /// side, the sight function, the dialogue, the level, the death's function.
    pub(super) fn apply(&self, placement: &mut Placement) {
        let (creature, _, word) = &mut placement.creature;
        *word = ways::grouped_word(*word, self.word);
        if let Some(hostile) = self.hostile {
            placement.side = minds::grouped_side(placement.side, *creature, self.word, hostile);
        }
        if let Some(sight) = &self.sight {
            placement.on_death.see(sight);
        }
        placement.dialogue = self.dialogue;
        placement.talk.clone_from(&self.talk);
        if self.level > 0 {
            placement.tag = self.level;
            if self.level == fight::BOSS_TAG {
                placement.rank = fight::Rank::Boss;
            }
        }
        if let Some(death) = &self.death {
            placement.on_death.set(death);
        }
        // Type 7 has `items.pak +0x20 == 6 != 7` (`0x49F0F7`–`0x49F10E`).
        if let Some(key) = self.key
            && *creature != 7
            && placement.name.is_none()
            && placement.called.is_none()
        {
            placement.called = Some(key);
        }
        if let Some(rises) = self.rises {
            placement.rises = rises;
        }
    }

    /// Gives a member in the world the change: its mind's flags word, side and dialogue, how it
    /// stands in the hero's way, and its functions; its level [`state_level`] gives it (#2894).
    pub(super) fn apply_to(
        &self,
        mind: &mut ai::Mind,
        way: Option<&mut crowd::InTheWay>,
        functions: &mut DeathFunctions,
    ) {
        mind.flags = ways::grouped_word(mind.flags, self.word);
        if let Some(hostile) = self.hostile {
            mind.side = minds::grouped_side(mind.side, mind.creature, self.word, hostile);
        }
        mind.dialogue = self.dialogue;
        if let Some(way) = way {
            way.stands.hostile = ways::stops_the_hero(mind.flags);
        }
        if let Some(sight) = &self.sight {
            functions.see(sight);
        }
        if let Some(death) = &self.death {
            functions.set(death);
        }
    }
}

/// Resolves `CPOS:HERO` and `CPOS:<name>` across all record kinds and position tags (`0x04`,
/// `0x0C`, `0x0D`, `0x3C`; the field reader at `0x474222`, `0x474295`; #1046) onto that hero's,
/// creature's, or object's cell and floor as the records run, as `at` finds them by lower-case
/// name (`None` the hero's, which `at` moves on the ground to a free point about the hero where
/// another creature stands in its cell, `0x45FF80`, `paths::about_hero`, #2858); unresolved names
/// keep their text.
pub(super) fn locate(records: &mut [Record], at: impl Fn(Option<&str>) -> Option<(i32, i32, i32)>) {
    for record in records.iter_mut() {
        let Body::Operands(ops) = &mut record.body else {
            continue;
        };
        for op in ops
            .iter_mut()
            .filter(|op| matches!(op.tag, 0x04 | 0x0C | 0x0D | 0x3C))
        {
            let (Value::Name(name) | Value::Str(name)) = &op.value else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            let Some(target) = lower.strip_prefix(CREATURE_POSITION) else {
                continue;
            };
            let found = at((target != "hero").then_some(target));
            if let Some((x, y, floor)) = found {
                op.value = Value::I32x3([x, y, floor]);
            }
        }
    }
}

/// Where the play's `NPC_Goto` or `Teleport` sends a creature (#1035): a global cell and its floor,
/// or the place of a creature, `None` the hero's (`CPOS:<name>`).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Whither {
    Cell((i32, i32, i32)),
    Creature(Option<String>),
}

/// A creature that a record of the play acts on, by its name, and the act ([`Act`]): an
/// `NPC_Goto`'s walk, a `Teleport`'s put or another's ([`Npcs::moves`]), at once or in its turn of
/// its queue under the anim mode (`queued`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Moved {
    pub(super) name: String,
    pub(super) act: Act,
    pub(super) queued: bool,
}

/// What a record of the play does to a creature (#1220, #1277).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Act {
    /// `NPC_Goto` (a walk) or `Teleport`, to `whither`; a walk of the tag `0x66` at a walk
    /// (`strolls`, [`Queued::Walk`]), and a `Teleport`'s optional `0x03` heading in degrees
    /// (`0x491D40`).
    Go {
        whither: Whither,
        walks: bool,
        strolls: bool,
        heading: Option<u16>,
    },
    /// `PlayAnim`: the slot of its clip, and how many times it plays outside the anim mode.
    Clip { slot: u16, loops: u32 },
    /// `PlayAnim` of the slot 255 under the anim mode: the creature takes up the creature of the
    /// name `other` into its right hand at its turn, or puts it down (`0x59E151`, #3959).
    Carry { other: String },
    /// A `CallFunktion` naming the creature, which the scripts deferred under the anim mode: its
    /// function runs at its turn (#1278).
    Call(String),
    /// `Wait` under the anim mode: the other creature, `None` the hero, and its condition
    /// (#1279).
    Wait(Option<String>, Until),
    /// `PlaySound` under the anim mode, of the sound of the name (`0x4A9730`, the kind 14;
    /// #1826).
    Sound(String),
    /// `Partikel` under the anim mode whose second name is the creature's: the creature of its
    /// first name, at which its effect is made at the turn, and its numbers (`0x4A8BB0`, the kind
    /// 13; #1890).
    Partikel { at: String, numbers: Vec<i32> },
    /// `CreateObj` whose second `0x01` names the creature, under the anim mode: the record, made
    /// at the creature's turn (`0x486CB2`, the kind 11; #1826).
    Make(Box<Record>),
    /// `ActObj`: the creature opens or closes the door of the object of the name, at once or at
    /// its turn (`0x4A4310`, the kind 6; #1827).
    Obj { object: String, open: bool },
    /// `Morph` under the anim mode: the creature's new type, at its turn (`0x464170`, the kind 10;
    /// #1829).
    Morph(u32),
    /// `Attack` of `ECS_TELEPORT`: the creature's teleport to the place, at once or at its turn
    /// (`0x4A2B40`, the event `0x105`; #1831).
    Phase(Whither),
    /// `Attack` of a spell's art: the creature's cast of the spell at its target, at once or at its
    /// turn (the event `0x105`; #1871).
    Cast { spell: u16, at: CastAt },
    /// Another record that waits its turn under the anim mode, of the kind ([`QUEUED_OTHERS`]):
    /// its turn taken and no more, an `Attack` that neither teleports nor casts, which under the
    /// mode fights not (#1830).
    Other(u16),
    /// `SetCinemaMode`'s stop of the hero where its queue is empty (`0x47740E`, `0x54E6D0(1, 0)`;
    /// #1280).
    Halt,
}

/// The creature that a play's `NPC_Goto` or `Teleport` of the operands `ops` moves, and whether
/// it walks there, under the anim mode or not (`queued`): `NPC_Goto` the creature of its last
/// `0x01` (`0x49E210` keeps each over the one before; the Daemon's start names `HERO` and then
/// Anducar, #1280) and none without one, `Teleport` the creature of its first and the hero for
/// none (`0x491D40`); the hero's teleport outside the mode left to `scripts`, which puts it at
/// once (#1035).
pub(super) fn mover(
    kind: u16,
    ops: &[opensacred_data::netscript::Operand],
    queued: bool,
) -> Option<String> {
    match kind {
        NPC_GOTO => ops.iter().rev().find_map(|o| match (o.tag, &o.value) {
            (0x01, Value::Str(name)) => Some(name.to_ascii_lowercase()),
            _ => None,
        }),
        TELEPORT => Some(name_of(ops).unwrap_or_else(|| HERO.to_owned()))
            .filter(|name| queued || name != HERO),
        _ => None,
    }
}

/// The hero's name in the records (`HERO`, case aside), lower case.
pub(super) const HERO: &str = "hero";

/// The slot of a `PlayAnim` that carries the creature of its second name ([`Act::Carry`]).
pub(super) const CARRY_SLOT: u16 = 255;

/// A `PlayAnim` of the operands `ops` (`0x4A2550`): the creature of its first `0x01` (including
/// `HERO`), the slot of its first `0x0B` and the count of its second, 1 by default; none for no
/// creature or slot above 0, or for the name `schmiede`, which opens the smith's window instead.
/// Of another kind, what its record does to the creature it names, as told at each below: a
/// deferred `CallFunktion`, a `PlaySound`, a `Partikel`, a `Morph`, an `ActObj` or a `Wait`;
/// else, under the anim mode (`queued`), another record that waits its turn there and names a
/// creature ([`QUEUED_OTHERS`]).
pub(super) fn played(
    kind: u16,
    ops: &[opensacred_data::netscript::Operand],
    queued: bool,
    now: f64,
) -> Option<Moved> {
    let names: Vec<String> = ops
        .iter()
        .filter_map(|o| match (o.tag, &o.value) {
            (0x01, Value::Str(name)) => Some(name.to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    if kind == PLAY_ANIM {
        let numbers: Vec<i32> = ops
            .iter()
            .filter_map(|o| match (o.tag, &o.value) {
                (0x0B, Value::I32(n)) => Some(*n),
                _ => None,
            })
            .collect();
        // `schmiede` blacksmith shortcut omitted (docs/decisions/netscript.md, "PlayAnim schmiede
        // blacksmith shortcut omitted").
        let name = names
            .first()
            .filter(|name| !name.is_empty() && *name != "schmiede")?;
        let slot = u16::try_from(*numbers.first()?).ok().filter(|&s| s > 0)?;
        let loops = numbers
            .get(1)
            .and_then(|&n| u32::try_from(n).ok())
            .unwrap_or(1)
            .max(1);
        // Under the anim mode the slot 255 carries the creature of the second name, or puts it
        // down (`0x59E151`, #3959; docs/decisions/netscript.md, "PlayAnim 255 without a second
        // name does not pick up the hero").
        if queued
            && slot == CARRY_SLOT
            && let Some(other) = names.get(1)
        {
            return Some(Moved {
                name: name.clone(),
                act: Act::Carry {
                    other: other.clone(),
                },
                queued,
            });
        }
        return Some(Moved {
            name: name.clone(),
            act: Act::Clip { slot, loops },
            queued,
        });
    }
    // A deferred `CallFunktion`: the function first, the creature second (`scripts`).
    if kind == crate::scripts::CALL_FUNCTION {
        let (function, name) = (names.first()?, names.get(1)?);
        return Some(Moved {
            name: name.clone(),
            act: Act::Call(function.clone()),
            queued: true,
        });
    }
    // A `PlaySound` whose second name is the hero's or a creature's waits its turn under the
    // mode; outside it, or naming none, it plays at once as the line by name (`scripts`).
    if kind == PLAY_SOUND {
        let (sound, name) = (
            names.first()?,
            names.get(1).filter(|name| !name.is_empty())?,
        );
        return queued.then(|| Moved {
            name: name.clone(),
            act: Act::Sound(sound.clone()),
            queued,
        });
    }
    // A `Partikel` whose second name is not empty waits its turn under the mode in that one's
    // queue, its effect at its first name's creature (`0x4A8BB0`, #1890); at once it is the
    // scripts' (`scripts::Partikel`).
    if kind == PARTIKEL {
        let (first, second) = (
            names.first()?,
            names.get(1).filter(|name| !name.is_empty())?,
        );
        let numbers = ops
            .iter()
            .filter_map(|o| match (o.tag, &o.value) {
                (0x0B, Value::I32(n)) => Some(*n),
                _ => None,
            })
            .collect();
        return queued.then(|| Moved {
            name: second.clone(),
            act: Act::Partikel {
                at: first.clone(),
                numbers,
            },
            queued,
        });
    }
    // A `Morph` waits its turn under the mode alone; at once it is [`morphs`]'.
    if kind == MORPH {
        let name = names
            .first()
            .filter(|name| !name.is_empty() && *name != "hero")?;
        let creature = morphed_type(ops)?;
        if ops.iter().any(|o| o.tag == QUEUED_MORPH) {
            return None;
        }
        return queued.then(|| Moved {
            name: name.clone(),
            act: Act::Morph(creature),
            queued,
        });
    }
    // An `ActObj`: its creature first, the hero's too, its object second, both needed; at once
    // outside the mode, where its creature is in the world (`script_records`).
    if kind == ACT_OBJ {
        let (name, object) = (names.first()?, names.get(1)?);
        if name.is_empty() || object.is_empty() {
            return None;
        }
        let open = ops
            .iter()
            .rev()
            .find_map(|o| {
                if OPENS.contains(&o.tag) {
                    Some(true)
                } else if CLOSES.contains(&o.tag) {
                    Some(false)
                } else {
                    None
                }
            })
            .unwrap_or(true);
        return Some(Moved {
            name: name.clone(),
            act: Act::Obj {
                object: object.clone(),
                open,
            },
            queued,
        });
    }
    // A `Wait`, which outside the mode does nothing; accepts `HERO` as either waiter or target,
    // and a missing second `0x01` is `None` (ends at once for `0x59`–`0x5C`), distinct from
    // `HERO` (`Some("hero")`, `0x4A1F20`).
    if kind == WAIT {
        let name = names.first().filter(|name| !name.is_empty())?;
        let other = names.get(1).filter(|other| !other.is_empty()).cloned();
        let until = ops.iter().find_map(|o| {
            let n = match o.value {
                Value::I32(n) => n,
                _ => 0,
            };
            Until::of(o.tag, n, now)
        })?;
        return queued.then(|| Moved {
            name: name.clone(),
            act: Act::Wait(other, until),
            queued,
        });
    }
    let &(_, rank) = QUEUED_OTHERS.iter().find(|(other, _)| *other == kind)?;
    let name = names.get(rank).filter(|name| *name != "hero")?;
    queued.then(|| Moved {
        name: name.clone(),
        act: Act::Other(kind),
        queued,
    })
}

/// The creature that a `CreateObj` names by its second `0x01`, lower case (`0x486CB2`): under
/// the anim mode its object is made at that creature's turn, where the creature is in the world
/// (#1826); none for another record or for the hero.
pub(super) fn maker(record: &Record) -> Option<String> {
    let Body::Operands(ops) = &record.body else {
        return None;
    };
    if record.kind != CREATE_OBJ {
        return None;
    }
    ops.iter()
        .filter_map(|o| match (o.tag, &o.value) {
            (0x01, Value::Str(name)) => Some(name.to_ascii_lowercase()),
            _ => None,
        })
        .nth(1)
        .filter(|name| !name.is_empty() && name != HERO)
}

/// The indices of the `CreateObj`s of `records` that wait their turns in the queues of the
/// creatures they name ([`maker`]), those between a `SetAnimMode` or a `SetCinemaMode` and a
/// `SetPlayMode` that name a creature in the world (`present`), as [`Npcs::moves`] queues them:
/// the others are made at once.
pub(super) fn deferred_objects(
    records: &[Record],
    present: impl Fn(&str) -> bool,
) -> HashSet<usize> {
    let mut queued = false;
    let mut deferred = HashSet::new();
    for (index, record) in records.iter().enumerate() {
        match record.kind {
            SET_ANIM_MODE | SET_CINEMA_MODE => queued = true,
            SET_PLAY_MODE => queued = false,
            _ => {}
        }
        if queued && maker(record).is_some_and(|name| present(&name)) {
            deferred.insert(index);
        }
    }
    deferred
}

/// Where a record's position of the tag `tag` sends a creature: a cell of its own, a `DefPos`'s
/// name, or a creature's place.
pub(super) fn whither(
    ops: &[opensacred_data::netscript::Operand],
    tag: u8,
    named: &Places,
) -> Option<Whither> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (t, Value::I32x3([x, y, layer])) if t == tag => Some(Whither::Cell((*x, *y, *layer))),
        (t, Value::Name(name) | Value::Str(name)) if t == tag => {
            let lower = name.to_ascii_lowercase();
            match lower.strip_prefix(CREATURE_POSITION) {
                Some("hero") => Some(Whither::Creature(None)),
                Some(creature) => Some(Whither::Creature(Some(creature.to_owned()))),
                None => named
                    .place(name)
                    .map(|place| Whither::Cell((place.cell.0, place.cell.1, place.level))),
            }
        }
        _ => None,
    })
}

/// What the play's `SetGroupState`s and `DelNPC`s do to the creatures in the world
/// ([`Npcs::regroup`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Regrouped {
    /// A group's change ([`GroupState`]).
    Group(GroupState),
    /// The creatures of a name removed (`DelNPC`, 55, `0x497F80`), or burst where its tag
    /// [`REMOVES`] says so ([`deleted`]).
    Removed {
        /// The name, lower case.
        name: String,
        /// Whether those in the world burst (`0x4E8DA0(1, 2)` at `0x49809C`).
        bursts: bool,
    },
}

/// The base attribute that a `SetCV` of the operands `ops` sets, and its value (`0x48DF30`;
/// docs/re/netscript.md, "`SetCV`"): its first `0B` the attribute's index, its second the value
/// held to 0..100; none for an index past 5, which writes nothing, or a record short of its two
/// numbers.
pub(super) fn set_value(ops: &[opensacred_data::netscript::Operand]) -> Option<(usize, u8)> {
    let mut numbers = ops.iter().filter_map(|o| match (o.tag, &o.value) {
        (0x0B, Value::I32(v)) => Some(*v),
        _ => None,
    });
    let attribute = usize::try_from(numbers.next()?)
        .ok()
        .filter(|&attribute| attribute < 6)?;
    let value = u8::try_from(numbers.next()?.clamp(0, 100)).ok()?;
    Some((attribute, value))
}

/// [`Npcs::revalue`] over the placements `placements`, skipping placements created in the same
/// batch (`born`) and any `SetCV` whose name was created earlier in `records` (which
/// [`set_states`] already applied).
pub(super) fn revalued(
    records: &[Record],
    born: &[(usize, usize)],
    placements: &mut [Placement],
) -> Vec<(String, usize, u8)> {
    let created_at: HashSet<usize> = born.iter().map(|&(pos, _)| pos).collect();
    let batch: HashSet<usize> = born.iter().map(|&(_, index)| index).collect();
    let mut made: HashSet<String> = HashSet::new();
    let mut values = Vec::new();
    for (pos, record) in records.iter().enumerate() {
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        let Some(name) = name_of(ops) else {
            continue;
        };
        if record.kind == CREATE_NPC && created_at.contains(&pos) {
            made.insert(name);
            continue;
        }
        if record.kind != SET_CV || made.contains(&name) {
            continue;
        }
        let Some((attribute, value)) = set_value(ops) else {
            continue;
        };
        for (index, placement) in placements.iter_mut().enumerate() {
            if !batch.contains(&index)
                && placement.name.as_ref() == Some(&name)
                && let Some(slot) = placement.base.0.attributes.get_mut(attribute)
            {
                *slot = value;
            }
        }
        values.push((name, attribute, value));
    }
    values
}

/// The health that a creature of the health `current` of its most `most` keeps of its new most
/// `anew`, as a `SetCV` leaves it (`0x549480` with 2; docs/re/netscript.md, "`SetCV`"): its share
/// in whole per cent, `⌊100·h/m⌋`, of the new most, truncated.
pub(super) fn kept_share(current: u32, most: u32, anew: u32) -> u32 {
    if most == 0 {
        return anew;
    }
    let share = u64::from(current.min(most)) * 100 / u64::from(most);
    u32::try_from(u64::from(anew) * share / 100).unwrap_or(anew)
}

/// The death's and sight functions of a `CreateNPC` of the operands `ops`: its `0x05`'s and its
/// `0x60`'s, the latter as `See:` and its name, in their order (`0x483970`, `0x4839CF`; #656,
/// #1025).
pub(super) fn death_functions(ops: &[opensacred_data::netscript::Operand]) -> DeathFunctions {
    let mut functions = DeathFunctions::default();
    for op in ops {
        match (op.tag, &op.value) {
            (ON_DEATH, Value::Str(name)) => functions.add(name),
            (ON_SIGHT, Value::Str(name)) => functions.see(name),
            _ => {}
        }
    }
    functions
}

/// Gives the creatures that `records`' `SetNPCState`s name what those change of them
/// ([`State`]; #541, #578): each placement of a `CreateNPC` before the `SetNPCState` that names
/// it, `made` the placement of each record; the stables' horses their levels, after their
/// `CreateNPC`s' rule. Their dialogues are looked up in `dialogues`, the table that the tree's
/// load filled before any record ran ([`dialogue_table`]), so that one named before its entry
/// of type 40 is found as one named after it (#5478). It returns the items that the records'
/// `EquipNPC`s put on those placements, by their indices, in their order (`0x481D80`, #2752),
/// which [`Makers::equip`] puts on them.
pub(super) fn set_states(
    records: &[&Record],
    made: &HashMap<*const Record, usize>,
    placements: &mut [Placement],
    dialogues: &[String],
) -> Vec<(usize, Vec<u32>)> {
    let mut named: HashMap<String, Vec<usize>> = HashMap::new();
    let mut equips = Vec::new();
    for record in records {
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        match record.kind {
            CREATE_NPC => {
                let index = made.get(&std::ptr::from_ref(*record));
                if let (Some(name), Some(&index)) = (name_of(ops), index) {
                    named.entry(name).or_default().push(index);
                }
            }
            SET_NPC_STATE => {
                let Some(indices) = name_of(ops).and_then(|name| named.get(&name)) else {
                    continue;
                };
                let state = State::of(ops, dialogues);
                for &index in indices {
                    if let Some(placement) = placements.get_mut(index) {
                        state.apply(placement);
                    }
                }
            }
            // A share of its most health, the last `0B` held to 0..100 (`0x48E280`, #1001).
            SET_HP => {
                let Some(indices) = name_of(ops).and_then(|name| named.get(&name)) else {
                    continue;
                };
                let share = ops
                    .iter()
                    .filter_map(|o| match (o.tag, &o.value) {
                        (0x0B, Value::I32(v)) => u32::try_from((*v).clamp(0, 100)).ok(),
                        _ => None,
                    })
                    .next_back();
                for &index in indices {
                    if let Some(placement) = placements.get_mut(index) {
                        placement.health_share = share;
                    }
                }
            }
            // A base attribute set (`0x48DF30`, #3873), of which its values are made.
            SET_CV => {
                let (Some(indices), Some((attribute, value))) = (
                    name_of(ops).and_then(|name| named.get(&name)),
                    set_value(ops),
                ) else {
                    continue;
                };
                for &index in indices {
                    if let Some(slot) = placements
                        .get_mut(index)
                        .and_then(|placement| placement.base.0.attributes.get_mut(attribute))
                    {
                        *slot = value;
                    }
                }
            }
            // Its items, each of its `0x02`s, onto the creature of its name, none onto a
            // merchant ([`Placement::merchant`]).
            EQUIP_NPC => {
                let Some(indices) = name_of(ops).and_then(|name| named.get(&name)) else {
                    continue;
                };
                let items: Vec<u32> = ops
                    .iter()
                    .filter_map(|o| match (o.tag, &o.value) {
                        (0x02, Value::I32(v)) => u32::try_from(*v).ok(),
                        _ => None,
                    })
                    .collect();
                equips.extend(
                    indices
                        .iter()
                        .filter(|&&index| placements.get(index).is_some_and(|p| !p.merchant()))
                        .map(|&index| (index, items.clone())),
                );
            }
            _ => {}
        }
    }
    equips
}

/// Where the records' `NPC_Goto`s send the NPCs they name, by name: the global cell, the layer
/// and whether tag `0x66` (`strolls`) holds of the last that names each (`0x49E210`, which orders
/// the creature to run there by default and walk only with `0x66`), the creature of a record's
/// last name ([`mover`], #3240).
pub(super) fn goto_targets(records: &[&Record]) -> HashMap<String, ((i32, i32, i32), bool)> {
    records
        .iter()
        .filter(|r| r.kind == NPC_GOTO)
        .filter_map(|r| {
            let Body::Operands(ops) = &r.body else {
                return None;
            };
            let target = ops.iter().find_map(|o| match (o.tag, &o.value) {
                (0x04, Value::I32x3([x, y, layer])) => Some((*x, *y, *layer)),
                (WORLD_POSITION, Value::I32x3([x, y, layer])) => {
                    Some(world_to_cell(*x, *y, *layer))
                }
                _ => None,
            })?;
            let strolls = ops.iter().any(|o| o.tag == STROLLS);
            Some((mover(NPC_GOTO, ops, true)?, (target, strolls)))
        })
        .collect()
}

/// Every `(trigger_name_lowercase, (x, y, floor))` cell from `TriggerPatch` records in `records`
/// (`0x496F20`), regardless of whether `CreateTrigger` appears in `records` (`0x46F9B0`).
pub(super) fn all_trigger_patches(records: &[&Record]) -> Vec<(String, Spot)> {
    records
        .iter()
        .filter(|r| r.kind == TRIGGER_PATCH)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => Some(ops),
            _ => None,
        })
        .filter_map(|ops| {
            let name = ops.iter().find_map(|o| match (o.tag, &o.value) {
                (0x01, Value::Str(name)) => Some(name.to_lowercase()),
                _ => None,
            })?;
            Some((name, ops))
        })
        .flat_map(|(name, ops)| {
            ops.iter().filter_map(move |o| match (o.tag, &o.value) {
                (0x2A, Value::I32x3([x, y, floor])) => Some((name.clone(), (*x, *y, *floor))),
                _ => None,
            })
        })
        .collect()
}

/// The cells, global and their floors, that the records' `TriggerPatch`es (`0x496F20`) put under
/// every trigger made by `CreateTrigger` (`0x496520`, open or closed; callers filter open ones by
/// `opened`): its tag [`CLOSED`] clears its state's open bit, [`OPEN`] sets it, the last of them
/// counting. The client's cell test (`0x4EBCA0`) refuses a closed trigger's cell to every
/// creature, the chests' and the barrels' among them (docs/re/movement.md, "The objects in the
/// way"); a door that names its trigger opens it as it opens. Each with its trigger's name, lower
/// case.
pub(super) fn trigger_cells(records: &[&Record]) -> Vec<(String, Spot)> {
    let ops = |kind| {
        records
            .iter()
            .filter(move |r| r.kind == kind)
            .filter_map(|r| match &r.body {
                Body::Operands(ops) => Some(ops),
                _ => None,
            })
    };
    let made = trigger_states(records);
    ops(TRIGGER_PATCH)
        .filter_map(|ops| {
            name_of(ops)
                .filter(|name| made.contains_key(name))
                .map(|name| (name, ops))
        })
        .flat_map(|(name, ops)| {
            ops.iter().filter_map(move |o| match (o.tag, &o.value) {
                (0x2A, Value::I32x3([x, y, floor])) => Some((name.clone(), (*x, *y, *floor))),
                _ => None,
            })
        })
        .collect()
}

/// Takes the triggers that `records` make as they run (`CreateTrigger`, `0x496520`) and the
/// cells their `TriggerPatch`es put under them (`0x496F20`), as the start's are taken
/// ([`trigger_cells`]): their cells kept by their sectors, closed as those come in where the
/// trigger is not open, and the trigger barred where its record bars it; a patch of a trigger
/// that an earlier run made counts too. Answers each trigger made and whether it is open,
/// whose cells already in the world the caller opens or closes (#3867; docs/re/netscript.md,
/// "The Mage's test in the stone circle (quests 1 and 10)": its cage of closed cells about the
/// troll, and the bars across the circle's mouth).
#[expect(
    clippy::type_complexity,
    reason = "the three tables of `Npcs` that the triggers fill"
)]
pub(super) fn take_triggers(
    records: &[&Record],
    side: u32,
    loaded_patches: &HashMap<String, Vec<Spot>>,
    (triggers, closed, locked): (
        &mut HashMap<String, Vec<Spot>>,
        &mut HashMap<(u32, u32), Vec<(String, Spot)>>,
        &mut HashSet<String>,
    ),
) -> Vec<(String, bool)> {
    let made = trigger_states(records);
    for (name, (_, bars)) in &made {
        if *bars {
            locked.insert(name.clone());
        } else {
            locked.remove(name);
        }
    }
    let preloaded = made.keys().flat_map(|name| {
        loaded_patches
            .get(name)
            .into_iter()
            .flatten()
            .map(move |&spot| (name.clone(), spot))
    });
    let patched = preloaded
        .chain(
            records
                .iter()
                .filter(|r| r.kind == TRIGGER_PATCH)
                .filter_map(|r| match &r.body {
                    Body::Operands(ops) => Some(ops),
                    _ => None,
                })
                .filter_map(|ops| name_of(ops).map(|name| (name, ops)))
                .filter(|(name, _)| made.contains_key(name) || triggers.contains_key(name))
                .flat_map(|(name, ops)| {
                    ops.iter().filter_map(move |o| match (o.tag, &o.value) {
                        (0x2A, Value::I32x3([x, y, floor])) => {
                            Some((name.clone(), (*x, *y, *floor)))
                        }
                        _ => None,
                    })
                }),
        )
        .collect::<Vec<(String, Spot)>>();
    for (name, spot) in patched {
        let spots = triggers.entry(name.clone()).or_default();
        if spots.contains(&spot) {
            continue;
        }
        spots.push(spot);
        let (x, y, _) = spot;
        if let (Ok(cx), Ok(cy)) = (u32::try_from(x), u32::try_from(y)) {
            closed
                .entry((cx / side, cy / side))
                .or_default()
                .push((name, spot));
        }
    }
    let mut made: Vec<(String, bool)> = made
        .into_iter()
        .map(|(name, (open, _))| (name, open))
        .collect();
    made.sort();
    made
}

/// The state of each trigger that `records`' `CreateTrigger`s make, by its name lower-cased: open
/// (bit 0) and locked (`0x8000`), as the handler takes its markers in order (`0x496520`); a
/// trigger made again takes its new state.
pub(super) fn trigger_states(records: &[&Record]) -> HashMap<String, (bool, bool)> {
    records
        .iter()
        .filter(|r| r.kind == CREATE_TRIGGER)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => Some(ops),
            _ => None,
        })
        .filter_map(|ops| {
            let state = ops
                .iter()
                .filter(|o| matches!(o.value, Value::Marker))
                .fold(None, |state, o| {
                    let (open, locked) = state.unwrap_or((false, false));
                    match o.tag {
                        OPEN => Some((true, locked)),
                        CLOSED => Some((false, locked)),
                        LOCKED => Some((false, true)),
                        UNLOCKED => Some((open, false)),
                        _ => state,
                    }
                })?;
            Some((name_of(ops)?, state))
        })
        .collect()
}

/// Applies every `DefPos` record of `records` into `into` (`0x478780`), sharing
/// [`quests::Positions`]: skips `-1` sentinels, copies the first three numbers on two-name
/// records, and folds names with Unicode `.to_lowercase()`.
pub(super) fn define_positions<'a>(
    into: &mut Places,
    records: impl IntoIterator<Item = &'a Record>,
) {
    for record in records.into_iter().filter(|r| r.kind == DEF_POS) {
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        let names: Vec<&str> = ops
            .iter()
            .filter_map(|o| match (o.tag, &o.value) {
                (0x01, Value::Str(name)) => Some(name.as_str()),
                _ => None,
            })
            .collect();
        match names.as_slice() {
            [] => {}
            [name] => {
                let numbers: Vec<i32> = ops
                    .iter()
                    .filter(|o| o.tag == 0x0B)
                    .flat_map(|o| match &o.value {
                        Value::I32(n) => vec![*n],
                        Value::I32x2(n) => n.to_vec(),
                        Value::I32x3(n) => n.to_vec(),
                        Value::I32x4(n) => n.to_vec(),
                        Value::U16(n) => vec![i32::from(*n)],
                        Value::U8(n) => vec![i32::from(*n)],
                        _ => Vec::new(),
                    })
                    .collect();
                into.define(name, &numbers);
            }
            [name, like, ..] => into.define_like(name, like),
        }
    }
}

/// The named positions of `records`: `DefPos` name and its place (`0x478780`), sharing
/// [`quests::Positions`].
#[cfg(test)]
pub(super) fn positions<'a>(records: impl IntoIterator<Item = &'a Record>) -> Places {
    let mut places = Places::default();
    define_positions(&mut places, records);
    places
}

/// A record's position (`0x04`): the global cell and the layer given as `(x, y, layer)`, or of a
/// `DefPos` name its place's cell and level, and the radius about it in which the record's
/// creature or object takes a cell of its own (`quests::Place::drawn`, #2442), 0 for a cell.
pub(super) fn position(
    ops: &[opensacred_data::netscript::Operand],
    named: &Places,
) -> Option<((i32, i32, i32), i32)> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (0x04, Value::Name(name)) => named
            .place(name)
            .map(|place| ((place.cell.0, place.cell.1, place.level), place.radius)),
        (0x04, Value::I32x3([x, y, layer])) => Some(((*x, *y, *layer), 0)),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use opensacred_data::netscript::Operand;

    use super::*;

    /// A record of the kind `kind` naming `name`, with `rest` after the name.
    fn named(kind: u16, name: &str, rest: &[Operand]) -> Record {
        let mut ops = vec![Operand {
            tag: 0x01,
            value: Value::Str(name.into()),
        }];
        ops.extend_from_slice(rest);
        Record {
            kind,
            body: Body::Operands(ops),
        }
    }

    /// An `EquipNPC` of the staff 1877 on `name`.
    fn staff(name: &str) -> Record {
        named(
            EQUIP_NPC,
            name,
            &[Operand {
                tag: 0x02,
                value: Value::I32(1877),
            }],
        )
    }

    #[test]
    fn an_equip_npc_makes_nothing_for_a_merchant_but_for_a_smith() {
        // `0x481D80` tests `+0x200` bit `0x2000` alone: quest 2502's `res:17298` as
        // `Region25Init` makes it, of the tag `0x24`, and a smith of `0x23`.
        let records = [
            named(CREATE_NPC, "res:17298", &[]),
            staff("res:17298"),
            named(CREATE_NPC, "res:17628", &[]),
            staff("res:17628"),
        ];
        let records: Vec<&Record> = records.iter().collect();
        let made: HashMap<*const Record, usize> = [(0, 0), (2, 1)]
            .iter()
            .map(|&(r, index)| (std::ptr::from_ref(records[r]), index))
            .collect();
        let mut placements = vec![Placement::default(); 2];
        placements[0].trades = quests::MERCHANT;
        placements[1].trades = quests::SMITH;
        assert_eq!(
            set_states(&records, &made, &mut placements, &[]),
            [(1, vec![1877])]
        );
        // Made by earlier records and in the world, likewise.
        let mut npcs = super::super::tests::bare_npcs();
        npcs.makers.items.insert(
            1877,
            Item {
                slot: 1877,
                kind: 2,
                class: 0,
                subclass: 0,
                name: "staff.grn".into(),
                texture: 0,
                sprite: 0,
                byte_03: 0,
                words_08: [0; 2],
                words_14: [0, 0, 0, 0, 0, 0, u32::from(WEAPON) << 16, 0],
                bytes_34: [0; 3],
                byte_57: 0,
                words_58: [0; 10],
            },
        );
        for (name, trades) in [
            ("res:17298", quests::MERCHANT),
            ("res:17628", quests::SMITH),
        ] {
            npcs.placements.push(Placement {
                name: Some(name.into()),
                trades,
                made: (true, false),
                ..Placement::default()
            });
        }
        let equips = [staff("res:17298"), staff("res:17628")];
        let equips: Vec<&Record> = equips.iter().collect();
        let equipped = npcs.equip_made(&equips, &HashMap::new()).unwrap();
        assert_eq!(equipped, [(1, Vec::new(), vec![1877])]);
    }
}
