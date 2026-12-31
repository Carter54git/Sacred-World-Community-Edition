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
/// spells (`67`, up to ten, each the reader's value, [`script_spell`]), of which `FillSector`
/// (`0x47EFE7`–`0x47F0E2`) draws one at random ([`spell_of`], #2949), and its name (`+0x74`), set
/// by each `1D` (non-zero `res:` number), `1E` (key present in `global.res`), or `16` (clears to
/// `None`) in order (`0x4AB940`, `0x472BC0`, `0x672740`), which the creatures it names are called
/// by ([`called_of`], #3071).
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
    groups: Option<&[opensacred_data::tables::WeaponGroup]>,
) -> HashMap<i32, Vec<u32>> {
    for group in groups.unwrap_or_default() {
        let Ok(pool) = i32::try_from(group.id) else {
            continue;
        };
        if group.items.is_empty() {
            pools.remove(&pool);
        } else {
            pools.insert(pool, group.items.clone());
        }
    }
    pools
}

/// The `MakeGroup` rules of the sectors' `Enter` functions, by sector, in order.
/// `has_text` checks whether a `1E` key's hash exists in `global.res` (`0x672740`).
pub(super) fn rules(tree: &Tree, has_text: impl Fn(u32) -> bool) -> HashMap<(u32, u32), Vec<Rule>> {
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
            let mut name = None;
            for o in ops {
                match (o.tag, &o.value) {
                    (0x1D, Value::I32(0)) => name = None,
                    (0x1D, Value::I32(id)) => {
                        name = Some(opensacred_data::text::sacred_hash(
                            id.to_string().as_bytes(),
                        ));
                    }
                    (0x1E, Value::Str(key)) => {
                        let hash = opensacred_data::text::sacred_hash(key.as_bytes());
                        name = has_text(hash).then_some(hash);
                    }
                    (0x16, Value::Str(_)) => name = None,
                    _ => {}
                }
            }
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

/// The spell (`+0x2B6`) and mark clear (`+0x25F = 0`) that `FillSector` (`0x47EFE7`–`0x47F0E2`,
/// docs/re/spawning.md, "`MakeGroup`") gives a creature of `creature`: walking every matching
/// rule in order, skipping any with no spells or with `spells[0] == 0`, picking index 0 directly
/// for a single spell else `rand() % n`; a drawn `0xFF` sets `unmarked` without overwriting an
/// earlier rule's spell (`0x47F08A`), and any other sets `spell` (last matching rule winning,
/// `0x47F09B`).
pub(super) fn spell_of(
    rules: &[Rule],
    creature: u32,
    rng: &mut spawning::Rng,
) -> (Option<u8>, bool) {
    let mut spell = None;
    let mut unmarked = false;
    for rule in rules.iter().filter(|r| r.types.contains(&creature)) {
        let Some(&first) = rule.spells.first().filter(|&&first| first != 0) else {
            continue;
        };
        let value = if rule.spells.len() == 1 {
            first
        } else {
            let count = u32::try_from(rule.spells.len()).unwrap_or(1);
            let index = usize::try_from(rng.below(count)).unwrap_or(0);
            rule.spells.get(index).copied().unwrap_or(first)
        };
        match ruled_spell(value) {
            Given::Spell(s) => spell = Some(s),
            Given::Unmarked => unmarked = true,
        }
    }
    (spell, unmarked)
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
    switches: &[opensacred_data::tables::ArmourSwitch],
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
    switches: &[opensacred_data::tables::ArmourSwitch],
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
    (creature, elf): (u32, bool),
    (slots, shots): (Option<&motions::Slots>, spawning::Shots),
    (gear, switches): (
        &'a HashMap<u32, Gear>,
        &[opensacred_data::tables::ArmourSwitch],
    ),
    (mut weapon, mut shield): (
        impl FnMut(u8, &mut spawning::Rng) -> Option<u32>,
        impl FnMut(&mut spawning::Rng) -> Option<u32>,
    ),
    (items, hero): (u32, u32),
    rng: &mut spawning::Rng,
) -> (Vec<(u32, &'a Gear)>, Option<(u32, &'a Gear)>) {
    let has = |slot| slots.is_some_and(|slots| slots.slot(slot).is_some());
    let (first, second) = match spawning::general_kind(elf, has, rng) {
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

/// What arms a creature by the `MakeGroup` rules ([`arm_by_rules`]): the weapon pools, the items'
/// gear, the armour switch's groups, the models' clips' slots, and the type names from
/// `global.res` (`0x47FD20`'s `"ELVE"` test).
pub(super) type Armouries<'a> = (
    &'a HashMap<i32, Vec<u32>>,
    &'a HashMap<u32, Gear>,
    &'a [opensacred_data::tables::ArmourSwitch],
    &'a HashMap<String, motions::Slots>,
    &'a HashMap<u32, String>,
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
    (pools, gear, switches, slots, type_names): Armouries<'_>,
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
        let elf = type_names
            .get(&creature)
            .is_some_and(|name| spawning::is_named_elf(name));
        general_of(
            (creature, elf),
            (model_slots, shots),
            (gear, switches),
            (weapon, shield),
            levels,
            rng,
        )
    };
    let worn_model = worn.and_then(|(item, worn)| {
        placement.worn = vec![(item, worn.category)];
        if placement.made.1 {
            placement.ruled.worn = true;
        }
        (!ATTACHED.contains(&worn.category)).then_some(())?;
        Some(Held {
            item,
            model: worn.model.clone()?,
            texture: worn.texture.clone(),
            hand: Hand::Right,
            mount: non_hand_mount(worn.category),
            slot: opensacred_rules::equipment::slot_for(worn.category, |_| false),
        })
    });
    if !held.is_empty() {
        let held_items: Vec<(u32, u8, Option<u8>)> = held
            .iter()
            .map(|&(item, g)| (item, g.category, g.kind))
            .collect();
        placement.holding = InHand::of(held_items.iter().copied());
        if placement.made.1 {
            placement.ruled.held = true;
        }
        placement.equipment = held
            .iter()
            .zip(hands(&held_items))
            .filter_map(|(&(item, g), hand)| {
                Some(Held {
                    item,
                    model: g.model.clone()?,
                    texture: g.texture.clone(),
                    hand: hand?,
                    mount: Mount::held(item, g.parent, g.category),
                    slot: None,
                })
            })
            .collect();
        placement.held = held_class(&held_items);
        placement.ranged = ranged(&held_items);
        if let Some(slots) = slots.get(&placement.model) {
            placement.clips = ClipNames::of(slots, placement.held);
        }
    }
    placement.equipment.extend(worn_model);
    held.into_iter().map(|(item, _)| item).collect()
}

/// Maps each variant item id to its last `bin/Rust.bin` group id (`0x42FAB0`), matching
/// `drops::Tables`'s `switch_of` (`armour_switches.ron`).
pub(super) fn switch_map(switches: &[opensacred_data::tables::ArmourSwitch]) -> HashMap<u32, u16> {
    switches
        .iter()
        .flat_map(|entry| {
            entry
                .variants
                .iter()
                .map(move |&[_, variant]| (variant, entry.group))
        })
        .collect()
}

/// The last `bin/Rust.bin` armour-switch group id naming `item` (`0x42FAB0`), or 0 where none
/// names it.
pub(super) fn switch_group(item: u32, switches: &[opensacred_data::tables::ArmourSwitch]) -> u16 {
    switches
        .iter()
        .rev()
        .find_map(|entry| {
            entry
                .variants
                .iter()
                .any(|&[_, variant]| variant == item)
                .then_some(entry.group)
        })
        .unwrap_or(0)
}

/// The flags word of a `FillSector` / `FillRegion` record's own mode tags (`0x47C7FD`–`0x47CA85`;
/// docs/re/spawning.md, "`FillSector`"): one mode in its low half (overwritten by each mode tag,
/// cleared by `0x14`), with `0x13` (`0x2`), `0x45` (`0x2000`) and `0x74` (`0x800_0000`) ORed in.
pub(super) fn fill_word(tags: impl IntoIterator<Item = u8>) -> u32 {
    let (mut mode, mut more) = (0u32, 0u32);
    for tag in tags {
        match tag {
            0x12 => mode = 0x1,
            0x14 => mode = 0,
            0x2B => mode = 0x8,
            0x2E => mode = 0x10,
            0x30 => mode = 0x20,
            0x31 => mode = 0x40,
            0x32 => mode = 0x80,
            0x42 => mode = 0x400,
            0x43 => mode = 0x800,
            0x44 => mode = 0x1000,
            0x46 => mode = 0x4000,
            0x4C => mode = 0x8000,
            0x13 => more |= 0x2,
            0x45 => more |= 0x2000,
            0x74 => more |= 0x800_0000,
            _ => {}
        }
    }
    mode | more
}

/// A `FillSector` or `FillRegion` (`0x47C610`) record's count (`35`), entries (`19:(type, weight,
/// hostile)` and bare `02:type` of weight 100 peaceful, walked by the count of `19` lines alone at
/// `0x47C8F3`), side (`08`/`0E`), and mode-tag flags word (`0x47C7FD`–`0x47CA85`). Returns `None`
/// when the reached entries' weight sum is at most 1 (`0x47D17E`: `CMP EDI, 1; JLE`).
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
    let nineteen = ops
        .iter()
        .filter(|o| matches!((o.tag, &o.value), (0x19, Value::I32x3(_))))
        .count();
    let mut entries: Vec<spawning::Entry> = ops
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
    entries.truncate(nineteen);
    let total_weight: u64 = entries.iter().map(|e| u64::from(e.weight)).sum();
    if total_weight <= 1 {
        return None;
    }
    let word = fill_word(
        ops.iter()
            .filter(|o| matches!(o.value, Value::Marker))
            .map(|o| o.tag),
    );
    Some(spawning::Fill {
        per_area,
        entries,
        hostile: forced == Some(true),
        word,
    })
}

