//! The tables of `tables/` that the start and every game's load read (`items.ron`,
//! `weapons.ron`, `creatures.ron`, `motions.ron`, `balance.ron`, `type_names.ron`,
//! `mercenaries.ron`, `stairs.ron`, `item_sets.ron`, `weapon_modifiers.ron`, `runes.ron`,
//! `armour_switches.ron`, `weapon_groups.ron`, `portraits.ron`, `boss_drops.ron`, `voices.ron`,
//! `idle_noises.ron`, `ui_images.ron`), and the rules' own table of `rules/` (`hero.ron`, the game's defaults where
//! the assets hold none; docs/13 §2.2): each read and parsed once, when first asked for, and
//! shared through `sectors::Shared` (#830, #6062).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Result, anyhow};
use opensacred_data::tables::{
    ARMOUR_SWITCHES, BALANCE, BOSS_DROPS, Balance, BossDrop, CREATURES, Creature, IDLE_NOISES,
    ITEM_SETS, ITEMS, IdleNoises, Item, ItemSet, MERCENARIES, MOTIONS, Mercenary, Motion,
    PORTRAITS, Portraits, RUNES, STAIRS, Stair, TYPE_NAMES, TypeName, UI_IMAGES, UiImage, VOICES,
    Voices, WEAPON_GROUPS, WEAPON_MODIFIERS, WEAPONS, Weapon, WeaponModifier,
};
use opensacred_rules::hero::{HERO, Hero};
use serde::de::DeserializeOwned;

use crate::files;

/// A table parsed once, or why it could not be.
type Parsed<T> = OnceLock<Result<T, String>>;

/// One `stairs.ron` (`bin/treppe.bin`) entry for tests: `((x, y, floor), [to_x, to_y])`.
#[cfg(test)]
pub(crate) type StairMapping = ((u16, u16, u8), [u16; 2]);

/// The tables, parsed when first asked for: none of their files changes while the game runs.
pub struct Tables {
    dir: PathBuf,
    /// The rules' own tables' directory, `rules/`.
    rules: PathBuf,
    hero: Parsed<Hero>,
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
    armour_switches: Parsed<Vec<Vec<[u32; 2]>>>,
    weapon_groups: Parsed<Vec<Vec<u32>>>,
    portraits: Parsed<Portraits>,
    boss_drops: Parsed<Vec<BossDrop>>,
    voices: Parsed<Voices>,
    idle_noises: Parsed<IdleNoises>,
    ui_images: Parsed<Vec<UiImage>>,
    /// `stairs.ron` by its cells and floors.
    stairs_by_cell: OnceLock<HashMap<(u16, u16, u8), [u16; 2]>>,
}

impl Tables {
    /// The tables of the asset directory `assets`, none read yet.
    pub fn new(assets: &Path) -> Self {
        Self {
            dir: assets.join("tables"),
            rules: assets.join("rules"),
            hero: OnceLock::new(),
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
            stairs_by_cell: OnceLock::new(),
        }
    }

