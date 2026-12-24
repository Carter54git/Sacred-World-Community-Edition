//! The fills' creatures armed by the sectors' `MakeGroup` rules (docs/re/spawning.md): the scripts'
//! weapon pools ([`pools`], [`with_groups`]), the rules by sector ([`Rule`], [`rules`]), a
//! creature's items, spell and name by them ([`gear_of`], [`worn_of`], [`spell_of`], [`called_of`],
//! [`arm_by_rules`]), the armour switch ([`switched`]), a `FillSector`'s entries ([`fill_of`]) and
//! the balance's density ([`factors`]).

use super::*;

/// An item of the weapon pools as an NPC holds it: its category, its weapon's kind, its model and
/// its texture.
#[derive(Clone, Debug)]
pub(super) struct Gear {
    pub(super) category: u8,
    pub(super) kind: Option<u8>,
    /// Its `Weapon.pak` record's parent (`+0x24`), 0 for none: a hireling holds a weapon of a
    /// few parents in both hands whatever its kind (`opensacred_rules::equipment::grip`).
    pub(super) parent: u32,
    pub(super) model: Option<String>,
    pub(super) texture: Option<String>,
    /// Whether its values count in its holder's: not where its `items.pak +0x03` has bit 1
    /// (`0x426550`, bit 25 of the record's first word), as the heroes' hair, the Gladiator's
    /// belt and the Mage's cowl have, which the stats' recomputation `0x5796A0` passes over (#490).
    pub(super) counts: bool,
    /// The sound profile of its type (`items.pak +0x24`), its parent's where it has no slot of
    /// its own, as the heroes' starting weapons: the Seraphim's 7901 sounds as its parent 1724,
    /// the sword's profile 500 (`0x4257A0`, #2488).
    pub(super) sound: u32,
    /// Its size (`items.pak +0x14`, 50 for 0, `arrows::size`): a held item's for the hurled
    /// blades' touch (`0x600340`, `0x428CE0`; `making::Blade`).
    pub(super) size: f32,
    /// Its group of the armour switch (`items.pak +0x74`, `0x43CA20`), 0 for none.
    pub(super) group: u16,
    /// Whether its type's name holds `_OGRE` (`0x43CED0` tested at `0x555843`, its case and all):
    /// the ogres' weapons, which a right hand holds by the hand itself ([`right_bone`]).
    pub(super) ogre: bool,
}

/// A `MakeGroup` rule (`0x4AB940`): the creature types it equips, its three items' pools and
/// chances in percent (`87`, `88`, `89`; a pool of −1 or a chance of 0 gives nothing), and its
/// spells (`67`, up to ten, each the reader's value, [`script_spell`]), of which each creature it
/// equips takes one at random ([`ruled_spell`], #2949), and its name, the id of the text that its
/// last `1D` (a `res:` number), `1E` or `16` names (`+0x74`), which the creatures it names are
/// called by ([`called_of`], #3071).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    pub(super) types: Vec<u32>,
    pub(super) items: [(i32, u32); 3],
    pub(super) spells: Vec<i32>,
    pub(super) name: Option<u32>,
}

/// The scripts' weapon pools (`Waffenpool`, type 114, `0x475F1A`): each record adds its last
/// `02` item to its `0B` pool, kept in order, a repeated item weighing more.
pub(super) fn pools(records: &[&Record]) -> HashMap<i32, Vec<u32>> {
    let mut pools: HashMap<i32, Vec<u32>> = HashMap::new();
    for ops in records
        .iter()
        .filter(|r| r.kind == WEAPON_POOL)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => Some(ops),
            _ => None,
        })
    {
        let pool = ops.iter().find_map(|o| match (o.tag, &o.value) {
            (0x0B, Value::I32(v)) => Some(*v),
            _ => None,
        });
        let item = ops
            .iter()
            .filter_map(|o| match (o.tag, &o.value) {
                (0x02, Value::I32(v)) => u32::try_from(*v).ok(),
                _ => None,
            })
            .next_back();
        if let (Some(pool), Some(item)) = (pool, item)
            && (0..255).contains(&pool)
            && item > 0
        {
            pools.entry(pool).or_default().push(item);
        }
    }
    pools
}

