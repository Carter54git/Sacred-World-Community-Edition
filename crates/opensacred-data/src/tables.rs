//! The converted tables (docs/02 §6, §5.5, §4.1): one RON file each under the tables directory,
//! of the data files' tables (`Creature.pak`, `Weapon.pak`, `Items.pak`, `MOTIONS.PAK`,
//! `Triggers.PAK`, `bin/*.bin`) and of those that `Sacred.exe` holds in its data or its code (the
//! combat arts, the voices, the idle noises, the portraits, the bosses' drops, the drops' runes,
//! the weather's rolls, the figures of the choice of the hero, the interface's images and the
//! types' names).
//!
//! Every byte of a data file's record lands in a field: those whose meaning is not known yet keep
//! the original layout in spans named by their offset (`words_84` holds the u16 words from
//! `+0x84`), so that the semantics can be added later without converting again from a lossy
//! table.

use serde::{Deserialize, Serialize};

pub const CREATURES: &str = "creatures.ron";
pub const WEAPONS: &str = "weapons.ron";
pub const ITEMS: &str = "items.ron";
pub const MOTIONS: &str = "motions.ron";
pub const TRIGGERS: &str = "triggers.ron";
pub const BALANCE: &str = "balance.ron";
pub const WORLD_INDEX: &str = "world_index.ron";
pub const WORLD_MAP: &str = "world_map.ron";
pub const ITEM_SETS: &str = "item_sets.ron";
pub const WEAPON_MODIFIERS: &str = "weapon_modifiers.ron";
pub const WEAPON_GROUPS: &str = "weapon_groups.ron";
pub const ARMOUR_SWITCHES: &str = "armour_switches.ron";
pub const STAIRS: &str = "stairs.ron";
pub const STATIC_REMAP: &str = "static_remap.ron";
pub const MERCENARIES: &str = "mercenaries.ron";
pub const MERCENARIES_ADDON: &str = "mercenaries_addon.ron";
pub const START_POINTS: &str = "start_points.ron";
pub const ARTS: &str = "arts.ron";
pub const VOICES: &str = "voices.ron";
pub const IDLE_NOISES: &str = "idle_noises.ron";
/// The bosses' drops by their type ([`BossDrop`], #2269).
pub const BOSS_DROPS: &str = "boss_drops.ron";
pub const PORTRAITS: &str = "portraits.ron";
/// The 256 bytes of `Sacred.exe` from which the weather's choice rolls its times and its
/// intensities, by a rolling index (`0x95FA84`, `0x625290`; docs/re/weather.md), as a list of
/// numbers.
pub const WEATHER_ROLLS: &str = "weather_rolls.ron";
/// The figures of the choice of the hero that `Sacred.exe` holds (`0x9E3248`; #1130), as a list
/// of [`Figure`]s.
pub const FIGURES: &str = "figures.ron";
/// The combat arts' runes that the drops draw from, of the table that `Sacred.exe` holds
/// (`0x9565A0`, `0x559BF0`; #1183), as a list of their 123 types.
pub const RUNES: &str = "runes.ron";
/// The interface's images that `Sacred.exe` holds (`0x9ECEB0`; #1087), which the interface's
/// controls name by their [`UiImage::id`], as a list of [`UiImage`]s.
pub const UI_IMAGES: &str = "ui_images.ron";
/// The types' names that `Sacred.exe` holds (`0x8EC328`; #1171), by which the client's code
/// sorts some types (the footsteps' sounds), as a list of [`TypeName`]s in the table's order.
pub const TYPE_NAMES: &str = "type_names.ron";

/// A creature type of `Creature.pak`, in table order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Creature {
    /// Also the item slot of the creature's model.
    pub id: u32,
    pub class: u8,
    /// 0x01 flies, 0x02 big, 0x10 no shadow, 0x20 ghost, 0x40, 0x80.
    pub flags: u8,
    /// Experience `a + level × b`.
    pub experience: [u16; 2],
    pub base: [u8; 6],
    pub skills: [u8; 2],
    pub skills_extra: [u8; 16],
    pub speed: [u16; 2],
    pub bonus: [[u8; 2]; 6],
    pub bonus_value: [u8; 6],
    pub bonus_class: [u8; 6],
    pub damping: [[u8; 5]; 4],
}

/// A weapon or armour type of `Weapon.pak`, in table order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Weapon {
    /// The item type.
    pub id: u32,
    /// The item type it inherits from, or 0.
    pub parent: u32,
    /// An internal name.
    pub name: String,
    pub floats_00: [f32; 5],
    pub bytes_14: [u8; 4],
    pub float_18: f32,
    pub bytes_1c: [u8; 8],
    pub words_84: Vec<u16>,
}

