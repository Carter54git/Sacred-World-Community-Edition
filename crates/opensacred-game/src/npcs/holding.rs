//! What an NPC or the hero holds (docs/re/equipment.md): its hands and where an item goes
//! ([`Hand`], [`Mount`], [`Held`], [`Piece`], [`InHand`]), each item's hand and the class of what
//! is held ([`hands`], [`held_class`], [`class_of`]), its ranged and paired weapons ([`ranged`],
//! [`two_weapons_of`], [`wielded_of`]), the weapons' sounds by family ([`family_weapons`],
//! [`by_family`]), the items' types' gear ([`gear_table`]) and what the figures of the hero's
//! choice show ([`figure_gear`], [`showcase`]).

use super::*;

/// The item categories of `items.pak +0x2E` that go in a hand (docs/02 §6.1).
pub(crate) const WEAPON: u8 = 5;
pub(crate) const SHIELD: u8 = 13;
/// The category of the other items a hand holds by its bone (`0x401AE0`): the jugglers'
/// instruments.
pub(super) const HELD: u8 = 7;
/// What a type's name holds for its weapon to hang by its holder's hand ([`Gear::ogre`]).
pub(super) const OGRE: &str = "_OGRE";
/// The princes' guards' weapons, which a right hand holds by its holder's own `Bone_weapon_01`
/// whatever its skeleton has (`0x555868`, [`right_bone`]).
pub(super) const GUARDS_WEAPONS: [u32; 5] = [3651, 3652, 3655, 3656, 3657];
/// The creature type that holds [`GUARDS_WEAPONS`] as any weapon (`0x555868`'s test of `+0x10`).
pub(super) const GUARDS_BY_HAND: u32 = 207;
/// The categories of rings and wings (`items.pak +0x2E`).
const RING: u8 = 8;
pub(super) const BACK_CATEGORY: u8 = 25;
/// The categories of items never worn on the skeleton or attached on the back by `worn_gear`,
/// `Makers::worn_model` and `fills::arm_by_rules`: weapons, shields, and rings (rings are not
/// drawn: docs/decisions/items.md, "Rings not drawn on hands"; docs/re/equipment.md, "The bones").
pub(super) const ATTACHED: [u8; 3] = [WEAPON, SHIELD, RING];

/// Where a non-hand item of `category` mounts (`0x401A70`, `0x44C980`, `0x555300`): wings
/// (`25`) attach on the back (`Bip01 Spine2`), while worn slots including amulets (`20`) merge
/// onto the skeleton.
pub(super) fn non_hand_mount(category: u8) -> Mount {
    if category == BACK_CATEGORY {
        Mount::Back
    } else {
        Mount::Worn
    }
}
/// The flag of a creature that casts no shadow (`Creature.pak +0x06`, `0x426D30`).
pub(super) const NO_SHADOW: u8 = 0x10;
pub(super) use opensacred_rules::equipment::{BOW, CROSSBOW, GUNS, RANGED};
/// The arrows' types: the archers' shots' `ARROW_LONG.GRN` (`0x4EB700`) and the Wood Elf's
/// special arrows' and the bow arts' (`opensacred_rules::arrows::projectile`).
pub(super) const ARROWS: [u32; 8] = [
    arrows::ARROW,
    arrows::MULTI_ARROW,
    arrows::HARD_ARROW,
    arrows::ZEAL_ARROW,
    3074,
    3075,
    3077,
    3078,
];

/// A hand of an NPC's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Hand {
    Left,
    Right,
}

impl Hand {
    /// The hand of the equipment's slot `slot`: [`equipment::LEFT_HAND`] the left,
    /// [`equipment::RIGHT_HAND`] the right.
    pub(super) fn of_slot(slot: u8) -> Option<Self> {
        match slot {
            equipment::LEFT_HAND => Some(Self::Left),
            equipment::RIGHT_HAND => Some(Self::Right),
            _ => None,
        }
    }
}

