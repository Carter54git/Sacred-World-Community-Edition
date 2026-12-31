//! The interface over the world (#1087; docs/re/interface.md): the original's bar along the bottom
//! (`cUI_Taskbar2`, `UI_WND_TASKBAR` at (0, 676, 1024, 92)) and the hero's portrait in the column
//! at the right (`cUI_Mercenary`, `UI_WND_MERC` at (932, 0, 92, 676)), each piece an image of the
//! interface's table (`tables/ui_images.ron`, `0x9ECEB0`) at its place on the original's
//! 1024 × 768 screen, the bar centred along the bottom of a wider window and the column at its
//! right edge.
//!
//! The bar: the disc of day and night turned by the clock (`0x6E3E00`) under its housing, the
//! rail's ends and middle pieces, the weapon sets' slots at the left and the combat arts' at the
//! right, 1 to 5 a side by the hero's level, each art slot's art's icon split by its
//! regeneration, the inventory's, the options', the map's, the book's and the collecting's
//! buttons, and the potions' belt. The column: the health's ring, red below and grey above as the
//! health drains, the portrait by the hero's type, the bonuses' "+" and the experience's bar, the
//! mount's bar and the horse's button while the hero owns a horse (#2301), and below them up to
//! four followers' entries, each its ring and its portrait. Clicks over the bar's area and the
//! portraits do not reach the world (`0x6E1BC0`). The low health's glow and alarm are
//! `low_health`'s, the weapon sets' items, their choice and their edit mode `sets`', the art
//! slots' arts and their choice `art_slots`', the buttons' windows their own modules', the
//! controls' glow under the pointer `control_glow`'s, the tooltips `bar_tips`' and `tooltip`'s,
//! and the points' "+" `points`'.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui_render::prelude::MaterialNode;
use opensacred_data::tables::UiImage;
use opensacred_data::texture;
use opensacred_rules::spawning::Rng;

use crate::ai::Mind;
use crate::arts::HeroArts;
use crate::daynight::Clock;
use crate::fight::{Experience, Health};
use crate::fixed_step::LoadTracked as _;
use crate::followers::Follower;
use crate::frame::HoldsControl;
use crate::game::AppState;
use crate::hero::Body;
use crate::hud::{self, Pointer};
use crate::npcs::Stashed;
use crate::talk::Portraits;
use crate::ui_tree::UiName;

/// The original's screen, the bar's and the column's places on it.
pub(crate) const SCREEN: Vec2 = Vec2::new(1024.0, 768.0);
pub(crate) const BAR: Rect = Rect {
    min: Vec2::new(0.0, 676.0),
    max: Vec2::new(1024.0, 768.0),
};
pub(crate) const COLUMN: Rect = Rect {
    min: Vec2::new(932.0, 0.0),
    max: Vec2::new(1024.0, 676.0),
};
/// The disc's texture and its ring of runes, on an ellipse of 110 × 55 about (513, 710.5),
/// turned 0.25° a minute (`0x6E3E00`).
const DISC: &str = "gui_daynightdisc";
const DISC_RING: &str = "gui_daynightalpha";
const DISC_CENTRE: Vec2 = Vec2::new(513.0, 710.5);
const DISC_SIDE: f32 = 55.0;
const DISC_TURN: f32 = 0.004_363_323;
/// The images of the bar's pieces (docs/re/interface.md, "The bar").
const HOUSING: (u32, Vec2) = (11, Vec2::new(397.0, 680.0));
/// The inventory's button (`UI_TB_INVENTORY`, `inventory`).
pub(crate) const INVENTORY_BUTTON: (u32, Vec2) = (87, Vec2::new(399.0, 705.0));
/// The collecting's button (`UI_TB_COLLECT`, `pickup`).
pub(crate) const COLLECT_BUTTON: (u32, Vec2) = (134, Vec2::new(496.0, 743.0));
/// The options' button (`UI_TB_OPTIONS`), which opens the menu over the game (`esc_menu`).
pub(crate) const OPTIONS_BUTTON: (u32, Vec2) = (89, Vec2::new(434.0, 729.0));
/// The map's button (`UI_TB_MAP`, `world_map`).
pub(crate) const MAP_BUTTON: (u32, Vec2) = (91, Vec2::new(558.0, 729.0));
/// The book's button (`UI_TB_BOOK`, `quest_book`).
pub(crate) const BOOK_BUTTON: (u32, Vec2) = (93, Vec2::new(594.0, 705.0));
// Not followed (#6300): in a network game UI_TB_NETINFO (images 140/141, tooltip 9917) replaces UI_TB_COLLECT (0x6E4DF0).
pub(crate) const BUTTONS: [(u32, Vec2); 5] = [
    INVENTORY_BUTTON,
    OPTIONS_BUTTON,
    MAP_BUTTON,
    BOOK_BUTTON,
    COLLECT_BUTTON,
];
/// The buttons' names, in the order of [`BUTTONS`] (docs/re/interface.md, "The bar's controls").
const BUTTON_NAMES: [&str; 5] = [
    "UI_TB_INVENTORY",
    "UI_TB_OPTIONS",
    "UI_TB_MAP",
    "UI_TB_BOOK",
    "UI_TB_COLLECT",
];
/// Lays the damage icons of each weapon set's slot shown (`0x6E29E0` at `0x6E337C`, `0x6E28C0`;
/// docs/re/interface.md, "Elements", #2925): of its two halves' kinds of damage
/// (`opensacred_rules::fight::{damage_shares, set_shares}`), from the slot's corner and 4 along,
/// 57 down, an icon for each kind of a share, white at that share's alpha, each next 4 pixels
/// less than its width along, as the original lays them while `TASKBAR_ICONS` is not 0, always
/// (docs/decisions/interface.md, "Damage icons always shown").
fn damage_icons(
    images: Res<UiImages>,
    (shown, sets): (Res<Shown>, Option<Res<crate::sets::WeaponSets>>),
    mut icons: Query<(&DamageIcon, &mut Node, &mut ImageNode, &mut Visibility)>,
) {
    let shares = |set: usize| {
        let half = |half: usize| {
            sets.as_deref()
                .and_then(|sets| sets.halves.get(set)?.get(half)?.as_ref()?.values.as_ref())
                .map_or([0; 4], |values| {
                    opensacred_rules::fight::damage_shares(&values.damage)
                })
        };
        opensacred_rules::fight::set_shares(half(0), half(1))
    };
    // Each set's icons' places along, by its kinds of a share.
    let mut laid = [[None::<(f32, u8)>; 4]; crate::sets::SETS];
    for (set, row) in laid.iter_mut().enumerate().take(shown.0) {
        let alphas = shares(set);
        let mut at = weapon_slot(set, shown.0).x + ICONS_FROM.x;
        for (kind, (&alpha, place)) in alphas.iter().zip(row.iter_mut()).enumerate() {
            if alpha == 0 {
                continue;
            }
            *place = Some((at, alpha));
            at += images.size(DAMAGE_ICONS[kind]).x - ICONS_OVERLAP;
        }
    }
    for (icon, mut node, mut picture, mut visibility) in &mut icons {
        let Some((x, alpha)) = laid.get(icon.set).and_then(|row| row[icon.kind]) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let left = Val::Px(x - BAR.min.x);
        let top = Val::Px(SLOT_Y + ICONS_FROM.y - BAR.min.y);
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        let colour = Color::WHITE.with_alpha(f32::from(alpha) / 255.0);
        if picture.color != colour {
            picture.color = colour;
        }
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// The Collect button held down by its click: the real time from which the first world tick lets
/// it up, whether or not the hero takes the order (docs/re/items.md, "The Collect button";
/// docs/decisions/interface.md, "Collect button let up after each click").
#[derive(Resource, Default)]
pub(crate) struct CollectDown(Option<Duration>);

impl CollectDown {
    /// Presses the button at the real time `now`, to be let up [`COLLECT_UP`] later.
    pub(crate) fn press(&mut self, now: Duration) {
        self.0 = Some(now + COLLECT_UP);
    }
}

/// The least time the Collect button stays down after its click: the kernel's delay of the
/// message that lets it up, in milliseconds of the real clock (`0x530D27`).
const COLLECT_UP: Duration = Duration::from_millis(150);

/// Lets the Collect button up at a world tick once its time has come, as the original's kernel
/// hands its messages on at the world's tick alone (`0x809170`).
fn let_up(time: Res<Time<Real>>, mut down: ResMut<CollectDown>) {
    if down.0.is_some_and(|due| time.elapsed() >= due) {
        down.0 = None;
    }
}

/// A button of the bar, its index in [`BUTTONS`] (#2924).
#[derive(Component)]
struct BarButton(usize);

/// The button of `BUTTONS[button]`'s image, its lit one, or where `pressed` the darker one after
/// it (`cUI_Button2`'s `+0x54`: 88, 90, 92, 94 and 135).
fn button_image(button: usize, pressed: bool) -> Option<u32> {
    let (lit, _) = *BUTTONS.get(button)?;
    Some(if pressed { lit + 1 } else { lit })
}

/// The bar's buttons drawn as the original's toggles (`cUI_Button2`'s flag `0x10`; docs/re/
/// interface.md, "The buttons", #2924): a button pressed while its window shows, opened by its
/// click or its key and closed by either or by Esc (**seen**): the inventory's, the menu over the
/// game's (the pause but a still one's), the world map's and the quest book's; the collecting's
/// while its click holds it down ([`CollectDown`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's optional resources, grouped"
)]
fn press(
    images: Res<UiImages>,
    (inventory, book, map): (
        Option<Res<crate::inventory::Shown>>,
        Option<Res<crate::quest_book::Book>>,
        Option<Res<crate::world_map::Map>>,
    ),
    (play, still, collect): (
        Option<Res<State<crate::pause::Play>>>,
        Option<Res<crate::pause::Still>>,
        Option<Res<CollectDown>>,
    ),
    mut buttons: Query<(&BarButton, &mut ImageNode)>,
) {
    let menu = play.is_some_and(|play| *play.get() == crate::pause::Play::Paused)
        && !still.is_some_and(|still| still.0);
    let shows = [
        inventory.is_some_and(|shown| shown.0),
        menu,
        map.is_some_and(|map| map.shown),
        book.is_some_and(|book| book.shown),
        collect.is_some_and(|down| down.0.is_some()),
    ];
    for (button, mut picture) in &mut buttons {
        let pressed = shows.get(button.0).copied().unwrap_or(false);
        let Some((_, rect)) = button_image(button.0, pressed).and_then(|index| images.part(index))
        else {
            continue;
        };
        if picture.rect != Some(rect) {
            picture.rect = Some(rect);
        }
    }
}

