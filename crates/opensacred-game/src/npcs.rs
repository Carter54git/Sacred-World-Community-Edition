//! The NPCs and objects that the scripts place: the `CreateNPC` and `CreateObj` records of the
//! hero's tree's start script, `StartCode.bin` (`netscript/<tree>.nsc`), of the `OnEnter`
//! functions of the quests that the start script enters (the novice in the chapel, quest 1's), and
//! of the sectors' `Init` and `Enter` functions (the villagers, the animals and the placed
//! monsters, docs/re/spawning.md), and the creatures that the `Enter` functions' `FillSector`
//! records make at random (`spawning`), each placed when its sector is in; an NPC plays the clip
//! of its model that the client plays standing, by the class of what it holds (`motions`), an
//! object (a barrel, a chest, a book stand, a signpost) stands, and a chest, a barrel or a book
//! stand takes its cell, which the creatures go round (`terrain::Heights::occupy`,
//! docs/re/movement.md, "The objects in the way"). An NPC
//! that a quest sends somewhere at the start (`NPC_Goto`) runs there from where it was made,
//! along the hero's way, at its creature's run speed, or walks at its walk speed with tag `0x66`,
//! then stands (docs/decisions/netscript.md, "NPCs sent by scripts walk the hero's way").
//!
//! What the operands mean is read off the data (**hypothesis**, docs/02 §7.3): the first `0x02`
//! is the creature, which is also the `items.pak` slot of its model (`SOLDIER.GRN`, `HORSE.GRN`),
//! the further `0x02` its equipment (swords, bows, shields); `0x04` its position, the
//! name of a `DefPos` record (whose two `0x0B` give the global cell) or a global cell `(x, y, 0)`;
//! `0x03` a heading in degrees, an angle on the screen that the client takes into the grid's axes
//! (`0x44DDC0`, docs/02 §7.3, `heading`). A `CreateObj` record has the same `0x02`, `0x04` and
//! `0x03`, and names its trigger and its contents in `0x29` and `0x41` (**hypothesis**, by the
//! same reading); one of `0x8E` lays a quest's item, which the hero picks up and whose `0x41`
//! function its taking runs ([`QuestItem`], #1256), named by its `res:` name's text where it has
//! one ([`TextName`], #1360); an object without a heading above 0 faces its item's own angle
//! (`Item::angle`), and its model shows where its world position `0x20` does on the ground's
//! heights, where it has one, its cell staying its logical position (`Object`, `drawn_at`,
//! `model_position`).
//!
//! A position's third number is the layer the object lies in (**hypothesis**, docs/re/drawing.md):
//! the client draws every cell with the world's objects of layer 0, and a building's cells with
//! those of the building's current layer too, so an object or NPC on a building's floor shows
//! with its building's state (`buildings::Layered`). A walking NPC changes layers as the hero
//! does, onto a building's inside through its entrance and out at an exit (`0x5FCCB0`).
//!
//! An NPC holds its weapons and its shield as the client equips them (docs/re/equipment.md): each
//! item's model is attached by its socket bone, `Bone_weapon_02` in the left hand and
//! `Bone_weapon_01` in the right, to the NPC's hand, or its forearm for a shield. An archer that
//! goes to melee and back changes them (`rearm`, #396), with its values and its clips.
//!
//! The model takes the texture its `items.pak` record names at `+0x08`, a `texture.pak` record,
//! in place of the GRN's own (docs/02 §6.1): the chests, vases and coffins of `chest.grn`,
//! `vase_01.grn` and `coffin_01.grn` have none of their own, and the soldiers, horses, wolves
//! and citizens wear their record's variant of their model's skin.
//!
//! The module carries the creatures and the objects on through the play as well: the records of
//! the world that the scripts run during it are placed as they run (`script_records`,
//! `Npcs::add`), with their `SetNPCState`s, `SetGroupState`s, `DelNPC`s, `EquipNPC`s, `SetHP`s,
//! `SetObjState`s, `RegionChange`s and `Morph`s, and under the anim mode a creature's records
//! wait their turns in its queue (`ScriptQueue`, `take_steps`; docs/re/netscript.md, "The anim
//! mode and the creatures' queues"); the creatures walk, strike and die, the bosses and champions
//! level at their first fight, and a killer earns its victim's experience (`walk`, `strike`,
//! `die`, `first_fight`, `earn`); the doors swing (`swing`); a sector keeps its creatures as it
//! goes and puts them back as it comes in (`Kept`, `keep`; docs/re/spawning.md, "The sectors'
//! functions"); a fill's black horse brings its rider (`black_rider`) and the waters their crabs
//! and fish (`swimmers`); the command `spawn` makes creatures (`spawn_creatures`); the hero and
//! the figures of its choice hold and wear their items as an NPC does (`Npcs::hero_gear`,
//! `figure_gear`, `equip`, `bind_worn`); and a save keeps the scripts' placements, the creatures
//! and the hero's followers (`Saved`, `Creatures`, `Following`).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use bevy::camera::visibility::{DynamicSkinnedMeshBounds, NoFrustumCulling};
use bevy::ecs::entity::MapEntities;
use bevy::ecs::query::Or;
use bevy::gltf::{Gltf, GltfNode};
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::math::{Affine3A, Quat, Vec3Swizzles};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::{
    AnimationClip, AnimationGraph, AnimationGraphHandle, AnimationNodeIndex, AnimationPlayer,
    AnimationTransitions, App, AssetId, AssetServer, Assets, ChildOf, Children, Commands,
    Component, DetectChangesMut, Entity, GlobalTransform, Handle, Has, Image, In,
    IntoScheduleConfigs, MeshMaterial3d, MessageReader, MessageWriter, Name, On, Plugin, Query,
    Remove, Res, ResMut, Resource, StandardMaterial, SystemSet, Time, Transform, Update, Vec2,
    Vec3, With, Without, WorldAssetRoot,
};
use bevy::world_serialization::{
    WorldAsset, WorldInstance, WorldInstanceReady, WorldInstanceSpawner,
};
use opensacred_data::heroes::Worn;
use opensacred_data::netscript::{Body, Record, Tree, Value};
use opensacred_data::tables::{Creature, Item};
use opensacred_data::world::SIDE;
use opensacred_rules::equipment::Switched;
use opensacred_rules::fight::Effect;
use opensacred_rules::quests::DeathFunctions;
use opensacred_rules::shaddar::SHADDAR;
use opensacred_rules::{equipment, minds, quests, script_traps, ways};

use crate::frame::{Step, WorldTick};
use crate::names::{Id, Named};
use crate::sectors::Streamer;
use crate::tables::Tables;
use crate::terrain::{Floored, Heights, Level};
use crate::{
    ai, arrows, buildings, crowd, daynight, drops, fight, hero, iso, models, motions, paths,
    sectors, sfx, shadows, spawning,
};

mod added;
mod animating;
mod arms;
mod doors;
mod dying;
mod entities;
mod equipping;
mod fills;
mod holding;
mod kept;
mod levels;
mod makers;
mod morphing;
mod objects;
mod placing;
mod queue;
mod reading;
mod records;
mod riders;
mod running;
mod saves;
mod states;
mod striking;
mod walking;

pub use added::*;
pub(crate) use added::{Remakes, ensure_finale_shaddar};
pub use animating::*;
pub use arms::*;
pub use doors::*;
pub use dying::*;
pub(crate) use entities::*;
pub use equipping::*;
use fills::*;
pub use holding::*;
pub(crate) use kept::*;
pub(crate) use levels::*;
pub use makers::*;
pub(crate) use morphing::*;
pub use objects::*;
pub use placing::*;
pub use queue::*;
pub(crate) use records::world_to_cell;
pub use records::*;
pub(crate) use riders::*;
pub use running::*;
pub use saves::*;
use states::*;
pub use striking::*;
pub use walking::*;

