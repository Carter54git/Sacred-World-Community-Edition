//! What the scripts' records are placed with ([`Makers`]): the textures' and models' files
//! ([`texture_files`], [`model_files`]), each record's placement, arming and equipping
//! ([`Makers::placement`], [`Makers::arming`]), a weapon that its model cannot shoot chosen anew
//! ([`Armoury`], [`shootable`]), and what a save keeps of the scripts' placements ([`Saved`]).

use super::*;

/// The texture of every `texture.pak` record (`textures/texture/NNNNN-name.ktx2`), by its number,
/// and of every `texture03.pak` record by `TEXTURE03_BASE` and its number, relative to the asset
/// directory.
pub fn texture_files(assets: &Path) -> Result<HashMap<u32, String>> {
    let mut files = HashMap::new();
    // `texture03.pak`'s after `texture.pak`'s, in the client's one numbering (#1152).
    for (dir, base) in [
        ("texture", 0),
        ("texture03", opensacred_data::texture::TEXTURE03_BASE),
    ] {
        let Ok(entries) = crate::files::read_dir(assets.join("textures").join(dir)) else {
            continue;
        };
        for entry in entries {
            let name = entry
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if let Some(number) = name
                .split_once('-')
                .and_then(|(number, _)| number.parse::<u32>().ok())
                && name.ends_with(&format!(".{}", opensacred_data::texture::EXTENSION))
            {
                files.insert(base + number, format!("textures/{dir}/{name}"));
            }
        }
    }
    Ok(files)
}

/// The `.glb` of every model, by its upper-case `.GRN` name.
pub fn model_files(assets: &Path) -> Result<HashMap<String, String>> {
    let mut files = HashMap::new();
    for dir in ["models", "models03"] {
        let path = assets.join("models").join(dir);
        let Ok(entries) = crate::files::read_dir(&path) else {
            continue;
        };
        for entry in entries {
            let name = entry
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let Some(stem) = name.strip_suffix(".glb") else {
                continue;
            };
            let Some((_, grn)) = stem.split_once('-') else {
                continue;
            };
            files
                .entry(format!("{}.GRN", grn.to_ascii_uppercase()))
                .or_insert(format!("models/{dir}/{name}"));
        }
    }
    Ok(files)
}

/// What the scripts' records are placed with, at the load and during the play ([`Npcs::read`],
/// [`Npcs::add`]): the asset directory, the items by slot, the weapons' kinds and parents, the
/// models and the textures, and each creature type's speeds, class, fight values, flags and
/// shadow.
pub(super) struct Makers {
    pub(super) assets: std::path::PathBuf,
    /// The armour switch's groups (`bin/Rust.bin`, `armour_switches.ron`; `0x43CA20`), none
    /// from assets made before them.
    pub(super) switches: Vec<opensacred_data::tables::ArmourSwitch>,
    pub(super) items: HashMap<u32, Item>,
    pub(super) kinds: HashMap<u32, u8>,
    /// Each `Weapon.pak` type's parent (`+0x24`), 0 for none.
    pub(super) parents: HashMap<u32, u32>,
    /// Each item type's resolved `Items.pak` slot from `Weapon.pak` load-order copy
    /// (`opensacred_rules::drops::resolve_item_slots`, `0x4257A0`); populated by `Npcs::read`,
    /// `None` in synthetic test fixtures without a `Weapon.pak` table.
    pub(super) resolved: Option<HashMap<u32, u32>>,
    pub(super) models: HashMap<String, String>,
    pub(super) textures: HashMap<u32, String>,
    pub(super) speeds: HashMap<u32, [u16; 2]>,
    pub(super) classes: HashMap<u32, u8>,
    pub(super) bases: HashMap<u32, fight::Base>,
    pub(super) record_flags: HashMap<u32, u8>,
    pub(super) shadowless: HashSet<u32>,
}

/// The places that the scripts' `DefPos`s name, shared with `opensacred_rules::quests::Positions`
/// (`0x478780`, #2442).
pub(super) type Places = quests::Positions;

/// What the play's records placed ([`Npcs::add`]): how many creatures and objects, and the
/// `RegionChange`s that the creatures in the world take ([`region_changes`]).
pub struct Added {
    pub placed: usize,
    pub changes: Vec<quests::AreaChange>,
    /// Each placement made, by the position of its record among the records and its index, by
    /// which a later `DelNPC` of the same run takes only those made before it ([`Npcs::regroup`]).
    pub born: Vec<(usize, usize)>,
    /// The items that the creatures of earlier records held before the records' `EquipNPC`s and
    /// after them, by their placements' indices ([`Npcs::equip_made`]), for those in the world
    /// (#2756).
    pub equipped: Vec<Equipped>,
    /// The placements of the items that go straight into the hero's backpack ([`TO_PACK`],
    /// #3543), which the play's run gives and a load's does not.
    pub into_pack: Vec<usize>,
    /// The triggers that the records' `CreateTrigger`s made, each with whether it is open
    /// ([`Npcs::add_triggers`], #3867), whose cells the play's run opens or closes at once, as a
    /// load's sectors close them as they come in.
    pub triggers: Vec<(String, bool)>,
    /// Existing in-world creatures teleported by a duplicate-name `CreateNPC` (`0x4830E4`):
    /// each creature's lower-cased script name, target cell and target layer.
    pub teleported: Vec<(String, (u32, u32), i32)>,
}

