//! The talks (#1028; docs/re/netscript.md, "Dialogues"): a left click on a creature of a dialogue
//! stops the hero where it stands within 1.5 times their reach, else sends it within the reach
//! (#1636); there the creature stops, both turn to each other and the creature plays its talk;
//! its function `Dialog:<name>` runs (`scripts::speak`), and a window at the screen's middle
//! shows the creature's portrait, name, texts and buttons, laid out and framed as the original's
//! `cUI_Tooltip` (#1458). A button closes it, ends the talk and runs
//! its function (`scripts::answer`); without buttons Enter or a click closes it; the talk ends too
//! where the hero stands farther than 1,500 from the creature. Its voice-over ends as it closes.
//! The world runs on meanwhile, the hero's clicks on it held back while the window shows, as the
//! original's hero in its talk acts on none (seen, #2877; docs/re/netscript.md, "The talk's own
//! end, and the world meanwhile"), and Esc's menu and P's pause go on over the window.
//!
//! In a dialogue's place a townsperson of the Underworld's regions without one says a generic
//! line in the window of `Dialog:NPC_UW_DLG` ([`Lines`], `opensacred_rules::quests::
//! underworld_line`, #2887), and a talk opens the smith's, the merchant's or the combat master's
//! window for such a creature without a dialogue, and the horse window for a horse trader or a
//! stable's horse ([`Speech`], [`speech_of`]). The scripts begin talks too ([`popups`]: the hero's own of
//! a `Popup`, and one with the creature of an `NPC_TalkTo`), show their `InfoPlayer`s' texts as
//! lines ([`notices`], #1033) and play their `PlaySound`s outside a window ([`lines()`], #1826).
//! The module also reads the creatures' portraits ([`Portraits`], #1032) and carries out the
//! commands `talk` and `answer` ([`talk_to`], [`answer_json()`]).

use bevy::picking::Pickable;
use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::text::{FontSize, LineHeight};
use bevy_kira_audio::prelude::{Audio, AudioChannel};
use opensacred_rules::minds;

use crate::ai::Mind;
use crate::attack::{self, Aim};
use crate::bar::UiImages;
use crate::events::{PlayNoted, Played};
use crate::fight::Health;
use crate::fixed_step::LoadTracked as _;
use crate::frame::{Control, HoldsControl, Playing, Step, Unpaused};
use crate::game::{AppState, FONT};
use crate::hero::{self, Body, Size};
use crate::lines::Texts;
use crate::npcs::{Corpse, Dies, Npcs, ScriptName, Still, Strikes, Talk, Talks, Trades, Walk};
use crate::scripts::{self, SHOWN};
use crate::sfx::PlayMiles;
use crate::sfx::Sfx;
use crate::voices;

/// Within how many times the two creatures' reach the talk opens at once (`0x529C60`).
const OPENS_WITHIN: f32 = 1.5;
/// How far apart the hero and the creature end their talk (`0x5370B0`).
const ENDS_BEYOND: f32 = 1_500.0;
/// Margin beyond melee reach within which a living hostile refuses a talk or trader click
/// (`0x53A170`; docs/re/netscript.md, "The talk's start").
const HOSTILE_MARGIN: f32 = 15.0;
/// How far the creature moves from where the hero walks before the hero heads for it again, and
/// how many times the hero stops short of it before it gives the talk up.
const MOVED: f32 = 50.0;
const STOPS: u8 = 3;
/// The sides of the creatures that a type's dialogue of `SetRgnDialog` speaks for (`0x549920`),
/// and the bits of their flags word, one of which they need, and the one they must lack.
const REGION_SIDES: [u8; 6] = [3, 7, 8, 12, 14, 15];
const REGION_FLAGS: u32 = 0x1006_DCF8;
const NOT_REGION: u32 = 0x4_0000;
/// The dialogue whose function shows a townsperson's generic line, its first text replaced by the
/// line (`0x549920`: the talk 54,321 of the add-on's trees).
const GENERIC: &str = "NPC_UW_DLG";
/// The record of the dice of a creature's generic line, by which its own seed makes them, as the
/// original seeds its `rand()` with the creature's id at each query.
const GENERIC_ROLL: usize = 0x5499;

/// The name's colour (`0xFFFFFF80`), the texts', a button's and one under the cursor, and the
/// window's ground, black at 160/255 (read off the original's frames, #1458), each in the frame's
/// sRGB values (`hud`; #1467).
const NAME: Color = Color::linear_rgb(1.0, 1.0, 128.0 / 255.0);
const WORDS: Color = Color::WHITE;
const BUTTON: Color = Color::linear_rgb(0.0, 1.0, 0.0);
const BUTTON_LIT: Color = Color::linear_rgb(1.0, 1.0, 0.0);
const PANEL: Color = Color::linear_rgba(0.0, 0.0, 0.0, 160.0 / 255.0);
/// The window's measures in the original's pixels (`cUI_Tooltip`'s layout, `0x6E7AF0`): its
/// width, a portrait's room beside the text past the portrait's own width, the portrait's inset
/// from the corner, the text's width (the window's less 16) and its inset, a line, and the room
/// a line takes at the text's foot and at the buttons' row (#1458).
const WIDTH: f32 = 640.0;
const BESIDE_PORTRAIT: f32 = 16.0;
const PORTRAIT_IN: f32 = 8.0;
const TEXT_WIDTH: f32 = 624.0;
const TEXT_IN: f32 = 4.0;
const LINE: f32 = 25.0;
const FOOT: f32 = 4.0;
/// How far below its line's top the original sets a line's letters past where Bevy sets them.
const DROP: f32 = 4.0;
/// As far for the buttons' labels in their row: measured on the maintainer's frames of the
/// original at 3,840 × 2,160 (#2419), the labels' tops 1,375 pixels below the window's top edge
/// where the texts' drop put them 3 lower.
const BUTTON_DROP: f32 = 3.0;
/// The room below a row of buttons past its line and 4 (`0x6E7AF0`): measured on frames of the
/// original at 3,840 × 2,160, whose window ends 2 interface units lower below its buttons than
/// lines of 25 put it (both texts and buttons share the same font, `0x6E7BAD`, `0x6E7C5C`).
/// Without it the labels' feet reached the frame's edge.
const BUTTON_FOOT: f32 = 2.0;
/// Horizontal gap per button counted in `cUI_Tooltip`'s multi-row wrap (`0x6E7AF0`, `0x6E6D20`).
const BUTTON_GAP: f32 = 32.0;
/// The size of the window's font, AntiquaSSK, at which a long line is as wide as the original's
/// (docs/decisions/interface.md, "Wrapped lines by Bevy's glyphs", "Texts placed by Bevy's
/// layout"): its hinted glyphs of whole pixels make a line of narrow ones wider, so that such a
/// line may take a word more here.
const FONT_SIZE: f32 = 23.7;
/// The frame about the window, its `UI_STATIC_BORDER`s: the interface's images of an edge
/// across, an edge down and a corner (`0x9ECEB0`'s 21, 34 and 55), each edge stretched along
/// its side, the corner as it is at the top right and turned about for the others.
const EDGE_ACROSS: u32 = 21;
const EDGE_DOWN: u32 = 34;
const CORNER: u32 = 55;
/// The modes of an `InfoPlayer` that show its text (`0x4AE350`): 0 and 1, 2 with the music
/// `0x1B61` once, which has no file, [`CLICKS`], and [`scripts::COUNT_MODE`] for silent
/// `SetOnKill` and `SetOnCollect` count notices (`0x4AA630`, `0x4AAAE0`).
const SHOWS: [i32; 5] = [0, 1, 2, 3, scripts::COUNT_MODE];
/// The mode of an `InfoPlayer` that plays `UI_CLICK01` (7000) in the middle with its text or
/// without, as the add-on's side quest 7618 asks for (#2891; docs/decisions/interface.md,
/// "InfoPlayer mode 3 shown as an info line").
const CLICKS: i32 = 3;

/// What a talk opens (`0x52AB70`): the creature's dialogue by its function's name, or, for a
/// trader without one (its number below 1 or above 200,000), a smith's, a merchant's or a combat
/// master's window.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Speech {
    Dialogue(String),
    /// A townsperson's generic line of the Underworld, in the window of [`GENERIC`] (#2887).
    Line(String),
    Smith,
    Merchant,
    Master,
    /// The horse window of a stable's horse or a horse trader (`0x529930`, #2300).
    Horses,
}

impl std::fmt::Display for Speech {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dialogue(dialogue) => f.write_str(dialogue),
            Self::Line(line) => write!(f, "the generic line {line}"),
            Self::Smith => f.write_str("the smith's window"),
            Self::Merchant => f.write_str("the merchant's window"),
            Self::Horses => f.write_str("the horse window"),
            Self::Master => f.write_str("the combat master's window"),
        }
    }
}

/// What the creature of `talk`, `mind` and `trades` opens as the hero speaks to it, of `npcs`:
/// its dialogue ([`dialogue_of`]), else a townsperson's generic `line` where the Underworld gives
/// it one ([`Lines::line`]), else the smith's window where it is a smith (`+0x200` bit
/// `0x1000`, `quests::SMITH`, #1662), else the merchant's window where it is a merchant (bit
/// `0x2000`, `quests::MERCHANT`, #1618), else the master's window where it is a combat master
/// (bit `0x4000`, `quests::WIZARD`); a horse trader's talk stamp (`quests::TRADER`, 180,000)
/// opens the horse window before any dialogue (`0x52BA16`, #2300).
pub(crate) fn speech_of(
    (talk, mind, trades): (Option<&Talk>, &Mind, Option<&Trades>),
    npcs: Option<&Npcs>,
    line: impl FnOnce() -> Option<String>,
) -> Option<Speech> {
    if trades.is_some_and(|trades| trades.0 & opensacred_rules::quests::TRADER != 0) {
        return Some(Speech::Horses);
    }
    dialogue_of(talk, mind, npcs)
        .map(Speech::Dialogue)
        .or_else(|| generic(talk, mind).then(line).flatten().map(Speech::Line))
        .or_else(|| {
            let trades = trades.map_or(0, |trades| trades.0);
            if trades & opensacred_rules::quests::SMITH != 0 {
                Some(Speech::Smith)
            } else if trades & opensacred_rules::quests::MERCHANT != 0 {
                Some(Speech::Merchant)
            } else if trades & opensacred_rules::quests::WIZARD != 0 {
                Some(Speech::Master)
            } else {
                None
            }
        })
}

/// The hero speaking to `creature`, of `dialogue`: going to it until the talk opens.
#[derive(Component, Clone, Debug)]
pub struct Talking {
    creature: Entity,
    dialogue: Speech,
    open: bool,
    /// Whether the hero walks to the creature until within their reach, having stood farther than
    /// 1.5 times it as the talk began; unknown until then.
    walks: Option<bool>,
    /// How many times the hero has stopped short of the creature.
    stops: u8,
    /// Whether the world's first tick since the talk opened is still to pass, the creature
    /// talked to holding the original's AI state 10 through that tick alone.
    first: bool,
}

impl Talking {
    /// The creature the hero talks with, once the talk has opened: the original's creature in the
    /// AI's state 10 toward the hero from the event `0x10C` that the hero's talk posts it
    /// (`0x52E590`; docs/re/netscript.md, "Dialogues").
    pub(crate) fn listener(&self) -> Option<Entity> {
        self.open.then_some(self.creature)
    }

    /// Whether this talk is the hero's own stamped `Popup` dialogue (`+0x245 > 0`, `0x5498F0`),
    /// open with `creature == hero`; a click talk with an NPC stamps nothing on the hero
    /// (docs/re/movement.md, "The objects in the way").
    pub(crate) fn is_hero_popup(&self, hero: Entity) -> bool {
        self.open && self.creature == hero
    }

    /// The creature the hero talks with in its talk's first tick, the AI's state 10 and the
    /// action 7, from the next tick its AI's state 0 with `+0x200` bit `0x10` while the dialogue
    /// stands ([`listen`]; docs/re/netscript.md, "The talk's start").
    pub(crate) fn first_listener(&self) -> Option<Entity> {
        self.listener().filter(|_| self.first)
    }

    /// Its first tick passes ([`Self::first_listener`]).
    pub(crate) fn first_ends(&mut self) {
        self.first = false;
    }

    /// A talk with `creature` at a merchant, open where `open`, in its first tick.
    #[cfg(test)]
    pub(crate) fn with(creature: Entity, open: bool) -> Self {
        Self {
            creature,
            dialogue: Speech::Merchant,
            open,
            walks: None,
            stops: 0,
            first: open,
        }
    }
}

/// The hero's walk to talk as a save keeps it (#3763): the creature by its name and what it is
/// to say; a talk whose window is open is no save's, which the window refuses (`saves::allowed`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedTalking {
    #[serde(with = "crate::names::required")]
    creature: Entity,
    dialogue: Speech,
    walks: Option<bool>,
    stops: u8,
}

impl bevy::ecs::entity::MapEntities for SavedTalking {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.creature = mapper.get_mapped(self.creature);
    }
}

impl crate::doings::Saves for Talking {
    type Saved = SavedTalking;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedTalking> {
        (!self.open).then(|| SavedTalking {
            creature: self.creature,
            dialogue: self.dialogue.clone(),
            walks: self.walks,
            stops: self.stops,
        })
    }

    fn again(saved: SavedTalking, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            creature: crate::names::found(Some(saved.creature))?,
            dialogue: saved.dialogue,
            open: false,
            walks: saved.walks,
            stops: saved.stops,
            first: false,
        })
    }
}
/// The creatures' portraits of the dialogues' window (#1032): the table of `tables/portraits.ron`
/// and its textures' files by their names; none without the table (assets converted before it).
#[derive(Resource, Default)]
pub struct Portraits {
    table: Option<opensacred_data::tables::Portraits>,
    files: std::collections::HashMap<String, String>,
}

impl Portraits {
    /// Reads `tables/portraits.ron` through `tables` and finds its textures under `assets`.
    pub fn read(tables: &crate::tables::Tables, assets: &std::path::Path) -> anyhow::Result<Self> {
        let Some(table) = tables.portraits()? else {
            return Ok(Self::default());
        };
        let table = table.clone();
        let mut names: Vec<&str> = table
            .creatures
            .iter()
            .map(|c| c.portrait.texture.as_str())
            .chain([table.default.texture.as_str()])
            .collect();
        names.sort_unstable();
        names.dedup();
        let found = crate::hud::find_textures(assets, &names);
        let files = names
            .into_iter()
            .zip(found)
            .filter_map(|(name, file)| Some((name.to_owned(), file?)))
            .collect();
        Ok(Self {
            table: Some(table),
            files,
        })
    }

    /// The texture's file of the creature type `creature`'s portrait, and its part: its left,
    /// top, width and height.
    pub(crate) fn of(&self, creature: u32) -> Option<(&str, [u16; 4])> {
        let portrait = self.table.as_ref()?.of(creature);
        Some((self.files.get(&portrait.texture)?.as_str(), portrait.rect))
    }

