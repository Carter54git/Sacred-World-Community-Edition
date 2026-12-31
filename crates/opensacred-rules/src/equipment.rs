//! The equipment window's slots and who may use an item (#1288; docs/re/inventory.md, §4): the
//! category each slot takes (`0x43EFC0`), each class's layout of the slots' frames (`0x6B7700`
//! and the class's builder), and the use's test of an item's classes, its weapon's kind and what
//! it asks, the level, the attributes and a skill (`0x54ABE0`, `0x5BF810`, `0x5BEB30`). With
//! them: the slot an item goes into, the slots' glow, the hands a weapon is held in and what a
//! hireling's hands take (`0x6D6760`), and the armour switch (`0x43CA20`). The Dwarf is also
//! refused weapon kind 2 (docs/decisions/items.md, "Dwarf refused weapon kind 2").

/// The slots of a creature's equipment (docs/re/equipment.md).
pub const SLOTS: u8 = 19;

/// Whether the slot `slot` of the equipment window takes an item of the category `category`
/// (`0x43EFC0`): the helmets 17 in 0, the armour 6 in 1, the belts 19 in 2, the boots 18 in 3, the
/// gloves 24 in 4, the arms 22 in 5, the amulets 20 in 6 and 7, the rings 8 in 8 to 11, the cannons
/// 33 in 14, the shoulders 21 in 15, the greaves 23 in 16 and the wings 25 in 17; the hands and
/// the horse have no frame in the window.
pub fn takes(slot: u8, category: u8) -> bool {
    let wanted = match slot {
        0 => 17,
        1 => 6,
        2 => 19,
        3 => 18,
        4 => 24,
        5 => 22,
        6 | 7 => 20,
        8..=11 => 8,
        14 => 33,
        15 => 21,
        16 => 23,
        17 => 25,
        _ => return false,
    };
    category == wanted
}

/// A slot's frame in the equipment window: the slot, its image of the interface's atlases and its
/// top left in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub slot: u8,
    pub image: u32,
    pub at: (u16, u16),
}

const fn frame(slot: u8, image: u32, at: (u16, u16)) -> Frame {
    Frame { slot, image, at }
}

/// The frames of the hero of the type `hero` (1 to 9), as its class's builder lays them out
/// (docs/re/inventory.md, §4's table): the Seraphim's, the Gladiator's, the Mage's and the Wood
/// Elf's, the Dark Elf's, the Vampiress's and the Daemon's, and the Dwarf's.
pub fn frames(hero: u32) -> Vec<Frame> {
    const HELMET: u32 = 146;
    const ARMOUR: u32 = 147;
    const TALL_BELT: u32 = 148;
    const BELT: u32 = 149;
    const BOOTS: u32 = 150;
    const GLOVES: u32 = 151;
    const ARMS: u32 = 152;
    const AMULETS: [u32; 2] = [153, 154];
    const RINGS: [u32; 4] = [155, 156, 157, 158];
    const SHOULDER: u32 = 162;
    const GREAVES: u32 = 163;
    const WINGS: u32 = 164;
    const CANNON: u32 = 1611;
    let mut frames = vec![frame(0, HELMET, (96, 6))];
    match hero {
        1 => frames.extend([
            frame(1, ARMOUR, (16, 80)),
            frame(2, TALL_BELT, (176, 186)),
            frame(3, BOOTS, (96, 186)),
            frame(5, ARMS, (16, 186)),
            frame(6, AMULETS[0], (208, 74)),
            frame(8, RINGS[0], (208, 112)),
            frame(9, RINGS[1], (208, 148)),
            frame(15, SHOULDER, (176, 6)),
            frame(17, WINGS, (96, 80)),
        ]),
        2 => frames.extend([
            frame(1, ARMOUR, (96, 80)),
            frame(2, TALL_BELT, (176, 186)),
            frame(3, BOOTS, (16, 186)),
            frame(4, GLOVES, (16, 146)),
            frame(5, ARMS, (16, 76)),
            frame(6, AMULETS[0], (192, 82)),
            frame(8, RINGS[0], (176, 120)),
            frame(9, RINGS[1], (208, 120)),
            frame(15, SHOULDER, (176, 6)),
            frame(16, GREAVES, (96, 186)),
        ]),
        8 => frames.extend([
            frame(1, ARMOUR, (96, 80)),
            frame(2, BELT, (96, 186)),
            frame(3, BOOTS, (16, 186)),
            frame(4, GLOVES, (16, 146)),
            frame(6, AMULETS[0], (176, 138)),
            frame(7, AMULETS[1], (208, 138)),
            frame(8, RINGS[0], (176, 172)),
            frame(9, RINGS[1], (208, 172)),
            frame(10, RINGS[2], (176, 206)),
            frame(11, RINGS[3], (208, 206)),
            frame(14, CANNON, (176, 6)),
            frame(15, SHOULDER, (16, 76)),
        ]),
        // The Mage and the Wood Elf, and the Dark Elf, the Vampiress and the Daemon.
        _ => {
            let mage = matches!(hero, 3 | 5);
            frames.extend([
                frame(1, ARMOUR, (96, 80)),
                frame(2, BELT, (176, 218)),
                frame(3, BOOTS, (16, 186)),
                frame(4, GLOVES, (16, 146)),
                frame(5, ARMS, (16, 76)),
                frame(8, RINGS[0], (176, 120)),
                frame(9, RINGS[1], (208, 120)),
                frame(10, RINGS[2], (176, 158)),
                frame(11, RINGS[3], (208, 158)),
                frame(16, GREAVES, (96, 186)),
            ]);
            if mage {
                frames.extend([
                    frame(6, AMULETS[0], (176, 82)),
                    frame(7, AMULETS[1], (208, 82)),
                ]);
            } else {
                frames.extend([
                    frame(6, AMULETS[0], (192, 82)),
                    frame(15, SHOULDER, (176, 6)),
                ]);
            }
        }
    }
    frames
}

/// What an item asks of the hero that would use it: its type, its category (`items.pak +0x2E`),
/// its weapon's kind (`Weapon.pak +0x1E`, 0 for none), the classes' bits of its record's `+0x04`,
/// the level it asks (`+0x14`), the attributes it asks (`+0x15` to `+0x18`: the strength, the
/// dexterity, the charisma and the endurance), the skill that wearing it needs and that skill's
/// level (`+0x1A`, `+0x1B`, 0 for none), and the takers of its class's variants where it has
/// some.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asks {
    pub item: u32,
    pub category: u8,
    pub kind: u8,
    pub classes: u32,
    pub level: u32,
    pub attributes: [u8; 4],
    pub skill: [u8; 2],
    pub takers: Option<Takers>,
}

/// The creature that would use an item, as the use's test weighs it (`0x54ABE0`): its type, its
/// level (`+0x3FE`), its six attributes with its items' bonuses (`+0x3B8` to `+0x3C2`), and its
/// skills' levels with their items' bonuses (`0x582450`, at most 255). The attributes or the
/// skills are none where the caller has none for it: the item's then pass whatever they ask.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wearer<'a> {
    pub creature: u32,
    pub level: u32,
    pub attributes: Option<[f32; 6]>,
    pub skills: Option<&'a [(u8, u32)]>,
}

