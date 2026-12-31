//! The heroes' folder (#2551, #4192, #4193; docs/re/underworld.md, "When the original writes
//! one"): a hero of a game written to one of the choice's eight slots, `heroes/hero%02d.ron`
//! beside the saves, its character (`saves::Character`) in RON as a save's `character.ron` is
//! (PLAN.md, ADR-08), in place of the original's `Save\Hero%.2d.pax`; the choices' pedestals show
//! it, and a game started with it takes its character again (`saves::Chosen`). The game makes the
//! folder where there is none, once the items' tables are read, with the installation's two heroes
//! of the Underworld campaign in it (`shipped_heroes`; docs/decisions/interface.md, "The
//! installation's Underworld heroes"), `hero06.ron` and `hero07.ron`, as the
//! original's installer lays its `Save\Hero06.pax` and `Hero07.pax` ([`check`]). The console's
//! `export SLOT` writes a hero, and so does the menu over a game's Export through the choice in
//! its export mode (`choice`, #2554), whose Delete erases one (#2552); the console's `exports
//! restore` writes the installation's again into their slots where those are free. A slot's
//! `hero%02d.hero` of the format before (#2551, #4095), a ZIP of its summary and its hero, is
//! written again as its `.ron` where the slot holds none, as the folder is read, and is left in
//! place until the slot's hero is erased.

#[cfg(target_arch = "wasm32")]
use opensacred_data::archive::web as fs;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;

fn present(path: &Path) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        fs::exists(path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        path.exists()
    }
}
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use bevy::prelude::{App, Commands, IntoScheduleConfigs, Plugin, Res, Resource, Update};
use bevy::prelude::{not, resource_exists};
use opensacred_data::archive::Archive;
use serde::Deserialize;

use crate::game::Class;
use crate::saves::{self, Character};

/// The heroes' directory beside the saves', the files' extension, that of the format before, and
/// the slots of the choice's pedestals.
const DIRECTORY: &str = "heroes";
const EXTENSION: &str = "ron";
const OLDER_EXTENSION: &str = "hero";
pub const SLOTS: u8 = 8;
/// The entries of a hero of the format before (#4095): its summary and the hero.
const OLDER_SUMMARY: &str = "summary.ron";
const OLDER_HERO: &str = "hero.ron";

/// What a hero of the format before tells of its name and class in its summary, which its hero's
/// part did not hold; the rest of the summary is passed over.
#[derive(Deserialize)]
struct OlderSummary {
    name: String,
    class: Class,
}

/// The heroes' folder is known: made where there was none, with the installation's heroes in it
/// ([`check`]), so that the choice and a game's start read it whole.
#[derive(Resource)]
pub struct Checked;

/// The heroes' directory: `heroes/` beside the saves' directory.
pub fn directory(world: &bevy::prelude::World) -> Option<PathBuf> {
    directory_of(world.get_resource::<crate::settings::SettingsFile>())
}

/// [`directory`] of the settings' file `settings`.
pub fn directory_of(settings: Option<&crate::settings::SettingsFile>) -> Option<PathBuf> {
    saves::directory(settings).and_then(|saves| saves.parent().map(|dir| dir.join(DIRECTORY)))
}

/// Removes the file `path` of the browser's store, which knows no read-only files.
#[cfg(target_arch = "wasm32")]
fn remove_writable(path: &Path) -> std::io::Result<()> {
    fs::remove_file(path)
}

/// Clears any read-only attribute on `path` (`0x7F0CB0` makes attributes normal before delete)
/// and removes the file.
#[cfg(not(target_arch = "wasm32"))]
#[expect(
    clippy::permissions_set_readonly_false,
    reason = "clearing the read-only bit solely to immediately unlink the file (`0x7F0CB0`)"
)]
fn remove_writable(path: &Path) -> std::io::Result<()> {
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            fs::set_permissions(path, perms)?;
        }
    }
    fs::remove_file(path)
}

/// Erases the hero of the slot `slot` (`0x7F0CB0` with the slot + 1: its file's attributes made
/// normal and the file deleted, #2552), and its file of the format before, which the folder's
/// read would write again.
pub fn erase(dir: &Path, slot: u8) -> Result<()> {
    let path = file(dir, slot);
    remove_writable(&path).with_context(|| format!("erasing {}", path.display()))?;
    let older = older_file(dir, slot);
    if present(&older) {
        remove_writable(&older).with_context(|| format!("erasing {}", older.display()))?;
    }
    Ok(())
}