    /// The interface's image of the creature type `creature` in the portraits' column
    /// (`0x435D30`, #1465), none for a type without one or without the table's column (assets
    /// converted before it).
    pub(crate) fn column(&self, creature: u32) -> Option<u32> {
        self.table.as_ref()?.column_image(creature)
    }
}

/// A text's runs of words, each with its colour ([`painted`]).
type Runs = [(String, Color)];

/// A portrait in the window: its texture, and its part, its left, top, width and height.
type Portrait = (Handle<Image>, [u16; 4]);

/// The dialogue's window while it shows: its root, the creature, whether the creature was already
/// dead when the talk opened, and its buttons' functions.
#[derive(Resource, Clone, Debug)]
pub struct Shown {
    root: Entity,
    creature: Entity,
    /// Whether `creature` already carried [`Dies`] when the window opened: a living creature that
    /// dies mid-talk closes the window, while a corpse talk stays open while [`Corpse`] holds.
    corpse: bool,
    functions: Vec<String>,
    /// Its name and texts, and its buttons' labels, which the command `answer` tells.
    text: String,
    labels: Vec<String>,
}

impl Shown {
    /// Whether this dialogue window has at least one clickable button (`0x6E7870`, `0x17EA2E4`:
    /// blocks `M` from opening the world map, while buttonless tooltips do not; docs/re/maps.md,
    /// "The window").
    pub(crate) fn has_buttons(&self) -> bool {
        !self.functions.is_empty()
    }
}

#[cfg(test)]
impl Shown {
    /// A window of no buttons and no text with the creature `creature`, for the tests of what
    /// its showing holds back.
    pub(crate) fn of(creature: Entity) -> Self {
        Shown {
            root: Entity::PLACEHOLDER,
            creature,
            corpse: false,
            functions: Vec::new(),
            text: String::new(),
            labels: Vec::new(),
        }
    }

    /// A window with root entity `root`, for tests checking `veil` visibility toggling.
    pub(crate) fn with_root(root: Entity) -> Self {
        Shown {
            root,
            ..Self::of(Entity::PLACEHOLDER)
        }
    }

    /// A window with one button and the creature `creature`, for tests of buttoned-dialogue
    /// guards such as `M` on the world map.
    pub(crate) fn with_buttons(creature: Entity) -> Self {
        Shown {
            functions: vec![String::from("Button")],
            ..Self::of(creature)
        }
    }

    /// A window with explicit `text` and `(label, function)` button pairs, for command tests.
    pub(crate) fn for_test(text: &str, buttons: &[(&str, &str)]) -> Self {
        Shown {
            text: text.to_owned(),
            labels: buttons
                .iter()
                .map(|(label, _)| (*label).to_owned())
                .collect(),
            functions: buttons
                .iter()
                .map(|(_, function)| (*function).to_owned())
                .collect(),
            ..Self::of(Entity::PLACEHOLDER)
        }
    }
}

/// The dialogue a creature speaks, its own (`+0x245`, [`Talk`]) or, without one, its type's of
/// `SetRgnDialog` where it is of the townsfolk's sides and flags and hostile neither way
/// (`0x549920`); found anew at each query.
pub(crate) fn dialogue_of(talk: Option<&Talk>, mind: &Mind, npcs: Option<&Npcs>) -> Option<String> {
    let region = |creature| npcs?.region_talk(creature).map(str::to_owned);
    dialogue_by(talk, mind, region)
}

/// [`dialogue_of`], its type's dialogue of `SetRgnDialog` by `region`.
fn dialogue_by(
    talk: Option<&Talk>,
    mind: &Mind,
    region: impl FnOnce(u32) -> Option<String>,
) -> Option<String> {
    if let Some(talk) = talk {
        return Some(talk.0.clone());
    }
    townsfolk(mind).then(|| region(mind.creature)).flatten()
}

/// Whether the creature of `mind` is of the townsfolk's sides and flags and hostile neither way,
/// for whom a type's dialogue and a generic line speak (`0x549920`).
fn townsfolk(mind: &Mind) -> bool {
    REGION_SIDES.contains(&mind.side)
        && mind.flags & REGION_FLAGS != 0
        && mind.flags & NOT_REGION == 0
        && !mind.hostile()
}

/// Whether the creature of `talk` and `mind` may say a generic line: a townsperson of no dialogue
/// of its own (`0x549920`).
pub(crate) fn generic(talk: Option<&Talk>, mind: &Mind) -> bool {
    talk.is_none() && townsfolk(mind)
}

/// The regions' atmospheres, of the scripts' variables `atmo_rg<n>` (the interpreter's
/// `+0x7750`, where the original's inverted `_strnicmp(name, "atmo_rg", 7)` at `0x49CAB8` also
/// lets `Addon/NetScript`'s `eisrune61` touch slot 61; docs/decisions/sound.md, "Underworld
/// atmospheres keep to atmo_rg alone"), by which the generic lines go (#2887); copied from the
/// scripts at each frame. No tree names `atmo_rg<n>` (the add-on's keep theirs in `atmos_rg<n>`),
/// so they stand at 0.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct Atmospheres(Vec<i32>);

impl Atmospheres {
    /// The atmosphere of the region `region`.
    fn of(&self, region: u16) -> i32 {
        self.0.get(usize::from(region)).copied().unwrap_or(0)
    }
}

/// Copies the regions' atmospheres from the scripts' variables.
fn atmospheres(live: Option<Res<scripts::ScriptState>>, mut atmospheres: ResMut<Atmospheres>) {
    let Some(live) = live else {
        return;
    };
    let values = (0..=*opensacred_rules::quests::UNDERWORLD.end())
        .map(|region| live.variable(&format!("atmo_rg{region}")))
        .collect();
    atmospheres.set_if_neq(Atmospheres(values));
}

/// The generic line that a townsperson of the kind `kind` standing at `at` says, its dice seeded
/// by `seed` (`opensacred_rules::quests::underworld_line`): the region of its sector's area
/// (`0x602290`), the regions' atmospheres.
pub(crate) fn generic_line(
    (kind, at, seed): (u32, Vec3, u32),
    streamer: &crate::sectors::Streamer,
    atmospheres: &Atmospheres,
) -> Option<String> {
    let sector = crate::music::sector_of(at.x, at.z);
    let region = opensacred_rules::quests::region(streamer.area(sector)?);
    let mut dice = opensacred_rules::spawning::Rng::of(seed, 0, GENERIC_ROLL);
    opensacred_rules::quests::underworld_line(
        kind,
        region,
        |region| atmospheres.of(region),
        &mut dice,
    )
}

/// What the generic lines of the creatures take: the sectors' areas, the regions' atmospheres,
/// and the creatures' places and placements, by which their dice are seeded.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Lines<'w, 's> {
    streamer: Option<Res<'w, crate::sectors::Streamer>>,
    atmospheres: Res<'w, Atmospheres>,
    places: Query<
        'w,
        's,
        (
            &'static GlobalTransform,
            Option<&'static crate::npcs::PlacementIndex>,
        ),
    >,
}

impl Lines<'_, '_> {
    /// The generic line that the creature `entity` of `mind` says ([`generic_line`]), its dice
    /// seeded by its placement, else its entity, so that it says the same while the atmospheres
    /// stand, as the original's seeded by its id.
    pub(crate) fn line(&self, entity: Entity, mind: &Mind) -> Option<String> {
        let (at, placement) = self.places.get(entity).ok()?;
        let seed = placement.map_or(entity.index_u32(), |placement| {
            u32::try_from(placement.0).unwrap_or(u32::MAX)
        });
        generic_line(
            (mind.creature, at.translation(), seed),
            self.streamer.as_deref()?,
            &self.atmospheres,
        )
    }
}

/// On a press of the left button, the creature of a dialogue that the cursor picks
/// (`under_cursor`) becomes the hero's to speak to, the hero walking to it (`0x53A170`;
/// docs/re/netscript.md, "The talk's start"): one alive, or a dead one whose body its dialogue
/// holds ([`corpse_speech`]); any other press ends a talk not open yet. Where a living hostile
/// stands within melee reach plus [`HOSTILE_MARGIN`] of the hero, the talk or trader click is
/// refused and the hero stays idle.
/// A [`crate::hero::Deaf`] hero loses the press, its last order kept.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their \
              filters"
)]
pub(crate) fn pick(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, under): (
        Res<crate::hud::Pointer>,
        Res<crate::under_cursor::UnderCursor>,
    ),
    mut aim: ResMut<Aim>,
    (npcs, lines): (Option<Res<Npcs>>, Lines),
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &Mind,
            &Health,
            Option<&Talk>,
            Option<&Trades>,
            (
                Option<&crate::crowd::InTheWay>,
                Has<crate::stables::Stabled>,
                Has<crate::riding::Ridden>,
            ),
        ),
        Without<Dies>,
    >,
    corpses: Query<(Entity, &GlobalTransform, &Talk, &Corpse), With<Dies>>,
    mut heroes: Query<
        (
            Entity,
            &GlobalTransform,
            &mut Body,
            Option<&Talking>,
            Option<&Size>,
            Option<&crate::riding::Seat>,
        ),
        Without<crate::hero::Deaf>,
    >,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    for (hero, _, _, talking, _, _) in &heroes {
        if talking.is_some_and(|talking| !talking.open) {
            commands.entity(hero).remove::<Talking>();
        }
    }
    if pointer.0.is_none() {
        return;
    }
    let under = under.0;
    let living = under.and_then(|entity| {
        let (_, at, mind, health, talk, trades, (way, stabled, ridden)) =
            creatures.get(entity).ok()?;
        if health.current == 0 {
            return None;
        }
        // A stable's horse's talk stamp opens the horse window (#2300), except while ridden
        // (`0x529930`).
        let dialogue = if stabled {
            if ridden {
                return None;
            }
            Speech::Horses
        } else {
            let speech = speech_of((talk, mind, trades), npcs.as_deref(), || {
                lines.line(entity, mind)
            })?;
            if ridden && matches!(speech, Speech::Horses) {
                return None;
            }
            speech
        };
        Some((
            entity,
            (at.translation(), way.and_then(|way| way.level)),
            dialogue,
        ))
    });
    let dead = || {
        let (entity, at, talk, corpse) = corpses.get(under?).ok()?;
        Some((
            entity,
            (at.translation(), corpse.level),
            corpse_speech(talk),
        ))
    };
    let Some((creature, (at, level), dialogue)) = living.or_else(dead) else {
        return;
    };
    aim.0 = true;
    for (hero, hero_at, mut body, _, size, seat) in &mut heroes {
        // `0x529930` refuses opening the horse window while the hero is mounted.
        if matches!(dialogue, Speech::Horses) && seat.is_some_and(|seat| seat.ridden().is_some()) {
            continue;
        }
        let hero_size = size.map_or(minds::SIZE, |size| size.0);
        let threatened = creatures.iter().any(|(_, hostile_at, mind, health, ..)| {
            health.current > 0
                && mind.hostile()
                && (hostile_at.translation() - hero_at.translation())
                    .xz()
                    .length()
                    <= minds::reach_f32(hero_size, mind.size()) + HOSTILE_MARGIN
        });
        if threatened {
            debug!("talk: hostile within reach refuses talk to {creature}");
            body.halt();
            continue;
        }
        debug!("talk: the hero goes to speak to {creature} ({dialogue})");
        body.send_onto(at, level);
        // The strike goes with its attack: `attack::engage`, which alone ends it, takes only a
        // hero that attacks (#1215).
        commands
            .entity(hero)
            .remove::<(attack::Attack, attack::Striking)>()
            .insert(Talking {
                creature,
                dialogue: dialogue.clone(),
                open: false,
                walks: None,
                stops: 0,
                first: false,
            });
    }
}

/// What a dead creature of the dialogue `talk` opens as the hero speaks to it: its dialogue. Its
/// body lies on while it holds one (the dying action's hold, `0x53ECA0`'s lying step, of a
/// dialogue `+0x245` from 1 to 59,999), a click on it sends the hero to it as to a living one's
/// (`0x6178B2`, the order 7), and a script's dialogue given at its death speaks there: Wilbur's of
/// quest 45, `DlgWillbur45`, which starts quest 51 (#2444).
fn corpse_speech(talk: &Talk) -> Speech {
    Speech::Dialogue(talk.0.clone())
}

/// Whether the talk opens with the hero `distance` from the creature, `reach` their reach, as the
/// first step of the hero's AI's state 10 decides (`0x529C60`; docs/decisions/netscript.md,
/// "Blocked approach retries and checks trader reach"): at once where the hero stood
/// within 1.5 times the reach as it began (not `walks`); else once it comes within the reach, or
/// once its walk to the creature has `ended` within 1.5 times the reach.
fn opens(distance: f32, reach: f32, walks: bool, ended: bool) -> bool {
    !walks || distance <= reach || (ended && distance <= OPENS_WITHIN * reach)
}