/// Where an item's model goes on its holder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Mount {
    /// In its hand ([`bones`]).
    Hand,
    /// On its hand's forearm: a shield.
    Forearm,
    /// Worn on its skeleton as a held weapon (fist weapons `4067..=4072` and their derived types;
    /// `0x43EE30`, `0x44C980`, `0x6F3E90`): skinned meshes bind to the wearer's bones
    /// ([`bind_worn`]) while the item stays a [`Wielded`] hand item.
    HandWorn,
    /// On its back, by the item's socket `Bone_spine` on its `Bip01 Spine2`, as the choice of the
    /// hero's figures carry their slot 17 (the Seraphim's wings; `0x6F3E90`, #1130).
    Back,
    /// Worn on its skeleton: the item's skinned meshes follow the holder's bones of their joints'
    /// names (`GrannyWearSequence`, docs/re/equipment.md, "Worn items and the classes'
    /// defaults"; [`bind_worn`], #1131).
    Worn,
}

impl Mount {
    /// Where an item of type `item` (with `Weapon.pak` parent `parent`, 0 for none) and category
    /// `category` goes that its holder holds: a shield on the forearm, a fist weapon worn on the
    /// skeleton (`0x43EE30`), the rest in the hand.
    pub(super) fn held(item: u32, parent: u32, category: u8) -> Self {
        if category == SHIELD {
            Self::Forearm
        } else if category == WEAPON && opensacred_rules::sets::is_fist(item, parent) {
            Self::HandWorn
        } else {
            Self::Hand
        }
    }

    /// Whether it goes in or on a hand, which putting the hand's items away takes off.
    pub(super) fn handed(self) -> bool {
        matches!(self, Self::Hand | Self::Forearm | Self::HandWorn)
    }
}

/// An item an NPC or the hero holds.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Held {
    /// The item's type, by which its model draws its own glows (`item_glows`); 0 for none.
    pub(crate) item: u32,
    /// The model, relative to the asset directory.
    pub(crate) model: String,
    /// The texture its item names (`+0x08`).
    pub(crate) texture: Option<String>,
    pub(super) hand: Hand,
    pub(super) mount: Mount,
    /// The slot of its wearer's equipment that it is worn in, for an item not in a hand: which
    /// an item put on in that slot takes off, as it does a class's default (`0x556A30`, #1307).
    pub(super) slot: Option<u8>,
}

impl Held {
    /// The item of the type `item`, the model `model` and the texture `texture` worn in the slot
    /// `slot` of the hero's equipment (#1307): on its back in the slot 17, the wings', else on its
    /// skeleton (docs/re/equipment.md, "The slots").
    pub fn worn(slot: u8, item: u32, model: String, texture: Option<String>) -> Self {
        Self {
            item,
            model,
            texture,
            hand: Hand::Right,
            mount: if slot == BACK {
                Mount::Back
            } else {
                Mount::Worn
            },
            slot: Some(slot),
        }
    }

    /// The slot of its wearer's equipment that it is worn in, none in a hand.
    pub fn slot(&self) -> Option<u8> {
        self.slot
    }

    /// The item that the model of `piece` draws, worn in no slot of the hero's equipment.
    pub(super) fn of_piece(piece: &Piece) -> Self {
        Self {
            item: piece.item,
            model: piece.model.clone(),
            texture: piece.texture.clone(),
            hand: piece.hand,
            mount: piece.mount,
            slot: None,
        }
    }

    /// What its model on its holder is made of ([`Piece`]).
    pub(super) fn piece(&self) -> Piece {
        Piece {
            item: self.item,
            model: self.model.clone(),
            texture: self.texture.clone(),
            hand: self.hand,
            mount: self.mount,
        }
    }
}

/// What the model of an item on its holder is made of (`equip`): its model, its texture, its
/// hand and where it goes, by which a hero whose form keeps its model keeps the pieces it still
/// shows (`hero::spawn`, #1600).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub(super) item: u32,
    pub(super) model: String,
    pub(super) texture: Option<String>,
    pub(super) hand: Hand,
    pub(super) mount: Mount,
}

impl Piece {
    /// Its item's type, 0 for a model of no type (an instrument's).
    pub fn item(&self) -> u32 {
        self.item
    }

    /// Its model, relative to the asset directory.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// The piece of an item of the type `item` in a hand, of no model, for the tests.
    #[cfg(test)]
    pub(crate) fn in_hand(item: u32) -> Self {
        Self {
            item,
            model: String::new(),
            texture: None,
            hand: Hand::Right,
            mount: Mount::Hand,
        }
    }
}