/// The potions' belt's buttons, 32 × 32 each, the slots 1 to 5 (`belt`).
pub(crate) const BELT: [Vec2; 5] = [
    Vec2::new(435.0, 667.0),
    Vec2::new(465.0, 653.0),
    Vec2::new(497.0, 649.0),
    Vec2::new(530.0, 653.0),
    Vec2::new(560.0, 667.0),
];
pub(crate) const BELT_SIDE: f32 = 32.0;
pub(crate) const EMPTY_FLASK: u32 = 175;
/// The rail's left end and its two middle pieces, its right end and its two.
const RAIL_LEFT: (u32, f32) = (5, 747.0);
const RAIL_LEFT_MIDDLE: [(u32, f32); 2] = [(6, 749.0), (7, 750.0)];
const RAIL_RIGHT: (u32, f32) = (8, 747.0);
const RAIL_RIGHT_MIDDLE: [(u32, f32); 2] = [(9, 748.0), (10, 748.0)];
/// The slots: a side's count by the hero's level (`0x95703C`), their row, the orbs' backgrounds
/// selected and not (a weapon set's, an empty art slot's) and their rings.
const SLOTS_FROM: [u32; 5] = [1, 2, 8, 16, 30];
const SLOT_Y: f32 = 691.0;
const SLOT_SIDE: f32 = 64.0;
const WEAPON_SELECTED: u32 = 515;
const ORB: u32 = 635;
const ART_SELECTED: u32 = 479;
/// An empty art slot while the cursor holds a spell, or a weapon art in the edit mode
/// (`0x6E3430`: the image 533, `GUI_spell04`, green).
const ART_TAKES: u32 = 533;
/// An empty art slot of the Vampiress in her night's form, whatever else (`0x6E3430`: the image
/// 569, `GUI_spell06`, purple, while the hero's `+0x14` has the bit `0x2000`; seen, #2928).
const ART_NIGHT: u32 = 569;
const RING_SELECTED: u32 = 103;
const RING: u32 = 102;
/// The rings' layer among the bar's pieces: over a weapon set's halves' glow (`sets`, at 1) and
/// under its items' models ([`MODELS_Z`]), as `0x6E29E0` draws them in turn.
pub(crate) const RING_Z: i32 = 2;
/// The weapon sets' 3D item models layer (`sets::show`), above [`RING_Z`].
pub(crate) const MODELS_Z: i32 = RING_Z + 1;
/// The weapon sets' damage icons draw over slot rings and weapon models (`0x6E29E0`, `0x6E3D10`).
const DAMAGE_ICON_Z: i32 = MODELS_Z + 1;
/// The potions' belt draws over the compass (step 8 after step 7's needle/pins at 2 and sonars at
/// 3, `0x6E3D10`).
const BELT_Z: i32 = 4;
/// The column's pieces: the health's ring, red and grey, the clasp's rows always grey, the
/// portrait, the bonuses' "+", and the experience's frame and fill.
const HEALTH_RED: u32 = 41;
const HEALTH_GREY: u32 = 42;
pub(crate) const RING_AT: Vec2 = Vec2::new(932.0, 16.0);
pub(crate) const RING_SIZE: Vec2 = Vec2::new(96.0, 108.0);
const CLASP: f32 = 11.0;
pub(crate) const PORTRAIT_AT: Vec2 = Vec2::new(941.0, 34.0);
pub(crate) const PORTRAIT_SIZE: Vec2 = Vec2::new(64.0, 74.0);
pub(crate) const BONUSES: (u32, Vec2) = (110, Vec2::new(1000.0, 34.0));
pub(crate) const EXPERIENCE_FRAME: (u32, Vec2) = (66, Vec2::new(940.0, 122.0));
const EXPERIENCE_FILL: (u32, Vec2) = (67, Vec2::new(940.0, 124.0));
const EXPERIENCE_WIDTH: f32 = 73.0;
/// The mount's bar under the experience's, its frame and its fill of the horse's health share
/// (`0x55C630`), and the horse's button by the portrait (`0x6D7A5C`), while the hero owns a
/// horse (`riding::Owned`, #2301).
pub(crate) const MOUNT_FRAME: (u32, Vec2) = (77, Vec2::new(940.0, 133.0));
const MOUNT_FILL: (u32, Vec2) = (78, Vec2::new(940.0, 133.0));
pub(crate) const HORSE_BUTTON: (u32, Vec2) = (365, Vec2::new(986.0, 86.0));
/// The followers' entries under the hero's, 132 pixels apart, four at most (`0x6D6430`).
pub(crate) const ENTRY_STEP: f32 = 132.0;
const MOST_FOLLOWERS: usize = 4;
/// An image read as stored, sampled without its smaller levels, as the original's interface
/// draws its textures (one level): the disc's rings keep their runes as the ellipse shrinks them.
fn crisp(assets: &AssetServer, path: String) -> Handle<Image> {
    assets
        .load_tracked_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                lod_max_clamp: 0.0,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path)
}

/// The interface's images (`tables/ui_images.ron`) and their textures' files by their names, and
/// the texels of the rail's pieces' texture, which [`rebuild`] composes the rail from; none where
/// its file is not of 8-bit texels (it is, as its alpha is not all 255, docs/02 §12.2).
#[derive(Resource, Default)]
pub struct UiImages {
    images: HashMap<u32, UiImage>,
    files: HashMap<String, String>,
    rail_texels: Option<texture::Rgba>,
}

impl UiImages {
    /// Reads `tables/ui_images.ron` through `tables` and finds its textures in `assets`; none
    /// without the table (assets converted before it).
    pub fn read(tables: &crate::tables::Tables, assets: &Path) -> Result<Self> {
        let Some(entries) = tables.ui_images()? else {
            return Ok(Self::default());
        };
        let images: HashMap<u32, UiImage> = entries
            .iter()
            .map(|image| (image.id, image.clone()))
            .collect();
        let tiles = crate::world_map::tiles();
        let mut names: Vec<&str> = images
            .values()
            .map(|image| image.texture.as_str())
            .chain([
                DISC,
                DISC_RING,
                crate::low_health::SONAR,
                crate::art_burn::BURN,
                crate::sparkles::SPARK,
                crate::sparkles::SPARK_HALF,
                crate::spells_page::FLASH,
            ])
            .chain(crate::quest_book::BASES)
            .chain([crate::quest_book::CIRCLE])
            .chain(tiles.iter().map(String::as_str))
            .chain([crate::world_map::PUSHPIN, crate::world_map::INK])
            .chain(crate::world_map::PEOPLE)
            .chain([crate::lens_creatures::DOT])
            .collect();
        names.sort_unstable();
        names.dedup();
        let found = hud::find_textures(assets, &names);
        let files: HashMap<String, String> = names
            .into_iter()
            .zip(found)
            .filter_map(|(name, file)| Some((name.to_owned(), file?)))
            .collect();
        let rail_texels = images
            .get(&RAIL_LEFT.0)
            .and_then(|image| files.get(&image.texture))
            .and_then(|file| crate::files::read(assets.join(file)).ok())
            .and_then(|data| texture::read(&data).ok());
        Ok(Self {
            images,
            files,
            rail_texels,
        })
    }

    /// A minimal table for tests with a single image at `index` of pixel `size` (`[w, h]`).
    #[cfg(test)]
    pub(crate) fn for_test_entry(index: usize, size: [u16; 2]) -> Self {
        Self::for_test_entries(&[(index, [0, 0, size[0], size[1]], [false, false])])
    }

    /// A minimal table for tests with `(index, [x, y, w, h], turned)` entries on `"gui"`.
    #[cfg(test)]
    pub(crate) fn for_test_entries(entries: &[(usize, [u16; 4], [bool; 2])]) -> Self {
        let mut images = HashMap::new();
        for &(index, rect, turned) in entries {
            let id = u32::try_from(index).expect("test image index fits in u32");
            images.insert(
                id,
                UiImage {
                    id,
                    texture: "gui".to_owned(),
                    rect,
                    turned,
                    anchors: [0; 4],
                },
            );
        }
        Self {
            images,
            files: HashMap::from([("gui".to_owned(), "gui.png".to_owned())]),
            rail_texels: None,
        }
    }

    /// A minimal table for tests that spawns the bar and the compass sonar rings without game
    /// files on disk.
    #[cfg(test)]
    pub(crate) fn for_test_with_sonar() -> Self {
        Self {
            images: HashMap::from([(
                0,
                UiImage {
                    id: 0,
                    texture: "gui".to_owned(),
                    rect: [0, 0, 16, 16],
                    turned: [false; 2],
                    anchors: [0; 4],
                },
            )]),
            files: HashMap::from([
                ("gui".to_owned(), "gui.png".to_owned()),
                (crate::low_health::SONAR.to_owned(), "sonar.png".to_owned()),
            ]),
            rail_texels: None,
        }
    }

    /// Inserts a texture file mapping for unit tests without touching disk.
    #[cfg(test)]
    pub(crate) fn insert_file_for_test(&mut self, name: &str, file: &str) {
        self.files.insert(name.to_owned(), file.to_owned());
    }

    /// The file of the texture `name`, one of those found beside the images'.
    pub(crate) fn file(&self, name: &str) -> Option<&str> {
        self.files.get(name).map(String::as_str)
    }

    /// A `UiImages` holding only the named texture files, for tests.
    #[cfg(test)]
    pub(crate) fn test_files(files: &[(&str, &str)]) -> Self {
        Self {
            files: files
                .iter()
                .map(|&(name, file)| (name.to_owned(), file.to_owned()))
                .collect(),
            ..Self::default()
        }
    }

    /// The image `index`: its texture's file and its part in it, its left, top, width and height
    /// in whole pixels.
    pub(crate) fn pixels(&self, index: u32) -> Option<(&str, [u16; 4])> {
        let image = self.images.get(&index)?;
        Some((self.files.get(&image.texture)?.as_str(), image.rect))
    }

    /// The image `index`: its texture's file and its part in it.
    pub(crate) fn part(&self, index: u32) -> Option<(&str, Rect)> {
        self.turned_part(index).map(|(file, rect, _)| (file, rect))
    }

    /// The image `index`: its texture's file, its part in it, and whether it is turned about
    /// across and along (#1236).
    pub(crate) fn turned_part(&self, index: u32) -> Option<(&str, Rect, [bool; 2])> {
        let image = self.images.get(&index)?;
        let file = self.files.get(&image.texture)?;
        let [x, y, w, h] = image.rect.map(f32::from);
        Some((file.as_str(), Rect::new(x, y, x + w, y + h), image.turned))
    }