/// An object type: a used slot of `Items.pak`, or of the overlay `Items03.pak`, whose one slot
/// (3999) is empty in `Items.pak`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Item {
    pub slot: u32,
    pub kind: u8,
    pub class: u8,
    pub subclass: u8,
    /// A `.GRN` file or an editor label.
    pub name: String,
    pub texture: u32,
    /// The `mixed.pak` sprite, 0 for none.
    pub sprite: u32,
    pub byte_03: u8,
    pub words_08: [u32; 2],
    pub words_14: [u32; 8],
    pub bytes_34: [u8; 3],
    pub byte_57: u8,
    pub words_58: [u32; 10],
}

impl Item {
    /// The float at `+0x57` (docs/02 §6.1), which the packed record splits between `byte_57` and
    /// the low three bytes of `words_58[0]`: the angle on the screen, in degrees, that an object of
    /// the type faces as it is made (`0x5FB530`'s event `0x40`, `0x44BCD0`); −30 for the chests,
    /// barrels and book stands of the start scripts, 90 for the heroes, 0 for most types.
    pub fn angle(&self) -> f32 {
        f32::from_bits(u32::from(self.byte_57) | self.words_58[0] << 8)
    }

    /// The flags, the record's first four bytes as a `u32` (docs/02 §6.1): `kind` in the low
    /// byte, then `class`, `subclass` and `byte_03`.
    pub fn flags(&self) -> u32 {
        u32::from_le_bytes([self.kind, self.class, self.subclass, self.byte_03])
    }

    /// The category at `+0x2E` (docs/02 §6.1), byte 2 of `words_14[6]`: what an item is and where
    /// it goes (5 weapons, 6 armour, 8 rings, 9 potions, 20 amulets, …).
    pub fn category(&self) -> u8 {
        self.words_14[6].to_le_bytes()[2]
    }

    /// The sound profile at `+0x24` (docs/02 §6.1), `words_14[4]`: a slot of `sndProfiles.pak`,
    /// whose groups a weapon's swing, hit and parry take (500 a sword, 501 a bow, 503 a knife), 0
    /// for none and for every creature (docs/re/sound.md, "The fight's sounds").
    pub fn sound(&self) -> u32 {
        self.words_14[4]
    }

    /// A creature's gib set at `+0x6F` (docs/02 §6.1), the fourth byte of `words_58[5]`: the
    /// colour of its blood and of its burst's cloud (`0x427630`), 0 red, 1 green, 2 black, 3 the
    /// bones', 4 a pale blue.
    pub fn gib_set(&self) -> u8 {
        self.words_58[5].to_le_bytes()[3]
    }

    /// The effect that the second model renderer draws on the type's model (`cGranny::renderComplex`
    /// `0x406510`; #1309): its kind 1 to 9, the byte `+0x6E` (the third byte of `words_58[5]`), and
    /// its texture's number, the word `+0x66` (the high half of `words_58[3]`), for a type whose
    /// flags have the bit `0x100000` (`0x426450`, `0x426520`), none for another.
    pub fn model_effect(&self) -> Option<(u8, u32)> {
        (self.flags() & 0x10_0000 != 0)
            .then(|| (self.words_58[5].to_le_bytes()[2], self.words_58[3] >> 16))
    }

    /// Whether this type is an element stone (`0x428680`; docs/re/items.md): `flags` bit 24
    /// (`0x0100_0000`) set and either `+0x1C` (`words_14[2]`) or `+0x61..+0x62`
    /// (`words_58[2] & 0x00FF_FF00`) non-zero (matches slots `6008..=6017` on shipped files).
    pub fn is_element_stone(&self) -> bool {
        self.flags() & 0x0100_0000 != 0
            && (self.words_14[2] != 0 || self.words_58[2] & 0x00FF_FF00 != 0)
    }
}

/// The creatures' voices (`0x6852B0`, docs/re/sound.md, "The fight's sounds"), `voices.ron`: the
/// types that speak, by the case of each type in `Sacred.exe`'s byte table at `0x68BBD0`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Voices {
    pub voices: Vec<Voice>,
}

/// A creature type's voice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Voice {
    /// The creature's type, 1 to 714.
    pub creature: u16,
    /// Its profile, a slot of `sndProfiles.pak`, or the heroes' two, of which each line takes one
    /// at random.
    pub profiles: Vec<u16>,
    /// A line of the groups 1 `ATTACK`, 2 `NORMALHIT`, 3 `CRITICALHIT` and 7 `DEATH` plays when
    /// `rand() % n` is 0: 1 always, 0 never.
    pub rolls: [u8; 4],
    /// The seconds for which a sound id that played waits before it plays again.
    pub wait: f32,
    /// The ids of its lines at a cast and when it falls unconscious, one of them at random.
    pub casts: Vec<u16>,
    pub faints: Vec<u16>,
}

impl Voice {
    /// The roll of a group, 0 for a group of none (`APPROACH`, `FOLLOW`, `FLEE`, …).
    pub fn roll(&self, group: u8) -> u8 {
        match group {
            1 => self.rolls[0],
            2 => self.rolls[1],
            3 => self.rolls[2],
            7 => self.rolls[3],
            _ => 0,
        }
    }
}

