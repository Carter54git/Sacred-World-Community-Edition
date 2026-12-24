//! The scripts' records that place the NPCs and objects, read: their kinds and tags
//! ([`CREATE_NPC`], [`DIALOGUE`]), a heading in degrees ([`heading`], [`degrees`]), where a
//! `CreateObj` is drawn ([`drawn_at`], [`model_position`]), the start's records
//! ([`start_records`], [`start_position`]), the sectors' functions ([`sectors()`],
//! [`sector_function`]) and a `CreateNPC`'s names and tags ([`name_of`], [`script_group`],
//! [`level_tag`]).
//!
//! What the operands mean is read off the data (**hypothesis**, docs/02 §7.3): the first `0x02` is
//! the creature, which is also the `items.pak` slot of its model, the further `0x02` its equipment;
//! `0x04` its position, a `DefPos` record's name or a global cell; `0x03` a heading in degrees, an
//! angle on the screen ([`heading`]); a `CreateObj` names its trigger and its contents in `0x29` and
//! `0x41`.

use super::*;

/// Record types of the scripts (`opensacred_data::netscript::KEYWORDS`).
pub(super) const CREATE_NPC: u16 = 1;
pub(super) const CREATE_OBJ: u16 = 8;
/// The record that puts items on a creature (`EquipNPC`, `0x481D80`; #2752).
pub(super) const EQUIP_NPC: u16 = 7;
pub(super) const SET_NPC_STATE: u16 = 3;
pub(super) const SET_HP: u16 = 52;
/// The record that sets a creature's base attribute (`SetCV`, `0x48DF30`; #3873).
pub(super) const SET_CV: u16 = 103;
pub(super) const DEL_NPC: u16 = 55;
pub(super) const SET_GROUP_STATE: u16 = 73;
pub(super) const SET_ICON: u16 = 86;
pub(super) const SET_RGN_DIALOG: u16 = 106;
pub(super) const TELEPORT: u16 = 46;
pub(super) const REGION_CHANGE: u16 = 116;
/// The prefix of a position that names a creature's place (`CPOS:HERO`, `CPOS:res:17190`).
pub(super) const CREATURE_POSITION: &str = "cpos:";
/// The operand of a `SetGroupState` that removes its group's living creatures (`0x49E760`).
pub(super) const REMOVES: u8 = 0x51;
/// The operand of a `CreateNPC` or a `SetNPCState` that names its dialogue, and that of a
/// `SetNPCState` that gives its number (`0x48BB40`).
pub(super) const DIALOGUE: u8 = 0x09;
pub(super) const DIALOGUE_NUMBER: u8 = 0x0A;
/// The operand of a `SetNPCState` that gives its creature's home, a global cell and its floor
/// (`0x461540`, `+0x2B9`).
pub(super) const HOME: u8 = 0x4D;
/// The tags of `CreateNPC` that make a trader, and its bits of `+0x200`: the smiths, the
/// merchants, the wizards and one with a dialogue stamped (`0x484326`…; docs/re/ai.md, "The
/// roll").
pub(super) const TRADES: [(u8, u32); 4] = [
    (0x23, quests::SMITH),
    (0x24, quests::MERCHANT),
    (0x25, quests::WIZARD),
    (0x64, quests::TRADER),
];
/// The tag of a trader whose dialogue `CreateNPC` stamps (`0x4843AF`).
pub(super) const STAMPED: u8 = 0x64;
/// The tag of `CreateNPC` and `SetNPCState` whose number above 0 lets a dead follower rise
/// (`+0x2B7` bit `0x08`), and whose 0 alone lets a `CreateNPC`'s type take its area's
/// `RegionChange` list, the value −1 where the record has no such tag (`0x482F41`, #1102).
pub(super) const RISES: u8 = 0x6B;
/// The tag of `CreateNPC` that makes its creature peaceful whatever comes before and plays its
/// clip of [`EMERGING`] once (`0x4827EA`, `0x4833CE`: the standing action's sub-state `0x65`, and
/// the event `0x109` of the state 13, its glow; #2461), and gives it `+0x200` bit `0x10`
/// (`opensacred_rules::minds::Mind::emerges`).
pub(super) const EMERGES: u8 = 0x8D;
/// The tag of `CreateNPC` and `SetNPCState` that marks its creature a vision, as the creature
/// maker marks the types of `opensacred_rules::spells::VISIONS` (the object's `+0x14` bit
/// `0x200000`, `0x48290F`, `0x4836BE`; docs/re/drawing.md, "The visions"; #3064).
pub(super) const VISION: u8 = 0xA1;
/// The tag of `SetNPCState` that lets its creature's body go (`0x46224D`–`0x4622B6`, #3445).
pub(super) const RELEASES: u8 = 0x80;
/// The tag of `SetNPCState` that shows white butterflies over its creature's head for its seconds
/// (`0x462180`, #3446).
pub(super) const BUTTERFLIES: u8 = 0x7F;
/// The operand of `CreateNPC` whose value of 0 or more arms its creature by the `MakeGroup` rules
/// that the last `Enter` left, as a fill's (`sdk_CREATENPC` at `0x48488E`, `0x47F8E0`; #3072).
pub(super) const BY_RULES: u8 = 0x54;
/// The clip's slot that [`EMERGES`] plays, at the rate 1.0, once.
pub(super) const EMERGING: u16 = 154;
/// The big demon (`TYPE_NPC_BIG_DEMON`), which turns hostile as its clip of [`EMERGING`] ends
/// (`0x544EAE`): its side 2, its flags word's bit 0.
pub(super) const BIG_DEMON: u32 = 53;
/// The operand that `scripts` adds to a `CreateNPC` of the play for each area whose
/// `RegionChange` list turns its type as it runs (#1063): the area, the new type and the pair's
/// flags (`quests::Turn`), as `I32x3`; past the scripts' last tag, `0xA1`.
pub(crate) const AREA_TURN: u8 = 0xF0;
/// The tags of `CreateNPC` that set `+0x200` bit `0x200` (`0x482510`), which keeps a creature
/// out of its first update's flags (`opensacred_rules::minds::Mind::first_update`).
pub(super) const KEEPS: [u8; 4] = [0x1A, 0x70, 0x71, 0x72];
/// The tag of a `CreateNPC` whose number puts its creature in that group (`+0x249`, through
/// `0x4A9EF0`, at `0x483A46`), and the bit that keeps the scripts' groups apart from the fills'
/// packs' numbers ([`script_group`]).
pub(super) const GROUP: u8 = 0x11;
pub(crate) const SCRIPT_GROUP: u32 = 0x8000_0000;
/// The tags of a creature's death's function (`CreateNPC`, `SetNPCState`; #656), `0x05`, and of
/// its sight function, `0x60`, kept as `See:` and its name (#1025), which also sets the flags
/// word's bit `0x400000`, by which the creature's first sight of the hero runs it
/// ([`minds::SIGHT`], #2475).
pub(super) const ON_DEATH: u8 = 0x05;
pub(super) const ON_SIGHT: u8 = 0x60;
/// The tags of `CreateNPC` and `SetNPCState` that hire their creature as the hero's follower or
/// let it go, and the bits of their record's that each sets and clears, which add up (the reader
/// `0x48BB40`; #657): `0x100` hires, `0x200` keeps the follower fighting, `0x400` lets it go.
pub(super) const HIRES: [(u8, u32, u32); 5] = [
    (0x37, 0x100, 0),
    (0x4B, 0x300, 0),
    (0x71, 0x900, 0),
    (0x39, 0x400, 0x300),
    (0x65, 0x400, 0x200),
];
/// The tag of the trader whose stock of horses a `SetNPCState`'s creature joins (#658).
pub(super) const STOCK: u8 = 0x63;
/// The operand of a `CreateNPC` that gives its creature's level, or makes it a boss
/// (`0x482510`, `fight::tagged_level`).
pub(super) const LEVEL: u8 = 0x1F;
pub(super) const DEF_POS: u16 = 23;
/// `FillRegion` (`0x47C610`, sharing its handler with [`FILL_SECTOR`]).
pub(super) const FILL_REGION: u16 = 35;
pub(super) const CREATE_TRIGGER: u16 = 48;
pub(super) const TRIGGER_PATCH: u16 = 50;
pub(super) const FILL_SECTOR: u16 = 51;
pub(super) const SPAWN_VALUES: u16 = 100;
/// `Waffenpool`.
pub(super) const WEAPON_POOL: u16 = 114;
pub(super) const MAKE_GROUP: u16 = 115;
/// The tags of `CreateTrigger` that set and clear bit 0 of the trigger's state, its open bit, and
/// that lock it, clearing bit 0 and setting `0x8000`, and unlock it (`0x496520`).
pub(super) const OPEN: u8 = 0x26;
pub(super) const CLOSED: u8 = 0x27;
pub(super) const LOCKED: u8 = 0x2C;
pub(super) const UNLOCKED: u8 = 0x2D;
/// `CreateObj`'s operand that names its trigger.
pub(super) const TRIGGER: u8 = 0x29;
/// `CreateObj`'s operand of the object's world position, `(x, y, layer)` (`0x485C10`).
pub(super) const WORLD_POSITION: u8 = 0x20;
pub(super) const START_POSITION: u16 = 45;
pub(super) const NPC_GOTO: u16 = 72;
/// `NPC_Goto`'s tag of a walk at a walk: its count of orders starts at 1 (`0x49E210`, #1892).
pub(super) const STROLLS: u8 = 0x66;
/// The records that turn the scripts' anim mode on and off (`SetAnimMode`, `SetCinemaMode`,
/// `SetPlayMode`; the mode word `0xAB73DC`), under which a creature's walks and teleports wait
/// their turns in its queue ([`ScriptQueue`], #1220).
pub(crate) const SET_ANIM_MODE: u16 = 88;
pub(super) const SET_PLAY_MODE: u16 = 89;
pub(super) const SET_CINEMA_MODE: u16 = 134;
/// `PlayAnim` (`0x4A2550`): a creature plays a clip of its model's slot (#1277).
pub(super) const PLAY_ANIM: u16 = 91;
/// `PlaySound` (`0x4A9730`): under the anim mode, its sound waits its turn in the queue of the
/// creature of its second `0x01` (#1826).
pub(super) const PLAY_SOUND: u16 = 104;
/// `Morph` (`0x4A15A0`): a creature's type replaced (#1829).
pub(super) const MORPH: u16 = 79;
/// `Partikel` (`0x4A8BB0`): under the anim mode, its effect waits its turn in the queue of the
/// creature of its second `0x01` (the kind 13, #1890).
pub(super) const PARTIKEL: u16 = 99;
/// `Attack` (`0x4A2B40`): a creature or a group sent at a creature, the hero or a group (#1830).
pub(super) const ATTACK: u16 = 92;
/// `Attack`'s art or spell by name (`+0xA880`), which #1831 follows; `ECS_NOSPELL` is none.
pub(super) const ART: u8 = 0x67;
/// `CreateNPC`'s name of the one weapon whose strikes its creature takes (`0x482D48`; the effect
/// 54, `fight::QuestWeapon`).
pub(super) const QUEST_WEAPON: u8 = 0x9D;
pub(super) const NO_SPELL: &str = "ecs_nospell";
/// The art of an `Attack` that teleports its creature, `PHASEN` (the reader's 1, #1831).
pub(super) const TELEPORTS: &str = "ecs_teleport";