/// Parses a `FillRegion` (35, `0x47C610`) record: its cell rectangle (`0x04`/`0x0C` and `0x0D`,
/// resolving `DefPos` names through `named`, or sector `0x34`), optional `0x33` level range, and
/// shared fill specification ([`fill_of`]).
pub(super) fn fill_region_of(
    ops: &[opensacred_data::netscript::Operand],
    named: &Places,
) -> Option<RegionFill> {
    let fill = fill_of(ops)?;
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

/// Every 64 × 64 sector overlapped by a cell box `(origin, size)` expanded by `margin` cells on
/// each side (so pack followers placed within ±2 cells of a leader also see loaded terrain).
pub(super) fn box_sectors(origin: (i32, i32), size: (u32, u32), margin: i32) -> Vec<(u32, u32)> {
    let side = i32::try_from(SIDE).unwrap_or(64);
    let (Ok(w), Ok(h)) = (i32::try_from(size.0), i32::try_from(size.1)) else {
        return Vec::new();
    };
    if w <= 0 || h <= 0 {
        return Vec::new();
    }
    let min_x = origin.0.saturating_sub(margin).max(0);
    let min_y = origin.1.saturating_sub(margin).max(0);
    let max_x = origin.0.saturating_add(w - 1).saturating_add(margin).max(0);
    let max_y = origin.1.saturating_add(h - 1).saturating_add(margin).max(0);
    let (sx0, sx1) = (min_x / side, max_x / side);
    let (sy0, sy1) = (min_y / side, max_y / side);
    let mut sectors = Vec::new();
    for sy in sy0..=sy1 {
        for sx in sx0..=sx1 {
            if let (Ok(usx), Ok(usy)) = (u32::try_from(sx), u32::try_from(sy)) {
                sectors.push((usx, usy));
            }
        }
    }
    sectors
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

    /// The tables of no placement and no record of the tests with one horse template of type
    /// `creature` (`HORSES_CLASS`), for `stables::restock` tests.
    pub(crate) fn with_horse_template(creature: u32) -> Self {
        let mut npcs = super::tests::bare_npcs();
        npcs.classes.insert(creature, HORSES_CLASS);
        npcs.templates.insert(
            creature,
            Placement {
                creature: (creature, 0, 0),
                class: HORSES_CLASS,
                ..Placement::default()
            },
        );
        npcs
    }

    /// The tables of no placement and no record of the tests with the horse balance rows `rows`
    /// alone, each its class and its seven words (`Balance.bin` tail table 4).
    pub(crate) fn with_horses(rows: &[(u32, [u32; 7])]) -> Self {
        let mut npcs = super::tests::bare_npcs();
        npcs.horses = rows.to_vec();
        npcs
    }
}