/// The file of the slot `slot` (`Save\Hero%.2d.pax`'s name, `0x95E4D4`).
pub fn file(dir: &Path, slot: u8) -> PathBuf {
    dir.join(format!("hero{slot:02}.{EXTENSION}"))
}

/// The file of the slot `slot` in the format before (#2551, #4095).
fn older_file(dir: &Path, slot: u8) -> PathBuf {
    dir.join(format!("hero{slot:02}.{OLDER_EXTENSION}"))
}

/// Writes the character of the game's hero in `world` to the slot `slot`, over what it held (the
/// original's action 6, `0x70E502`, after `UI_MSG_OVERWRITE_CHAR` on a taken slot). Keeps full
/// seconds played on `Character::tally` (docs/decisions/interface.md, "The installation's heroes'
/// seconds played") and succeeds while alive during mount and art animations
/// (docs/decisions/saves.md, "Hero export succeeds during mount and art animations").
pub fn export(world: &mut bevy::prelude::World, slot: u8) -> Result<PathBuf> {
    ensure!(slot < SLOTS, "a hero's slot is 0 to {}", SLOTS - 1);
    let dir = directory(world).context("no directory for the heroes")?;
    let (_, mut character, hero) =
        saves::gather(world, "export", &mut crate::names::Refs::default())?;
    // Carry the hero's living own horse and bridle into the exported hero file (`0x604C85`–
    // `0x604D06`; docs/re/horses.md, "Saves, loads and teleports").
    character.horse = crate::npcs::exported_horse(world);
    // Carry active timed effects (`+0x11A` in `0xC7`, `0x54B3D0`, `0x604690`;
    // docs/re/underworld.md, "What the hero's file carries"), clearing live world entity sources
    // because an exported character holds no entity map.
    let mut effects = hero.effects;
    effects.clear_sources();
    character.effects = effects;
    // Carry the world's explored fog-of-war bitmaps (`0xCD`, `0x605418`, `0x622B80`;
    // docs/re/underworld.md, "What the hero's file carries").
    character.explored = world
        .get_resource::<crate::explored::Land>()
        .map(|land| land.0.clone())
        .unwrap_or_default();
    // Hero export keeps a night-form Vampiress verbatim (`0x604690`); `saves::put_character`
    // reverts her to day form and resets `DAY_ARTS` cooldowns on import (`0x605B04`, `0x557040`).
    // Hero export omits any item held on the cursor, leaving the running game's cursor untouched
    // (`0x604690`; docs/re/underworld.md, "When the original writes one").
    character.pack.clear_held();
    let path = file(&dir, slot);
    write(&path, &character)?;
    Ok(path)
}

/// Writes `character` at `path` as a save's `character.ron` is: into a unique sibling file
/// synced to disk and renamed over `path` ([`crate::files::write_atomic`]), so that a write that
/// fails or crashes leaves what `path` held as it was.
fn write(path: &Path, character: &Character) -> Result<()> {
    let text = saves::text_of(character).context("writing the character")?;
    crate::files::write_atomic(path, text.as_bytes())
        .with_context(|| format!("writing {}", path.display()))
}

/// The hero at `path`, refused where it does not read, the error naming the file and RON's place
/// and message.
pub fn read(path: &Path) -> Result<Character> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    ron::from_str(&text).with_context(|| format!("reading {}", path.display()))
}

/// The hero of the format before at `path` (#2551, #4095): its hero's part read as a character
/// (`saves::Character::older`), its name and class its summary's.
fn read_older(path: &Path) -> Result<Character> {
    let archive = Archive::open(path).with_context(|| format!("reading {}", path.display()))?;
    let parts = || -> Result<Character> {
        let summary: OlderSummary = saves::part_of(&archive, OLDER_SUMMARY)?;
        let bytes = archive
            .read(OLDER_HERO)
            .with_context(|| format!("no {OLDER_HERO}"))?
            .with_context(|| format!("reading {OLDER_HERO}"))?;
        let text = String::from_utf8(bytes).with_context(|| format!("reading {OLDER_HERO}"))?;
        Character::older(&text, (&summary.name, summary.class))
            .with_context(|| format!("reading {OLDER_HERO}"))
    };
    parts().with_context(|| path.display().to_string())
}