/// An NPC or an object to place.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Placement {
    /// The serial of the creature made in play of it, a fill's or a summoned one's, by which a
    /// save names it (`names::Id::Born`, #3755): given as the creature is placed ([`named`]),
    /// none for the scripts' placements, which their index names.
    born: Option<u32>,
    /// The model, relative to the asset directory.
    model: String,
    /// Whether its type is a woman's (`minds::Mind::woman`).
    woman: bool,
    /// Whether its `items.pak` category is `minds::STILL_CATEGORY` (`0x20`), keeping it still
    /// (`minds::Mind::still`) and drawn under water (`models::Sinks`).
    #[serde(default)]
    still: bool,
    /// The global cell, its logical position.
    cell: (u32, u32),
    /// Where an object's model is drawn, if its record gives it ([`drawn_at`]): world units on
    /// the ground, the game's x and z.
    drawn: Option<Vec2>,
    /// Degrees.
    heading: f32,
    /// A `CreateObj`'s object rather than an NPC.
    object: bool,
    /// A horse's class, its `CreateNPC`'s tag `0x90` (`SetHorseClass:`, the byte `+0x400`), 0
    /// where none names it (#2299).
    horse_class: u8,
    /// A stable's horse's trader, by its script name: the `0x63` of its `CreateNPC` or of a
    /// `SetNPCState`, which stocks it (`stables::Stabled`, #2300).
    stock: Option<String>,
    /// A fill's black rider on its horse, which a sector's coming in seats again on the horse
    /// kept beside it (`0x493E2B`, #2288).
    rides: bool,
    /// A fill's black rider, riding or thrown off its horse, whose weapon is made at its level
    /// on bronze's scale (`FillSector`'s `0x5522D0` at `0x47EAFE`, #4322).
    #[serde(default)]
    bronze_arms: bool,
    /// A `FillSector` run's shared level (at most 300), at which `0x47F8E0` makes the fill's
    /// held and worn items before per-creature dungeon/sector/rank levelling (`0x47D34B`).
    #[serde(default)]
    fill_items_level: Option<u32>,
    /// Whether this `CreateNPC` carried tag `0x7B` ([`KEEP_ITEMS`], `0x482A8C`, `0x484D1F`),
    /// skipping remaking of its weapons (docs/re/items.md, "A creature's items"). Not saved: only
    /// fill creatures are serialised as placements, and scripts reconstruct `CreateNPC`s.
    #[serde(skip)]
    keep_items: bool,
    /// The texture its item names (`+0x08`), relative to the asset directory.
    texture: Option<String>,
    /// The position's layer: a cell's third number, a `DefPos`'s fourth.
    layer: i32,
    /// The radius of the `DefPos` it was made at, in which it takes a cell of its own as it is
    /// made (`quests::Place::drawn`, #2442), 0 for a cell of its record's. A save keeps none:
    /// the placements it keeps are the fills' creatures', of no place, and the scripts' are made
    /// again of their records.
    #[serde(skip)]
    spread: i32,
    /// The sector whose `Enter` ran last as its `CreateNPC` of the operand [`BY_RULES`] ran, by
    /// whose `MakeGroup` rules it is armed once it is placed ([`arm_by_rules`], #3072). Not saved:
    /// a script's creature is made again of its record.
    #[serde(skip)]
    by_rules: Option<(u32, u32)>,
    /// Which of its items that `CreateNPC` took by those rules, made at the levels of its second
    /// making ([`RuledItems`], #4901). Not saved, as the sector's.
    #[serde(skip)]
    ruled: RuledItems,
    /// The items of an NPC's `CreateNPC`, their types in its order (its `0x02`s after its type),
    /// and those it holds in its hands: their models, and the items themselves.
    items: Vec<u32>,
    equipment: Vec<Held>,
    holding: Vec<InHand>,
    /// The items it wears, each its type and its category (#2286): a `CreateNPC`'s that go into
    /// no hand, a fill's third of its `MakeGroup` rule, as the armour switch makes them.
    worn: Vec<(u32, u8)>,
    /// A fill's boss or champion, or a script's boss (`fight::Rank`).
    rank: fight::Rank,
    /// An NPC's `CreateNPC` level tag ([`opensacred_rules::quests::npcs::LEVEL`]), its last, or the last `SetNPCState`'s that
    /// names it ([`set_states`]), 0 for none, by which it takes its level and may be a boss
    /// (`fight::tagged_level`, `fight::Rank::of_tag`).
    tag: u32,
    /// Whether it casts a shadow (`shadows::Casts`).
    casts: bool,
    /// Whether it stops the NPCs' steps into its cell, an object of category 4 (`0x4F7E10`
    /// refuses its cell to a creature of id above 16, not to the hero; `crowd`).
    blocks: bool,
    /// Whether it is a door, an object of category 10, which the townsfolk go in and out by
    /// (`0x428130`; `ai`).
    door: bool,
    /// Whether it is an untakeable special, an object of category 15 (`cSpecial3D`: the signposts)
    /// that [`takeable`] refuses, which takes a label while Alt is held (`labels`, #1425).
    special: bool,
    /// The trigger that a door or a container names (`CreateObj`'s `0x29`), whose cells a door
    /// opens and closes (#372).
    trigger: Option<String>,
    /// A fire of the FX objects (`items.pak` category 12), its variant of the smoke class, its
    /// height in the models' units, the record's `0x7E` (`fx`, #1092), and whether its type's
    /// flag `0x800000` puts it in list 4 (#3286).
    fx: Option<(u8, f32, bool)>,
    /// An FX object that loops a sound of its own near the hero, an element stone or a stargate
    /// (`fx_loops`, #1170), which has no model of its item's: its sound and its type, a
    /// stargate's look its own (`stargates`), an element stone's its own (`element_stones`).
    fx_loop: Option<(u32, u32)>,
    /// An [`Self::fx_loop`]'s height in the models' units, the record's `0x7E`; 0 for a save
    /// that holds none, as for most of them.
    #[serde(default)]
    fx_loop_height: f32,
    /// An object of a big demon's summoning (`FX_BIG_DEMON_SUMMON`, 918; `summonings`, #2006):
    /// its variant, the record's `0x03`, and its height in the models' units, its `0x7E`; it has
    /// no model.
    summon: Option<(u8, f32)>,
    /// A piece of the scripts' Pong (1156 to 1158; `pong`, #2008) and its height in the models'
    /// units, its `0x7E`; it has no model.
    pong: Option<(crate::pong::Piece, f32)>,
    /// A magic bar or barrier of the FX objects (`FX_MAGICPRISON`, 854; `prisons`, #2063) or a
    /// bubble prison (`FX_BUBBLEPRISON`, 853; `bubble_prisons`, #2750): its type and its height in
    /// the models' units, the record's `0x7E`; it has no model.
    prison: Option<(u32, f32)>,
    /// A dwarves' magic of the FX objects (`FX_DWARFMAGIC`, 832 and 833; `dwarf_magics`), its
    /// variant, 1 or 2, and its height in the models' units, the record's `0x7E`; it has no model.
    dwarf_magic: Option<(u8, f32)>,
    /// An element of the forge's ritual of the FX objects (911 to 915; `forge_elements`, #2098):
    /// its variant, the type less 911, and its height in the models' units, the record's `0x7E`;
    /// it has no model of its item's.
    forge: Option<(u8, f32)>,
    /// An FX object of the scripts that a module of its own runs: the field of pills and ghosts
    /// (891, `pill_fields`) and the maker of the fences of lightning (894, `laser_fences`; #2916),
    /// a hell gate (1160, 1161, 1181, `hell_gates`; #2917), the Underworld's glyphs, their fire
    /// and the temple door's spikes (1174 to 1179, `underworld_glyphs`; #2918), Shaddar's slaves
    /// (921, `shaddar_slaves`; #2919), the sword's zhadum (1165, `zhadums`; #2920), the big
    /// demon's illusion (917, `demon_illusions`; #3059): its type and its height in the models'
    /// units, the record's `0x7E`; it has no model of its item's.
    scripted: Option<(u32, f32)>,
    /// An NPC's creature, its `Creature.pak` record's flags and the flags word its record's tags
    /// make (`crowd::flags_word`): how it stands in the others' way.
    creature: (u32, u8, u32),
    /// An NPC's side (`+0x1F0`), by which it is hostile to the hero or not
    /// (`opensacred_rules::minds::hostile_to_heroes`; #580).
    side: u8,
    /// Whether its `CreateNPC` carries a `0x6B` other than 0 ([`opensacred_rules::quests::npcs::RISES`]), which keeps it from
    /// `RegionChange` ([`Placement::changes`]), whether it carries one of 0, which lets the list
    /// of its area turn its type ([`Placement::turns`]), and its record's hostility
    /// (`minds::created_hostility`), by which a turned type takes its side ([`Makers::retype`]).
    rises: bool,
    listed: bool,
    hostility: Option<bool>,
    /// Whether its `CreateNPC` carries `0x8D` ([`EMERGES`]): its creature plays its clip of the
    /// slot 154 once as it is made, a big demon turning hostile as it ends (#2461); a big demon
    /// turned keeps it no more ([`turn_emerged`]). A save keeps it, so that a creature saved in
    /// its clip plays it again from its start as it comes back and turns as it ends, as the
    /// original's load replays it (docs/re/fight.md, "Sides"), at its own rate
    /// (docs/decisions/fight.md, "Clips at their own rate after a load").
    emerges: bool,
    /// Whether it is drawn under a liquid's surface while it stands in a liquid cell
    /// ([`models::Sinks`]): a `CreateObj`'s object of a type that `0x434070` passes, an item of a
    /// `Weapon.pak` record or one of the category `0x20`, that is no chest (`0x62AE90`; #3065).
    /// Not saved: a script's object is made again of its record.
    #[serde(skip)]
    sinks: bool,
    /// Whether its `CreateNPC` or a `SetNPCState` that names it marks it a vision ([`VISION`]),
    /// which it stays: its type is drawn and ends as the visions' types are ([`Vision`]).
    vision: bool,
    /// Seconds of white butterflies from a `SetNPCState` `0x7F` applied before spawn
    /// (`0x462180`, #6018); none for none. Not saved: one-shot visual.
    #[serde(skip)]
    butterflies: Option<u32>,
    /// The text a fill's creature is called by, its rule's name ([`called_of`], [`Called`]).
    called: Option<u32>,
    /// An NPC's walk and run speeds in world units a second, before the game's speed, and its
    /// `Creature.pak` class (`ai::Mind`).
    speed: [f32; 2],
    class: u8,
    /// An NPC's `Creature.pak` values of the fight, from which its health and its strikes
    /// (`fight`), the class of what it holds (`held_class`), whether that is a ranged weapon
    /// (`ranged`), and its type's size for the arrows' hits (`items.pak +0x14`, `arrows::Size`).
    base: fight::Base,
    held: u8,
    ranged: bool,
    size: f32,
    /// Whether a sector's `Enter` function made it, and whether `CreateNPC` did rather than a
    /// fill.
    made: (bool, bool),
    /// Whether the start made it, its script or a quest it entered rather than a sector's
    /// function: its creature takes its level as the game starts ([`place`]).
    started: bool,
    /// The region whose `Init` made it, whose creature takes its level by the hero as the region
    /// first came near ([`Npcs::near`]). Not saved: a load makes it again of its record.
    #[serde(skip)]
    region: Option<u16>,
    /// Whether it is an effect of the start's of a type off the persistent list outside the 3 × 3
    /// sectors about its start, which the original makes at once in a sector that no `Enter` has
    /// marked and its tick ends at its first run (`0x5A6210`, [`opensacred_rules::particles::ends_at_start`], #3049): never
    /// placed.
    #[serde(skip)]
    ended: bool,
    /// Whether it has a dialogue, a `CreateNPC` with one (the operand `0x09`; `0x483AFA`;
    /// `ai::Mind`).
    dialogue: bool,
    /// Its trades, by its tags (`opensacred_rules::quests::npcs::TRADES`; `opensacred_rules::minds::Mind::trader`), and whether
    /// its tags keep it out of its first update's flags ([`KEEPS`]).
    trades: u32,
    kept: bool,
    /// Its group, if it is in one.
    group: Option<u32>,
    /// Whether the scripts hire it as the hero's follower, or let it go ([`hire_of`]; #657).
    hire: Option<crate::followers::Hire>,
    /// The cell whose centre an NPC goes home to, where a `SetNPCState` gives one, else where it
    /// was made (`0x4D`, `+0x2B9`; [`set_states`]).
    home: Option<(u32, u32)>,
    /// The floor byte of [`Self::home`] (`0x4D`'s third number, `+0x2B9`). Not saved: fills have
    /// no home of their own and script placements are made again of their records.
    #[serde(skip)]
    home_layer: u8,
    /// Where an NPC walks from the start (`NPC_Goto`), the global cell, and its speed in world
    /// units a second, before the game's speed: its walk speed, or its run speed where its walk
    /// is a run.
    walk: Option<((u32, u32), f32)>,
    /// The floor its walk goes onto, of the building at its cell, 0 for the creature's own level
    /// as the record runs (`0x49E210`, #2481). Not saved: the placements a save keeps are the
    /// fills' creatures', which walk nowhere, and the scripts' are made again of their records.
    #[serde(skip)]
    walk_floor: usize,
    /// Whether its start `NPC_Goto` carries tag `0x66` (`0x49E210`), walking instead of running.
    /// Not saved: fills walk nowhere and the scripts' placements are made again of their records.
    #[serde(skip)]
    walk_strolls: bool,
    /// Whether the object maker alone made it (`0x5FBA40`), a crab or a fish of the waters, which
    /// no level's setter raises: its skills its two slots' at level 1, as its stats are made
    /// (`0x586C00`), and its most health the stats' 100 (seen in the original, #575).
    plain: bool,
    /// The clips an NPC plays.
    clips: ClipNames,
    /// An NPC's or an object's name in the scripts (`CreateNPC`'s or `CreateObj`'s `0x01`,
    /// lower-cased), by which their records name it (an object's a `DelNPC`'s, #2758), and the
    /// share of its most health that a `SetHP` gave it, in per cent (#1001).
    name: Option<String>,
    health_share: Option<u32>,
    /// An NPC's dialogue, its name in the dialogues' table, which the hero speaks to it by (`+0x245`,
    /// #1028): its `CreateNPC`'s `0x09`, as its `SetNPCState`s and `SetGroupState`s change it.
    talk: Option<String>,
    /// An NPC's functions of the script manager's list, of which its death runs one (#656):
    /// its `CreateNPC`'s and its `SetNPCState`s' `0x05` and `0x60`.
    on_death: DeathFunctions,
    /// An object's item that lies as a quest's, which the hero picks up, and the function its
    /// taking runs (`CreateObj`'s [`QUEST_ITEM`] and [`ON_TAKE`], #1256).
    quest: Option<Option<String>>,
    /// An object's script name, its `CreateObj`'s first `0x01`, by whose key a quest's item
    /// enters the hero's list of the main quest's items as it is picked up (`sdk_REFKEY`,
    /// `0x44A1C0`; #1257).
    key: Option<String>,
    /// An object of an item's type that lies to be picked up as any lying item, not a quest's
    /// (`CreateObj` without [`QUEST_ITEM`], #1296).
    lies: bool,
    /// Whether such an item goes straight into the hero's backpack as its record runs, where it
    /// finds room ([`TO_PACK`], #3543).
    to_pack: bool,
    /// The function that the taking of such an item runs, its `CreateObj`'s [`ON_TAKE`], as the
    /// pick-up runs it whichever way the item goes (`0x558080`, #2891).
    taking: Option<String>,
    /// An object's item only raised to its level, not made anew (`CreateObj`'s [`RAISED`],
    /// the scripts' own uniques; #1125).
    raised: bool,
    /// A container's (an object of [`CHEST`]): its `Take:` function, its `CreateObj`'s
    /// [`ON_TAKE`], which fills it as it opens (`containers`, #1380).
    container: Option<Option<String>>,
    /// An object's item's `Use:` function, its `CreateObj`'s [`ON_USE`], which the right button
    /// runs on it in the backpack (#1272).
    uses: Option<String>,
    /// An NPC's script's spell, its `CreateNPC`'s last [`ART`] ([`script_spell`], `+0x2B6`), which
    /// a magician's chooser takes first (`0x4D31C0`, #1869); 0 for none.
    spell: u8,
    /// Whether the spell given it cleared its mark
    /// (`opensacred_rules::quests::npcs::Given::Unmarked`), so that it runs
    /// no specials.
    #[serde(default)]
    unmarked: bool,
    /// The script name, lower case, of the one weapon whose strikes it takes, its `CreateNPC`'s
    /// last [`QUEST_WEAPON`] (`fight::QuestWeapon`); none for none.
    #[serde(default)]
    quest_weapon: Option<String>,
}