/// The hero going to speak to a creature: within 1.5 times their reach it stops at once, farther
/// it walks to the creature until within the reach, heading for it again as it moves ([`opens`]);
/// then the creature stops, both turn to each other and the creature plays its talk, and the
/// dialogue runs ([`open`]). The hero gives the talk up where it stops short of it again and
/// again, or where the creature is gone or dead, but a dead one whose dialogue holds its body,
/// which neither turns nor plays a talk (`0x529C60`, `0x52AB70`; [`corpse_speech`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn approach(
    mut commands: Commands,
    mut heroes: Query<(
        Entity,
        &mut Transform,
        &mut Body,
        &mut Talking,
        Option<&Size>,
        Option<&crate::riding::Seat>,
    )>,
    mut creatures: Query<
        (
            &mut Transform,
            &mut Mind,
            &Health,
            &crate::crowd::InTheWay,
            Has<crate::riding::Ridden>,
        ),
        (Without<Body>, Without<Dies>),
    >,
    corpses: Query<(&Transform, &Corpse), (With<Talk>, With<Dies>, Without<Body>)>,
) {
    for (hero, mut transform, mut body, mut talking, size, seat) in &mut heroes {
        if talking.open {
            continue;
        }
        let size = size.map_or(minds::SIZE, |size| size.0);
        let (mut theirs, mut their_mind, reach, level, ridden) =
            match creatures.get_mut(talking.creature) {
                Ok((theirs, mind, health, way, ridden)) if health.current > 0 => {
                    let reach = minds::reach_f32(size, mind.size());
                    (Some(theirs), Some(mind), reach, way.level, ridden)
                }
                Ok(_) => {
                    commands.entity(hero).remove::<Talking>();
                    continue;
                }
                Err(_) => match corpses.get(talking.creature) {
                    Ok((_, corpse)) => (
                        None,
                        None,
                        minds::reach_f32(size, minds::size(corpse.creature, false)),
                        corpse.level,
                        false,
                    ),
                    Err(_) => {
                        commands.entity(hero).remove::<Talking>();
                        continue;
                    }
                },
            };
        if matches!(talking.dialogue, Speech::Horses)
            && (ridden || seat.is_some_and(|seat| seat.ridden().is_some()))
        {
            commands.entity(hero).remove::<Talking>();
            continue;
        }
        let Some(there) = theirs
            .as_ref()
            .map(|theirs| theirs.translation)
            .or_else(|| {
                corpses
                    .get(talking.creature)
                    .ok()
                    .map(|(lying, _)| lying.translation)
            })
        else {
            continue;
        };
        let here = transform.translation;
        let distance = (there - here).xz().length();
        // Starting a talk from `> 1.5 * reach` immediately stops the target and backs off its AI
        // timer by 5 s (`0x529C60`, `0x54E6D0`).
        let first_walk = talking.walks.is_none();
        let walks = *talking.walks.get_or_insert(distance > OPENS_WITHIN * reach);
        if first_walk
            && walks
            && let Some(mut mind) = their_mind.take()
        {
            mind.stop_for_talk();
            commands
                .entity(talking.creature)
                .remove::<(Walk, Strikes)>();
        }
        // An order waits for the world's next tick (`hero::take_orders`).
        let ended = !body.ordered() && body.target().is_none();
        if !opens(distance, reach, walks, ended) {
            if body.ordered() {
                continue;
            }
            let heading = body.target();
            if heading.is_none() {
                talking.stops += 1;
                if talking.stops > STOPS {
                    debug!("talk: the hero stands too far from {}", talking.creature);
                    commands.entity(hero).remove::<Talking>();
                    continue;
                }
            }
            if heading.is_none_or(|to| (to - there).xz().length() > MOVED) {
                body.send_onto(there, level);
            }
            continue;
        }
        body.stop();
        transform.rotation = hero::facing(there - here);
        talking.open = true;
        talking.first = true;
        let creature = talking.creature;
        // A living one stops, turns to the hero and plays its talk; a body lies as it fell.
        if let Some(theirs) = theirs.as_mut() {
            theirs.rotation = hero::facing(here - there);
            commands
                .entity(creature)
                .remove::<Walk>()
                .insert((Still, Talks));
        }
        match talking.dialogue.clone() {
            Speech::Dialogue(dialogue) => {
                commands.queue(move |world: &mut World| {
                    open(world, (hero, creature), &dialogue, None);
                });
            }
            Speech::Line(line) => {
                commands.queue(move |world: &mut World| {
                    open(world, (hero, creature), GENERIC, Some(&line));
                });
            }
            // A smith, a merchant or a master shows its window beside the inventory, and the
            // talk ends at once (`0x52AB70`).
            Speech::Smith => {
                commands.queue(move |world: &mut World| {
                    crate::blacksmith::open(world, creature);
                    end(world, hero, creature);
                });
            }
            Speech::Merchant => {
                commands.queue(move |world: &mut World| {
                    crate::merchant::open(world, creature);
                    end(world, hero, creature);
                });
            }
            Speech::Master => {
                commands.queue(move |world: &mut World| master(world, hero, creature));
            }
            Speech::Horses => {
                commands.queue(move |world: &mut World| {
                    crate::stables::open(world, creature);
                    end(world, hero, creature);
                });
            }
        }
    }
}

/// Runs the creature's dialogue (`scripts::speak`) and shows its window: its name, its texts and
/// its first four buttons, its sounds played, its first text a generic `line` where one is given
/// (`0x549920`'s line in place of `Dialog:NPC_UW_DLG`'s, #2887); a dialogue that takes the
/// creature's away (`DelDlg`) takes it; one without a text ends the talk at once.
fn open(world: &mut World, (hero, creature): (Entity, Entity), dialogue: &str, line: Option<&str>) {
    // The hero's own talk's picture, of its dialogue's entry as it stands before the talk's
    // function runs, whose own `SetIcon`s change it for the next talk (`0x499E90`, #2418).
    let picture = (creature == hero)
        .then(|| {
            let icon = world.get_resource::<Npcs>()?.icon(dialogue)?;
            let class = world.get_resource::<hero::Hero>()?.creature;
            tip_image(icon, class)
        })
        .flatten();
    let speaker = (creature != hero)
        .then(|| world.get::<ScriptName>(creature).map(|name| name.0.clone()))
        .flatten();
    let mut window = scripts::speak(world, dialogue, speaker.as_deref()).unwrap_or_default();
    if let Some(line) = line {
        match window.texts.first_mut() {
            Some(first) => *first = line.to_owned(),
            None => window.texts.push(line.to_owned()),
        }
    }
    if window.untalks
        && let Ok(mut entity) = world.get_entity_mut(creature)
    {
        entity.remove::<Talk>();
        if let Some(mut mind) = entity.get_mut::<Mind>() {
            mind.dialogue = false;
        }
    }
    let texts = world.get_resource::<Texts>();
    // A tip's quoted keys named as the controls bind their actions (docs/decisions/interface.md,
    // "Tooltips name the keys in force").
    let controls = world.get_resource::<crate::controls::Controls>();
    let raw: Vec<String> = window
        .texts
        .iter()
        .filter_map(|key| texts.and_then(|texts| texts.named(key)))
        .map(|text| controls.map_or_else(|| text.to_owned(), |controls| controls.quoted(text)))
        .collect();
    // `0x6E70D0` concatenates `0xAB6974` entries directly into `0xAB4974` with no separator before
    // parsing `<n>` and `<color=…>` tags (`0x673AD0`, `0x64E9C0`).
    let combined = raw.concat();
    let text = shown_text(&combined);
    let runs = painted(&combined);
    // Both NPC talks (`0x52BBC1`–`0x52BBDC`) and hero `Popup` talks (`0x52C7FB`–`0x52C813`) open
    // no window when the resolved text is empty (`strlen(0xAB4974) == 0`; docs/re/netscript.md,
    // "The other kinds, the waits and the cinema"), while any `PlaySound` recorded by the dialogue
    // function still plays (`0x4A9730`).
    voice(world, &window.sounds, creature);
    if text.is_empty() {
        info!("talk: {dialogue} shows no text");
        end(world, hero, creature);
        return;
    }
    let texts = world.get_resource::<Texts>();
    // Speaker name (`sdk_REFKEY`, `0x44A1C0`, `0x6E70D0`): hero `Popup` stays nameless; an NPC
    // resolves its `ScriptName`, else its `Called` key, else its creature type's name.
    let name = (creature != hero)
        .then(|| {
            let texts = texts?;
            world
                .get::<ScriptName>(creature)
                .and_then(|name| texts.named(resource(&name.0)))
                .or_else(|| {
                    world
                        .get::<crate::npcs::Called>(creature)
                        .and_then(|called| texts.named(&called.0.to_string()))
                })
                .or_else(|| {
                    let kind = world
                        .get::<Mind>(creature)
                        .map(|mind| mind.creature)
                        .or_else(|| world.get::<Corpse>(creature).map(|corpse| corpse.creature))?;
                    texts.named(&kind.to_string())
                })
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .flatten();
    let buttons: Vec<(String, String)> = window
        .buttons
        .iter()
        .take(SHOWN)
        .filter_map(|(label, function)| {
            let label = texts.and_then(|texts| texts.named(resource(label)))?;
            Some((label.to_owned(), function.clone()))
        })
        .collect();
    info!(
        "talk: {dialogue} shows {} texts and {} buttons",
        raw.len(),
        buttons.len()
    );
    let font: Handle<Font> = world.resource::<AssetServer>().load_tracked(FONT);
    // Its portrait by its type (`0x4345C0`, #1032); the hero's own talk its dialogue's picture
    // where it has one (`0x6E8230`, #2418).
    let portrait = match picture {
        Some(index) => world
            .get_resource::<UiImages>()
            .and_then(|images| images.pixels(index))
            .map(|(file, rect)| (file.to_owned(), rect)),
        None => world
            .get::<Mind>(creature)
            .map(|mind| mind.creature)
            .or_else(|| world.get::<Corpse>(creature).map(|corpse| corpse.creature))
            .and_then(|kind| {
                let (file, rect) = world.get_resource::<Portraits>()?.of(kind)?;
                Some((file.to_owned(), rect))
            }),
    }
    .map(|(file, rect)| {
        let image = crate::hud::image(world.resource::<AssetServer>(), file);
        (image, rect)
    });
    let functions = buttons.iter().map(|(_, f)| f.clone()).collect();
    let width = WIDTH + beside(portrait.as_ref());
    let frame = world
        .get_resource::<UiImages>()
        .map(|images| frame(images, world.resource::<AssetServer>(), width))
        .unwrap_or_default();
    let root = spawn_window(
        &mut world.commands(),
        &font,
        (name.as_deref(), portrait),
        (&runs, &buttons),
        frame,
    );
    world.flush();
    let corpse = world.get::<Dies>(creature).is_some();
    world.insert_resource(Shown {
        root,
        creature,
        corpse,
        functions,
        text: name.map_or(text.clone(), |name| format!("{name}\n\n{text}")),
        labels: buttons.into_iter().map(|(label, _)| label).collect(),
    });
}

/// A text of `global.res` as the window shows it: its line breaks (`<n>`, 3,760 of them in the
/// English texts) broken, its colours' tags (`<color=…>`, `<colorw=…>`) left out, and any other
/// tag, a speaker's sigh or groan, kept as it stands.
pub(crate) fn shown_text(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let tag = &rest[start..];
        let Some(end) = tag.find('>') else {
            out.push_str(tag);
            return out;
        };
        match &tag[1..end] {
            "n" => out.push('\n'),
            inner if inner.starts_with("color") => {}
            _ => out.push_str(&tag[..=end]),
        }
        rest = &tag[end + 1..];
    }
    out.push_str(rest);
    out
}

/// A text of `global.res` as the window paints it: its runs, each a stretch of
/// [`shown_text`]'s words and its colour, white at first (`0x64E9EE` initializes the base to
/// `param_4`, white for dialogue body text); `<color=AARRGGBB>` the words after it
/// until another colour's tag, across the line breaks, `<colorl=…>` the
/// rest of its line and `<colorw=…>` the word after it (the tags' three kinds, `0x673AD0`). The
/// texts reset a colour with a tag of white (`<color=FFFFFFFF>` before a key's name, as the
/// bar's), which a colour of a line would not need.
pub(crate) fn painted(text: &str) -> Vec<(String, Color)> {
    let mut runs: Vec<(String, Color)> = Vec::new();
    let mut push = |words: &str, colour: Color| {
        if words.is_empty() {
            return;
        }
        match runs.last_mut() {
            Some((last, was)) if *was == colour => last.push_str(words),
            _ => runs.push((words.to_owned(), colour)),
        }
    };
    let (mut held, mut line, mut word) = (WORDS, None::<Color>, None::<Color>);
    let mut rest = text;
    loop {
        let open = rest.find('<').unwrap_or(rest.len());
        let mut words = &rest[..open];
        if let Some(colour) = word.take() {
            let end = words.find(char::is_whitespace).unwrap_or(words.len());
            push(&words[..end], colour);
            words = &words[end..];
        }
        push(words, line.unwrap_or(held));
        if open == rest.len() {
            break;
        }
        let Some(close) = rest[open..].find('>') else {
            push(&rest[open..], line.unwrap_or(held));
            break;
        };
        let tag = &rest[open + 1..open + close];
        let colour = |prefix: &str| {
            tag.strip_prefix(prefix)
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .map(crate::tooltip::argb)
        };
        if tag == "n" {
            push("\n", line.unwrap_or(held));
            line = None;
        } else if let Some(colour) = colour("colorw=") {
            word = Some(colour);
        } else if let Some(colour) = colour("colorl=") {
            line = Some(colour);
        } else if let Some(colour) = colour("color=") {
            held = colour;
            line = None;
        } else if !tag.starts_with("color") {
            // A speaker's sigh or groan, kept as it stands (`shown_text`).
            push(&rest[open..=open + close], line.unwrap_or(held));
        }
        rest = &rest[open + close + 1..];
    }
    runs
}

/// The key of a name of the scripts' resources, `res:<key>` (case aside), as the window looks
/// its string up: `res:17095` the string of `17095`.
pub(crate) fn resource(name: &str) -> &str {
    opensacred_rules::quests::eval::resource(name)
}

/// Plays the dialogue's sounds of the creature `speaker`, its voice-overs under their texts' keys
/// (`sound.pak`'s `SOUND_FX_<key>`, `0x4A9730`), each the line by name that stops the one before,
/// the hero's own too (`0x693FE0`, `voices::NamedLine`); one whose name holds `_SFX` an effect
/// at the speaker ([`effect_at`]).
fn voice(world: &mut World, sounds: &[String], speaker: Entity) {
    for sound in sounds {
        if effect_line(sound) {
            effect_at(world, sound, Some(speaker));
            continue;
        }
        let assets = world.resource::<AssetServer>().clone();
        let Some(mut sfx) = world.get_resource_mut::<Sfx>() else {
            return;
        };
        let Some(sample) = line_sample(&mut sfx, sound, &assets) else {
            continue;
        };
        let (Some(speech), Some(played)) = (
            world.get_resource::<AudioChannel<crate::volumes::Speech>>(),
            world.get_resource::<Played>(),
        ) else {
            return;
        };
        // Music keeps its level under lines by name (docs/decisions/sound.md, "Music kept under
        // lines by name").
        let (volume, pan) = crate::sfx::IN_THE_MIDDLE;
        let instance = speech
            .play_noted(sample.clone(), played)
            .miles(volume, pan)
            .handle();
        let now = world
            .get_resource::<Time>()
            .map_or(0.0, Time::elapsed_secs_f64);
        if let Some(mut sounding) = world.get_resource_mut::<crate::sounding::Sounding>() {
            sounding.keep::<crate::volumes::Speech>(&instance, &sample, 1.0, now);
        }
        voices::name_line(world, Some(instance));
    }
}

/// Plays the line by name `sound` whose name holds `_SFX` as the original's sound manager does
/// (`0x693FE0` at `0x694446`): placed at its `speaker` where it has one, else in the middle, at
/// the effects' volume, and not the line by name, so that it stops no line and none stops it.
fn effect_at(world: &mut World, sound: &str, speaker: Option<Entity>) {
    let Some((id, _)) = world
        .get_resource::<Sfx>()
        .and_then(|sfx| sfx.named(&sound_name(sound)))
    else {
        debug!("talk: no sound {}", sound_name(sound));
        return;
    };
    world.write_message(crate::sfx::Play {
        sound: crate::sfx::Of::Id(id),
        at: speaker,
        rate: (0.5, crate::sfx::Roll::None),
    });
}

/// Whether the line by name `sound` is an effect, its name past `SOUND_FX_` holding `_SFX`
/// (`0x9DF24C`).
fn effect_line(sound: &str) -> bool {
    sound_name(sound)
        .get("SOUND_FX_".len()..)
        .is_some_and(|rest| rest.contains("_SFX"))
}

/// The name of the sound that a `PlaySound` names `sound` (`0x4A9730`): `SOUND_FX_` put before a
/// name that does not begin with `SOUND_FX` (its first eight letters, case aside), as a
/// dialogue's voice-over names its text's key and an announcement its sound's whole name.
pub(crate) fn sound_name(sound: &str) -> String {
    let sound = sound.to_ascii_uppercase();
    if sound.starts_with("SOUND_FX") {
        sound
    } else {
        format!("SOUND_FX_{sound}")
    }
}

/// The sample of the sound that a `PlaySound` names `sound` ([`sound_name`]), none for a name
/// that no sound has (`0x676170`).
fn line_sample(
    sfx: &mut Sfx,
    sound: &str,
    assets: &AssetServer,
) -> Option<Handle<bevy_kira_audio::AudioSource>> {
    let name = sound_name(sound);
    let Some((id, file)) = sfx.named(&name) else {
        debug!("talk: no sound {name}");
        return None;
    };
    Some(sfx.sample(id, file, assets))
}

/// Plays the scripts' sounds of a `PlaySound` outside a dialogue's window, each the line by name
/// (music kept at its level, docs/decisions/sound.md, "Music kept under lines by name")
/// that stops the one before (`0x693FE0`; #1826), as a window's voice-over plays.
fn lines(
    mut lines: MessageReader<scripts::ScriptLine>,
    (assets, audio, played): (Res<AssetServer>, Option<Res<Audio>>, Res<Played>),
    speech: Option<Res<AudioChannel<crate::volumes::Speech>>>,
    mut sfx: Option<ResMut<Sfx>>,
    (mut named, mut sounding): (
        Option<ResMut<voices::NamedLine>>,
        Option<ResMut<crate::sounding::Sounding>>,
    ),
    (mut instances, time): (
        Option<ResMut<Assets<bevy_kira_audio::AudioInstance>>>,
        Res<Time>,
    ),
) {
    let (Some(sfx), Some(audio), Some(speech), Some(named), Some(instances), Some(sounding)) = (
        sfx.as_deref_mut(),
        audio,
        speech,
        named.as_deref_mut(),
        instances.as_deref_mut(),
        sounding.as_deref_mut(),
    ) else {
        lines.clear();
        return;
    };
    let now = time.elapsed_secs_f64();
    for scripts::ScriptLine(sound) in lines.read() {
        let Some(sample) = line_sample(sfx, sound, &assets) else {
            continue;
        };
        info!("talk: the scripts play {sound}");
        // An `_SFX` name, which names no speaker here, plays in the middle at the effects'
        // volume and is not the line by name (`0x694446`).
        // Music keeps its level under lines by name (docs/decisions/sound.md, "Music kept under
        // lines by name").
        let (volume, pan) = crate::sfx::IN_THE_MIDDLE;
        if effect_line(sound) {
            audio.play_noted(sample, &played).miles(volume, pan);
            continue;
        }
        let instance = speech
            .play_noted(sample.clone(), &played)
            .miles(volume, pan)
            .handle();
        sounding.keep::<crate::volumes::Speech>(&instance, &sample, 1.0, now);
        named.name((instances, sounding), Some(instance), false);
    }
}

/// Stops the line by name that plays, the window's voice-over or the hero's own line
/// (`0x693FB0`).
fn hush(world: &mut World) {
    voices::name_line(world, None);
}

/// The interface's image that the hero's own talk shows for its dialogue's picture `icon` (the
/// entry's `+0x48`, which `SetIcon` writes), the hero of the creature type `class`, as the
/// window's `0x6E8230` maps it: the tutorial's and the scripts' pictures `0x400` to `0x42A` by a
/// table of the client, `0x457` the hero's class's portrait; none for any other (#2418).
fn tip_image(icon: i32, class: u32) -> Option<u32> {
    let icon = u32::try_from(icon).ok()?;
    Some(match icon {
        0x400 => 0x411,
        0x401 => 0x412,
        0x402 => 0x417,
        0x403..=0x412 => 0x447 + (icon - 0x403),
        0x413 => 0x419,
        0x414..=0x423 => 0x46B + (icon - 0x414),
        0x424 => 0x686,
        0x425 => 0x662,
        0x426 => 0x45F,
        0x427..=0x42A => 0x6D6 + (icon - 0x427),
        0x457 => match class {
            1 => 0x3C4,
            2 => 0x3C5,
            3 => 0x3C3,
            4 => 0x34E,
            5 => 0x383,
            6 | 7 => 0x3C8,
            8 => 0x6C3,
            9 => 0x6C2,
            _ => return None,
        },
        _ => return None,
    })
}

/// The room a portrait takes beside the window's text, which widens the window: its width and 16
/// (`0x6E7AF0`); none without one.
fn beside(portrait: Option<&Portrait>) -> f32 {
    portrait.map_or(0.0, |(_, [_, _, w, _])| f32::from(*w) + BESIDE_PORTRAIT)
}

/// The eight border pieces' image indices, flip flags and layout nodes around a dialogue window
/// (`0x727B30`): top corners at `top: -11`, bottom corners at `H - 8` (`bottom: -10` for 18 px
/// height).
fn frame_layout(width: f32, across_h: f32, down: f32, corner: Vec2) -> [(u32, [bool; 2], Node); 8] {
    let at = |[left, right, top, bottom]: [Option<f32>; 4], (width, height): (Val, Val)| Node {
        position_type: PositionType::Absolute,
        left: left.map_or(Val::Auto, Val::Px),
        right: right.map_or(Val::Auto, Val::Px),
        top: top.map_or(Val::Auto, Val::Px),
        bottom: bottom.map_or(Val::Auto, Val::Px),
        width,
        height,
        ..default()
    };
    let across = (Val::Px(width - 4.0), Val::Px(across_h));
    let side = (Val::Px(down), Val::Percent(100.0));
    let corner = (Val::Px(corner.x), Val::Px(corner.y));
    [
        (
            EDGE_ACROSS,
            [false; 2],
            at([Some(4.0), None, Some(-4.0), None], across),
        ),
        (
            EDGE_ACROSS,
            [false, true],
            at([Some(4.0), None, None, Some(-3.0)], across),
        ),
        (
            EDGE_DOWN,
            [false; 2],
            at([Some(-4.0), None, Some(0.0), None], side),
        ),
        (
            EDGE_DOWN,
            [false; 2],
            at([None, Some(-down), Some(0.0), None], side),
        ),
        (
            CORNER,
            [true, false],
            at([Some(-13.0), None, Some(-11.0), None], corner),
        ),
        (
            CORNER,
            [false; 2],
            at([None, Some(-14.0), Some(-11.0), None], corner),
        ),
        (
            CORNER,
            [true, true],
            at([Some(-13.0), None, None, Some(-10.0)], corner),
        ),
        (
            CORNER,
            [false, true],
            at([None, Some(-14.0), None, Some(-10.0)], corner),
        ),
    ]
}

/// The pieces of the window's frame (#1458) about a window `width` wide: the edges across at the
/// top and, turned about, at the bottom, the edges down at the sides, and the corners, each image
/// on its node, placed about the window's rectangle as the original's frames show them (`0x727B30`);
/// each node's size given, as an image's node along an edge would keep its picture's size.
pub(crate) fn frame(images: &UiImages, assets: &AssetServer, width: f32) -> Vec<(ImageNode, Node)> {
    frame_layout(
        width,
        images.size(EDGE_ACROSS).y,
        images.size(EDGE_DOWN).x,
        images.size(CORNER),
    )
    .into_iter()
    .filter_map(|(index, [flip_x, flip_y], node)| {
        let (file, rect, [turned_x, turned_y]) = images.turned_part(index)?;
        let image = ImageNode {
            rect: Some(rect),
            flip_x: flip_x != turned_x,
            flip_y: flip_y != turned_y,
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::new(crate::hud::image(assets, file.to_owned()))
        };
        Some((image, node))
    })
    .collect()
}

/// The window, as the original's `cUI_Tooltip` lays a dialogue out (`0x6E7AF0`, `0x6E76C0`;
/// #1458): 640 wide and as high as its lines, at the screen's middle, black at 160/255 within
/// its frame; the portrait 8 in from its corner and the text beside it, 16 past the portrait's
/// width, the window wider by as much; the name and, a line apart, the texts in one justified
/// block of lines of 25, at least as high as the portrait; under it a row of the buttons, the
/// window's width shared out evenly about them, green, yellow under the cursor, each choosing
/// its function ([`choose`]).
fn spawn_window(
    commands: &mut Commands,
    font: &Handle<Font>,
    (name, portrait): (Option<&str>, Option<Portrait>),
    (text, buttons): (&Runs, &[(String, String)]),
    frame: Vec<(ImageNode, Node)>,
) -> Entity {
    let words = (
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(FONT_SIZE),
            ..default()
        },
        LineHeight::Px(LINE),
    );
    let beside = beside(portrait.as_ref());
    let tallest = portrait
        .as_ref()
        .map_or(0.0, |(_, [_, _, _, h])| f32::from(*h));
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            // Above `world_map` (`GlobalZIndex(3)`) and below higher modals (`10..=21`)
            // (`0x757840`, `0x75893C`–`0x758A9D`; docs/re/window.md).
            GlobalZIndex(4),
            Pickable::IGNORE,
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        width: Val::Px(WIDTH + beside),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(PANEL),
                ))
                .with_children(|panel| {
                    if let Some((image, [x, y, w, h])) = portrait {
                        let (x, y, w, h) = (f32::from(x), f32::from(y), f32::from(w), f32::from(h));
                        panel.spawn((
                            ImageNode {
                                image,
                                rect: Some(Rect::new(x, y, x + w, y + h)),
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(PORTRAIT_IN),
                                top: Val::Px(PORTRAIT_IN),
                                width: Val::Px(w),
                                height: Val::Px(h),
                                ..default()
                            },
                        ));
                    }
                    panel
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            width: Val::Px(TEXT_WIDTH),
                            min_height: Val::Px(tallest - FOOT),
                            margin: UiRect {
                                left: Val::Px(beside + TEXT_IN),
                                top: Val::Px(DROP),
                                bottom: Val::Px(FOOT - DROP),
                                ..default()
                            },
                            ..default()
                        })
                        .with_children(|block| {
                            // The name, a line, then the texts (`0x6E70D0`).
                            if let Some(name) = name {
                                block.spawn((
                                    Text::new(name),
                                    words.clone(),
                                    TextColor(NAME),
                                    Node {
                                        margin: UiRect::bottom(Val::Px(LINE)),
                                        ..default()
                                    },
                                ));
                            }
                            block
                                .spawn((
                                    Text::default(),
                                    words.clone(),
                                    TextColor(WORDS),
                                    TextLayout::justify(Justify::Justified),
                                ))
                                .with_children(|lines| {
                                    for (run, colour) in text {
                                        lines.spawn((
                                            TextSpan::new(run.clone()),
                                            words.clone(),
                                            TextColor(*colour),
                                        ));
                                    }
                                });
                        });
                    // `cUI_Tooltip` (`0x6E7AF0`, `0x6E6D20`) wraps the first four buttons onto
                    // rows of height `LINE + FOOT`, counting `BUTTON_GAP` per button.
                    if !buttons.is_empty() {
                        panel
                            .spawn(Node {
                                min_height: Val::Px(LINE + FOOT + BUTTON_FOOT),
                                padding: UiRect {
                                    top: Val::Px(BUTTON_DROP),
                                    bottom: Val::Px(BUTTON_FOOT),
                                    left: Val::Px(BUTTON_GAP / 2.0),
                                    right: Val::Px(BUTTON_GAP / 2.0),
                                },
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::SpaceEvenly,
                                row_gap: Val::Px(FOOT),
                                column_gap: Val::Px(BUTTON_GAP),
                                ..default()
                            })
                            .with_children(|row| {
                                for (index, (label, _)) in buttons.iter().take(SHOWN).enumerate() {
                                    spawn_button(row, (label, index), &words);
                                }
                            });
                    }
                    for piece in frame {
                        panel.spawn((piece, Pickable::IGNORE));
                    }
                });
        })
        .id()
}

