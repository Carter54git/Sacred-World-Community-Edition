//! `tables` subcommand: `Creature.pak`, `Weapon.pak`, `Items.pak` with the overlay
//! `Items03.pak`, `MOTIONS.PAK`, `Triggers.PAK`, the data tables of `bin/`, and the combat arts'
//! tables, the creatures' voices, idle noises and portraits, the bosses' drops, the drops' runes,
//! the weather's rolls, the figures of the choice of the hero, the interface's images and the
//! types' names of `Sacred.exe` → one RON file each under `<out>/tables/`
//! (docs/02 §6; the format is [`opensacred_data::tables`]). `treppe.bin`'s pairs at one cave
//! mouth store its trigger's cell ([`repaired`]; docs/decisions/movement.md, "Cave mouth's click
//! sent to its trigger"), and the 17 non-working category-28 runes are dropped from `items.ron`,
//! `weapons.ron` and `type_names.ron` ([`non_working_runes`]; docs/decisions/items.md,
//! "Non-working runes removed").

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use opensacred_data::tables::{
    ARMOUR_SWITCHES, ARTS, ArmourSwitch, Arts, BALANCE, BOSS_DROPS, Balance, BalanceItems,
    BalanceList, BalanceRow, BalanceValue, BalanceVariable, CREATURES, ColumnPortrait, Creature,
    CreaturePortrait, EffectChance, EffectNorm, FIGURES, Figure, HorsePrice, IDLE_NOISES,
    ITEM_SETS, ITEMS, Item, ItemSet, MERCENARIES, MERCENARIES_ADDON, MOTIONS, Mercenary, Motion,
    PORTRAITS, Portrait, Portraits, QualityPass, QualityWeight, RUNES, STAIRS, START_POINTS,
    STATIC_REMAP, Spell, Stair, StartPoint, TRIGGERS, TYPE_NAMES, Trigger, TypeName, UI_IMAGES,
    UiImage, VOICES, WEAPON_GROUPS, WEAPON_MODIFIERS, WEAPONS, WEATHER_ROLLS, WORLD_INDEX,
    WORLD_MAP, Weapon, WeaponArt, WeaponGroup, WeaponModifier,
};
use opensacred_formats::arts::{self, Head};
use opensacred_formats::bin_tables;
use opensacred_formats::items::{self, Items};
use opensacred_formats::mdl::{Kind, MdlPak};
use opensacred_formats::tables;
use opensacred_formats::text::sacred_hash;
use serde::Serialize;

use crate::releases;
use crate::verify::{read_game_file, read_reference_file};

/// How many indices a short description's text lies after the long one's (`0x5893B0`).
const SHORT_DESCRIPTION: u32 = 600;
/// Category of combat-art runes (`items.pak +0x2E`).
const RUNE_CATEGORY: u8 = 28;
/// Hero class bits in `Weapon.pak +0x84` and in the spells and weapon-arts tables (`0x43ED30`).
const HERO_CLASSES: u32 = 0x00C0_003F;
/// Excluded / no-class bit in `Weapon.pak +0x84` (`0x4340B0`, `0x5BF810`).
const EXCLUDED_ITEM: u32 = 0x40;
/// Offset of the category byte (`+0x2E`) and 32-bit destination slot (`+0x76`) inside an
/// `Items.pak` record (`0x429190`).
const ITEM_CATEGORY: usize = 0x2E;
const ITEM_OWN_SLOT: usize = 0x76;
/// Slots in the `Items.pak` table (`0x429190`).
const ITEM_SLOTS: usize = 32_768;

/// The category-28 runes in `items` (post-`item_patches`) that no hero class can learn
/// (docs/decisions/items.md, "Non-working runes removed"): those whose `+0x6A` art id is 0 or
/// absent from `arts` with a hero class bit, or whose `Weapon.pak` record is absent, sets
/// [`EXCLUDED_ITEM`], or has no [`HERO_CLASSES`] bit.
fn non_working_runes(items: &[Item], weapons: &[Weapon], arts: &Arts) -> HashSet<u32> {
    let learnable_arts: HashSet<u16> = arts
        .spells
        .iter()
        .filter(|s| s.classes & HERO_CLASSES != 0)
        .map(|s| s.id)
        .chain(
            arts.weapon_arts
                .iter()
                .filter(|a| a.classes & HERO_CLASSES != 0)
                .map(|a| a.id),
        )
        .collect();
    let weapon_flags: HashMap<u32, u32> = weapons
        .iter()
        .map(|w| {
            let lo = u32::from(w.words_84.first().copied().unwrap_or(0));
            let hi = u32::from(w.words_84.get(1).copied().unwrap_or(0));
            (w.id, lo | (hi << 16))
        })
        .collect();
    items
        .iter()
        .filter(|item| item.category() == RUNE_CATEGORY)
        .filter(|item| {
            let art = u16::try_from(item.words_58[4] >> 16).unwrap_or(0);
            let art_ok = art != 0 && learnable_arts.contains(&art);
            let weapon_ok = weapon_flags
                .get(&item.slot)
                .is_some_and(|&flags| flags & EXCLUDED_ITEM == 0 && flags & HERO_CLASSES != 0);
            !(art_ok && weapon_ok)
        })
        .map(|item| item.slot)
        .collect()
}

pub fn output_dir(out: &Path) -> PathBuf {
    out.join("tables")
}

/// The tables that no code of the game reads, which `build` leaves out of the game's assets
/// (#2650); they stay among the masters, the network games' for M9:
/// - `mercenaries_addon.ron`: byte for byte `mercenaries.ron`, and `Sacred.exe` names only
///   `bin\merc.bin`;
/// - `static_remap.ron`, `world_index.ron`: the original's loader of saves (`0x63B580`) alone
///   uses them, for the saves of its older versions;
/// - `world_map.ron`, `start_points.ron`: the network games' (`World2.bin` checksummed at
///   `0x803920`, `MultiStart.bin` read at `0x4609A0`);
/// - `triggers.ron`: every record of `Triggers.PAK` has the state 1, and the game keys the
///   buildings by their anchor cells with that state (`buildings`).
pub const UNREAD: [&str; 6] = [
    MERCENARIES_ADDON,
    STATIC_REMAP,
    WORLD_INDEX,
    WORLD_MAP,
    START_POINTS,
    TRIGGERS,
];

/// Whether the master at `path`, relative to the masters' directory, is one of [`UNREAD`].
pub fn is_unread(path: &str) -> bool {
    path.strip_prefix("tables/")
        .is_some_and(|name| UNREAD.contains(&name))
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub creatures: usize,
    pub weapons: usize,
    pub items: usize,
    pub motions: usize,
    pub triggers: usize,
    /// The files of `bin/`.
    pub bin_tables: usize,
    pub spells: usize,
    pub weapon_arts: usize,
    /// The creature types that speak.
    pub voices: usize,
    /// The creature types that make an idle noise, hostile and not.
    pub idle_noises: (usize, usize),
    /// The creature types with a portrait of their own.
    pub portraits: usize,
    /// The figures of the choice of the hero.
    pub figures: usize,
    /// The runes that the drops draw from.
    pub runes: usize,
    /// The interface's images.
    pub ui_images: usize,
    pub type_names: usize,
}

fn read(game_dir: &Path, path: &str) -> Result<Vec<u8>> {
    read_game_file(&game_dir.join(path))
}