    /// The image `index`'s anchors relative to its part's top left (#1267), none for an image
    /// it does not have.
    pub(crate) fn anchors(&self, index: u32) -> [f32; 4] {
        self.images
            .get(&index)
            .map_or([0.0; 4], |image| image.anchors.map(f32::from))
    }

    /// The image `index`'s size in pixels.
    pub(crate) fn size(&self, index: u32) -> Vec2 {
        self.part(index).map_or(Vec2::ZERO, |(_, rect)| rect.size())
    }
}

/// The containers of the bar and of the column, which hold the pieces at their places.
#[derive(Component)]
pub(crate) struct BarRoot;
#[derive(Component)]
pub(crate) struct ColumnRoot;

/// The disc's turning picture.
#[derive(Component)]
struct DiscPicture;

/// The parts of the slots and the rail, made again as the slots' count changes.
#[derive(Component)]
struct SlotPiece;

/// Experience bar flash state (`cUI_Mercenary`, message `(5, 0x29, 2)`, docs/re/interface.md,
/// "The portraits' column (`cUI_Mercenary`)"): intensity fades from 1 to 0 over 1 s using the
/// standard 49-copy additive glow (`0x732220`).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub(crate) struct ExperienceFlash {
    /// Remaining flash intensity (`1.0` -> `0.0` over `1.0` s).
    remaining: f32,
    /// Last seen hero experience points so gaining experience triggers the flash without firing on
    /// initial spawn/load.
    last_points: Option<u64>,
}

impl ExperienceFlash {
    /// Starts the 1-second experience bar flash (`(5, 0x29, 2)`).
    pub(crate) fn trigger(&mut self) {
        self.remaining = 1.0;
    }

    /// Glow per-copy alpha at `remaining` (`⌊12.75·a⌋/255`, `0x732220`), none once finished.
    fn alpha(remaining: f32) -> Option<f32> {
        let clamped = remaining.clamp(0.0, 1.0);
        (clamped > 0.0).then(|| (12.75 * clamped).floor() / 255.0)
    }
}

/// The hero's experience bar's frame and its flash glow child (`0x732220`).
#[derive(Component)]
struct ExperienceFrame;
#[derive(Component)]
struct ExperienceGlow;

/// The health's ring's grey part above and red part below.
#[derive(Component)]
pub(crate) struct HealthGrey;
#[derive(Component)]
pub(crate) struct HealthRed;

/// The experience's fill.
#[derive(Component)]
pub(crate) struct ExperienceFill;

/// The horse's button and the mount's bar's frame, and its fill, shown while the hero owns a
/// horse.
#[derive(Component)]
struct HorsePiece;
#[derive(Component)]
struct MountFill;

/// A piece of a follower's entry in the column: the follower it shows, and for its ring's parts
/// whether the part is the red one and the ring's top in the column; none for the portrait.
#[derive(Component)]
pub(crate) struct Entry {
    follower: Entity,
    ring: Option<(bool, f32)>,
}

impl Entry {
    /// The follower it shows.
    pub(crate) fn follower(&self) -> Entity {
        self.follower
    }

    /// Whether it is its ring's red part, which glows at low health (`low_health`).
    pub(crate) fn red(&self) -> bool {
        matches!(self.ring, Some((true, _)))
    }
}

/// The followers whose entries the column shows, in their order.
#[derive(Resource, Default)]
pub(crate) struct Entries(pub Vec<Entity>);

/// An art slot's icon, by its slot: its grey top and its pale or vivid bottom; and its ring.
#[derive(Component)]
struct ArtTop(usize);
#[derive(Component)]
struct ArtBottom(usize);
#[derive(Component)]
struct ArtRing(usize);

/// A weapon set's slot's orb and ring, by its set.
#[derive(Component)]
struct SetOrb(usize);
#[derive(Component)]
struct SetRing(usize);

/// A damage icon of a weapon set's slot: its set and its kind (#2925).
#[derive(Component)]
struct DamageIcon {
    set: usize,
    kind: usize,
}

/// The damage icons' images, the physical's, the fire's, the magic's and the poison's
/// (`0x9E1A50`: 205 to 208), and their row's place below a slot's corner (`0x6E33C5`, `0x6E2978`:
/// 4 along, 56 down and 1 more).
const DAMAGE_ICONS: [u32; 4] = [205, 206, 207, 208];
const ICONS_FROM: Vec2 = Vec2::new(4.0, 57.0);
/// How much the next icon overlaps the one before, along (`0x6E299E`).
const ICONS_OVERLAP: f32 = 4.0;

/// The slots a side shown, 0 before the first are made.
#[derive(Resource, Default)]
pub(crate) struct Shown(pub usize);

/// The top left of the weapon set `set`'s slot of `count` shown, the first at the left
/// (`0x6E0070`).
pub(crate) fn weapon_slot(set: usize, count: usize) -> Vec2 {
    let (set, count) = (
        f32::from(u16::try_from(set).unwrap_or(0)),
        f32::from(u16::try_from(count).unwrap_or(0)),
    );
    Vec2::new(394.0 + 66.0 * (set - count), SLOT_Y)
}

/// The art slot `i`'s place at the right, from 0 (`0x6E3430`).
pub(crate) fn art_slot(i: usize) -> Vec2 {
    let i = u16::try_from(i).unwrap_or(0);
    Vec2::new(640.0 + 66.0 * f32::from(i), SLOT_Y)
}

/// A side's slots at the hero's level `level` (`0x57F890`).
pub(crate) fn slots(level: u32) -> usize {
    SLOTS_FROM
        .iter()
        .filter(|&&from| level >= from)
        .count()
        .max(1)
}

/// A piece of the interface: the image `index` at `at` of the original's screen, relative to its
/// container's corner `origin`, at its own size.
pub(crate) fn piece(
    images: &UiImages,
    assets: &AssetServer,
    index: u32,
    at: Vec2,
    origin: Vec2,
) -> (ImageNode, Node) {
    let (image, size) = match images.turned_part(index) {
        Some((file, rect, [flip_x, flip_y])) => (
            ImageNode {
                rect: Some(rect),
                flip_x,
                flip_y,
                // Over the whole node: `Auto` keeps the part's aspect, short of the edges of a
                // node of another (a portrait's piece, [`stretched`]).
                image_mode: NodeImageMode::Stretch,
                ..ImageNode::new(hud::image(assets, file.to_owned()))
            },
            rect.size(),
        ),
        None => (ImageNode::default(), Vec2::ZERO),
    };
    (image, placed(at - origin, size))
}

/// A portrait's piece stretched to the column's 64 × 74.
fn stretched((image, mut node): (ImageNode, Node)) -> (ImageNode, Node) {
    node.width = Val::Px(PORTRAIT_SIZE.x);
    node.height = Val::Px(PORTRAIT_SIZE.y);
    (image, node)
}

/// A node at `at` of its container, of `size`.
pub(crate) fn placed(at: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(at.x),
        top: Val::Px(at.y),
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..default()
    }
}