/// The spells that the records' reader gives the names of [`ART`] (`0x473306` on), each name
/// whole and case aside; [`NO_SPELL`] is [`NO_SPELL_VALUE`] (#1869).
pub(super) const SPELL_NAMES: [(&str, u8); 26] = [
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
/// The value that the records' reader gives [`NO_SPELL`] (`0x473306` on).
pub(super) const NO_SPELL_VALUE: i32 = -1;
/// The summon's name, which the reader takes by its first 13 letters, a type after a space
/// kept apart (`+0x261`): the spell 3.
pub(super) const SUMMONS: &str = "ecs_bigsummon";
/// What the reader gives a name it does not know, which it starts from (`0x4732B0`).
pub(super) const UNKNOWN_SPELL: u8 = 0xFF;

/// The value that the records' reader gives an [`ART`] named `name` (`0x473306` on): the summon's
/// 3, [`SPELL_NAMES`]', [`NO_SPELL_VALUE`] for [`NO_SPELL`], else [`UNKNOWN_SPELL`].
pub(super) fn script_spell(name: &str) -> i32 {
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
pub(super) enum Given {
    /// Its spell (`+0x2B6`), the low byte of the reader's value: 255 a magician's chooser takes
    /// for a spell of none (`casts::mage_spell`).
    Spell(u8),
    /// Its mark cleared (`+0x25F` 0): it runs no specials and fights hand to hand.
    Unmarked,
}

/// What a creature keeps of a `CreateNPC`'s [`ART`] of the reader's value `value`: the mark
/// cleared for [`NO_SPELL_VALUE`] (`0x483D01`), else the value's low byte (`0x483D0A`).
pub(super) fn created_spell(value: i32) -> Given {
    if value == NO_SPELL_VALUE {
        Given::Unmarked
    } else {
        Given::Spell(low_byte(value))
    }
}

/// What a creature that a `MakeGroup` rule equips keeps of the rule's spell of the reader's value
/// `value`, which the rule keeps whole (`0x4AB940`): the mark cleared for [`UNKNOWN_SPELL`]
/// (`0x47F08A`), else the value's low byte, 255 for [`NO_SPELL_VALUE`] (`0x47F09B`).
pub(super) fn ruled_spell(value: i32) -> Given {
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
pub(super) fn stated_spell(value: i32) -> Option<Given> {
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

/// The low byte of a reader's value.
fn low_byte(value: i32) -> u8 {
    value.to_le_bytes()[0]
}
/// The operand that `npcs` adds to a `Morph` that waited its turn in its creature's queue as it
/// hands it to the world's records ([`take_steps`]): its level and health kept (the step
/// `0x59F266`); past the scripts' last tag, beside [`AREA_TURN`].
pub(super) const QUEUED_MORPH: u8 = 0xF1;
/// `ActObj` (`0x4A4310`): a creature opens or closes an object's door (#1827).
pub(super) const ACT_OBJ: u16 = 93;
/// The tags of an `ActObj` that close the door, the others opening it, as does none
/// (`0x4A4310`); the last of them counts.
pub(super) const CLOSES: [u8; 4] = [0x06, 0x10, 0x27, 0x2C];
pub(super) const OPENS: [u8; 4] = [0x07, 0x0F, 0x26, 0x2D];
/// The other records that wait their turn in a creature's queue under the anim mode, and the
/// rank of the `0x01` that names the creature: `Attack` the first (docs/re/netscript.md, "The
/// other kinds, the waits and the cinema").
pub(super) const QUEUED_OTHERS: [(u16, usize); 1] = [(92, 0)];
/// `Wait` (`0x4A1F20`): the first `0x01` the creature whose queue takes it, the second the other,
/// one of the tags `0x58` to `0x5F` its condition (#1279).
pub(super) const WAIT: u16 = 90;
/// The slots of a scripts' clip that end 0.2 s before the clip does (`0x545204`): the defending
/// row.
pub(super) const DEFENDING: std::ops::RangeInclusive<u16> = 53..=65;

/// What a woman's type's `items.pak` name holds, as written (`0x955778`, `0x4FC490`).
pub(super) const WOMAN: &str = "_FEM";

pub(super) fn value_i32(value: &Value) -> Option<i32> {
    match value {
        Value::I32(v) => Some(*v),
        _ => None,
    }
}

/// The direction on the ground of a heading in degrees, as the client turns it (`0x44DDC0`): the
/// direction `(cos, sin)` on the screen, 0° to the right and 90° down, which `0x622660` takes
/// back through the projection of the cells, a cell's x running `(48, 24)` pixels and its y
/// `(−48, 24)`, into the grid's axes (docs/02 §7.3). The model then shows at that angle on the
/// screen.
pub(crate) fn heading(degrees: f32) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec3::new(cos + 2.0 * sin, 0.0, 2.0 * sin - cos).normalize()
}

/// The heading in degrees of a direction on the ground, [`heading`]'s inverse: its `x` and `z`
/// are `cos + 2 sin` and `2 sin − cos` of the heading at some scale (#3744).
pub(crate) fn degrees(direction: Vec3) -> f32 {
    let (sin, cos) = (
        (direction.x + direction.z) / 4.0,
        (direction.x - direction.z) / 2.0,
    );
    sin.atan2(cos).to_degrees()
}

/// The heading in degrees that a model turned by `rotation` faces ([`hero::facing`]'s model faces
/// +X in its bind pose).
pub(crate) fn heading_of(rotation: Quat) -> f32 {
    degrees(rotation * Vec3::X)
}

/// The heading a placement faces: an object's when above 0, else its item's own angle, which
/// it takes as it is made (`CreateObj`'s handler `0x485C10` turns it only for a heading above
/// 0); an NPC's, or 0 without one, where the client takes a random one (`0x482510`).
pub(super) fn facing_degrees(object: bool, heading: Option<f32>, angle: f32) -> f32 {
    match (object, heading) {
        (true, Some(heading)) if heading > 0.0 => heading,
        (true, _) => angle,
        (false, heading) => heading.unwrap_or(0.0),
    }
}

/// Where a `CreateObj`'s model is drawn: its world position `0x20`, `(x, y)` in world units on the
/// ground, the game's x and z, if it has one. The client keeps the object's position at its
/// `0x04` cell's centre (`0x487130`) and sets the floats `+0xCC…+0xD4` from `0x20` with the
/// object's flag `0x800000` (`0x485C10`): where the model is drawn, by which 1,114 of the 1,125
/// doors' leaves stand in their doorways, every gate centred on its model's origin among them,
/// against 997 at their cells' centres, and the others on raised doorways too, seen at height 0
/// (`model_position`, docs/02 §7.3). The third number is no height: it repeats the cell's layer
/// in every record of the Seraphim's tree.
pub(super) fn drawn_at(ops: &[opensacred_data::netscript::Operand]) -> Option<Vec2> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (WORLD_POSITION, Value::I32x3([x, y, _])) => Some(Vec2::new(*x as f32, *y as f32)),
        _ => None,
    })
}