/// The weapon pools as the original leaves them once the start script has run: the engine's
/// start (`0x46F9B0`, a new game's and a load's) then reads `bin\wea.bin` over the scripts' pools
/// (`0x470B20`), each of its lists the whole of its pool in order and an empty one emptying it
/// (#2651); `groups` its lists (`tables/weapon_groups.ron`), the scripts' pools alone without
/// them.
pub(super) fn with_groups(
    mut pools: HashMap<i32, Vec<u32>>,
    groups: Option<&[Vec<u32>]>,
) -> HashMap<i32, Vec<u32>> {
    for (pool, items) in groups.unwrap_or_default().iter().enumerate() {
        let Ok(pool) = i32::try_from(pool) else {
            break;
        };
        if items.is_empty() {
            pools.remove(&pool);
        } else {
            pools.insert(pool, items.clone());
        }
    }
    pools
}

/// The `MakeGroup` rules of the sectors' `Enter` functions, by sector, in order.
pub(super) fn rules(tree: &Tree) -> HashMap<(u32, u32), Vec<Rule>> {
    let mut out: HashMap<(u32, u32), Vec<Rule>> = HashMap::new();
    for function in tree.functions.iter().filter(|f| f.name.ends_with("Enter")) {
        let Some(sector) = sector_function(&function.name) else {
            continue;
        };
        for ops in function
            .records
            .iter()
            .filter(|r| r.kind == MAKE_GROUP)
            .filter_map(|r| match &r.body {
                Body::Operands(ops) => Some(ops),
                _ => None,
            })
        {
            let types = ops
                .iter()
                .filter_map(|o| match (o.tag, &o.value) {
                    (0x02, Value::I32(v)) => u32::try_from(*v).ok(),
                    _ => None,
                })
                .take(20)
                .collect();
            let mut items = [(-1, 0), (0, 0), (-1, 0)];
            for o in ops {
                if let (0x87..=0x89, Value::I32x2([pool, chance])) = (o.tag, &o.value) {
                    items[usize::from(o.tag - 0x87)] = (*pool, u32::try_from(*chance).unwrap_or(0));
                }
            }
            let spells = ops
                .iter()
                .filter_map(|o| match (o.tag, &o.value) {
                    (ART, Value::Str(name)) => Some(script_spell(name)),
                    (ART, Value::I32(spell)) => Some(*spell),
                    _ => None,
                })
                .take(RULE_SPELLS)
                .collect();
            let name = ops
                .iter()
                .filter_map(|o| match (o.tag, &o.value) {
                    (0x1D, Value::I32(id)) => Some(id.to_string()),
                    (0x1E | 0x16, Value::Str(key)) => Some(key.clone()),
                    _ => None,
                })
                .next_back()
                .map(|key| opensacred_data::text::sacred_hash(key.as_bytes()));
            out.entry(sector).or_default().push(Rule {
                types,
                items,
                spells,
                name,
            });
        }
    }
    out
}

/// The most spells a `MakeGroup` rule carries (`0x4AB940`).
pub(super) const RULE_SPELLS: usize = 10;

/// The text a creature of `creature` that a fill makes is called by: the name of the last of the
/// sector's rules that names its type and carries one, which `FillSector` puts in the creature's
/// key (`+0x3C`, `0x44A1B0` at `0x47F0C2`) as it walks every rule; none where none does, and the
/// creature is called by its type's name (`sdk_REFKEY`, `0x44A1C0`; [`Called`], #3071).
pub(super) fn called_of(rules: &[Rule], creature: u32) -> Option<u32> {
    rules
        .iter()
        .filter(|rule| rule.types.contains(&creature))
        .filter_map(|rule| rule.name)
        .next_back()
}

/// The spell that a creature of `creature` takes by the first of the sector's rules that names
/// it, one of the rule's at random (`0x47F8E0`, `+0x2B6`; **hypothesis** for the roll, a draw of
/// the fill's dice after its items'), or its mark cleared ([`ruled_spell`]); none where no rule
/// names it or its rule has none (#2949).
pub(super) fn spell_of(rules: &[Rule], creature: u32, rng: &mut spawning::Rng) -> Option<Given> {
    let rule = rules.iter().find(|r| r.types.contains(&creature))?;
    let count = u32::try_from(rule.spells.len()).ok().filter(|&n| n > 0)?;
    rule.spells
        .get(usize::try_from(rng.below(count)).unwrap_or(0))
        .map(|&value| ruled_spell(value))
}