impl Wearer<'_> {
    /// A creature of the type `creature` and the level `level` whose attributes and skills are not
    /// given.
    pub fn of(creature: u32, level: u32) -> Self {
        Self {
            creature,
            level,
            ..Self::default()
        }
    }

    /// The level of its skill `skill` (0 without it), none where its skills are not given.
    fn skill(&self, skill: u8) -> Option<u32> {
        let skills = self.skills?;
        Some(
            skills
                .iter()
                .find(|&&(id, _)| id == skill)
                .map_or(0, |&(_, level)| level),
        )
    }

    /// Whether it has the skill of two weapons ([`TWO_WEAPONS`]), its level with its items'
    /// bonuses above 0 (`0x582450`), which lets a second one-handed weapon into its left hand
    /// (the weapon sets' rule, `0x6E09C0`, `crate::sets::put`); not where its skills are not
    /// given (#2723).
    pub fn two_weapons(&self) -> bool {
        self.skill(TWO_WEAPONS).is_some_and(|level| level > 0)
    }
}

/// The skill of two weapons, Dual Wielding (`0x582450`'s 6).
pub const TWO_WEAPONS: u8 = 6;

/// The attributes that an item's requirements `+0x15` to `+0x18` are weighed against, by their
/// indices among a creature's six (`0x54ABE0`: `+0x3B8`, `+0x3BC`, `+0x3C2` and `+0x3BA`).
const ASKED_ATTRIBUTES: [usize; 4] = [0, 2, 5, 1];

/// The most variants of an item's group (`bin/Rust.bin`'s groups hold 13 at most).
pub const TAKERS_MOST: usize = 16;

/// The keys of the creatures that an item's group of its class's variants lists (`bin/Rust.bin`,
/// `0x42FAB0`, which gives each variant's type its group's index at `+0x74`): each pair's first,
/// a creature's key of [`taker_key`], in the group's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Takers {
    keys: [u16; TAKERS_MOST],
    len: u8,
}

impl Takers {
    /// The takers of a group's pairs `pairs`, the key first, the first [`TAKERS_MOST`] of them.
    pub fn of(pairs: &[[u32; 2]]) -> Self {
        let mut takers = Self::default();
        for (slot, &[key, _]) in takers.keys.iter_mut().zip(pairs) {
            *slot = u16::try_from(key).unwrap_or(u16::MAX);
            takers.len += 1;
        }
        takers
    }

    /// Whether the group lists the key `key`.
    pub fn lists(&self, key: u32) -> bool {
        self.keys[..usize::from(self.len)]
            .iter()
            .any(|&listed| u32::from(listed) == key)
    }
}

/// The key by which a creature of the type `creature` looks up an item's class's variant
/// (`0x43CA20`): the Vampiress's night form her day's, the types of a hero's class that class's,
/// a few others a key of their kind; any other type its own.
pub fn taker_key(creature: u32) -> u32 {
    match creature {
        7 => 6,
        0x28 | 0x4D => 0x27,
        0x55 | 0x56 | 0x82 => 0x26,
        0x69 | 0x6C | 0x8D => 5,
        0x76 | 0x7F..=0x81 | 0x8E | 0x8F => 0x4C,
        0x85 | 0x8C | 0x92 | 0x13F..=0x141 | 0x146 | 0x147 | 0x2B5 => 4,
        0x130..=0x132 => 0x13A,
        0x133 | 0x134 => 0x139,
        0x142 | 0x2B1 | 0x2B2 => 0x13B,
        699 => 0x13C,
        _ => creature,
    }
}

/// The group of an item's class's variants that the use's test takes (`0x43CA20`): none for a
/// ring or an amulet (the categories 8 and 20), else the group matching `group` (`+0x74`), none
/// for the index 0.
pub fn takers_of(
    category: u8,
    group: u16,
    groups: &[opensacred_data::tables::ArmourSwitch],
) -> Option<Takers> {
    if matches!(category, 8 | 20) || group == 0 {
        return None;
    }
    // An index past the groups finds no taker (`0x43CA20` answers `0x7E60`).
    Some(
        groups
            .iter()
            .find(|entry| entry.group == group)
            .map_or_else(Takers::default, |entry| Takers::of(&entry.variants)),
    )
}

/// The classes' bits of the record's `+0x04`: the types 1 to 6 in the bits 0 to 5 (the
/// Vampiress's night form 7 as her day's), the Dwarf in 22, the Daemon in 23; and the bit 6, no
/// class.
pub const CLASSES: u32 = 0x00C0_003F;
pub const NO_CLASS: u32 = 0x40;

/// The class bits that the name of a made item's model gives it where its maker's triples gave
/// it none (`0x440560`, #2266): none for the types 140 to 146, 1300 to 1319, 3105 to 3159 but
/// 3144 to 3148, 3165 to 3188 and 3545 to 3549, nor for a root (`root`, its type's after its
/// parents) of 4067 to 4072; then, by the root's `items.pak` name `model`, case kept: an
/// `_ARMOR` (but a `HORSE` or an `_N0`) the first class its fragments name, of the long list
/// below; an `_OBJECT_AM` or `_OBJECT_BROSCHE` (an amulet, a brooch) the first of the short
/// list; any other none.
pub fn named_classes(item: u32, root: u32, model: &str) -> u32 {
    const ARMOUR: [(&str, u32); 25] = [
        ("_DELF_", 0x8),
        ("_delve_", 0x8),
        ("_DELVE_", 0x8),
        ("_DARKELVE_", 0x8),
        ("_DARKELF_", 0x8),
        ("_ELVE_MAGE_", 0x8),
        ("_SORCESS_", 0x10),
        ("_ELVE_", 0x10),
        ("_elve_", 0x10),
        ("_ELFE_", 0x10),
        ("_WELF_", 0x10),
        ("_MAGE_", 0x4),
        ("_mage_", 0x4),
        ("_MAGICIAN_", 0x4),
        ("_VMPD_", 0x20),
        ("_VLADY_", 0x20),
        ("_VLady_", 0x20),
        ("_vlad_", 0x20),
        ("_VLADYD_", 0x20),
        ("_SERA_", 0x1),
        ("_Sera_", 0x1),
        ("_AMAZONE_", 0x1),
        ("_AMAZON_", 0x1),
        ("_GLAD_", 0x2),
        ("_Glad_", 0x2),
    ];
    const ARMOUR_TAIL: [(&str, u32); 5] = [
        ("_WARRIOR_", 0x2),
        ("_JASON_", 0x2),
        ("_DAEMONIA", 0x80_0000),
        ("_DAEM", 0x80_0000),
        ("_DWARF", 0x40_0000),
    ];
    const JEWELS: [(&str, u32); 10] = [
        ("_DARKELVE", 0x8),
        ("_GLAD", 0x2),
        ("_ELVE", 0x10),
        ("_MAGI", 0x4),
        ("_MaGI", 0x4),
        ("_VLADY", 0x20),
        ("_SERA", 0x1),
        ("_DAEMONIA", 0x80_0000),
        ("_DAEM", 0x80_0000),
        ("_DWARF", 0x40_0000),
    ];
    let unnamed = matches!(
        item,
        140..=146 | 1300..=1319 | 3105..=3143 | 3149..=3159 | 3165..=3188 | 3545..=3549
    );
    if unnamed || (4067..=4072).contains(&root) {
        return 0;
    }
    let first = |list: &[(&str, u32)]| {
        list.iter()
            .find(|(fragment, _)| model.contains(fragment))
            .map_or(0, |&(_, bit)| bit)
    };
    if model.contains("_ARMOR") {
        if model.contains("HORSE") || model.contains("_N0") {
            return 0;
        }
        match first(&ARMOUR) {
            0 => first(&ARMOUR_TAIL),
            bit => bit,
        }
    } else if model.contains("_OBJECT_AM") || model.contains("_OBJECT_BROSCHE") {
        first(&JEWELS)
    } else {
        0
    }
}

