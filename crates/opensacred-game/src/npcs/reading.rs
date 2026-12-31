//! The NPCs' tables read from the assets and the scripts ([`Npcs::read`]), and what they answer: an
//! item's model and hand, a creature type's flags and speeds, the levels of a place's records
//! ([`Npcs::level`], [`Npcs::script_level`]), and what the hero holds ([`Npcs::hero_gear`],
//! [`Npcs::hero_holds`]).

use super::*;

/// Builds the NPC gear table for every `Items.pak` slot and `extra_slots` (`0x4257A0`,
/// `0x55571A`), setting `Gear::ogre` via `0x43CED0` (`type_names` first, else for ids in
/// `1..opensacred_rules::drops::TABLE` the resolved `Items.pak` model filename when it contains
/// `".grn"` or `".GRN"`).
pub(super) fn build_gear<'a>(
    items: &'a HashMap<u32, &Item>,
    weapons: &[opensacred_data::tables::Weapon],
    kinds: &HashMap<u32, u8>,
    switches: &[opensacred_data::tables::ArmourSwitch],
    files: (&HashMap<String, String>, &HashMap<u32, String>),
    type_names: &HashMap<u32, String>,
    extra_slots: impl IntoIterator<Item = &'a u32>,
) -> HashMap<u32, Gear> {
    let mut gear = gear_table(
        items,
        weapons,
        kinds,
        switches,
        files,
        items.keys().chain(extra_slots),
    );
    let resolved = opensacred_rules::drops::resolve_item_slots(items.keys().copied(), weapons);
    for (&id, entry) in &mut gear {
        entry.ogre = if let Some(name) = type_names.get(&id) {
            name.contains(OGRE)
        } else if (1..opensacred_rules::drops::TABLE).contains(&id) {
            resolved
                .get(&id)
                .and_then(|root| items.get(root))
                .is_some_and(|item| {
                    (item.name.contains(".grn") || item.name.contains(".GRN"))
                        && item.name.contains(OGRE)
                })
        } else {
            false
        };
    }
    gear
}

impl Npcs {
    /// Whether the item `item` put in a left hand goes into an empty right hand where its model
    /// lacks the left hand's socket ([`moves_right`]).
    pub(crate) fn moves_right(&self, item: u32) -> bool {
        self.gear.get(&item).is_some_and(|gear| {
            moves_right(
                gear.kind,
                gear.category == WEAPON && opensacred_rules::sets::is_fist(item, gear.parent),
            )
        })
    }

    /// How a holder of the creature type `creature` (none for a hero) holds the item `item` in
    /// its right hand ([`right_bone`]).
    pub(super) fn right_bone(&self, item: u32, creature: Option<u32>) -> Option<RightBone> {
        let gear = self.gear.get(&item);
        right_bone(
            item,
            gear.map(|gear| gear.category),
            gear.is_some_and(|gear| gear.ogre),
            creature,
        )
    }

    /// The model of the item `item`'s type.
    pub(crate) fn model_of(&self, item: u32) -> Option<&str> {
        self.gear.get(&item)?.model.as_deref()
    }

    /// Whether the model of `npc` has a clip of the slot `slot`.
    pub(crate) fn has_slot(&self, npc: &Npc, slot: u16) -> bool {
        self.slots
            .get(&npc.model)
            .is_some_and(|slots| slots.slot(slot).is_some())
    }

    /// The `Creature.pak` flags of the type `creature` (`+6`, `0x43AD80`), 0 for a type without
    /// a model: the ghosts' `0x20` (`opensacred_rules::undead::GHOST_FLAG`).
    pub(crate) fn table_flags(&self, creature: u32) -> u8 {
        self.types.get(&creature).map_or(0, |kind| kind.flags)
    }

    /// Whether the type `creature` is a big one, its `Creature.pak` flags' bit `0x02`
    /// (`0x426CB0`), which a kick knocks back less often (`opensacred_rules::arts::knockback_chance`).
    pub(crate) fn big(&self, creature: u32) -> bool {
        self.table_flags(creature) & crowd::BIG != 0
    }

    /// The `Creature.pak` walk and run speeds of the type `creature` (`+0x26`, `+0x28`), falling
    /// back to `fight::DEFAULT_SPEEDS` (`[100, 200]`) when the type is absent from `Creature.pak`
    /// or has a zero walk or run speed (`0x4F75F0`, docs/re/spawning.md, "A type without a
    /// record").
    pub(crate) fn speeds_of(&self, creature: u32) -> [u16; 2] {
        opensacred_rules::fight::effective_speeds(
            self.makers
                .speeds
                .get(&creature)
                .copied()
                .unwrap_or(opensacred_rules::fight::DEFAULT_SPEEDS),
        )
    }

    /// The horse data's row of the class `class` (#2299).
    pub(crate) fn horse_row(&self, class: u8) -> opensacred_rules::horses::Row {
        opensacred_rules::horses::Row::of(&self.horses, class)
    }

    /// The level that a script's `CreateObj` makes an item at the place `at` at for the hero of
    /// level `hero`, by the levels of the sector there (`opensacred_rules::fight::Rules::
    /// script_level`, #1125).
    pub(crate) fn script_level(&self, hero: u32, at: Vec3) -> u32 {
        self.fight
            .script_level(hero, self.values.get(&sector_of(at)))
    }