impl Placement {
    /// Whether it is a merchant (`+0x200` bit `0x2000`, `CreateNPC`'s and `SetNPCState`'s tag
    /// `0x24`), whose `EquipNPC`s make no item (`0x481D80`): they go into the traders' list,
    /// which no page shows in the release (docs/re/trade.md, "The stock";
    /// docs/decisions/netscript.md, "EquipNPC omits merchant stock and tags 0x7B and 0x9E").
    fn merchant(&self) -> bool {
        self.trades & quests::MERCHANT != 0
    }

    /// Whether a `RegionChange` list may turn an NPC's type as its `CreateNPC` runs: one that
    /// makes no trader and carries a `0x6B` of 0, which a record without the tag does not, its
    /// value then −1 (`0x482F41`, #1063, seen in the original, #1102).
    fn turns(&self) -> bool {
        self.made.1 && !self.object && self.trades == 0 && self.listed
    }

    /// Whether a `RegionChange` may change the object or creature: no trader (`+0x200` bits
    /// `0x4007000`) and none whose `0x6B` above 0 set `+0x2B7` bit `0x08` (`0x4ABFE0`, #1064).
    fn changes(&self) -> bool {
        self.trades == 0 && !self.rises
    }

    /// Whether its levelling waits for its first strike, hit or decision at range
    /// (`fight::Unfought`, `0x550E50`):
    /// a boss, a champion or a creature of a champion's levelling not hostile to the hero, which
    /// the original's look leaves alone (`0x547377`).
    fn unfought(&self) -> bool {
        self.rank != fight::Rank::Common && !minds::hostile_to_heroes(self.side, self.creature.0)
    }