fn write<T: Serialize>(dir: &Path, file: &str, value: &T) -> Result<()> {
    // One record per line block, its arrays on one line each.
    let config = crate::utf8::pretty().compact_arrays(true);
    let text =
        ron::ser::to_string_pretty(value, config).with_context(|| format!("writing {file}"))?;
    let path = dir.join(file);
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn item(slot: usize, r: items::Record) -> Result<Item> {
    Ok(Item {
        slot: u32::try_from(slot)?,
        kind: r.kind,
        class: r.class,
        subclass: r.subclass,
        name: r.name,
        texture: r.texture,
        sprite: r.sprite,
        byte_03: r.byte_03,
        words_08: r.words_08,
        words_14: r.words_14,
        bytes_34: r.bytes_34,
        byte_57: r.byte_57,
        words_58: r.words_58,
    })
}

/// The used slots of `Items.pak`, with the client's changes made to them as it loads its table
/// (`0x429190`, `0x4293B0`, `0x429950`; `item_patches`), and those of the overlay `Items03.pak`.
fn items(game_dir: &Path) -> Result<Vec<Item>> {
    let base_data = read(game_dir, "PAK/Items.pak")?;
    let base = Items::parse(&base_data).context("PAK/Items.pak")?;
    let overlay_data = read(game_dir, "PAK/Items03.pak")?;
    let overlay = Items::parse(&overlay_data).context("PAK/Items03.pak")?;
    merge_items(&base, &overlay)
}

/// Merges `base` (`PAK/Items.pak`) and `overlay` (`PAK/Items03.pak`) as `0x429190`, `0x4293B0`,
/// and `0x429950` do: skips records whose category (`+0x2E`) is 0, runs pre-overlay patches on
/// base entries, lays each overlay entry onto the 32-bit slot named at `+0x76` (overwriting any
/// occupied base entry with a warning, offsetting `+0x08`/`+0x66` and clearing `+0x70`), and runs
/// post-overlay patches on all resulting entries.
fn merge_items(base: &Items<'_>, overlay: &Items<'_>) -> Result<Vec<Item>> {
    let mut records: BTreeMap<usize, [u8; 128]> = BTreeMap::new();
    for slot in 0..base.len() {
        if base.get(slot).context("PAK/Items.pak")?.is_none() {
            continue;
        }
        let mut bytes: [u8; 128] = base
            .bytes(slot)
            .context("PAK/Items.pak")?
            .try_into()
            .context("PAK/Items.pak record size")?;
        if bytes[ITEM_CATEGORY] == 0 {
            continue;
        }
        crate::item_patches::apply_pre_overlay(u32::try_from(slot)?, &mut bytes);
        records.insert(slot, bytes);
    }
    for index in 0..overlay.len() {
        if overlay.get(index).context("PAK/Items03.pak")?.is_none() {
            continue;
        }
        let mut bytes: [u8; 128] = overlay
            .bytes(index)
            .context("PAK/Items03.pak")?
            .try_into()
            .context("PAK/Items03.pak record size")?;
        if bytes[ITEM_CATEGORY] == 0 {
            continue;
        }
        let dest_u32 = u32::from_le_bytes(
            bytes[ITEM_OWN_SLOT..ITEM_OWN_SLOT + 4]
                .try_into()
                .context("PAK/Items03.pak destination slot")?,
        );
        let dest = usize::try_from(dest_u32)?;
        anyhow::ensure!(
            dest < ITEM_SLOTS,
            "PAK/Items03.pak: record {index} names slot {dest}, past the table"
        );
        if records.contains_key(&dest) {
            eprintln!("PAK/Items03.pak: record {index} overwrites base slot {dest}");
        }
        crate::item_patches::overlay(&mut bytes, opensacred_data::texture::TEXTURE03_BASE);
        records.insert(dest, bytes);
    }
    let mut out = Vec::with_capacity(records.len());
    for (slot, mut bytes) in records {
        crate::item_patches::apply_post_overlay(u32::try_from(slot)?, &mut bytes);
        let r = items::parse_record(&bytes, slot).context("PAK/Items.pak")?;
        out.push(item(slot, r)?);
    }
    Ok(out)
}

/// The names of the motions in the global order: `models.pak`, then `models03.pak`.
fn motion_names(game_dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for path in ["PAK/models.pak", "PAK/models03.pak"] {
        let data = read(game_dir, path)?;
        let pak = MdlPak::parse(&data).context(path)?;
        for index in 0..pak.len() {
            if pak.kind(index) == Kind::Motion {
                let record = pak.record(index).context(path)?;
                names.push(record.name().iter().map(|&b| char::from(b)).collect());
            }
        }
    }
    Ok(names)
}

pub fn convert(game_dir: &Path, out: &Path) -> Result<Summary> {
    let dir = output_dir(out);
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;

    let creatures: Vec<Creature> = tables::creatures(&read(game_dir, "PAK/Creature.pak")?)
        .context("PAK/Creature.pak")?
        .into_iter()
        .map(|c| Creature {
            id: c.id,
            class: c.class,
            flags: c.flags,
            experience: c.experience,
            base: c.base,
            skills: c.skills,
            skills_extra: c.skills_extra,
            speed: c.speed,
            bonus: c.bonus,
            bonus_value: c.bonus_value,
            bonus_class: c.bonus_class,
            damping: c.damping,
        })
        .collect();
    write(&dir, CREATURES, &creatures)?;

    let mut weapons: Vec<Weapon> = tables::weapons(&read(game_dir, "PAK/Weapon.pak")?)
        .context("PAK/Weapon.pak")?
        .into_iter()
        .map(|w| Weapon {
            id: w.id,
            parent: w.parent,
            name: w.name,
            floats_00: w.floats_00,
            bytes_14: w.bytes_14,
            float_18: w.float_18,
            bytes_1c: w.bytes_1c,
            words_84: w.words_84.to_vec(),
        })
        .collect();

    let mut items = items(game_dir)?;
    let arts = arts(game_dir)?;
    let dead_runes = non_working_runes(&items, &weapons, &arts);
    weapons.retain(|w| !dead_runes.contains(&w.id));
    items.retain(|i| !dead_runes.contains(&i.slot));

    write(&dir, WEAPONS, &weapons)?;
    write(&dir, ITEMS, &items)?;

    let names = motion_names(game_dir)?;
    let params = tables::motions(&read(game_dir, "PAK/MOTIONS.PAK")?).context("PAK/MOTIONS.PAK")?;
    anyhow::ensure!(
        names.len() == params.len(),
        "PAK/MOTIONS.PAK holds {} motions, the model paks {}",
        params.len(),
        names.len()
    );
    let motions: Vec<Motion> = names
        .into_iter()
        .zip(params)
        .enumerate()
        .map(|(id, (name, m))| {
            Ok(Motion {
                id: u32::try_from(id)?,
                // The bows' clips whose arrows leave before their fractions (#3983).
                release: releases::release(&name),
                name,
                value_06: m.value_06,
                floats_46: m.floats_46,
                floats_62: m.floats_62,
                value_be: m.value_be,
            })
        })
        .collect::<Result<_>>()?;
    write(&dir, MOTIONS, &motions)?;

    let triggers = tables::triggers(&read(game_dir, "World/Triggers.PAK")?)
        .context("World/Triggers.PAK")?
        .into_iter()
        .enumerate()
        .filter_map(|(slot, t)| {
            t.map(|t| {
                Ok(Trigger {
                    slot: u32::try_from(slot)?,
                    id: t.id,
                    target: t.target,
                })
            })
        })
        .collect::<Result<Vec<_>>>()?;
    write(&dir, TRIGGERS, &triggers)?;
    let bin_tables = convert_bin_tables(game_dir, &dir)?;
    write(&dir, ARTS, &arts)?;
    let exe = read_reference_file(game_dir, "Sacred.exe")?;
    let voices = crate::voices::voices();
    write(&dir, VOICES, &voices)?;
    let portraits = portraits(&exe)?;
    write(&dir, PORTRAITS, &portraits)?;
    write(&dir, WEATHER_ROLLS, &weather_rolls(&exe)?)?;
    let figures = figures(&exe)?;
    write(&dir, FIGURES, &figures)?;
    let mut runes = runes(&exe)?;
    runes.retain(|r| !dead_runes.contains(r));
    write(&dir, RUNES, &runes)?;
    let ui_images = ui_images(&exe)?;
    write(&dir, UI_IMAGES, &ui_images)?;
    let mut type_names: Vec<TypeName> = opensacred_formats::type_names::type_names(&exe)?
        .into_iter()
        .map(|(kind, name)| TypeName { kind, name })
        .collect();
    type_names.retain(|n| !dead_runes.contains(&n.kind));
    write(&dir, TYPE_NAMES, &type_names)?;
    let idle_noises = crate::idle_noises::idle_noises();
    write(&dir, IDLE_NOISES, &idle_noises)?;
    write(&dir, BOSS_DROPS, &crate::boss_drops::boss_drops())?;

    Ok(Summary {
        creatures: creatures.len(),
        weapons: weapons.len(),
        items: items.len(),
        motions: motions.len(),
        triggers: triggers.len(),
        bin_tables,
        spells: arts.spells.len(),
        weapon_arts: arts.weapon_arts.len(),
        voices: voices.voices.len(),
        idle_noises: (idle_noises.hostile.len(), idle_noises.peaceful.len()),
        portraits: portraits.creatures.len(),
        figures: figures.len(),
        runes: runes.len(),
        ui_images: ui_images.len(),
        type_names: type_names.len(),
    })
}

/// Where `Sacred.exe` holds the weather's rolls (#1072, docs/re/weather.md).
const WEATHER_ROLLS_ADDRESS: u32 = 0x95_FA84;

/// The 256 bytes of `Sacred.exe` from which the weather's choice rolls its times and its
/// intensities (`0x625290`, #1072).
fn weather_rolls(exe: &[u8]) -> Result<Vec<u8>> {
    let image = opensacred_formats::pe::Image::parse(exe)?;
    let mut rolls = image.at(
        image.table_address(WEATHER_ROLLS_ADDRESS),
        256,
        "the weather's rolls",
    )?;
    Ok(rolls.bytes(256, "the weather's rolls")?.to_vec())
}

/// Where `Sacred.exe` holds the runes that the drops draw from, and how many (#1183,
/// docs/re/items.md, "A pass: what it makes").
const RUNES_ADDRESS: u32 = 0x95_65A0;
const RUNES_COUNT: usize = 123;

/// The runes that the drops of `Sacred.exe` draw from (`0x559BF0`), their types in the table's
/// order.
fn runes(exe: &[u8]) -> Result<Vec<u32>> {
    const WHAT: &str = "the drops' runes";
    let image = opensacred_formats::pe::Image::parse(exe)?;
    let mut table = image.at(image.table_address(RUNES_ADDRESS), RUNES_COUNT * 4, WHAT)?;
    (0..RUNES_COUNT).map(|_| Ok(table.u32()?)).collect()
}

/// Where `Sacred.exe` holds the figures of the choice of the hero, and how many and how long
/// they are (#1130, docs/re/equipment.md, "The choice of the hero's figures").
const FIGURES_ADDRESS: u32 = 0x9E_3248;
const FIGURES_COUNT: usize = 8;
const FIGURE_SIZE: usize = 0x50;

/// The figures of the choice of the hero of `Sacred.exe` (`cUI_NetGranny`, `0x6F3E90`).
fn figures(exe: &[u8]) -> Result<Vec<Figure>> {
    const WHAT: &str = "the figures of the choice of the hero";
    let image = opensacred_formats::pe::Image::parse(exe)?;
    let mut table = image.at(
        image.table_address(FIGURES_ADDRESS),
        FIGURES_COUNT * FIGURE_SIZE,
        WHAT,
    )?;
    (0..FIGURES_COUNT)
        .map(|_| {
            let class = table.u32()?;
            let mut items = [0; 8];
            for item in &mut items {
                *item = table.u32()?;
            }
            let position = table.f32s()?;
            let turn = table.f32()?;
            let floats_34 = table.f32s()?;
            let window = table.f32s()?;
            Ok(Figure {
                class,
                items,
                position,
                turn,
                floats_34,
                window,
            })
        })
        .collect()
}

/// The interface's images of `Sacred.exe`'s table (#1087), in the order of their indices: each
/// one's texture by its name lower-cased without its `.tga`, and its part as its left, top, width
/// and height.
fn ui_images(exe: &[u8]) -> Result<Vec<UiImage>> {
    Ok(opensacred_formats::portraits::all_interface_images(exe)?
        .into_iter()
        .map(|image| ui_image(&image))
        .collect())
}

/// An image of the interface as the game takes it: its texture's name lower-cased without its
/// `.tga`, and its part's left, top, width and height (its rectangle's last pixels included).
/// An entry whose right stands left of its left, or whose bottom above its top, draws its texels
/// from the far side's two past it to the near side's turned about (`0x761580`'s corners and
/// coordinates; #1236).
fn ui_image(image: &opensacred_formats::portraits::InterfaceImage) -> UiImage {
    let name = image.file.to_ascii_lowercase();
    let texture = name.strip_suffix(".tga").unwrap_or(&name).to_owned();
    let [x0, y0, x1, y1] = image.rect.map(pixel);
    let empty = image.rect == [0.0; 4];
    // The first texel, the size and whether it is turned, along one axis.
    let axis = |from: u16, to: u16| {
        if empty {
            (from, 0, false)
        } else if to < from {
            (
                to.saturating_add(2),
                from.saturating_sub(to).saturating_sub(1),
                true,
            )
        } else {
            (from, to.saturating_sub(from).saturating_add(1), false)
        }
    };
    let (left, width, across) = axis(x0, x1);
    let (top, height, along) = axis(y0, y1);
    UiImage {
        id: image.index,
        texture,
        rect: [left, top, width, height],
        turned: [across, along],
        anchors: anchors(image, [x0, y0], [width, height]),
    }
}

/// The kind of the images that take both anchors at their centre: the buttons and the icons.
const CENTRED: u32 = 9;

/// The anchors of `image` relative to its part's top left `origin`, its part of the size `size`:
/// each not 0 less the left or the top, both at the centre for the kind [`CENTRED`] (`0x761580`;
/// docs/re/interface.md, "The images' table at run time").
fn anchors(
    image: &opensacred_formats::portraits::InterfaceImage,
    origin: [u16; 2],
    size: [u16; 2],
) -> [i16; 4] {
    let narrow =
        |v: i64| i16::try_from(v.clamp(i64::from(i16::MIN), i64::from(i16::MAX))).unwrap_or(0);
    if image.kind == CENTRED {
        let [w, h] = size.map(|v| narrow(i64::from(v / 2)));
        return [w, h, w, h];
    }
    std::array::from_fn(|k| {
        let value = image.anchors[k];
        if value == 0 {
            0
        } else {
            narrow(i64::from(value) - i64::from(origin[k % 2]))
        }
    })
}

/// The creatures' portraits (#1032): each type's image of the interface by the function
/// `0x4345C0`, which the converter carries (`portraits`, #1489), its texture's name lower-cased
/// without its `.tga` and its rectangle as its left, top, width and height from the images' table
/// of `Sacred.exe`, and the default's.
fn portraits(exe: &[u8]) -> Result<Portraits> {
    use opensacred_formats::portraits::interface_images;
    let (default, images) = (crate::portraits::DEFAULT, crate::portraits::images());
    let mut indices: Vec<u32> = images.iter().map(|&(_, image)| image).collect();
    indices.push(default);
    indices.sort_unstable();
    indices.dedup();
    let found: std::collections::HashMap<u32, _> = interface_images(exe, indices)?
        .into_iter()
        .map(|image| (image.index, image))
        .collect();
    let portrait = |index: u32| -> Result<Portrait> {
        let image = found
            .get(&index)
            .with_context(|| format!("no interface's image {index}"))?;
        let name = image.file.to_ascii_lowercase();
        let texture = name.strip_suffix(".tga").unwrap_or(&name).to_owned();
        let [x0, y0, x1, y1] = image.rect.map(pixel);
        Ok(Portrait {
            texture,
            rect: [
                x0,
                y0,
                x1.saturating_sub(x0).saturating_add(1),
                y1.saturating_sub(y0).saturating_add(1),
            ],
        })
    };
    Ok(Portraits {
        default: portrait(default)?,
        creatures: images
            .into_iter()
            .map(|(creature, image)| {
                Ok(CreaturePortrait {
                    creature: u16::try_from(creature)?,
                    portrait: portrait(image)?,
                })
            })
            .collect::<Result<_>>()?,
        // The column's pictures, by the interface's images' indices (#1465).
        column: crate::portraits::column_images()
            .into_iter()
            .map(|(creature, image)| {
                Ok(ColumnPortrait {
                    creature: u16::try_from(creature)?,
                    image,
                })
            })
            .collect::<Result<_>>()?,
    })
}

/// A pixel's coordinate of an image's rectangle, held whole within a texture's size.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a rectangle's pixel, whole and within a texture of at most 4,096 pixels"
)]
fn pixel(value: f32) -> u16 {
    value.round().clamp(0.0, 4_096.0) as u16
}