    /// The level that a quest's reward makes its item at for the hero of level `hero` standing at
    /// `at`, by the levels of the sector there (`opensacred_rules::fight::Rules::reward_level`,
    /// #2872).
    pub(crate) fn reward_level(
        &self,
        hero: u32,
        at: Vec3,
        dice: &mut impl opensacred_rules::spawning::Dice,
    ) -> u32 {
        self.fight
            .reward_level(hero, self.values.get(&sector_of(at)), dice)
    }

    /// The levels of the sector at the place `at`, none for a sector without them, and the fight's
    /// rules that raise them by the difficulty, by which a container there holds its items' levels
    /// (`opensacred_rules::fight::Rules::contained_level`, #2858).
    pub(crate) fn levels_at(&self, at: Vec3) -> (Option<&spawning::SpawnValues>, &fight::Rules) {
        (self.values.get(&sector_of(at)), &self.fight)
    }

    /// The level that a container's gold is made for, for the hero of level `hero` standing at
    /// `at` (`opensacred_rules::fight::Rules::gold_level`, #2858).
    pub(crate) fn gold_level(&self, hero: u32, at: Vec3) -> u32 {
        self.fight.gold_level(hero, self.values.get(&sector_of(at)))
    }

    /// The level of a horse that a trader's stock makes again at the place `at` for the hero of
    /// level `hero`, of the roll `roll` (`opensacred_rules::fight::Rules::restock_level`,
    /// #2320).
    pub(crate) fn restock_level(&self, hero: u32, at: Vec3, roll: u32) -> u32 {
        self.fight
            .restock_level(hero, self.values.get(&sector_of(at)), roll)
    }

    /// The level of the sector `sector`, by which the hero's remark at an area's border weighs
    /// it (`0x622D70`): the mean of its `SpawnValues`' lowest and highest, 0 without them.
    pub fn level(&self, sector: (u32, u32)) -> u32 {
        self.values
            .get(&sector)
            .map_or(0, |values| (values.lowest + values.highest) / 2)
    }