    /// The level it is made at, `level` where it is common: a boss's or a champion's by the
    /// hero's level and its survival counter, `hero` (`fight::Rank::level`), where it is hostile
    /// to the hero (docs/decisions/fight.md, "Bosses and champions levelled when made"); the
    /// marker level 1 where its levelling waits ([`Self::unfought`]).
    fn made_level(
        &self,
        level: u32,
        hero: (u32, fight::Played),
        values: &spawning::SpawnValues,
        rules: &fight::Rules,
    ) -> u32 {
        if self.unfought() {
            return 1;
        }
        let big = self.creature.1 & crowd::BIG != 0;
        self.rank.level(level, hero, values, big, rules)
    }
}

#[derive(Resource)]
pub struct Npcs {
    placements: Vec<Placement>,
    by_sector: HashMap<(u32, u32), Vec<usize>>,
    /// The cells of the triggers ([`trigger_cells`]), by sector, and by trigger; the triggers
    /// open, those made open and those that a door or the scripts have opened since (#372,
    /// #952), whose cells a sector that comes in leaves free, the others' closed; and those that
    /// a hero has turned, whose doors no townsperson closes.
    closed: HashMap<(u32, u32), Vec<(String, Spot)>>,
    triggers: HashMap<String, Vec<Spot>>,
    /// The `TriggerPatch` cells preloaded from all `StartCode` + `FunkCode` records (`0x46F9B0`,
    /// `0xAB7820`; `Index::trigger_patches`), by trigger name lower-cased, attached whenever a
    /// trigger is created (`0x496520`).
    loaded_patches: HashMap<String, Vec<Spot>>,
    opened: HashSet<String>,
    marked: HashSet<String>,
    /// The triggers locked (`0x8000` of their state, #1006), whose doors open to nobody.
    locked: HashSet<String>,
    /// Triggers whose flag `0x44` (`0x04` or `0x40`) is set (`0x48B079`: palisade gates
    /// `5676..=5679` touched by `SetObjState`), causing `0x415F00` / `0x416280` to arm the
    /// 1,000 ms `0x4000` latch on bit-0 state changes.
    latching: HashSet<String>,
    /// Triggers currently holding state bit `0x4000` with remaining cooldown in seconds
    /// (`0x415F00`, `0x416280`, `cEvent_trigger` mode 2 `0x8092F0`), counted down by [`tick`].
    latched: HashMap<String, f32>,
    /// All trigger names registered in the script interpreter's trigger list (`+0x765C`,
    /// `0x464760`), lower-cased: populated by `CreateTrigger` (`0x496520`), `CreateObj` (`0x29`,
    /// `0x487FA5`) and sector `Enter` (`0x495155`), gating `SetTriggerState` (`0x4968A0`).
    registered: HashSet<String>,
    /// The trigger of each object that the scripts name (`CreateObj`'s `0x01` and `0x29`), by
    /// the object's name lower-cased, which `SetObjState` sets (#952).
    named: HashMap<String, String>,
    /// Pending `SetObjState` states (`(barred, open)`) for object names not yet in
    /// [`Self::named`], first kept per lower-cased object name (`0x48AE90`, `this+0x7520`;
    /// docs/re/netscript.md, "Order traps"), applied and removed when a play-time `CreateObj`
    /// registers the object's trigger (`0x486BAD`–`0x486CB2`).
    pending_obj_states: HashMap<String, (Option<bool>, Option<bool>)>,
    /// What the scripts' records are placed with.
    makers: Makers,
    /// The horse data's rows, each its class and its seven words (`Balance.bin`'s tail table 4,
    /// #2299).
    horses: Vec<(u32, [u32; 7])>,
    /// The places that the scripts' `DefPos`s name, and the placements that the play's records
    /// made whose sectors were in the world (#1014).
    places: Places,
    pending: Vec<usize>,
    /// The placements that the play's records made, which live wherever they stand from then on
    /// ([`Self::living_groups`]).
    played: HashSet<usize>,
    /// The hero's level and survival counter as each region first came near, a sector of it
    /// coming into the 3 × 3, when the original runs its `Init` (`0x492880`; docs/re/spawning.md,
    /// "The sectors' functions"); a save keeps them.
    near: HashMap<u16, (u32, fight::Played)>,
    /// The play's records of the world in the batches that [`script_records`] placed, in order,
    /// which a save keeps and its load places again ([`Self::resume`], #1958).
    records: Vec<Vec<Record>>,
    /// The placements of the quests' items and of the scripts' other lying items that the hero
    /// took, which their sectors do not place again ([`QuestItem`], #1256; [`ScriptItem`], #1296).
    taken: HashSet<usize>,
    /// The placements of the objects that a play's `DelNPC` removed by their names, which their
    /// sectors do not place again (#2758); a save's records remove them again as it loads. Shaddar's
    /// slaves too, once placed: they end with their sector, made again only by a load of a save
    /// that kept them (#2919, #3768).
    removed: HashSet<usize>,
    /// The level that each placement's item lying was made at the first time it was placed,
    /// which its sector's later comings make it at again (`CreateObj`'s, #1125).
    laid: HashMap<usize, u32>,
    /// The placements of the containers that the hero emptied, which their sectors place again
    /// emptied ([`crate::containers::Container`], #1380; docs/decisions/items.md, "Containers
    /// emptied by their placements").
    pub(crate) emptied: HashSet<usize>,
    /// The dialogues' table by name, as the tree's load fills it ([`states::dialogue_table`]),
    /// which the play's records look their dialogues up in (#1021, #5478), and
    /// each entry's icon, as the scripts' `SetIcon`s leave it (#1039).
    dialogues: Vec<String>,
    icons: Vec<i32>,
    /// The dialogue of each creature type that the start's `SetRgnDialog`s give, all of the
    /// region 0 (`0x465280`, #1028).
    region_talks: HashMap<u32, String>,
    /// The sectors' values, which their creatures' levels take, and their fills ([`sectors()`]),
    /// the whole-box `FillRegion` records (`0x47C610`) from start/init scripts, which of them have
    /// already run, runtime `FillRegion` records queued to run on the next placing tick, the
    /// monotone counter of runtime runs, and what each type they make is placed as.
    values: HashMap<(u32, u32), spawning::SpawnValues>,
    fills: HashMap<(u32, u32), Vec<spawning::Fill>>,
    region_fills: Vec<(FillTrigger, RegionFill)>,
    region_fills_done: HashSet<usize>,
    pending_fills: Vec<RegionFill>,
    region_fill_runs: usize,
    templates: HashMap<u32, Placement>,
    /// What each creature type with a model is made of, from which a template of a type that no
    /// fill makes is made when a command spawns one ([`Npcs::template`]).
    types: HashMap<u32, Kind>,
    /// Each creature type's `Creature.pak` class, which picks a fill's factor.
    classes: HashMap<u32, u8>,
    /// The types' names from `tables/type_names.ron`, by type id (`0x8EC328`, `0x43CED0`), used
    /// for door profile fallback (`sfx::door_profile`).
    type_names: HashMap<u32, String>,
    factors: spawning::Factors,
    respawns: Respawns,
    /// The balance's values of the creatures' fight, the templates of the items' values, and the
    /// quality-pass tables used when `CreateNPC` remakes weapons (`0x484DEE`).
    fight: fight::Rules,
    items: fight::Templates,
    sockets: opensacred_rules::drops::Sockets,
    /// The weapon pools, the sectors' `MakeGroup` rules, what each pool's item and each weapon of
    /// the archers' switch is in a hand, and the templates' models' clips by slot, which give the
    /// fills' creatures their items and the clips of what they hold ([`gear_of`], [`rearm`]).
    pools: HashMap<i32, Vec<u32>>,
    rules: HashMap<(u32, u32), Vec<Rule>>,
    gear: HashMap<u32, Gear>,
    slots: HashMap<String, motions::Slots>,
    /// The instruments' models and textures, of [`INSTRUMENTS`].
    instruments: Vec<Option<(String, Option<String>)>>,
    /// The arrows' models, textures and sizes by their types ([`ARROWS`]).
    arrows: HashMap<u32, (String, Option<String>, f32)>,
    /// The fractions of the attack's clips at which they hit, by the clips' names upper-cased
    /// (`MotionDesc +0xA0`, `+0xA4`: `floats_62[1]` and `[2]` of `tables/motions.ron`).
    hits: HashMap<String, [f32; 2]>,
    /// The floats of every clip from its hit points on ([`hit_points`]), of which a creature's
    /// art's clip takes its hit points (`creature_arts`, #2564).
    points: HashMap<String, Vec<f32>>,
    spawned: HashSet<(u32, u32)>,
    /// The sector whose `Enter` ran last, whose `MakeGroup` rules the rules' vector holds
    /// (`0x4939F0` empties it before it runs a sector's `Enter`), by which a `CreateNPC` of the
    /// operand `54` arms its creature ([`BY_RULES`], #3072).
    last_enter: Option<(u32, u32)>,
    /// What became of the creatures that went with their sectors ([`Kept`]).
    kept: Kept,
    /// The queues of the kept creatures away from the world, by their placements, a loaded save's
    /// or left as each went with its sector ([`keep`]), which each takes again as its sector
    /// brings it back ([`Creatures`], #2890, #5300).
    queues: HashMap<usize, SavedQueue>,
    /// What the kept creatures away from the world did as each went with its sector ([`Left`]),
    /// a loaded save's or left as it went ([`leave`]), by their placements, which each takes up
    /// as its sector brings it back ([`take_up`], #5293).
    left: HashMap<usize, Left>,
    /// A loaded save's `Enter` creatures of the sectors that were in the world, by their
    /// placements: where each stood, or none where it was killed, which each takes at its
    /// sector's first coming after the load alone ([`entered_again`], #3761).
    entered: HashMap<usize, Option<Stood>>,
    /// The sectors come in with no creatures kept whose waters' crabs and fish wait for the
    /// sectors about them ([`swimmers`]).
    waters: Vec<(u32, u32)>,
    /// The cells that the creatures made at a `DefPos` of a radius took in this frame's placing,
    /// which the next made there leaves to them ([`spread_cell`], #2442).
    drawn: HashSet<(i32, i32)>,
    /// The level of the hero's riding (the skill 22 with its items' bonus, `0x582450`), an
    /// eighth of which a horse that `CreateNPC` makes takes ([`Self::scripted_level`]),
    /// [`hero_riding`] keeping it.
    riding: u32,
    /// The hero's starting `(level, played, riding)` when the game began (`(1, 0, 0)` for a new
    /// game, or the imported hero's values after `saves::import`; `0x60DB60` → `0x6058A0` before
    /// `0x46F9B0`, docs/re/underworld.md, "The engine's start").
    start_hero: (u32, fight::Played, u32),
    /// Whether `saves::import` just loaded an imported hero whose post-equipment `(level, played,
    /// riding)` should refresh `start_hero` and `default_view_near` before the first `place` pass.
    pending_start_hero: bool,
    /// The seed of the game being played, which the roll of a `CreateNPC`'s level takes with its
    /// cell ([`level_dice`], #3875).
    game: crate::seed::Game,
    /// Random headings for `CreateNPC` records without an explicit heading (`0x482510`;
    /// docs/re/drawing.md, "The models' turn").
    headings: spawning::Rng,
}