/// The weapon kinds after which a creature takes no second item: the two-handed, the staves, the
/// bows and the crossbows (**hypothesis** for the names).
pub(super) const ONE_ITEM: [u8; 5] = [2, 3, 4, 7, 12];

/// The items a creature of `creature` takes by the first of the sector's rules that names it
/// (`0x47F8E0`): each of the first two by its chance from its pool, at random among the pool's
/// items; a crossbow or a musket first that its model of the shots `shots` cannot shoot replaced
/// by `weapon` of the kind it asks for, none if it gives none (`spawning::filled_weapon`,
/// `0x480547`, #1217); then the two as its type's own list makes them
/// (`spawning::own_items`, #3070); the second only after a weapon of a kind that leaves a hand
/// free; the third, a worn piece, is [`worn_of`]'s (#2286).
pub(super) fn gear_of<'a>(
    rules: &[Rule],
    creature: u32,
    (pools, gear): (&HashMap<i32, Vec<u32>>, &'a HashMap<u32, Gear>),
    (shots, weapon): (
        spawning::Shots,
        impl FnMut(u8, &mut spawning::Rng) -> Option<u32>,
    ),
    rng: &mut spawning::Rng,
) -> Vec<(u32, &'a Gear)> {
    let Some(rule) = rules.iter().find(|r| r.types.contains(&creature)) else {
        return Vec::new();
    };
    let mut roll = |(pool, chance): (i32, u32)| {
        let made = rng.below(100) < chance;
        let list = pools.get(&pool).filter(|list| !list.is_empty())?;
        let index = usize::try_from(rng.below(u32::try_from(list.len()).ok()?)).ok()?;
        made.then(|| list[index])
    };
    let first = roll(rule.items[0]);
    let second = roll(rule.items[1]);
    joined(creature, (first, second), (gear, shots), weapon, rng)
}

/// The first two items of a creature of `creature` as both the rules' path and the general
/// maker's join (`0x4805E0`): a crossbow or a musket first that its model of the shots `shots`
/// cannot shoot replaced by `weapon` of the kind it asks for (`spawning::filled_weapon`), the
/// two as its type's own list makes them (`spawning::own_items`), the second only after a weapon
/// of a kind that leaves a hand free.
pub(super) fn joined<'a>(
    creature: u32,
    (first, second): (Option<u32>, Option<u32>),
    (gear, shots): (&'a HashMap<u32, Gear>, spawning::Shots),
    mut weapon: impl FnMut(u8, &mut spawning::Rng) -> Option<u32>,
    rng: &mut spawning::Rng,
) -> Vec<(u32, &'a Gear)> {
    let first = first.and_then(|item| {
        match spawning::filled_weapon(gear.get(&item).and_then(|g| g.kind), shots) {
            Some(kind) => weapon(kind, rng),
            None => Some(item),
        }
    });
    // The type's own list, which a first item already made enters (`0x4805E0`).
    let (first, second) = match first {
        Some(item) => {
            let (first, second) = spawning::own_items(creature, (item, second), rng);
            (Some(first), second)
        }
        None => (None, second),
    };
    let first = first.and_then(|item| Some((item, gear.get(&item)?)));
    let second = second
        .filter(|_| {
            first.is_some_and(|(_, g)| {
                g.category == WEAPON && !g.kind.is_some_and(|k| ONE_ITEM.contains(&k))
            })
        })
        .and_then(|item| Some((item, gear.get(&item)?)));
    first.into_iter().chain(second).collect()
}

/// The third item of the first of the sector's rules that names a creature of `creature`, a worn
/// piece (`0x47F8E0`, #2286): by its chance from its pool, at random among the pool's items, as
/// the armour switch makes it for the creature's type by `switches` (`0x43CA20`): the item
/// itself, its variant, or nothing; the switch looks a derived item up by its root (up to six
/// parents within 2000 to 2999 and 6500 to 7999).
pub(super) fn worn_of<'a>(
    rules: &[Rule],
    creature: u32,
    (pools, gear): (&HashMap<i32, Vec<u32>>, &'a HashMap<u32, Gear>),
    switches: &[Vec<[u32; 2]>],
    rng: &mut spawning::Rng,
) -> Option<(u32, &'a Gear)> {
    let rule = rules.iter().find(|r| r.types.contains(&creature))?;
    let (pool, chance) = rule.items[2];
    let made = rng.below(100) < chance;
    let list = pools.get(&pool).filter(|list| !list.is_empty())?;
    let index = usize::try_from(rng.below(u32::try_from(list.len()).ok()?)).ok()?;
    let item = made.then(|| list[index])?;
    switched(item, creature, gear, switches)
}