    /// `items.ron`, `Items.pak`'s types.
    pub fn items(&self) -> Result<&[Item]> {
        self.parsed(&self.items, ITEMS).map(Vec::as_slice)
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
    pub fn armour_switches(&self) -> Result<&[Vec<[u32; 2]>]> {
        self.parsed(&self.armour_switches, ARMOUR_SWITCHES)
            .map(Vec::as_slice)
    }

    /// `weapon_groups.ron`, `bin/wea.bin`'s weapon pool lists (#2651).
    pub fn weapon_groups(&self) -> Result<&[Vec<u32>]> {
        self.parsed(&self.weapon_groups, WEAPON_GROUPS)
            .map(Vec::as_slice)
    }

    /// `portraits.ron`, the creatures' dialogue and column portraits (#1032).
    pub fn portraits(&self) -> Result<&Portraits> {
        self.parsed(&self.portraits, PORTRAITS)
    }

    /// `boss_drops.ron`, the bosses' drops by their creature type (#2269).
    pub fn boss_drops(&self) -> Result<&[BossDrop]> {
        self.parsed(&self.boss_drops, BOSS_DROPS).map(Vec::as_slice)
    }

    /// `voices.ron`, the creatures' voices (`0x6852B0`, docs/re/sound.md, "The fight's sounds").
    pub fn voices(&self) -> Result<&Voices> {
        self.parsed(&self.voices, VOICES)
    }

    /// `idle_noises.ron`, the creatures' idle noises (`0x69B770`, docs/re/sound.md, "The idle
    /// noises").
    pub fn idle_noises(&self) -> Result<&IdleNoises> {
        self.parsed(&self.idle_noises, IDLE_NOISES)
    }

    /// `ui_images.ron`, the interface's images (`0x9ECEB0`, docs/re/interface.md).
    pub fn ui_images(&self) -> Result<&[UiImage]> {
        self.parsed(&self.ui_images, UI_IMAGES).map(Vec::as_slice)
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
        cell.get_or_init(|| {
            let table = parse(&self.path(file))?;
            bevy::log::debug!("tables: {file} parsed");
            Ok(table)
        })
        .as_ref()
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
        std::fs::write(dir.join("tables").join(ARMOUR_SWITCHES), "[[(1, 2)]]").unwrap();
        std::fs::write(dir.join("tables").join(WEAPON_GROUPS), "[[10, 20]]").unwrap();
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
            "[(texture: \"gui\", rect: (0, 0, 16, 16), turned: (false, false), anchors: (0, 0, 0, 0))]",
        )
        .unwrap();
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
        let portraits = tables.portraits().unwrap();
        let bosses = tables.boss_drops().unwrap();
        let voices = tables.voices().unwrap();
        let idle_noises = tables.idle_noises().unwrap();
        let ui_images = tables.ui_images().unwrap();
        assert_eq!(runes, &[100, 200]);
        assert_eq!(switches, &[vec![[1, 2]]]);
        assert_eq!(groups, &[vec![10, 20]]);
        assert_eq!(portraits.default.texture, "p");
        assert_eq!(voices.voices.len(), 1);
        assert!(idle_noises.hostile.is_empty());
        assert_eq!(ui_images.len(), 1);
        assert_eq!(ui_images[0].texture, "gui");
        // `Voices::read` and `bar::UiImages::read` load through `Tables` and still work after
        // files vanish, while a directory without `ui_images.ron` falls back to an empty table.
        let loaded = crate::voices::Voices::read(&tables).unwrap();
        assert!(loaded.has_voice(76));
        let bar_images = crate::bar::UiImages::read(&tables, &dir).unwrap();
        assert_eq!(bar_images.size(0), bevy::math::Vec2::new(16.0, 16.0));
        // Files removed: every cached table still returns the identical slice/reference.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(std::ptr::eq(sets, tables.item_sets().unwrap()));
        assert!(std::ptr::eq(mods, tables.weapon_modifiers().unwrap()));
        assert!(std::ptr::eq(runes, tables.runes().unwrap()));
        assert!(std::ptr::eq(switches, tables.armour_switches().unwrap()));
        assert!(std::ptr::eq(groups, tables.weapon_groups().unwrap()));
        assert!(std::ptr::eq(portraits, tables.portraits().unwrap()));
        assert!(std::ptr::eq(bosses, tables.boss_drops().unwrap()));
        assert!(std::ptr::eq(voices, tables.voices().unwrap()));
        assert!(std::ptr::eq(idle_noises, tables.idle_noises().unwrap()));
        assert!(std::ptr::eq(ui_images, tables.ui_images().unwrap()));
        // Missing `tables/ui_images.ron` yields an empty table without error.
        let empty = crate::bar::UiImages::read(&Tables::new(&dir), &dir).unwrap();
        assert_eq!(empty.size(0), bevy::math::Vec2::ZERO);
    }
}
