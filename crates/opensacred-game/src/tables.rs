//! The tables of `tables/` that the start and every game's load read (`arts.ron`, `items.ron`,
//! `weapons.ron`, `creatures.ron`, `motions.ron`, `balance.ron`, `type_names.ron`,
//! `mercenaries.ron`, `stairs.ron`, `item_sets.ron`, `weapon_modifiers.ron`, `runes.ron`,
//! `armour_switches.ron`, `weapon_groups.ron`, `portraits.ron`, `boss_drops.ron`, `voices.ron`,
//! `idle_noises.ron`, `ui_images.ron`, `figures.ron`, `weather_rolls.ron`), the hero and sound
//! indexes (`heroes/heroes.ron`, `sound/sound.ron`), and the rules' own table of `rules/`
//! (`hero.ron`, the game's defaults where the assets hold none; docs/13 §2.2): each read and
//! parsed once, when first asked for, and shared through `sectors::Shared` (#830, #6062).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use anyhow::{Result, anyhow};
use opensacred_data::heroes::{self, Heroes};
use opensacred_data::sound::{self, Sound};
use opensacred_data::tables::{
    ARMOUR_SWITCHES, ARTS, ArmourSwitch, Arts, BALANCE, BOSS_DROPS, Balance, BossDrop, CREATURES,
    Creature, FIGURES, Figure, IDLE_NOISES, ITEM_SETS, ITEMS, IdleNoises, Item, ItemSet,
    MERCENARIES, MOTIONS, Mercenary, Motion, PORTRAITS, Portraits, RUNES, STAIRS, Stair,
    TYPE_NAMES, TypeName, UI_IMAGES, UiImage, VOICES, Voices, WEAPON_GROUPS, WEAPON_MODIFIERS,
    WEAPONS, WEATHER_ROLLS, Weapon, WeaponGroup, WeaponModifier,
};
use opensacred_rules::hero::{HERO, Hero};
use serde::de::DeserializeOwned;

use crate::files;

/// A table parsed once, or why it could not be.
type Parsed<T> = OnceLock<Result<T, String>>;

/// An optional table parsed once: `Ok(None)` when absent, `Ok(Some(_))` when parsed, `Err(_)`
/// when present on disk but unreadable or malformed.
type Optional<T> = OnceLock<Result<Option<T>, String>>;

/// One `stairs.ron` (`bin/treppe.bin`) entry for tests: `((x, y, floor), [to_x, to_y])`.
#[cfg(test)]
pub(crate) type StairMapping = ((u16, u16, u8), [u16; 2]);

/// The tables, parsed when first asked for: none of their files changes while the game runs.
pub struct Tables {
    assets: PathBuf,
    dir: PathBuf,
    /// The rules' own tables' directory, `rules/`.
    rules: PathBuf,
    heroes: Parsed<Heroes>,
    sound: Parsed<Arc<Sound>>,
    hero: Parsed<Hero>,
    arts: Parsed<Arts>,
    items: Parsed<Vec<Item>>,
    weapons: Parsed<Vec<Weapon>>,
    creatures: Parsed<Vec<Creature>>,
    motions: Parsed<Vec<Motion>>,
    balance: Parsed<Balance>,
    type_names: Parsed<Vec<TypeName>>,
    mercenaries: Parsed<Vec<Mercenary>>,
    stairs: Parsed<Vec<Stair>>,
    item_sets: Parsed<Vec<ItemSet>>,
    weapon_modifiers: Parsed<Vec<WeaponModifier>>,
    runes: Parsed<Vec<u32>>,
    armour_switches: Parsed<Vec<ArmourSwitch>>,
    weapon_groups: Parsed<Vec<WeaponGroup>>,
    portraits: Optional<Portraits>,
    boss_drops: Parsed<Vec<BossDrop>>,
    voices: Optional<Voices>,
    idle_noises: Optional<IdleNoises>,
    ui_images: Optional<Vec<UiImage>>,
    figures: Parsed<Vec<Figure>>,
    weather_rolls: Optional<Vec<u8>>,
    /// `stairs.ron` by its cells and floors.
    stairs_by_cell: OnceLock<HashMap<(u16, u16, u8), [u16; 2]>>,
}