/// A button of the window's row: its label, green and yellow under the cursor, and a click on it
/// choosing its function.
fn spawn_button(
    row: &mut ChildSpawnerCommands,
    (label, index): (&str, usize),
    words: &(TextFont, LineHeight),
) {
    row.spawn((Text::new(label), words.clone(), TextColor(BUTTON)))
        .observe(
            |over: On<PointerOver>, mut colours: Query<&mut TextColor>| {
                if let Ok(mut colour) = colours.get_mut(over.entity) {
                    colour.0 = BUTTON_LIT;
                }
            },
        )
        .observe(|out: On<PointerOut>, mut colours: Query<&mut TextColor>| {
            if let Ok(mut colour) = colours.get_mut(out.entity) {
                colour.0 = BUTTON;
            }
        })
        .observe(move |click: On<PointerClick>, mut commands: Commands| {
            if click.button == PointerButton::Primary {
                commands.queue(move |world: &mut World| {
                    choose(world, index);
                });
            }
        });
}

/// Whether a higher modal or non-world-map pause blocks dialogue input (`0x757840`,
/// `0x75893C`–`0x758A9D`; docs/re/window.md): dialogues sit above `world_map` (`+0x94`) and below
/// busy/portal dialogs, Esc/saves/options, purchase, stables, and hero export.
fn higher_modal_blocks_world(world: &mut World) -> bool {
    if world
        .query_filtered::<Entity, With<crate::esc_menu::Window>>()
        .iter(world)
        .next()
        .is_some()
        || world
            .get_resource::<crate::pause::Busy>()
            .is_some_and(|busy| busy.0)
        || world.contains_resource::<crate::saves_window::Listing>()
        || world.contains_resource::<crate::options::Draft>()
        || world
            .get_resource::<crate::portals::Menu>()
            .is_some_and(|menu| menu.0.is_some())
        || world.contains_resource::<crate::purchase::Asking>()
        || world.contains_resource::<crate::stables::Opened>()
        || world
            .get_resource::<State<crate::pause::Exporting>>()
            .is_some_and(|state| *state.get() == crate::pause::Exporting::Shown)
    {
        return true;
    }
    let paused = world
        .get_resource::<State<crate::pause::Play>>()
        .is_some_and(|play| *play.get() == crate::pause::Play::Paused);
    paused
        && !world
            .get_resource::<crate::world_map::Map>()
            .is_some_and(|map| map.shown)
}

/// Higher modals and non-world-map pauses that sit above `+0x124` dialogues (`0x757840`,
/// `0x75893C`–`0x758A9D`; docs/re/window.md).
#[derive(bevy::ecs::system::SystemParam)]
struct TalkModals<'w, 's> {
    modals: crate::inventory::Modals<'w, 's>,
    asking: Option<Res<'w, crate::purchase::Asking>>,
    stables: Option<Res<'w, crate::stables::Opened>>,
    exporting: Option<Res<'w, State<crate::pause::Exporting>>>,
    play: Option<Res<'w, State<crate::pause::Play>>>,
    map: Option<Res<'w, crate::world_map::Map>>,
}

impl TalkModals<'_, '_> {
    fn blocks(&self) -> bool {
        if self.modals.covering_map()
            || self.asking.is_some()
            || self.stables.is_some()
            || self
                .exporting
                .as_deref()
                .is_some_and(|state| *state.get() == crate::pause::Exporting::Shown)
        {
            return true;
        }
        let paused = self
            .play
            .as_deref()
            .is_some_and(|play| *play.get() == crate::pause::Play::Paused);
        paused && !self.map.as_deref().is_some_and(|map| map.shown)
    }
}