/// Converts raw tag `0x20` world coordinates `(x, y, layer)` into `(cell_x, cell_y, layer)` by
/// the `Teleport`/`Attack` formula `__ftol(coord / 53.66563 + 0.5)` (`0x491E3B`, `0x4A2D1A`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "world coordinate divided by CELL fits easily in i32"
)]
pub(crate) fn world_to_cell(x: i32, y: i32, layer: i32) -> (i32, i32, i32) {
    let cell = |coord: i32| ((f64::from(coord) / f64::from(iso::CELL)) + 0.5).trunc() as i32;
    (cell(x), cell(y), layer)
}

/// The destination cell of a record's raw world-coordinate tag `0x20` ([`WORLD_POSITION`]),
/// converted via [`world_to_cell`] (`0x491E3B`, `0x4A2D1A`, `0x49E2EE`).
pub(super) fn world_whither(ops: &[opensacred_data::netscript::Operand]) -> Option<Whither> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (WORLD_POSITION, Value::I32x3([x, y, layer])) => {
            Some(Whither::Cell(world_to_cell(*x, *y, *layer)))
        }
        _ => None,
    })
}

/// The cell of a `CreateObj` that gives its world position `0x20` and no cell `0x04`: the cell
/// under the point, on the layer of the position's third number. The client makes such an object
/// at the point itself (`0x485C10`: the tag `0x20` marks that no cell was given, and the object is
/// made by `sdk_OBJ_CREATE_NPOS` at `0x487695` in the sector it resolves the point to), as the
/// scripts make the big demon's summoning, the forges' elements and the glyphs (#2069).
pub(super) fn world_cell(ops: &[opensacred_data::netscript::Operand]) -> Option<(i32, i32, i32)> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (WORLD_POSITION, Value::I32x3([x, y, layer])) => {
            let (cx, cy) = crate::paths::cell_of(*x as f32, *y as f32);
            Some((cx, cy, *layer))
        }
        _ => None,
    })
}