/// The bar and the column of a game played.
pub(crate) fn spawn(
    mut commands: Commands,
    images: Res<UiImages>,
    assets: Res<AssetServer>,
    portraits: Res<Portraits>,
    arts: Option<Res<HeroArts>>,
    mut glows: Option<ResMut<Assets<crate::low_health::Glow>>>,
) {
    commands.insert_resource(ExperienceFlash::default());
    if images.images.is_empty() {
        return;
    }
    let image = |index: u32, at: Vec2, origin: Vec2| piece(&images, &assets, index, at, origin);
    // The bar, centred along the bottom.
    let bar = commands
        .spawn((
            BarRoot,
            UiName::new(crate::ui_tree::TASKBAR),
            crate::cinema::Interface,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                bottom: Val::Px(0.0),
                margin: UiRect::left(Val::Px(-BAR.width() / 2.0)),
                width: Val::Px(BAR.width()),
                height: Val::Px(BAR.height()),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    // The disc first: its picture turned in the square, the square stretched across.
    let file = |name: &str| images.files.get(name).cloned();
    if let (Some(disc), Some(ring)) = (file(DISC), file(DISC_RING)) {
        let at = DISC_CENTRE - Vec2::splat(DISC_SIDE / 2.0) - BAR.min;
        let square = || Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        };
        commands.entity(bar).with_children(|bar| {
            bar.spawn((
                placed(at, Vec2::splat(DISC_SIDE)),
                UiTransform::from_scale(Vec2::new(2.0, 1.0)),
                ZIndex(-1),
                Pickable::IGNORE,
            ))
            .with_children(|ellipse| {
                ellipse.spawn((
                    DiscPicture,
                    square(),
                    UiTransform::IDENTITY,
                    ImageNode::new(crisp(&assets, disc)),
                    Pickable::IGNORE,
                ));
                ellipse.spawn((
                    square(),
                    ImageNode::new(crisp(&assets, ring)),
                    Pickable::IGNORE,
                ));
            });
        });
    }
    // The slots and the rail come with the level; the housing and the buttons over them, then
    // the belt.
    let housing = commands
        .spawn((
            image(HOUSING.0, HOUSING.1, BAR.min),
            ZIndex(1),
            UiName::new("UI_STATIC"),
        ))
        .id();
    commands.entity(bar).add_child(housing);
    for (button, ((index, at), name)) in BUTTONS.into_iter().zip(BUTTON_NAMES).enumerate() {
        let child = commands
            .spawn((
                image(index, at, BAR.min),
                ZIndex(1),
                crate::control_glow::Glows,
                BarButton(button),
                UiName::new(name),
            ))
            .id();
        commands.entity(bar).add_child(child);
    }
    // The weapon sets' damage icons over their slots (#2925), laid by [`damage_icons`].
    for set in 0..crate::sets::SETS {
        for (kind, index) in DAMAGE_ICONS.into_iter().enumerate() {
            let child = commands
                .spawn((
                    image(index, Vec2::ZERO, BAR.min),
                    ZIndex(DAMAGE_ICON_Z),
                    Visibility::Hidden,
                    DamageIcon { set, kind },
                ))
                .id();
            commands.entity(bar).add_child(child);
        }
    }
    // The potions' belt, always shown (docs/decisions/interface.md, "Potions' belt always shown").
    for (kind, at) in (1..).zip(BELT) {
        let child = commands
            .spawn((
                crate::belt::Flask::new(kind),
                image(EMPTY_FLASK, at, BAR.min),
                ZIndex(BELT_Z),
                crate::control_glow::Glows,
            ))
            .id();
        commands.entity(bar).add_child(child);
    }
    // The column at the right edge.
    let column = commands
        .spawn((
            ColumnRoot,
            UiName::new(crate::ui_tree::PORTRAITS),
            crate::cinema::Interface,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(COLUMN.width()),
                height: Val::Px(COLUMN.height()),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    // The ring first, the grey part, then the red with its glow (`low_health`), the glass middle
    // under the portrait by the hero's type (`0x435D30`), which is stretched to 64 × 74.
    let kind = arts.as_deref().map_or(1, |arts| arts.kind);
    let mut pieces = vec![
        commands
            .spawn((HealthGrey, image(HEALTH_GREY, RING_AT, COLUMN.min)))
            .id(),
        commands
            .spawn((HealthRed, image(HEALTH_RED, RING_AT, COLUMN.min)))
            .id(),
    ];
    if let Some(portrait) = portraits.column(kind) {
        let portrait = stretched(image(portrait, PORTRAIT_AT, COLUMN.min));
        pieces.push(commands.spawn(portrait).id());
    }
    pieces.extend([
        // The bonuses' "+" and the horse's button glow under the pointer (`0x6D83D5`,
        // `0x6D840D`; #3103).
        commands
            .spawn((
                image(BONUSES.0, BONUSES.1, COLUMN.min),
                crate::control_glow::Glows,
            ))
            .id(),
        {
            let mut frame = commands.spawn((
                ExperienceFrame,
                image(EXPERIENCE_FRAME.0, EXPERIENCE_FRAME.1, COLUMN.min),
            ));
            if let Some(glows) = glows.as_deref_mut() {
                let size = images.size(EXPERIENCE_FRAME.0);
                let reach = crate::low_health::GLOW_REACH;
                frame.with_child((
                    ExperienceGlow,
                    MaterialNode(glows.add(crate::low_health::Glow::empty())),
                    placed(Vec2::splat(-reach), size + Vec2::splat(2.0 * reach)),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ));
            }
            frame.id()
        },
        commands
            .spawn((
                ExperienceFill,
                image(EXPERIENCE_FILL.0, EXPERIENCE_FILL.1, COLUMN.min),
            ))
            .id(),
        commands
            .spawn((
                HorsePiece,
                image(MOUNT_FRAME.0, MOUNT_FRAME.1, COLUMN.min),
                Visibility::Hidden,
            ))
            .id(),
        commands
            .spawn((
                MountFill,
                image(MOUNT_FILL.0, MOUNT_FILL.1, COLUMN.min),
                Visibility::Hidden,
            ))
            .id(),
        commands
            .spawn((
                HorsePiece,
                image(HORSE_BUTTON.0, HORSE_BUTTON.1, COLUMN.min),
                Visibility::Hidden,
                crate::control_glow::Glows,
            ))
            .id(),
    ]);
    commands.entity(column).add_children(&pieces);
    commands.insert_resource(Shown(0));
    commands.insert_resource(Entries::default());
}

/// The slots and the rail for the hero's level, made again only as a side's count changes
/// (`0x6DFD60`, `0x6E0070`, `0x6E01F0`): the left's weapon sets, the selected one's orb and ring,
/// and the right's art slots, each its icon's two pieces and its ring, which [`art_icon`] sets;
/// the rail's ends at their places and the middle pieces between, each chosen at random once
/// ([`rail_pieces`]), composed into one picture ([`compose`]). A set's choice changes its orbs
/// alone ([`set_orbs`]).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn rebuild(
    mut commands: Commands,
    mut shown: ResMut<Shown>,
    experience: Res<Experience>,
    images: Res<UiImages>,
    (assets, mut targets): (Res<AssetServer>, ResMut<Assets<Image>>),
    bars: Query<Entity, With<BarRoot>>,
    pieces: Query<Entity, With<SlotPiece>>,
    sets: Option<Res<crate::sets::WeaponSets>>,
    mut dice: Local<Option<Rng>>,
) {
    let Ok(bar) = bars.single() else {
        return;
    };
    let n = slots(experience.0.level);
    if shown.0 == n {
        return;
    }
    shown.0 = n;
    // The weapon set selected (#1348).
    let selected = sets.map_or(0, |sets| sets.selected);
    for entity in &pieces {
        commands.entity(entity).despawn();
    }
    let dice = dice.get_or_insert_with(|| crate::seed::dice(1087));
    let mut add = |bundle: (ImageNode, Node), marker: Option<(usize, u8)>, z: i32| {
        let mut entity = commands.spawn((SlotPiece, bundle));
        match marker {
            Some((slot, 0)) => {
                entity.insert(ArtTop(slot));
            }
            Some((slot, 1)) => {
                entity.insert(ArtBottom(slot));
            }
            Some((slot, _)) => {
                entity.insert(ArtRing(slot));
            }
            None => {}
        }
        if z != 0 {
            entity.insert(ZIndex(z));
        }
        let child = entity.id();
        commands.entity(bar).add_child(child);
        child
    };
    let image = |index: u32, at: Vec2| piece(&images, &assets, index, at, BAR.min);
    let count = i16::try_from(n).unwrap_or(1);
    // The rail as one picture composed at 1:1, else piece by piece.
    let rail = rail_pieces(&images, f32::from(count), dice);
    match images
        .rail_texels
        .as_ref()
        .and_then(|texels| compose(&images, texels, &rail))
        .and_then(|(rect, texels)| Some((rect, rail_image(texels)?)))
    {
        Some((rect, picture)) => {
            let picture = ImageNode::new(targets.add(picture));
            add((picture, placed(rect.min - BAR.min, rect.size())), None, 0);
        }
        None => {
            for (index, at) in rail {
                add(image(index, at), None, 0);
            }
        }
    }
    // The art slots at the right, each its art's icon and its ring set at each frame
    // (`art_icon`).
    for i in 0..count {
        let slot = usize::try_from(i).unwrap_or(0);
        let at = art_slot(slot);
        add(image(ART_SELECTED, at), Some((slot, 0)), 0);
        add(image(ART_SELECTED, at), Some((slot, 1)), 0);
        add(image(RING, at), Some((slot, 2)), RING_Z);
    }
    // The weapon sets at the left, the selected one's orb and ring (`0x6E1690`).
    let mut orbs = Vec::new();
    for i in 0..count {
        let set = usize::try_from(i).unwrap_or(0);
        let at = weapon_slot(set, usize::from(count.unsigned_abs()));
        let chosen = set == selected;
        let orb = add(
            image(if chosen { WEAPON_SELECTED } else { ORB }, at),
            None,
            0,
        );
        let ring = add(
            image(if chosen { RING_SELECTED } else { RING }, at),
            None,
            RING_Z,
        );
        orbs.push((set, orb, ring));
    }
    for (set, orb, ring) in orbs {
        commands.entity(orb).insert(SetOrb(set));
        commands.entity(ring).insert(SetRing(set));
    }
}

/// The rail's pieces for `n` slots a side, each an image at its place, in the original's order of
/// drawing (`0x6E01F0`, its list `+0x248`): the left end, its middle pieces to x 397; the right end,
/// its middle pieces from x 570 + 64n − 64 leftwards while x passes 532, the first of them over the
/// end; each middle piece one of its two by a roll of `dice`.
fn rail_pieces(images: &UiImages, n: f32, dice: &mut Rng) -> Vec<(u32, Vec2)> {
    let left_end = Vec2::new(362.0 - 66.0 * n, RAIL_LEFT.1);
    let mut pieces = vec![(RAIL_LEFT.0, left_end)];
    let mut x = left_end.x + images.size(RAIL_LEFT.0).x;
    while x < 397.0 {
        let (index, y) = RAIL_LEFT_MIDDLE[usize::from(dice.below(2) == 1)];
        pieces.push((index, Vec2::new(x, y)));
        x += images.size(index).x.max(1.0);
    }
    pieces.push((RAIL_RIGHT.0, Vec2::new(570.0 + 64.0 * n, RAIL_RIGHT.1)));
    let mut x = 570.0 + 64.0 * n - 64.0;
    while x > 532.0 {
        let (index, y) = RAIL_RIGHT_MIDDLE[usize::from(dice.below(2) == 1)];
        pieces.push((index, Vec2::new(x, y)));
        x -= images.size(index).x.max(1.0);
    }
    pieces
}

/// The rail of `pieces` composed at 1:1 from `texels`, the texture of their parts, each over those
/// before it as the original draws them one after another, so that their joints meet texel to
/// texel however the interface then scales the whole (#1642): its rectangle on the screen and its
/// texels; none where a piece is not a straight part of that texture.
fn compose(
    images: &UiImages,
    texels: &texture::Rgba,
    pieces: &[(u32, Vec2)],
) -> Option<(Rect, texture::Rgba)> {
    let image = |index: u32| images.images.get(&index);
    let name = &image(pieces.first()?.0)?.texture;
    let parts = pieces
        .iter()
        .map(|&(index, at)| {
            let image = image(index)?;
            let [x, y, w, h] = image.rect;
            (image.texture == *name
                && image.turned == [false; 2]
                && usize::from(x) + usize::from(w) <= texels.width
                && usize::from(y) + usize::from(h) <= texels.height)
                .then_some((image.rect, at))
        })
        .collect::<Option<Vec<_>>>()?;
    let rect = parts.iter().fold(Rect::EMPTY, |rect, &([.., w, h], at)| {
        rect.union(Rect::from_corners(
            at,
            at + Vec2::new(f32::from(w), f32::from(h)),
        ))
    });
    let (width, height) = (whole(rect.width()), whole(rect.height()));
    let mut composed = vec![0; width * height * 4];
    for ([x, y, w, h], at) in parts {
        let (left, top) = (whole(at.x - rect.min.x), whole(at.y - rect.min.y));
        for row in 0..usize::from(h) {
            for column in 0..usize::from(w) {
                let from = ((usize::from(y) + row) * texels.width + usize::from(x) + column) * 4;
                let to = ((top + row) * width + left + column) * 4;
                over(
                    composed.get_mut(to..to + 4)?,
                    texels.pixels.get(from..from + 4)?,
                );
            }
        }
    }
    Some((
        rect,
        texture::Rgba {
            width,
            height,
            pixels: composed,
        },
    ))
}

/// A whole number of the original's pixels held as a float, from 0, as a count.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "whole pixels of the 1024 × 768 screen, held to 0 and up first"
)]
fn whole(pixels: f32) -> usize {
    pixels.max(0.0).round() as usize
}