/// A worn piece `item` of a creature of `creature` as the armour switch makes it by `switches`
/// (`0x43CA20`): the item itself, its variant, or nothing; the switch looks a derived item up by
/// its root (up to six parents within 2000 to 2999 and 6500 to 7999).
pub(super) fn switched<'a>(
    item: u32,
    creature: u32,
    gear: &'a HashMap<u32, Gear>,
    switches: &[Vec<[u32; 2]>],
) -> Option<(u32, &'a Gear)> {
    let derived = |item: u32| (2000..=2999).contains(&item) || (6500..=7999).contains(&item);
    let mut root = item;
    for _ in 0..6 {
        match gear.get(&root) {
            Some(g) if derived(root) && g.parent != 0 => root = g.parent,
            _ => break,
        }
    }
    let looked = gear.get(&root)?;
    let item = match opensacred_rules::equipment::armour_switch(
        creature,
        (looked.category, looked.group),
        switches,
    ) {
        Switched::Itself => item,
        Switched::Variant(variant) => variant,
        Switched::Nothing => return None,
    };
    Some((item, gear.get(&item)?))
}

/// The items that the general maker gives a creature of `creature` whose type no rule names, its
/// model of the clips' slots `slots` and the shots `shots` (`0x47F8E0` from `0x47FD20`;
/// docs/re/spawning.md, "The general maker", #3185): a weapon of the kind that its slots' draws
/// choose (`spawning::general_kind`) by `weapon`, the kind 1 with a shield by `shield` at its
/// draw (`spawning::general_shield`) by the items' level and the hero's, `levels`, two weapons as a weapon of the kind 1 in both hands; then
/// as the rules' path joins them ([`joined`]); and a worn piece of its type's own list
/// (`spawning::general_worn`) through the armour switch ([`switched`]).
#[expect(
    clippy::type_complexity,
    reason = "the makers' closures as the rules' path takes them"
)]
pub(super) fn general_of<'a>(
    creature: u32,
    (slots, shots): (Option<&motions::Slots>, spawning::Shots),
    (gear, switches): (&'a HashMap<u32, Gear>, &[Vec<[u32; 2]>]),
    (mut weapon, mut shield): (
        impl FnMut(u8, &mut spawning::Rng) -> Option<u32>,
        impl FnMut(&mut spawning::Rng) -> Option<u32>,
    ),
    (items, hero): (u32, u32),
    rng: &mut spawning::Rng,
) -> (Vec<(u32, &'a Gear)>, Option<(u32, &'a Gear)>) {
    let has = |slot| slots.is_some_and(|slots| slots.slot(slot).is_some());
    let (first, second) = match spawning::general_kind(creature, has, rng) {
        Some(spawning::KIND_TWO_WEAPONS) => {
            let first = weapon(spawning::BLADE, rng);
            (first, first)
        }
        Some(spawning::BLADE) => {
            let first = weapon(spawning::BLADE, rng);
            let second = first
                .filter(|_| spawning::general_shield(items, hero, rng))
                .and_then(|_| shield(rng));
            (first, second)
        }
        Some(kind) => (weapon(kind, rng), None),
        None => (None, None),
    };
    let held = joined(creature, (first, second), (gear, shots), weapon, rng);
    let worn = spawning::general_worn(creature, rng)
        .and_then(|item| switched(item, creature, gear, switches));
    (held, worn)
}

/// Which of a creature's items a `CreateNPC` of the operand [`BY_RULES`] took by the `MakeGroup`
/// rules ([`arm_by_rules`]), whose levels its second making sets (`sdk_CREATENPC`,
/// `0x484908`–`0x484C15`; docs/re/spawning.md, "`CreateNPC`'s second making").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct RuledItems {
    /// The items in its hands, the first of them first.
    pub(super) held: bool,
    /// Its worn piece.
    pub(super) worn: bool,
}