/// The creature type whose `0x08` hostility `CreateNPC` clears at [`PEACEFUL_CREATURE_CELL`] on
/// [`PEACEFUL_CREATURE_LAYER`] (`0x482DA2`).
const PEACEFUL_CREATURE_TYPE: u32 = 86;
/// The global cell of the creature whose `0x08` hostility `CreateNPC` clears (`0x482DA2`).
const PEACEFUL_CREATURE_CELL: (u32, u32) = (3275, 4108);
/// The layer of the creature whose `0x08` hostility `CreateNPC` clears (`0x482DA2`).
const PEACEFUL_CREATURE_LAYER: i32 = 2;

/// A placement's index and the items its creature held before a run's `EquipNPC`s and after them
/// ([`Npcs::equip_made`], #2756).
pub type Equipped = (usize, Vec<u32>, Vec<u32>);

/// What the play changed of the scripts' placements and triggers, as a save keeps it (#1958):
/// the play's records of the world in the batches that [`script_records`] placed, in order, which
/// a load places again ([`Npcs::resume`]); the triggers open, those a hero turned and those
/// locked; the placements of the items taken and of the containers emptied, and the levels that
/// the lying items were made at (#1125).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
// Named apart from another saved type of its name, which the saves' layout test traces by
// name (#2306); RON writes no struct names.
#[serde(rename = "SavedPlacements")]
pub struct Saved {
    pub records: Vec<Vec<Record>>,
    #[serde(serialize_with = "crate::saves::sorted::set")]
    pub opened: HashSet<String>,
    #[serde(serialize_with = "crate::saves::sorted::set")]
    pub marked: HashSet<String>,
    #[serde(serialize_with = "crate::saves::sorted::set")]
    pub locked: HashSet<String>,
    #[serde(default, serialize_with = "crate::saves::sorted::set")]
    pub latching: HashSet<String>,
    #[serde(with = "crate::saves::fixed::sorted_set")]
    pub taken: HashSet<usize>,
    #[serde(with = "crate::saves::fixed::sorted_set")]
    pub emptied: HashSet<usize>,
    #[serde(with = "crate::saves::fixed::sorted_map")]
    pub laid: HashMap<usize, u32>,
    /// The hero's level and survival counter as each region first came near ([`Npcs::near`]),
    /// none in a save that kept none.
    #[serde(default, serialize_with = "crate::saves::sorted::map")]
    pub near: HashMap<u16, (u32, fight::Played)>,
    /// Indices of start/init `FillRegion` records (`0x47C610`) that have already run
    /// ([`Npcs::region_fills_done`]), none in a save that kept none.
    #[serde(default, with = "crate::saves::fixed::sorted_set")]
    pub region_fills_done: HashSet<usize>,
    /// The hero's starting `(level, played, riding)` when the game began (`0x60DB60` →
    /// `0x6058A0` before `0x46F9B0`), `None` in saves before it (meaning level 1, survival 0,
    /// riding 0).
    #[serde(default)]
    pub start_hero: Option<(u32, fight::Played, u32)>,
}

/// Where a record ran: in a sector's `Enter`, whose creatures and objects are made again at each
/// coming, in a sector's `Init` (`+0x13`, `0x4830EC`), in the start, whose creatures take their
/// levels as the game starts, and in a region's `Init`, whose creatures take theirs as the region
/// first comes near ([`Placement::region`]).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Origin {
    pub(super) enter: bool,
    pub(super) sector_init: bool,
    pub(super) started: bool,
    pub(super) region: Option<u16>,
}