/// The texel `top` laid over the texel `under`, both of straight alpha, as the original blends a
/// piece onto the screen.
fn over(under: &mut [u8], top: &[u8]) {
    let share = |byte: u8| f32::from(byte) / 255.0;
    let (alpha_top, alpha_under) = (share(top[3]), share(under[3]));
    let alpha = alpha_top + alpha_under * (1.0 - alpha_top);
    for c in 0..3 {
        under[c] = if alpha > 0.0 {
            hud::byte(
                (share(top[c]) * alpha_top + share(under[c]) * alpha_under * (1.0 - alpha_top))
                    / alpha,
            )
        } else {
            top[c]
        };
    }
    under[3] = hud::byte(alpha);
}

/// The composed rail as an image read as stored, as the interface's images are ([`hud::image`]).
fn rail_image(rail: texture::Rgba) -> Option<Image> {
    Some(Image::new(
        Extent3d {
            width: u32::try_from(rail.width).ok()?,
            height: u32::try_from(rail.height).ok()?,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rail.pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    ))
}

/// The weapon sets' orbs and rings as the selected set changes (`0x6E1690`): the selected one's
/// orb 515 and ring 103, the others' 635 and 102, each piece's image changed where it stands, the
/// slots, the rail and the sets' models left as they are.
fn set_orbs(
    sets: Option<Res<crate::sets::WeaponSets>>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut orbs: Query<(&SetOrb, &mut ImageNode), Without<SetRing>>,
    mut rings: Query<(&SetRing, &mut ImageNode), Without<SetOrb>>,
) {
    let Some(sets) = sets.filter(|sets| sets.is_changed()) else {
        return;
    };
    let image = |index: u32| piece(&images, &assets, index, Vec2::ZERO, Vec2::ZERO).0;
    for (orb, mut node) in &mut orbs {
        *node = image(if orb.0 == sets.selected {
            WEAPON_SELECTED
        } else {
            ORB
        });
    }
    for (ring, mut node) in &mut rings {
        *node = image(if ring.0 == sets.selected {
            RING_SELECTED
        } else {
            RING
        });
    }
}

/// The disc turned by the clock: clockwise a quarter of a degree a minute, the sun at the top at
/// noon.
fn turn(clock: Option<Res<Clock>>, mut discs: Query<&mut UiTransform, With<DiscPicture>>) {
    let Some(clock) = clock else {
        return;
    };
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a minute of the day, 0 to 1,440"
    )]
    let minutes = clock.minutes() as f32;
    for mut transform in &mut discs {
        transform.rotation = Rot2::radians(minutes * DISC_TURN);
    }
}

/// The health's ring: of its 108 rows, the top `⌊97·(1 − f) + 11⌋` grey and the rest red, `f` the
/// hero's health over its most; the experience's fill, ⌊73·e⌋ pixels of `e` the experience into
/// the level over the level's span.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(crate) fn fill(
    images: Res<UiImages>,
    experience: Res<Experience>,
    heroes: Query<&Health, With<Body>>,
    mut greys: Query<(&mut ImageNode, &mut Node), (With<HealthGrey>, Without<HealthRed>)>,
    mut reds: Query<
        (&mut ImageNode, &mut Node),
        (
            With<HealthRed>,
            Without<HealthGrey>,
            Without<ExperienceFill>,
        ),
    >,
    mut fills: Query<
        (&mut ImageNode, &mut Node),
        (
            With<ExperienceFill>,
            Without<HealthGrey>,
            Without<HealthRed>,
        ),
    >,
) {
    let grey = grey_rows(heroes.iter().next().map_or(1.0, health_share));
    let top = (RING_AT - COLUMN.min).y;
    if let Ok((mut image, mut node)) = greys.single_mut() {
        cut_ring(&images, (false, top), grey, &mut image, &mut node);
    }
    if let Ok((mut image, mut node)) = reds.single_mut() {
        cut_ring(&images, (true, top), grey, &mut image, &mut node);
    }
    let level = experience.0.level;
    let (start, end) = (
        opensacred_rules::fight::level_start(level),
        opensacred_rules::fight::level_end(level),
    );
    let into = ratio(
        experience.0.points.saturating_sub(start),
        end.saturating_sub(start).max(1),
    );
    let width = (EXPERIENCE_WIDTH * into).floor();
    if let (Some((_, f)), Ok((mut image, mut node))) =
        (images.part(EXPERIENCE_FILL.0), fills.single_mut())
    {
        let cut = Some(Rect::new(f.min.x, f.min.y, f.min.x + width, f.max.y));
        if image.rect != cut {
            image.rect = cut;
        }
        let w = Val::Px(width);
        if node.width != w {
            node.width = w;
        }
    }
}

/// Advances the experience bar's 1-second glow flash (`(5, 0x29, 2)`, `0x732220`) whenever the
/// hero gains experience points or [`ExperienceFlash::trigger`] is called.
fn experience_flash(
    time: Res<Time<Real>>,
    experience: Res<Experience>,
    mut flash: ResMut<ExperienceFlash>,
    frames: Query<&ImageNode, With<ExperienceFrame>>,
    mut glow_nodes: Query<
        (&MaterialNode<crate::low_health::Glow>, &mut Visibility),
        With<ExperienceGlow>,
    >,
    mut glows: Option<ResMut<Assets<crate::low_health::Glow>>>,
) {
    match flash.last_points {
        Some(prev) if experience.0.points > prev => flash.trigger(),
        _ => {}
    }
    flash.last_points = Some(experience.0.points);
    let alpha = ExperienceFlash::alpha(flash.remaining);
    if flash.remaining > 0.0 {
        flash.remaining = (flash.remaining - time.delta_secs()).max(0.0);
    }
    let Some(glows) = glows.as_deref_mut() else {
        return;
    };
    let frame = frames.iter().next();
    for (material, mut visibility) in &mut glow_nodes {
        let Some(alpha) = alpha.filter(|&a| a > 0.0) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let Some(part) = frame.and_then(|image| image.rect) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let Some(picture) = frame.map(|image| &image.image) else {
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if glows
            .get(&material.0)
            .is_none_or(|glow| !glow.matches(picture, part, alpha))
            && let Some(mut glow) = glows.get_mut(&material.0)
        {
            glow.of(picture, part, alpha);
        }
    }
}

/// The horse's button and the mount's bar while the hero owns a horse, ridden or not
/// (`0x6D7A5C`–`0x6D7AE0`): the bar's fill `⌊w·f⌋` pixels of image 78's width `w` (`tables/ui_images.ron`)
/// times `f`, the horse's health over its most (`0x55C630`), cut as the experience's.
fn mount_pieces(
    images: Res<UiImages>,
    owned: Option<Res<crate::riding::Owned>>,
    horses: Query<&Health>,
    mut pieces: Query<&mut Visibility, (With<HorsePiece>, Without<MountFill>)>,
    mut fills: Query<(&mut Visibility, &mut ImageNode, &mut Node), With<MountFill>>,
) {
    let health = owned
        .and_then(|owned| owned.0)
        .and_then(|horse| horses.get(horse).ok());
    let shown = if health.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut pieces {
        visibility.set_if_neq(shown);
    }
    let share = health.map_or(0.0, health_share);
    if let (Some((_, f)), Ok((mut visibility, mut image, mut node))) =
        (images.part(MOUNT_FILL.0), fills.single_mut())
    {
        let width = (f.width() * share).floor();
        visibility.set_if_neq(shown);
        let cut = Some(Rect::new(f.min.x, f.min.y, f.min.x + width, f.max.y));
        if image.rect != cut {
            image.rect = cut;
        }
        let w = Val::Px(width);
        if node.width != w {
            node.width = w;
        }
    }
}

/// The share of its most that a creature's health is, 0 for no most.
fn health_share(health: &Health) -> f32 {
    if health.most == 0 {
        0.0
    } else {
        ratio(u64::from(health.current), u64::from(health.most))
    }
}

/// The health's ring's grey rows at the share `share`: ⌊97·(1 − f) + 11⌋.
fn grey_rows(share: f32) -> f32 {
    ((RING_SIZE.y - CLASP) * (1.0 - share) + CLASP).floor()
}

/// Cuts a health's ring's part, the red one or the grey by `(red, top)`, `top` the ring's in the
/// column, at its `grey` rows: the grey's top rows or the red's rest below them.
fn cut_ring(
    images: &UiImages,
    (red, top): (bool, f32),
    grey: f32,
    image: &mut Mut<ImageNode>,
    node: &mut Mut<Node>,
) {
    let index = if red { HEALTH_RED } else { HEALTH_GREY };
    let Some((_, rect)) = images.part(index) else {
        return;
    };
    if red {
        let cut = Some(Rect::new(
            rect.min.x,
            rect.min.y + grey,
            rect.max.x,
            rect.max.y,
        ));
        if image.rect != cut {
            image.rect = cut;
        }
        let wanted_top = Val::Px(top + grey);
        let wanted_height = Val::Px(RING_SIZE.y - grey);
        if node.top != wanted_top || node.height != wanted_height {
            node.top = wanted_top;
            node.height = wanted_height;
        }
    } else {
        let cut = Some(Rect::new(
            rect.min.x,
            rect.min.y,
            rect.max.x,
            rect.min.y + grey,
        ));
        if image.rect != cut {
            image.rect = cut;
        }
        let wanted_height = Val::Px(grey);
        if node.height != wanted_height {
            node.height = wanted_height;
        }
    }
}

/// The followers' entries under the hero's (`0x6D6430`, `0x6D8250`, `0x6D70F0`): the hero's
/// list's followers that have an entry, in its order, four at most (`followers::List`,
/// `Follower::listed`; #3102), each its health's ring and its portrait by its type (`0x435D30`),
/// none for a type without one; made again as they come, die and go, a dead one that rises again
/// kept (`npcs::RisesAgain`, #2459).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn entries(
    mut commands: Commands,
    mut shown: ResMut<Entries>,
    images: Res<UiImages>,
    assets: Res<AssetServer>,
    portraits: Res<Portraits>,
    columns: Query<Entity, With<ColumnRoot>>,
    list: Res<crate::followers::List>,
    followers: Query<(&Follower, Option<&Mind>, Option<&Stashed>)>,
    pieces: Query<Entity, With<Entry>>,
) {
    let Ok(column) = columns.single() else {
        return;
    };
    let order: Vec<Entity> = list
        .0
        .iter()
        .copied()
        .filter(|&entity| followers.get(entity).is_ok_and(|(f, ..)| f.listed()))
        .take(MOST_FOLLOWERS)
        .collect();
    if order == shown.0 {
        return;
    }
    for piece in &pieces {
        commands.entity(piece).despawn();
    }
    for (k, &follower) in (1_u8..).zip(&order) {
        let step = Vec2::new(0.0, ENTRY_STEP * f32::from(k));
        let image = |index: u32, at: Vec2| piece(&images, &assets, index, at + step, COLUMN.min);
        let top = (RING_AT + step - COLUMN.min).y;
        let mut parts = vec![
            (image(HEALTH_GREY, RING_AT), Some((false, top))),
            (image(HEALTH_RED, RING_AT), Some((true, top))),
        ];
        let kind = followers.get(follower).ok().and_then(|(_, mind, stashed)| {
            mind.or(stashed.map(|stashed| &stashed.mind))
                .map(|mind| mind.creature)
        });
        if let Some(portrait) = kind.and_then(|kind| portraits.column(kind)) {
            parts.push((stretched(image(portrait, PORTRAIT_AT)), None));
        }
        for (bundle, ring) in parts {
            let child = commands.spawn((Entry { follower, ring }, bundle)).id();
            commands.entity(column).add_child(child);
        }
    }
    shown.0 = order;
}