/// The creatures' portraits in the dialogues' window, `portraits.ron` (#1032; docs/re/netscript.md,
/// "Dialogues"): each type's part of a texture of the interface by `Sacred.exe`'s function
/// `0x4345C0` and its images' table `0x9ECEB0`, and the default's of a type without one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Portraits {
    pub default: Portrait,
    pub creatures: Vec<CreaturePortrait>,
    /// The portraits' column's images by the creature type (`0x435D30`, #1465): each type with
    /// one, and the index of its image among the interface's (`ui_images.ron`).
    #[serde(default)]
    pub column: Vec<ColumnPortrait>,
}

/// A creature type's picture in the portraits' column: its index among the interface's images.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct ColumnPortrait {
    pub creature: u16,
    pub image: u32,
}

/// A creature type's portrait.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct CreaturePortrait {
    pub creature: u16,
    pub portrait: Portrait,
}

/// A portrait: the texture of `texture.pak` it is a part of, by its name lower-cased
/// (`gui_portraitx34`), and its part, its left, top, width and height in pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Portrait {
    pub texture: String,
    pub rect: [u16; 4],
}

/// A type's name: the type's number (an `items.pak` slot) and its name (`TYPE_NPC_GOBLIN_WARRIOR`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct TypeName {
    pub kind: u32,
    pub name: String,
}

/// An image of the interface: its table index [`Self::id`], the texture of `texture.pak` it is a
/// part of, by its name lower-cased (`gui_main_03`), and its part, its left, top, width and height
/// in pixels; the entry 0, `INVALID`, of no size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct UiImage {
    /// Its slot index in `Sacred.exe`'s interface images table (`0x9ECEB0`, 0 to 1,886).
    pub id: u32,
    pub texture: String,
    pub rect: [u16; 4],
    /// Whether the original draws its part turned about across and along, as the table's
    /// entries whose right stands left of their left, or whose bottom above their top, do; left
    /// out of the file where it is neither (#1236).
    #[serde(default, skip_serializing_if = "straight")]
    pub turned: [bool; 2],
    /// Its two anchor points relative to its part's top left, `x0`, `y0`, `x1`, `y1`: the
    /// original's, each not 0 made relative to the part's left or top, both at the part's centre
    /// for the buttons and icons (`0x761580`); left out of the file where all are 0 (#1267).
    #[serde(default, skip_serializing_if = "unanchored")]
    pub anchors: [i16; 4],
}

/// Whether an image is turned neither way.
fn straight(turned: &[bool; 2]) -> bool {
    *turned == [false, false]
}

/// Whether an image has no anchors.
fn unanchored(anchors: &[i16; 4]) -> bool {
    *anchors == [0; 4]
}

impl Portraits {
    /// The portrait of the creature type `creature`, its own or the default.
    pub fn of(&self, creature: u32) -> &Portrait {
        self.creatures
            .iter()
            .find(|c| u32::from(c.creature) == creature)
            .map_or(&self.default, |c| &c.portrait)
    }

    /// The image of the portraits' column of the creature type `creature`, none for a type
    /// without one.
    pub fn column_image(&self, creature: u32) -> Option<u32> {
        self.column
            .iter()
            .find(|c| u32::from(c.creature) == creature)
            .map(|c| c.image)
    }
}

/// What a boss creature type adds to its death's drops, `boss_drops.ron` (#2269; docs/re/
/// items.md, "How many drops, and the bonus"): one record per boss creature type from the switch
/// at `0x533E2E`, which the converter carries as its constants (docs/08 §3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct BossDrop {
    /// The boss creature type.
    pub creature: u16,
    /// What it adds to the calls' bonus: a balance key's value, or the unnamed queen bonus.
    pub bonus: Option<BossBonus>,
    /// The calls more, `R(least, most)`.
    pub more: Option<[u8; 2]>,
    /// The treasure (`0x5516B0`): its chance per mille, its least and most key and its level's
    /// jitter.
    pub treasure: Option<[u16; 4]>,
    /// A drop of its own.
    pub special: Option<BossSpecial>,
}

/// What a boss adds to the calls' bonus ([`BossDrop::bonus`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub enum BossBonus {
    /// The value of the balance's variable of this name.
    Key(String),
    /// The unnamed boss drop bonus (`Balance.bin +0x1248`, slime-worm and insect-larva queens),
    /// read from [`Balance::queen_boss_bonus`].
    Queen,
}

/// A boss's drop of its own ([`BossDrop::special`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub enum BossSpecial {
    /// The doll 3140 in one case of 26 where none is in the world.
    Doll,
    /// The boss's calls and bonus taken back.
    Undo,
    /// No call: an item of a random set, or a class's item of 7920 to 7927.
    Anducar,
    /// No call: six treasures and, in 33 cases of 100, a unique.
    AnducarDemon,
}

/// The creatures' idle noises, `idle_noises.ron` (#714; docs/re/sound.md, "The idle noises"):
/// what each type makes in the sound manager's update as a creature hostile to the hero and as
/// one that is not, the two lists that the update follows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct IdleNoises {
    pub hostile: Vec<IdleNoise>,
    pub peaceful: Vec<IdleNoise>,
}

