//! The objects that the scripts make: their categories ([`CHEST`], [`DOOR`], [`SPECIAL`],
//! [`FX`]), the items that a `CreateObj` lays in the world, a quest's ([`QuestItem`]) or another
//! ([`ScriptItem`]), the name of the game's texts that one goes by ([`TextName`]), and whether a
//! creature may pick an item up ([`takeable`]); docs/re/items.md, docs/re/containers.md.

use super::*;

/// The category of the chests, the barrels, the vases, the coffins, the cabinets, the book stands
/// and the shrines, which the client makes `cChest3D`s, whose draw draws their shadows
/// (`0x451300`, `0x5C97B0`), and which take their cells: a creature does not step into a cell
/// that holds one (`0x4F7E10`); the signposts are of 15, `cSpecial3D`, which casts none and
/// takes no cell.
pub(super) const CHEST: u8 = 4;
/// The category of the waters' crab and fish (163 to 166), which `0x434070` passes as it does an
/// item's type: an object of it is drawn under a liquid's surface ([`models::Sinks`]).
pub(super) const SINKING: u8 = minds::STILL_CATEGORY;
/// The category of the doors (`items.pak` 5650 to 5766, `0x428130`).
pub(super) const DOOR: u8 = 10;
/// The category of the specials (`cSpecial3D`, `0x451300`): the signposts 4993 to 4999.
pub(super) const SPECIAL: u8 = 15;
/// The FX objects' category (`cObjectFX`, docs/re/effects.md).
pub(super) const FX: u8 = 12;
/// A `CreateObj`'s height of an FX object, in the models' units (`0x4861BF`).
pub(super) const FX_HEIGHT: u8 = 0x7E;
/// The FX type of a big demon's summoning (`FX_BIG_DEMON_SUMMON`; `summonings`).
pub(super) const DEMON_SUMMON: u32 = 918;
/// The FX type of the scripts' magic bars and barriers (`FX_MAGICPRISON`; `prisons`).
pub(super) const MAGIC_PRISON: u32 = 854;
/// The FX type of the scripts' bubble prisons (`FX_BUBBLEPRISON`; `bubble_prisons`, #2750).
pub(super) const BUBBLE_PRISON: u32 = 853;
/// The dwarves' magics, `CreateObj`'s variants 1 and 2 (`0x4898B2`, `0x489920`).
pub(super) const DWARF_MAGICS: [u32; 2] = [832, 833];
/// `CreateObj`'s mark of a quest's item that it lays in the world, an object of `+0x14` bit
/// `0x800` (`0x485C10`), and the function that its taking runs, kept behind `Take:` (docs/re/
/// netscript.md, "The log's quest items"; #1256).
pub(super) const QUEST_ITEM: u8 = 0x8E;
pub(super) const ON_TAKE: u8 = 0x41;
/// The `CreateObj`'s tag of an item's use's function (`Use:`, `0x486263`).
pub(super) const ON_USE: u8 = 0x83;
/// The `CreateObj`'s tag that gives its item straight into the local hero's backpack, marked
/// until it is moved (`0x48862D` to `0x48873E`; docs/re/inventory.md, "Finding, testing and
/// placing"; #3543).
pub(super) const TO_PACK: u8 = 0x3F;
/// The keys' category (`0x428170`), whose items such a `CreateObj` puts into the keys' list
/// rather than the backpack, their objects destroyed (`0x4886F2`; docs/re/containers.md, "The
/// triggers' keys").
pub(super) const KEY: u8 = 14;
/// A quest's item's quality key as a drop: a plain item's, made by no item maker.
pub(super) const QUEST_KEY: u8 = 16;
/// `CreateObj`'s mark of an item only raised to its level (`0x485E70`, the flag that `0x487D1D`
/// tests): the scripts' own uniques 7911 to 7930 and a few others.
pub(super) const RAISED: u8 = 0x9E;
/// The bit of an `items.pak` record's byte `+0x02` of a type that nobody picks up, its first
/// word's bit 22 (`0x427920`): the signposts 4993 to 4999 and `windstrauch.grn` (#1476).
pub(super) const UNTAKEABLE: u8 = 0x40;

/// Whether a creature may pick up an item of the type `item` (`0x427920`; docs/re/items.md,
/// "The walk"): of the categories 5 to 9, 13 to 25, 28, 29 and 33, and without [`UNTAKEABLE`].
pub(super) fn takeable(item: &Item) -> bool {
    matches!(category(item), 5..=9 | 13..=25 | 28 | 29 | 33) && item.subclass & UNTAKEABLE == 0
}

/// An item that a `CreateObj` of an item's type without [`QUEST_ITEM`] lays in the world, which the
/// hero picks up as any lying item (seen in the original, #1296): its placement, which is not
/// placed again once taken ([`Npcs::taken`]), its `Use:` function ([`ON_USE`], #1272), and the
/// function its taking runs ([`ON_TAKE`], `Take:`; seen in the original, #2891).
#[derive(Component, Clone, Debug, PartialEq)]
pub struct ScriptItem {
    pub index: usize,
    pub uses: Option<String>,
    pub take: Option<String>,
}

/// A quest's item that a `CreateObj` of [`QUEST_ITEM`] lays in the world, which the hero picks up
/// as a drop (`pickup`, #1256): the function its taking runs, and its placement, which is not
/// placed again once taken ([`Npcs::taken`]).
#[derive(Component, Clone, Debug, PartialEq)]
pub struct QuestItem {
    pub take: Option<String>,
    pub index: usize,
    /// Its script name (its `CreateObj`'s first `0x01`), by which the test `0x3A` asks for it.
    pub name: Option<String>,
}

/// The name of the game's texts that an item the scripts laid goes by, which the cursor shows in
/// place of its type's (#1360): its `CreateObj`'s first `0x01` of the prefix `res:`, case aside.
/// The scripts' field reader keys such a name alone, any other 0 (`0x4737CA`); the object keeps
/// the key (`+0x3C`), and its name is the key's text where it has one, else its type's
/// (`0x44A250`, from `cEngine::updateWorldCursor`, `0x611E70`).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct TextName(pub String);

impl TextName {
    /// The text name of the script name `key`; none for a name without the prefix.
    pub(super) fn of(key: &str) -> Option<Self> {
        match key.get(..4) {
            Some(prefix) if prefix.eq_ignore_ascii_case("res:") => Some(Self(key[4..].to_owned())),
            _ => None,
        }
    }
}