impl Makers {
    /// The placement of the `CreateNPC` or `CreateObj` `record` of the operands `ops`, run where
    /// `origin` tells: its position by the places `named` and the walks' targets `targets`, its
    /// model's clips read into `model_slots`; none where it names no creature, no cell, or a type
    /// without an item or a model.
    pub(super) fn placement(
        &self,
        record: &Record,
        ops: &[opensacred_data::netscript::Operand],
        origin: Origin,
        (named, targets): (&Places, &HashMap<String, (Spot, bool)>),
        (model_slots, headings): (&mut HashMap<String, motions::Slots>, &mut spawning::Rng),
    ) -> Result<Option<Placement>> {
        let mut items_named = ops.iter().filter_map(|o| match (o.tag, &o.value) {
            (0x02, Value::I32(v)) => u32::try_from(*v).ok(),
            _ => None,
        });
        let creature = items_named.next();
        let items: Vec<u32> = if record.kind == CREATE_NPC {
            items_named.collect()
        } else {
            Vec::new()
        };
        let arming = self.arming(&items, creature.unwrap_or(0));
        // An NPC sent somewhere at the start runs or walks there from where it was made.
        let target = unique_name_of(ops).and_then(|name| targets.get(&name).copied());
        let (cell, spread) = match position(ops, named) {
            Some((cell, radius)) => (Some(cell), radius),
            None => (
                target.map(|(spot, _)| spot).or_else(|| {
                    (record.kind == CREATE_OBJ)
                        .then(|| world_cell(ops))
                        .flatten()
                }),
                0,
            ),
        };
        let heading = ops.iter().find_map(|o| match (o.tag, &o.value) {
            (0x03, Value::U16(v)) => Some(f32::from(*v)),
            _ => None,
        });
        let (Some(creature), Some((x, y, layer))) = (creature, cell) else {
            return Ok(None);
        };
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return Ok(None);
        };
        let Some(item) = self.items.get(&creature) else {
            return Ok(None);
        };
        // An FX object's height, which its record's `CreateObj` gives, else 0.
        let fx_height = ops
            .iter()
            .find_map(|o| match (o.tag, &o.value) {
                (FX_HEIGHT, Value::I32(h)) => i16::try_from(*h).ok().map(f32::from),
                _ => None,
            })
            .unwrap_or(0.0);
        // A fire of the FX objects, which has no model: its variant and its height.
        let fx = (record.kind == CREATE_OBJ && category(item) == FX)
            .then(|| opensacred_rules::particles::fire_variant(creature))
            .flatten()
            .map(|variant| (variant, fx_height, item.flags() & LIST_4 != 0));
        // An element stone or a stargate of the FX objects, which loops its sound and has no
        // model of its item's.
        let fx_loop = (record.kind == CREATE_OBJ && category(item) == FX)
            .then(|| crate::fx_loops::sound_of(creature).map(|sound| (sound, creature)))
            .flatten();
        // A big demon's summoning of the FX objects, which has no model: its variant, the
        // record's `0x03` (`0x489FBA`), and its height.
        let summon = (record.kind == CREATE_OBJ
            && category(item) == FX
            && creature == DEMON_SUMMON)
            .then(|| {
                let variant = ops.iter().find_map(|o| match (o.tag, &o.value) {
                    (0x03, Value::U16(v)) => u8::try_from(*v).ok(),
                    _ => None,
                });
                (variant.unwrap_or(0), fx_height)
            });
        // A magic bar or barrier, or a bubble prison, of the FX objects, which has no model: its
        // type and its height.
        let prison = (record.kind == CREATE_OBJ
            && category(item) == FX
            && [MAGIC_PRISON, BUBBLE_PRISON].contains(&creature))
        .then_some((creature, fx_height));
        // A dwarves' magic of the FX objects, which has no model: its variant and its height.
        let dwarf_magic = (record.kind == CREATE_OBJ && category(item) == FX)
            .then(|| DWARF_MAGICS.iter().position(|&kind| kind == creature))
            .flatten()
            .map(|k| (u8::try_from(k + 1).unwrap_or(1), fx_height));
        // An element of the forge's ritual of the FX objects: its variant and its height.
        let forge = (record.kind == CREATE_OBJ
            && category(item) == FX
            && opensacred_rules::particles::FORGE_ELEMENTS.contains(&creature))
        .then(|| {
            let first = *opensacred_rules::particles::FORGE_ELEMENTS.start();
            let variant = u8::try_from(creature - first).unwrap_or(0);
            (variant, fx_height)
        });
        // A trap or a hell gate of the scripts of the FX objects, which has no model: its type and
        // its height.
        let scripted = (record.kind == CREATE_OBJ
            && category(item) == FX
            && ([script_traps::FIELD, script_traps::FENCES].contains(&creature)
                || crate::hell_gates::Gate::is(creature)
                || crate::underworld_glyphs::Underworld::is(creature)
                || creature == opensacred_rules::shaddar::SLAVE
                || creature == opensacred_rules::zhadum::ZHADUM
                || creature == opensacred_rules::particles::BIG_DEMON_ILLUSION))
            .then_some((creature, fx_height));
        // A piece of the scripts' Pong of the FX objects, which has no model: its height.
        let pong = (record.kind == CREATE_OBJ && category(item) == FX)
            .then(|| crate::pong::Piece::of(creature))
            .flatten()
            .map(|piece| (piece, fx_height));
        let empty = String::new();
        let Some(model) = self
            .models
            .get(&item.name.to_ascii_uppercase())
            .or((fx.is_some()
                || fx_loop.is_some()
                || summon.is_some()
                || prison.is_some()
                || dwarf_magic.is_some()
                || forge.is_some()
                || scripted.is_some()
                || pong.is_some())
            .then_some(&empty))
        else {
            return Ok(None);
        };
        let texture = match item.words_08[0] {
            0 => None,
            number => self.textures.get(&number).cloned(),
        };
        // An NPC's clips standing and walking, by the class of what it holds; walk/run speeds
        // adjusted where `0x5467A0` falls back between gaits.
        let clips = if record.kind == CREATE_NPC {
            if !model_slots.contains_key(model) {
                let slots = motions::Slots::read(&self.assets.join(model))?;
                model_slots.insert(model.clone(), slots);
            }
            let slots = &model_slots[model];
            ClipNames::of(slots, arming.class)
        } else {
            ClipNames::default()
        };
        let base_speeds = opensacred_rules::fight::effective_speeds(
            self.speeds
                .get(&creature)
                .copied()
                .unwrap_or(opensacred_rules::fight::DEFAULT_SPEEDS),
        );
        let [walking, running] = base_speeds;
        let [eff_walking, eff_running] = clips.clone().of_creature(creature).speeds(base_speeds);
        let walk_floor = target.map_or(0, |((.., layer), _)| usize::try_from(layer).unwrap_or(0));
        let walk_strolls = target.is_some_and(|(_, strolls)| strolls);
        let walk = target
            .filter(|_| record.kind == CREATE_NPC)
            .and_then(|((tx, ty, _), _)| Some((u32::try_from(tx).ok()?, u32::try_from(ty).ok()?)))
            .filter(|&to| to != (x, y))
            .map(|to| {
                let speed = if walk_strolls {
                    eff_walking
                } else {
                    eff_running
                };
                (to, f32::from(speed))
            });
        let tag = if record.kind == CREATE_NPC {
            level_tag(ops)
        } else {
            0
        };
        // Its flags word and its side by its operand-less tags: its mode, and whether it is
        // hostile or peaceful (`0x08`, `0x0E`; #580).
        let markers = || {
            ops.iter()
                .filter(|o| matches!(o.value, Value::Marker))
                .map(|o| o.tag)
        };
        // A sight function sets its bit with its entry (`0x4839E2`, #2475).
        let sights = record.kind == CREATE_NPC && ops.iter().any(|op| op.tag == ON_SIGHT);
        let word = crowd::flags_word(markers()) | if sights { minds::SIGHT } else { 0 };
        let class = self
            .classes
            .get(&creature)
            .copied()
            .unwrap_or_else(|| opensacred_rules::fight::recordless_class(creature));
        let mut hostility = minds::created_hostility(markers());
        // `CreateNPC` clears `0x08` on creature 86 at `(3275, 4108)` on layer 2 (`0x482DA2`).
        if record.kind == CREATE_NPC
            && creature == PEACEFUL_CREATURE_TYPE
            && (x, y) == PEACEFUL_CREATURE_CELL
            && layer == PEACEFUL_CREATURE_LAYER
            && hostility == Some(true)
        {
            hostility = None;
        }
        let side = minds::created_side(class, creature, word, hostility);
        let trades = if record.kind == CREATE_NPC {
            markers().fold(0, |trades, tag| trades | trade(tag))
        } else {
            0
        };
        // A `CreateNPC`'s last spell, or its mark cleared.
        let given = (record.kind == CREATE_NPC)
            .then(|| {
                ops.iter().rev().find_map(|o| match (o.tag, &o.value) {
                    (ART, Value::Str(name)) => Some(created_spell(script_spell(name))),
                    _ => None,
                })
            })
            .flatten();
        Ok(Some(Placement {
            born: None,
            model: model.clone(),
            woman: item.name.contains(WOMAN),
            still: record.kind == CREATE_NPC && minds::is_still_category(category(item)),
            horse_class: if record.kind == CREATE_NPC {
                horse_class(ops)
            } else {
                0
            },
            stock: (record.kind == CREATE_NPC).then(|| stock_of(ops)).flatten(),
            rides: false,
            bronze_arms: false,
            fill_items_level: None,
            keep_items: record.kind == CREATE_NPC && ops.iter().any(|op| op.tag == KEEP_ITEMS),
            cell: (x, y),
            drawn: if record.kind == CREATE_OBJ {
                drawn_at(ops)
            } else {
                None
            },
            home: None,
            home_layer: 0,
            butterflies: None,
            walk,
            walk_floor,
            walk_strolls,
            speed: [walking, running].map(f32::from),
            class,
            base: self
                .bases
                .get(&creature)
                .copied()
                .unwrap_or_else(|| fight::Base::of(&opensacred_rules::fight::recordless(creature))),
            held: arming.class,
            ranged: arming.ranged,
            size: arrows::size(item.words_14[0]),
            made: (origin.enter, true),
            started: origin.started,
            region: origin.region,
            ended: false,
            dialogue: record.kind == CREATE_NPC
                && ops.iter().any(|o| {
                    o.tag == DIALOGUE || (o.tag == STAMPED && matches!(o.value, Value::Marker))
                }),
            trades,
            kept: record.kind == CREATE_NPC && ops.iter().any(|o| KEEPS.contains(&o.tag)),
            hire: (record.kind == CREATE_NPC)
                .then(|| hire_of(ops))
                .flatten()
                .filter(|&hire| hire != crate::followers::Hire::LetsGo),
            group: if record.kind == CREATE_NPC {
                script_group(ops)
            } else {
                None
            },
            heading: facing_degrees(record.kind == CREATE_OBJ, heading, item.angle(), headings),
            object: record.kind == CREATE_OBJ,
            casts: if record.kind == CREATE_OBJ {
                category(item) == CHEST
            } else {
                !self.shadowless.contains(&creature)
            },
            blocks: record.kind == CREATE_OBJ && category(item) == CHEST,
            door: record.kind == CREATE_OBJ && category(item) == DOOR,
            special: record.kind == CREATE_OBJ && category(item) == SPECIAL && !takeable(item),
            fx,
            fx_loop,
            fx_loop_height: fx_loop.map_or(0.0, |_| fx_height),
            summon,
            prison,
            dwarf_magic,
            forge,
            scripted,
            pong,
            trigger: (record.kind == CREATE_OBJ && [DOOR, CHEST].contains(&category(item)))
                .then(|| {
                    ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (TRIGGER, Value::Str(name)) => Some(name.to_ascii_lowercase()),
                        _ => None,
                    })
                })
                .flatten(),
            creature: (
                creature,
                self.record_flags
                    .get(&creature)
                    .copied()
                    .unwrap_or_default(),
                word,
            ),
            side,
            rises: record.kind == CREATE_NPC && rises_of(ops) == Some(true),
            listed: record.kind == CREATE_NPC && rises_of(ops) == Some(false),
            hostility,
            emerges: record.kind == CREATE_NPC && markers().any(|tag| tag == EMERGES),
            called: None,
            sinks: record.kind == CREATE_OBJ
                && category(item) != CHEST
                && (category(item) == SINKING || self.kinds.contains_key(&creature)),
            vision: record.kind == CREATE_NPC && ops.iter().any(|op| op.tag == VISION),
            texture,
            layer,
            spread,
            by_rules: None,
            ruled: RuledItems::default(),
            items,
            equipment: arming.equipment,
            holding: arming.holding,
            worn: arming.worn,
            rank: fight::Rank::of_tag(tag),
            tag,
            clips,
            plain: false,
            name: unique_name_of(ops),
            health_share: None,
            talk: (record.kind == CREATE_NPC)
                .then(|| {
                    ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (DIALOGUE, Value::Str(name)) => Some(name.clone()),
                        _ => None,
                    })
                })
                .flatten(),
            on_death: if record.kind == CREATE_NPC {
                death_functions(ops)
            } else {
                DeathFunctions::default()
            },
            key: (record.kind == CREATE_OBJ)
                .then(|| unique_name_of(ops))
                .flatten(),
            lies: record.kind == CREATE_OBJ
                && takeable(item)
                && !ops.iter().any(|o| o.tag == QUEST_ITEM),
            to_pack: record.kind == CREATE_OBJ && ops.iter().any(|o| o.tag == TO_PACK),
            taking: (record.kind == CREATE_OBJ)
                .then(|| {
                    ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (ON_TAKE, Value::Str(name)) => Some(name.clone()),
                        _ => None,
                    })
                })
                .flatten(),
            raised: record.kind == CREATE_OBJ && ops.iter().any(|o| o.tag == RAISED),
            quest: (record.kind == CREATE_OBJ
                && takeable(item)
                && ops
                    .iter()
                    .any(|o| o.tag == QUEST_ITEM && matches!(o.value, Value::Marker)))
            .then(|| {
                ops.iter().find_map(|o| match (o.tag, &o.value) {
                    (ON_TAKE, Value::Str(name)) => Some(name.clone()),
                    _ => None,
                })
            }),
            container: (record.kind == CREATE_OBJ && category(item) == CHEST).then(|| {
                ops.iter().find_map(|o| match (o.tag, &o.value) {
                    (ON_TAKE, Value::Str(name)) => Some(name.clone()),
                    _ => None,
                })
            }),
            uses: (record.kind == CREATE_OBJ)
                .then(|| {
                    ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (ON_USE, Value::Str(name)) => Some(name.clone()),
                        _ => None,
                    })
                })
                .flatten(),
            spell: match given {
                Some(Given::Spell(spell)) => spell,
                _ => 0,
            },
            unmarked: given == Some(Given::Unmarked),
            quest_weapon: if record.kind == CREATE_NPC {
                quest_weapon(ops)
            } else {
                None
            },
        }))
    }

    /// The placement `placement` of an NPC whose `CreateNPC` takes the `RegionChange` pair `turn`
    /// as it runs (`0x482F41`, #1063): of the pair's type ([`Self::remade`]), its flags word as
    /// the pair leaves it, and its side by them and its record's hostility, as the record makes a
    /// creature of that type; its items, its place and the rest kept. None where the type has no
    /// item or no model.
    pub(super) fn retype(
        &self,
        placement: &Placement,
        turn: quests::Turn,
        model_slots: &mut HashMap<String, motions::Slots>,
    ) -> Result<Option<Placement>> {
        let (creature, word) = turn.of(placement.creature.2);
        let Some(mut turned) = self.remade(placement, creature, &placement.items, model_slots)?
        else {
            return Ok(None);
        };
        turned.creature.2 = word;
        turned.side = minds::created_side(turned.class, creature, word, placement.hostility);
        Ok(Some(turned))
    }

    /// The placement `placement` of a creature that a `RegionChange` of its area changes as it
    /// runs (`0x4ABFE0`, #1064): of the type that its pairs turn its type into ([`Self::remade`]),
    /// its items turned with it, the record's flags word and the side it gives; none where no
    /// pair turns its type, or the type has no item or no model. Its values are made anew of the
    /// new type (docs/decisions/netscript.md, "RegionChange reaches unloaded sectors and rebuilds
    /// stats").
    pub(super) fn change(
        &self,
        placement: &Placement,
        change: &quests::AreaChange,
        model_slots: &mut HashMap<String, motions::Slots>,
    ) -> Result<Option<Placement>> {
        let Some((creature, times)) = change.creature(placement.creature.0) else {
            return Ok(None);
        };
        let items: Vec<u32> = placement
            .items
            .iter()
            .map(|&item| change.item(item, times))
            .collect();
        let Some(mut changed) = self.remade(placement, creature, &items, model_slots)? else {
            return Ok(None);
        };
        changed.creature.2 = change.word(placement.creature.2);
        changed.side = change.side(placement.side, creature);
        Ok(Some(changed))
    }

    /// Puts the items that `EquipNPC`s put on placements (`equips`, of [`set_states`]) on them, after
    /// those they hold as [`Self::equipped`] leaves them (`0x481D80`): each of them equipped as a
    /// `CreateNPC`'s items are (`0x54B130`), what it holds and wears and its clips made anew by
    /// them (#2752).
    pub(super) fn equip(
        &self,
        equips: Vec<(usize, Vec<u32>)>,
        placements: &mut [Placement],
        model_slots: &mut HashMap<String, motions::Slots>,
    ) -> Result<()> {
        for (index, items) in equips {
            let Some(placement) = placements.get_mut(index) else {
                continue;
            };
            let held = self.equipped(&placement.items, &items);
            if let Some(equipped) =
                self.remade(placement, placement.creature.0, &held, model_slots)?
            {
                *placement = equipped;
            }
        }
        Ok(())
    }

    /// Whether `0x54B0E0` (`0x54ACC0 != 0x13`) admits `item` onto a non-hero creature currently
    /// holding `equipped`: torches `5632`–`5633`, weapons, shields, bridles, and equipment slots
    /// (`opensacred_rules::equipment::takes`), checking amulet (`20`, 2 slots) and ring (`8`, 4
    /// slots) capacity.
    fn admits_equip(&self, equipped: &[u32], item: u32) -> bool {
        const TORCH_A: u32 = 0x1600;
        const TORCH_B: u32 = 0x1601;
        const AMULET: u8 = 20;
        const RING: u8 = 8;
        if matches!(item, TORCH_A | TORCH_B) {
            return true;
        }
        let Some(record) = self.record(item) else {
            return false;
        };
        let cat = category(record);
        if matches!(cat, WEAPON | SHIELD | crate::riding::BRIDLES) {
            return true;
        }
        let count = |wanted: u8| {
            equipped
                .iter()
                .filter(|&&held| self.record(held).is_some_and(|r| category(r) == wanted))
                .count()
        };
        match cat {
            AMULET => count(AMULET) < 2,
            RING => count(RING) < 4,
            _ => (0..opensacred_rules::equipment::SLOTS)
                .any(|slot| opensacred_rules::equipment::takes(slot, cat)),
        }
    }

    /// The items that a creature holding `held` holds after an `EquipNPC` of `items` (`0x481D80`,
    /// #2756; docs/decisions/netscript.md, "EquipNPC omits merchant stock and tags 0x7B and
    /// 0x9E"): an empty `items` strips every equipped item (`0x54CCC0(1)`); otherwise each item
    /// that [`Self::admits_equip`] (`0x54B0E0`, `0x54ACC0`) admits first takes out of the hands
    /// ([`hands`]) any weapon of the kinds 2, 3, 4, 7, 12 or 14 (muskets;
    /// docs/decisions/items.md, "Muskets held in both hands"), or of the fist types 4067 to 4072 by
    /// its parent or its own type (`0x5CECD0`, `0x556F10`), and goes after the others
    /// (`0x54B130`).
    pub(super) fn equipped(&self, held: &[u32], items: &[u32]) -> Vec<u32> {
        if items.is_empty() {
            return Vec::new();
        }
        let mut equipped = held.to_vec();
        for &item in items {
            if !self.admits_equip(&equipped, item) {
                continue;
            }
            let held_items: Vec<(u32, u8, Option<u8>)> = equipped
                .iter()
                .map(|&held| {
                    (
                        held,
                        self.record(held).map_or(0, category),
                        self.kinds.get(&held).copied(),
                    )
                })
                .collect();
            let in_hands = hands(&held_items);
            let mut kept = Vec::with_capacity(equipped.len());
            for (&(held, category, kind), hand) in held_items.iter().zip(in_hands) {
                let parent = self.parents.get(&held).copied().unwrap_or(0);
                if hand.is_none() || !taken_out(held, parent, category, kind) {
                    kept.push(held);
                }
            }
            kept.push(item);
            equipped = kept;
        }
        equipped
    }

    /// The placement `placement` of an NPC made of the type `creature` holding the items `items`:
    /// its model, texture, size, speeds, class and flags, its shadow, what it holds and its clips
    /// by them, and its `Creature.pak` values when the creature type changes (preserving `SetCV`
    /// base attributes when re-equipping the same type, `0x48DF30`); its flags word, side, place
    /// and the rest kept. None where the type has no item or no model.
    pub(super) fn remade(
        &self,
        placement: &Placement,
        creature: u32,
        items: &[u32],
        model_slots: &mut HashMap<String, motions::Slots>,
    ) -> Result<Option<Placement>> {
        let Some(item) = self.items.get(&creature) else {
            return Ok(None);
        };
        let Some(model) = self.models.get(&item.name.to_ascii_uppercase()) else {
            return Ok(None);
        };
        if !model_slots.contains_key(model) {
            let slots = motions::Slots::read(&self.assets.join(model))?;
            model_slots.insert(model.clone(), slots);
        }
        let slots = &model_slots[model];
        let arming = self.arming(items, creature);
        let base_speeds = opensacred_rules::fight::effective_speeds(
            self.speeds
                .get(&creature)
                .copied()
                .unwrap_or(opensacred_rules::fight::DEFAULT_SPEEDS),
        );
        let [walking, running] = base_speeds;
        let clips = ClipNames::of(slots, arming.class);
        let [eff_walking, _] = clips.clone().of_creature(creature).speeds(base_speeds);
        let mut remade = placement.clone();
        remade.model = model.clone();
        remade.still = minds::is_still_category(category(item));
        remade.texture = match item.words_08[0] {
            0 => None,
            number => self.textures.get(&number).cloned(),
        };
        remade.size = arrows::size(item.words_14[0]);
        remade.speed = [walking, running].map(f32::from);
        if let Some((to, _)) = remade.walk {
            remade.walk = Some((to, f32::from(eff_walking)));
        }
        remade.class = self
            .classes
            .get(&creature)
            .copied()
            .unwrap_or_else(|| opensacred_rules::fight::recordless_class(creature));
        if creature != placement.creature.0 {
            remade.base =
                self.bases.get(&creature).copied().unwrap_or_else(|| {
                    fight::Base::of(&opensacred_rules::fight::recordless(creature))
                });
        }
        remade.casts = !self.shadowless.contains(&creature);
        remade.clips = clips;
        remade.held = arming.class;
        remade.ranged = arming.ranged;
        remade.items = items.to_vec();
        remade.equipment = arming.equipment;
        remade.holding = arming.holding;
        remade.worn = arming.worn;
        remade.ruled = RuledItems::default();
        remade.creature = (
            creature,
            self.record_flags
                .get(&creature)
                .copied()
                .unwrap_or_default(),
            placement.creature.2,
        );
        Ok(Some(remade))
    }

    /// What an NPC holding the items `items` holds (`0x54ACC0`, `0x54B130`; [`hands`]): their
    /// models in its hands, the items in its hands, whose values it fights with, the class of
    /// what it holds, and whether that is a ranged weapon.
    pub(super) fn arming(&self, items: &[u32], creature: u32) -> Arming {
        let equipped: Vec<(u32, &Item)> = items
            .iter()
            .filter_map(|&item| Some((item, self.record(item)?)))
            .collect();
        let held_items: Vec<(u32, u8, Option<u8>)> = equipped
            .iter()
            .map(|&(item, record)| (item, category(record), self.kinds.get(&item).copied()))
            .collect();
        let in_hands = hands(&held_items);
        let equipment = equipped
            .iter()
            .zip(in_hands.iter().copied())
            .filter_map(|(&(id, item), hand)| {
                let model = self.models.get(&item.name.to_ascii_uppercase())?;
                let texture = match item.words_08[0] {
                    0 => None,
                    number => self.textures.get(&number).cloned(),
                };
                Some(Held {
                    item: id,
                    model: model.clone(),
                    texture,
                    hand: hand?,
                    mount: Mount::held(
                        id,
                        self.parents.get(&id).copied().unwrap_or(0),
                        category(item),
                    ),
                    slot: None,
                })
            })
            .collect();
        let holding = InHand::of(held_items.iter().copied());
        // The items that go into no hand it wears, as the armour switch makes them for its type
        // (`0x54B130`, `0x555300` asking `0x43CA20`, #2286); an item switched to nothing is gone.
        let mut equipment: Vec<Held> = equipment;
        let mut worn = Vec::new();
        for (&(item, category, _), hand) in held_items.iter().zip(in_hands) {
            if hand.is_some() || matches!(category, WEAPON | SHIELD) {
                continue;
            }
            // Fixed items (`2000..=2999`, `6500..=7999`) look up their switch group on their root
            // parent (up to six hops, `0x43CA20`).
            let derived = |id: u32| (2000..=2999).contains(&id) || (6500..=7999).contains(&id);
            let mut root = item;
            for _ in 0..6 {
                match self.parents.get(&root).copied() {
                    Some(parent) if derived(root) && parent != 0 => root = parent,
                    _ => break,
                }
            }
            let item = match opensacred_rules::equipment::armour_switch(
                creature,
                (category, switch_group(root, &self.switches)),
                &self.switches,
            ) {
                Switched::Itself => item,
                Switched::Variant(variant) => variant,
                Switched::Nothing => continue,
            };
            let Some(record) = self.record(item) else {
                continue;
            };
            worn.push((item, category));
            // A horse's bridle goes into its slot 1, which no draw reads (`0x54ACC0`; a stable's
            // horses stand bare, docs/re/horses.md, "The horse's button, the call and the horse
            // left alone"); its values count.
            if category == crate::riding::BRIDLES {
                continue;
            }
            if let Some(held) = self.worn_model(item, record) {
                equipment.push(held);
            }
        }
        Arming {
            equipment,
            holding,
            worn,
            class: held_class(&held_items),
            ranged: ranged(&held_items),
        }
    }

    /// The model that a creature wears on its skeleton or carries on its back for the item `item`
    /// of the record `record`, in the first slot of its category (`0x401A70`, `0x44C980`,
    /// `0x555300`); none for weapons, shields, rings ([`ATTACHED`]), or records without a model.
    pub(super) fn worn_model(&self, item: u32, record: &Item) -> Option<Held> {
        let category = category(record);
        if ATTACHED.contains(&category) {
            return None;
        }
        Some(Held {
            item,
            model: self.models.get(&record.name.to_ascii_uppercase())?.clone(),
            texture: match record.words_08[0] {
                0 => None,
                number => self.textures.get(&number).cloned(),
            },
            hand: Hand::Right,
            mount: non_hand_mount(category),
            slot: opensacred_rules::equipment::slot_for(category, |_| false),
        })
    }

    /// The `items.pak` record that an item of the type `item` shows
    /// (`opensacred_rules::drops::resolve_item_slots`, `0x4257A0`).
    pub(super) fn record(&self, item: u32) -> Option<&Item> {
        if let Some(resolved) = &self.resolved {
            return resolved.get(&item).and_then(|root| self.items.get(root));
        }
        std::iter::successors(Some(item), |&id| {
            self.parents.get(&id).copied().filter(|&p| p != 0)
        })
        .take(8)
        .find_map(|id| self.items.get(&id))
    }

    /// The placement `placement` of a `CreateNPC`'s creature made at the level `level`, each
    /// weapon that its model cannot shoot chosen anew by `armoury` ([`shootable`], #1217), rolled
    /// by `dice`; none where it keeps its items, or its model's clips are not read.
    pub(super) fn rearmed(
        &self,
        placement: &Placement,
        (level, armoury, dice): (u32, Armoury, &mut spawning::Rng),
        model_slots: &mut HashMap<String, motions::Slots>,
    ) -> Option<Placement> {
        if placement.object || placement.items.is_empty() {
            return None;
        }
        let shots = shots(model_slots.get(&placement.model)?);
        let items = shootable(&placement.items, &self.kinds, shots, |kind| {
            armoury.weapon(kind, level, dice)
        });
        if items == placement.items {
            return None;
        }
        match self.remade(placement, placement.creature.0, &items, model_slots) {
            Ok(remade) => remade,
            Err(e) => {
                bevy::log::warn!("npcs: {e:#}");
                None
            }
        }
    }
}