/// A creature type's idle noise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct IdleNoise {
    /// The creature's type, 1 to 714.
    pub creature: u16,
    /// It plays when `rand() % n` is 0, after the update's own roll: 1 always.
    pub roll: u8,
    pub sound: IdleSound,
    /// The seconds for which the sound id that played waits before it plays again.
    pub wait: f32,
    /// Added to the voices' factor of the rate, 0.45 + (`rand() % 10`) / 90, which plays the
    /// sample at its rate times the factor + 0.5 (`0x693510`, #1140); `volume` in the files
    /// converted before.
    #[serde(alias = "volume")]
    pub rate: f32,
}

/// A figure of the choice of the hero, of the table that `Sacred.exe` holds at `0x9E3248`, in the
/// screen's order (docs/re/equipment.md, "The choice of the hero's figures"; #1130).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Figure {
    /// The hero's class, its creature type: 1 the Seraphim to 9 the Daemon.
    pub class: u32,
    /// The item types it shows, 0 for none, which go into the slots 13, 12, 1, none, 0, 4, 2 and
    /// 17.
    pub items: [u32; 8],
    /// Where it stands in its camera's world, Z up, and its turn about Z in degrees.
    pub position: [f32; 3],
    pub turn: f32,
    /// Three floats that the client does not read.
    pub floats_34: [f32; 3],
    /// Its window in the screen's pixels of 1024 × 768: left, top, width and height.
    pub window: [f32; 4],
}

/// What an idle noise plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub enum IdleSound {
    /// A variant of a profile (group 0 for peaceful creatures, the state's group 0, 1, 4, 5 or 6
    /// for hostile ones), a slot of `sndProfiles.pak`.
    Profile(u16),
    /// One of `count` sound ids from `first`, at random.
    Ids { first: u16, count: u16 },
}

/// The parameters of a motion of `MOTIONS.PAK`, keyed by its global motion [`Self::id`] across
/// `models.pak` and `models03.pak`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Motion {
    /// Global motion index across `models.pak` and `models03.pak` (`MOTIONS.PAK` record index).
    pub id: u32,
    /// The motion's `.GRN` file.
    pub name: String,
    pub value_06: u16,
    pub floats_46: [f32; 4],
    pub floats_62: [f32; 9],
    pub value_be: u16,
    /// For a bow's or a crossbow's shot's clip whose arrow the converter lets go before its first
    /// fraction, the share of the clip at which it leaves the bow, the end of the drawn bow's
    /// hold (docs/decisions/fight.md, "Arrows leave the bow before it swings aside"); none for the
    /// other motions, whose arrows leave at their first fractions, as `MOTIONS.PAK` gives them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<f32>,
}

/// `bin/Balance.bin`: the client's balance variables (docs/02 §6.3), by name the 357 that the
/// keys of the balance text name (scalars and multi-column rows) plus `GoldProLevel`'s second
/// value, the typed tables extracted from the image (horse base prices, item effect norms, and
/// the unnamed queen boss drop bonus), and the seven tail tables after the image ("The tail of
/// `Balance.bin`").
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Balance {
    /// The named variables (scalars and multi-column rows), in the image's order.
    #[serde(default)]
    pub variables: Vec<BalanceVariable>,
    /// The horses' base price quadratic coefficients by class 1 to 9 (`Balance.bin +0x830`,
    /// `0x426920`; docs/re/horses.md, "The price and the horse data").
    #[serde(default)]
    pub horse_prices: Vec<HorsePrice>,
    /// The 74 item effect normalization records (`Balance.bin +0x9DC`, `0x5E22B0`): slots 0..=69
    /// for effects 800..=869, 70 for spells `< 200`, 71 for weapon arts `> 999`, 72 for skills
    /// `600..=799`, and 73 default.
    #[serde(default)]
    pub effect_norms: Vec<EffectNorm>,
    /// The unnamed boss drop bonus (`Balance.bin +0x1248`, `0xAD56D8`, `25` in shipped files)
    /// added for slime-worm queen (247) and insect-larva queen (354).
    #[serde(default)]
    pub queen_boss_bonus: Option<i32>,
    /// The tail's first table: 33 lists of records of three words (−1 or effect numbers) by the
    /// item maker's family, 0 to 32, the first `(−1, −1, n)` with the family's most sockets `n`
    /// (`opensacred_rules::drops::Sockets`), the others an effect or a range of effects each,
    /// which the quality pass reads (`opensacred_rules::drops::quality`).
    #[serde(default, alias = "tail_1")]
    pub item_families: Vec<BalanceList>,
    /// The tail's second table: the drops' weights of the quality keys 0 to 17, in their order.
    #[serde(default)]
    pub quality_weights: Vec<QualityWeight>,
    /// The tail's third table: the item maker's quality keys 0 to 15 and the values of the
    /// quality pass `0x5D2E40` they take.
    #[serde(default)]
    pub quality_passes: Vec<QualityPass>,
    /// The tail's fourth table: the horse data, nine rows of seven words by the horse's class, 1
    /// to 9 (docs/re/horses.md, "The price and the horse data"; `opensacred_rules::horses::Row`).
    #[serde(default, alias = "tail_4")]
    pub horse_data: Vec<BalanceRow>,
    /// The tail's fifth table: the parameters of a chance by an effect's value.
    #[serde(default)]
    pub effect_chances: Vec<EffectChance>,
    /// The tail's sixth table: the weapon skills' lists of weapons, of which a merchant offers
    /// one of the hero's best skill (docs/re/trade.md).
    #[serde(default)]
    pub item_lists: Vec<BalanceItems>,
    /// The tail's seventh table: the regions whose kills the overview counts (#1574), those
    /// with a name.
    #[serde(default)]
    pub regions: Vec<Region>,
    /// The words after the tail's tables: none in the file, whose seventh table ends it.
    #[serde(default)]
    pub rest: Vec<u32>,
}