/// The followers' rings split by their health as the hero's.
fn entry_rings(
    images: Res<UiImages>,
    healths: Query<&Health>,
    mut parts: Query<(&Entry, &mut ImageNode, &mut Node)>,
) {
    for (entry, mut image, mut node) in &mut parts {
        let Some(ring) = entry.ring else {
            continue;
        };
        let share = healths.get(entry.follower).map_or(0.0, health_share);
        cut_ring(&images, ring, grey_rows(share), &mut image, &mut node);
    }
}

/// The horse's pictures that an art slot shows from the saddle: grey, pale and vivid
/// (`GUI_spell10` (128, 192), (64, 192), (0, 192); `0x6E359D`).
const HORSE_SPRITES: [u32; 3] = [630, 631, 632];

/// Each art slot's icon (`0x6E3430`): its art ready and selected, the vivid picture whole; ready
/// and not selected, the pale picture whole; else the top `⌊(1 − s)·64⌋` rows of its grey picture over the rest of its pale one, `s` the share
/// regenerated, a combo's of its three (`combos::sprites`) by its own share (`0x581A20`);
/// without an art, the empty slot's orb, the selected one's 479, the others' 635, and the green
/// 533 while the cursor holds a spell, or a weapon art in the edit mode, never a combo, the
/// Vampiress's in her night's form the purple 569 over them all; the selected slot's ring 103, the
/// others' 102.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn art_icon(
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut loaded: Local<HashMap<String, Handle<Image>>>,
    (slots, held, inventory): (
        Option<Res<crate::art_slots::ArtSlots>>,
        Option<Res<crate::art_slots::HeldArt>>,
        Option<Res<crate::inventory::Shown>>,
    ),
    (arts, combos, cooldowns, riders, forms): (
        Option<Res<HeroArts>>,
        Option<Res<crate::combos::HeroCombos>>,
        Query<&crate::trample::Cooldown>,
        Query<
            (Option<&crate::riding::Seat>, Option<&crate::fight::Holding>),
            With<crate::hero::Body>,
        >,
        Option<Res<crate::forms::Forms>>,
    ),
    mut tops: Query<(&ArtTop, &mut ImageNode, &mut Node), Without<ArtBottom>>,
    mut bottoms: Query<
        (&ArtBottom, &mut ImageNode, &mut Node),
        (Without<ArtTop>, Without<ArtRing>),
    >,
    mut rings: Query<(&ArtRing, &mut ImageNode), (Without<ArtTop>, Without<ArtBottom>)>,
) {
    let Some(slots) = slots else {
        return;
    };
    let editing = inventory.is_some_and(|inventory| inventory.0);
    // Riding, whether with a bow or a crossbow in hand, and the share of the ridden horse's
    // trample regeneration timer (docs/decisions/horses.md,
    // "Art-slot trample bar reads the ridden horse's cooldown").
    let horse = riders.iter().next().and_then(|(seat, holding)| {
        let bow = crate::riding::riding_with(seat, holding)?;
        let share = seat
            .and_then(crate::riding::Seat::ridden)
            .and_then(|horse| cooldowns.get(horse).ok())
            .map_or(1.0, crate::trample::Cooldown::share);
        Some((bow, share))
    });
    let takes = held.and_then(|held| held.0).is_some_and(|art| {
        !crate::combos::is_combo(art) && (crate::art_slots::is_spell(art) || editing)
    });
    let mut set = |image: &mut Mut<ImageNode>, index: u32, rows: Option<(f32, f32)>| {
        if let Some((file, rect)) = images.part(index) {
            let rect = match rows {
                Some((from, to)) => {
                    Rect::new(rect.min.x, rect.min.y + from, rect.max.x, rect.min.y + to)
                }
                None => rect,
            };
            let handle = loaded
                .entry(file.to_owned())
                .or_insert_with(|| hud::image(&assets, file.to_owned()))
                .clone();
            if image.image != handle {
                image.image = handle;
            }
            if image.rect != Some(rect) {
                image.rect = Some(rect);
            }
        }
    };
    for (ring, mut image) in &mut rings {
        set(
            &mut image,
            if ring.0 == slots.selected {
                RING_SELECTED
            } else {
                RING
            },
            None,
        );
    }
    for (slot, mut top, mut top_node) in &mut tops {
        let Some((_, mut bottom, mut bottom_node)) =
            bottoms.iter_mut().find(|(bottom, ..)| bottom.0 == slot.0)
        else {
            continue;
        };
        let art = slots.arts.get(slot.0).copied().flatten();
        let empty = if forms.as_deref().is_some_and(crate::forms::Forms::by_night) {
            ART_NIGHT
        } else if takes {
            ART_TAKES
        } else if slot.0 == slots.selected {
            ART_SELECTED
        } else {
            ORB
        };
        let grey_rows = slot_icon(
            art,
            (arts.as_deref(), combos.as_deref(), horse),
            (empty, slot.0 == slots.selected),
            (&mut top, &mut bottom),
            &mut set,
        );
        let top_h = Val::Px(grey_rows);
        if top_node.height != top_h {
            top_node.height = top_h;
        }
        let bottom_top = Val::Px(SLOT_Y - BAR.min.y + grey_rows);
        let bottom_h = Val::Px(SLOT_SIDE - grey_rows);
        if bottom_node.top != bottom_top || bottom_node.height != bottom_h {
            bottom_node.top = bottom_top;
            bottom_node.height = bottom_h;
        }
    }
}

/// Sets an art slot's two pieces by its art, of `arts`, or its combo, of `combos`, or by its
/// empty orb `empty`: the grey rows of the top, by `set` of an image, its index and its rows; a
/// ready art's whole vivid where the slot is `selected`, else pale (`0x6E3430`, #2818).
/// Riding (`horse`, with a bow or a crossbow in hand or not, and the share of the trample's
/// timer), a combo and an art that may not be made on horseback show the horse's pictures
/// ([`HORSE_SPRITES`]) by that share (`0x6E3584`, `0x6E369B`).
fn slot_icon<I>(
    art: Option<u16>,
    (arts, combos, horse): (
        Option<&HeroArts>,
        Option<&crate::combos::HeroCombos>,
        Option<(bool, f32)>,
    ),
    (empty, selected): (u32, bool),
    (top, bottom): (&mut I, &mut I),
    set: &mut impl FnMut(&mut I, u32, Option<(f32, f32)>),
) -> f32 {
    let combo = art.zip(combos).and_then(|(art, combos)| {
        let combo = combos.get(art)?;
        Some((crate::combos::sprites(art)?, combo.share()))
    });
    let saddled = horse.zip(art).and_then(|((bow, share), art)| {
        let horse = crate::combos::is_combo(art)
            || arts
                .is_some_and(|arts| arts.arts.get(art).is_some() && !arts.on_horseback(art, bow));
        horse.then_some((HORSE_SPRITES, share))
    });
    let icon = saddled.or(combo).or_else(|| {
        art.zip(arts).and_then(|(art, arts)| {
            let sprites = arts
                .tables
                .spells
                .iter()
                .find(|spell| spell.id == art)
                .map(|spell| spell.sprites)
                .or_else(|| {
                    arts.tables
                        .weapon_arts
                        .iter()
                        .find(|weapon_art| weapon_art.id == art)
                        .map(|weapon_art| weapon_art.sprites)
                })?;
            let share = arts.arts.get(art).map_or(1.0, |entry| {
                if entry.time <= 0.0 || arts.arts.ready(art) {
                    1.0
                } else {
                    (1.0 - entry.remaining / entry.time).clamp(0.0, 1.0)
                }
            });
            Some((sprites, share))
        })
    });
    match icon {
        Some(([grey, pale, vivid], share)) => {
            let rows = if share >= 1.0 {
                0.0
            } else {
                ((1.0 - share) * SLOT_SIDE).floor()
            };
            set(top, grey, Some((0.0, rows)));
            set(
                bottom,
                if share >= 1.0 && selected {
                    vivid
                } else {
                    pale
                },
                Some((rows, SLOT_SIDE)),
            );
            rows
        }
        None => {
            set(top, empty, Some((0.0, 0.0)));
            set(bottom, empty, None);
            0.0
        }
    }
}

/// `part` over `whole`, as a float.
fn ratio(part: u64, whole: u64) -> f32 {
    let narrow = |n: u64| f32::from(u16::try_from(n.min(u64::from(u16::MAX))).unwrap_or(u16::MAX));
    if whole > u64::from(u16::MAX) {
        // Large numbers scaled down to 16 bits, which a bar of 73 pixels does not tell apart.
        let scale = whole / u64::from(u16::MAX) + 1;
        return (narrow(part / scale) / narrow(whole / scale)).clamp(0.0, 1.0);
    }
    (narrow(part) / narrow(whole)).clamp(0.0, 1.0)
}

/// The belt's slot, 1 to 5, under the point `at` of the original's screen.
pub(crate) fn belt_slot(at: Vec2) -> Option<u8> {
    (1..)
        .zip(BELT)
        .find(|&(_, corner)| Rect::from_corners(corner, corner + BELT_SIDE).contains(at))
        .map(|(slot, _)| slot)
}

/// The pointer on the original's screen as the column is placed, along the window's right edge.
pub(crate) fn column_point(
    pointer: &Pointer,
    ui_scale: &UiScale,
    windows: &Query<&Window>,
) -> Option<Vec2> {
    let at = pointer.0?;
    let window = windows.single().ok()?;
    let scale = ui_scale.0.max(0.01);
    let at = at / scale;
    Some(Vec2::new(at.x - window.width() / scale + SCREEN.x, at.y))
}