/// Where the model of a placement whose logical position is `at` stands: at `at` without a drawn
/// position; with one, where the screen shows its drawn position `drawn` at height 0, taken along
/// the line of sight to `at`'s height, as the client draws it: `0x485C10` moves `0x20` by its
/// object's height `h` at its cell's centre on its level (`0x449950`), `1.92 · h` world units
/// along x and y for a unit of the models' height, into the floats `+0xCC…+0xD4`, the model's
/// position (`0x44B230`), never reading the ground's height at `0x20` (docs/02 §7.3). So a raised
/// doorway's `0x20`, on the ground up the screen from it by its height, shows its leaf in it.
pub(super) fn model_position(at: Vec3, drawn: Option<Vec2>) -> Vec3 {
    drawn.map_or(at, |drawn| {
        iso::at_height(Vec3::new(drawn.x, 0.0, drawn.y), at.y)
    })
}

/// The hero's start: the global cell of the `StartPosition` record that `tree`'s start script
/// ran (`StartPosition 0B:x 0B:y`), if it ran one.
pub fn start_position(tree: &Tree) -> Option<((u32, u32), Option<u8>)> {
    tree.start
        .iter()
        .filter(|r| r.kind == START_POSITION)
        .find_map(|r| {
            let Body::Operands(ops) = &r.body else {
                return None;
            };
            let x = u32::try_from(value_i32(&ops.first()?.value)?).ok()?;
            let y = u32::try_from(value_i32(&ops.get(1)?.value)?).ok()?;
            // Its floor, where it names one: the Vampiress's 2 (#1017).
            let floor = ops
                .get(2)
                .and_then(|op| value_i32(&op.value))
                .and_then(|floor| u8::try_from(floor).ok());
            Some(((x, y), floor))
        })
}