/// A horse class's base price quadratic coefficients (`Balance.bin +0x830`, `0x426920`):
/// `floor((c2 * x + b) * x + a)` for `x = max(level - 1, 1)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct HorsePrice {
    /// Horse class, 1 to 9.
    pub class: u8,
    /// Quadratic coefficients `[a, b, c2]`.
    pub coefficients: [f32; 3],
}

/// An item effect normalization record (`Balance.bin +0x9DC`, `0x5E22B0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct EffectNorm {
    /// Record slot, 0 to 73.
    pub slot: u8,
    /// The six normalization floats of this record.
    pub values: [f32; 6],
}

/// An entry of the tail's first table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct BalanceList {
    pub key: u32,
    pub records: Vec<[u32; 3]>,
}

/// The weight of a quality key in the drops (docs/re/items.md, "A pass: the quality key").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct QualityWeight {
    pub key: u32,
    pub weight: u32,
}

/// The value of the quality pass that a quality key of the item maker takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct QualityPass {
    pub key: u32,
    pub value: u32,
}

/// An entry of the tail's sixth table: a key and its items' types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct BalanceItems {
    pub key: u32,
    pub items: Vec<u32>,
}

/// A region of the tail's seventh table (`0xAAAD28`, docs/02 §6.3): its record's index, its
/// areas, its name's text key and its total of kills, which the overview's line counts down
/// (docs/re/maps.md, "The overview map").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Region {
    pub index: u8,
    pub areas: Vec<u8>,
    pub name: String,
    pub total: u32,
}

/// An entry of the tail's fourth table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct BalanceRow {
    pub key: u32,
    pub words: [u32; 7],
}

/// The parameters of a chance by the value `v` of an effect (`0x5F23A0`):
/// `(1 − a/(b + v))·100 + 0.5` per cent, at most `most`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct EffectChance {
    pub effect: u32,
    pub a: f32,
    pub b: f32,
    pub most: f32,
}

/// A balance variable that a key of the balance text names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct BalanceVariable {
    /// The key, as the client's parser has it (a key that ends in `:` heads a row of values;
    /// `GoldProLevel[1]` names `GoldProLevel`'s second value).
    pub name: String,
    /// Its byte offset in the original `Balance.bin` image (informational; omitted in mod patches).
    #[serde(default)]
    pub offset: u16,
    pub value: BalanceValue,
}

/// A balance variable's value, scalar or multi-column row, of its kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub enum BalanceValue {
    F32(f32),
    I32(i32),
    F32s(Vec<f32>),
    I32s(Vec<i32>),
}

impl Balance {
    /// The value of the float variable `name` (column 0 for multi-column float rows).
    pub fn f32(&self, name: &str) -> Option<f32> {
        match &self.variables.iter().find(|v| v.name == name)?.value {
            BalanceValue::F32(value) => Some(*value),
            BalanceValue::F32s(values) => values.first().copied(),
            BalanceValue::I32(_) | BalanceValue::I32s(_) => None,
        }
    }

    /// The float at `index` of the row variable `name` (also returns a scalar `F32` at index 0).
    pub fn row_f32(&self, name: &str, index: usize) -> Option<f32> {
        match &self.variables.iter().find(|v| v.name == name)?.value {
            BalanceValue::F32s(values) => values.get(index).copied(),
            BalanceValue::F32(value) if index == 0 => Some(*value),
            BalanceValue::F32(_) | BalanceValue::I32(_) | BalanceValue::I32s(_) => None,
        }
    }

    /// The integer at `index` of the row variable `name` (also returns a scalar `I32` at index 0).
    pub fn row_i32(&self, name: &str, index: usize) -> Option<i32> {
        match &self.variables.iter().find(|v| v.name == name)?.value {
            BalanceValue::I32s(values) => values.get(index).copied(),
            BalanceValue::I32(value) if index == 0 => Some(*value),
            BalanceValue::I32(_) | BalanceValue::F32(_) | BalanceValue::F32s(_) => None,
        }
    }