/// The bit of the hero of the type `hero` among [`CLASSES`].
pub fn class_bit(hero: u32) -> u32 {
    match hero {
        1..=6 => 1 << (hero - 1),
        7 => 1 << 5,
        8 => 1 << 22,
        9 => 1 << 23,
        _ => 0,
    }
}

/// Default value of `Balance.bin`'s `MinLevelFactor` (`0xAD55AC`), used when the balance omits it.
pub const MIN_LEVEL_FACTOR: f32 = 0.8;

/// The level an item of the item's level `level` asks (`0x5D3AB0`, `0x5D4973`):
/// `⌊max((level + 9)·MinLevelFactor − 8.5, 1)⌋` (docs/re/items.md, "The level an item asks",
/// #1303).
pub fn asked_level(level: u32, min_level_factor: f32) -> u32 {
    let asked = ((f64::from(level) + 9.0) * f64::from(min_level_factor) - 8.5).max(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a level of an item, from 1 to about 210"
    )]
    let asked = asked.floor() as u32;
    asked
}

/// The categories of the potions and of the books (`items.pak +0x2E`; `0x428110`, `0x428490`).
const POTIONS: u8 = 9;
const BOOKS: u8 = 16;

/// Whether the client works out the level of the item type `item` of the category `category`, and
/// the level it asks, of its record's values at its template's scale as it loads the types
/// (`0x5D3AB0` at `0x425AEB`, docs/re/items.md, "The level an item asks", #2743): every type's
/// but a potion's, a book's and the gold piles' ([`crate::drops::GOLD`]), which keep their file's
/// `+0x19` and `+0x14`.
pub fn worked_out(item: u32, category: u8) -> bool {
    !matches!(category, POTIONS | BOOKS) && !crate::drops::GOLD.contains(&item)
}

/// The bit among [`CLASSES`] of the class whose items a creature of the type `creature` takes
/// (`0x5BF810`): a hero's own ([`class_bit`]), the Seraphim's for the type 132, the Dark Elf's
/// for 133, 319 to 321, 326, 327 and 693, the Wood Elf's for 105 and 134; none for another.
fn taker_bit(creature: u32) -> u32 {
    match creature {
        132 => class_bit(1),
        133 | 319..=321 | 326 | 327 | 693 => class_bit(4),
        105 | 134 => class_bit(5),
        _ => class_bit(creature),
    }
}

/// The types below which the bit 6 of an item's classes refuses its taker, the heroes' among
/// them (`0x5BF810`): a hireling's type is above.
const CLASSED_BELOW: u32 = 0x20;

/// Whether a creature that `wearer` tells of may use an item that `asks` so (`0x54ABE0` with its
/// second argument 0): its classes and its weapon's kind ([`class_allows`]), then the item's
/// requirements of its own record (`0x5BEB30`): the level it asks, each attribute it asks, and
/// the skill it asks at that skill's level.
pub fn may_use(wearer: &Wearer, asks: &Asks) -> bool {
    class_allows(wearer.creature, asks) && meets(wearer, asks)
}

/// Whether `wearer` meets what an item that `asks` so asks of it (`0x54ABE0`): the level, each
/// attribute that is not 0 (the creature's at least it), and a skill with a level, neither 0
/// (the creature's skill at least that level, 0 without the skill; `0x582450`).
fn meets(wearer: &Wearer, asks: &Asks) -> bool {
    if asks.level > wearer.level {
        return false;
    }
    if let Some(attributes) = wearer.attributes {
        let short = ASKED_ATTRIBUTES
            .iter()
            .zip(asks.attributes)
            .any(|(&index, asked)| attributes[index] < f32::from(asked));
        if short {
            return false;
        }
    }
    match asks.skill {
        [0, _] | [_, 0] => true,
        [skill, level] => wearer
            .skill(skill)
            .is_none_or(|has| has >= u32::from(level)),
    }
}

/// Whether a creature of the type `creature` may use an item that `asks` so by its classes and
/// its weapon's kind alone (`0x54ABE0` with its second argument 1, the item's virtual `+0x38`):
/// its classes (no bit or every bit any class; the bit 6 none below the type 32, and the types
/// 1800 to 1804 take it with their classes' bits cleared, so that any of the type 32 and above
/// takes them (`0x5BF810` at `0x5BF8D5`); else the creature's own, a
/// hero's or that of a type of [`taker_bit`], none for another; `0x5BF810`), the weapons' kinds
/// (the Dwarf not the kinds 2, 4, 7 and 12 nor the bridles 29—kind 2 refused beside the
/// original's 4, 7 and 12, docs/decisions/items.md, "Dwarf refused weapon kind 2"—the Daemon not
/// 7, the kind 3 the Gladiator's and the Dwarf's alone). An item of some classes but not all
/// that has a group of its class's variants (`0x43CA20`) is refused to a creature whose key
/// ([`taker_key`]) the group does not list, and a creature of a key of 32 and above that it
/// lists takes it whatever its classes, its variant its own (`0x5BF810`).
pub fn class_allows(creature: u32, asks: &Asks) -> bool {
    let dwarf = creature == 8;
    let refused_kind = match asks.kind {
        2 | 4 | 12 => dwarf,
        7 => dwarf || creature == 9,
        3 => !(creature == 2 || dwarf),
        _ => false,
    };
    if refused_kind || (dwarf && asks.category == 29) {
        return false;
    }
    let no_class = asks.classes & NO_CLASS != 0 || (1800..=1804).contains(&asks.item);
    if no_class && creature < CLASSED_BELOW {
        return false;
    }
    let classes = if (1800..=1804).contains(&asks.item) {
        0
    } else {
        asks.classes & CLASSES
    };
    if classes != 0 && classes != CLASSES {
        let key = taker_key(creature);
        let refused = match asks.takers {
            Some(takers) if !takers.lists(key) => true,
            Some(_) if key >= CLASSED_BELOW => false,
            _ => classes & taker_bit(creature) == 0,
        };
        return !refused;
    }
    true
}

/// Why the hero may not use an item: its classes or its weapon's kind (the hero's line
/// `NOTMYITEM`, the event `(9, 6)`), or what it asks of the hero, the level among it
/// (`NOTMYITEMLVL`, `(9, 8)`; `0x6B6690`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Class,
    Level,
}

/// Why the hero that `wearer` tells of may not use an item that `asks` so, none where it may: the
/// whole test refused, then the classes' alone (`0x6B6690`'s two calls of `0x54ABE0`).
pub fn refusal(wearer: &Wearer, asks: &Asks) -> Option<Refusal> {
    if may_use(wearer, asks) {
        return None;
    }
    Some(if class_allows(wearer.creature, asks) {
        Refusal::Level
    } else {
        Refusal::Class
    })
}

/// The slot that an item of the category `category` sent from the grid goes into (the UI event
/// `0x2C` of the sub-kind 1, `0x6B6690`): the first of the slots 0 to 18 that takes it and is
/// empty, else the first that takes it; none where none takes it.
pub fn slot_for(category: u8, empty: impl Fn(u8) -> bool) -> Option<u8> {
    let taking: Vec<u8> = (0..SLOTS).filter(|&slot| takes(slot, category)).collect();
    taking
        .iter()
        .copied()
        .find(|&slot| empty(slot))
        .or_else(|| taking.first().copied())
}