impl Tables {
    /// The tables of the asset directory `assets`, none read yet.
    pub fn new(assets: &Path) -> Self {
        Self {
            assets: assets.to_path_buf(),
            dir: assets.join("tables"),
            rules: assets.join("rules"),
            heroes: OnceLock::new(),
            sound: OnceLock::new(),
            hero: OnceLock::new(),
            arts: OnceLock::new(),
            items: OnceLock::new(),
            weapons: OnceLock::new(),
            creatures: OnceLock::new(),
            motions: OnceLock::new(),
            balance: OnceLock::new(),
            type_names: OnceLock::new(),
            mercenaries: OnceLock::new(),
            stairs: OnceLock::new(),
            item_sets: OnceLock::new(),
            weapon_modifiers: OnceLock::new(),
            runes: OnceLock::new(),
            armour_switches: OnceLock::new(),
            weapon_groups: OnceLock::new(),
            portraits: OnceLock::new(),
            boss_drops: OnceLock::new(),
            voices: OnceLock::new(),
            idle_noises: OnceLock::new(),
            ui_images: OnceLock::new(),
            figures: OnceLock::new(),
            weather_rolls: OnceLock::new(),
            stairs_by_cell: OnceLock::new(),
        }
    }

    /// `heroes/heroes.ron`, the starting hero templates and shipped Underworld heroes.
    pub fn heroes(&self) -> Result<&Heroes> {
        self.parsed_at(&self.heroes, self.assets.join("heroes").join(heroes::INDEX))
    }

    /// `sound/sound.ron`, the sound profiles, music, and ambient sample index.
    pub fn sound(&self) -> Result<&Arc<Sound>> {
        self.sound
            .get_or_init(|| {
                let path = self.assets.join("sound").join(sound::INDEX);
                let table: Sound = parse(&path)?;
                bevy::log::debug!("tables: {} parsed", path.display());
                Ok(Arc::new(table))
            })
            .as_ref()
            .map_err(|e| anyhow!("{e}"))
    }

    /// `arts.ron`, the spells' and weapon arts' tables.
    pub fn arts(&self) -> Result<&Arts> {
        self.parsed(&self.arts, ARTS)
    }

    /// `items.ron`, `Items.pak`'s types.
    pub fn items(&self) -> Result<&[Item]> {
        self.parsed(&self.items, ITEMS).map(Vec::as_slice)
    }

    /// The `items.pak +0x14` size (`opensacred_rules::arrows::size`) of item type `slot`, read
    /// from `items.ron`; none when `items.ron` is absent or lacks `slot`.
    pub fn item_size(&self, slot: u32) -> Option<f32> {
        self.items()
            .ok()?
            .iter()
            .find(|item| item.slot == slot)
            .map(|item| crate::arrows::size(item.words_14[0]))
    }

    /// Builds a [`Tables`] pre-populated with `items` in memory for tests.
    #[cfg(test)]
    pub(crate) fn with_items(items: Vec<Item>) -> Self {
        let tables = Self::new(Path::new("no assets"));
        let _ = tables.items.set(Ok(items));
        tables
    }

    /// `weapons.ron`, `Weapon.pak`'s records.
    pub fn weapons(&self) -> Result<&[Weapon]> {
        self.parsed(&self.weapons, WEAPONS).map(Vec::as_slice)
    }

    /// `creatures.ron`, `Creature.pak`'s records.
    pub fn creatures(&self) -> Result<&[Creature]> {
        self.parsed(&self.creatures, CREATURES).map(Vec::as_slice)
    }

    /// `motions.ron`, `MOTIONS.PAK`'s records.
    pub fn motions(&self) -> Result<&[Motion]> {
        self.parsed(&self.motions, MOTIONS).map(Vec::as_slice)
    }

    /// `balance.ron`, the balance's variables.
    pub fn balance(&self) -> Result<&Balance> {
        self.parsed(&self.balance, BALANCE)
    }