/// Makes the heroes' folder `dir` where there is none, with `heroes` in it, each in its slot
/// (#4193); a folder that is there is left as it is, its heroes erased staying erased. The count
/// of the heroes written.
pub fn seed(dir: &Path, heroes: &[(u8, Character)]) -> Result<usize> {
    if present(dir) {
        return Ok(0);
    }
    fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    restore(dir, heroes)
}

/// Writes each of `heroes` into its slot of the folder `dir` where the slot holds no hero, of
/// this format or the one before (the console's `exports restore`, #4193). The count of the heroes
/// written.
pub fn restore(dir: &Path, heroes: &[(u8, Character)]) -> Result<usize> {
    let mut written = 0;
    for (slot, character) in heroes {
        ensure!(*slot < SLOTS, "a hero's slot is 0 to {}", SLOTS - 1);
        if present(&file(dir, *slot)) || present(&older_file(dir, *slot)) {
            continue;
        }
        write(&file(dir, *slot), character)?;
        written += 1;
    }
    Ok(written)
}

/// The installation's heroes made characters by the game's tables in `world`, none before the
/// items' tables are read (`shipped_heroes`).
pub fn shipped(world: &bevy::prelude::World) -> Vec<(u8, Character)> {
    match (
        world.get_resource::<crate::game::Data>(),
        world.get_resource::<crate::drops::Tables>(),
    ) {
        (Some(data), Some(tables)) => crate::shipped_heroes::characters(&data.0, tables),
        _ => Vec::new(),
    }
}

/// Makes the heroes' folder where there is none, the installation's heroes in it ([`seed`]),
/// once the items' tables are read, and marks the folder [`Checked`].
fn check(
    mut commands: Commands,
    (data, tables): (Res<crate::game::Data>, Res<crate::drops::Tables>),
    settings: Option<Res<crate::settings::SettingsFile>>,
) {
    commands.insert_resource(Checked);
    let Some(dir) = directory_of(settings.as_deref()) else {
        return;
    };
    if present(&dir) {
        return;
    }
    let heroes = crate::shipped_heroes::characters(&data.0, &tables);
    match seed(&dir, &heroes) {
        Ok(written) => bevy::log::info!(
            "exports: {} made, with the installation's {written} heroes",
            dir.display()
        ),
        Err(e) => bevy::log::warn!("exports: {e:#}"),
    }
}

/// The heroes' folder made with the installation's heroes.
pub struct ExportsPlugin;

impl Plugin for ExportsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            check
                .run_if(not(resource_exists::<Checked>))
                .run_if(resource_exists::<crate::game::Data>)
                .run_if(resource_exists::<crate::drops::Tables>),
        );
    }
}