    /// The value of the integer variable `name` (column 0 for multi-column integer rows).
    pub fn i32(&self, name: &str) -> Option<i32> {
        match &self.variables.iter().find(|v| v.name == name)?.value {
            BalanceValue::I32(value) => Some(*value),
            BalanceValue::I32s(values) => values.first().copied(),
            BalanceValue::F32(_) | BalanceValue::F32s(_) => None,
        }
    }

    /// Base price coefficients `[a, b, c2]` for horse `class` (1 to 9), if present.
    pub fn horse_price(&self, class: u8) -> Option<[f32; 3]> {
        self.horse_prices
            .iter()
            .find(|price| price.class == class)
            .map(|price| price.coefficients)
    }

    /// All 74 item effect normalization records indexed by `slot` (0..=73), or empty if
    /// [`Self::effect_norms`] is empty.
    pub fn effect_norms_table(&self) -> Vec<[f32; 6]> {
        if self.effect_norms.is_empty() {
            return Vec::new();
        }
        let mut table = vec![[0.0; 6]; 74];
        for norm in &self.effect_norms {
            if let Some(slot) = table.get_mut(usize::from(norm.slot)) {
                *slot = norm.values;
            }
        }
        table
    }
}

/// An item set of `bin/sets.bin`; slot 0 is unused. `items` holds the non-zero piece type ids as
/// a variable-length list so mods can define sets with more than ten pieces (`docs/13-mods.md` §8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct ItemSet {
    /// Slot index in `sets.bin` (1-based).
    pub slot: u32,
    /// Non-zero piece item type ids belonging to this set.
    pub items: Vec<u32>,
    /// Set name hash (low 31 bits are the `global.res` text id).
    pub hash: u32,
    /// Trailing metadata bytes (`bytes[0]` original count, `bytes[1]` set number).
    pub bytes: [u8; 4],
}

/// A weapon modifier of `bin/wpmod.bin`, keyed by [`Self::id`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct WeaponModifier {
    /// Zero-based record index in `bin/wpmod.bin`.
    pub id: u32,
    /// The 53 words of the fixed part.
    pub words: Vec<u32>,
    pub entries: Vec<[u32; 6]>,
}

/// A weapon pool list of `bin/wea.bin` (`tables/weapon_groups.ron`, #2651), keyed by [`Self::id`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct WeaponGroup {
    /// Zero-based pool index in `bin/wea.bin`.
    pub id: u32,
    /// Item type ids in this weapon pool (empty clears the script pool).
    pub items: Vec<u32>,
}

/// An armour class-variant switch group of `bin/Rust.bin` (`tables/armour_switches.ron`,
/// `0x42FAB0`, `0x43CA20`; #1516), keyed by [`Self::group`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct ArmourSwitch {
    /// Zero-based switch group id (`items.pak +0x74`, index in `bin/Rust.bin`).
    pub group: u16,
    /// Pairs `[creature_key, variant_item_id]` mapping creature keys to their variant item ids.
    pub variants: Vec<[u32; 2]>,
}

/// A pair of `bin/treppe.bin` (#2508), keyed by `(cell, floor)`: a cell of a floor, 0 the ground
/// and `n` a building's floor `n`, and the cell on that floor that a click on it sends the hero
/// to, a stair's or a teleport's (`0x617030`); the cursor shows the hand over it (`0x612CBC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Stair {
    pub cell: [u16; 2],
    pub floor: u8,
    pub to: [u16; 2],
}

/// A record of `bin/merc.bin`, keyed by `(x, y)`: the cell of a trader, a smith, a combat master
/// or a horse trader, whose icon the world map shows (`0x46F9B0`, `0x49A350`; #1567,
/// docs/re/maps.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Mercenary {
    pub x: u32,
    pub y: u32,
    /// 0 a trader, 1 a smith, 2 a combat master, 3 a horse trader.
    pub kind: u32,
}

/// A multiplayer start point of `bin/MultiStart.bin`, in world coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct StartPoint {
    pub x: u32,
    pub y: u32,
}

/// The combat arts of the two tables compiled into `Sacred.exe` (docs/02 §6.5,
/// docs/re/arts.md), each in its table's order. A value by the level `L` is a pair `[a, b]`,
/// `a + L × b`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Arts {
    /// The first table's: the ids 1 to 72 but 54 and 68.
    pub spells: Vec<Spell>,
    /// The second table's: 94 of the ids 1000 to 1103.
    pub weapon_arts: Vec<WeaponArt>,
}