/// The entry of the portraits' column under the point `at` of its frame ([`column_point`]), of
/// `entries` shown (the hero's first): its 96 × 108 ring (`+0x250`/`+0x254`) or its 64 × 74
/// portrait (`+0x158`), both tested by `0x6D7B80` (docs/re/interface.md, "The portraits' column
/// (`cUI_Mercenary`)").
pub(crate) fn entry_under(at: Vec2, entries: usize) -> Option<usize> {
    (0..entries).find(|&k| {
        let step = Vec2::new(0.0, ENTRY_STEP * f32::from(u8::try_from(k).unwrap_or(0)));
        let ring = Rect::from_corners(RING_AT + step, RING_AT + step + RING_SIZE);
        let picture = Rect::from_corners(PORTRAIT_AT + step, PORTRAIT_AT + step + PORTRAIT_SIZE);
        ring.contains(at) || picture.contains(at)
    })
}

/// Whether the pointer is off the bar's and the portraits' areas, where the original's windows
/// take the mouse (`0x6E1BC0`: x 384 − 80n to 640 + 80n and y from 676 for `n` slots a side; the
/// belt's slots above it; the hero's portrait and ring, the followers' entries below, and the
/// points' "+" while it shows): a click there does not reach the world.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn off_the_bar(
    pointer: Res<Pointer>,
    ui_scale: Res<UiScale>,
    windows: Query<&Window>,
    (shown, entries, plus): (
        Option<Res<Shown>>,
        Option<Res<Entries>>,
        Option<Res<crate::points::Plus>>,
    ),
    (bars, images): (Query<(), With<BarRoot>>, Res<UiImages>),
) -> bool {
    let (Some(at), Ok(window), Some(shown)) = (pointer.0, windows.single(), shown) else {
        return true;
    };
    if bars.is_empty() {
        return true;
    }
    let scale = ui_scale.0.max(0.01);
    let width = window.width() / scale;
    let at = at / scale;
    // The bar's places are those of the original's screen centred along the window's width.
    let bar = Vec2::new(at.x - (width - SCREEN.x) / 2.0, at.y);
    let n = f32::from(u16::try_from(shown.0.max(1)).unwrap_or(1));
    let over_bar = bar.y >= BAR.min.y && bar.x >= 384.0 - 80.0 * n && bar.x <= 640.0 + 80.0 * n
        || belt_slot(bar).is_some();
    let column = Vec2::new(at.x - (width - COLUMN.width()), at.y);
    let followers = entries.map_or(0, |entries| entries.0.len());
    let below = ENTRY_STEP * f32::from(u8::try_from(followers).unwrap_or(0));
    let over_portrait = column.x >= 0.0 && column.y <= RING_AT.y + below + RING_SIZE.y + 24.0;
    let over_plus = plus.is_some_and(|plus| plus.shown)
        && crate::points::plus_rect(&images).contains(column + COLUMN.min);
    !(over_bar || over_portrait || over_plus)
}

/// The bar and the portrait's column.
pub struct BarPlugin;