/// An item in an NPC's hand, whose values it fights with: its type, its category, its weapon's
/// kind, and the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct InHand {
    pub(super) item: u32,
    pub(super) category: u8,
    pub(super) kind: Option<u8>,
    pub(super) hand: Hand,
}

impl InHand {
    /// The items of `items`, each of its type, category and kind, that go in a hand (`hands`).
    pub(super) fn of(items: impl IntoIterator<Item = (u32, u8, Option<u8>)>) -> Vec<Self> {
        let items: Vec<(u32, u8, Option<u8>)> = items.into_iter().collect();
        items
            .iter()
            .zip(hands(&items))
            .filter_map(|(&(item, category, kind), hand)| {
                Some(Self {
                    item,
                    category,
                    kind,
                    hand: hand?,
                })
            })
            .collect()
    }
}

/// The class of what an NPC holds, its items in their hands (`motions::class`; [`held_class`]).
pub(super) fn class_of(holding: &[InHand]) -> u8 {
    let in_hand = |hand| holding.iter().find(|held| held.hand == hand);
    motions::class(
        in_hand(Hand::Left).map(|held| (held.category == SHIELD, held.kind.unwrap_or(0))),
        in_hand(Hand::Right).map(|held| held.kind.unwrap_or(0)),
    )
}

/// Whether a creature strikes with two weapons, its items in their hands `holding` of the class
/// `class` (`0x4EA3F0`): the class 8, or an item in each hand, the left no shield.
pub(super) fn two_weapons_of(holding: &[InHand], class: u8) -> bool {
    let holds = |hand, shield: Option<bool>| {
        holding
            .iter()
            .any(|held| held.hand == hand && shield.is_none_or(|s| (held.category == SHIELD) == s))
    };
    class == opensacred_rules::fight::TWO_WEAPONS_CLASS
        || (holds(Hand::Right, None) && holds(Hand::Left, Some(false)))
}

/// Whether an `EquipNPC` takes the item `item` (whose `Weapon.pak` parent is `parent`, 0 for
/// none) of the category `category` and the kind `kind` out of a hand before it equips another
/// (`0x5CECD0`; `opensacred_rules::sets::two_handed`; docs/re/inventory.md §5;
/// docs/decisions/items.md, "Muskets held in both hands"): a weapon of the kinds 2, 3, 4, 7, 12
/// or 14 (muskets), or of the fist types 4067 to 4072 by its parent or its own type.
pub(super) fn taken_out(item: u32, parent: u32, category: u8, kind: Option<u8>) -> bool {
    category == WEAPON
        && opensacred_rules::sets::two_handed(
            kind.unwrap_or(0),
            opensacred_rules::sets::grip_type(item, parent),
        )
}

/// The values of the items of a creature's hands `holding`, its left's (slot 12) and its right's
/// (slot 13), of those that have some (`0x556F50`).
pub(super) fn hands_of(
    holding: &[(InHand, Option<fight::ItemValues>)],
) -> [Option<fight::ItemValues>; 2] {
    [Hand::Left, Hand::Right].map(|hand| {
        holding
            .iter()
            .find(|(held, _)| held.hand == hand)
            .and_then(|&(_, values)| values)
    })
}

/// The weapons of a creature's items in their hands `holding` with their values, as its weapon
/// skills test them (`opensacred_rules::fight::Wielded`, `0x566070`, `0x578ED0`; #844): its right
/// hand's family, and its weapons' families and kinds, left hand first.
pub(super) fn wielded_of(
    holding: &[(InHand, Option<fight::ItemValues>)],
) -> opensacred_rules::fight::Wielded {
    let family = |held: &(InHand, Option<fight::ItemValues>)| held.1.map_or(0, |v| v.family);
    let right = holding
        .iter()
        .find(|held| held.0.hand == Hand::Right)
        .map(family);
    let mut weapons: Vec<&(InHand, Option<fight::ItemValues>)> = holding
        .iter()
        .filter(|held| held.0.category == WEAPON)
        .collect();
    weapons.sort_by_key(|held| held.0.hand != Hand::Left);
    let weapons = weapons
        .into_iter()
        .map(|held| (family(held), held.0.kind.unwrap_or(0)))
        .collect();
    opensacred_rules::fight::Wielded { right, weapons }
}