    /// `type_names.ron`, the types' names of `Sacred.exe` (#1171).
    pub fn type_names(&self) -> Result<&[TypeName]> {
        self.parsed(&self.type_names, TYPE_NAMES).map(Vec::as_slice)
    }

    /// `mercenaries.ron`, `bin/merc.bin`'s places of the traders, the smiths, the combat masters
    /// and the horse traders, which the world map shows (#1567).
    pub fn mercenaries(&self) -> Result<&[Mercenary]> {
        self.parsed(&self.mercenaries, MERCENARIES)
            .map(Vec::as_slice)
    }

    /// `stairs.ron`, `bin/treppe.bin`'s cells and the cells a click on them sends the hero to
    /// (#2508).
    pub fn stairs(&self) -> Result<&[Stair]> {
        self.parsed(&self.stairs, STAIRS).map(Vec::as_slice)
    }

    /// `item_sets.ron`, the item sets table.
    pub fn item_sets(&self) -> Result<&[ItemSet]> {
        self.parsed(&self.item_sets, ITEM_SETS).map(Vec::as_slice)
    }

    /// `weapon_modifiers.ron`, `bin/wpmod.bin`'s weapon and armour modifier templates.
    pub fn weapon_modifiers(&self) -> Result<&[WeaponModifier]> {
        self.parsed(&self.weapon_modifiers, WEAPON_MODIFIERS)
            .map(Vec::as_slice)
    }

    /// `runes.ron`, the combat arts' runes drawn by drops (#1183).
    pub fn runes(&self) -> Result<&[u32]> {
        self.parsed(&self.runes, RUNES).map(Vec::as_slice)
    }

    /// `armour_switches.ron`, the classes' armour variant switch groups (#1516).
    pub fn armour_switches(&self) -> Result<&[ArmourSwitch]> {
        self.parsed(&self.armour_switches, ARMOUR_SWITCHES)
            .map(Vec::as_slice)
    }

    /// `weapon_groups.ron`, `bin/wea.bin`'s weapon pool lists (#2651).
    pub fn weapon_groups(&self) -> Result<&[WeaponGroup]> {
        self.parsed(&self.weapon_groups, WEAPON_GROUPS)
            .map(Vec::as_slice)
    }

    /// `portraits.ron`, the creatures' dialogue and column portraits (#1032); `Ok(None)` when
    /// absent.
    pub fn portraits(&self) -> Result<Option<&Portraits>> {
        self.optional(&self.portraits, PORTRAITS)
    }

    /// `boss_drops.ron`, the bosses' drops by their creature type (#2269).
    pub fn boss_drops(&self) -> Result<&[BossDrop]> {
        self.parsed(&self.boss_drops, BOSS_DROPS).map(Vec::as_slice)
    }

    /// `voices.ron`, the creatures' voices (`0x6852B0`, docs/re/sound.md, "The fight's sounds");
    /// `Ok(None)` when absent.
    pub fn voices(&self) -> Result<Option<&Voices>> {
        self.optional(&self.voices, VOICES)
    }

    /// `idle_noises.ron`, the creatures' idle noises (`0x69B770`, docs/re/sound.md, "The idle
    /// noises"); `Ok(None)` when absent.
    pub fn idle_noises(&self) -> Result<Option<&IdleNoises>> {
        self.optional(&self.idle_noises, IDLE_NOISES)
    }

    /// `ui_images.ron`, the interface's images (`0x9ECEB0`, docs/re/interface.md); `Ok(None)` when
    /// absent.
    pub fn ui_images(&self) -> Result<Option<&[UiImage]>> {
        Ok(self
            .optional(&self.ui_images, UI_IMAGES)?
            .map(Vec::as_slice))
    }