impl Plugin for BarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiImages>()
            .init_resource::<CollectDown>()
            .init_resource::<ExperienceFlash>()
            .hold_clicks(off_the_bar)
            .add_systems(OnEnter(AppState::InGame), spawn)
            .add_systems(
                OnExit(AppState::InGame),
                |mut flash: ResMut<ExperienceFlash>, mut collect: ResMut<CollectDown>| {
                    *flash = ExperienceFlash::default();
                    *collect = CollectDown::default();
                },
            )
            .add_systems(
                Update,
                (
                    rebuild,
                    set_orbs,
                    turn,
                    fill,
                    experience_flash,
                    mount_pieces,
                    art_icon,
                    entries.after(crate::followers::keep_list),
                    entry_rings,
                    damage_icons,
                    let_up.run_if(crate::frame::ticked),
                    press,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<Shown>),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_holds_more_slots_as_the_hero_rises() {
        assert_eq!(slots(1), 1);
        assert_eq!(slots(2), 2);
        assert_eq!(slots(7), 2);
        assert_eq!(slots(8), 3);
        assert_eq!(slots(16), 4);
        assert_eq!(slots(29), 4);
        assert_eq!(slots(30), 5);
        assert_eq!(slots(200), 5);
    }

    #[test]
    fn a_buttons_image_is_pressed_while_its_window_shows() {
        assert_eq!(button_image(0, false), Some(87));
        assert_eq!(button_image(0, true), Some(88));
        assert_eq!(button_image(3, true), Some(94));
        assert_eq!(button_image(5, true), None);
        // Each image its own part of one texture, its index its left.
        let images = UiImages {
            images: (0..200_u16)
                .map(|index| {
                    (
                        u32::from(index),
                        UiImage {
                            id: u32::from(index),
                            texture: "gui".to_owned(),
                            rect: [index, 0, 1, 1],
                            turned: [false; 2],
                            anchors: [0; 4],
                        },
                    )
                })
                .collect(),
            files: HashMap::from([("gui".to_owned(), "gui.png".to_owned())]),
            rail_texels: None,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(images)
            .insert_resource(crate::inventory::Shown(true))
            .init_resource::<crate::quest_book::Book>()
            .add_systems(Update, press);
        let buttons: Vec<Entity> = (0..BUTTONS.len())
            .map(|button| {
                app.world_mut()
                    .spawn((BarButton(button), ImageNode::default()))
                    .id()
            })
            .collect();
        app.update();
        let left = |app: &App, button: usize| {
            app.world()
                .get::<ImageNode>(buttons[button])
                .and_then(|image| image.rect)
                .map(|rect| rect.min.x)
        };
        // The inventory shows: its button pressed; the others lit.
        assert_eq!(left(&app, 0), Some(88.0));
        assert_eq!(left(&app, 3), Some(93.0));
        assert_eq!(left(&app, 4), Some(134.0));
        // Closed, lit again.
        app.insert_resource(crate::inventory::Shown(false));
        app.update();
        assert_eq!(left(&app, 0), Some(87.0));
        // The Collect button held down by its click.
        app.insert_resource(CollectDown(Some(Duration::ZERO)));
        app.update();
        assert_eq!(left(&app, 4), Some(135.0));
    }

    #[test]
    fn the_collect_button_is_let_up_at_the_first_world_tick_150_ms_after_its_click() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ))
            .init_resource::<crate::frame::WorldTick>()
            .init_resource::<CollectDown>()
            .add_systems(Update, let_up.run_if(crate::frame::ticked));
        app.update();
        let now = app.world().resource::<Time<Real>>().elapsed();
        app.world_mut().resource_mut::<CollectDown>().press(now);
        let down = |app: &App| app.world().resource::<CollectDown>().0.is_some();
        let step = |app: &mut App, tick: bool| {
            let mut world = app.world_mut().resource_mut::<crate::frame::WorldTick>();
            if tick {
                world.gather(0.2);
            } else {
                world.stand();
            }
            app.update();
        };
        // 100 ms on, a tick: still down; 200 ms on, no tick: still down.
        step(&mut app, true);
        assert!(down(&app));
        step(&mut app, false);
        assert!(down(&app));
        // 300 ms on, the first tick past its time: up.
        step(&mut app, true);
        assert!(!down(&app));
    }

    #[test]
    fn a_sets_choice_changes_its_orbs_alone_and_the_rail_stays() {
        // Each image its own part of one texture, its index its left.
        let images = UiImages {
            images: (0..700_u16)
                .map(|index| {
                    (
                        u32::from(index),
                        UiImage {
                            id: u32::from(index),
                            texture: "gui".to_owned(),
                            rect: [index, 0, 1, 1],
                            turned: [false; 2],
                            anchors: [0; 4],
                        },
                    )
                })
                .collect(),
            files: HashMap::from([("gui".to_owned(), "gui.png".to_owned())]),
            rail_texels: None,
        };
        let mut experience = Experience::default();
        experience.0.level = 2;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .insert_resource(images)
            .insert_resource(experience)
            .insert_resource(Shown(0))
            .init_resource::<crate::sets::WeaponSets>()
            .add_systems(Update, (rebuild, set_orbs).chain());
        app.world_mut().spawn(BarRoot);
        app.update();
        let pieces = |app: &mut App| {
            let mut pieces: Vec<(Entity, Option<Rect>)> = app
                .world_mut()
                .query_filtered::<(Entity, &ImageNode), With<SlotPiece>>()
                .iter(app.world())
                .map(|(entity, image)| (entity, image.rect))
                .collect();
            pieces.sort_by_key(|&(entity, _)| entity);
            pieces
        };
        // The images of the sets' orbs and rings, by their sets.
        fn shown<C: Component>(app: &mut App, set: fn(&C) -> usize) -> Vec<(usize, Option<Rect>)> {
            let mut shown: Vec<(usize, Option<Rect>)> = app
                .world_mut()
                .query::<(&C, &ImageNode)>()
                .iter(app.world())
                .map(|(piece, image)| (set(piece), image.rect))
                .collect();
            shown.sort_by_key(|&(set, _)| set);
            shown
        }
        let part = |index: u16| Some(Rect::new(index.into(), 0.0, (index + 1).into(), 1.0));
        let orb = |orb: &SetOrb| orb.0;
        let ring = |ring: &SetRing| ring.0;
        assert_eq!(shown(&mut app, orb), [(0, part(515)), (1, part(635))]);
        assert_eq!(shown(&mut app, ring), [(0, part(103)), (1, part(102))]);
        let before = pieces(&mut app);
        app.world_mut()
            .resource_mut::<crate::sets::WeaponSets>()
            .selected = 1;
        app.update();
        assert_eq!(shown(&mut app, orb), [(0, part(635)), (1, part(515))]);
        assert_eq!(shown(&mut app, ring), [(0, part(102)), (1, part(103))]);
        // The rail's pieces and the art slots stay as they were, the same entities of the same
        // parts; only the sets' orbs and rings changed their images.
        let after = pieces(&mut app);
        assert_eq!(
            before.iter().map(|&(entity, _)| entity).collect::<Vec<_>>(),
            after.iter().map(|&(entity, _)| entity).collect::<Vec<_>>()
        );
        assert_eq!(
            before
                .iter()
                .zip(&after)
                .filter(|(before, after)| before.1 != after.1)
                .count(),
            4
        );
    }

    /// A table of twelve images, `parts` of their textures at their parts by their indices, the
    /// others a texel of "gui".
    fn table(parts: &[(u32, &str, [u16; 4])]) -> UiImages {
        let image = |id: u32, texture: &str, rect: [u16; 4]| UiImage {
            id,
            texture: texture.to_owned(),
            rect,
            turned: [false; 2],
            anchors: [0; 4],
        };
        let mut images: HashMap<u32, UiImage> = (0..12_u32)
            .map(|id| (id, image(id, "gui", [0, 0, 1, 1])))
            .collect();
        for &(index, texture, rect) in parts {
            images.insert(index, image(index, texture, rect));
        }
        let files = ["gui", "rail", "other"]
            .map(|name| (name.to_owned(), format!("{name}.png")))
            .into();
        UiImages {
            images,
            files,
            rail_texels: None,
        }
    }

    #[test]
    fn ui_images_resolves_non_contiguous_ids() {
        let images = UiImages::for_test_entries(&[(42, [10, 20, 30, 40], [false, false])]);
        assert!(images.pixels(0).is_none());
        assert_eq!(images.pixels(42), Some(("gui.png", [10, 20, 30, 40])));
    }

    #[test]
    fn the_rail_is_laid_in_the_originals_order() {
        let images = table(&[
            (5, "rail", [0, 56, 103, 20]),
            (6, "rail", [0, 76, 100, 18]),
            (7, "rail", [0, 94, 100, 17]),
            (8, "rail", [0, 111, 105, 20]),
            (9, "rail", [0, 131, 100, 19]),
            (10, "rail", [0, 150, 100, 19]),
        ]);
        let laid = |n: f32| rail_pieces(&images, n, &mut Rng::of(0, 0, 1087));
        // The middle pieces by the first of their two, and their places along.
        let along = |pieces: &[(u32, Vec2)]| {
            pieces
                .iter()
                .map(|&(index, at)| {
                    (
                        if matches!(index, 7 | 10) {
                            index - 1
                        } else {
                            index
                        },
                        at.x,
                    )
                })
                .collect::<Vec<_>>()
        };
        // One slot a side: no left middle piece, and one right at x 570 (docs/re/interface.md).
        assert_eq!(along(&laid(1.0)), [(5, 296.0), (8, 634.0), (9, 570.0)]);
        // The ends first on each side, the right's middle pieces leftwards from 64 before it.
        assert_eq!(
            along(&laid(2.0)),
            [(5, 230.0), (6, 333.0), (8, 698.0), (9, 634.0), (9, 534.0)]
        );
        // Every piece's bottom on the screen's row 767, its tube on the rows of the others.
        for n in 1..=5_u8 {
            for (index, at) in laid(f32::from(n)) {
                assert!((at.y + images.size(index).y - 767.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn the_rails_pieces_are_composed_texel_to_texel_each_over_those_before() {
        // A texture of two red texels, then a transparent one and a blue one.
        let texels = texture::Rgba {
            width: 4,
            height: 1,
            pixels: [[255, 0, 0, 255], [255, 0, 0, 255], [0; 4], [0, 0, 255, 255]].concat(),
        };
        let images = table(&[
            (5, "rail", [0, 0, 2, 1]),
            (6, "rail", [2, 0, 2, 1]),
            (8, "other", [0, 0, 1, 1]),
        ]);
        let red = [255, 0, 0, 255];
        let blue = [0, 0, 255, 255];
        // The second piece's transparent texel over the first's red leaves it.
        let (rect, rail) = compose(
            &images,
            &texels,
            &[(5, Vec2::new(10.0, 747.0)), (6, Vec2::new(11.0, 747.0))],
        )
        .unwrap();
        assert_eq!(rect, Rect::new(10.0, 747.0, 13.0, 748.0));
        assert_eq!((rail.width, rail.height), (3, 1));
        assert_eq!(rail.pixels, [red, red, blue].concat());
        // A later piece covers an earlier one where its texels are opaque.
        let (_, rail) = compose(
            &images,
            &texels,
            &[(6, Vec2::new(11.0, 747.0)), (5, Vec2::new(11.0, 747.0))],
        )
        .unwrap();
        assert_eq!(rail.pixels, [red, red].concat());
        // A piece one row lower makes the rail taller, transparent where nothing lies.
        let (rect, rail) = compose(
            &images,
            &texels,
            &[(5, Vec2::new(10.0, 747.0)), (5, Vec2::new(12.0, 748.0))],
        )
        .unwrap();
        assert_eq!(rect, Rect::new(10.0, 747.0, 14.0, 749.0));
        assert_eq!(
            rail.pixels,
            [red, red, [0; 4], [0; 4], [0; 4], [0; 4], red, red].concat()
        );
        // A piece of another texture, or a part off the texture, is not composed.
        assert!(compose(&images, &texels, &[(5, Vec2::ZERO), (8, Vec2::ZERO)]).is_none());
        let off = table(&[(5, "rail", [3, 0, 2, 1])]);
        assert!(compose(&off, &texels, &[(5, Vec2::ZERO)]).is_none());
    }

    #[test]
    fn the_ring_is_grey_above_its_share() {
        assert!((grey_rows(1.0) - CLASP).abs() < 1e-6);
        assert!((grey_rows(0.0) - RING_SIZE.y).abs() < 1e-6);
        // 60 of 214: ⌊97 · 154/214 + 11⌋ = 80.
        assert!((grey_rows(ratio(60, 214)) - 80.0).abs() < 1e-6);
    }

    #[test]
    fn a_share_is_a_part_over_its_whole() {
        assert!((ratio(1, 4) - 0.25).abs() < 1e-6);
        assert!((ratio(5, 4) - 1.0).abs() < 1e-6);
        assert!((ratio(1_000_000, 4_000_000) - 0.25).abs() < 1e-3);
    }

    #[test]
    fn weapon_set_damage_icons_draw_over_slot_rings_and_weapon_models() {
        let mut experience = Experience::default();
        experience.0.level = 2;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .insert_resource(UiImages::for_test_with_sonar())
            .init_resource::<Portraits>()
            .insert_resource(experience)
            .insert_resource(Shown(0))
            .init_resource::<crate::sets::WeaponSets>()
            .add_systems(Startup, (spawn, rebuild).chain());
        app.update();

        let world = app.world_mut();
        let icons: Vec<i32> = world
            .query_filtered::<&ZIndex, With<DamageIcon>>()
            .iter(world)
            .map(|z| z.0)
            .collect();
        let rings: Vec<i32> = world
            .query_filtered::<&ZIndex, With<SetRing>>()
            .iter(world)
            .map(|z| z.0)
            .collect();
        assert!(!icons.is_empty());
        assert!(!rings.is_empty());
        let max_ring = rings.into_iter().max().unwrap();
        for z in icons {
            assert!(
                z > max_ring && z > MODELS_Z,
                "DamageIcon ZIndex({z}) must sit above SetRing ({max_ring}) and MODELS_Z ({MODELS_Z})"
            );
        }
    }

    #[test]
    fn experience_gain_flashes_bar_glow_fading_from_1_over_1_second() {
        assert_eq!(ExperienceFlash::alpha(1.0), Some(12.0 / 255.0));
        assert_eq!(ExperienceFlash::alpha(0.5), Some(6.0 / 255.0));
        assert_eq!(ExperienceFlash::alpha(0.0), None);

        let mut experience = Experience::default();
        experience.0.points = 100;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<crate::low_health::Glow>()
            .insert_resource(UiImages::for_test_entry(
                usize::try_from(EXPERIENCE_FRAME.0).unwrap(),
                [73, 10],
            ))
            .init_resource::<Portraits>()
            .insert_resource(experience)
            .init_resource::<ExperienceFlash>()
            .add_systems(Startup, spawn)
            .add_systems(Update, experience_flash);

        // Initial spawn with existing points does not flash.
        app.update();
        let glow_vis = |app: &mut App| -> Visibility {
            *app.world_mut()
                .query_filtered::<&Visibility, With<ExperienceGlow>>()
                .single(app.world())
                .unwrap()
        };
        assert_eq!(glow_vis(&mut app), Visibility::Hidden);

        // Gaining experience triggers the glow, fading over 1 second.
        app.world_mut().resource_mut::<Experience>().0.points = 150;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(0.4),
        ));
        app.update();
        assert_eq!(glow_vis(&mut app), Visibility::Inherited);
        assert!((app.world().resource::<ExperienceFlash>().remaining - 0.6).abs() < 1e-4);

        // Past 1 second total, the glow hides again.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(0.7),
        ));
        app.update();
        assert_eq!(app.world().resource::<ExperienceFlash>().remaining, 0.0);
        app.update();
        assert_eq!(glow_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn mount_pieces_hides_horse_button_and_bar_when_owned_entity_is_despawned() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(UiImages::for_test_entry(
            usize::try_from(MOUNT_FILL.0).unwrap(),
            [72, 10],
        ));
        let horse = world
            .spawn(Health {
                current: 50,
                most: 100,
                level: 1,
            })
            .id();
        world.insert_resource(crate::riding::Owned(Some(horse)));
        let button = world.spawn((HorsePiece, Visibility::Hidden)).id();
        let fill = world
            .spawn((
                MountFill,
                Visibility::Hidden,
                ImageNode::default(),
                Node::default(),
            ))
            .id();
        // Living (or dead-but-present) owned horse shows the button and fill.
        world.run_system_once(mount_pieces).unwrap();
        assert_eq!(
            world.get::<Visibility>(button),
            Some(&Visibility::Inherited)
        );
        assert_eq!(world.get::<Visibility>(fill), Some(&Visibility::Inherited));
        // Once the owned entity is despawned, both hide even if `Owned` still holds its id.
        world.despawn(horse);
        world.run_system_once(mount_pieces).unwrap();
        assert_eq!(world.get::<Visibility>(button), Some(&Visibility::Hidden));
        assert_eq!(world.get::<Visibility>(fill), Some(&Visibility::Hidden));
    }

    #[test]
    fn mount_pieces_reads_mount_fill_width_from_ui_images() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        // Custom width 108 (not hardcoded 72) at 50% health -> 54 px.
        world.insert_resource(UiImages::for_test_entry(
            usize::try_from(MOUNT_FILL.0).unwrap(),
            [108, 15],
        ));
        let horse = world
            .spawn(Health {
                current: 50,
                most: 100,
                level: 1,
            })
            .id();
        world.insert_resource(crate::riding::Owned(Some(horse)));
        let fill = world
            .spawn((
                MountFill,
                Visibility::Hidden,
                ImageNode::default(),
                Node::default(),
            ))
            .id();
        world.run_system_once(mount_pieces).unwrap();
        assert_eq!(world.get::<Node>(fill).unwrap().width, Val::Px(54.0));
        assert_eq!(
            world.get::<ImageNode>(fill).unwrap().rect,
            Some(Rect::new(0.0, 0.0, 54.0, 15.0))
        );
    }
}