/// All records of `tree`'s start and every function in file order (`StartCode` then `FunkCode`,
/// `0x46F9B0`), for load-time preloading when no `Index` preload is supplied.
pub(super) fn all_records(tree: &Tree) -> Vec<&Record> {
    tree.start
        .iter()
        .chain(tree.functions.iter().flat_map(|f| &f.records))
        .collect()
}

/// The records that place the world's NPCs and objects: the start script's as it ran, with
/// those of the sections of the quests that its `SetUpQuest`s and `TriggerQuest`s ran in their
/// middle, the givers of `OnSetUp` and the entered quests' `OnEnter` among them (`scripts`,
/// `0x48F7F0`, `0x46C160`), then the sectors' `Init` and `Enter` functions' and the regions'
/// `Init` functions', all run at the load (`0x492880`; docs/decisions/netscript.md, "Sectors' and
/// regions' functions run at the load"); each record's NPC or object is placed as the sector of
/// its cell comes in.
pub(super) fn start_records(tree: &Tree) -> Vec<&Record> {
    let mut records: Vec<&Record> = tree.start.iter().collect();
    for sector in tree.functions.iter().filter(|f| of_sectors(&f.name)) {
        records.extend(&sector.records);
    }
    records
}

/// A `FillRegion` (35, `0x47C610`) record clipped to a cell rectangle: its inclusive origin
/// `(x0, y0)`, dimensions `(width, height)`, optional `0x33` level range `(lowest, highest)`, and
/// its [`spawning::Fill`].
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RegionFill {
    pub(super) origin: (i32, i32),
    pub(super) size: (u32, u32),
    pub(super) levels: Option<(u32, u32)>,
    pub(super) fill: spawning::Fill,
}