pub(crate) use placing::RIDING;
/// The hero's starting `(level, played, riding)` for a fresh level-1 new game.
pub(super) fn default_start_hero() -> (u32, fight::Played, u32) {
    (fight::HERO_LEVEL, fight::Played::default(), 0)
}

/// Where a creature came from, which decides what becomes of it when its sector goes, as the
/// original's sectors' functions keep their creatures (#329, docs/re/spawning.md, "The sectors'
/// functions"). A sector's `Enter` makes its villagers and animals again at every coming in, and
/// they carry none.
#[derive(Component, Clone)]
pub struct Placed {
    /// The sector that placed it.
    at: (u32, u32),
    source: Source,
}

impl Placed {
    /// The index of its kept placement, none for a fill's creature.
    pub(crate) fn kept(&self) -> Option<usize> {
        match self.source {
            Source::Kept(index) => Some(index),
            Source::Filled(_) | Source::RegionFilled(_) => None,
        }
    }

    /// Whether its creature persists across sector exits and area changes (`Source::Kept` or
    /// `Source::RegionFilled`, lacking the `Enter` fill mark `+0x2B8` bit `0x80`).
    pub(crate) fn persistent(&self) -> bool {
        matches!(self.source, Source::Kept(_) | Source::RegionFilled(_))
    }

    /// Records the stable class and trader on a fill-backed horse placement so it respawns as
    /// [`crate::stables::Stabled`] if its sector reloads within the same area.
    pub(crate) fn set_stabled(&mut self, class: u8, trader: &str) {
        if let Source::Filled(placement) | Source::RegionFilled(placement) = &mut self.source {
            placement.horse_class = class;
            placement.stock = Some(trader.to_owned());
        }
    }

    /// Clears stable ownership on a fill-backed horse placement once bought or stolen.
    pub(crate) fn clear_stabled(&mut self) {
        if let Source::Filled(placement) | Source::RegionFilled(placement) = &mut self.source {
            placement.stock = None;
        }
    }

    #[cfg(test)]
    pub(crate) fn test_kept() -> Self {
        Self {
            at: (0, 0),
            source: Source::Kept(0),
        }
    }
}