/// The slot of the hero class `creature`'s window ([`frames`]) that an item of `category` sent
/// from the grid goes into (the UI event `0x2C` of sub-kind 1, `0x6B6690`): the first of that
/// class's frames in slot order (`0..SLOTS`) that takes it and is `empty`, else the first of that
/// class's frames that takes it; none where the window has no frame that takes it.
pub fn slot_for_class(creature: u32, category: u8, empty: impl Fn(u8) -> bool) -> Option<u8> {
    let shown = frames(creature);
    let taking: Vec<u8> = (0..SLOTS)
        .filter(|&slot| shown.iter().any(|frame| frame.slot == slot) && takes(slot, category))
        .collect();
    taking
        .iter()
        .copied()
        .find(|&slot| empty(slot))
        .or_else(|| taking.first().copied())
}

/// The slot that an item the hero that `wearer` tells of picks up goes into by itself
/// (`cCreature::pickupItem`, `0x558080`, docs/re/items.md, "What becomes of the item", #1601):
/// where the hero may use it (`0x54ABE0`), the first of its class's slots (`0x43F3B0`, the
/// window's frames) that takes it (`0x43EFC0`) and is `empty`, holding nothing or a class's
/// default; none where none is, the item going on into the grid. The hands (the slots 12 and 13)
/// are not among them.
pub fn slot_on_pickup(wearer: &Wearer, asks: &Asks, empty: impl Fn(u8) -> bool) -> Option<u8> {
    if !may_use(wearer, asks) {
        return None;
    }
    let mut slots: Vec<u8> = frames(wearer.creature)
        .iter()
        .map(|frame| frame.slot)
        .collect();
    slots.sort_unstable();
    slots
        .into_iter()
        .find(|&slot| takes(slot, asks.category) && empty(slot))
}

/// The hands' slots, the left's and the right's (`0x556F50`'s 12 and 13).
pub const LEFT_HAND: u8 = 12;
pub const RIGHT_HAND: u8 = 13;

/// The categories of the weapons and of the shields (`items.pak +0x2E`).
const WEAPON: u8 = 5;
const SHIELD: u8 = 13;
/// The weapon kinds of `Weapon.pak +0x1E` that the rules ask by name: the bows and the
/// crossbows.
pub const BOW: u8 = 7;
pub const CROSSBOW: u8 = 12;
/// The guns' kinds (`0x54A340`): the pistols' 13 and the muskets' 14.
pub const GUNS: [u8; 2] = [13, 14];
/// The ranged weapons' kinds, the bows, the crossbows and the guns, with which a creature fights
/// at range (`0x427ED0`, `0x54A2A0`; docs/re/fight.md, "Who fights") and which the skill 7 takes.
pub const RANGED: [u8; 4] = [BOW, CROSSBOW, GUNS[0], GUNS[1]];

/// The torches, which the left hand's slot takes whatever their kind (`0x43EFC0`), and so the
/// left hand as a hero picks one up (`0x54ACC0`).
pub const TORCHES: [u32; 2] = [5632, 5633];
/// The weapon kinds that the left hand's slot takes (`0x43EFC0` by `0x427E30` and `0x427E80`):
/// the bows, the crossbows, the pistols and the muskets.
const LEFT_KINDS: [u8; 4] = [BOW, CROSSBOW, GUNS[0], GUNS[1]];

/// The hand slot `0x54ACC0` picks for an item of type `item`, category `category`
/// (`items.pak +0x2E`) and weapon kind `kind` (`Weapon.pak +0x1E`): the left hand
/// ([`LEFT_HAND`]) for a torch ([`TORCHES`]), a shield (`13`), a bow ([`BOW`]) or a crossbow
/// ([`CROSSBOW`]); the right hand ([`RIGHT_HAND`]) for any other weapon (including one without a
/// `Weapon.pak` record); none for any other category (docs/re/equipment.md, "The hand an item
/// goes in").
pub fn equip_hand(item: u32, category: u8, kind: Option<u8>) -> Option<u8> {
    if TORCHES.contains(&item) {
        return Some(LEFT_HAND);
    }
    match category {
        SHIELD => Some(LEFT_HAND),
        WEAPON if matches!(kind, Some(BOW | CROSSBOW)) => Some(LEFT_HAND),
        WEAPON => Some(RIGHT_HAND),
        _ => None,
    }
}

/// The hand whose slot is the first of the 19 to take the item of the type `item`, of the
/// category `category` and the weapon kind `kind` (`Weapon.pak +0x1E`), as `sdk_EQUIP` puts a
/// follower's own item back on (`0x43EFC0`, `0x5563D0`): the left for a shield, a torch and a
/// weapon of [`LEFT_KINDS`], the right for any other weapon; none for any other item.
pub fn first_hand(category: u8, kind: u8, item: u32) -> Option<u8> {
    match category {
        SHIELD => Some(LEFT_HAND),
        WEAPON if TORCHES.contains(&item) || LEFT_KINDS.contains(&kind) => Some(LEFT_HAND),
        WEAPON => Some(RIGHT_HAND),
        _ => None,
    }
}

/// How a creature holds an item: whether it goes into the right hand (`0x5CEC00`'s 2 and 3),
/// else the left, and whether it takes both hands (`0x5CECD0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grip {
    pub right: bool,
    pub both: bool,
}

/// How a creature holds a weapon of the kind `kind` (`Weapon.pak +0x1E`) whose record's parent,
/// else its own type, is `root` (`0x5CEC00`, `0x5CECD0`; [`crate::sets::hands`],
/// [`crate::sets::two_handed`]; docs/decisions/items.md, "Muskets held in both hands"): the kinds
/// 3, 7 and 12 in the left hand, the others in the right; the kinds 2, 3, 4, 7, 12 and 14
/// (muskets) and the fist weapons 4067 to 4072 in both. A shield goes into the left hand alone
/// (its grip 1, `0x6D6760`): [`Grip::default`].
pub fn grip(kind: u8, root: u32) -> Grip {
    Grip {
        right: !matches!(crate::sets::hands(kind, root), crate::sets::Hands::Left),
        both: crate::sets::two_handed(kind, root),
    }
}

/// What a hireling's hands hold: for each hand, whether it holds an item and whether that item
/// takes both hands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hands {
    pub left: Option<bool>,
    pub right: Option<bool>,
}

/// Where an item given to a hireling goes: the hand that takes it, and the hand whose item comes
/// off onto the cursor, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handing {
    pub into: u8,
    pub off: Option<u8>,
}

/// Where a hireling of the hands `hands` puts an item of the grip `grip` given through its
/// portrait (`cUI_Mercenary`, `0x6D6760`), with the skill of two weapons (6, `0x582450`) or not.
///
/// An item of one hand goes into the hand of its grip, without the skill; with it, into the
/// right hand where the left holds an item or the right none, else into the left. The item it
/// replaces comes off, else an item of both hands in the left, else in the right.
///
/// An item of both hands goes into the hand of its grip where one hand is empty, the item of the
/// other coming off; with both hands full it goes nowhere, and the cursor keeps it.
pub fn handed(grip: Grip, hands: Hands, two_weapons: bool) -> Option<Handing> {
    let of_grip = if grip.right { RIGHT_HAND } else { LEFT_HAND };
    if grip.both {
        let off = match (hands.left, hands.right) {
            (None, right) => right.map(|_| RIGHT_HAND),
            (Some(_), None) => Some(LEFT_HAND),
            (Some(_), Some(_)) => return None,
        };
        return Some(Handing { into: of_grip, off });
    }
    let into = match two_weapons {
        false => of_grip,
        true if hands.left.is_some() || hands.right.is_none() => RIGHT_HAND,
        true => LEFT_HAND,
    };
    let held = if into == LEFT_HAND {
        hands.left
    } else {
        hands.right
    };
    let off = match held {
        Some(_) => Some(into),
        None if hands.left == Some(true) => Some(LEFT_HAND),
        None if hands.right == Some(true) => Some(RIGHT_HAND),
        None => None,
    };
    Some(Handing { into, off })
}