/// Whether an NPC holds a ranged weapon, its items in their hands ([`ranged`]).
pub(super) fn ranged_of(holding: &[InHand]) -> bool {
    holds_kind(holding, &RANGED)
}

/// Whether a creature holds a weapon of one of `kinds`, its items in their hands.
pub(super) fn holds_kind(holding: &[InHand], kinds: &[u8]) -> bool {
    holding
        .iter()
        .any(|held| held.category == WEAPON && held.kind.is_some_and(|kind| kinds.contains(&kind)))
}

/// The hand each of an NPC's items `(item, category, kind)` goes in, as the client equips them in
/// order (`0x54ACC0`, `0x54B130`), via [`opensacred_rules::equipment::equip_hand`]: a torch
/// (`5632`, `5633`), a shield, a bow or a crossbow goes in the left hand, any other weapon in the
/// right, or in the left when the right is taken. An item whose hand is taken, or that goes in no
/// hand, is not held.
pub(super) fn hands(items: &[(u32, u8, Option<u8>)]) -> Vec<Option<Hand>> {
    let (mut left, mut right) = (false, false);
    items
        .iter()
        .map(|&(item, category, kind)| {
            let wanted = match opensacred_rules::equipment::equip_hand(item, category, kind)? {
                opensacred_rules::equipment::LEFT_HAND => Hand::Left,
                _ => Hand::Right,
            };
            if wanted == Hand::Right && !right {
                right = true;
                Some(Hand::Right)
            } else if !left && (wanted == Hand::Left || category == WEAPON) {
                left = true;
                Some(Hand::Left)
            } else {
                None
            }
        })
        .collect()
}

/// The items of `worn` that a weapon set's halves hold, each of its `gear`, in its half's hand:
/// the half 0 the left, the half 1 the right (`0x6E1690`, #3964).
pub(super) fn in_halves(worn: &[Worn], gear: &HashMap<u32, Gear>) -> Vec<InHand> {
    worn.iter()
        .filter_map(|worn| {
            let half = worn.half?;
            let gear = gear.get(&worn.item)?;
            Some(InHand {
                item: worn.item,
                category: gear.category,
                kind: gear.kind,
                hand: if half == 0 { Hand::Left } else { Hand::Right },
            })
        })
        .collect()
}

/// Whether an NPC holds a ranged weapon in a hand (`hands`): a weapon of one of the kinds
/// [`RANGED`] (`0x54A2A0`).
pub(super) fn ranged(items: &[(u32, u8, Option<u8>)]) -> bool {
    items
        .iter()
        .zip(hands(items))
        .any(|(&(_, category, kind), hand)| {
            hand.is_some() && category == WEAPON && kind.is_some_and(|kind| RANGED.contains(&kind))
        })
}

/// The class of what an NPC holds (`motions::class`): its items' categories and kinds in the
/// hands they go in (`hands`), a weapon without a kind of class 0.
pub(super) fn held_class(items: &[(u32, u8, Option<u8>)]) -> u8 {
    let (mut left, mut right) = (None, None);
    for (&(_, category, kind), hand) in items.iter().zip(hands(items)) {
        match hand {
            Some(Hand::Left) => left = Some((category == SHIELD, kind.unwrap_or(0))),
            Some(Hand::Right) => right = Some(kind.unwrap_or(0)),
            None => {}
        }
    }
    motions::class(left, right)
}

/// The weapons whose sounds a type of no sound profile takes by its family (`Weapon.pak +0x85`,
/// `0x425EC0`'s switch, #2496): five each, one of which the type's own seed picks ([`by_family`]);
/// none for the other families.
pub(super) fn family_weapons(family: u8) -> Option<[u32; 5]> {
    Some(match family {
        0 => [1724, 1725, 1726, 1728, 1729],
        1 => [1727, 1712, 1713, 1714, 1712],
        5 | 6 => [1722, 1723, 1737, 1738, 1754],
        8 | 9 => [1743, 1731, 1730, 1732, 1733],
        10..=12 => [1862, 1863, 1864, 1865, 1866],
        21..=24 => [1875, 1852, 1717, 1716, 1850],
        _ => return None,
    })
}