/// The sector whose first coming after a load brings the creature `entity` back, where that is
/// not the sector it stands in (#4061): an `Enter`'s comes back with its own sector, which makes it
/// again where it stood ([`entered_again`]), wherever it walked; none for a placed one, kept or a
/// fill's, which comes back with the sector it stood in ([`Npcs::remember`], #2453;
/// [`Kept::gone`]), and for one of no placement.
pub(crate) fn brought_back_with(
    world: &bevy::prelude::World,
    entity: Entity,
) -> Option<(u32, u32)> {
    if world.get::<Placed>(entity).is_some() {
        return None;
    }
    let Remakes(placement) = world.get::<Remakes>(entity)?;
    let side = u32::try_from(SIDE).ok()?;
    Some((placement.cell.0 / side, placement.cell.1 / side))
}

/// An untakeable special of the type, an object of category 15 without [`takeable`] (`cSpecial3D`:
/// the signposts 4993 to 4999), which takes a label while Alt is held (`labels`, #1425) and, for
/// signposts, shows the open hand (`cursors`) and runs its `Take:` function when clicked
/// (`0x43F6C0`, `0x53C6B2`; `signposts`).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Special {
    /// Its `items.pak` type id (`0x451300`).
    pub kind: u32,
    /// The `Take:` script function attached by `CreateObj`'s `0x41` (`0x4862C3`, `0x4A71F0`).
    pub take: Option<String>,
}

impl Special {
    /// Signpost and bounty-board types recognised by `0x43F6C0` (`0x1381..=0x1387`, 4993 to 4999):
    /// `items.pak` bit 5 set (`0x4263C0`) and AI state 1 sub-state 8 (`0x53C6B2`).
    pub const SIGNPOSTS: std::ops::RangeInclusive<u32> = 4993..=4999;

    /// Whether this special is one of the interactive signposts or bounty boards (`0x43F6C0`).
    pub fn is_signpost(&self) -> bool {
        Self::SIGNPOSTS.contains(&self.kind)
    }
}

/// The placement a creature was placed of, by its index, which a loaded save's start makes again
/// at the same index (#1958): by it the merchants' stock knows its merchant again after a load
/// (`merchant`, #1959), where its entity is another.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacementIndex(pub usize);

/// The name of a script's object, its `CreateObj`'s `0x01` in lower case, by which a `DelNPC`
/// destroys it (`0x497F80`, #2758); a creature's is its [`ScriptName`].
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct ObjectName(pub String);

#[derive(Clone)]
enum Source {
    /// Any non-sector-`Enter` `CreateNPC` (the start script, a sector's `Init`, a region's `Init`
    /// or `Enter`, or a quest or play-time script), the placement of that index: placed once, it
    /// keeps where it stands and its health, and a killed one does not come back.
    Kept(usize),
    /// A creature that a sector's fill (`FillSector`) made: the sector it stands in keeps it as
    /// that goes, while it lives, and puts it back at its next coming in while the area that
    /// filled last is its own (`0x4954C0`, `0x4939F0`, [`Kept::enter`]).
    Filled(Box<Placement>),
    /// A creature that a `FillRegion` (`0x47C610`, outside an `Enter`) made: lacks the `Enter`
    /// fill mark (`+0x2B8` bit `0x80`, `0x4811B7`), so the sector it stands in keeps it across
    /// sector exits, area changes and saves (`Kept::region_kept`), never evicted by `FillSector`
    /// and never respawned once killed.
    RegionFilled(Box<Placement>),
}

/// A global cell and a floor (or a layer), as the scripts give a position: `(x, y, floor)`.
type Spot = (i32, i32, i32);

/// An object that a script places (a `CreateObj` record), and its logical position: the centre
/// of its `0x04` cell on its level, which the client keeps as the object's position while it
/// draws the model at its `0x20` (`drawn_at`, `0x485C10`, docs/02 §7.3). The cell that a chest
/// takes in the creatures' way, a door's distances, the doors that the creatures choose and the
/// model's place among the sprites go by it, as the client chains the object into its cell's
/// list (`0x5FCCB0`) that the row walk draws (`0x62AE90`); the model and its shadow by the
/// entity's `Transform`.
#[derive(Component)]
pub struct Object {
    pub at: Vec3,
    /// The level it stands on: the ground, or a building's floor, which a walk to it goes onto
    /// (`containers::pick`, #1978).
    pub level: Level,
}

/// An NPC's model root.
#[derive(Component)]
pub struct Npc {
    gltf: Handle<Gltf>,
    /// Its model's file, by which its clips of any slot are found (`motions`).
    model: String,
    /// The clips it plays, by name.
    names: ClipNames,
    graph: Option<Clips>,
    /// The entity of its model's animation player, once it has its clips.
    player: Option<Entity>,
    /// Whether both its hands are empty, and the instrument it took, of [`INSTRUMENTS`].
    hands_empty: bool,
    instrument: Option<usize>,
    /// How its strike's hits fall by what it holds ([`Hits`]).
    hits: Hits,
    /// The factor of its walk and run speeds and of their clips' rate, its pace's
    /// (`opensacred_rules::fight::Combat::pace_factor`, #599), excluding effect 15's time factor
    /// so `npc_time::slow` does not double-scale clips (#6120).
    pace: f32,
    /// Effect 15's time factor (`opensacred_rules::fight::time_factor`, `0x537160`, 1.0 without
    /// effect 15), combined with [`Self::pace`] in [`repace`] for world travel speed while
    /// `npc_time::slow` applies it once to playing clips (#6120).
    time: f32,
    /// Its effective movement scale (`pace * time`) and its walk, run and flight speeds before a
    /// zero scale stilled them (effect 58 or 15), from which [`repace`] makes them anew as the
    /// scale comes back (#4113).
    stilled: Option<(f32, [f32; 3])>,
}

/// How a creature's strike's hits fall by what it holds (`0x4EA1F0`, `0x4EA3F0`): the class of
/// what it holds, by which a clip of one hit point hits twice with two weapons, and its hits' share
/// of a strike, halved with two weapons (`opensacred_rules::fight::Holds::share`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hits {
    class: u8,
    share: f32,
}

/// What an NPC gives up to a tool that plays its clips alone ([`Npc::give_up_player`]).
pub(crate) struct GivenUp {
    /// Its model's animation player.
    pub player: Entity,
    /// The player's graph.
    pub graph: Handle<AnimationGraph>,
    /// Its model.
    pub gltf: Handle<Gltf>,
    /// The name of the clip that it stands in, none for its model's first.
    pub stands_in: Option<String>,
}