/// An item's worth to a hireling that compares it with its hands' (its object's query 4,
/// `cWeapon3D`'s `0x5CED50`): the sum of its four kinds' most damages, its record's whole numbers
/// (`+0x24` to `+0x2A`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a record's damage, a whole number of 16 bits stored as a float"
)]
pub fn hand_worth(values: &crate::fight::ItemValues) -> i32 {
    values.damage.iter().map(|&[_, most]| most as i32).sum()
}

/// How an item of the worth `given` compares with the items of the worths `left` and `right` that
/// a hireling's hands held, each at least 1, in hundredths (`0x6D6660`, the event (8, `0x10`)'s
/// value): `s = (given/(left + right) − 1)/2 + 1/2`, held between 0 and 1, stored as a float, then
/// times 100 and truncated (`0x6D6AA2`).
pub fn compared(given: i32, left: i32, right: i32) -> u32 {
    let held = f64::from(left.max(1)) + f64::from(right.max(1));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the share stored as the float of the x87 unit's value"
    )]
    let s = ((f64::from(given) / held - 1.0) * 0.5 + 0.5).clamp(0.0, 1.0) as f32;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of 0 to 1 in hundredths"
    )]
    let value = (f64::from(s) * 100.0) as u32;
    value
}

/// How a slot of the equipment window glows while the cursor holds an item (docs/re/inventory.md,
/// §4; seen with a potion held, every slot red): green where it takes the item and the hero may
/// use it, red otherwise; white with nothing held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glow {
    White,
    Green,
    Red,
}

/// The glow of the slot `slot` while the cursor holds an item that `asks` so, none held where
/// `None`, for the hero that `wearer` tells of.
pub fn glow(slot: u8, held: Option<&Asks>, wearer: &Wearer) -> Glow {
    match held {
        None => Glow::White,
        Some(asks) if takes(slot, asks.category) && may_use(wearer, asks) => Glow::Green,
        Some(_) => Glow::Red,
    }
}

/// What the armour switch makes of an item for a creature (`0x43CA20`): the item itself, nothing,
/// or its variant for the creature's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switched {
    Itself,
    Nothing,
    Variant(u32),
}

/// The creature type that the armour switch looks its pairs up by (`0x43CA20`): a few types
/// folded onto another, the others as they are.
pub fn switch_type(creature: u32) -> u32 {
    match creature {
        7 => 6,
        40 | 77 => 39,
        85 | 86 | 130 => 38,
        105 | 108 | 141 => 5,
        118 | 127..=129 | 142 | 143 => 76,
        133 | 140 | 146 | 319..=321 | 326 | 327 | 693 => 4,
        304..=306 => 314,
        307 | 308 => 313,
        322 | 689 | 690 => 315,
        699 => 316,
        other => other,
    }
}