/// What the sectors' `Enter` functions hold for their creatures ([`sectors()`]).
#[derive(Debug, Default)]
pub(super) struct Sectors {
    /// Each sector's `SpawnValues`, which its `Init` repeats in every tree.
    pub(super) values: HashMap<(u32, u32), spawning::SpawnValues>,
    /// The `FillSector` records of the sectors that have some.
    pub(super) fills: HashMap<(u32, u32), Vec<spawning::Fill>>,
}

/// The `SpawnValues` and the `FillSector` records of the sectors' `Enter` functions, by sector
/// (docs/re/spawning.md, "The sector's level", "`FillSector`"): the values of every sector that
/// has them, with fills or without, which the levels of the creatures of its cells take.
pub(super) fn sectors(tree: &Tree) -> Sectors {
    let mut out = Sectors::default();
    for function in tree.functions.iter().filter(|f| f.name.ends_with("Enter")) {
        let Some(sector) = sector_function(&function.name) else {
            continue;
        };
        let mut fills = Vec::new();
        for record in &function.records {
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            match record.kind {
                SPAWN_VALUES => {
                    let numbers: Vec<u32> = ops
                        .iter()
                        .filter_map(|o| match (o.tag, &o.value) {
                            (0x0B, Value::I32(v)) => u32::try_from(*v).ok(),
                            _ => None,
                        })
                        .collect();
                    if let [density, lowest, highest, ..] = numbers[..] {
                        let values = spawning::SpawnValues {
                            density,
                            lowest,
                            highest,
                        };
                        out.values.insert(sector, values);
                    }
                }
                FILL_SECTOR => fills.extend(fill_of(ops)),
                _ => {}
            }
        }
        if !fills.is_empty() {
            out.fills.insert(sector, fills);
        }
    }
    out
}