impl Npc {
    /// A bare [`Npc`] marker for unit tests that check creature filters.
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: None,
            player: None,
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.0,
            time: 1.0,
            stilled: None,
        }
    }

    /// Its hits' share of a strike: a half with two weapons ([`Hits`]).
    pub(crate) fn share(&self) -> f32 {
        self.hits.share
    }

    /// The entity of its model's animation player, once it has its clips.
    pub(crate) fn player(&self) -> Option<Entity> {
        self.player
    }

    /// Gives its animation player up to a tool that plays it alone, the stand (`stage`): the
    /// player, its graph, its model and the name of the clip that it stands in, once it has its
    /// clips. The clips' systems ([`stance`], [`script_clips`], [`instrument`], [`hit_layer`])
    /// find no player of its from then on.
    pub(crate) fn give_up_player(&mut self) -> Option<GivenUp> {
        let graph = self.graph.as_ref()?.graph.clone();
        let player = self.player.take()?;
        Some(GivenUp {
            player,
            graph,
            gltf: self.gltf.clone(),
            stands_in: self.names.stand.clone(),
        })
    }

    /// An NPC of no model whose clips `player` plays, for the tests of other modules.
    #[cfg(test)]
    pub(crate) fn with_player(player: Entity) -> Self {
        Self {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: None,
            player: Some(player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.0,
            time: 1.0,
            stilled: None,
        }
    }

    /// An NPC of no model whose clip names come from `slots` for `class` and `creature`, for the
    /// tests of other modules.
    #[cfg(test)]
    pub(crate) fn with_slots(slots: &motions::Slots, class: u8, creature: u32) -> Self {
        Self {
            names: ClipNames::of(slots, class).of_creature(creature),
            ..Self::with_player(Entity::PLACEHOLDER)
        }
    }

    /// An NPC of no model whose clips `player` plays, its dying clip the slot 173 at `node`, for
    /// the tests of other modules.
    #[cfg(test)]
    pub(crate) fn dying_by(player: Entity, node: AnimationNodeIndex) -> Self {
        Self {
            graph: Some(Clips {
                graph: Handle::default(),
                idle: node,
                walk: None,
                run: None,
                fly: None,
                stance: None,
                idle_again: node,
                stance_again: None,
                talk: None,
                fun: [None; 4],
                attacks: Vec::new(),
                dying: vec![(opensacred_rules::undead::DYING_A, node)],
                scripted: HashMap::new(),
                layered: None,
            }),
            ..Self::with_player(player)
        }
    }

    /// An NPC of no model whose moving clips `walk` and `run` `player` plays, for the tests of
    /// other modules.
    #[cfg(test)]
    pub(crate) fn moving_by(
        player: Entity,
        graph: Handle<AnimationGraph>,
        (walk, walk_name): (AnimationNodeIndex, &str),
        (run, run_name): (AnimationNodeIndex, &str),
    ) -> Self {
        Self {
            names: ClipNames {
                walk: Some(walk_name.to_owned()),
                run: Some(run_name.to_owned()),
                ..ClipNames::default()
            },
            graph: Some(Clips {
                graph,
                idle: walk,
                walk: Some(walk),
                run: Some(run),
                fly: None,
                stance: None,
                idle_again: walk,
                stance_again: None,
                talk: None,
                fun: [None; 4],
                attacks: Vec::new(),
                dying: Vec::new(),
                scripted: HashMap::new(),
                layered: None,
            }),
            ..Self::with_player(player)
        }
    }

    /// Its model's glTF, whose load a script's `wait ready` waits for (`drawn`, #3909).
    pub(crate) fn gltf_id(&self) -> AssetId<Gltf> {
        self.gltf.id()
    }

    /// Its attack's first slot, which one of its fidgets plays ([`Self::fidget_slot`]).
    pub(crate) fn attack_slot(&self) -> u16 {
        self.names.attack_slot
    }

    /// The slot of the clip that its fidget `fidget` plays (`0x54EA30`, #1364): a fun clip's own,
    /// or its attack's first.
    pub(crate) fn fidget_slot(&self, fidget: minds::Fidget) -> u16 {
        match fidget {
            minds::Fidget::Fun(slot) => slot,
            minds::Fidget::Attack => self.names.attack_slot,
        }
    }

    /// Whether its model has a dying clip in the slot 173 (`0x426250(type, 0xAD)`, `0x4117B0`),
    /// without which its body vanishes at its first tick of lying (`bodies`, #2514).
    pub(crate) fn falls(&self) -> bool {
        !self.names.unfallen
    }

    /// The factor of its walk and run speeds and of their clips' rate ([`repace`]), without effect
    /// 15's time factor (#6120).
    pub fn pace(&self) -> f32 {
        self.pace
    }

    /// Its effect 15 time factor (`0x537160`, 1.0 without effect 15; [`repace`], #6120).
    pub(crate) fn time(&self) -> f32 {
        self.time
    }

    /// The slot of its parry, where its model has its defending clip (#2487).
    pub(crate) fn defend_slot(&self) -> Option<u16> {
        self.names.defend
    }

    /// Whether its model has the flyer's slot 179 (`*_FLY_LOOP`, `0x426250`, `0x4117B0`).
    pub(crate) fn has_fly_slot(&self) -> bool {
        self.names.fly.is_some()
    }

    /// The slot of its dying clip `choice`, as [`die`] plays it, where its model has dying
    /// clips and they are made.
    pub(crate) fn dying_slot(&self, choice: u32) -> Option<u16> {
        let graph = self.graph.as_ref()?;
        graph
            .dying
            .get(usize::try_from(choice).ok()? % graph.dying.len().max(1))
            .map(|&(slot, _)| slot)
    }

    /// Whether its dying clip `choice`, as [`die`] plays it, has played to its end: at once for
    /// a model of none, never before its clips are made.
    pub(crate) fn died(&self, choice: u32, players: &Query<&AnimationPlayer>) -> bool {
        let (Some(graph), Some(player)) = (&self.graph, self.player) else {
            return false;
        };
        let Some(&(_, node)) = graph
            .dying
            .get(usize::try_from(choice).unwrap_or(0) % graph.dying.len().max(1))
        else {
            return true;
        };
        players.get(player).is_ok_and(|player| {
            player
                .animation(node)
                .is_some_and(|clip| clip.is_finished())
        })
    }

    /// The clip that its walk `walk` plays now, its animation player, its node and its name, and
    /// whether it runs (`steps`).
    pub(crate) fn walking(&self, walk: &Walk) -> Option<(Entity, AnimationNodeIndex, &str, bool)> {
        let graph = self.graph.as_ref()?;
        let node = graph.moving(walk)?;
        let runs = walk.runs && graph.run.is_some();
        let name = if runs {
            self.names.run.as_deref()
        } else {
            self.names.walk.as_deref()
        }?;
        Some((self.player?, node, name, runs))
    }

    /// The clip that a horse carried under its rider plays now by its gait `steered` (`riding`,
    /// #2299; its walk, or its run where `Some(true)`), as [`Self::walking`] tells a walk's;
    /// none where it stands (`steps`, #1180).
    pub(crate) fn steered(
        &self,
        steered: &Steered,
    ) -> Option<(Entity, AnimationNodeIndex, &str, bool)> {
        let graph = self.graph.as_ref()?;
        let runs = steered.0? && graph.run.is_some();
        let (node, name) = if runs {
            (graph.run?, self.names.run.as_deref()?)
        } else {
            (graph.walk?, self.names.walk.as_deref()?)
        };
        Some((self.player?, node, name, runs))
    }
}

/// An NPC that plays its talk once where it stands (`*_TALK_A`, slot 177; `ai`'s meetings).
#[derive(Component)]
pub struct Talks;

/// Notes the quests' items and the scripts' other lying items that the hero took, which their
/// sectors place no more (#1256, #1296).
fn taken_items(
    (mut taken, mut items): (
        MessageReader<crate::pickup::TakenForQuest>,
        MessageReader<crate::pickup::TakenPlaced>,
    ),
    mut npcs: ResMut<Npcs>,
) {
    for taken in taken.read() {
        if let Some(index) = taken.index {
            npcs.taken.insert(index);
        }
    }
    for taken in items.read() {
        npcs.taken.insert(taken.0);
    }
}

/// Clears queued script NPC command resources when leaving a game so they cannot leak into the
/// next game or load.
fn clear_queues(
    mut area_changes: ResMut<AreaChanges>,
    mut morphs: ResMut<Morphs>,
    mut script_attacks: ResMut<ScriptAttacks>,
    mut group_gotos: ResMut<PendingGroupGotos>,
) {
    area_changes.0.clear();
    morphs.0.clear();
    script_attacks.0.clear();
    group_gotos.0.clear();
}

/// The NPCs' chained systems in [`Step::Npcs`], from script records and remakes through rider
/// dismounts, death, stances, and equipping: peer systems in [`Step::Npcs`] that issue deferred
/// commands on creatures run after this set so they never touch an entity despawned here.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Updated;

/// The NPCs and objects that the scripts and the fills place: placed as their sectors come in,
/// animated, walked, retextured and equipped.
pub struct NpcsPlugin;