    /// Reads the records of the scripts that ran, `tree` (`scripts::run`), the places that the
    /// tree's load knows, `loaded` (`scripts::Started::loaded_places`), the tree's preloaded
    /// `index` (`scripts::Started::index`, holding `StartCode` + `FunkCode` dialogues and
    /// `TriggerPatch` cells; `0x46F9B0`), and the tables, and what of them the hero's template's
    /// items `worn` are ([`Self::hero_holds`]), for the game of the seed `game`.
    pub fn read(
        shared: &sectors::Shared,
        (tree, loaded, index): (&Tree, &quests::Positions, &opensacred_data::luau::Index),
        worn: &[u32],
        (difficulty, game, texts): (
            opensacred_rules::drops::Difficulty,
            crate::seed::Game,
            &crate::lines::Texts,
        ),
    ) -> Result<Self> {
        let assets = &shared.assets;
        let tables = &shared.tables;
        let items: HashMap<u32, &Item> = tables.items()?.iter().map(|i| (i.slot, i)).collect();
        let creatures: &[Creature] = tables.creatures()?;
        let creature_by_id: HashMap<u32, &Creature> = creatures.iter().map(|c| (c.id, c)).collect();
        let shadowless: HashSet<u32> = creatures
            .iter()
            .filter(|c| c.flags & NO_SHADOW != 0)
            .map(|c| c.id)
            .collect();
        let record_flags: HashMap<u32, u8> = creatures.iter().map(|c| (c.id, c.flags)).collect();
        // Each creature's walk and run speeds (`+0x26`, `+0x28`, world units a second), with zero
        // entries filled from `DEFAULT_SPEEDS` (`0x4F75F0`; docs/re/spawning.md, "A type without
        // a record").
        let speeds: HashMap<u32, [u16; 2]> = creatures
            .iter()
            .map(|c| (c.id, opensacred_rules::fight::effective_speeds(c.speed)))
            .collect();
        let classes: HashMap<u32, u8> = creatures.iter().map(|c| (c.id, c.class)).collect();
        let bases: HashMap<u32, fight::Base> = creatures
            .iter()
            .map(|c| (c.id, fight::Base::of(c)))
            .collect();
        // The balance, from which the fills' factors and the health's (none where it is lacking).
        let balance = tables.balance().ok();
        // The templates of the items' values (`wpmod.bin`), none where they cannot be read.
        let modifiers: Vec<opensacred_data::tables::WeaponModifier> = tables
            .weapon_modifiers()
            .map(<[opensacred_data::tables::WeaponModifier]>::to_vec)
            .unwrap_or_default();
        let weapons = tables.weapons()?;
        // A weapon's kind, by its type, which is its item's slot (docs/02 §6.2).
        let kinds: HashMap<u32, u8> = weapons.iter().map(|w| (w.id, w.bytes_1c[2])).collect();
        let models = model_files(assets)?;
        let textures = texture_files(assets)?;
        let switches: Vec<opensacred_data::tables::ArmourSwitch> = tables
            .armour_switches()
            .map(<[opensacred_data::tables::ArmourSwitch]>::to_vec)
            .unwrap_or_default();
        let makers = Makers {
            assets: assets.clone(),
            switches,
            items: items
                .iter()
                .map(|(&slot, &item)| (slot, item.clone()))
                .collect(),
            kinds: kinds.clone(),
            parents: weapons.iter().map(|w| (w.id, w.parent)).collect(),
            resolved: Some(opensacred_rules::drops::resolve_item_slots(
                items.keys().copied(),
                weapons,
            )),
            models: models.clone(),
            textures: textures.clone(),
            speeds: speeds.clone(),
            classes: classes.clone(),
            bases: bases.clone(),
            record_flags: record_flags.clone(),
            shadowless: shadowless.clone(),
        };
        let records = start_records(tree);
        // The dialogues' table as the tree's load fills it from all `StartCode` + `FunkCode`
        // type-40 entries before any record runs (`0x46F9B0`, #5478, #6011).
        let (dialogues, mut icons) = if !index.dialogues.is_empty() {
            dialogues_from_index(&index.dialogues)
        } else {
            let all = all_records(tree);
            dialogue_table(&all)
        };
        // `loaded` holds every `StartCode` + `FunkCode` `DefPos` from the tree's load (`0x46F9B0`);
        // overlay executed `StartCode` `DefPos`es alone (not unexecuted `Sector*`/`Region*`
        // functions). When `loaded` is empty (a direct `Tree` without an `Index`), preload from
        // all `Tree` records first.
        let mut places: Places = loaded.clone();
        if loaded.places().next().is_none() {
            define_positions(&mut places, all_records(tree));
        }
        define_positions(&mut places, &tree.start);
        let targets = goto_targets(&records);
        // The NPCs' models' clips by their slots, each model read once.
        let mut model_slots: HashMap<String, motions::Slots> = HashMap::new();
        let mut headings = game.dice(0x48_2510);
        let (mut placements, made) = read_placements(
            tree,
            &records,
            (&places, &targets),
            &makers,
            (&mut model_slots, &mut headings),
        )?;
        let equips = set_states(&records, &made, &mut placements, &dialogues);
        makers.equip(equips, &mut placements, &mut model_slots)?;
        // The start's objects outside the 3 × 3 about its `StartPosition`, the sectors that no
        // `Enter` has marked yet (`+0x30` bit `0x800`): its effects of the types off the
        // persistent list there end at once (#3049). Its chests, barrels and the like there, which
        // its `CreateObj`s keep in the interpreter's list `+0x364` for their sectors' `Enter` to
        // make each time (`0x486AA7`, #2292), are placed as any other, the emptied ones by their
        // placements (#1380; docs/re/fight.md, "The containers that an `Enter` makes again").
        if let Some(((x, y), _)) = start_position(tree) {
            let side = u32::try_from(SIDE).unwrap_or(64);
            let start = (x / side, y / side);
            for placement in placements.iter_mut().filter(|p| p.object && p.started) {
                let kind = placement.creature.0;
                let effect = items.get(&kind).is_some_and(|item| category(item) == FX);
                placement.ended = opensacred_rules::particles::ends_at_start(
                    start,
                    placement.cell,
                    effect.then_some(kind),
                );
                if placement.ended {
                    bevy::log::debug!(
                        "npcs: the start's effect {kind} at {:?} ends at once, its sector not \
                         marked",
                        placement.cell
                    );
                }
            }
        }
        // What each creature type that has a model is made of, and what each type that the
        // sectors' fills make is placed as ([`template`]); types absent from `Creature.pak` use
        // `fight::recordless` (`0x586C00`, `0x4F75F0`, `0x43ADC0`; docs/re/spawning.md, "A type
        // without a record").
        let types: HashMap<u32, Kind> = items
            .values()
            .filter_map(|&item| {
                let model = models.get(&item.name.to_ascii_uppercase())?;
                let fallback;
                let creature = match creature_by_id.get(&item.slot) {
                    Some(&creature) => creature,
                    None => {
                        fallback = opensacred_rules::fight::recordless(item.slot);
                        &fallback
                    }
                };
                Some((
                    item.slot,
                    Kind {
                        model: model.clone(),
                        texture: match item.words_08[0] {
                            0 => None,
                            number => textures.get(&number).cloned(),
                        },
                        size: arrows::size(item.words_14[0]),
                        speed: opensacred_rules::fight::effective_speeds(creature.speed)
                            .map(f32::from),
                        class: creature.class,
                        base: bases
                            .get(&creature.id)
                            .copied()
                            .unwrap_or_else(|| fight::Base::of(creature)),
                        flags: creature.flags,
                        casts: !shadowless.contains(&creature.id),
                        woman: item.name.contains(WOMAN),
                        still: minds::is_still_category(category(item)),
                    },
                ))
            })
            .collect();
        let Sectors { values, fills } = sectors(tree);
        // Whole-box `FillRegion` records from `StartCode`, `Region<n>Init` and `Sector*` functions
        // (`0x47C610`), each running once over its entire rectangle without per-sector clipping.
        let mut region_fills: Vec<(FillTrigger, RegionFill)> = Vec::new();
        for record in &tree.start {
            if record.kind == FILL_REGION
                && let Body::Operands(ops) = &record.body
                && let Some(region_fill) = fill_region_of(ops, &places)
            {
                region_fills.push((FillTrigger::Start, region_fill));
            }
        }
        for function in tree.functions.iter().filter(|f| of_sectors(&f.name)) {
            let trigger = if let Some(region) = region_init(&function.name) {
                FillTrigger::Region(region)
            } else if let Some(sector) = sector_function(&function.name) {
                FillTrigger::Sector(sector)
            } else {
                continue;
            };
            for record in &function.records {
                if record.kind == FILL_REGION
                    && let Body::Operands(ops) = &record.body
                    && let Some(region_fill) = fill_region_of(ops, &places)
                {
                    region_fills.push((trigger, region_fill));
                }
            }
        }
        let mut templates: HashMap<u32, Placement> = HashMap::new();
        // The fills' types, the region fills' types, and the waters' crabs and fish
        // (`spawning::swimmers`).
        let swimmers = std::iter::once(spawning::CRAB).chain(spawning::FISH);
        for creature in fills
            .values()
            .flatten()
            .chain(region_fills.iter().map(|(_, r)| &r.fill))
            .flat_map(spawning::types)
            .chain(swimmers)
        {
            if templates.contains_key(&creature) {
                continue;
            }
            let Some(kind) = types.get(&creature) else {
                continue;
            };
            if !model_slots.contains_key(&kind.model) {
                let slots = motions::Slots::read(&assets.join(&kind.model))?;
                model_slots.insert(kind.model.clone(), slots);
            }
            templates.insert(
                creature,
                template(creature, kind, &model_slots[&kind.model]),
            );
        }
        // The scripts' pools, which `wea.bin`'s lists replace (#2651).
        let groups = tables.weapon_groups().ok();
        let pools = with_groups(pools(&records), groups);
        let mut type_names = HashMap::new();
        for name in tables.type_names()? {
            type_names.insert(name.kind, name.name.clone());
        }
        // Include every `Items.pak` slot (including recordless items, `0x55571A`) alongside pools,
        // `SWITCHED`, hero worn items, `Weapon.pak` records and armour switch variants, and mark
        // `_OGRE` via `0x43CED0` (`type_names` first, else `.grn`/`.GRN` model name in `1..TABLE`).
        let gear = build_gear(
            &items,
            weapons,
            &kinds,
            &makers.switches,
            (&models, &textures),
            &type_names,
            pools
                .values()
                .flatten()
                .chain(&opensacred_rules::minds::SWITCHED)
                .chain(worn)
                .chain(weapons.iter().map(|w| &w.id))
                .chain(
                    makers
                        .switches
                        .iter()
                        .flat_map(|entry| &entry.variants)
                        .map(|[_, v]| v),
                ),
        );
        let side = u32::try_from(SIDE)?;
        let mut by_sector: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (index, placement) in placements.iter().enumerate().filter(|(_, p)| !p.ended) {
            let (x, y) = placement.cell;
            by_sector
                .entry((x / side, y / side))
                .or_default()
                .push(index);
        }
        let states = trigger_states(&records);
        let locked: HashSet<String> = states
            .iter()
            .filter(|(_, (_, locked))| *locked)
            .map(|(name, _)| name.clone())
            .collect();
        let opened: HashSet<String> = states
            .iter()
            .filter(|(_, (open, _))| *open)
            .map(|(name, _)| name.clone())
            .collect();
        // The objects' names and their triggers, the last object of a name's (`0x48813B`
        // overwrites the map of names entry with the new object).
        let named: HashMap<String, String> = records
            .iter()
            .filter(|r| r.kind == CREATE_OBJ)
            .filter_map(|r| match &r.body {
                Body::Operands(ops) => {
                    let trigger = ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (TRIGGER, Value::Str(name)) => Some(name.to_ascii_lowercase()),
                        _ => None,
                    })?;
                    Some((unique_name_of(ops)?, trigger))
                }
                _ => None,
            })
            .collect();
        let mut registered: HashSet<String> = records
            .iter()
            .filter_map(|r| match &r.body {
                Body::Operands(ops) if r.kind == CREATE_TRIGGER => name_of(ops),
                Body::Operands(ops) if r.kind == CREATE_OBJ => {
                    ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (TRIGGER, Value::Str(name)) => Some(name.to_ascii_lowercase()),
                        _ => None,
                    })
                }
                _ => None,
            })
            .collect();
        registered.extend(named.values().cloned());
        reicon(&dialogues, &mut icons, set_icons(records.iter().copied()));
        // Preloaded `TriggerPatch` cells from all `StartCode` + `FunkCode` records (`0x46F9B0`,
        // `0xAB7820`, #6011).
        let mut loaded_patches: HashMap<String, Vec<Spot>> = HashMap::new();
        if !index.trigger_patches.is_empty() {
            for &(ref name, spot) in &index.trigger_patches {
                let spots = loaded_patches.entry(name.clone()).or_default();
                if !spots.contains(&spot) {
                    spots.push(spot);
                }
            }
        } else {
            let all = all_records(tree);
            for (name, spot) in all_trigger_patches(&all) {
                let spots = loaded_patches.entry(name).or_default();
                if !spots.contains(&spot) {
                    spots.push(spot);
                }
            }
        }
        let mut closed: HashMap<(u32, u32), Vec<(String, Spot)>> = HashMap::new();
        let mut triggers: HashMap<String, Vec<Spot>> = HashMap::new();
        let patch_sources = states
            .keys()
            .flat_map(|name| {
                loaded_patches
                    .get(name)
                    .into_iter()
                    .flatten()
                    .map(move |&spot| (name.clone(), spot))
            })
            .chain(trigger_cells(&records));
        for (name, (x, y, floor)) in patch_sources {
            let spots = triggers.entry(name.clone()).or_default();
            if spots.contains(&(x, y, floor)) {
                continue;
            }
            spots.push((x, y, floor));
            if let (Ok(cx), Ok(cy)) = (u32::try_from(x), u32::try_from(y)) {
                closed
                    .entry((cx / side, cy / side))
                    .or_default()
                    .push((name, (x, y, floor)));
            }
        }
        Ok(Self {
            placements,
            by_sector,
            closed,
            triggers,
            loaded_patches,
            opened,
            marked: HashSet::new(),
            locked,
            latching: HashSet::new(),
            latched: HashMap::new(),
            registered,
            named,
            pending_obj_states: HashMap::new(),
            makers,
            horses: balance
                .iter()
                .flat_map(|balance| balance.horse_data.iter().map(|row| (row.key, row.words)))
                .collect(),
            places,
            pending: Vec::new(),
            played: HashSet::new(),
            near: default_view_near(&shared.world),
            records: Vec::new(),
            taken: HashSet::new(),
            removed: HashSet::new(),
            emptied: HashSet::new(),
            laid: HashMap::new(),
            dialogues,
            icons,
            region_talks: region_talks(&records),
            values,
            fills,
            region_fills,
            region_fills_done: HashSet::new(),
            pending_fills: Vec::new(),
            region_fill_runs: 0,
            templates,
            types,
            classes,
            type_names,
            factors: factors(balance),
            respawns: respawns(balance),
            fight: fight::Rules::at(balance, tables.hero()?, difficulty),
            items: fight::Templates::new(&modifiers, weapons)
                .with_balance(balance)
                .with_items(tables.items()?),
            sockets: opensacred_rules::drops::Sockets::of(balance),
            rules: rules(tree, |id| texts.id(id).is_some()),
            pools,
            gear,
            slots: model_slots,
            hits: hit_fractions(tables),
            points: hit_points(tables),
            instruments: INSTRUMENTS
                .iter()
                .map(|&(slot, _)| {
                    let item = items.get(&slot)?;
                    let model = models.get(&item.name.to_ascii_uppercase())?.clone();
                    let texture = match item.words_08[0] {
                        0 => None,
                        number => textures.get(&number).cloned(),
                    };
                    Some((model, texture))
                })
                .collect(),
            arrows: ARROWS
                .into_iter()
                .filter_map(|kind| {
                    let item = items.get(&kind)?;
                    let model = models.get(&item.name.to_ascii_uppercase())?.clone();
                    let texture = match item.words_08[0] {
                        0 => None,
                        number => textures.get(&number).cloned(),
                    };
                    Some((kind, (model, texture, arrows::size(item.words_14[0]))))
                })
                .collect(),
            spawned: HashSet::new(),
            last_enter: None,
            kept: Kept::default(),
            queues: HashMap::new(),
            left: HashMap::new(),
            entered: HashMap::new(),
            waters: Vec::new(),
            drawn: HashSet::new(),
            riding: 0,
            start_hero: super::default_start_hero(),
            pending_start_hero: false,
            game,
            headings,
        })
    }

    /// What the hero holds and wears of `worn`, its template's items, as its values take them
    /// (`0x5796A0`): a weapon and a shield by the hands its items go in, as an NPC's ([`hands`],
    /// `0x546F80`, `0x54A660`), and the values of every item's record, held or worn
    /// (`fight::ItemValues::of_record`; #486), but those whose values do not count
    /// ([`Gear::counts`], #490).
    pub fn hero_holds(&self, worn: &[Worn]) -> fight::Holds {
        self.hero_holds_valued(worn, &[])
    }

    /// Whether an item of the type `item` in a hand lays an art's streak (`weapon_streaks`): a
    /// weapon or a cannon whose values count, not a cosmetic item (`0x426550`,
    /// `opensacred_rules::particles::streaks_on`).
    pub(crate) fn streaked(&self, item: u32) -> bool {
        self.gear.get(&item).is_some_and(|gear| {
            gear.counts && opensacred_rules::particles::streaks_on(gear.category)
        })
    }

    /// How a creature holds an item of the type `item` (`opensacred_rules::equipment::grip`): a
    /// weapon by its kind and its record's parent, else its own type; a shield in the left hand
    /// alone; none for another item.
    pub(crate) fn grip(&self, item: u32) -> Option<equipment::Grip> {
        let gear = self.gear.get(&item)?;
        let root = opensacred_rules::sets::grip_type(item, gear.parent);
        match gear.category {
            WEAPON => Some(equipment::grip(gear.kind.unwrap_or(0), root)),
            SHIELD => Some(equipment::Grip::default()),
            _ => None,
        }
    }

    /// The hand that an item of the type `item` goes into as a put-back puts a follower's own item
    /// back on (`opensacred_rules::equipment::first_hand`); none for an item of no hand.
    pub(crate) fn first_hand(&self, item: u32) -> Option<u8> {
        let gear = self.gear.get(&item)?;
        equipment::first_hand(gear.category, gear.kind.unwrap_or(0), item)
    }

    /// Whether a hireling of `arms` takes an item of the type `item` from the cursor through its
    /// portrait (`0x6D6B90`): a shield, or a weapon whose kind's first attack's slot its model
    /// has (`0x956F80`: 79 + 5 · kind for the kinds 0 to 12, 241 for 13, 139 for 14;
    /// `0x4117B0`).
    pub(crate) fn takes_through_portrait(&self, arms: &Arms, item: u32) -> bool {
        let Some(gear) = self.gear.get(&item) else {
            return false;
        };
        match gear.category {
            SHIELD => true,
            WEAPON => {
                let slot = match gear.kind.unwrap_or(0) {
                    kind @ 0..=12 => 79 + 5 * u16::from(kind),
                    13 => 241,
                    14 => 139,
                    _ => return false,
                };
                self.slots
                    .get(&arms.model)
                    .is_some_and(|slots| slots.slot(slot).is_some())
            }
            _ => false,
        }
    }

    /// As [`Self::hero_holds`], the item at each place of `worn` that `valued` gives values of
    /// taking those in place of its record's: an item that the item maker made, put into a weapon
    /// set (#1349).
    pub fn hero_holds_valued(
        &self,
        worn: &[Worn],
        valued: &[Option<fight::ItemValues>],
    ) -> fight::Holds {
        let holding = self.hero_holding(worn);
        let class = class_of(&holding);
        let values = |index: usize, worn: &Worn| fight::ItemValues {
            class: self.gear.get(&worn.item).map_or(0, |gear| gear.category),
            scale: self.items.scale(worn.item),
            ..valued
                .get(index)
                .copied()
                .flatten()
                .unwrap_or_else(|| fight::ItemValues::of_record(&worn.words))
        };
        let in_hands: Vec<(InHand, Option<fight::ItemValues>)> = holding
            .iter()
            .map(|&held| {
                let found = worn
                    .iter()
                    .enumerate()
                    .find(|(_, worn)| worn.item == held.item);
                (held, found.map(|(index, worn)| values(index, worn)))
            })
            .collect();
        fight::Holds {
            weapon: class != 0 || holding.iter().any(|held| held.hand == Hand::Right),
            shield: holding
                .iter()
                .any(|held| held.hand == Hand::Left && held.category == SHIELD),
            ranged: ranged_of(&holding),
            gun: holds_kind(&holding, &GUNS),
            items: worn
                .iter()
                .enumerate()
                .filter(|(_, worn)| self.gear.get(&worn.item).is_none_or(|gear| gear.counts))
                .map(|(index, worn)| values(index, worn))
                .collect(),
            hands: hands_of(&in_hands),
            wielded: wielded_of(&in_hands),
            sets: Default::default(),
            // On foot as it starts; `equipment::refit` seats it.
            mounted: false,
            class,
            two: two_weapons_of(&holding, class),
            // Worked out of their values; `equipment::refit` gives the worn items' (#3080).
            levels: Vec::new(),
            // The right button's, which `effects::refit_hero` sets.
            art: None,
        }
    }

    /// The items of `worn` that go in the hero's hands: those of a weapon set's halves, each in its
    /// half's hand, the half 0 the left and the half 1 the right (`0x6E1690`, #3964), so that a
    /// great axe or a hammer of the kind 3 goes in the left as a bow does; else its template's, as
    /// an NPC's go ([`hands`]).
    pub(super) fn hero_holding(&self, worn: &[Worn]) -> Vec<InHand> {
        let halves = in_halves(worn, &self.gear);
        if !halves.is_empty() {
            return halves;
        }
        InHand::of(worn.iter().filter_map(|worn| {
            let gear = self.gear.get(&worn.item)?;
            Some((worn.item, gear.category, gear.kind))
        }))
    }

    /// The types of the items of `worn`, the hero's template's, in its left hand and its right:
    /// the halves 0 and 1 of its first weapon set, as the templates keep them (docs/02 §9, #1347).
    pub fn hero_hands(&self, worn: &[Worn]) -> [Option<u32>; 2] {
        let holding = self.hero_holding(worn);
        let in_hand = |hand| {
            holding
                .iter()
                .find(|held| held.hand == hand)
                .map(|held| held.item)
        };
        [in_hand(Hand::Left), in_hand(Hand::Right)]
    }

    /// The items of `worn`, the hero's template's, but those in its hands: what it wears while
    /// its hands' items are put away (the Seraphim's 1018, `arsenal`).
    pub fn hero_put_away(&self, worn: &[Worn]) -> Vec<Worn> {
        let in_hands: Vec<u32> = self
            .hero_holding(worn)
            .iter()
            .map(|held| held.item)
            .collect();
        worn.iter()
            .filter(|worn| !in_hands.contains(&worn.item))
            .cloned()
            .collect()
    }

    /// What the hero holds of `worn`, its template's items, for its weapons' sounds
    /// ([`Self::armed`]).
    pub fn hero_armed(&self, worn: &[Worn]) -> crate::sfx::Armed {
        self.armed(&self.hero_holding(worn))
    }

    /// The item of `worn`, its template's items, that the hero's hurled blades strike with
    /// (`0x5038F0`): the one in its right hand, else the one in its left, and its size.
    pub fn hero_blade(&self, worn: &[Worn]) -> Option<crate::making::Blade> {
        let holding = self.hero_holding(worn);
        let held = holding
            .iter()
            .find(|held| held.hand == Hand::Right)
            .or_else(|| holding.iter().find(|held| held.hand == Hand::Left))?;
        Some(crate::making::Blade {
            right: held.hand == Hand::Right,
            size: self.gear.get(&held.item)?.size,
        })
    }

    /// What the items `holding` give for a striker's weapons' sounds: the class of what it holds
    /// and the sound profile of the weapon in its right hand, else of the one in its left that is
    /// no shield, none for bare hands.
    pub(super) fn armed(&self, holding: &[InHand]) -> crate::sfx::Armed {
        let weapon = holding
            .iter()
            .find(|held| held.hand == Hand::Right)
            .or_else(|| {
                holding
                    .iter()
                    .find(|held| held.hand == Hand::Left && held.category != SHIELD)
            })
            .map(|held| {
                (
                    held.item,
                    self.gear.get(&held.item).map_or(0, |gear| gear.sound),
                )
            });
        crate::sfx::Armed {
            class: class_of(holding),
            weapon: weapon.map(|(_, sound)| sound),
            kind: weapon.map(|(kind, _)| kind),
            // A gun in the right hand, which the shot's maker asks (`0x4DCB80`, #1963).
            gun: holding.iter().any(|held| {
                held.hand == Hand::Right
                    && held.category == WEAPON
                    && held.kind.is_some_and(|kind| GUNS.contains(&kind))
            }),
        }
    }

    /// The sound profile and item type of `item` when it is a weapon (`items.pak` category
    /// [`WEAPON`]), none for non-weapons such as hurled shields (`dynamic_cast<cWeapon3D>`,
    /// `0x56B32F`, `0x56B5F8`).
    pub(crate) fn weapon_sound(&self, item: u32) -> Option<(u32, u32)> {
        let gear = self.gear.get(&item)?;
        (gear.category == WEAPON).then_some((gear.sound, item))
    }

    /// The class of what the hero holds of `worn`, its template's items ([`class_of`]), by which
    /// it picks its clips, and the models of those in its hands (#488) and of those it wears on
    /// its skeleton (#1131).
    pub fn hero_gear(&self, worn: &[Worn]) -> (u8, Vec<Held>) {
        let holding = self.hero_holding(worn);
        let mut held: Vec<Held> = holding
            .iter()
            .filter_map(|held| {
                let gear = self.gear.get(&held.item)?;
                Some(Held {
                    item: held.item,
                    model: gear.model.clone()?,
                    texture: gear.texture.clone(),
                    hand: held.hand,
                    mount: Mount::held(held.item, gear.parent, held.category),
                    slot: None,
                })
            })
            .collect();
        held.extend(worn_gear(&self.gear, worn, &holding));
        (class_of(&holding), held)
    }

    /// The model, the texture and the size of the item of type `item` in a hand, if it has a
    /// model (a thrown dagger's, #2575).
    pub fn held_model(&self, item: u32) -> Option<(&str, Option<&str>, f32)> {
        let gear = self.gear.get(&item)?;
        Some((gear.model.as_deref()?, gear.texture.as_deref(), gear.size))
    }

    /// The model and texture of the arrows of type `kind`, relative to the asset directory, and
    /// their size, where their model was converted.
    pub fn arrow(&self, kind: u32) -> Option<(&str, Option<&str>, f32)> {
        self.arrows
            .get(&kind)
            .map(|(model, texture, size)| (model.as_str(), texture.as_deref(), *size))
    }

    /// The NPCs and the objects to place, and the cells of the closed triggers.
    pub fn counts(&self) -> (usize, usize, usize) {
        let objects = self.placements.iter().filter(|p| p.object).count();
        let closed = self
            .closed
            .values()
            .flatten()
            .filter(|(name, _)| !self.opened.contains(name))
            .count();
        (self.placements.len() - objects, objects, closed)
    }
}