impl RuledItems {
    /// The level its item in a hand at `index` is made at, `held` where the rules gave none: the
    /// first made anew at the creature's level on bronze's scale, `on_bronze`, the others kept at
    /// the items' level [`spawning::CREATE_NPC_ITEMS_LEVEL`].
    pub(super) fn held_level(self, index: usize, (held, on_bronze): (u32, u32)) -> u32 {
        match (self.held, index) {
            (false, _) => held,
            (true, 0) => on_bronze,
            (true, _) => spawning::CREATE_NPC_ITEMS_LEVEL,
        }
    }

    /// The level its worn piece is made at, `grade` where the rules gave none: the items' level
    /// [`spawning::CREATE_NPC_ITEMS_LEVEL`], which nothing makes anew.
    pub(super) fn worn_level(self, grade: u32) -> u32 {
        if self.worn {
            spawning::CREATE_NPC_ITEMS_LEVEL
        } else {
            grade
        }
    }
}

/// What arms a creature by the `MakeGroup` rules ([`arm_by_rules`]): the weapon pools, the items'
/// gear, the armour switch's groups and the models' clips' slots.
pub(super) type Armouries<'a> = (
    &'a HashMap<i32, Vec<u32>>,
    &'a HashMap<u32, Gear>,
    &'a [Vec<[u32; 2]>],
    &'a HashMap<String, motions::Slots>,
);

/// Arms `placement`, a creature of `creature`, by the rules `rules` as `0x47F8E0` does a fill's
/// and a `CreateNPC`'s of the operand `54` (#3072): its first two items ([`gear_of`]) in its hands
/// and its clips by what it holds, a crossbow its model cannot shoot another weapon by `weapon`
/// where `chooses` (#1217), and its third, a worn piece ([`worn_of`], #2286); a type that no rule
/// names by the general maker ([`general_of`], #3185), its weapons by `weapon` and its shield by
/// `shield`, the items' level and the hero's `levels`. It returns the items in its hands.
pub(super) fn arm_by_rules(
    placement: &mut Placement,
    (rules, creature): (&[Rule], u32),
    (pools, gear, switches, slots): Armouries<'_>,
    (chooses, weapon, shield): (
        bool,
        impl FnMut(u8, &mut spawning::Rng) -> Option<u32>,
        impl FnMut(&mut spawning::Rng) -> Option<u32>,
    ),
    levels: (u32, u32),
    rng: &mut spawning::Rng,
) -> Vec<u32> {
    let model_slots = slots.get(&placement.model);
    let shots = match (chooses, model_slots) {
        (true, Some(slots)) => shots(slots),
        _ => spawning::Shots {
            crossbow: true,
            bow: true,
        },
    };
    let (held, worn) = if rules.iter().any(|rule| rule.types.contains(&creature)) {
        (
            gear_of(rules, creature, (pools, gear), (shots, weapon), rng),
            worn_of(rules, creature, (pools, gear), switches, rng),
        )
    } else {
        general_of(
            creature,
            (model_slots, shots),
            (gear, switches),
            (weapon, shield),
            levels,
            rng,
        )
    };
    let worn_model = worn.and_then(|(item, worn)| {
        placement.worn = vec![(item, worn.category)];
        placement.ruled.worn = true;
        (!ATTACHED.contains(&worn.category)).then_some(())?;
        Some(Held {
            item,
            model: worn.model.clone()?,
            texture: worn.texture.clone(),
            hand: Hand::Right,
            mount: Mount::Worn,
            slot: opensacred_rules::equipment::slot_for(worn.category, |_| false),
        })
    });
    if !held.is_empty() {
        let categories: Vec<(u8, Option<u8>)> =
            held.iter().map(|(_, g)| (g.category, g.kind)).collect();
        placement.holding = InHand::of(held.iter().map(|&(item, g)| (item, g.category, g.kind)));
        placement.ruled.held = true;
        placement.equipment = held
            .iter()
            .zip(hands(&categories))
            .filter_map(|(&(item, g), hand)| {
                Some(Held {
                    item,
                    model: g.model.clone()?,
                    texture: g.texture.clone(),
                    hand: hand?,
                    mount: Mount::held(g.category),
                    slot: None,
                })
            })
            .collect();
        placement.held = held_class(&categories);
        placement.ranged = ranged(&categories);
        if let Some(slots) = slots.get(&placement.model) {
            placement.clips = ClipNames::of(slots, placement.held);
        }
    }
    placement.equipment.extend(worn_model);
    held.into_iter().map(|(item, _)| item).collect()
}