impl Plugin for NpcsPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_arch = "wasm32")]
        web_pose::install(app);
        app.init_resource::<Retextured>()
            .init_resource::<DyingDice>()
            .add_message::<ArtHit>()
            .init_resource::<AreaChanges>()
            .init_resource::<Morphs>()
            .init_resource::<ScriptAttacks>()
            .init_resource::<PendingGroupGotos>()
            .add_systems(
                bevy::prelude::OnExit(crate::game::AppState::InGame),
                clear_queues,
            )
            .add_observer(retexture)
            .add_observer(equipment_ready)
            .add_observer(keep)
            .add_observer(named)
            .add_systems(
                Update,
                (
                    equipping::prune_retextured,
                    tick.run_if(bevy::prelude::in_state(crate::game::AppState::InGame)),
                ),
            )
            .add_observer(hear_again)
            .add_systems(
                Update,
                (
                    (script_records, finale_shaddar).chain(),
                    taken_items,
                    (region_changes, morph).chain(),
                    script_states,
                    script_healths,
                    // The building's: the sectors' NPCs placed, their items given their models.
                    (
                        hero_riding,
                        place
                            .in_set(crate::fixed_step::Builds)
                            .run_if(bevy::prelude::not(
                                bevy::prelude::resource_exists::<crate::saves::Chosen>,
                            ))
                            .run_if(bevy::prelude::not(
                                bevy::prelude::resource_exists::<crate::saves::Restore>,
                            )),
                        take_up,
                        group_gotos,
                    )
                        .chain(),
                    rearm,
                    // The building's: an NPC's model given its clips, then its pose.
                    (posed, animate).chain().in_set(crate::fixed_step::Builds),
                    door_clips,
                    (take_steps, take_hero_steps, cinema_holds).chain(),
                    (stand_open, swing).chain(),
                    (walk, carry_riders).chain(),
                    put,
                    instrument,
                    (hold_shots, strike).chain(),
                    die,
                    (
                        script_clips,
                        hero_script_clips,
                        turn_emerged,
                        big_demons_stand,
                    )
                        .chain(),
                    (stance, paced).chain(),
                    equip.in_set(crate::fixed_step::Builds),
                    bind_worn.in_set(crate::fixed_step::Builds),
                )
                    .chain()
                    .in_set(Updated)
                    .in_set(Step::Npcs),
            )
            .add_systems(
                Update,
                first_fight
                    .after(Step::HeroMove)
                    .before(fight::resolve)
                    .in_set(crate::frame::Playing)
                    .in_set(crate::frame::Unpaused),
            )
            .add_systems(
                Update,
                earn.after(fight::resolve)
                    .before(Step::Sectors)
                    .in_set(crate::frame::Playing)
                    .in_set(crate::frame::Unpaused),
            );
    }
}

impl Npcs {
    /// Resolves motion slot `slot` on `model` (`motions::Slots::resolve_slot`), returning its clip
    /// name and whether it is an `0x4118B0` stand-in (timed by `LACKING` record 0, factor `1.0`).
    pub(crate) fn resolve_slot(&self, model: &str, slot: u16) -> Option<(&str, bool)> {
        self.slots.get(model)?.resolve_slot(slot)
    }
}

#[cfg(test)]
impl Npcs {
    /// The creatures' tables of no placement, no record and no item, but the arrows of the types
    /// `arrows` of a model each, for the other modules' tests.
    pub(crate) fn bare(arrows: &[u32]) -> Self {
        let mut npcs = tests::bare_npcs();
        for &kind in arrows {
            npcs.arrows
                .insert(kind, (String::from("arrow.glb"), None, 10.0));
        }
        npcs
    }

    /// Bare tables holding only the given dialogue `(name, icon)` entries (with the empty
    /// sentinel at index 0, matching `0x46F9B0`), for the other modules' tests.
    pub(crate) fn with_icons(entries: &[(&str, i32)]) -> Self {
        let mut npcs = tests::bare_npcs();
        if !entries.is_empty() {
            npcs.dialogues.push(String::new());
            npcs.icons.push(0);
        }
        for &(name, icon) in entries {
            npcs.dialogues.push(name.to_owned());
            npcs.icons.push(icon);
        }
        npcs
    }

    /// Bare tables holding only the given `(item, kind, model)` weapon entries, for the other
    /// modules' tests.
    pub(crate) fn with_test_weapons(weapons: &[(u32, u8, &str)]) -> Self {
        let mut npcs = tests::bare_npcs();
        for &(item, kind, model) in weapons {
            npcs.gear.insert(
                item,
                Gear {
                    category: WEAPON,
                    kind: Some(kind),
                    parent: 0,
                    model: Some(model.to_owned()),
                    texture: None,
                    counts: true,
                    sound: 0,
                    size: 50.0,
                    group: 0,
                    ogre: false,
                },
            );
        }
        npcs
    }
}

#[cfg(test)]
mod tests;

#[cfg(target_arch = "wasm32")]
mod web_pose {
    use super::Npc;
    use bevy::animation::{AnimatedBy, advance_animations, animate_targets};
    use bevy::ecs::entity::{EntityHashMap, EntityHashSet};
    use bevy::prelude::*;

    #[derive(Resource, Default)]
    struct DeferredPoses {
        distant: EntityHashSet,
        next: EntityHashSet,
        // Key by the bone's full generational ID. Never reuse a previous
        // player's link if the scene replaced or removed AnimatedBy.
        links: EntityHashMap<Entity>,
    }

    pub(super) fn install(app: &mut App) {
        app.add_systems(
            PostUpdate,
            defer.after(advance_animations).before(animate_targets),
        );
        // Diagnostic control for the frame benchmark. Rebind every distant
        // target every frame, as on builds without persistent pose links.
        if js_sys::Reflect::get(&js_sys::global(), &"sacredRefreshPoses".into())
            .ok()
            .and_then(|v| v.as_bool())
            == Some(true)
        {
            app.add_systems(
                PostUpdate,
                refresh
                    .after(animate_targets)
                    .before(bevy::transform::TransformSystems::Propagate),
            );
        }
        app.init_resource::<DeferredPoses>();
    }

    fn refresh(mut targets: Query<&mut AnimatedBy>, mut state: ResMut<DeferredPoses>) {
        state.distant.clear();
        for (id, player) in state.links.drain() {
            if let Ok(mut link) = targets.get_mut(id)
                && link.0 == Entity::PLACEHOLDER
            {
                link.bypass_change_detection().0 = player;
            }
        }
    }

    // Only suspend bone curves. Animation clocks, transition weights and AI
    // keep advancing. Restore before evaluation on the first visible frame.
    fn defer(
        cameras: Query<(&Transform, &Projection), crate::iso::Eye>,
        actors: Query<(&Transform, &Npc)>,
        mut targets: Query<(Entity, &mut AnimatedBy)>,
        mut removed: RemovedComponents<AnimatedBy>,
        mut state: ResMut<DeferredPoses>,
    ) {
        let state = &mut *state;
        for id in removed.read() {
            state.links.remove(&id);
        }
        state.next.clear();
        if let Ok((eye, Projection::Orthographic(view))) = cameras.single()
            && view.area.width() > 1.0
        {
            let bounds = view.area.inflate(8.0 * crate::iso::CELL);
            let rotation = eye.rotation.inverse();
            for (at, npc) in &actors {
                if let Some(player) = npc.player {
                    let local = rotation * (at.translation - eye.translation);
                    if !bounds.contains(local.truncate()) {
                        state.next.insert(player);
                    }
                }
            }
        }
        let changed = state.next != state.distant;
        std::mem::swap(&mut state.next, &mut state.distant);
        if state.distant.is_empty() && state.links.is_empty() {
            return;
        }
        for (id, mut link) in &mut targets {
            if !changed && !link.is_changed() {
                continue;
            }
            if link.0 == Entity::PLACEHOLDER {
                if let Some(&player) = state.links.get(&id)
                    && !state.distant.contains(&player)
                {
                    link.bypass_change_detection().0 = player;
                    state.links.remove(&id);
                }
            } else if state.distant.contains(&link.0) {
                state.links.insert(id, link.0);
                link.bypass_change_detection().0 = Entity::PLACEHOLDER;
            } else {
                state.links.remove(&id);
            }
        }
    }
}