/// The heroes of `dir`, each slot's character; a slot's hero of the format before written again
/// in the folder's where the slot holds none; a slot whose file does not read is left out, its
/// error in the log (#4095).
pub fn list(dir: &Path) -> Vec<(u8, Character)> {
    (0..SLOTS)
        .filter_map(|slot| {
            let path = file(dir, slot);
            let older = older_file(dir, slot);
            if !present(&path) && present(&older) {
                match read_older(&older).and_then(|character| write(&path, &character)) {
                    Ok(()) => bevy::log::info!(
                        "exports: {} written again as {}",
                        older.display(),
                        path.display()
                    ),
                    Err(e) => bevy::log::warn!("exports: the slot {slot}: {e:#}"),
                }
            }
            if !present(&path) {
                return None;
            }
            match read(&path) {
                Ok(character) => Some((slot, character)),
                Err(e) => {
                    bevy::log::warn!("exports: the slot {slot}: {e:#}");
                    None
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directory of the test's own, empty.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("opensacred-exports-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_hero_is_read_back_and_listed_by_its_slot_and_one_that_does_not_read_is_not() {
        let dir = scratch("listed");
        let character = saves::tests::character();
        write(&file(&dir, 3), &character).unwrap();
        let read_back = read(&file(&dir, 3)).unwrap();
        assert_eq!(
            saves::text_of(&read_back).unwrap(),
            saves::text_of(&character).unwrap()
        );
        let listed = list(&dir);
        assert_eq!(listed.len(), 1);
        assert_eq!((listed[0].0, listed[0].1.name.as_str()), (3, "Elda"));
        // One that does not read is refused by its file and leaves its slot free.
        fs::write(file(&dir, 6), "(name: ").unwrap();
        let error = format!("{:#}", read(&file(&dir, 6)).unwrap_err());
        assert!(error.contains("hero06.ron"), "{error}");
        assert_eq!(list(&dir).len(), 1);
        // The erase takes the slot's file away.
        erase(&dir, 3).unwrap();
        assert!(list(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn erase_clears_readonly_attributes_before_deleting() {
        let dir = scratch("erase-readonly");
        fs::create_dir_all(&dir).unwrap();
        let ron_path = file(&dir, 3);
        let older_path = older_file(&dir, 3);
        fs::write(&ron_path, "ron").unwrap();
        fs::write(&older_path, "older").unwrap();
        for path in [&ron_path, &older_path] {
            let mut perms = fs::metadata(path).unwrap().permissions();
            perms.set_readonly(true);
            fs::set_permissions(path, perms).unwrap();
        }
        erase(&dir, 3).unwrap();
        assert!(!ron_path.exists());
        assert!(!older_path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_installations_heroes_are_written_into_a_new_folder_and_not_into_one_that_is_there() {
        let dir = scratch("seed");
        let character = saves::tests::character();
        let heroes = [(6, character.clone()), (7, character)];
        assert_eq!(seed(&dir, &heroes).unwrap(), 2);
        let slots: Vec<u8> = list(&dir).iter().map(|(slot, _)| *slot).collect();
        assert_eq!(slots, [6, 7]);
        // Erased, the hero stays erased as the folder is there.
        erase(&dir, 7).unwrap();
        assert_eq!(seed(&dir, &heroes).unwrap(), 0);
        assert_eq!(list(&dir).len(), 1);
        // The console's restore writes it into its free slot again, and not over the other.
        fs::write(file(&dir, 6), "(name: ").unwrap();
        assert_eq!(restore(&dir, &heroes).unwrap(), 1);
        let slots: Vec<u8> = list(&dir).iter().map(|(slot, _)| *slot).collect();
        assert_eq!(slots, [7]);
        assert!(restore(&dir, &[(8, saves::tests::character())]).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hero_of_the_format_before_is_written_again_in_the_folders() {
        let dir = scratch("older");
        let character = saves::tests::character();
        // The format of #4095: a ZIP of a summary and a hero whose part held the character with
        // the game's state, its name and class the summary's alone.
        let summary = "(\n    version: 92,\n    name: \"Elda\",\n    class: Seraphim,\n    level: \
                       25,\n    equipment: [],\n    wins: (0, 1, 0, 0, 0),\n    hardcore: \
                       false,\n)";
        let hero = saves::tests::older_hero_text(&character);
        let older = older_file(&dir, 5);
        saves::write_parts(
            &older,
            &[
                (OLDER_SUMMARY, summary.as_bytes()),
                (OLDER_HERO, hero.as_bytes()),
            ],
        )
        .unwrap();
        let listed = list(&dir);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].0, 5);
        assert_eq!(
            saves::text_of(&listed[0].1).unwrap(),
            saves::text_of(&character).unwrap()
        );
        assert!(file(&dir, 5).is_file() && present(&older));
        // The erase takes both away, so that the next read does not bring it back.
        erase(&dir, 5).unwrap();
        assert!(!present(&older) && list(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_in_night_form_preserves_vampiress_night_base() {
        let dir = scratch("night-vampiress");
        let (settings_file, _) =
            crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));
        let day_attrs = [18, 22, 14, 16, 12, 10];
        let night_attrs = [34, 28, 20, 24, 16, 12];
        let mut world = bevy::prelude::World::new();
        world.insert_resource(settings_file);
        world.insert_resource(crate::game::Request(crate::game::NewGame {
            class: Some(Class::Vampiress),
            ..Default::default()
        }));
        world.insert_resource(crate::fight::Experience::default());
        world.insert_resource(crate::daynight::Clock::default());
        world.insert_resource(crate::arts::HeroArts::default());
        world.insert_resource(crate::pickup::Pack::default());
        world.insert_resource(crate::forms::Forms::for_test_bases(
            true,
            day_attrs,
            night_attrs,
        ));
        let night_base = opensacred_rules::fight::Base {
            attributes: night_attrs,
            night: true,
            ..opensacred_rules::fight::Base::default()
        };
        let hero_entity = world
            .spawn((
                crate::hero::Body::standing(),
                bevy::prelude::Transform::default(),
                crate::fight::Base(night_base),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();

        let path = export(&mut world, 0).unwrap();
        let exported = read(&path).unwrap();
        // `0x604690` writes a night-form Vampiress verbatim; `saves::put_character` reverts her
        // and resets `DAY_ARTS` cooldowns on import (`0x605B04`, `0x557040`).
        assert_eq!(exported.base.attributes, night_attrs);
        assert!(exported.base.night);
        assert_eq!(exported.class, Class::Vampiress);

        // Live night-form hero stays untouched in the running game.
        let live = world.get::<crate::fight::Base>(hero_entity).unwrap().0;
        assert_eq!(live.attributes, night_attrs);
        assert!(live.night);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_clears_held_item_without_touching_live_pack() {
        let dir = scratch("held-item");
        let (settings_file, _) =
            crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));
        let mut pack = crate::pickup::Pack::default();
        let held = crate::pickup::Held {
            key: 7,
            dropped: opensacred_rules::drops::Dropped {
                kind: opensacred_rules::drops::Kind::Weapon,
                item: 1853,
                level: 1,
                key: 7,
                quality: 0,
                amount: 1,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            },
            size: (1, 2),
        };
        pack.held = Some(held.clone());
        let mut world = bevy::prelude::World::new();
        world.insert_resource(settings_file);
        world.insert_resource(crate::game::Request(crate::game::NewGame {
            class: Some(Class::Vampiress),
            ..Default::default()
        }));
        world.insert_resource(crate::fight::Experience::default());
        world.insert_resource(crate::daynight::Clock::default());
        world.insert_resource(crate::arts::HeroArts::default());
        world.insert_resource(pack);
        world.spawn((
            crate::hero::Body::standing(),
            bevy::prelude::Transform::default(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));

        let path = export(&mut world, 0).unwrap();
        let exported = read(&path).unwrap();
        assert!(!exported.pack.has_held());

        // Live pack still holds the cursor item in the running game.
        assert_eq!(world.resource::<crate::pickup::Pack>().held, Some(held));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_carries_explored_land_and_timed_effects_without_entity_sources() {
        let dir = scratch("effects-explored");
        let (settings_file, _) =
            crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));
        let mut world = bevy::prelude::World::new();
        world.insert_resource(settings_file);
        world.insert_resource(crate::game::Request(crate::game::NewGame {
            class: Some(Class::Vampiress),
            ..Default::default()
        }));
        world.insert_resource(crate::fight::Experience::default());
        world.insert_resource(crate::daynight::Clock::default());
        world.insert_resource(crate::arts::HeroArts::default());
        world.insert_resource(crate::pickup::Pack::default());

        let mut land = crate::explored::Land::default();
        let mut bits = [0u8; opensacred_rules::explored::BYTES];
        bits[3] = 0x3C;
        assert!(land.0.insert_sector((53, 39), &bits));
        world.insert_resource(land);

        let caster = world.spawn_empty().id();
        let mut effects = crate::effects::Effects::default();
        effects.add_from(opensacred_rules::fight::Effect::new(11, 2.5), 45.0, caster);
        let hero_entity = world
            .spawn((
                crate::hero::Body::standing(),
                bevy::prelude::Transform::default(),
                crate::fight::Base(opensacred_rules::fight::Base::default()),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                effects,
            ))
            .id();

        let path = export(&mut world, 1).unwrap();
        let exported = read(&path).unwrap();
        assert_eq!(exported.explored.bits((53, 39)), Some(bits.as_slice()));
        assert_eq!(exported.effects.timed().len(), 1);
        assert_eq!(exported.effects.timed()[0].effect.id, 11);
        assert_eq!(exported.effects.timed()[0].source, None);

        // Live hero keeps its original entity source intact.
        let live_effects = world.get::<crate::effects::Effects>(hero_entity).unwrap();
        assert_eq!(live_effects.timed()[0].source, Some(caster));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_and_import_round_trip_owned_horse_and_bridle_and_keep_older_exports_readable() {
        // docs/re/horses.md, "Saves, loads and teleports" (`0x604C85`–`0x604D06`, `0x6058A0`):
        // hero export carries the hero's living own horse and bridle, and import restores it
        // unmounted and linked to the hero; older exports without `horse` still read cleanly.
        use bevy::asset::AssetApp;

        let dir = scratch("horse-export");
        let (settings_file, _) =
            crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));
        let bridle = opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Armour,
            item: 3197,
            level: 4,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut world = bevy::prelude::World::new();
        world.insert_resource(settings_file);
        world.insert_resource(crate::game::Request(crate::game::NewGame {
            class: Some(Class::Vampiress),
            ..Default::default()
        }));
        world.insert_resource(crate::fight::Experience::default());
        world.insert_resource(crate::daynight::Clock::default());
        world.insert_resource(crate::arts::HeroArts::default());
        world.insert_resource(crate::pickup::Pack::default());
        world.spawn((
            crate::hero::Body::standing(),
            bevy::prelude::Transform::default(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        let mut horse_mind = crate::ai::Mind::new(
            bevy::prelude::Vec3::ZERO,
            0,
            (false, false),
            None,
            [100.0, 200.0],
            (550, 4),
        );
        horse_mind.level = 7;
        world.spawn((
            crate::riding::OwnHorse,
            crate::riding::Horse { class: 3 },
            horse_mind,
            crate::fight::Health {
                current: 85,
                most: 120,
                level: 7,
            },
            crate::npcs::Called(0x1234_5678),
            crate::riding::Bridle(bridle.clone()),
        ));

        let path = export(&mut world, 2).unwrap();
        let exported = read(&path).unwrap();
        let saved_horse = exported.horse.clone().expect("exported horse");
        assert_eq!(saved_horse.creature, 550);
        assert_eq!(saved_horse.class, 3);
        assert_eq!(saved_horse.level, 7);
        assert_eq!(saved_horse.health, 85);
        assert_eq!(saved_horse.name, Some(0x1234_5678));
        assert_eq!(saved_horse.bridle, Some(bridle.clone()));

        // Restore via `spawn_exported_horse` (as `saves::import` calls it): horse spawns unmounted
        // and linked with class, level, health, name, and bridle preserved.
        let mut app = bevy::prelude::App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            crate::names::NamesPlugin,
        ))
        .init_asset::<bevy::gltf::Gltf>()
        .init_asset::<bevy::gltf::GltfNode>()
        .init_asset::<bevy::prelude::WorldAsset>()
        .init_asset::<bevy::prelude::Image>();
        let import_world = app.world_mut();
        import_world.insert_resource(crate::npcs::Npcs::with_horse_template(550));
        import_world.insert_resource(crate::terrain::Heights::default());
        import_world.insert_resource(crate::buildings::Buildings::default());
        import_world.insert_resource(crate::riding::Owned::default());
        let restored = crate::npcs::spawn_exported_horse(
            import_world,
            &saved_horse,
            (bevy::prelude::Vec3::new(50.0, 0.0, 50.0), 0.0, None),
        )
        .expect("restored horse entity");
        assert_eq!(
            import_world.resource::<crate::riding::Owned>().0,
            Some(restored)
        );
        let named = import_world
            .get::<crate::names::Named>(restored)
            .expect("exported horse must receive Named(Id::Born(..))");
        assert!(matches!(named.0, crate::names::Id::Born(_)));
        assert_eq!(
            import_world.resource::<crate::names::Names>().get(named.0),
            Some(restored)
        );
        assert!(
            import_world
                .get::<bevy::prelude::DespawnOnExit<crate::game::AppState>>(restored)
                .is_some()
        );
        assert!(
            import_world
                .get::<crate::riding::OwnHorse>(restored)
                .is_some()
        );
        assert!(
            import_world
                .get::<crate::riding::Ridden>(restored)
                .is_none()
        );
        assert_eq!(
            import_world
                .get::<crate::riding::Horse>(restored)
                .map(|h| h.class),
            Some(3)
        );
        assert_eq!(
            import_world
                .get::<crate::ai::Mind>(restored)
                .map(|m| (m.creature, m.level)),
            Some((550, 7))
        );
        assert_eq!(
            import_world
                .get::<crate::fight::Health>(restored)
                .map(|h| h.current),
            Some(85)
        );
        assert_eq!(
            import_world
                .get::<crate::npcs::Called>(restored)
                .map(|c| c.0),
            Some(0x1234_5678)
        );
        assert_eq!(
            import_world.get::<crate::riding::Bridle>(restored),
            Some(&crate::riding::Bridle(bridle))
        );

        // Older character export lacking the `horse` field still deserializes cleanly as `None`.
        let legacy_path = dir.join("legacy.ron");
        let mut plain = saves::tests::character();
        plain.horse = None;
        let plain_ron = saves::text_of(&plain).unwrap();
        let stripped: String = plain_ron
            .lines()
            .filter(|line| !line.trim_start().starts_with("horse:"))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&legacy_path, stripped).unwrap();
        let parsed = read(&legacy_path).unwrap();
        assert_eq!(parsed.horse, None);

        let _ = fs::remove_dir_all(&dir);
    }
}