/// Builds the start-time `CreateNPC` and `CreateObj` placements from `records` of `tree`.
///
/// Outside `Sector*Init` (`+0x13 == 0`, `0x4830EC`) and `Sector*Enter`, a duplicate named
/// `CreateNPC` teleports the existing placement (`0x4830E4`) rather than spawning a second copy;
/// `Sector*Init` records skip duplicate reuse (`0x4830EC`) while still registering their name,
/// and `CreateObj` keeps all placements without destroying older objects (`0x485ED3`–`0x4860E7`).
pub(super) fn read_placements(
    tree: &Tree,
    records: &[&Record],
    (places, targets): (&Places, &HashMap<String, (Spot, bool)>),
    makers: &Makers,
    (model_slots, headings): (&mut HashMap<String, motions::Slots>, &mut spawning::Rng),
) -> Result<(Vec<Placement>, HashMap<*const Record, usize>)> {
    // The records of the sectors' and the regions' functions, which the start does not run,
    // and those of the sectors' `Enter` functions, whose creatures step otherwise.
    let in_sectors: HashSet<*const Record> = tree
        .functions
        .iter()
        .filter(|f| of_sectors(&f.name))
        .flat_map(|f| &f.records)
        .map(std::ptr::from_ref)
        .collect();
    let enter: HashSet<*const Record> = tree
        .functions
        .iter()
        .filter(|f| f.name.ends_with("Enter") && sector_function(&f.name).is_some())
        .flat_map(|f| &f.records)
        .map(std::ptr::from_ref)
        .collect();
    // The records of the sectors' `Init` functions (`+0x13`, `0x4830EC`), which skip
    // duplicate-name `CreateNPC` reuse; regions' `Init`s run with `+0x13 == 0`.
    let sector_init: HashSet<*const Record> = tree
        .functions
        .iter()
        .filter(|f| f.name.ends_with("Init") && sector_function(&f.name).is_some())
        .flat_map(|f| &f.records)
        .map(std::ptr::from_ref)
        .collect();
    // The new game's first walk about the world's default view (`0x60DB60`, `0x62A5C0`;
    // `explored::DEFAULT_VIEW`, `(32..=34, 38..=40)`) runs those sectors' `Init` functions at
    // hero level 1 and survival 0, so their `CreateNPC` placements start made at those levels.
    let default_view = opensacred_rules::explored::DEFAULT_VIEW;
    let default_view_init: HashSet<*const Record> = tree
        .functions
        .iter()
        .filter(|f| {
            f.name.ends_with("Init")
                && sector_function(&f.name).is_some_and(|(sx, sy)| {
                    sx.abs_diff(u32::from(default_view.0)) <= 1
                        && sy.abs_diff(u32::from(default_view.1)) <= 1
                })
        })
        .flat_map(|f| &f.records)
        .map(std::ptr::from_ref)
        .collect();
    // The records of the regions' `Init`s, by their regions.
    let regions: HashMap<*const Record, u16> = tree
        .functions
        .iter()
        .filter_map(|f| Some((region_init(&f.name)?, f)))
        .flat_map(|(region, f)| {
            f.records
                .iter()
                .map(move |r| (std::ptr::from_ref(r), region))
        })
        .collect();
    let mut placements: Vec<Placement> = Vec::new();
    // The placement that each record made, by the record.
    let mut made: HashMap<*const Record, usize> = HashMap::new();
    // Active named non-`Enter` NPCs in record order: a duplicate `CreateNPC` outside
    // `Sector*Init` (`+0x13 == 0`) teleports the existing creature (`0x4830E4`, `0x4830EC`),
    // while `DelNPC` clears the name.
    let mut active_npcs: HashMap<String, usize> = HashMap::new();
    for record in records {
        let Body::Operands(ops) = &record.body else {
            continue;
        };
        if record.kind == DEL_NPC {
            if let Some((name, _)) = deleted(ops) {
                active_npcs.remove(&name);
            }
            continue;
        }
        if record.kind != CREATE_NPC && record.kind != CREATE_OBJ {
            continue;
        }
        let origin = Origin {
            enter: enter.contains(&std::ptr::from_ref(*record)),
            sector_init: sector_init.contains(&std::ptr::from_ref(*record)),
            started: !in_sectors.contains(&std::ptr::from_ref(*record))
                || (record.kind == CREATE_NPC
                    && default_view_init.contains(&std::ptr::from_ref(*record))),
            region: regions.get(&std::ptr::from_ref(*record)).copied(),
        };
        let Some(placement) = makers.placement(
            record,
            ops,
            origin,
            (places, targets),
            (model_slots, headings),
        )?
        else {
            continue;
        };
        if record.kind == CREATE_NPC
            && !origin.enter
            && !origin.sector_init
            && let Some(ref name) = placement.name
            && let Some(&prev) = active_npcs.get(name)
        {
            bevy::log::warn!(
                "npcs: CreateNPC duplicate name {name}, teleporting existing placement to {:?}",
                placement.cell
            );
            placements[prev].cell = placement.cell;
            placements[prev].layer = placement.layer;
            made.insert(std::ptr::from_ref(*record), prev);
            continue;
        }
        let index = placements.len();
        if record.kind == CREATE_NPC
            && !origin.enter
            && let Some(ref name) = placement.name
        {
            active_npcs.insert(name.clone(), index);
        }
        placements.push(placement);
        made.insert(std::ptr::from_ref(*record), index);
    }
    Ok((placements, made))
}

/// The regions entered during a new game's first walk about the world's default view
/// (`opensacred_rules::explored::DEFAULT_VIEW`, `(32..=34, 38..=40)`; `0x60DB60`, `0x62A5C0`;
/// docs/re/spawning.md, "The sectors' functions"), each seeded at hero level 1 and survival 0.
pub(super) fn default_view_near(
    world: &opensacred_data::world::World,
) -> HashMap<u16, (u32, fight::Played)> {
    let view = opensacred_rules::explored::DEFAULT_VIEW;
    let mut near = HashMap::new();
    for entry in &world.sectors {
        if entry.x.abs_diff(u32::from(view.0)) <= 1 && entry.y.abs_diff(u32::from(view.1)) <= 1 {
            near.entry(quests::region(entry.area))
                .or_insert((fight::HERO_LEVEL, fight::Played::default()));
        }
    }
    near
}