/// What gives a creature a weapon anew in place of one that its model cannot shoot (#1217): the
/// item types to choose from and the hero as the choice sees it (`0x5C7FA0`).
#[derive(Clone, Copy)]
pub(crate) struct Armoury<'a> {
    pub(super) catalogue: &'a opensacred_rules::drops::Catalogue,
    pub(super) hero: &'a opensacred_rules::drops::Hero,
}

impl Armoury<'_> {
    /// A weapon of the kind `kind` at the level `level` as `0x5C7FA0` chooses a creature's: of the
    /// category 5, of the quality 14, of any class and no set piece; none where no type fits.
    pub(super) fn weapon(
        &self,
        kind: u8,
        level: u32,
        dice: &mut impl spawning::Dice,
    ) -> Option<u32> {
        let wanted = opensacred_rules::drops::Wanted {
            category: WEAPON,
            level,
            class: 0,
            loose: false,
            quality: spawning::REARMED_QUALITY,
            kind: Some(kind),
        };
        self.catalogue.choose(wanted, self.hero, dice)
    }

    /// A shield of any kind at the level `level` as `0x5C7FA0` chooses the general maker's
    /// (#3185): of the category 13, of the quality 14, of any class and no set piece.
    pub(super) fn shield(&self, level: u32, dice: &mut impl spawning::Dice) -> Option<u32> {
        let wanted = opensacred_rules::drops::Wanted {
            category: SHIELD,
            level,
            class: 0,
            loose: false,
            quality: spawning::REARMED_QUALITY,
            kind: None,
        };
        self.catalogue.choose(wanted, self.hero, dice)
    }
}