/// Whether the function `name` runs as a sector comes near: a sector's `Init` or `Enter`
/// ([`sector_function`]), or a region's `Init`, `Region<n>Init`, which runs before the first
/// `Init` of a sector of its region (`0x492880`, `scripts`).
pub(super) fn of_sectors(name: &str) -> bool {
    sector_function(name).is_some() || region_init(name).is_some()
}

/// The region of a region's `Init`, by its name, `Region<n>Init` as the runner makes it
/// (`Region%dInit`, `0x492880`); `None` for any other function.
pub(super) fn region_init(name: &str) -> Option<u16> {
    let digits = name.strip_prefix("Region")?.strip_suffix("Init")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The sector of a function of the sectors', by its name, `Sector<x><yyy>Init` or `…Enter` as the
/// engine makes it (`Sector%d%3.3dInit`, `0x94F088`); `None` for any other function, and for the
/// few named another way (`Sector28Enter`), which the engine never asks for.
pub(crate) fn sector_function(name: &str) -> Option<(u32, u32)> {
    let digits = name.strip_prefix("Sector")?;
    let digits = digits
        .strip_suffix("Init")
        .or_else(|| digits.strip_suffix("Enter"))?;
    if digits.len() < 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (x, y) = digits.split_at(digits.len() - 3);
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// The sentinel `0x01` name (`0x94E228`) that `CreateNPC` (`0x482D9D`), `CreateObj` (`0x4869F3`)
/// and `sdk_RESOLVE_CONTENT` (`0x4650BD`) treat as unnamed (`res_key = -1`).
pub(super) const NON_UNIQUE: &str = "non_unique";

/// A record's name (`0x01`), lower case: an NPC's, which `CreateNPC` gives it and `NPC_Goto`
/// names it by.
pub(super) fn name_of(ops: &[opensacred_data::netscript::Operand]) -> Option<String> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (0x01, Value::Str(name)) => Some(name.to_ascii_lowercase()),
        _ => None,
    })
}

/// A `CreateNPC` or `CreateObj` record's unique script name (`0x01`), lower case: `None` when
/// absent, empty, [`NON_UNIQUE`], or [`HERO`], matching `sdk_RESOLVE_CONTENT` (`0x4650A7`,
/// `0x4650BD`), `CreateNPC` (`0x482D9D`) and `CreateObj` (`0x4869F3`).
pub(super) fn unique_name_of(ops: &[opensacred_data::netscript::Operand]) -> Option<String> {
    name_of(ops).filter(|name| !name.is_empty() && name != NON_UNIQUE && name != HERO)
}