    /// The cell that a click on the global cell `cell` of the floor `floor` (0 the ground, `n` a
    /// building's floor `n`) sends the hero to, where `stairs.ron` holds it (`0x617030`, by the
    /// key that `0x612B30` packs, #2508); none where it holds none or cannot be read.
    pub fn stair_to(&self, (x, y): (i32, i32), floor: usize) -> Option<(i32, i32)> {
        let by_cell = self.stairs_by_cell.get_or_init(|| match self.stairs() {
            Ok(stairs) => stairs
                .iter()
                .map(|stair| ((stair.cell[0], stair.cell[1], stair.floor), stair.to))
                .collect(),
            Err(e) => {
                bevy::log::warn!("tables: no stairs' cells: {e}");
                HashMap::new()
            }
        });
        let key = (
            u16::try_from(x).ok()?,
            u16::try_from(y).ok()?,
            u8::try_from(floor).ok()?,
        );
        by_cell
            .get(&key)
            .map(|&[x, y]| (i32::from(x), i32::from(y)))
    }

    /// `figures.ron`, the hero-choice showcase figures (`0x9E3248`).
    pub fn figures(&self) -> Result<&[Figure]> {
        self.parsed(&self.figures, FIGURES).map(Vec::as_slice)
    }

    /// `weather_rolls.ron`, `Sacred.exe`'s 256 weather and flier roll bytes (`0x95FA84`);
    /// `Ok(None)` when absent.
    pub fn weather_rolls(&self) -> Result<Option<&[u8]>> {
        Ok(self
            .optional(&self.weather_rolls, WEATHER_ROLLS)?
            .map(Vec::as_slice))
    }

    /// `rules/hero.ron`, the rules' own table of the hero, within its fields' ranges
    /// ([`Hero::check`]); the game's defaults where the assets hold no such file.
    pub fn hero(&self) -> Result<&Hero> {
        self.hero
            .get_or_init(|| {
                let path = self.rules.join(HERO);
                if !files::exists(&path) {
                    return Ok(Hero::default());
                }
                let hero: Hero = parse(&path)?;
                hero.check()
                    .map_err(|e| format!("checking {}: {e}", path.display()))?;
                bevy::log::info!("tables: {} read", path.display());
                Ok(hero)
            })
            .as_ref()
            .map_err(|e| anyhow!("{e}"))
    }

    /// The path of the table `file`, for messages.
    pub fn path(&self, file: &str) -> PathBuf {
        self.dir.join(file)
    }

    /// Test tables with pre-populated `stairs.ron` (`bin/treppe.bin`) entries.
    #[cfg(test)]
    pub(crate) fn with_stairs(entries: &[StairMapping]) -> Self {
        let tables = Self::new(Path::new(""));
        let _ = tables.stairs_by_cell.set(entries.iter().copied().collect());
        tables
    }

    /// The table `file`, read and parsed into `cell` the first time.
    fn parsed<'a, T: DeserializeOwned>(&self, cell: &'a Parsed<T>, file: &str) -> Result<&'a T> {
        self.parsed_at(cell, self.path(file))
    }

    /// The file at `path`, read and parsed into `cell` the first time.
    fn parsed_at<'a, T: DeserializeOwned>(
        &self,
        cell: &'a Parsed<T>,
        path: PathBuf,
    ) -> Result<&'a T> {
        cell.get_or_init(|| {
            let table = parse(&path)?;
            bevy::log::debug!("tables: {} parsed", path.display());
            Ok(table)
        })
        .as_ref()
        .map_err(|e| anyhow!("{e}"))
    }

    /// The optional table `file`, read and parsed into `cell` the first time; `Ok(None)` when the
    /// file does not exist, `Err` when present but unreadable or malformed.
    fn optional<'a, T: DeserializeOwned>(
        &self,
        cell: &'a Optional<T>,
        file: &str,
    ) -> Result<Option<&'a T>> {
        cell.get_or_init(|| {
            let path = self.path(file);
            if !files::exists(&path) {
                return Ok(None);
            }
            let table = parse(&path)?;
            bevy::log::debug!("tables: {file} parsed");
            Ok(Some(table))
        })
        .as_ref()
        .map(Option::as_ref)
        .map_err(|e| anyhow!("{e}"))
    }
}