/// The shots of a model of the clips' slots `slots`: whether it has a crossbow's and a bow's.
pub(super) fn shots(slots: &motions::Slots) -> spawning::Shots {
    spawning::Shots {
        crossbow: slots.slot(spawning::CROSSBOW_SHOT).is_some(),
        bow: slots.slot(spawning::BOW_SHOT).is_some(),
    }
}

/// The items `items` of a `CreateNPC`'s creature, its model of the shots `shots`, each weapon
/// that the model cannot shoot chosen anew by `weapon` of the kind it asks for, in the record's
/// order (`spawning::created_weapon`, `sdk_CREATENPC` at `0x484C44`, #1217): a crossbow or a
/// musket a bow, then a ranged weapon a weapon of kind 1; an item that none is chosen for is left
/// out. `kinds` are the weapons' kinds by their types.
pub(super) fn shootable(
    items: &[u32],
    kinds: &HashMap<u32, u8>,
    shots: spawning::Shots,
    mut weapon: impl FnMut(u8) -> Option<u32>,
) -> Vec<u32> {
    items
        .iter()
        .filter_map(|&item| {
            let mut item = item;
            for step in [spawning::Step::Crossbow, spawning::Step::Ranged] {
                if let Some(kind) = spawning::created_weapon(step, kinds.get(&item).copied(), shots)
                {
                    item = weapon(kind)?;
                }
            }
            Some(item)
        })
        .collect()
}

/// What an NPC holds ([`Makers::arming`]).
pub(super) struct Arming {
    pub(super) equipment: Vec<Held>,
    pub(super) holding: Vec<InHand>,
    pub(super) worn: Vec<(u32, u8)>,
    pub(super) class: u8,
    pub(super) ranged: bool,
}