/// The name that a `DelNPC` of the operands `ops` removes ([`name_of`]), and whether its tag
/// [`REMOVES`] bursts its creature rather than removing it plainly (`0x497FC7`; docs/re/fight.md,
/// "The senders of the event 9"; docs/decisions/netscript.md, "DelNPC bursts regardless of tag
/// 0x51's position").
pub(super) fn deleted(ops: &[opensacred_data::netscript::Operand]) -> Option<(String, bool)> {
    let bursts = ops
        .iter()
        .any(|o| o.tag == REMOVES && o.value == Value::Marker);
    name_of(ops).map(|name| (name, bursts))
}

/// The group of a `CreateNPC` of the operands `ops` (#669): its last tag [`GROUP`]'s number, if
/// it is not 0, kept apart from the fills' packs, whose numbers stay below [`SCRIPT_GROUP`]
/// (docs/decisions/ai.md, "A fill's group numbered by its sector, record and leader").
pub(super) fn script_group(ops: &[opensacred_data::netscript::Operand]) -> Option<u32> {
    ops.iter()
        .rev()
        .find_map(|o| match (o.tag, &o.value) {
            (GROUP, Value::I32(v)) => Some(u32::try_from(*v).unwrap_or(0)),
            _ => None,
        })
        .filter(|&n| n != 0)
        .map(|n| SCRIPT_GROUP | (n & !SCRIPT_GROUP))
}

/// The trader of a stable's horse named by `name` (`0x63`, `SetOwner:`; `0x4624FC`): none for
/// an empty name, nor for `hero` (docs/re/horses.md, "The stables and the horse traders";
/// docs/decisions/netscript.md, "SetNPCState 0x84, 0x8C and 0x63 hero branches omitted").
pub(super) fn trader_of(name: &str) -> Option<String> {
    (!name.is_empty() && !name.eq_ignore_ascii_case("hero")).then(|| name.to_owned())
}

/// The trader that a `CreateNPC`'s `0x63` makes its horse a stable's of ([`trader_of`],
/// `0x484E52`).
pub(super) fn stock_of(ops: &[opensacred_data::netscript::Operand]) -> Option<String> {
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (STOCK, opensacred_data::netscript::Value::Str(name)) => trader_of(name),
        _ => None,
    })
}

/// A `CreateNPC`'s horse class, its tag `0x90` (`SetHorseClass:`), held to a byte; 0 for none.
pub(super) fn horse_class(ops: &[opensacred_data::netscript::Operand]) -> u8 {
    ops.iter()
        .find(|o| o.tag == HORSE_CLASS)
        .and_then(|o| value_i32(&o.value))
        .and_then(|class| u8::try_from(class).ok())
        .unwrap_or(0)
}

/// The script name, lower case, of the weapon whose strikes alone a `CreateNPC` of the operands
/// `ops` lets its creature take: its last [`QUEST_WEAPON`]'s, none for none or an empty one.
pub(super) fn quest_weapon(ops: &[opensacred_data::netscript::Operand]) -> Option<String> {
    ops.iter()
        .rev()
        .find_map(|o| match (o.tag, &o.value) {
            (QUEST_WEAPON, Value::Str(name)) => Some(name.to_ascii_lowercase()),
            _ => None,
        })
        .filter(|name| !name.is_empty())
}

/// The tag of a horse's class (`SetHorseClass:`, docs/re/horses.md).
pub(super) const HORSE_CLASS: u8 = 0x90;

/// A `CreateNPC`'s level tag ([`LEVEL`]), the last of its operands', as `CreateNPC` keeps the
/// last (`0x482510`); 0 for none, or for a variable or a number below 0 in its place, which no
/// `CreateNPC` of the scripts carries.
pub(super) fn level_tag(ops: &[opensacred_data::netscript::Operand]) -> u32 {
    ops.iter()
        .rev()
        .find_map(|o| match (o.tag, &o.value) {
            (LEVEL, Value::I32(v)) => Some(u32::try_from(*v).unwrap_or(0)),
            (LEVEL, _) => Some(0),
            _ => None,
        })
        .unwrap_or(0)
}