/// The `global.res` id of the text index `index`: the hash of the index in decimal (docs/02 §8).
fn text(index: u32) -> u32 {
    sacred_hash(index.to_string().as_bytes())
}

/// The ids of an art's name, long description and short description (`0x5893B0`): a description
/// index of 0 keeps 0 for the short one rather than adding [`SHORT_DESCRIPTION`].
fn texts(head: &Head) -> Result<[u32; 3]> {
    let short = if head.description == 0 {
        0
    } else {
        head.description
            .checked_add(SHORT_DESCRIPTION)
            .with_context(|| format!("Sacred.exe: art {}'s description index", head.id))?
    };
    Ok([text(head.name), text(head.description), text(short)])
}

/// The combat arts' two tables of `Sacred.exe`, which must be the manifest's: they are read at
/// the addresses of that build (docs/02 §6.5).
fn arts(game_dir: &Path) -> Result<Arts> {
    let exe = read_reference_file(game_dir, "Sacred.exe")?;
    let spells = arts::spells(&exe)
        .context("Sacred.exe")?
        .into_iter()
        .map(|s| {
            let [name, description, short_description] = texts(&s.head)?;
            Ok(Spell {
                id: s.head.id,
                name,
                description,
                short_description,
                icon: s.head.icon,
                sprites: s.head.sprites,
                launch: s.launch,
                regeneration: s.regeneration,
                effects: s.effects,
                values: s.values,
                caps: s.caps,
                element: s.element,
                classes: s.classes,
                flags: s.flags,
            })
        })
        .collect::<Result<_>>()?;
    let weapon_arts = arts::weapon_arts(&exe)
        .context("Sacred.exe")?
        .into_iter()
        .map(|a| {
            let [name, description, short_description] = texts(&a.head)?;
            Ok(WeaponArt {
                id: a.head.id,
                name,
                description,
                short_description,
                icon: a.head.icon,
                sprites: a.head.sprites,
                value_3c: a.value_3c,
                regeneration: a.regeneration,
                distance: a.distance,
                launch: a.launch,
                factor: a.factor,
                value_58: a.value_58,
                value_60: a.value_60,
                value_68: a.value_68,
                classes: a.classes,
                flags: a.flags,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Arts {
        spells,
        weapon_arts,
    })
}

/// The keys of the ground of `bin/treppe.bin` at the cave mouth of the base trigger
/// `tpreinHQ_HE_3_3_1`, whose stored cell the converter repairs (docs/02 §6.3;
/// docs/decisions/movement.md, "Cave mouth's click sent to its trigger").
const CAVE_MOUTH_KEYS: [[u16; 2]; 3] = [[3436, 2731], [3436, 2732], [3436, 2733]];

/// The stored cell that the original's file gives [`CAVE_MOUTH_KEYS`]: a mass, none of whose
/// eight neighbours may be walked on, so that a way to it ends nowhere (docs/re/movement.md,
/// "The cursor's point").
const CAVE_MOUTH_STORED: [u16; 2] = [3436, 2731];

/// The cell of the trigger `tpreinHQ_HE_3_3_1`'s box, the passage's last walkable cell, which the
/// converter stores for [`CAVE_MOUTH_KEYS`] in place of [`CAVE_MOUTH_STORED`].
const CAVE_MOUTH_TRIGGER: [u16; 2] = [3436, 2733];

/// A pair of `bin/treppe.bin` as `stairs.ron` holds it: one of [`CAVE_MOUTH_KEYS`] of the ground
/// that stores [`CAVE_MOUTH_STORED`] stores [`CAVE_MOUTH_TRIGGER`] instead; any other as the file
/// has it.
fn repaired(stair: Stair) -> Stair {
    if stair.floor == 0 && stair.to == CAVE_MOUTH_STORED && CAVE_MOUTH_KEYS.contains(&stair.cell) {
        Stair {
            to: CAVE_MOUTH_TRIGGER,
            ..stair
        }
    } else {
        stair
    }
}

/// The data tables of `bin/`; returns how many files it converted.
fn convert_bin_tables(game_dir: &Path, dir: &Path) -> Result<usize> {
    let file = |path: &str| -> Result<Vec<u8>> { read(game_dir, path) };
    let b = bin_tables::balance(&file("bin/Balance.bin")?).context("bin/Balance.bin")?;
    let variables = bin_tables::BALANCE_KEYS
        .iter()
        .map(|key| -> Result<BalanceVariable> {
            let words = b
                .words(key)
                .with_context(|| format!("bin/Balance.bin: no words for {}", key.name))?;
            let value = match (key.kind, words) {
                (bin_tables::Kind::F32, &[word]) => BalanceValue::F32(f32::from_bits(word)),
                (bin_tables::Kind::I32, &[word]) => {
                    BalanceValue::I32(i32::from_le_bytes(word.to_le_bytes()))
                }
                (bin_tables::Kind::F32, many) => {
                    BalanceValue::F32s(many.iter().copied().map(f32::from_bits).collect())
                }
                (bin_tables::Kind::I32, many) => BalanceValue::I32s(
                    many.iter()
                        .map(|&w| i32::from_le_bytes(w.to_le_bytes()))
                        .collect(),
                ),
            };
            Ok(BalanceVariable {
                name: key.name.to_owned(),
                offset: key.offset,
                value,
            })
        })
        .collect::<Result<_>>()?;
    let horse_prices = b
        .horse_prices()
        .context("bin/Balance.bin: image too short for horse base prices")?
        .into_iter()
        .map(|(class, coefficients)| HorsePrice {
            class,
            coefficients,
        })
        .collect();
    let effect_norms = b
        .effect_norms()
        .context("bin/Balance.bin: image too short for item effect norms")?
        .into_iter()
        .map(|(slot, values)| EffectNorm { slot, values })
        .collect();
    let queen_boss_bonus = b.queen_boss_bonus();
    let tail = b.tail;
    write(
        dir,
        BALANCE,
        &Balance {
            variables,
            horse_prices,
            effect_norms,
            queen_boss_bonus,
            item_families: tail
                .lists
                .into_iter()
                .map(|(key, records)| BalanceList { key, records })
                .collect(),
            quality_weights: tail
                .weights
                .into_iter()
                .map(|(key, weight)| QualityWeight { key, weight })
                .collect(),
            quality_passes: tail
                .qualities
                .into_iter()
                .map(|(key, value)| QualityPass { key, value })
                .collect(),
            horse_data: tail
                .rows
                .into_iter()
                .map(|(key, words)| BalanceRow { key, words })
                .collect(),
            effect_chances: tail
                .chances
                .into_iter()
                .map(|(effect, [a, b, most])| EffectChance { effect, a, b, most })
                .collect(),
            item_lists: tail
                .item_lists
                .into_iter()
                .map(|(key, items)| BalanceItems { key, items })
                .collect(),
            regions: tail
                .regions
                .into_iter()
                .filter(|region| !region.name.is_empty())
                .map(|region| opensacred_data::tables::Region {
                    index: region.index,
                    areas: region.areas.into_iter().filter(|&area| area != 0).collect(),
                    name: region.name,
                    total: region.total,
                })
                .collect(),
            rest: tail.rest,
        },
    )?;
    let index = bin_tables::world_index(&file("bin/World.bin")?).context("bin/World.bin")?;
    write(dir, WORLD_INDEX, &index)?;
    let map = bin_tables::world_map(&file("bin/World2.bin")?).context("bin/World2.bin")?;
    write(dir, WORLD_MAP, &map)?;
    let sets = bin_tables::item_sets(&file("bin/sets.bin")?)
        .context("bin/sets.bin")?
        .into_iter()
        .enumerate()
        .filter_map(|(slot, s)| {
            s.map(|s| {
                Ok(ItemSet {
                    slot: u32::try_from(slot)?,
                    items: s.items.into_iter().filter(|&item| item != 0).collect(),
                    hash: s.hash,
                    bytes: s.bytes,
                })
            })
        })
        .collect::<Result<Vec<_>>>()?;
    write(dir, ITEM_SETS, &sets)?;
    let modifiers: Vec<WeaponModifier> = bin_tables::weapon_modifiers(&file("bin/wpmod.bin")?)
        .context("bin/wpmod.bin")?
        .into_iter()
        .enumerate()
        .map(|(id, m)| {
            Ok(WeaponModifier {
                id: u32::try_from(id)?,
                words: m.words.to_vec(),
                entries: m.entries,
            })
        })
        .collect::<Result<_>>()?;
    write(dir, WEAPON_MODIFIERS, &modifiers)?;
    let groups: Vec<WeaponGroup> = bin_tables::weapon_groups(&file("bin/wea.bin")?)
        .context("bin/wea.bin")?
        .into_iter()
        .enumerate()
        .map(|(id, items)| {
            Ok(WeaponGroup {
                id: u32::try_from(id)?,
                items,
            })
        })
        .collect::<Result<_>>()?;
    write(dir, WEAPON_GROUPS, &groups)?;
    let switches: Vec<ArmourSwitch> = bin_tables::armour_switches(&file("bin/Rust.bin")?)
        .context("bin/Rust.bin")?
        .into_iter()
        .enumerate()
        .map(|(group, variants)| {
            Ok(ArmourSwitch {
                group: u16::try_from(group)?,
                variants,
            })
        })
        .collect::<Result<_>>()?;
    write(dir, ARMOUR_SWITCHES, &switches)?;
    let stairs: Vec<Stair> = bin_tables::stairs(&file("bin/treppe.bin")?)
        .context("bin/treppe.bin")?
        .into_iter()
        .map(|(cell, to)| {
            repaired(Stair {
                cell: [cell.x, cell.y],
                floor: cell.floor,
                to: [to.x, to.y],
            })
        })
        .collect();
    write(dir, STAIRS, &stairs)?;
    let remap =
        bin_tables::static_remap(&file("bin/static10_18.bin")?).context("bin/static10_18.bin")?;
    write(dir, STATIC_REMAP, &remap)?;
    for (path, name) in [
        ("bin/merc.bin", MERCENARIES),
        ("bin/Addon/merc.bin", MERCENARIES_ADDON),
    ] {
        let rows = bin_tables::rows(&file(path)?).context(path)?;
        let mercenaries = rows
            .into_iter()
            .map(|[zero, x, y, kind]| {
                anyhow::ensure!(zero == 0, "{path}: a row does not start with 0");
                Ok(Mercenary { x, y, kind })
            })
            .collect::<Result<Vec<_>>>()?;
        write(dir, name, &mercenaries)?;
    }
    let points = bin_tables::rows(&file("bin/MultiStart.bin")?)
        .context("bin/MultiStart.bin")?
        .into_iter()
        .map(|[zero, x, y, last]| {
            anyhow::ensure!(
                zero == 0 && last == 0,
                "bin/MultiStart.bin: a row is not {{0, x, y, 0}}"
            );
            Ok(StartPoint { x, y })
        })
        .collect::<Result<Vec<_>>>()?;
    write(dir, START_POINTS, &points)?;
    Ok(12)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::scratch_dir;

    #[test]
    fn the_unread_tables_are_named_by_their_files() {
        assert!(is_unread("tables/triggers.ron"));
        assert!(is_unread("tables/mercenaries_addon.ron"));
        assert!(!is_unread("tables/mercenaries.ron"));
        assert!(!is_unread("tables/weapon_groups.ron"));
        assert!(!is_unread("heroes/triggers.ron"));
    }

    /// The cave mouth's three keys of the ground store the trigger's cell in place of the mass
    /// past it; a pair of another key, of another floor or of another stored cell stays as it is
    /// (#5060).
    #[test]
    fn the_cave_mouths_pairs_store_the_triggers_cell() {
        let stair = |cell, floor, to| Stair { cell, floor, to };
        for key in CAVE_MOUTH_KEYS {
            assert_eq!(
                repaired(stair(key, 0, CAVE_MOUTH_STORED)),
                stair(key, 0, CAVE_MOUTH_TRIGGER)
            );
        }
        for kept in [
            stair([3436, 2734], 0, CAVE_MOUTH_STORED),
            stair([3436, 2732], 1, CAVE_MOUTH_STORED),
            stair([3436, 2732], 0, [3436, 2732]),
            stair([3431, 2697], 0, [3431, 2697]),
        ] {
            assert_eq!(repaired(kept), kept);
        }
    }

    /// In the converted `stairs.ron` the cave mouth's three keys store the trigger's cell, and
    /// no pair stores the mass past it (#5060).
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn the_cave_mouth_is_repaired_in_the_stairs() {
        let out = scratch_dir("tables-stairs");
        convert_bin_tables(&opensacred_locate::original(), &out).unwrap();
        let stairs: Vec<Stair> =
            ron::from_str(&fs::read_to_string(out.join(STAIRS)).unwrap()).unwrap();
        let mouth: Vec<[u16; 2]> = stairs
            .iter()
            .filter(|s| s.floor == 0 && s.to == CAVE_MOUTH_TRIGGER)
            .map(|s| s.cell)
            .collect();
        assert_eq!(mouth, CAVE_MOUTH_KEYS);
        assert!(
            !stairs
                .iter()
                .any(|s| s.floor == 0 && s.to == CAVE_MOUTH_STORED)
        );
        fs::remove_dir_all(out).unwrap();
    }

    /// A `balance.ron` of an earlier converter, without the tail's tables, still reads; the
    /// tables come back as they were written.
    #[test]
    fn a_balance_reads_with_or_without_its_tail() {
        let old: Balance = ron::from_str("(variables: [], rest: [2])").unwrap();
        assert_eq!(old.rest, vec![2]);
        assert!(old.quality_weights.is_empty() && old.effect_chances.is_empty());
        // Legacy `tail_1`/`tail_4` field names deserialize via serde aliases.
        let legacy: Balance = ron::from_str(
            "(variables: [], tail_1: [(key: 0, records: [(1, 2, 3)])], tail_4: [(key: 1, words: (1, 2, 3, 4, 5, 6, 7))])",
        )
        .unwrap();
        assert_eq!(legacy.item_families.len(), 1);
        assert_eq!(legacy.horse_data.len(), 1);
        let balance = Balance {
            quality_weights: vec![QualityWeight { key: 0, weight: 7 }],
            effect_chances: vec![EffectChance {
                effect: 868,
                a: 500.0,
                b: 502.0,
                most: 25.0,
            }],
            ..Balance::default()
        };
        let text = ron::to_string(&balance).unwrap();
        assert_eq!(ron::from_str::<Balance>(&text).unwrap(), balance);
    }

    /// An image whose right stands left of its left, or whose bottom above its top, is its texels
    /// from the far side's two past it to the near side, turned about; the turns are left out of
    /// the file where there are none, and an older file without them still reads (#1236).
    #[test]
    fn an_image_of_reversed_corners_is_turned_about() {
        let image = |rect| {
            ui_image(&opensacred_formats::portraits::InterfaceImage {
                index: 0,
                file: "GUI_main_12.TGA".into(),
                rect,
                ..Default::default()
            })
        };
        let corner = image([188.0, 178.0, 148.0, 221.0]);
        assert_eq!(
            corner,
            UiImage {
                id: 0,
                texture: "gui_main_12".into(),
                rect: [150, 178, 39, 44],
                turned: [true, false],
                anchors: [0; 4],
            }
        );
        let edge = image([190.0, 209.0, 221.0, 178.0]);
        assert_eq!(
            (edge.rect, edge.turned),
            ([190, 180, 32, 30], [false, true])
        );
        let plain = image([148.0, 178.0, 188.0, 221.0]);
        assert_eq!(
            (plain.rect, plain.turned),
            ([148, 178, 41, 44], [false, false])
        );
        assert!(!ron::to_string(&plain).unwrap().contains("turned"));
        let old: UiImage =
            ron::from_str("(id: 0, texture: \"gui_main_12\", rect: (1, 2, 3, 4))").unwrap();
        assert_eq!(old.turned, [false, false]);
        let text = ron::to_string(&corner).unwrap();
        assert_eq!(ron::from_str::<UiImage>(&text).unwrap(), corner);
    }

    /// An image's anchors are made relative to its part's top left, each not 0, and a button's or
    /// an icon's stand at its centre; none are left out of the file (#1267).
    #[test]
    fn an_images_anchors_stand_from_its_top_left() {
        // The inventory's top edge's first piece, its anchor 102, 65 in `GUI_main_03`.
        let edge = ui_image(&opensacred_formats::portraits::InterfaceImage {
            index: 5,
            file: "GUI_main_03.TGA".into(),
            rect: [0.0, 56.0, 102.0, 75.0],
            kind: 0,
            anchors: [102, 65, 0, 0],
        });
        assert_eq!(edge.anchors, [102, 9, 0, 0]);
        let button = ui_image(&opensacred_formats::portraits::InterfaceImage {
            index: 73,
            file: "GUI_main_02.TGA".into(),
            rect: [222.0, 124.0, 255.0, 157.0],
            kind: 9,
            anchors: [0; 4],
        });
        assert_eq!(button.anchors, [17, 17, 17, 17]);
        let plain = ui_image(&opensacred_formats::portraits::InterfaceImage {
            rect: [0.0, 0.0, 9.0, 9.0],
            ..Default::default()
        });
        assert!(!ron::to_string(&plain).unwrap().contains("anchors"));
        assert!(ron::to_string(&edge).unwrap().contains("anchors"));
    }

    /// Non-working category-28 runes are identified and non-rune items are never flagged.
    #[test]
    fn non_working_runes_flags_only_broken_category_28_entries() {
        let make_item = |slot: u32, category: u8, art: u16| Item {
            slot,
            kind: 34,
            class: 1,
            subclass: 8,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0, 0, 0, 0, u32::from(art) << 16, 0, 0, 0, 0, 0],
        };
        let make_weapon = |id: u32, flags: u32| Weapon {
            id,
            parent: 0,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c: [0; 8],
            words_84: vec![
                u16::try_from(flags & 0xFFFF).unwrap(),
                u16::try_from(flags >> 16).unwrap(),
            ],
        };
        let arts = Arts {
            spells: vec![
                Spell {
                    id: 18,
                    name: 0,
                    description: 0,
                    short_description: 0,
                    icon: String::new(),
                    sprites: [0; 3],
                    launch: 1,
                    regeneration: [0; 2],
                    effects: [[0; 2]; 13],
                    values: [[0; 2]; 3],
                    caps: [0; 3],
                    element: 0,
                    classes: 0x1,
                    flags: 0,
                },
                Spell {
                    id: 69,
                    name: 0,
                    description: 0,
                    short_description: 0,
                    icon: String::new(),
                    sprites: [0; 3],
                    launch: 1,
                    regeneration: [0; 2],
                    effects: [[0; 2]; 13],
                    values: [[0; 2]; 3],
                    caps: [0; 3],
                    element: 0,
                    classes: 0,
                    flags: 0,
                },
            ],
            weapon_arts: vec![WeaponArt {
                id: 1085,
                name: 0,
                description: 0,
                short_description: 0,
                icon: String::new(),
                sprites: [0; 3],
                value_3c: 0,
                regeneration: [0.0; 2],
                distance: 130,
                launch: 1,
                factor: [1.0, 0.1],
                value_58: [0.0; 2],
                value_60: [0; 2],
                value_68: [0; 2],
                classes: 0x0040_0000,
                flags: 0,
            }],
        };
        let items = vec![
            make_item(5387, RUNE_CATEGORY, 18),   // valid spell rune
            make_item(5767, RUNE_CATEGORY, 1085), // valid weapon-art rune
            make_item(5776, RUNE_CATEGORY, 0),    // +0x6A == 0
            make_item(5635, RUNE_CATEGORY, 68),   // art missing from tables
            make_item(5620, RUNE_CATEGORY, 69),   // art has no hero class bit
            make_item(5383, RUNE_CATEGORY, 18),   // weapon has EXCLUDED bit 0x40
            make_item(5564, RUNE_CATEGORY, 18),   // weapon has no hero class bit
            make_item(5622, RUNE_CATEGORY, 18),   // missing Weapon.pak record
            make_item(1729, 5, 0),                // non-rune item
        ];
        let weapons = vec![
            make_weapon(5387, 0x800F_1D01),
            make_weapon(5767, 0x804F_1D00),
            make_weapon(5776, 0x800F_1D40),
            make_weapon(5635, 0x800F_1D40),
            make_weapon(5620, 0x800F_1D01),
            make_weapon(5383, 0x800F_1D41),
            make_weapon(5564, 0x800F_1D00),
            make_weapon(1729, 0x8000_0040),
        ];
        let dead = non_working_runes(&items, &weapons, &arts);
        assert_eq!(dead, HashSet::from([5776, 5635, 5620, 5383, 5564, 5622]));
    }

    /// Every table converts and reads back.
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn every_table_converts() {
        const DEAD_RUNES: [u32; 17] = [
            5380, 5382, 5383, 5384, 5386, 5390, 5419, 5420, 5564, 5610, 5620, 5622, 5629, 5630,
            5631, 5635, 5776,
        ];
        let out = scratch_dir("tables");
        let game = opensacred_locate::original();
        let summary = convert(&game, &out).unwrap();
        assert_eq!(
            summary,
            Summary {
                creatures: 474,
                weapons: 4_866,
                items: 17_392,
                motions: 3_423,
                triggers: 1_246,
                bin_tables: 12,
                spells: 70,
                weapon_arts: 94,
                voices: 322,
                idle_noises: (311, 241),
                portraits: 467,
                figures: 8,
                runes: 123,
                ui_images: 1_887,
                type_names: 5_607,
            }
        );
        let dir = output_dir(&out);
        let read = |file: &str| fs::read_to_string(dir.join(file)).unwrap();
        // The tables `build` leaves out are among them, the mercenaries' of the add-on the same
        // bytes as the others' (#2650).
        for name in UNREAD {
            assert!(dir.join(name).is_file(), "{name}");
        }
        assert_eq!(read(MERCENARIES_ADDON), read(MERCENARIES));
        // The human type 1's portrait, a part of `GUI_portraitX34.TGA`, and the default's (#1032).
        let portraits: Portraits = ron::from_str(&read(PORTRAITS)).unwrap();
        assert_eq!(
            portraits.of(1),
            &Portrait {
                texture: "gui_portraitx34".into(),
                rect: [96, 0, 96, 128],
            }
        );
        assert_eq!(portraits.of(9_999), &portraits.default);
        // The interface's images by their indices: the entry 0 of no size, the first piece of
        // `GUI_main_03.TGA`, and the type 1's portrait (#1087).
        // The types' names: the first door's and the goblin's (#1171), without the 17 dead runes.
        let names: Vec<TypeName> = ron::from_str(&read(TYPE_NAMES)).unwrap();
        assert_eq!(names.len(), 5_607);
        assert!(names.iter().all(|n| !DEAD_RUNES.contains(&n.kind)));
        assert!(
            names
                .iter()
                .any(|n| n.kind == 5_650 && n.name == "TYPE_OBJECT_DOOR_HOF01_A")
        );
        let ui_images: Vec<UiImage> = ron::from_str(&read(UI_IMAGES)).unwrap();
        assert_eq!(ui_images.len(), 1_887);
        for entry in &portraits.column {
            assert!(
                usize::try_from(entry.image).unwrap() < ui_images.len(),
                "column portrait {} for creature {} missing from ui_images",
                entry.image,
                entry.creature,
            );
        }
        assert_eq!(ui_images[0].rect, [0, 0, 0, 0]);
        assert_eq!(
            (
                ui_images[1].texture.as_str(),
                ui_images[1].rect,
                ui_images[1].turned
            ),
            ("gui_main_03", [0, 0, 64, 19], [false, false])
        );
        // The inventory's top edge's first piece stands 9 pixels over its line (#1267).
        assert_eq!(ui_images[5].anchors, [102, 9, 0, 0]);
        assert_eq!(
            (ui_images[964].texture.as_str(), ui_images[964].rect),
            ("gui_portraitx34", [96, 0, 96, 128])
        );
        // The 22 images the original draws turned about (#1236), the frame's top right corner
        // among them.
        assert_eq!(
            ui_images
                .iter()
                .filter(|image| image.turned != [false, false])
                .count(),
            22
        );
        assert_eq!(
            ui_images[319],
            UiImage {
                id: 319,
                texture: "gui_main_12".into(),
                rect: [150, 178, 39, 44],
                turned: [true, false],
                // A button's or an icon's, at its centre.
                anchors: [19, 22, 19, 22],
            }
        );
        // The figures in the screen's order, the Gladiator's first: a two-handed sword and his
        // belt, at his place and turn and in his window (docs/re/equipment.md; #1130).
        let figures: Vec<Figure> = ron::from_str(&read(FIGURES)).unwrap();
        let classes: Vec<u32> = figures.iter().map(|f| f.class).collect();
        assert_eq!(classes, [2, 1, 9, 8, 5, 3, 4, 6]);
        assert_eq!(
            figures[0],
            Figure {
                class: 2,
                items: [1726, 0, 4054, 0, 0, 0, 0, 0],
                position: [-100.0, -82.5, -59.0],
                turn: -30.0,
                floats_34: [-80.0, 90.0, 40.0],
                window: [35.0, 320.0, 120.0, 320.0],
            }
        );
        // The drops' runes, the first 5375 and the last 5782, each of the runes' category with
        // a rune of its own (`items.pak +0x6A`; #1183).
        let runes: Vec<u32> = ron::from_str(&read(RUNES)).unwrap();
        assert_eq!(
            (runes.len(), runes.first(), runes.last()),
            (123, Some(&5375), Some(&5782))
        );
        let items: Vec<Item> = ron::from_str(&read(ITEMS)).unwrap();
        for rune in &runes {
            let item = items.iter().find(|i| i.slot == *rune).unwrap();
            assert_eq!(item.words_14[6].to_le_bytes()[2], 28, "{rune}");
        }
        // Only the 123 working runes remain in category 28; none of the 17 dead runes survives.
        let kept_runes: HashSet<u32> = items
            .iter()
            .filter(|i| i.category() == RUNE_CATEGORY)
            .map(|i| i.slot)
            .collect();
        assert_eq!(kept_runes, runes.iter().copied().collect::<HashSet<_>>());
        assert!(items.iter().all(|i| !DEAD_RUNES.contains(&i.slot)));
        let overlay = items.iter().find(|i| i.slot == 3999).unwrap();
        assert_eq!(overlay.name, "Krombacher.grn");
        // Its texture is `texture03.pak`'s first, in the client's one numbering (#1152).
        assert_eq!(
            overlay.words_08[0],
            opensacred_data::texture::TEXTURE03_BASE + 1
        );
        // The sound profiles of a sword's and a bow's types (#710).
        let item = |slot| items.iter().find(|i| i.slot == slot).unwrap();
        assert_eq!((item(1729).sound(), item(1732).sound()), (500, 501));
        // The client's changes as it loads its table (#1136): the heroes' angles, the weapons'
        // sounds, the Gladiator's gloves' category and a flag cleared.
        assert_eq!((item(1).angle(), item(5).angle()), (90.0, 0.0));
        assert_eq!((item(3112).sound(), item(3105).sound()), (500, 0));
        assert_eq!((item(4073).category(), item(3240).category()), (24, 22));
        assert_eq!(item(536).flags() & 0x0400_0000, 0);
        let weapons: Vec<Weapon> = ron::from_str(&read(WEAPONS)).unwrap();
        assert!(weapons.iter().all(|w| !DEAD_RUNES.contains(&w.id)));
        let original: Vec<_> = tables::weapons(&game_file_bytes(&game, "PAK/Weapon.pak"))
            .unwrap()
            .into_iter()
            .filter(|w| !DEAD_RUNES.contains(&w.id))
            .collect();
        // Floats survive the text form exactly.
        assert_eq!(weapons.len(), original.len());
        assert!(
            weapons.iter().zip(&original).all(|(w, o)| w.id == o.id
                && w.floats_00 == o.floats_00
                && w.float_18 == o.float_18)
        );
        let motions: Vec<Motion> = ron::from_str(&read(MOTIONS)).unwrap();
        assert_eq!(motions.len(), 3_423);
        // The nine bows' and crossbows' clips whose arrows leave at the end of their holds, each
        // a motion of the paks, before its first fraction (docs/02 §4.1, #3983): the Wood Elf's
        // bow at 0.49 of its 0.536.
        let released: Vec<&Motion> = motions.iter().filter(|m| m.release.is_some()).collect();
        assert_eq!(released.len(), 9);
        assert!(
            released
                .iter()
                .all(|m| m.release.is_some_and(|r| r > 0.0 && r < m.floats_62[1]))
        );
        let release = |name: &str| {
            motions
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(name))
                .and_then(|m| m.release)
        };
        assert_eq!(release("ELFF_ATTACK_BOGEN_A.GRN"), Some(0.49));
        assert_eq!(release("ELFF_ATTACK_ARMBRUST_A.GRN"), None);
        let creatures: Vec<Creature> = ron::from_str(&read(CREATURES)).unwrap();
        let triggers: Vec<Trigger> = ron::from_str(&read(TRIGGERS)).unwrap();
        let balance: Balance = ron::from_str(&read(BALANCE)).unwrap();
        let item_sets: Vec<ItemSet> = ron::from_str(&read(ITEM_SETS)).unwrap();
        let weapon_modifiers: Vec<WeaponModifier> = ron::from_str(&read(WEAPON_MODIFIERS)).unwrap();
        let weapon_groups: Vec<WeaponGroup> = ron::from_str(&read(WEAPON_GROUPS)).unwrap();
        let armour_switches: Vec<ArmourSwitch> = ron::from_str(&read(ARMOUR_SWITCHES)).unwrap();
        let stairs: Vec<Stair> = ron::from_str(&read(STAIRS)).unwrap();
        let mercenaries: Vec<Mercenary> = ron::from_str(&read(MERCENARIES)).unwrap();
        let voices: opensacred_data::tables::Voices = ron::from_str(&read(VOICES)).unwrap();
        let idle_noises: opensacred_data::tables::IdleNoises =
            ron::from_str(&read(IDLE_NOISES)).unwrap();
        let boss_drops: Vec<opensacred_data::tables::BossDrop> =
            ron::from_str(&read(BOSS_DROPS)).unwrap();
        // The arts come back from their text as they were read.
        let arts: Arts = ron::from_str(&read(ARTS)).unwrap();
        assert_eq!(arts, super::arts(&game).unwrap());
        // Every converted table carries a unique scalar or composite key per record (#7061).
        assert_unique_keys("creatures.ron", creatures.iter().map(|c| c.id));
        assert_unique_keys("weapons.ron", weapons.iter().map(|w| w.id));
        assert_unique_keys("items.ron", items.iter().map(|i| i.slot));
        assert_unique_keys("motions.ron", motions.iter().map(|m| m.id));
        assert_unique_keys("triggers.ron", triggers.iter().map(|t| t.slot));
        assert_unique_keys(
            "balance.ron variables",
            balance.variables.iter().map(|v| v.name.as_str()),
        );
        assert_unique_keys(
            "balance.ron horse_prices",
            balance.horse_prices.iter().map(|p| p.class),
        );
        assert_unique_keys(
            "balance.ron effect_norms",
            balance.effect_norms.iter().map(|n| n.slot),
        );
        assert_unique_keys(
            "balance.ron item_families",
            balance.item_families.iter().map(|l| l.key),
        );
        assert_unique_keys(
            "balance.ron quality_weights",
            balance.quality_weights.iter().map(|w| w.key),
        );
        assert_unique_keys(
            "balance.ron quality_passes",
            balance.quality_passes.iter().map(|p| p.key),
        );
        assert_unique_keys(
            "balance.ron horse_data",
            balance.horse_data.iter().map(|r| r.key),
        );
        assert_unique_keys(
            "balance.ron effect_chances",
            balance.effect_chances.iter().map(|c| c.effect),
        );
        assert_unique_keys(
            "balance.ron item_lists",
            balance.item_lists.iter().map(|l| l.key),
        );
        assert_unique_keys(
            "balance.ron regions",
            balance.regions.iter().map(|r| r.index),
        );
        assert_unique_keys("item_sets.ron", item_sets.iter().map(|s| s.slot));
        assert_unique_keys(
            "weapon_modifiers.ron",
            weapon_modifiers.iter().map(|m| m.id),
        );
        assert_unique_keys("weapon_groups.ron", weapon_groups.iter().map(|g| g.id));
        assert_unique_keys(
            "armour_switches.ron",
            armour_switches.iter().map(|s| s.group),
        );
        assert_unique_keys("stairs.ron", stairs.iter().map(|s| (s.cell, s.floor)));
        assert_unique_keys("mercenaries.ron", mercenaries.iter().map(|m| (m.x, m.y)));
        assert_unique_keys("arts.ron spells", arts.spells.iter().map(|s| s.id));
        assert_unique_keys(
            "arts.ron weapon_arts",
            arts.weapon_arts.iter().map(|a| a.id),
        );
        assert_unique_keys("voices.ron", voices.voices.iter().map(|v| v.creature));
        assert_unique_keys(
            "portraits.ron creatures",
            portraits.creatures.iter().map(|p| p.creature),
        );
        assert_unique_keys(
            "portraits.ron column",
            portraits.column.iter().map(|p| p.creature),
        );
        assert_unique_keys("figures.ron", figures.iter().map(|f| f.class));
        assert_unique_keys("runes.ron", runes.iter().copied());
        assert_unique_keys("ui_images.ron", ui_images.iter().map(|u| u.id));
        assert_unique_keys("type_names.ron", names.iter().map(|n| n.kind));
        assert_unique_keys(
            "idle_noises.ron hostile",
            idle_noises.hostile.iter().map(|n| n.creature),
        );
        assert_unique_keys(
            "idle_noises.ron peaceful",
            idle_noises.peaceful.iter().map(|n| n.creature),
        );
        assert_unique_keys("boss_drops.ron", boss_drops.iter().map(|b| b.creature));
        assert_eq!(weapon_modifiers.len(), 572);
        assert_eq!(weapon_groups.len(), 256);
        assert_eq!(armour_switches.len(), 85);
        assert_eq!(boss_drops.len(), 25);
        fs::remove_dir_all(out).unwrap();
    }

    /// Asserts that `keys` contains no duplicates for table `label`.
    fn assert_unique_keys<K: Eq + std::hash::Hash + std::fmt::Debug>(
        label: &str,
        keys: impl IntoIterator<Item = K>,
    ) {
        let mut seen = HashSet::new();
        for key in keys {
            assert!(seen.insert(key), "{label}: duplicate key");
        }
    }

    /// The tables that the converter carries are those of the GOG `Sacred.exe`'s code: the
    /// voices' byte table at `0x68BBD0` and the portraits' switch of `0x4345C0` (#1489).
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn the_carried_tables_are_the_gog_builds() {
        let game = opensacred_locate::original();
        let exe = read_reference_file(&game, "Sacred.exe").unwrap();
        assert_eq!(
            opensacred_formats::voices::cases(&exe).unwrap(),
            crate::voices::cases()
        );
        assert_eq!(
            opensacred_formats::portraits::creature_images(&exe).unwrap(),
            (crate::portraits::DEFAULT, crate::portraits::images())
        );
        assert_eq!(
            opensacred_formats::portraits::column_images(&exe).unwrap(),
            crate::portraits::column_images()
        );
    }

    /// The arts' texts are `global.res` ids: every name is a string of it, and every long and
    /// short description but the eleven spells' of the index 0.
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn the_arts_name_their_texts_by_global_res_ids() {
        let game = opensacred_locate::original();
        let arts = arts(&game).unwrap();
        let res = read(&game, "scripts/us/global.res").unwrap();
        let res = opensacred_formats::text::GlobalRes::parse(&res).unwrap();
        let texts = arts
            .spells
            .iter()
            .map(|s| (s.id, [s.name, s.description, s.short_description]))
            .chain(
                arts.weapon_arts
                    .iter()
                    .map(|a| (a.id, [a.name, a.description, a.short_description])),
            );
        let mut missing = Vec::new();
        for (id, ids) in texts {
            for (kind, text) in ["name", "description", "short"].into_iter().zip(ids) {
                if res.get(text).is_none() {
                    missing.push((id, kind));
                }
            }
        }
        let mut eleven: Vec<(u16, &str)> = (43..=53)
            .flat_map(|id| [(id, "description"), (id, "short")])
            .collect();
        eleven.sort_unstable();
        missing.sort_unstable();
        assert_eq!(missing, eleven);
        for id in 43..=53 {
            let spell = arts.spells.iter().find(|s| s.id == id).unwrap();
            assert_eq!(spell.short_description, spell.description);
        }
        // `GUI_SPELL_IRRITATION`: the indices 816 and 9247, the short description 9847.
        let irritation = arts.spells.iter().find(|s| s.id == 18).unwrap();
        assert_eq!(
            [
                irritation.name,
                irritation.description,
                irritation.short_description
            ],
            [b"816".as_slice(), b"9247", b"9847"].map(sacred_hash)
        );
        let attack = arts.weapon_arts.iter().find(|a| a.id == 1071).unwrap();
        assert_eq!(attack.name, sacred_hash(b"8266"));
        assert_eq!(
            (attack.factor, attack.regeneration, attack.distance),
            ([0.75, 0.05], [10.0, 5.0], 130)
        );
    }

    #[test]
    fn an_art_of_no_description_keeps_zero_as_its_short_description() {
        let head = |id, description| Head {
            id,
            name: 816,
            description,
            icon: String::new(),
            sprites: [0; 3],
        };
        assert_eq!(texts(&head(43, 0)).unwrap(), [text(816), text(0), text(0)]);
        assert_eq!(
            texts(&head(18, 9247)).unwrap(),
            [text(816), text(9247), text(9847)]
        );
    }

    /// A `Sacred.exe` that is not the manifest's is refused: the arts lie at that build's
    /// addresses.
    #[test]
    fn the_arts_are_read_from_the_reference_executable_alone() {
        let game = scratch_dir("tables-arts");
        fs::write(game.join("Sacred.exe"), b"MZ").unwrap();
        let error = arts(&game).unwrap_err().to_string();
        assert!(
            error.contains("not the GOG or Steam Sacred Gold 2.28 file"),
            "{error}"
        );
        fs::remove_dir_all(game).unwrap();
    }

    fn game_file_bytes(game: &Path, path: &str) -> Vec<u8> {
        read(game, path).unwrap()
    }

    /// The drops' tables of the tail of `Balance.bin` land in `balance.ron` by their meaning, the
    /// others as words, and `GoldProLevel`'s second value by its name (docs/02 §6.3, #413); a
    /// second run writes the same bytes.
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn the_drops_tables_convert_reproducibly() {
        let game = opensacred_locate::original();
        let runs = ["a", "b"].map(|run| scratch_dir(&format!("tables-balance-{run}")));
        let texts: Vec<String> = runs
            .iter()
            .map(|out| {
                convert_bin_tables(&game, out).unwrap();
                fs::read_to_string(out.join(BALANCE)).unwrap()
            })
            .collect();
        assert_eq!(texts[0], texts[1]);
        let b: Balance = ron::from_str(&texts[0]).unwrap();
        let weights: Vec<u32> = b.quality_weights.iter().map(|w| w.weight).collect();
        assert_eq!(
            weights,
            [
                7, 9, 0, 3, 5, 6, 8, 10, 12, 13, 14, 15, 15, 15, 15, 15, 300, 544
            ]
        );
        assert!(b.quality_weights.iter().map(|w| w.key).eq(0..18));
        let passes: Vec<(u32, u32)> = b.quality_passes.iter().map(|p| (p.key, p.value)).collect();
        assert_eq!(
            passes[7..],
            [
                (7, 7),
                (8, 9),
                (9, 11),
                (10, 13),
                (11, 15),
                (12, 18),
                (13, 21),
                (14, 25),
                (15, 25)
            ]
        );
        assert_eq!(
            b.effect_chances.iter().find(|c| c.effect == 868),
            Some(&EffectChance {
                effect: 868,
                a: 500.0,
                b: 502.0,
                most: 25.0
            })
        );
        assert_eq!(
            (b.i32("GoldProLevel"), b.i32("GoldProLevel[1]")),
            (Some(20), Some(2000))
        );
        assert_eq!(
            (b.item_families.len(), b.horse_data.len(), b.rest.len()),
            (33, 9, 0)
        );
        assert_eq!(
            (
                b.horse_prices.len(),
                b.effect_norms.len(),
                b.queen_boss_bonus
            ),
            (9, 74, Some(25))
        );
        assert_eq!((b.item_lists.len(), b.regions.len()), (6, 9));
        assert_eq!(
            b.regions.iter().map(|region| region.total).sum::<u32>(),
            7500 + 7500 + 5500 + 8500 + 6500 + 5500 + 3500 + 7500 + 7500
        );
        for out in runs {
            fs::remove_dir_all(out).unwrap();
        }
    }

    fn build_items_pak(entries: &[(usize, [u8; 128])]) -> Vec<u8> {
        let count = entries.iter().map(|(slot, _)| *slot + 1).max().unwrap_or(0);
        let dir_offset = 0x100usize;
        let data_start = dir_offset + count * 12;
        let mut out = vec![0u8; data_start];
        out[0..3].copy_from_slice(&items::MAGIC);
        out[3] = items::VERSION;
        out[4..8].copy_from_slice(&u32::try_from(count).unwrap().to_le_bytes());
        for &(slot, ref record) in entries {
            let offset = u32::try_from(out.len()).unwrap();
            let dir_at = dir_offset + slot * 12;
            out[dir_at..dir_at + 4].copy_from_slice(&2u32.to_le_bytes());
            out[dir_at + 4..dir_at + 8].copy_from_slice(&offset.to_le_bytes());
            out[dir_at + 8..dir_at + 12].copy_from_slice(&128u32.to_le_bytes());
            out.extend_from_slice(record);
        }
        out
    }

    fn raw_item(category: u8, own_slot: u32, name: &[u8]) -> [u8; 128] {
        let mut record = [0u8; 128];
        record[ITEM_CATEGORY] = category;
        record[0x37..0x37 + name.len()].copy_from_slice(name);
        record[ITEM_OWN_SLOT..ITEM_OWN_SLOT + 4].copy_from_slice(&own_slot.to_le_bytes());
        record
    }

    #[test]
    fn merge_items_follows_0x429190_slot_filter_overwrite_and_post_overlay_patches() {
        let mut base_10 = raw_item(5, 10, b"base10.grn");
        base_10[0x08..0x0C].copy_from_slice(&7u32.to_le_bytes());
        let base_cat0 = raw_item(0, 11, b"zero_base.grn");
        let base_12 = raw_item(5, 12, b"base12.grn");
        let base_buf = build_items_pak(&[(10, base_10), (11, base_cat0), (12, base_12)]);

        // Category-0 overlay pointing at slot 12 is ignored (base slot 12 kept).
        let ov_cat0 = raw_item(0, 12, b"zero_ov.grn");
        // Category-9 overlay at index 5 targeting slot 10 via 32-bit +0x76 overwrites base 10.
        let mut ov_10 = raw_item(9, 10, b"ov10.grn");
        ov_10[0x08..0x0C].copy_from_slice(&3u32.to_le_bytes());
        ov_10[0x66..0x6A].copy_from_slice(&4u32.to_le_bytes());
        ov_10[0x70..0x74].copy_from_slice(&99u32.to_le_bytes());
        // Overlays targeting 3240 and 802 receive post-overlay patches (category 22, FLAG_26).
        let ov_3240 = raw_item(6, 3240, b"ov3240.grn");
        let ov_802 = raw_item(2, 802, b"ov802.grn");
        let ov_buf = build_items_pak(&[(1, ov_cat0), (5, ov_10), (6, ov_3240), (7, ov_802)]);

        let base = Items::parse(&base_buf).unwrap();
        let overlay = Items::parse(&ov_buf).unwrap();
        let merged = merge_items(&base, &overlay).unwrap();

        let by_slot: HashMap<u32, &Item> = merged.iter().map(|i| (i.slot, i)).collect();
        // Category-0 base slot 11 skipped; base slot 12 untouched by category-0 overlay.
        assert!(!by_slot.contains_key(&11));
        assert_eq!(by_slot[&12].name, "base12.grn");

        // Slot 10 overwritten by overlay record from index 5, textures offset, model +0x70 cleared.
        let ten = by_slot[&10];
        assert_eq!(ten.name, "ov10.grn");
        assert_eq!(ten.category(), 9);
        assert_eq!(
            ten.words_08[0],
            3 + opensacred_data::texture::TEXTURE03_BASE
        );
        // +0x66 sits in the upper 16 bits of words_58[3] and lower 16 bits of words_58[4].
        let effects = (ten.words_58[3] >> 16) | (ten.words_58[4] << 16);
        assert_eq!(effects, 4 + opensacred_data::texture::TEXTURE03_BASE);
        assert_eq!(ten.words_58[6], 0);

        // Post-overlay patches applied to overlay entries 3240 and 802.
        assert_eq!(by_slot[&3240].category(), 22);
        assert_ne!(by_slot[&802].byte_03 & 0x04, 0);

        // Out-of-range 32-bit destination slot is rejected rather than truncated.
        let bad_ov_buf = build_items_pak(&[(0, raw_item(9, 0x0001_000A, b"bad.grn"))]);
        let bad_ov = Items::parse(&bad_ov_buf).unwrap();
        assert!(merge_items(&base, &bad_ov).is_err());
    }
}