/// The first `rand()` of the C library after `srand(seed)` (`0x849B33`, `0x849B40`): the state
/// times 214,013 plus 2,531,011, its bits 16 to 30.
pub(super) fn first_rand(seed: u32) -> u32 {
    (seed.wrapping_mul(214_013).wrapping_add(2_531_011) >> 16) & 0x7FFF
}

/// The sound profile that a type `slot` of no profile of its own takes (`0x425EC0`, #2496): below
/// 8,191 and of a `Weapon.pak` record, a weapon of its record's family ([`family_weapons`]),
/// picked by `rand() % 5` after `srand(slot)`, and that weapon's profile; 0 for any other.
pub(super) fn by_family(
    slot: u32,
    weapons: &HashMap<u32, &opensacred_data::tables::Weapon>,
    items: &HashMap<u32, &Item>,
) -> u32 {
    if slot >= 0x1FFF {
        return 0;
    }
    let Some(record) = weapons.get(&slot) else {
        return 0;
    };
    let family = u8::try_from(record.words_84.first().copied().unwrap_or(0) >> 8).unwrap_or(0);
    let Some(choice) = family_weapons(family) else {
        return 0;
    };
    let pick = usize::try_from(first_rand(slot) % 5).unwrap_or(0);
    items.get(&choice[pick]).map_or(0, |item| item.sound())
}

/// The gear of the items of the types `slots`, resolved through `Weapon.pak` in load order as
/// `0x4257A0` copies each parent's entry onto its child's
/// (`opensacred_rules::drops::resolve_item_slots`; docs/re/equipment.md, "The item's model").
pub(super) fn gear_table<'a>(
    items: &HashMap<u32, &Item>,
    weapons: &[opensacred_data::tables::Weapon],
    kinds: &HashMap<u32, u8>,
    switches: &[opensacred_data::tables::ArmourSwitch],
    (models, textures): (&HashMap<String, String>, &HashMap<u32, String>),
    slots: impl IntoIterator<Item = &'a u32>,
) -> HashMap<u32, Gear> {
    let switch_of = switch_map(switches);
    let parents: HashMap<u32, u32> = weapons.iter().map(|w| (w.id, w.parent)).collect();
    let records: HashMap<u32, &opensacred_data::tables::Weapon> =
        weapons.iter().map(|w| (w.id, w)).collect();
    let resolved = opensacred_rules::drops::resolve_item_slots(items.keys().copied(), weapons);
    slots
        .into_iter()
        .filter_map(|&slot| {
            let root = resolved.get(&slot)?;
            let item = items.get(root).copied()?;
            let gear = Gear {
                category: category(item),
                kind: kinds.get(&slot).copied(),
                parent: parents.get(&slot).copied().unwrap_or(0),
                model: models.get(&item.name.to_ascii_uppercase()).cloned(),
                // `FX_OPAQUE` the texture of a type drawn by its effect (#1834), else left out.
                texture: match item.words_08[0] {
                    0 => None,
                    FX_OPAQUE if item.model_effect().is_none() => None,
                    number => textures.get(&number).cloned(),
                },
                counts: item.byte_03 & 2 == 0,
                // Its parent's where it has no slot of its own, as the items' table's loader
                // copies a parent's entry onto its children's (`0x4257A0` at `0x425A1A`, #2488);
                // where that is none, a weapon's of its family (#2496).
                sound: match item.sound() {
                    0 => by_family(slot, &records, items),
                    sound => sound,
                },
                size: arrows::size(item.words_14[0]),
                group: switch_of.get(&slot).copied().unwrap_or(0),
                ogre: false,
            };
            Some((slot, gear))
        })
        .collect()
}

/// A hero's slots of its hands and its back (`0x401AE0`): the right hand's, the left hand's and
/// the back's.
pub(super) const RIGHT_HAND: u8 = 13;
pub(super) const LEFT_HAND: u8 = 12;
pub(super) const BACK: u8 = 17;