/// What the armour switch makes of an item of the category `category` and the switch's group
/// `group` (`items.pak +0x74`) for a creature of the type `creature`, by the switch's groups
/// `groups` (`bin/Rust.bin`, each the pairs of a type and its variant; `0x43CA20`): a ring or an
/// amulet (8, 20), or an item of no group, itself; else its group's pair of the creature's
/// [`switch_type`], whose variant it is, none for a type below 32, and nothing where the group
/// names not the type (`0x7E60`).
pub fn armour_switch(
    creature: u32,
    (category, group): (u8, u16),
    groups: &[opensacred_data::tables::ArmourSwitch],
) -> Switched {
    if matches!(category, 8 | 20) || group == 0 {
        return Switched::Itself;
    }
    let Some(entry) = groups.iter().find(|entry| entry.group == group) else {
        return Switched::Nothing;
    };
    let creature = switch_type(creature);
    match entry.variants.iter().find(|&&[kind, _]| kind == creature) {
        Some(_) if creature < 32 => Switched::Itself,
        Some(&[_, variant]) => Switched::Variant(variant),
        None => Switched::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_put_back_puts_shields_torches_and_guns_left_and_every_other_weapon_right() {
        // docs/re/ai.md, "A hireling's own items" (`0x43EFC0`).
        assert_eq!(first_hand(SHIELD, 0, 4000), Some(LEFT_HAND));
        for kind in [7, 12, 13, 14] {
            assert_eq!(first_hand(WEAPON, kind, 1700), Some(LEFT_HAND), "{kind}");
        }
        assert_eq!(first_hand(WEAPON, 0, 5632), Some(LEFT_HAND));
        assert_eq!(first_hand(WEAPON, 0, 5633), Some(LEFT_HAND));
        // A sword, and a weapon of both hands that a creature's grip holds in the left (3).
        for kind in [0, 1, 3, 6, 11] {
            assert_eq!(first_hand(WEAPON, kind, 1711), Some(RIGHT_HAND), "{kind}");
        }
        // A ring, a helmet.
        assert_eq!(first_hand(8, 0, 5000), None);
        assert_eq!(first_hand(17, 7, 5632), None);
    }

    #[test]
    fn the_skill_of_two_weapons_at_a_level_above_0_lets_a_second_weapon_in() {
        let wearer = |skills| Wearer {
            skills,
            ..Wearer::of(5, 3)
        };
        let learned: &[(u8, u32)] = &[(4, 2), (TWO_WEAPONS, 3)];
        assert!(wearer(Some(learned)).two_weapons());
        // Another skill's level, the skill at 0, none at all, or skills not given.
        let other: &[(u8, u32)] = &[(4, 2), (7, 1)];
        assert!(!wearer(Some(other)).two_weapons());
        let unlearned: &[(u8, u32)] = &[(TWO_WEAPONS, 0)];
        assert!(!wearer(Some(unlearned)).two_weapons());
        assert!(!wearer(Some(&[])).two_weapons());
        assert!(!wearer(None).two_weapons());
    }

    #[test]
    fn the_armour_switch_gives_a_creatures_variant_or_nothing() {
        use opensacred_data::tables::ArmourSwitch;
        // Lookups match by `ArmourSwitch::group`, not slice position.
        let groups = vec![
            ArmourSwitch {
                group: 1,
                variants: vec![[314, 4201], [4, 4202], [39, 4203], [5, 4204]],
            },
            ArmourSwitch {
                group: 0,
                variants: vec![],
            },
        ];
        // The soldiers 304 to 306 take the 314's, the 77 the 39's; the dark elves, folded onto
        // the 4, a type below 32, keep the item.
        assert_eq!(armour_switch(305, (6, 1), &groups), Switched::Variant(4201));
        assert_eq!(armour_switch(77, (6, 1), &groups), Switched::Variant(4203));
        assert_eq!(armour_switch(320, (6, 1), &groups), Switched::Itself);
        // A type the group lacks nothing; a ring, an item of no group, a hero itself.
        assert_eq!(armour_switch(279, (6, 1), &groups), Switched::Nothing);
        assert_eq!(armour_switch(279, (8, 1), &groups), Switched::Itself);
        assert_eq!(armour_switch(279, (6, 0), &groups), Switched::Itself);
        assert_eq!(armour_switch(5, (6, 1), &groups), Switched::Itself);
    }

    #[test]
    fn a_made_items_model_names_its_class() {
        assert_eq!(named_classes(5000, 5000, "item_ARMOR_SERA_01"), 0x1);
        assert_eq!(named_classes(5000, 5000, "item_ARMOR_DWARF_02"), 0x40_0000);
        assert_eq!(named_classes(5000, 5000, "item_ARMOR_HORSE_SERA_"), 0);
        assert_eq!(named_classes(5000, 5000, "item_OBJECT_AM_GLAD"), 0x2);
        assert_eq!(named_classes(5000, 5000, "item_SWORD_SERA_"), 0);
        assert_eq!(named_classes(3110, 3110, "item_ARMOR_SERA_"), 0);
        assert_eq!(named_classes(5000, 4068, "item_ARMOR_SERA_"), 0);
    }

    #[test]
    fn each_slot_takes_its_category() {
        assert!(takes(0, 17) && takes(7, 20) && takes(11, 8) && takes(17, 25));
        assert!(!takes(0, 6) && !takes(12, 13) && !takes(13, 5) && !takes(18, 29));
    }

    #[test]
    fn each_class_lays_its_frames_out() {
        let at = |hero, slot| {
            frames(hero)
                .iter()
                .find(|frame| frame.slot == slot)
                .map(|frame| (frame.image, frame.at))
        };
        // The Seraphim's wings in the middle, her armour on the left, one amulet and two rings.
        assert_eq!(at(1, 17), Some((164, (96, 80))));
        assert_eq!(at(1, 1), Some((147, (16, 80))));
        assert_eq!(at(1, 7), None);
        assert_eq!(frames(1).len(), 10);
        // The Mage's two amulets and four rings; the Daemon's one amulet and her shoulder.
        assert_eq!(at(3, 7), Some((154, (208, 82))));
        assert_eq!(at(3, 11), Some((158, (208, 158))));
        assert_eq!(at(9, 6), Some((153, (192, 82))));
        // Her four rings, as the Mage's (seen in the original).
        assert_eq!(at(9, 11), Some((158, (208, 158))));
        assert_eq!(at(9, 15), Some((162, (176, 6))));
        // The Dwarf's cannon and his low belt.
        assert_eq!(at(8, 14), Some((1611, (176, 6))));
        assert_eq!(at(8, 2), Some((149, (96, 186))));
    }

    #[test]
    fn the_use_asks_the_class_the_kind_and_the_level() {
        let sword = Asks {
            item: 1712,
            category: 5,
            kind: 5,
            classes: 0x80CF_013F,
            level: 22,
            attributes: [0; 4],
            skill: [0; 2],
            takers: None,
        };
        // Every class's bit: any hero, from the level asked on (seen: 22, #1303).
        assert!(
            !may_use(&Wearer::of(9, 21), &sword)
                && may_use(&Wearer::of(9, 22), &sword)
                && may_use(&Wearer::of(1, 30), &sword)
        );
        // The Gladiator's kilt, his class's alone.
        let kilt = Asks {
            item: 4054,
            category: 18,
            classes: 0x800F_1302,
            level: 1,
            ..Asks::default()
        };
        assert!(may_use(&Wearer::of(2, 1), &kilt) && !may_use(&Wearer::of(1, 1), &kilt));
        // The Dwarf's goggles, his bit 22.
        let goggles = Asks {
            classes: 0x8040_1000,
            ..kilt
        };
        assert!(may_use(&Wearer::of(8, 1), &goggles) && !may_use(&Wearer::of(9, 1), &goggles));
        // The kinds: a bow (7) not the Daemon's, the kind 3 the Gladiator's and the Dwarf's.
        let bow = Asks { kind: 7, ..sword };
        assert!(!may_use(&Wearer::of(9, 30), &bow) && may_use(&Wearer::of(1, 30), &bow));
        let three = Asks { kind: 3, ..sword };
        assert!(
            may_use(&Wearer::of(2, 30), &three)
                && may_use(&Wearer::of(8, 30), &three)
                && !may_use(&Wearer::of(1, 30), &three)
        );
        // The Dwarf is refused weapon kinds 2, 4, 7 and 12 (kind 2: #7135) and bridles (29),
        // while keeping one-handed, kind-3 and gun kinds; other heroes and hirelings keep kind 2.
        for kind in [2, 4, 7, 12] {
            let refused = Asks { kind, ..sword };
            assert!(!class_allows(8, &refused), "dwarf kind {kind}");
            assert_eq!(refusal(&Wearer::of(8, 30), &refused), Some(Refusal::Class));
        }
        for kind in [0, 1, 3, 5, 6, 13, 14] {
            let allowed = Asks { kind, ..sword };
            assert!(class_allows(8, &allowed), "dwarf kind {kind}");
        }
        let kind_two = Asks {
            item: 1726,
            kind: 2,
            ..sword
        };
        for creature in [1, 2, 3, 4, 5, 6, 7, 9, 77] {
            assert!(
                may_use(&Wearer::of(creature, 30), &kind_two),
                "creature {creature} kind 2"
            );
        }
        let bridle = Asks {
            category: 29,
            kind: 0,
            ..sword
        };
        assert!(!class_allows(8, &bridle) && class_allows(1, &bridle));
        // No class at all.
        assert!(!may_use(
            &Wearer::of(1, 30),
            &Asks {
                classes: 0x40,
                ..sword
            }
        ));
    }

    #[test]
    fn a_hireling_takes_the_items_of_every_class_and_of_none() {
        let sword = Asks {
            item: 1712,
            category: 5,
            kind: 5,
            classes: 0x80CF_013F,
            level: 22,
            attributes: [0; 4],
            skill: [0; 2],
            takers: None,
        };
        // A hireling of the type 77: every class's item from the level asked on, no class's
        // too, a class's own not, nor the kind 3.
        assert!(may_use(&Wearer::of(77, 22), &sword) && !may_use(&Wearer::of(77, 21), &sword));
        let none = Asks {
            classes: 0x40,
            ..sword
        };
        assert!(may_use(&Wearer::of(77, 22), &none) && !may_use(&Wearer::of(10, 22), &none));
        let kilt = Asks {
            classes: 0x800F_1302,
            ..sword
        };
        assert!(!may_use(&Wearer::of(77, 22), &kilt) && may_use(&Wearer::of(2, 22), &kilt));
        assert!(!may_use(&Wearer::of(77, 22), &Asks { kind: 3, ..sword }));
        // The types 1800 to 1804: no hero's, a hireling's whatever their classes.
        let held = Asks { item: 1802, ..kilt };
        assert!(may_use(&Wearer::of(77, 22), &held) && !may_use(&Wearer::of(2, 22), &held));
        // The type 133 takes the Dark Elf's items.
        let dark = Asks {
            classes: 0x8000_0008,
            ..sword
        };
        assert!(may_use(&Wearer::of(133, 22), &dark) && !may_use(&Wearer::of(132, 22), &dark));
    }

    #[test]
    fn an_items_class_variants_keep_it_to_their_takers() {
        use opensacred_data::tables::ArmourSwitch;
        // Out-of-order group keys ensure `takers_of` matches by `group` id rather than position.
        let groups = vec![
            ArmourSwitch {
                group: 1,
                variants: vec![[316, 3081], [5, 3101], [1, 3798], [39, 3150]],
            },
            ArmourSwitch {
                group: 0,
                variants: vec![[316, 3080], [5, 3100], [4, 3160]],
            },
        ];
        // The Seraphim's and the Wood Elf's armour of the group 1.
        let armour = Asks {
            item: 3798,
            category: 6,
            classes: (1 << 0) | (1 << 4),
            level: 1,
            attributes: [0; 4],
            skill: [0; 2],
            takers: takers_of(6, 1, &groups),
            ..Asks::default()
        };
        assert!(may_use(&Wearer::of(1, 1), &armour) && may_use(&Wearer::of(5, 1), &armour));
        // The Wood Elf's night type 105 looks up her key 5.
        assert!(may_use(&Wearer::of(105, 1), &armour));
        // Of the Dark Elf's bit too, the group refuses her: it lists no 4.
        let dark = Asks {
            classes: armour.classes | (1 << 3),
            ..armour
        };
        assert!(!may_use(&Wearer::of(4, 1), &dark) && may_use(&Wearer::of(1, 1), &dark));
        // A hireling of the type 77 (its key 39) takes it, its variant its own; the type 83 not.
        assert!(may_use(&Wearer::of(77, 1), &armour) && !may_use(&Wearer::of(83, 1), &armour));
        // The group 0 and the rings are no group; an index past the groups lists none.
        assert_eq!(takers_of(6, 0, &groups), None);
        assert_eq!(takers_of(8, 1, &groups), None);
        let lost = Asks {
            takers: takers_of(6, 9, &groups),
            ..armour
        };
        assert!(!may_use(&Wearer::of(1, 1), &lost));
        assert_eq!(taker_key(0x141), 4);
        assert_eq!(taker_key(699), 0x13C);
    }

    #[test]
    fn a_hireling_puts_an_item_given_into_the_hand_of_its_grip() {
        let sword = grip(1, 1712);
        let bow = grip(7, 1732);
        let shield = Grip::default();
        assert_eq!(
            (sword, bow, grip(2, 1700)),
            (
                Grip {
                    right: true,
                    both: false
                },
                Grip {
                    right: false,
                    both: true
                },
                Grip {
                    right: true,
                    both: true
                }
            )
        );
        assert_eq!(
            grip(5, 4069),
            Grip {
                right: true,
                both: true
            }
        );
        // Muskets (weapon kind 14) are two-handed in the right hand.
        assert_eq!(
            grip(14, 1853),
            Grip {
                right: true,
                both: true
            }
        );
        let one = Some(false);
        let two = Some(true);
        let at = |into, off| Some(Handing { into, off });
        // A sword for a sword, the old one onto the cursor; into empty hands, nothing off.
        let swords = Hands {
            left: None,
            right: one,
        };
        assert_eq!(
            handed(sword, swords, false),
            at(RIGHT_HAND, Some(RIGHT_HAND))
        );
        assert_eq!(handed(sword, Hands::default(), false), at(RIGHT_HAND, None));
        // A shield beside the sword; a sword beside a bow takes the bow off.
        assert_eq!(handed(shield, swords, false), at(LEFT_HAND, None));
        let archer = Hands {
            left: two,
            right: None,
        };
        assert_eq!(
            handed(sword, archer, false),
            at(RIGHT_HAND, Some(LEFT_HAND))
        );
        // With two weapons a second sword goes into the empty left hand.
        assert_eq!(handed(sword, swords, true), at(LEFT_HAND, None));
        // A bow for a sword: the sword off, the bow into the left hand; with both hands full the
        // cursor keeps it.
        assert_eq!(handed(bow, swords, false), at(LEFT_HAND, Some(RIGHT_HAND)));
        let full = Hands {
            left: one,
            right: one,
        };
        assert_eq!(handed(bow, full, false), None);
    }

    #[test]
    fn a_hireling_compares_an_item_given_with_its_hands_old_ones() {
        // Into empty hands, each counted at 1: as good as it gets (seen in the original: 100).
        assert_eq!(compared(30, 0, 0), 100);
        // A weapon of 40 for one of 39 and the empty hand's 1: the middle; for one of 40, a
        // little below it.
        assert_eq!(compared(40, 39, 0), 50);
        assert_eq!(compared(40, 40, 0), 48);
        // Half as good: a quarter; none, a shield's: 0; three times: held at 1.
        assert_eq!(compared(20, 39, 0), 25);
        assert_eq!(compared(0, 40, 0), 0);
        assert_eq!(compared(120, 40, 0), 100);
        let mut sword = crate::fight::ItemValues::default();
        sword.damage[0] = [10.0, 25.0];
        sword.damage[1] = [2.0, 6.0];
        assert_eq!(hand_worth(&sword), 31);
    }

    #[test]
    fn the_level_asked_follows_the_items_level() {
        assert_eq!(asked_level(30, MIN_LEVEL_FACTOR), 22);
        assert_eq!(asked_level(8, MIN_LEVEL_FACTOR), 5);
        assert_eq!(asked_level(1, MIN_LEVEL_FACTOR), 1);
        assert_eq!(asked_level(31, 0.5), 11);
    }

    #[test]
    fn the_client_works_out_every_types_level_but_the_potions_books_and_gold() {
        // A sword (category 5), a shield (13), a ring (8), a rune (28) (seen: the sword 1764 of
        // the level 29 asked 21, the shield 1202 of 10 asked 6, #2743).
        for (item, category) in [(1764, 5), (1202, 13), (7511, 8), (2500, 28)] {
            assert!(worked_out(item, category), "{item}");
        }
        // A potion, a book, the gold piles.
        assert!(!worked_out(3904, POTIONS));
        assert!(!worked_out(4097, BOOKS));
        for gold in crate::drops::GOLD {
            assert!(!worked_out(gold, 15), "{gold}");
        }
        assert!(worked_out(5131, 15) && worked_out(5136, 15));
    }

    #[test]
    fn a_refusal_names_the_class_or_the_level_and_a_slot_is_chosen() {
        let kilt = Asks {
            item: 4054,
            category: 18,
            classes: 0x800F_1302,
            level: 5,
            ..Asks::default()
        };
        assert_eq!(refusal(&Wearer::of(1, 30), &kilt), Some(Refusal::Class));
        assert_eq!(refusal(&Wearer::of(2, 1), &kilt), Some(Refusal::Level));
        assert_eq!(refusal(&Wearer::of(2, 5), &kilt), None);
        // A ring: the first empty of the four, else the first.
        assert_eq!(slot_for(8, |slot| slot != 8), Some(9));
        assert_eq!(slot_for(8, |_| false), Some(8));
        assert_eq!(slot_for(9, |_| true), None);
    }

    #[test]
    fn slot_for_class_skips_slots_absent_from_class_frames() {
        // Seraphim (1) lacks gloves (4), greaves (16), and cannon (14), has wings (17).
        assert_eq!(slot_for_class(1, 24, |_| true), None);
        assert_eq!(slot_for_class(1, 24, |_| false), None);
        assert_eq!(slot_for_class(1, 23, |_| true), None);
        assert_eq!(slot_for_class(1, 33, |_| true), None);
        assert_eq!(slot_for_class(1, 25, |_| true), Some(17));
        // Gladiator (2) has gloves (4) and greaves (16), lacks wings (17).
        assert_eq!(slot_for_class(2, 24, |_| true), Some(4));
        assert_eq!(slot_for_class(2, 23, |_| false), Some(16));
        assert_eq!(slot_for_class(2, 25, |_| true), None);
        // Dwarf (8) lacks arms (5) and greaves (16), has cannon (14).
        assert_eq!(slot_for_class(8, 22, |_| true), None);
        assert_eq!(slot_for_class(8, 23, |_| true), None);
        assert_eq!(slot_for_class(8, 33, |_| true), Some(14));
        // Battle Mage (3) and Wood Elf (5) lack shoulders (15).
        assert_eq!(slot_for_class(3, 21, |_| true), None);
        assert_eq!(slot_for_class(5, 21, |_| true), None);
        // A category no slot takes (potion, 9) returns None.
        assert_eq!(slot_for_class(1, 9, |_| true), None);
        // Rings (8): first empty shown ring slot, else first shown ring slot.
        assert_eq!(slot_for_class(1, 8, |slot| slot != 8), Some(9));
        assert_eq!(slot_for_class(1, 8, |_| false), Some(8));
    }

    #[test]
    fn the_use_asks_the_skill_at_its_level_and_the_attributes() {
        // A sword of every class that asks the skill 13 at the level 1 (#2410).
        let sword = Asks {
            item: 1712,
            category: 5,
            kind: 5,
            classes: CLASSES,
            level: 1,
            skill: [13, 1],
            ..Asks::default()
        };
        let lacking: &[(u8, u32)] = &[(4, 3), (11, 1)];
        let seraphim = Wearer {
            creature: 1,
            level: 2,
            attributes: Some([24.0, 20.0, 27.0, 24.0, 24.0, 19.0]),
            skills: Some(lacking),
        };
        assert!(class_allows(1, &sword));
        assert!(!may_use(&seraphim, &sword));
        assert_eq!(refusal(&seraphim, &sword), Some(Refusal::Level));
        assert_eq!(slot_on_pickup(&seraphim, &sword, |_| true), None);
        let having: &[(u8, u32)] = &[(13, 1)];
        let trained = Wearer {
            skills: Some(having),
            ..seraphim
        };
        assert!(may_use(&trained, &sword));
        assert!(!may_use(
            &trained,
            &Asks {
                skill: [13, 2],
                ..sword
            }
        ));
        // No skill or no level asks nothing; skills not given pass.
        assert!(may_use(
            &seraphim,
            &Asks {
                skill: [13, 0],
                ..sword
            }
        ));
        assert!(may_use(
            &seraphim,
            &Asks {
                skill: [0, 1],
                ..sword
            }
        ));
        assert!(may_use(&Wearer::of(1, 2), &sword));
        // The strength, the dexterity, the charisma and the endurance, by the attributes 0, 2, 5
        // and 1.
        let strong = Asks {
            skill: [0, 0],
            attributes: [24, 27, 19, 20],
            ..sword
        };
        assert!(may_use(&seraphim, &strong));
        for short in 0..4 {
            let mut attributes = strong.attributes;
            attributes[short] += 1;
            assert!(!may_use(
                &seraphim,
                &Asks {
                    attributes,
                    ..strong
                }
            ));
        }
        let helmet = Asks {
            item: 5000,
            category: 17,
            kind: 0,
            ..sword
        };
        assert_eq!(glow(0, Some(&helmet), &trained), Glow::Green);
        assert_eq!(glow(0, Some(&helmet), &seraphim), Glow::Red);
    }

    #[test]
    fn an_item_picked_up_goes_into_the_first_empty_slot_of_the_class_that_takes_it() {
        let ring = Asks {
            category: 8,
            ..Asks::default()
        };
        // The Seraphim's two rings, the first empty of them.
        assert_eq!(slot_on_pickup(&Wearer::of(1, 1), &ring, |_| true), Some(8));
        assert_eq!(
            slot_on_pickup(&Wearer::of(1, 1), &ring, |slot| slot != 8),
            Some(9)
        );
        assert_eq!(
            slot_on_pickup(&Wearer::of(1, 1), &ring, |slot| slot < 8),
            None
        );
        // The Mage's four.
        assert_eq!(
            slot_on_pickup(&Wearer::of(3, 1), &ring, |slot| slot > 10),
            Some(11)
        );
        // Gloves: the Seraphim has no frame of them, the Gladiator has.
        let gloves = Asks {
            category: 24,
            ..Asks::default()
        };
        assert_eq!(slot_on_pickup(&Wearer::of(1, 1), &gloves, |_| true), None);
        assert_eq!(
            slot_on_pickup(&Wearer::of(2, 1), &gloves, |_| true),
            Some(4)
        );
        // Not where the hero may not use it, nor what no slot takes.
        let kilt = Asks {
            category: 18,
            classes: 0x800F_1302,
            level: 5,
            ..Asks::default()
        };
        assert_eq!(slot_on_pickup(&Wearer::of(1, 30), &kilt, |_| true), None);
        assert_eq!(slot_on_pickup(&Wearer::of(2, 1), &kilt, |_| true), None);
        assert_eq!(slot_on_pickup(&Wearer::of(2, 5), &kilt, |_| true), Some(3));
        let potion = Asks {
            category: 9,
            ..Asks::default()
        };
        assert_eq!(slot_on_pickup(&Wearer::of(1, 1), &potion, |_| true), None);
    }

    #[test]
    fn a_slot_glows_by_the_item_held() {
        let helmet = Asks {
            item: 5000,
            category: 17,
            classes: CLASSES,
            level: 1,
            ..Asks::default()
        };
        let potion = Asks {
            category: 9,
            ..helmet
        };
        assert_eq!(glow(0, None, &Wearer::of(1, 1)), Glow::White);
        assert_eq!(glow(0, Some(&helmet), &Wearer::of(1, 1)), Glow::Green);
        assert_eq!(glow(1, Some(&helmet), &Wearer::of(1, 1)), Glow::Red);
        assert_eq!(glow(0, Some(&potion), &Wearer::of(1, 1)), Glow::Red);
        assert_eq!(
            glow(0, Some(&Asks { level: 5, ..helmet }), &Wearer::of(1, 1)),
            Glow::Red
        );
    }

    #[test]
    fn equip_hand_routes_torches_shields_bows_and_crossbows_left() {
        for torch in TORCHES {
            assert_eq!(equip_hand(torch, WEAPON, Some(0)), Some(LEFT_HAND));
            assert_eq!(equip_hand(torch, WEAPON, Some(1)), Some(LEFT_HAND));
            assert_eq!(equip_hand(torch, 0, None), Some(LEFT_HAND));
        }
        assert_eq!(equip_hand(1200, SHIELD, None), Some(LEFT_HAND));
        assert_eq!(equip_hand(1200, SHIELD, Some(0)), Some(LEFT_HAND));
        assert_eq!(equip_hand(1732, WEAPON, Some(BOW)), Some(LEFT_HAND));
        assert_eq!(equip_hand(1736, WEAPON, Some(CROSSBOW)), Some(LEFT_HAND));
        // Guns (13, 14), melee kinds and recordless weapons go to the right hand (`0x54ACC0`).
        assert_eq!(equip_hand(1856, WEAPON, Some(GUNS[0])), Some(RIGHT_HAND));
        assert_eq!(equip_hand(1853, WEAPON, Some(GUNS[1])), Some(RIGHT_HAND));
        assert_eq!(equip_hand(1729, WEAPON, Some(1)), Some(RIGHT_HAND));
        assert_eq!(equip_hand(1729, WEAPON, None), Some(RIGHT_HAND));
        // Non-hand categories take neither hand.
        assert_eq!(equip_hand(900, 8, None), None);
        assert_eq!(equip_hand(3005, 17, Some(BOW)), None);
    }
}