/// The group of the armour switch of an item of the record `record` (`items.pak +0x74`).
pub(super) fn switch_group(record: &Item) -> u16 {
    u16::try_from(record.words_58[7] & 0xFFFF).unwrap_or(0)
}

/// A `FillSector` record's count (`35`) and entries (`19:(type, weight, hostile)`, or a bare `02`
/// type of weight 100, peaceful), its `08` or `0E` making every entry hostile or peaceful.
pub(super) fn fill_of(ops: &[opensacred_data::netscript::Operand]) -> Option<spawning::Fill> {
    let per_area = ops.iter().find_map(|o| match (o.tag, &o.value) {
        (0x35, Value::I32x3([a, b, area])) => Some((
            u32::try_from(*a).ok()?,
            u32::try_from(*b).ok()?,
            u32::try_from(*area).ok()?,
        )),
        _ => None,
    })?;
    let forced = ops
        .iter()
        .filter_map(|o| match (o.tag, &o.value) {
            (0x08, Value::Marker) => Some(true),
            (0x0E, Value::Marker) => Some(false),
            _ => None,
        })
        .next_back();
    let entries = ops
        .iter()
        .filter_map(|o| match (o.tag, &o.value) {
            (0x19, Value::I32x3([creature, weight, hostile])) => Some(spawning::Entry {
                creature: u32::try_from(*creature).ok()?,
                weight: u32::try_from(*weight).ok()?,
                hostile: *hostile != 0,
            }),
            (0x02, Value::I32(creature)) => Some(spawning::Entry {
                creature: u32::try_from(*creature).ok()?,
                weight: 100,
                hostile: false,
            }),
            _ => None,
        })
        .map(|entry| spawning::Entry {
            hostile: forced.unwrap_or(entry.hostile),
            ..entry
        })
        .collect();
    Some(spawning::Fill {
        per_area,
        entries,
        hostile: forced == Some(true),
        word: 0,
    })
}

/// Parses a `FillRegion` (35, `0x47C610`) record: its cell rectangle (`0x04`/`0x0C` and `0x0D`,
/// resolving `DefPos` names through `named`, or sector `0x34`), density `0x35`, optional `0x33`
/// level range, creature entries (`0x19`/`0x02`), hostility (`0x08`/`0x0E`) and flags word.
/// Returns `None` when the weight sum is at most 1 (`0x47D17E`: `CMP EDI, 1; JLE`), matching the
/// original's early exit on single-weight-1 records.
pub(super) fn fill_region_of(
    ops: &[opensacred_data::netscript::Operand],
    named: &Places,
) -> Option<RegionFill> {
    let mut fill = fill_of(ops)?;
    let total_weight: u64 = fill.entries.iter().map(|e| u64::from(e.weight)).sum();
    if total_weight <= 1 {
        return None;
    }
    fill.word = quests::spawn_word(
        ops.iter()
            .filter(|o| matches!(o.value, Value::Marker))
            .map(|o| o.tag),
    );
    let corner = |value: &Value| match value {
        Value::I32x3([x, y, _]) => Some((*x, *y)),
        Value::Str(name) => named.place(name).map(|place| place.cell),
        _ => None,
    };
    let mut c1: Option<(i32, i32)> = None;
    let mut c2: Option<(i32, i32)> = None;
    let mut levels: Option<(u32, u32)> = None;
    for op in ops {
        match (op.tag, &op.value) {
            (0x04 | 0x0C, value) => {
                if let Some(cell) = corner(value) {
                    c1 = Some(cell);
                    if c2.is_none() {
                        c2 = Some(cell);
                    }
                }
            }
            (0x0D, value) => {
                if let Some(cell) = corner(value) {
                    c2 = Some(cell);
                }
            }
            (0x34, Value::I32x2([sx, sy])) => {
                let (x0, y0) = (sx.saturating_mul(64), sy.saturating_mul(64));
                c1 = Some((x0, y0));
                c2 = Some((x0.saturating_add(63), y0.saturating_add(63)));
            }
            (0x33, Value::I32x2([lo, hi])) => {
                if let (Ok(lo), Ok(hi)) = (u32::try_from(*lo), u32::try_from(*hi)) {
                    levels = Some((lo.min(hi), lo.max(hi)));
                }
            }
            _ => {}
        }
    }
    let ((x0, y0), (x1, y1)) = (c1?, c2?);
    let (min_x, max_x) = (x0.min(x1), x0.max(x1));
    let (min_y, max_y) = (y0.min(y1), y0.max(y1));
    if min_x < 0 || min_y < 0 {
        return None;
    }
    let width = u32::try_from(max_x.checked_sub(min_x)?.checked_add(1)?).ok()?;
    let height = u32::try_from(max_y.checked_sub(min_y)?.checked_add(1)?).ok()?;
    Some(RegionFill {
        origin: (min_x, min_y),
        size: (width, height),
        levels,
        fill,
    })
}