/// A spell, an art of the first table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Spell {
    pub id: u16,
    /// The `global.res` id of its name: the hash of the record's text index in decimal (docs/02
    /// §8).
    pub name: u32,
    /// That of its long description; eleven spells have the index 0, which names no string.
    pub description: u32,
    /// That of its short description, 600 indices after the long one.
    pub short_description: u32,
    /// The icon's texture name, `GUI_SPELL_IRRITATION.TGA`.
    pub icon: String,
    /// Three sprites of the interface's table for the icon, the last the one drawn.
    pub sprites: [u32; 3],
    /// The launch type: 1 on an enemy, 2 on a friend, 3 on the ground, 4 on the dead, 5 on
    /// itself, 0 none.
    pub launch: u16,
    /// The regeneration time in seconds at the speed 1.
    pub regeneration: [u16; 2],
    /// Thirteen effects: the physical, fire, magic and poison damage, the attack, the defence in
    /// percent, the physical, fire, magic and poison resistances, the speed, the mental and the
    /// physical regeneration.
    pub effects: [[u16; 2]; 13],
    /// Three values; the value 0 is the duration in seconds for most.
    pub values: [[u16; 2]; 3],
    /// Each value's cap, 0 for none.
    pub caps: [u16; 3],
    /// 1 water, 2 air, 3 earth, 4 fire, 5 lost, 0 none.
    pub element: u16,
    /// The classes that learn and use it, a mask: 1 the Seraphim, 2 the Gladiator, 4 the Mage, 8
    /// the Dark Elf, 0x10 the Wood Elf, 0x20 the Vampiress, 0x400000 the Dwarf, 0x800000 the
    /// Daemon.
    pub classes: u32,
    /// Bit 0 not on horseback, bit 1 on horseback only with a bow, bit 2 with a two-handed weapon
    /// only.
    pub flags: u8,
}

/// A weapon art, an art of the second table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct WeaponArt {
    pub id: u16,
    /// The `global.res` ids of its name and its descriptions, as a spell's.
    pub name: u32,
    pub description: u32,
    pub short_description: u32,
    /// The icon's texture name, `GUI_MOVE_ATTACKE.TGA`.
    pub icon: String,
    pub sprites: [u32; 3],
    /// A column of the balancing sheet, which no code is known to read.
    pub value_3c: u32,
    /// The regeneration time in seconds at the speed 1.
    pub regeneration: [f32; 2],
    /// The distance it is made from: 100 to 250 the reach of the two creatures, 0 where the
    /// creature stands, below 0 for the jumps.
    pub distance: i32,
    /// The launch type, as a spell's.
    pub launch: u8,
    /// For most arts the damage's factor of each strike; for the jumps 1003 and 1032 the radius
    /// they strike within as they land, for 1083 another value.
    pub factor: [f32; 2],
    /// A second value by the level, of each art its own: the damage's factor of the strikes of
    /// 1003 and 1083, the value that 1032 gives each creature it lands by, the kicks' own.
    pub value_58: [f32; 2],
    /// A whole value by the level: for the `Rundum` arts the radius in percent of the reach.
    pub value_60: [i32; 2],
    /// Another, of each art its own.
    pub value_68: [i32; 2],
    /// The classes, a mask as a spell's.
    pub classes: u32,
    /// The flags, as a spell's.
    pub flags: u8,
}