/// A button chosen: the window closes, the talk ends, and its function runs with no creature
/// (`0x6E74E0`, `0x499DA0`), ignored while a higher modal or non-world-map pause blocks input.
fn choose(world: &mut World, index: usize) {
    if higher_modal_blocks_world(world) {
        return;
    }
    let Some(shown) = world.get_resource::<Shown>().cloned() else {
        return;
    };
    close(world);
    if let Some(function) = shown.functions.get(index) {
        info!("talk: the button {index} runs {function}");
        scripts::answer(world, function);
    }
}

/// Closes the window, if one shows, its voice-over stopped, and ends the talk.
fn close(world: &mut World) {
    let Some(shown) = world.remove_resource::<Shown>() else {
        return;
    };
    hush(world);
    if let Ok(root) = world.get_entity_mut(shown.root) {
        root.despawn();
    }
    let mut heroes = world.query_filtered::<Entity, With<Talking>>();
    let heroes: Vec<Entity> = heroes.iter(world).collect();
    for hero in heroes {
        end(world, hero, shown.creature);
    }
}

/// A creature that the hero talks with, which holds `+0x200` bit `0x10` ([`listen`]).
#[derive(Component, Debug)]
pub struct Listens;

/// Gives the creature that the hero talks with `+0x200` bit `0x10` while the talk is open, and
/// takes it from one whose talk has ended however it ended ([`minds::Mind::talks`], `0x52AB70`;
/// docs/re/netscript.md, "The talk's start"), so that a strike at it past the talk's first tick
/// takes its health and spares it what follows (docs/re/fight.md, "A strike at a holder of the
/// bit `0x10`").
fn listen(
    mut commands: Commands,
    talkings: Query<&Talking>,
    listening: Query<Entity, With<Listens>>,
    mut minds: Query<&mut Mind>,
) {
    let listeners: Vec<Entity> = talkings.iter().filter_map(Talking::listener).collect();
    for listener in &listeners {
        if !listening.contains(*listener)
            && let Ok(mut mind) = minds.get_mut(*listener)
        {
            mind.thinks.talks(true);
            commands.entity(*listener).insert(Listens);
        }
    }
    for creature in &listening {
        if !listeners.contains(&creature) {
            if let Ok(mut mind) = minds.get_mut(creature) {
                mind.thinks.talks(false);
            }
            commands.entity(creature).remove::<Listens>();
        }
    }
}

/// Ends the first tick of each talk that opened before it ([`Talking::first_listener`]).
fn first_tick(mut talkings: Query<&mut Talking>) {
    for mut talking in &mut talkings {
        if talking.first {
            talking.first_ends();
        }
    }
}

/// Shows the combat master's window for `creature` and ends the talk of `hero` with it, every
/// spell and weapon art of the hero ready, or every combo filled while a combo runs or its mark
/// holds (`0x52A83F`, `0x52A863`, `0x562470` with −1000 s for each kind; docs/re/arts.md, "The
/// regeneration").
fn master(world: &mut World, hero: Entity, creature: Entity) {
    crate::master::open(world, creature);
    crate::arts::refresh(world);
    end(world, hero, creature);
}

/// Ends the talk of `hero` with `creature`: the creature free to go again.
fn end(world: &mut World, hero: Entity, creature: Entity) {
    if let Ok(mut hero) = world.get_entity_mut(hero) {
        hero.remove::<Talking>();
    }
    if let Ok(mut creature) = world.get_entity_mut(creature) {
        creature.remove::<(Still, Talks)>();
    }
}

/// On Enter with buttons, chooses button 0 (`0x726FF0`, `0x6E7460`; docs/re/netscript.md, "The
/// window and its buttons"); without buttons, closes on Enter or a mouse button press
/// (`0x655920`); and closes any window once the hero and the creature stand farther than 1,500
/// apart or the creature is gone, its body lying on (`0x5370B0`): a dead one's dialogue that takes
/// its dialogue away (`DelDlg`) keeps its window to the end ([`corpse_speech`]). Input acts when
/// no higher modal or non-world-map pause covers `+0x124` (`0x757840`, `0x75893C`–`0x758A9D`;
/// docs/re/window.md).
fn dismiss(
    mut commands: Commands,
    shown: Option<Res<Shown>>,
    keys: crate::controls::Keys,
    buttons: Res<ButtonInput<MouseButton>>,
    modals: TalkModals,
    heroes: Query<&Transform, With<Body>>,
    creatures: Query<(&Transform, Has<Dies>, Has<Corpse>)>,
) {
    let Some(shown) = shown else {
        return;
    };
    let active = !modals.blocks();
    let confirm = active && keys.just_pressed(crate::controls::Action::Confirm);
    let mouse = active && buttons.get_just_pressed().next().is_some();
    let apart = match (heroes.iter().next(), creatures.get(shown.creature)) {
        (Some(hero), Ok((creature, dies, has_corpse))) => {
            let ended = if shown.corpse {
                dies && !has_corpse
            } else {
                dies
            };
            ended || (creature.translation - hero.translation).xz().length() > ENDS_BEYOND
        }
        _ => true,
    };
    if apart {
        commands.queue(close);
    } else if confirm && !shown.functions.is_empty() {
        commands.queue(|world: &mut World| choose(world, 0));
    } else if (confirm || mouse) && shown.functions.is_empty() {
        commands.queue(close);
    }
}