/// The table at `path`, read and parsed, or why it could not be.
fn parse<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text =
        files::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("parsing {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_parsed_once_and_its_failure_kept() {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-tables-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tables")).unwrap();
        std::fs::write(
            dir.join("tables").join(BALANCE),
            ron::to_string(&Balance::default()).unwrap(),
        )
        .unwrap();
        let tables = Tables::new(&dir);
        let first = tables.balance().unwrap();
        // The file gone, the table stays as it was parsed.
        std::fs::remove_file(dir.join("tables").join(BALANCE)).unwrap();
        assert!(std::ptr::eq(first, tables.balance().unwrap()));
        let error = tables.items().unwrap_err().to_string();
        assert!(
            error.contains("reading") && error.contains(ITEMS),
            "{error}"
        );
        std::fs::write(dir.join("tables").join(ITEMS), "[]").unwrap();
        assert!(tables.items().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_heros_table_is_the_defaults_without_a_file_and_checked_with_one() {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-rules-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("rules")).unwrap();
        assert_eq!(Tables::new(&dir).hero().unwrap(), &Hero::default());
        let write = |text: &str| {
            std::fs::write(dir.join("rules").join(HERO), text).unwrap();
            Tables::new(&dir)
        };
        // A slot every fifth level from 5 to 65, thirteen offered, the rest the defaults.
        let tables = write(
            "(skills: (opens_at: Some([5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65]), offered: 13))",
        );
        let hero = tables.hero().unwrap();
        assert_eq!(
            (
                hero.skills.offered,
                hero.skills.held,
                hero.skills.opens_at.as_ref().map(Vec::len)
            ),
            (13, 0, Some(13))
        );
        let out = write("(skills: (offered: 17))")
            .hero()
            .unwrap_err()
            .to_string();
        assert!(
            out.contains("checking") && out.contains("skills.offered"),
            "{out}"
        );
        let unknown = write("(skills: (offerd: 13))")
            .hero()
            .unwrap_err()
            .to_string();
        assert!(unknown.contains("parsing"), "{unknown}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn remaining_ron_tables_parse_once_and_cache() {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-game-tables-extra-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tables")).unwrap();
        std::fs::write(dir.join("tables").join(ITEM_SETS), "[]").unwrap();
        std::fs::write(dir.join("tables").join(WEAPON_MODIFIERS), "[]").unwrap();
        std::fs::write(dir.join("tables").join(RUNES), "[100, 200]").unwrap();
        std::fs::write(
            dir.join("tables").join(ARMOUR_SWITCHES),
            "[(group: 0, variants: [(1, 2)])]",
        )
        .unwrap();
        std::fs::write(
            dir.join("tables").join(WEAPON_GROUPS),
            "[(id: 0, items: [10, 20])]",
        )
        .unwrap();
        std::fs::write(
            dir.join("tables").join(PORTRAITS),
            "(default: (texture: \"p\", rect: (0, 0, 96, 128)), creatures: [])",
        )
        .unwrap();
        std::fs::write(dir.join("tables").join(BOSS_DROPS), "[]").unwrap();
        std::fs::write(
            dir.join("tables").join(VOICES),
            "(voices: [(creature: 76, profiles: [1020], rolls: (1, 1, 1, 1), wait: 2.0, casts: [], faints: [])])",
        )
        .unwrap();
        std::fs::write(
            dir.join("tables").join(IDLE_NOISES),
            "(hostile: [], peaceful: [])",
        )
        .unwrap();
        std::fs::write(
            dir.join("tables").join(UI_IMAGES),
            "[(id: 0, texture: \"gui\", rect: (0, 0, 16, 16), turned: (false, false), anchors: (0, 0, 0, 0))]",
        )
        .unwrap();
        std::fs::write(
            dir.join("tables").join(FIGURES),
            "[(class: 3, items: (1726, 0, 4054, 0, 0, 0, 0, 0), position: (-100.0, -82.5, -59.0), turn: -30.0, floats_34: (-80.0, 90.0, 40.0), window: (35.0, 320.0, 120.0, 320.0))]",
        )
        .unwrap();
        std::fs::write(dir.join("tables").join(WEATHER_ROLLS), "[12, 34, 56]").unwrap();
        std::fs::create_dir_all(dir.join("textures").join("texture")).unwrap();
        std::fs::write(
            dir.join("textures")
                .join("texture")
                .join(format!("0-gui.{}", opensacred_data::texture::EXTENSION)),
            [],
        )
        .unwrap();
        let tables = Tables::new(&dir);
        let sets = tables.item_sets().unwrap();
        let mods = tables.weapon_modifiers().unwrap();
        let runes = tables.runes().unwrap();
        let switches = tables.armour_switches().unwrap();
        let groups = tables.weapon_groups().unwrap();
        let portraits = tables.portraits().unwrap().unwrap();
        let bosses = tables.boss_drops().unwrap();
        let voices = tables.voices().unwrap().unwrap();
        let idle_noises = tables.idle_noises().unwrap().unwrap();
        let ui_images = tables.ui_images().unwrap().unwrap();
        let figures = tables.figures().unwrap();
        let weather_rolls = tables.weather_rolls().unwrap().unwrap();
        assert_eq!(runes, &[100, 200]);
        assert_eq!(
            switches,
            &[ArmourSwitch {
                group: 0,
                variants: vec![[1, 2]]
            }]
        );
        assert_eq!(
            groups,
            &[WeaponGroup {
                id: 0,
                items: vec![10, 20]
            }]
        );
        assert_eq!(portraits.default.texture, "p");
        assert_eq!(voices.voices.len(), 1);
        assert!(idle_noises.hostile.is_empty());
        assert_eq!(ui_images.len(), 1);
        assert_eq!(ui_images[0].texture, "gui");
        assert_eq!(figures.len(), 1);
        assert_eq!(figures[0].class, 3);
        assert_eq!(weather_rolls, &[12, 34, 56]);
        // `Voices::read`, `bar::UiImages::read`, and `weather::Rolls::read` load through `Tables`
        // and still work after files vanish, while a directory without `ui_images.ron` or
        // `weather_rolls.ron` falls back to an empty table.
        let loaded = crate::voices::Voices::read(&tables).unwrap();
        assert!(loaded.has_voice(76));
        let bar_images = crate::bar::UiImages::read(&tables, &dir).unwrap();
        assert_eq!(bar_images.size(0), bevy::math::Vec2::new(16.0, 16.0));
        let rolls = crate::weather::Rolls::read(&tables).unwrap();
        assert_eq!(rolls.as_slice(), &[12, 34, 56]);
        // Files removed: every cached table still returns the identical slice/reference.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(std::ptr::eq(sets, tables.item_sets().unwrap()));
        assert!(std::ptr::eq(mods, tables.weapon_modifiers().unwrap()));
        assert!(std::ptr::eq(runes, tables.runes().unwrap()));
        assert!(std::ptr::eq(switches, tables.armour_switches().unwrap()));
        assert!(std::ptr::eq(groups, tables.weapon_groups().unwrap()));
        assert!(std::ptr::eq(
            portraits,
            tables.portraits().unwrap().unwrap()
        ));
        assert!(std::ptr::eq(bosses, tables.boss_drops().unwrap()));
        assert!(std::ptr::eq(voices, tables.voices().unwrap().unwrap()));
        assert!(std::ptr::eq(
            idle_noises,
            tables.idle_noises().unwrap().unwrap()
        ));
        assert!(std::ptr::eq(
            ui_images,
            tables.ui_images().unwrap().unwrap()
        ));
        assert!(std::ptr::eq(figures, tables.figures().unwrap()));
        assert!(std::ptr::eq(
            weather_rolls,
            tables.weather_rolls().unwrap().unwrap()
        ));
        assert_eq!(
            crate::weather::Rolls::read(&tables).unwrap().as_slice(),
            &[12, 34, 56]
        );
        // Missing `tables/ui_images.ron` or `tables/weather_rolls.ron` yields an empty table.
        let empty = crate::bar::UiImages::read(&Tables::new(&dir), &dir).unwrap();
        assert_eq!(empty.size(0), bevy::math::Vec2::ZERO);
        let empty_rolls = crate::weather::Rolls::read(&Tables::new(&dir)).unwrap();
        assert!(empty_rolls.as_slice().is_empty());
    }

    #[test]
    fn arts_table_parses_once_caches_across_removal_and_falls_back_when_missing() {
        use opensacred_data::tables::{Spell, WeaponArt};

        let dir = std::env::temp_dir().join(format!(
            "opensacred-game-tables-arts-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tables")).unwrap();
        let sample = Arts {
            spells: vec![Spell {
                id: 18,
                name: 0,
                description: 0,
                short_description: 0,
                icon: String::new(),
                sprites: [0; 3],
                launch: 1,
                regeneration: [12, 4],
                effects: [[0; 2]; 13],
                values: [[0; 2]; 3],
                caps: [0; 3],
                element: 0,
                classes: 1,
                flags: 0,
            }],
            weapon_arts: vec![WeaponArt {
                id: 1071,
                name: 0,
                description: 0,
                short_description: 0,
                icon: String::new(),
                sprites: [0; 3],
                value_3c: 0,
                regeneration: [10.0, 5.0],
                distance: 130,
                launch: 1,
                factor: [0.75, 0.05],
                value_58: [0.0; 2],
                value_60: [0; 2],
                value_68: [0; 2],
                classes: 1,
                flags: 0,
            }],
        };
        std::fs::write(
            dir.join("tables").join(ARTS),
            ron::to_string(&sample).unwrap(),
        )
        .unwrap();

        let tables = Tables::new(&dir);
        let first = tables.arts().unwrap();
        assert_eq!(first.spells.len(), 1);
        assert_eq!(first.weapon_arts.len(), 1);
        let from_new = crate::arts::HeroArts::new_game(&tables, 1, &[], Vec::new(), None);
        let from_hero = crate::arts::HeroArts::of_hero(&tables, 1, &[], Vec::new(), None);
        assert_eq!(from_new.tables.as_ref(), &sample);
        assert_eq!(from_hero.tables.as_ref(), &sample);

        std::fs::remove_dir_all(&dir).unwrap();
        assert!(std::ptr::eq(first, tables.arts().unwrap()));
        let after_removal = crate::arts::HeroArts::new_game(&tables, 1, &[], Vec::new(), None);
        assert_eq!(after_removal.tables.as_ref(), &sample);

        let missing = Tables::new(&dir);
        assert!(missing.arts().is_err());
        let fallback = crate::arts::HeroArts::new_game(&missing, 1, &[], Vec::new(), None);
        assert_eq!(fallback.tables.as_ref(), &Arts::default());
    }

    #[test]
    fn heroes_sound_and_optional_tables_cache_and_surface_parse_errors() {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-game-tables-heroes-sound-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("heroes")).unwrap();
        std::fs::create_dir_all(dir.join("sound")).unwrap();
        std::fs::create_dir_all(dir.join("tables")).unwrap();
        std::fs::write(
            dir.join("heroes").join(heroes::INDEX),
            "(heroes: [], saved: [])",
        )
        .unwrap();
        std::fs::write(
            dir.join("sound").join(sound::INDEX),
            "(samples: [], profiles: [], music: [], names: [])",
        )
        .unwrap();

        let tables = Tables::new(&dir);
        let heroes_ref = tables.heroes().unwrap();
        let sound_ref = tables.sound().unwrap();
        let index = crate::sound::Index::read(&tables).unwrap();
        assert!(Arc::ptr_eq(&index.0, sound_ref));

        // Optional tables return `Ok(None)` when absent.
        assert!(tables.ui_images().unwrap().is_none());
        assert!(tables.portraits().unwrap().is_none());
        assert!(tables.voices().unwrap().is_none());
        assert!(tables.idle_noises().unwrap().is_none());
        assert!(tables.weather_rolls().unwrap().is_none());

        // Cached `heroes` and `sound` survive disk removal.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(std::ptr::eq(heroes_ref, tables.heroes().unwrap()));
        assert!(Arc::ptr_eq(sound_ref, tables.sound().unwrap()));

        // Malformed optional table surfaces a parse error instead of silently falling back.
        std::fs::create_dir_all(dir.join("tables")).unwrap();
        std::fs::write(dir.join("tables").join(WEATHER_ROLLS), "not valid ron").unwrap();
        let bad = Tables::new(&dir);
        let err = bad.weather_rolls().unwrap_err().to_string();
        assert!(err.contains("parsing"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