/// Clips a [`RegionFill`]'s cell rectangle into one slice per overlapping 64 × 64 sector.
pub(super) fn clip_region_fill(region: &RegionFill) -> Vec<((u32, u32), RegionFill)> {
    let (Ok(w), Ok(h)) = (i32::try_from(region.size.0), i32::try_from(region.size.1)) else {
        return Vec::new();
    };
    if w <= 0 || h <= 0 || region.origin.0 < 0 || region.origin.1 < 0 {
        return Vec::new();
    }
    let (min_x, max_x) = (region.origin.0, region.origin.0 + w - 1);
    let (min_y, max_y) = (region.origin.1, region.origin.1 + h - 1);
    let (sx0, sx1) = (min_x / 64, max_x / 64);
    let (sy0, sy1) = (min_y / 64, max_y / 64);
    let mut slices = Vec::new();
    for sy in sy0..=sy1 {
        for sx in sx0..=sx1 {
            let (Ok(usx), Ok(usy)) = (u32::try_from(sx), u32::try_from(sy)) else {
                continue;
            };
            let cx0 = min_x.max(sx * 64);
            let cx1 = max_x.min(sx * 64 + 63);
            let cy0 = min_y.max(sy * 64);
            let cy1 = max_y.min(sy * 64 + 63);
            let (Ok(cw), Ok(ch)) = (u32::try_from(cx1 - cx0 + 1), u32::try_from(cy1 - cy0 + 1))
            else {
                continue;
            };
            slices.push((
                (usx, usy),
                RegionFill {
                    origin: (cx0, cy0),
                    size: (cw, ch),
                    levels: region.levels,
                    fill: region.fill.clone(),
                },
            ));
        }
    }
    slices
}

/// The balance's factors of the fills' density (`SpawnAnimalsSP`, `SpawnEnemysSP`), 0.8 and 1.2
/// where `tables/balance.ron` lacks them.
pub(super) fn factors(balance: Option<&opensacred_data::tables::Balance>) -> spawning::Factors {
    let factor = |name, default| balance.and_then(|b| b.f32(name)).unwrap_or(default);
    spawning::Factors {
        animals: factor("SpawnAnimalsSP", 0.8),
        enemies: factor("SpawnEnemysSP", 1.2),
    }
}

#[cfg(test)]
impl Npcs {
    /// The tables of no placement and no record of the tests with the items `gear` alone, each
    /// its type, its category and whether its values count, of no model.
    pub(crate) fn with_gear(gear: &[(u32, u8, bool)]) -> Self {
        let mut npcs = super::tests::bare_npcs();
        npcs.gear = gear
            .iter()
            .map(|&(item, category, counts)| {
                let gear = Gear {
                    category,
                    kind: None,
                    parent: 0,
                    model: None,
                    texture: None,
                    counts,
                    sound: 0,
                    size: opensacred_rules::arrows::SIZE,
                    group: 0,
                    ogre: false,
                };
                (item, gear)
            })
            .collect();
        npcs
    }

    /// The tables of no placement and no record of the tests with the items `gear` alone, each
    /// its type, its category and its sound profile, of no model.
    pub(crate) fn with_weapon_sounds(gear: &[(u32, u8, u32)]) -> Self {
        let mut npcs = super::tests::bare_npcs();
        npcs.gear = gear
            .iter()
            .map(|&(item, category, sound)| {
                let gear = Gear {
                    category,
                    kind: None,
                    parent: 0,
                    model: None,
                    texture: None,
                    counts: true,
                    sound,
                    size: opensacred_rules::arrows::SIZE,
                    group: 0,
                    ogre: false,
                };
                (item, gear)
            })
            .collect();
        npcs
    }
}