/// A used slot of `Triggers.PAK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Trigger {
    pub slot: u32,
    pub id: u32,
    /// 20 bits (hypothesis: an object of `Static.PAK`).
    pub target: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_items_angle_is_the_float_across_its_packed_fields() {
        let item = |word| Item {
            slot: 5201,
            kind: 34,
            class: 0,
            subclass: 0,
            name: "chest.grn".into(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0; 8],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [word, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        };
        // `chest.grn`'s record: `00 00 F0 C1` at `+0x57`, and a byte of the next field at `+0x5B`.
        assert_eq!(item(0x7FC1_F000).angle(), -30.0);
        // A hero's, 90.0.
        assert_eq!(item(0x0042_B400).angle(), 90.0);
        assert_eq!(item(0).angle(), 0.0);
    }

    #[test]
    fn an_items_model_effect_is_its_kind_and_texture_where_its_flag_is_set() {
        // The Seraphim's wings 3111: the flags `0x00380502`, `+0x66` 8636, `+0x6E` 9.
        let mut wings = Item {
            slot: 3111,
            kind: 2,
            class: 5,
            subclass: 0x38,
            name: "SeraWings05.GRN".into(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [8635, 0],
            words_14: [0; 8],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0, 0, 0, 0x21BC_0000, 0, 0x0009_0000, 1520, 0, 0, 0],
        };
        assert_eq!(wings.model_effect(), Some((9, 8636)));
        wings.subclass = 0x28;
        assert_eq!(wings.model_effect(), None);
    }

    #[test]
    fn is_element_stone_follows_0x428680_flags_and_fields() {
        let mut item = Item {
            slot: 9999,
            kind: 0,
            class: 0,
            subclass: 0,
            name: "Elementstein_mod.grn".into(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0; 8],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0; 10],
        };
        // Bit 24 clear: false even with both fields set.
        item.words_14[2] = 1;
        item.words_58[2] = 0x0001_0000;
        assert!(!item.is_element_stone());
        // Bit 24 set (`byte_03 = 1`), both fields zero: false.
        item.byte_03 = 0x01;
        item.words_14[2] = 0;
        item.words_58[2] = 0xFF00_00FF; // only bytes outside +0x61..+0x62 set
        assert!(!item.is_element_stone());
        // Bit 24 set + `+0x1C` (`words_14[2]`) non-zero: true.
        item.words_14[2] = 1;
        assert!(item.is_element_stone());
        // Bit 24 set + `+0x61` (`words_58[2] & 0x0000_FF00`) non-zero: true.
        item.words_14[2] = 0;
        item.words_58[2] = 0x0000_0100;
        assert!(item.is_element_stone());
        // Bit 24 set + `+0x62` (`words_58[2] & 0x00FF_0000`) non-zero: true.
        item.words_58[2] = 0x0001_0000;
        assert!(item.is_element_stone());
    }

    #[test]
    fn balance_lookups_read_scalars_rows_horse_prices_and_effect_norms() {
        let balance = Balance {
            variables: vec![
                BalanceVariable {
                    name: "ScalarF".into(),
                    offset: 0,
                    value: BalanceValue::F32(1.5),
                },
                BalanceVariable {
                    name: "ScalarI".into(),
                    offset: 0,
                    value: BalanceValue::I32(42),
                },
                BalanceVariable {
                    name: "RowF".into(),
                    offset: 0,
                    value: BalanceValue::F32s(vec![2.0, 3.0, 4.0]),
                },
                BalanceVariable {
                    name: "RowI".into(),
                    offset: 0,
                    value: BalanceValue::I32s(vec![10, 20, 30]),
                },
            ],
            horse_prices: vec![
                HorsePrice {
                    class: 3,
                    coefficients: [3000.0, 100.0, 2.0],
                },
                HorsePrice {
                    class: 1,
                    coefficients: [1000.0, 50.0, 1.0],
                },
            ],
            effect_norms: vec![
                EffectNorm {
                    slot: 70,
                    values: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                },
                EffectNorm {
                    slot: 2,
                    values: [7.0, 8.0, 9.0, 10.0, 11.0, 12.0],
                },
                EffectNorm {
                    slot: 99,
                    values: [1.0; 6],
                },
            ],
            queen_boss_bonus: Some(25),
            ..Balance::default()
        };

        // Scalar lookups work on both scalars and column 0 of multi-column rows, and reject mismatched kinds.
        assert_eq!(balance.f32("ScalarF"), Some(1.5));
        assert_eq!(balance.f32("RowF"), Some(2.0));
        assert_eq!(balance.f32("ScalarI"), None);
        assert_eq!(balance.f32("RowI"), None);
        assert_eq!(balance.f32("Missing"), None);

        assert_eq!(balance.i32("ScalarI"), Some(42));
        assert_eq!(balance.i32("RowI"), Some(10));
        assert_eq!(balance.i32("ScalarF"), None);
        assert_eq!(balance.i32("RowF"), None);
        assert_eq!(balance.i32("Missing"), None);

        // Row lookups read all columns on rows, column 0 on scalars, and return None past end or on wrong kind.
        assert_eq!(balance.row_f32("RowF", 0), Some(2.0));
        assert_eq!(balance.row_f32("RowF", 2), Some(4.0));
        assert_eq!(balance.row_f32("RowF", 3), None);
        assert_eq!(balance.row_f32("ScalarF", 0), Some(1.5));
        assert_eq!(balance.row_f32("ScalarF", 1), None);
        assert_eq!(balance.row_f32("RowI", 0), None);
        assert_eq!(balance.row_f32("Missing", 0), None);

        assert_eq!(balance.row_i32("RowI", 0), Some(10));
        assert_eq!(balance.row_i32("RowI", 2), Some(30));
        assert_eq!(balance.row_i32("RowI", 3), None);
        assert_eq!(balance.row_i32("ScalarI", 0), Some(42));
        assert_eq!(balance.row_i32("ScalarI", 1), None);
        assert_eq!(balance.row_i32("RowF", 0), None);
        assert_eq!(balance.row_i32("Missing", 0), None);

        // Keyed horse prices.
        assert_eq!(balance.horse_price(1), Some([1000.0, 50.0, 1.0]));
        assert_eq!(balance.horse_price(3), Some([3000.0, 100.0, 2.0]));
        assert_eq!(balance.horse_price(2), None);

        // Keyed effect norms assemble a 74-slot table ignoring out-of-range slots, and stay empty when none exist.
        let norms = balance.effect_norms_table();
        assert_eq!(norms.len(), 74);
        assert_eq!(norms[2], [7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
        assert_eq!(norms[70], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(norms[0], [0.0; 6]);
        assert!(Balance::default().effect_norms_table().is_empty());

        // RON mod patch omitting `offset` deserializes cleanly.
        let patched: Balance =
            ron::from_str("(variables: [(name: \"ProzHP\", value: F32s([2.0, 3.0]))])").unwrap();
        assert_eq!(patched.row_f32("ProzHP", 0), Some(2.0));
        assert_eq!(patched.row_f32("ProzHP", 1), Some(3.0));
    }
}