/// Hides the window while the menu over a game shows, and shows it again as the menu goes: the
/// original draws its menu alone over a talk, and the window again once the menu is closed,
/// where its pause's window darkens the dialogue's with the rest of the screen (seen, #2877).
/// The pauses that show no menu leave it: the scripts' own, under which a tip's window waits,
/// and the key P's.
pub(crate) fn veil(
    shown: Option<Res<Shown>>,
    play: Option<Res<State<crate::pause::Play>>>,
    (still, busy): (
        Option<Res<crate::pause::Still>>,
        Option<Res<crate::pause::Busy>>,
    ),
    (movie, pending): (
        Option<Res<crate::movies::Movie>>,
        Option<Res<crate::movies::Pending>>,
    ),
    mut windows: Query<&mut Visibility>,
) {
    let Some(shown) = shown else {
        return;
    };
    let menu = play.is_some_and(|play| *play.get() == crate::pause::Play::Paused)
        && !still.is_some_and(|still| still.0)
        && !busy.is_some_and(|busy| busy.0);
    let hidden = menu || crate::movies::busy(movie.as_deref(), pending.as_deref());
    if let Ok(mut visibility) = windows.get_mut(shown.root) {
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Shows the scripts' `InfoPlayer`s' texts (#1033): of a mode that shows one, each, as lines
/// under those that show (`info_lines`, #2499), the mode 3 with its click (#2891;
/// docs/decisions/interface.md, "InfoPlayer mode 3 shown as an info line"); of the other
/// modes `fades`, `movies`, `pictures` and `statistics` take theirs before it, and the rest
/// change nothing: the sound events of the modes 0 to 2 play nothing, and the modes' bit of 23 to
/// 25 holds in a game of one player always (`0x4AE350`; docs/re/netscript.md, "Dialogues").
pub(crate) fn notices(
    mut infos: ResMut<scripts::Infos>,
    (texts, controls): (Option<Res<Texts>>, Option<Res<crate::controls::Controls>>),
    mut shown: ResMut<crate::info_lines::Shown>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    for (mode, key) in infos.0.drain(..) {
        if !SHOWS.contains(&mode) {
            debug!("talk: an InfoPlayer of the mode {mode} ({key}) is not followed");
            continue;
        }
        if mode == CLICKS {
            crate::inventory::play(&mut sounds, crate::inventory::CLICK);
        }
        // A count's line, made of its parts (`scripts::count_line`, #3448).
        if let Some(line) = texts
            .as_deref()
            .and_then(|texts| scripts::count_line(&key, texts))
        {
            info!("talk: the player is shown {line}");
            shown.0.push(line);
            continue;
        }
        match texts
            .as_deref()
            .and_then(|texts| texts.named(resource(&key)))
        {
            Some(text) => {
                let text = shown_text(
                    &controls
                        .as_deref()
                        .map_or_else(|| text.to_owned(), |controls| controls.quoted(text)),
                );
                info!(
                    "talk: the player is shown {}",
                    text.lines().next().unwrap_or_default()
                );
                shown.0.push(text);
            }
            None => debug!("talk: no text {key}"),
        }
    }
}

/// Begins the talks that the scripts ask for (`scripts::Popups`), one at a time, once no window
/// shows: the hero's own of a dialogue that a `Popup` gives it (`0x4A7760`, `0x54CBB0`; #1033),
/// its window without a name, and the hero's with the creature that an `NPC_TalkTo` gives a
/// dialogue (`0x49DCF0`, #1037), as a click on it begins one.
pub(crate) fn popups(
    mut commands: Commands,
    mut popups: ResMut<scripts::Popups>,
    shown: Option<Res<Shown>>,
    (movie, pending): (
        Option<Res<crate::movies::Movie>>,
        Option<Res<crate::movies::Pending>>,
    ),
    mut heroes: Query<(Entity, &mut Body)>,
) {
    if shown.is_some()
        || popups.0.is_empty()
        || crate::movies::busy(movie.as_deref(), pending.as_deref())
    {
        return;
    }
    let Some((hero, mut body)) = heroes.iter_mut().next() else {
        return;
    };
    match popups.0.remove(0) {
        scripts::Begins::Own(dialogue) => {
            info!("talk: the hero's own talk of {dialogue}");
            // Stop any ongoing walk and enter AI state 10 (`Talking`, `0x54CBB0`) so strikes
            // drop during the popup window.
            body.stop();
            commands
                .entity(hero)
                .remove::<(attack::Attack, attack::Striking)>()
                .insert(Talking {
                    creature: hero,
                    dialogue: Speech::Dialogue(dialogue.clone()),
                    open: true,
                    walks: None,
                    stops: 0,
                    first: false,
                });
            commands.queue(move |world: &mut World| open(world, (hero, hero), &dialogue, None));
        }
        // The creature takes the dialogue, and the hero speaks to it as a click on it does
        // (`0x49DCF0`: the hero's talk's action toward it).
        scripts::Begins::With { creature, dialogue } => {
            commands.queue(move |world: &mut World| {
                let mut named = world.query::<(Entity, &crate::npcs::ScriptName)>();
                let found = named
                    .iter(world)
                    .find(|(_, name)| name.0 == creature)
                    .map(|(entity, _)| entity);
                let Some(entity) = found else {
                    info!("talk: no {creature} in the world to speak {dialogue}");
                    return;
                };
                world.entity_mut(entity).insert(Talk(dialogue.clone()));
                match talk_to(world, Some(entity)) {
                    Ok(line) => info!("talk: {creature} takes {dialogue}: {line}"),
                    Err(e) => info!("talk: {creature} takes {dialogue}: {e}"),
                }
            });
        }
    }
}

/// Sends the hero to speak to `creature`, or to the nearest creature that a talk opens something
/// for ([`Speech`]: a dialogue, a dead one's that holds its body among them, a trader's window or
/// the horse window; the command `talk`), as a click on it does: a line of which.
pub fn talk_to(world: &mut World, creature: Option<Entity>) -> Result<String, String> {
    let mut heroes = world.query_filtered::<(Entity, &Transform), With<Body>>();
    let (hero, here) = heroes
        .iter(world)
        .next()
        .map(|(hero, transform)| (hero, transform.translation))
        .ok_or("the hero is not in the world yet")?;
    let found: Vec<(Entity, Vec3, crate::terrain::Level, Speech)> = {
        let mut creatures = world.query_filtered::<(
            Entity,
            &Transform,
            &Mind,
            &Health,
            (Option<&Talk>, Option<&Trades>),
            (&crate::crowd::InTheWay, Has<crate::stables::Stabled>),
        ), Without<Dies>>();
        let npcs = world.get_resource::<Npcs>();
        creatures
            .iter(world)
            .filter(|(entity, _, _, health, ..)| {
                health.current > 0 && creature.is_none_or(|c| c == *entity)
            })
            .filter_map(|(entity, at, mind, _, (talk, trades), (way, stabled))| {
                let speech = if stabled {
                    Speech::Horses
                } else {
                    speech_of((talk, mind, trades), npcs, || {
                        let placement = world.get::<crate::npcs::PlacementIndex>(entity);
                        let seed = placement.map_or(entity.index_u32(), |placement| {
                            u32::try_from(placement.0).unwrap_or(u32::MAX)
                        });
                        generic_line(
                            (mind.creature, at.translation, seed),
                            world.get_resource::<crate::sectors::Streamer>()?,
                            world.get_resource::<Atmospheres>()?,
                        )
                    })?
                };
                Some((entity, at.translation, way.level, speech))
            })
            .collect()
    };
    // A dead one whose dialogue holds its body (#2444).
    let mut corpses = world.query_filtered::<(Entity, &Transform, &Talk, &Corpse), With<Dies>>();
    let found: Vec<_> = found
        .into_iter()
        .chain(
            corpses
                .iter(world)
                .filter(|(entity, ..)| creature.is_none_or(|c| c == *entity))
                .map(|(entity, at, talk, corpse)| {
                    (entity, at.translation, corpse.level, corpse_speech(talk))
                }),
        )
        .collect();
    let (creature, at, level, dialogue) = found
        .into_iter()
        .min_by(|a, b| {
            let d = |at: Vec3| (at - here).xz().length_squared();
            d(a.1).total_cmp(&d(b.1))
        })
        .ok_or("no creature of a dialogue or combat master is near")?;
    let mut body = world
        .get_mut::<Body>(hero)
        .ok_or("the hero is not in the world yet")?;
    body.send_onto(at, level);
    world
        .entity_mut(hero)
        .remove::<(crate::attack::Attack, crate::attack::Striking)>()
        .insert(Talking {
            creature,
            dialogue: dialogue.clone(),
            open: false,
            walks: None,
            stops: 0,
            first: false,
        });
    Ok(format!("the hero goes to speak to {creature} ({dialogue})"))
}

/// The new game's first windows that the command `new-game` and a game that the command line
/// names close, unless `--leave-open` is given, as the original's driver does (#1343): the
/// start's `Pre_Tutorial`, which every hero's start script's `Popup` gives, by its OK
/// (`Tutorial_Trigger`), then the tutorial's first tip by its No more Tips (`TT_KEINEMEHR`),
/// after which no tip comes.
#[derive(Resource, Default)]
pub struct CloseFirst;

/// The functions of the first window's OK and of a tip's No more Tips.
const FIRST_OK: &str = "Tutorial_Trigger";
const NO_MORE_TIPS: &str = "TT_KEINEMEHR";

/// Closes the first windows of a new game that asks for it ([`CloseFirst`]): the window
/// whose button runs [`FIRST_OK`] by it, then the first whose button runs [`NO_MORE_TIPS`] by
/// it, which ends the closing.
fn close_first(world: &mut World) {
    if !world.contains_resource::<CloseFirst>() {
        return;
    }
    let Some(shown) = world.get_resource::<Shown>() else {
        return;
    };
    let position = |name: &str| shown.functions.iter().position(|function| function == name);
    let (first, tips) = (position(FIRST_OK), position(NO_MORE_TIPS));
    match (first, tips) {
        (Some(ok), _) => {
            info!("talk: the first window closed by its OK");
            choose(world, ok);
        }
        (None, Some(no_more)) => {
            info!("talk: the tutorial's tips closed by No more Tips");
            world.remove_resource::<CloseFirst>();
            choose(world, no_more);
        }
        (None, None) => {}
    }
}

/// Output of the command `answer`, in both text lines and structured JSON.
pub struct AnswerOutcome {
    /// Human-readable lines printed to the console.
    pub lines: Vec<String>,
    /// JSON representation with `text`, `buttons` (`index`, `label`, `function`) and `chosen`.
    pub json: serde_json::Value,
}

/// Chooses the shown window's button `button` (from 1), as a click on it does, or tells its
/// lines without one (the command `answer`), returning both text lines and JSON.
pub fn answer_json(world: &mut World, button: Option<usize>) -> Result<AnswerOutcome, String> {
    let shown = world
        .get_resource::<Shown>()
        .cloned()
        .ok_or("no dialogue's window shows")?;
    let buttons: Vec<serde_json::Value> = shown
        .labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            serde_json::json!({
                "index": i + 1,
                "label": label,
                "function": shown.functions.get(i).cloned().unwrap_or_default(),
            })
        })
        .collect();
    let Some(button) = button else {
        let mut lines = vec![shown.text.clone()];
        lines.extend(
            shown
                .labels
                .iter()
                .enumerate()
                .map(|(i, label)| format!("{}: {label}", i + 1)),
        );
        let json = serde_json::json!({
            "text": shown.text,
            "buttons": buttons,
            "chosen": serde_json::Value::Null,
        });
        return Ok(AnswerOutcome { lines, json });
    };
    let index = button
        .checked_sub(1)
        .filter(|&i| i < shown.functions.len())
        .ok_or_else(|| format!("the window has {} buttons", shown.functions.len()))?;
    let function = shown.functions[index].clone();
    choose(world, index);
    let line = format!("the button {button} runs {function}");
    let json = serde_json::json!({
        "text": shown.text,
        "buttons": buttons,
        "chosen": {
            "index": button,
            "function": function,
        },
    });
    Ok(AnswerOutcome {
        lines: vec![line],
        json,
    })
}

/// Whether no dialogue's window shows, which holds back the hero's clicks on the world.
fn no_window(shown: Option<Res<Shown>>) -> bool {
    shown.is_none()
}

/// Leaves no window and no voice-over behind a game.
fn forget(mut commands: Commands) {
    commands.remove_resource::<Shown>();
    commands.queue(hush);
}

/// The talks.
pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.hold_clicks(no_window)
            .init_resource::<Atmospheres>()
            .add_systems(OnExit(AppState::InGame), forget)
            .add_systems(Update, atmospheres.in_set(Playing))
            .add_systems(
                Update,
                (
                    pick.in_set(Control)
                        .in_set(crate::frame::OnWorld)
                        .after(attack::aim)
                        .after(hero::steer)
                        .after(crate::doors::pick)
                        .before(crate::pickup::pick),
                    approach.after(hero::run),
                    listen.after(approach),
                )
                    .in_set(Unpaused)
                    .in_set(Step::HeroMove),
            )
            .add_systems(
                Update,
                first_tick
                    .run_if(crate::frame::ticked)
                    .after(approach)
                    .after(crate::fight::resolve)
                    .in_set(Unpaused),
            )
            .add_systems(
                Update,
                (
                    dismiss,
                    veil,
                    notices.after(popups),
                    popups,
                    close_first.after(popups),
                )
                    .in_set(Playing),
            )
            .add_systems(Update, lines.after(Step::Npcs).in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_creature_talked_to_holds_the_bit_0x10_while_the_talk_is_open() {
        // docs/re/netscript.md, "The talk's start".
        let mut app = App::new();
        app.add_systems(Update, listen);
        let world = app.world_mut();
        let mind = || Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
        let listener = world.spawn(mind()).id();
        let hero = world.spawn(Talking::with(listener, false)).id();
        let deaf = |app: &App| app.world().get::<Mind>(listener).unwrap().thinks.deaf();
        app.update();
        assert!(!deaf(&app));
        app.world_mut()
            .entity_mut(hero)
            .insert(Talking::with(listener, true));
        app.update();
        assert!(deaf(&app));
        // However the talk ends, it hears again.
        app.world_mut().entity_mut(hero).remove::<Talking>();
        app.update();
        assert!(!deaf(&app) && app.world().get::<Listens>(listener).is_none());
    }

    #[test]
    fn a_talk_with_a_combat_master_readies_every_art_as_his_window_shows() {
        // docs/re/arts.md, "The regeneration".
        let mut world = World::new();
        world.init_resource::<Messages<crate::sfx::Play>>();
        let entry = |table, id, time| opensacred_data::heroes::HeroArt {
            table,
            id,
            level: 1,
            bonus: 0,
            flags: 0,
            time,
            factor: 1.0,
            remaining: 0.0,
        };
        let template = [entry(1, 18, 24.0), entry(2, 1071, 15.0)];
        let mut arts = crate::arts::HeroArts::new_game(
            &crate::tables::Tables::new(std::path::Path::new("no assets")),
            1,
            &template,
            Vec::new(),
            None,
        );
        arts.start(18);
        arts.start(1071);
        world.insert_resource(arts);
        let left = |world: &World| -> Vec<f32> {
            let arts = world.resource::<crate::arts::HeroArts>();
            arts.arts.entries.iter().map(|e| e.remaining).collect()
        };
        assert_eq!(left(&world), [24.0, 15.0]);
        let creature = world.spawn((Still, Talks)).id();
        let hero = world.spawn(Talking::with(creature, true)).id();
        master(&mut world, hero, creature);
        assert_eq!(left(&world), [0.0, 0.0]);
        let shown = world.get_resource::<crate::master::Master>();
        assert!(shown.is_some_and(|shown| shown.creature == creature));
        assert!(world.get::<Talking>(hero).is_none() && world.get::<Talks>(creature).is_none());
    }

    #[test]
    fn an_infoplayer_of_the_mode_3_clicks_and_the_others_do_not() {
        let mut app = App::new();
        let message = opensacred_data::text::message;
        app.init_resource::<scripts::Infos>()
            .init_resource::<crate::info_lines::Shown>()
            .insert_resource(Texts::of(&format!(
                "{} = Goblin\n{} = of\n{} = Kills done\n{} = Items done\n{} = Side quest tip\n",
                message("691"),
                message("COUNT_MIDDLE"),
                message("17631"),
                message("17643"),
                message("NQ_7618_INFOPLAYER"),
            )))
            .add_message::<crate::sfx::Play>()
            .add_systems(Update, notices);
        app.world_mut().resource_mut::<scripts::Infos>().0 = vec![
            (0, "res:17643".into()),
            (CLICKS, "res:NQ_7618_INFOPLAYER".into()),
            (scripts::COUNT_MODE, "count:691:1:2".into()),
            (scripts::COUNT_MODE, "res:17631".into()),
            (scripts::COUNT_MODE, "res:17643".into()),
            (2, "res:17643".into()),
            (9, "res:17643".into()),
        ];
        app.update();
        let played: Vec<u32> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some(id),
                crate::sfx::Of::Profile(..) => None,
            })
            .collect();
        assert_eq!(played, [crate::inventory::CLICK]);
        assert_eq!(
            app.world().resource::<crate::info_lines::Shown>().0,
            [
                "Items done",
                "Side quest tip",
                "Goblin:1 of 2",
                "Kills done",
                "Items done",
                "Items done",
            ]
        );
        assert!(app.world().resource::<scripts::Infos>().0.is_empty());
    }

    #[test]
    fn a_dead_creature_whose_dialogue_holds_its_body_is_spoken_to() {
        let mut world = World::new();
        let hero = world.spawn((Body::standing(), Transform::default())).id();
        let corpse = |world: &mut World, talk: Option<&str>| {
            let mut entity = world.spawn((
                Transform::from_xyz(100.0, 0.0, 0.0),
                Dies::default(),
                Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: talk.is_some(),
                    level: None,
                    hostile: false,
                    flags: 0,
                    spell: 0,
                },
            ));
            if let Some(talk) = talk {
                entity.insert(Talk(talk.to_owned()));
            }
            entity.id()
        };
        // A body without a dialogue: nobody to speak to.
        corpse(&mut world, None);
        assert!(talk_to(&mut world, None).is_err());
        // Wilbur's, given his dialogue as he lies (#2444): the hero goes to speak to him.
        let wilbur = corpse(&mut world, Some("DlgWillbur45"));
        let said = talk_to(&mut world, None).unwrap();
        assert!(said.contains("DlgWillbur45"), "{said}");
        let talking = world.get::<Talking>(hero).unwrap();
        assert_eq!(talking.creature, wilbur);
        assert!(matches!(&talking.dialogue, Speech::Dialogue(d) if d == "DlgWillbur45"));
    }

    #[test]
    fn under_a_pause_a_press_leaves_the_window_and_the_menu_over_a_game_hides_it() {
        use crate::pause::{Busy, Play, Still};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_sub_state::<Play>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Still>()
            .init_resource::<Busy>()
            .add_systems(Update, (dismiss, veil));
        app.world_mut()
            .spawn((Body::standing(), Transform::default()));
        let creature = app
            .world_mut()
            .spawn(Transform::from_xyz(100.0, 0.0, 0.0))
            .id();
        let show = |app: &mut App, functions: &[&str]| {
            let root = app.world_mut().spawn(Visibility::default()).id();
            app.insert_resource(Shown {
                root,
                creature,
                corpse: false,
                functions: functions.iter().map(|&f| f.to_owned()).collect(),
                text: String::new(),
                labels: Vec::new(),
            });
            root
        };
        let press = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.release(MouseButton::Left);
            buttons.clear();
            app.world().contains_resource::<Shown>()
        };
        let set = |app: &mut App, play: Play| {
            app.world_mut().resource_mut::<NextState<Play>>().set(play);
            app.update();
            app.update();
        };
        let drawn = |app: &App, root: Entity| *app.world().get::<Visibility>(root).unwrap();
        app.update();
        // Under the menu over a game (#2877) a press leaves the window, which the menu hides.
        let root = show(&mut app, &[]);
        set(&mut app, Play::Paused);
        assert!(press(&mut app));
        assert_eq!(drawn(&app, root), Visibility::Hidden);
        // Under the key P's pause and the scripts' own, which show no menu, it is drawn.
        app.world_mut().resource_mut::<Busy>().0 = true;
        assert!(press(&mut app));
        assert_eq!(drawn(&app, root), Visibility::Inherited);
        app.world_mut().resource_mut::<Busy>().0 = false;
        app.world_mut().resource_mut::<Still>().0 = true;
        app.update();
        assert_eq!(drawn(&app, root), Visibility::Inherited);
        app.world_mut().resource_mut::<Still>().0 = false;
        app.update();
        assert_eq!(drawn(&app, root), Visibility::Hidden);
        // The game going on, it is drawn again and a press closes it.
        set(&mut app, Play::Running);
        assert_eq!(drawn(&app, root), Visibility::Inherited);
        assert!(!press(&mut app));
        // One with buttons stays through a press beside them.
        show(&mut app, &["exit01"]);
        assert!(press(&mut app));
    }

    #[test]
    fn a_tips_picture_is_the_clients_image_of_its_entry() {
        // The Seraphim's tips: the first's 1042, the chest's 1030, her equipment's 1031 and
        // her class's 1035, which `Dialog:Hilfetext` leaves for the next (#2418).
        assert_eq!(tip_image(1042, 1), Some(0x456));
        assert_eq!(tip_image(1030, 1), Some(0x44A));
        assert_eq!(tip_image(1031, 1), Some(0x44B));
        assert_eq!(tip_image(1035, 1), Some(0x44F));
        // The table's single cases and its ends.
        assert_eq!(tip_image(0x400, 1), Some(0x411));
        assert_eq!(tip_image(0x402, 1), Some(0x417));
        assert_eq!(tip_image(0x413, 1), Some(0x419));
        assert_eq!(tip_image(0x423, 1), Some(0x47A));
        assert_eq!(tip_image(0x42A, 1), Some(0x6D9));
        // The hero's class's portrait, the Vampiress's night form as her day's.
        assert_eq!(tip_image(0x457, 3), Some(0x3C3));
        assert_eq!(tip_image(0x457, 7), Some(0x3C8));
        assert_eq!(tip_image(0x457, 10), None);
        // Any other value, a creature's mark among them, shows none.
        for icon in [0, 1, 0x3FF, 0x42B, 0x456, -1] {
            assert_eq!(tip_image(icon, 1), None, "{icon}");
        }
    }

    #[test]
    fn a_play_sounds_name_takes_the_prefix_it_lacks() {
        // A dialogue's voice-over names its text's key, an announcement its sound's whole name.
        assert_eq!(
            sound_name("NPC_Audio_Novizin"),
            "SOUND_FX_NPC_AUDIO_NOVIZIN"
        );
        assert_eq!(
            sound_name("SOUND_FX_SCSERA_AUDIO_6_3_2"),
            "SOUND_FX_SCSERA_AUDIO_6_3_2"
        );
        assert_eq!(sound_name("sound_fxthunder"), "SOUND_FXTHUNDER");
    }

    #[test]
    fn a_creature_speaks_its_own_dialogue_or_its_types_as_townsfolk() {
        let farmer = |side: u8, flags: u32| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                flags,
                (false, true),
                None,
                [70.0, 180.0],
                (677, 3),
            );
            mind.side = side;
            mind
        };
        let region = |creature: u32| (creature == 677).then(|| "NPC_Dialog_Farmer".to_owned());
        let own = Talk("auftrag10".into());
        // Its own first, whatever it is.
        assert_eq!(
            dialogue_by(Some(&own), &farmer(2, 0x1), region).as_deref(),
            Some("auftrag10")
        );
        // A townsperson of the side 3 and the flags 8 takes its type's.
        assert_eq!(
            dialogue_by(None, &farmer(3, 0x8), region).as_deref(),
            Some("NPC_Dialog_Farmer")
        );
        // Not of a hostile side, nor without the flags, nor of the flag 0x40000.
        assert_eq!(dialogue_by(None, &farmer(2, 0x8), region), None);
        assert_eq!(dialogue_by(None, &farmer(3, 0), region), None);
        assert_eq!(dialogue_by(None, &farmer(3, 0x4_0008), region), None);
    }

    #[test]
    fn a_trader_without_a_dialogue_opens_its_window() {
        let trader = Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (692, 3));
        let speech = |trades| speech_of((None, &trader, Some(&Trades(trades))), None, || None);
        // The smith's bit before the merchant's, the merchant's before the master's (`0x52AB70`).
        assert_eq!(
            speech(opensacred_rules::quests::MERCHANT),
            Some(Speech::Merchant)
        );
        assert_eq!(
            speech(opensacred_rules::quests::MERCHANT | opensacred_rules::quests::WIZARD),
            Some(Speech::Merchant)
        );
        assert_eq!(
            speech(opensacred_rules::quests::WIZARD),
            Some(Speech::Master)
        );
        assert_eq!(speech(opensacred_rules::quests::SMITH), Some(Speech::Smith));
        assert_eq!(
            speech(opensacred_rules::quests::SMITH | opensacred_rules::quests::MERCHANT),
            Some(Speech::Smith)
        );
        // A dialogue goes first.
        let own = Talk("auftrag10".into());
        assert_eq!(
            speech_of(
                (
                    Some(&own),
                    &trader,
                    Some(&Trades(opensacred_rules::quests::MERCHANT))
                ),
                None,
                || None
            ),
            Some(Speech::Dialogue("auftrag10".into()))
        );
    }

    #[test]
    fn a_hero_from_afar_walks_within_the_reach_to_talk() {
        // The Dark Elf (80) and the elf archer of his start (130): a reach of 105, 157.5 at 1.5
        // times (#1636).
        let reach = minds::reach_f32(80, 130);
        // Within 1.5 times the reach as the talk begins, it opens where the hero stands.
        assert!(opens(157.0, reach, false, false));
        // From afar the hero walks on past 1.5 times the reach, to within the reach.
        assert!(!opens(157.0, reach, true, false));
        assert!(opens(105.0, reach, true, false));
        // A walk that ends short of the reach opens it within 1.5 times the reach, not beyond.
        assert!(opens(157.0, reach, true, true));
        assert!(!opens(158.0, reach, true, true));
    }

    #[test]
    fn a_text_breaks_its_lines_and_leaves_its_colours_out() {
        assert_eq!(shown_text("one.<n><n>two"), "one.\n\ntwo");
        assert_eq!(
            shown_text("<colorw=FFFFFF80>name <sigh> on"),
            "name <sigh> on"
        );
        assert_eq!(shown_text("open <n"), "open <n");
    }

    #[test]
    fn a_texts_colours_tags_paint_its_words() {
        let yellow = crate::tooltip::argb(0xFFFF_FF80);
        let red = crate::tooltip::argb(0xFFFF_0000);
        let run = |words: &str, colour: Color| (words.to_owned(), colour);
        // The dream's shape: a title, the tag, and paragraphs after it all yellow (#2420).
        assert_eq!(
            painted("<n> Title<color=FFFFFF80><n><n>One.<n>Two."),
            [run("\n Title", WORDS), run("\n\nOne.\nTwo.", yellow)]
        );
        // White again by a tag of white, as before a key's name.
        assert_eq!(
            painted("<color=FFFFFF80>Name <color=FFFFFFFF>[W]"),
            [
                run("Name ", yellow),
                run("[W]", crate::tooltip::argb(0xFFFF_FFFF))
            ]
        );
        // A line's colour ends with its line, a word's with its word.
        assert_eq!(
            painted("<colorl=FFFF0000>a b<n>c <colorw=FFFFFF80>d e"),
            [
                run("a b\n", red),
                run("c ", WORDS),
                run("d", yellow),
                run(" e", WORDS)
            ]
        );
        // Other tags kept as they stand, an unclosed one too.
        assert_eq!(painted("hm <sigh> on <n"), [run("hm <sigh> on <n", WORDS)]);
        assert_eq!(painted(""), []);
    }

    #[test]
    fn a_resource_name_is_looked_up_by_its_key() {
        assert_eq!(resource("res:17095"), "17095");
        assert_eq!(resource("Res:1024"), "1024");
        assert_eq!(resource("RES:HQ_1"), "HQ_1");
        assert_eq!(resource("Dialog"), "Dialog");
        assert_eq!(resource("ré"), "ré");
    }

    #[test]
    fn a_dialogue_with_only_empty_or_missing_text_opens_no_window_and_ends_the_talk() {
        // docs/re/netscript.md, "The other kinds, the waits and the cinema" (#5867):
        // `0x52BBC1`/`0x52C7FB` gate `UI_WND_TOOLTIP` on `strlen(0xAB4974) != 0`.
        let empty_id = opensacred_data::text::sacred_hash(b"EMPTY");
        let tag_id = opensacred_data::text::sacred_hash(b"EMPTY_TAG");
        let mut world = World::new();
        world.insert_resource(Texts::of(&format!(
            "id-{empty_id} = \nid-{tag_id} = <color=FFFFFF80>\n"
        )));
        let hero = world.spawn(hero::Body::standing()).id();
        let npc = world.spawn_empty().id();
        for key in ["MISSING", "EMPTY", "EMPTY_TAG"] {
            world.entity_mut(hero).insert(Talking::with(npc, true));
            open(&mut world, (hero, npc), "Test", Some(key));
            assert!(
                world.get::<Talking>(hero).is_none(),
                "empty/missing text key {key} ends the talk"
            );
            assert_eq!(
                world.query::<&Window>().iter(&world).count(),
                0,
                "empty/missing text key {key} opens no window"
            );
        }
    }

    #[test]
    fn a_hero_popup_stops_motion_and_marks_hero_talking() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_resource::<scripts::Infos>()
            .init_resource::<scripts::Popups>()
            .init_resource::<scripts::ObjStates>()
            .init_resource::<scripts::BuildingStates>()
            .init_resource::<scripts::Healths>()
            .init_resource::<scripts::WorldRecords>()
            .insert_resource(Texts::of(&format!(
                "{} = A hero tip.\n",
                opensacred_data::text::message("TIP_BODY")
            )))
            .add_systems(Update, popups);
        scripts::insert_test_scripts(
            app.world_mut(),
            &[
                (
                    "start.luau",
                    "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
                ),
                (
                    "tips.luau",
                    "local F = {}\n\
                     F[\"Dialog:Pre_Tutorial\"] = function()\n\
                     text { _1E = \"TIP_BODY\" }\n\
                     return true\n\
                     end\n\
                     return F",
                ),
            ],
        );
        let mut body = hero::Body::standing();
        body.send_onto(Vec3::new(300.0, 0.0, 0.0), None);
        assert!(body.ordered());
        let hero = app.world_mut().spawn(body).id();
        app.world_mut()
            .resource_mut::<scripts::Popups>()
            .0
            .push(scripts::Begins::Own("Pre_Tutorial".into()));
        app.update();
        let body = app.world().get::<hero::Body>(hero).unwrap();
        assert!(!body.ordered() && body.target().is_none());
        let talking = app.world().get::<Talking>(hero).expect("hero is talking");
        assert_eq!(talking.creature, hero);
        assert!(talking.open);
        // Hero Popup stays nameless (`docs/re/netscript.md`, line 555).
        let shown = app.world().resource::<Shown>();
        assert_eq!(shown.text, "A hero tip.");
        assert_eq!(shown.creature, hero);
    }

    #[test]
    fn a_living_creature_dying_mid_talk_closes_the_window_while_a_corpse_talk_stays_open() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_sub_state::<crate::pause::Play>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, dismiss);
        let hero = app
            .world_mut()
            .spawn((Body::standing(), Transform::default()))
            .id();
        let living = app
            .world_mut()
            .spawn(Transform::from_xyz(100.0, 0.0, 0.0))
            .id();
        let root = app.world_mut().spawn_empty().id();
        app.world_mut()
            .entity_mut(hero)
            .insert(Talking::with(living, true));
        app.insert_resource(Shown {
            root,
            creature: living,
            corpse: false,
            functions: vec!["ok".into()],
            text: "Hi".into(),
            labels: vec!["OK".into()],
        });
        app.update();
        assert!(app.world().contains_resource::<Shown>());
        // Living speaker dies mid-talk (gains `Dies` + `Corpse`): closes window and clears `Talking`.
        app.world_mut().entity_mut(living).insert((
            Dies::default(),
            Corpse {
                creature: 83,
                class: 0,
                dialogue: false,
                level: None,
                hostile: false,
                flags: 0,
                spell: 0,
            },
        ));
        app.update();
        assert!(!app.world().contains_resource::<Shown>());
        assert!(app.world().get::<Talking>(hero).is_none());

        // A talk opened on an already-dead corpse (`corpse: true`) stays open while `Corpse` holds.
        let corpse = app
            .world_mut()
            .spawn((
                Transform::from_xyz(100.0, 0.0, 0.0),
                Dies::default(),
                Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: true,
                    level: None,
                    hostile: false,
                    flags: 0,
                    spell: 0,
                },
            ))
            .id();
        let root = app.world_mut().spawn_empty().id();
        app.world_mut()
            .entity_mut(hero)
            .insert(Talking::with(corpse, true));
        app.insert_resource(Shown {
            root,
            creature: corpse,
            corpse: true,
            functions: vec!["ok".into()],
            text: "Wilbur".into(),
            labels: vec!["OK".into()],
        });
        app.update();
        assert!(app.world().contains_resource::<Shown>());
        assert!(app.world().get::<Talking>(hero).is_some());
        // Once `Corpse` is removed, the corpse talk closes.
        app.world_mut().entity_mut(corpse).remove::<Corpse>();
        app.update();
        assert!(!app.world().contains_resource::<Shown>());
        assert!(app.world().get::<Talking>(hero).is_none());
    }

    #[test]
    fn a_textless_dialogue_still_plays_its_recorded_sounds_before_ending() {
        let mut world = World::new();
        world.init_resource::<Messages<crate::sfx::Play>>();
        world.init_resource::<scripts::Infos>();
        world.init_resource::<scripts::Popups>();
        world.init_resource::<scripts::ObjStates>();
        world.init_resource::<scripts::BuildingStates>();
        world.init_resource::<scripts::Healths>();
        world.init_resource::<scripts::WorldRecords>();
        world.insert_resource(Sfx::new(&opensacred_data::sound::Sound {
            samples: vec![42],
            profiles: Vec::new(),
            music: Vec::new(),
            names: vec![opensacred_data::sound::SoundName {
                id: 42,
                name: "SOUND_FX_BELL_SFX".into(),
            }],
        }));
        scripts::insert_test_scripts(
            &mut world,
            &[
                (
                    "start.luau",
                    "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
                ),
                (
                    "silent.luau",
                    "local F = {}\n\
                     F[\"Dialog:Silent\"] = function()\n\
                     play_sound { _01 = \"BELL_SFX\" }\n\
                     return true\n\
                     end\n\
                     return F",
                ),
            ],
        );
        let hero = world.spawn(hero::Body::standing()).id();
        let npc = world.spawn_empty().id();
        world.entity_mut(hero).insert(Talking::with(npc, true));
        open(&mut world, (hero, npc), "Silent", None);
        assert!(world.get_resource::<Shown>().is_none());
        assert!(world.get::<Talking>(hero).is_none());
        let played: Vec<_> = world
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .collect();
        assert_eq!(played.len(), 1);
        assert!(matches!(played[0].sound, crate::sfx::Of::Id(42)));
        assert_eq!(played[0].at, Some(npc));
    }

    #[test]
    fn speaker_name_falls_back_from_script_name_to_called_to_creature_type() {
        use opensacred_data::text::message;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .insert_resource(Texts::of(&format!(
                "{} = Line.\n{} = Scripted\n{} = Grouped\n{} = Farmer\n{} = Wilbur\n",
                message("LINE"),
                message("NPC_NAMED"),
                message("17190"),
                message("677"),
                message("83"),
            )));
        let world = app.world_mut();
        let hero = world.spawn(hero::Body::standing()).id();
        let mind = |kind| Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (kind, 3));

        // 1. `ScriptName` wins over `Called` and creature type.
        let scripted = world
            .spawn((
                ScriptName("res:NPC_NAMED".into()),
                crate::npcs::Called(17_190),
                mind(677),
            ))
            .id();
        open(world, (hero, scripted), "Test", Some("LINE"));
        assert_eq!(world.resource::<Shown>().text, "Scripted\n\nLine.");
        close(world);

        // 2. Without a resolvable `ScriptName`, falls back to `Called`.
        let grouped = world
            .spawn((
                ScriptName("UNKNOWN_KEY".into()),
                crate::npcs::Called(17_190),
                mind(677),
            ))
            .id();
        open(world, (hero, grouped), "Test", Some("LINE"));
        assert_eq!(world.resource::<Shown>().text, "Grouped\n\nLine.");
        close(world);

        // 3. Without `ScriptName` or `Called`, falls back to creature type (`Mind` or `Corpse`).
        let farmer = world.spawn(mind(677)).id();
        open(world, (hero, farmer), "Test", Some("LINE"));
        assert_eq!(world.resource::<Shown>().text, "Farmer\n\nLine.");
        close(world);

        let corpse = world
            .spawn((
                Dies::default(),
                Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: true,
                    level: None,
                    hostile: false,
                    flags: 0,
                    spell: 0,
                },
            ))
            .id();
        open(world, (hero, corpse), "Test", Some("LINE"));
        assert_eq!(world.resource::<Shown>().text, "Wilbur\n\nLine.");
        assert!(world.resource::<Shown>().corpse);
        close(world);
    }

    #[test]
    fn hostile_within_reach_plus_margin_refuses_talk_and_trader_clicks() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(crate::hud::Pointer(Some(Vec2::ZERO)))
            .init_resource::<crate::under_cursor::UnderCursor>()
            .init_resource::<Aim>()
            .init_resource::<Atmospheres>()
            .add_systems(Update, pick);
        let hero_size = minds::SIZE;
        let hero = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(0.0, 0.0, 0.0),
                Body::standing(),
                Size(hero_size),
            ))
            .id();
        let peaceful_mind =
            || Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (677, 3));
        let talker = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(100.0, 0.0, 0.0),
                peaceful_mind(),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Talk("auftrag10".into()),
            ))
            .id();
        let trader = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(120.0, 0.0, 0.0),
                peaceful_mind(),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Trades(opensacred_rules::quests::MERCHANT),
            ))
            .id();
        let mut hostile_mind =
            Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        hostile_mind.side = 2;
        assert!(hostile_mind.hostile());
        let cutoff = minds::reach_f32(hero_size, hostile_mind.size()) + HOSTILE_MARGIN;
        let hostile = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(cutoff, 0.0, 0.0),
                hostile_mind,
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id();

        let click = |app: &mut App, target: Entity| {
            app.world_mut().entity_mut(hero).remove::<Talking>();
            app.world_mut()
                .resource_mut::<crate::under_cursor::UnderCursor>()
                .0 = Some(target);
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.release(MouseButton::Left);
            buttons.clear();
            app.world().get::<Talking>(hero).is_some()
        };

        // Living hostile at `reach + 15` refuses both dialogue and trader clicks.
        assert!(!click(&mut app, talker));
        assert!(!click(&mut app, trader));

        // Dead by zero health allows clicking again.
        app.world_mut().get_mut::<Health>(hostile).unwrap().current = 0;
        assert!(click(&mut app, talker));
        assert!(click(&mut app, trader));

        // Alive again with `Dies` still allows clicking.
        app.world_mut().get_mut::<Health>(hostile).unwrap().current = 50;
        app.world_mut().entity_mut(hostile).insert(Dies::default());
        assert!(click(&mut app, talker));

        // Living and beyond `reach + 15` allows clicking.
        app.world_mut().entity_mut(hostile).remove::<Dies>();
        *app.world_mut().get_mut::<GlobalTransform>(hostile).unwrap() =
            GlobalTransform::from_xyz(cutoff + 1.0, 0.0, 0.0);
        assert!(click(&mut app, talker));
        assert!(click(&mut app, trader));
    }

    #[test]
    fn confirm_chooses_first_button_while_running_or_game_active_zero_but_not_under_pause() {
        use crate::pause::{Busy, Halt, Play, Still};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_sub_state::<Play>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Still>()
            .init_resource::<Busy>()
            .init_resource::<Halt>()
            .init_resource::<scripts::Infos>()
            .init_resource::<scripts::Popups>()
            .init_resource::<scripts::ObjStates>()
            .init_resource::<scripts::BuildingStates>()
            .init_resource::<scripts::Healths>()
            .init_resource::<scripts::WorldRecords>()
            .add_systems(Update, dismiss);
        scripts::insert_test_scripts(
            app.world_mut(),
            &[
                (
                    "start.luau",
                    "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
                ),
                (
                    "btn.luau",
                    "local F = {}\n\
                     F[\"btn_first\"] = function()\n\
                     info_player { _0B = 0, _01 = \"first\" }\n\
                     return true\n\
                     end\n\
                     F[\"btn_second\"] = function()\n\
                     info_player { _0B = 0, _01 = \"second\" }\n\
                     return true\n\
                     end\n\
                     return F",
                ),
            ],
        );
        let hero = app
            .world_mut()
            .spawn((Body::standing(), Transform::default()))
            .id();
        let npc = app
            .world_mut()
            .spawn(Transform::from_xyz(100.0, 0.0, 0.0))
            .id();
        let show = |app: &mut App| {
            let root = app.world_mut().spawn_empty().id();
            app.world_mut()
                .entity_mut(hero)
                .insert(Talking::with(npc, true));
            app.insert_resource(Shown {
                root,
                creature: npc,
                corpse: false,
                functions: vec!["btn_first".into(), "btn_second".into()],
                text: "Pick".into(),
                labels: vec!["First".into(), "Second".into()],
            });
        };
        let press_enter = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Enter);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::Enter);
            keys.clear();
        };
        let ran =
            |app: &mut App| std::mem::take(&mut app.world_mut().resource_mut::<scripts::Infos>().0);

        // 1. Under Esc menu (`Play::Paused`), Enter does nothing.
        show(&mut app);
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        app.update();
        press_enter(&mut app);
        assert!(app.world().contains_resource::<Shown>());
        assert!(ran(&mut app).is_empty());

        // 2. Under P-pause (`Play::Paused` + `Busy`), Enter does nothing.
        app.world_mut().resource_mut::<Busy>().0 = true;
        press_enter(&mut app);
        assert!(app.world().contains_resource::<Shown>());
        assert!(ran(&mut app).is_empty());
        app.world_mut().resource_mut::<Busy>().0 = false;

        // 3. In `Play::Running`, Enter closes the window and runs button 0.
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Running);
        app.update();
        app.update();
        press_enter(&mut app);
        assert!(!app.world().contains_resource::<Shown>());
        assert!(app.world().get::<Talking>(hero).is_none());
        assert_eq!(ran(&mut app), vec![(0, "first".into())]);

        // 4. Under `GameActive 0` (`Play::Running` with `Time<Virtual>` paused), Enter still runs
        // button 0.
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        show(&mut app);
        press_enter(&mut app);
        assert!(!app.world().contains_resource::<Shown>());
        assert_eq!(ran(&mut app), vec![(0, "first".into())]);
    }

    #[test]
    fn approach_from_beyond_reach_stops_target_and_backs_off_ai_timer() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, approach);
        let mut mind = Mind::new(
            Vec3::new(500.0, 0.0, 0.0),
            0x1,
            (false, true),
            None,
            [70.0, 180.0],
            (76, 2),
        );
        assert!(mind.send_at_hero());
        assert!(mind.fighting());
        let npc = app
            .world_mut()
            .spawn((
                Transform::from_xyz(500.0, 0.0, 0.0),
                mind,
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                crate::crowd::InTheWay::of(0, 0, None),
                Walk::run(Vec3::new(600.0, 0.0, 0.0), None, 180.0),
            ))
            .id();
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 0.0, 0.0),
                Body::standing(),
                Talking {
                    creature: npc,
                    dialogue: Speech::Dialogue("dlg".into()),
                    open: false,
                    walks: None,
                    stops: 0,
                    first: false,
                },
            ))
            .id();
        app.update();
        let world = app.world();
        assert!(!world.get::<Talking>(hero).unwrap().open);
        assert!(world.get::<Walk>(npc).is_none());
        assert!(!world.get::<Mind>(npc).unwrap().fighting());
    }

    #[test]
    fn spawn_window_wraps_first_four_buttons_into_multi_row_container() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>();
        let font: Handle<Font> = Handle::default();
        let buttons = vec![
            ("One".into(), "f1".into()),
            ("Two".into(), "f2".into()),
            ("Three".into(), "f3".into()),
            ("Four".into(), "f4".into()),
            ("Five".into(), "f5".into()),
        ];
        let runs = vec![("Body".into(), WORDS)];
        let root = spawn_window(
            &mut app.world_mut().commands(),
            &font,
            (Some("Speaker"), None),
            (&runs, &buttons),
            Vec::new(),
        );
        app.world_mut().flush();

        let mut wrapped = app
            .world_mut()
            .query::<(&Node, &Children)>()
            .iter(app.world())
            .filter(|(node, _)| node.flex_wrap == FlexWrap::Wrap)
            .map(|(node, children)| (node.clone(), children.len()))
            .collect::<Vec<_>>();
        assert_eq!(wrapped.len(), 1);
        let (node, count) = wrapped.pop().unwrap();
        assert_eq!(count, SHOWN);
        assert_eq!(node.height, Val::Auto);
        assert_eq!(node.min_height, Val::Px(LINE + FOOT + BUTTON_FOOT));
        assert_eq!(node.row_gap, Val::Px(FOOT));
        assert_eq!(node.column_gap, Val::Px(BUTTON_GAP));
        assert!(app.world().get_entity(root).is_ok());
    }

    #[test]
    fn appended_text_records_concatenate_without_newline_and_carry_colour_state() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_resource::<scripts::Infos>()
            .init_resource::<scripts::Popups>()
            .init_resource::<scripts::ObjStates>()
            .init_resource::<scripts::BuildingStates>()
            .init_resource::<scripts::Healths>()
            .init_resource::<scripts::WorldRecords>()
            .insert_resource(Texts::of(&format!(
                "{} = <color=FFFFFF80>West: \n{} = Silver Creek\n",
                opensacred_data::text::message("PART_A"),
                opensacred_data::text::message("PART_B"),
            )));
        scripts::insert_test_scripts(
            app.world_mut(),
            &[
                (
                    "start.luau",
                    "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
                ),
                (
                    "append.luau",
                    "local F = {}\n\
                     F[\"Dialog:Append\"] = function()\n\
                       text { _1E = \"PART_A\" }\n\
                       text { _7C = true, _1E = \"PART_B\" }\n\
                       return true\n\
                     end\n\
                     return F",
                ),
            ],
        );
        let world = app.world_mut();
        let hero = world.spawn(hero::Body::standing()).id();
        open(world, (hero, hero), "Append", None);
        assert_eq!(world.resource::<Shown>().text, "West: Silver Creek");
        let yellow = crate::tooltip::argb(0xFFFF_FF80);
        let spans: Vec<(String, Color)> = world
            .query::<(&TextSpan, &TextColor)>()
            .iter(world)
            .map(|(span, colour)| (span.0.clone(), colour.0))
            .collect();
        assert_eq!(spans, vec![("West: Silver Creek".into(), yellow)]);
    }

    #[test]
    fn dialogue_frame_bottom_corners_overhang_10_px() {
        let pieces = frame_layout(WIDTH, 6.0, 6.0, Vec2::new(38.0, 18.0));
        assert_eq!(pieces[4].2.top, Val::Px(-11.0));
        assert_eq!(pieces[5].2.top, Val::Px(-11.0));
        assert_eq!(pieces[6].2.bottom, Val::Px(-10.0));
        assert_eq!(pieces[7].2.bottom, Val::Px(-10.0));
    }

    #[test]
    fn effect_at_plays_sfx_lines_at_unity_rate_factor() {
        use opensacred_data::sound::{Sound, SoundName};
        let mut world = World::new();
        world.init_resource::<Messages<crate::sfx::Play>>();
        world.insert_resource(Sfx::new(&Sound {
            samples: vec![9001],
            profiles: Vec::new(),
            music: Vec::new(),
            names: vec![SoundName {
                id: 9001,
                name: "SOUND_FX_BELL_SFX".into(),
            }],
        }));
        let speaker = world.spawn_empty().id();
        effect_at(&mut world, "BELL_SFX", Some(speaker));
        let plays: Vec<_> = world
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .collect();
        assert_eq!(plays.len(), 1);
        assert_eq!(plays[0].sound, crate::sfx::Of::Id(9001));
        assert_eq!(plays[0].at, Some(speaker));
        assert_eq!(plays[0].rate, (0.5, crate::sfx::Roll::None));
    }

    #[test]
    fn horse_talk_refused_while_mounted_or_on_ridden_horse() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<crate::hud::Pointer>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .init_resource::<Aim>()
            .init_resource::<Atmospheres>()
            .add_systems(Update, (pick, approach).chain());
        let world = app.world_mut();
        let trader = world
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (301, 7)),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Trades(opensacred_rules::quests::TRADER),
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        let horse = world
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (551, 4)),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                crate::stables::Stabled {
                    trader: "res:17317".into(),
                },
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        let hero = world
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                Body::standing(),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world
            .entity_mut(horse)
            .insert(crate::riding::Ridden::by(hero, None));

        // 1. Mounted hero clicking a horse trader does not start `Talking` or open `stables::Opened`.
        world.resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::ZERO);
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(trader);
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Talking>(hero).is_none());
        assert!(
            app.world()
                .get_resource::<crate::stables::Opened>()
                .is_none()
        );

        // 2. Unmounted hero clicking a `Ridden` stabled horse does not start `Talking`.
        let world = app.world_mut();
        world.entity_mut(hero).remove::<crate::riding::Seat>();
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(horse);
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear_just_pressed(MouseButton::Left);
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Talking>(hero).is_none());
        assert!(
            app.world()
                .get_resource::<crate::stables::Opened>()
                .is_none()
        );

        // 3. `approach` cancels `Talking { dialogue: Speech::Horses }` if target is `Ridden` or
        //    hero is mounted.
        let world = app.world_mut();
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        world.entity_mut(hero).insert(Talking {
            creature: horse,
            dialogue: Speech::Horses,
            open: false,
            walks: None,
            stops: 0,
            first: false,
        });
        app.update();
        assert!(app.world().get::<Talking>(hero).is_none());
        assert!(
            app.world()
                .get_resource::<crate::stables::Opened>()
                .is_none()
        );
    }

    #[test]
    fn talk_sits_above_world_map_and_blocks_under_higher_modals() {
        let mut world = World::new();
        let root = {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let entity = {
                let mut commands = Commands::new(&mut queue, &world);
                spawn_window(
                    &mut commands,
                    &Handle::default(),
                    (None, None),
                    (&Vec::new(), &[]),
                    Vec::new(),
                )
            };
            queue.apply(&mut world);
            entity
        };
        assert_eq!(world.get::<GlobalZIndex>(root).unwrap().0, 4);

        let run_dismiss = |enter: bool, setup: fn(&mut World)| -> bool {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(crate::controls::Controls::default())
                .add_systems(Update, dismiss);
            let mut keys = ButtonInput::<KeyCode>::default();
            let mut buttons = ButtonInput::<MouseButton>::default();
            if enter {
                keys.press(KeyCode::Enter);
            } else {
                buttons.press(MouseButton::Left);
            }
            app.insert_resource(keys);
            app.insert_resource(buttons);
            let creature = app.world_mut().spawn(Transform::default()).id();
            app.world_mut()
                .spawn((Transform::default(), Body::standing()));
            let ui_root = app.world_mut().spawn_empty().id();
            app.insert_resource(Shown {
                root: ui_root,
                creature,
                functions: Vec::new(),
                corpse: false,
                text: String::new(),
                labels: Vec::new(),
            });
            setup(app.world_mut());
            app.update();
            app.world().contains_resource::<Shown>()
        };

        type Case = (&'static str, fn(&mut World));
        let blocked_cases: [Case; 6] = [
            ("portals", |w| {
                w.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("purchase", |w| {
                w.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 10,
                });
            }),
            ("stables", |w| {
                w.insert_resource(crate::stables::Opened::for_test(
                    Entity::PLACEHOLDER,
                    Entity::PLACEHOLDER,
                ));
            }),
            ("exporting", |w| {
                w.insert_resource(State::new(crate::pause::Exporting::Shown));
            }),
            ("paused_still_without_map", |w| {
                w.insert_resource(State::new(crate::pause::Play::Paused));
                w.insert_resource(crate::pause::Still(true));
            }),
            ("paused_esc_even_with_map", |w| {
                w.insert_resource(State::new(crate::pause::Play::Paused));
                let mut map = crate::world_map::Map::default();
                map.shown = true;
                w.insert_resource(map);
                w.spawn(crate::esc_menu::Window);
            }),
        ];

        for (name, setup) in blocked_cases {
            assert!(
                run_dismiss(true, setup),
                "{name} must keep Shown open on Enter"
            );
            assert!(
                run_dismiss(false, setup),
                "{name} must keep Shown open on click"
            );
            // `choose` (button callback) must also stay blocked.
            let mut w = World::new();
            let ui_root = w.spawn_empty().id();
            let creature = w.spawn_empty().id();
            w.insert_resource(Shown {
                root: ui_root,
                creature,
                functions: vec!["dummy".into()],
                corpse: false,
                text: String::new(),
                labels: Vec::new(),
            });
            setup(&mut w);
            choose(&mut w, 0);
            assert!(
                w.contains_resource::<Shown>(),
                "{name} must block talk::choose"
            );
        }

        // Under `world_map::Map { shown: true }` + `Play::Paused` (no higher modal), Enter and
        // click dismiss `Shown`.
        let world_map_only = |w: &mut World| {
            w.insert_resource(State::new(crate::pause::Play::Paused));
            let mut map = crate::world_map::Map::default();
            map.shown = true;
            w.insert_resource(map);
        };
        assert!(!run_dismiss(true, world_map_only));
        assert!(!run_dismiss(false, world_map_only));
    }
}