/// What a figure of the choice of the hero shows of the items `slots`, each item's type in a slot
/// of a hero's (`choice`, #1130): the class of what is in its hands, by which it picks its clip,
/// and the items' models ([`showcase`]); `files` are the models' and the textures'
/// ([`model_files`], [`texture_files`]).
pub fn figure_gear(
    tables: &crate::tables::Tables,
    files: (&HashMap<String, String>, &HashMap<u32, String>),
    slots: &[(u8, u32)],
) -> Result<(u8, Vec<Held>)> {
    let items: HashMap<u32, &Item> = tables.items()?.iter().map(|i| (i.slot, i)).collect();
    let weapons = tables.weapons()?;
    let kinds: HashMap<u32, u8> = weapons.iter().map(|w| (w.id, w.bytes_1c[2])).collect();
    let types: Vec<u32> = slots.iter().map(|&(_, item)| item).collect();
    let switches = tables.armour_switches().unwrap_or(&[]);
    let gear = gear_table(&items, weapons, &kinds, switches, files, &types);
    Ok(showcase(&gear, slots))
}

/// The items `slots` on a figure of the choice of the hero, as `cUI_NetGranny` puts them on
/// (`0x6F3E90`; docs/re/equipment.md, "The choice of the hero's figures"): the slot 13's in its
/// right hand, the slot 12's in its left, on its forearm for a shield, the slot 17's on its back,
/// and those of the worn slots 0 to 7 and 14 to 16 on its skeleton; the class of what is in its
/// hands, and the models.
pub(super) fn showcase(gear: &HashMap<u32, Gear>, slots: &[(u8, u32)]) -> (u8, Vec<Held>) {
    let mut holding = Vec::new();
    let mut held = Vec::new();
    for &(slot, item) in slots {
        let Some(gear) = gear.get(&item) else {
            continue;
        };
        // Rings (slots 8 to 11) are omitted (docs/decisions/items.md, "Rings not drawn on hands").
        let (hand, mount) = match slot {
            RIGHT_HAND => (
                Hand::Right,
                if gear.category == WEAPON && opensacred_rules::sets::is_fist(item, gear.parent) {
                    Mount::HandWorn
                } else {
                    Mount::Hand
                },
            ),
            LEFT_HAND => (Hand::Left, Mount::held(item, gear.parent, gear.category)),
            BACK => (Hand::Right, Mount::Back),
            0..=7 | 14..=16 => (Hand::Right, Mount::Worn),
            _ => continue,
        };
        if mount.handed() {
            holding.push(InHand {
                item,
                category: gear.category,
                kind: gear.kind,
                hand,
            });
        }
        if let Some(model) = gear.model.clone() {
            held.push(Held {
                item,
                model,
                texture: gear.texture.clone(),
                hand,
                mount,
                slot: (!mount.handed()).then_some(slot),
            });
        }
    }
    (class_of(&holding), held)
}

/// The items of `worn` that their wearer wears on its skeleton or carries on its back: those not
/// in its hands (`holding`) whose categories are not in [`ATTACHED`] (`0x401A70`, `0x44C980`,
/// `0x555300`), each with its model and texture in the first slot that takes its category. A
/// template's are the class's own cosmetic items, which its default (`0x426580`) also gives: the
/// Seraphim's hair, the Gladiator's belt, the Battle Mage's hood, the Vampiress's hair and the
/// Dwarf's goggles (docs/re/equipment.md).
pub(super) fn worn_gear(gear: &HashMap<u32, Gear>, worn: &[Worn], holding: &[InHand]) -> Vec<Held> {
    worn.iter()
        .filter(|worn| !holding.iter().any(|held| held.item == worn.item))
        .filter_map(|worn| {
            let gear = gear.get(&worn.item)?;
            if ATTACHED.contains(&gear.category) {
                return None;
            }
            Some(Held {
                item: worn.item,
                model: gear.model.clone()?,
                texture: gear.texture.clone(),
                hand: Hand::Right,
                mount: non_hand_mount(gear.category),
                slot: opensacred_rules::equipment::slot_for(gear.category, |_| false),
            })
        })
        .collect()
}

/// The horses' `Creature.pak` class, whose level `CreateNPC` raises by the hero's riding
/// (`0x4266F0`, `fight::Raise::Horse`).
pub(super) const HORSES_CLASS: u8 = 4;

/// The record of the generator of a script's creature's roll of its level, of its cell
/// ([`Npcs::scripted_level`]): the level's offset in the creature (`+0x3FE`).
pub(super) const LEVEL_ROLL: usize = 0x3FE;
