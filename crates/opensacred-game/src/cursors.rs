//! The cursor's looks over the world (docs/re/cursor.md): at each frame of a game, what lies under
//! the cursor (`under_cursor`, `attack`, `talk`, `pickup`, `doors`, `stargates::Gate`) chooses the
//! original's picture, as `cEngine::updateWorldCursor` (`0x611E70`) does: over a living foe the
//! sword, the bow with a bow or a crossbow in a hand, or the pistol with a gun (`MOUSE_ATTACK`,
//! `MOUSE_ATTACKA`, `MOUSE_GUN`); over another creature a trader's sign by its trades, else the
//! speech bubble where it has a dialogue (`MOUSE_TRADER`, `MOUSE_COMBO`, `MOUSE_BLACKSMITH`,
//! `MOUSE_HORSETRADER`, `MOUSE_DIALOG04`); the hand over an item, lying on the ground or still in
//! flight, over a door, an active stargate, a container that opens, a hidden stash or mouse event
//! (`stashes::cell_at_zero`, `stashes::find_unboxed`; text-only events keep `Look::Arrow` while
//! showing [`Named`]), and over teleports, stairs and `bin/treppe.bin` cells (`0x616AD0`,
//! `0xAB4498`); else, over the interface and outside a game, the arrow (`MOUSE_MAIN`); and the pin
//! while the world map's pin mode holds (`MOUSE_PUSHPIN`), else edge arrows at its screen edges
//! (`MOUSE_DIRN` …). `hud` puts the picture on the window. Beside the hand over an item, the item's
//! name, and over a stash its text.
//! The same choice tells the foe under the cursor ([`Foe`]), what the hover highlights
//! ([`Highlit`]) and whether the cursor glows ([`Glow`]).
//!
//! Over a horse that is no foe, its owner's and the riding's look and its description beside the
//! cursor ([`horse_look`]).
//!
//! An item's name is never red: no code sets the bit `0x20` of an item's `+0x14`.

use bevy::picking::hover::HoverMap;
use bevy::prelude::*;
use bevy::text::LineHeight;
use opensacred_rules::drops::Dropped;
use opensacred_rules::fight::Holds;
use opensacred_rules::quests;

use crate::ai::Mind;
use crate::buildings::Buildings;
use crate::drops::{Lying, Tables};
use crate::fight::{Health, Holding};
use crate::fixed_step::LoadTracked as _;
use crate::forms::Forms;
use crate::game::{AppState, FONT};
use crate::hero::Body;
use crate::hud::Pointer;
use crate::lines::Texts;
use crate::npcs::{Dies, Door, Npcs, Talk, TextName, Trades};
use crate::terrain::{Heights, Level};
use crate::{paths, pick};

/// Creature `+0x1F4` flag suppressing the dialogue cursor (`cEngine::updateWorldCursor`,
/// `0x612685`), even when the creature carries a `Talk` component.
const NO_DIALOGUE_CURSOR: u32 = 0x4_0000;

/// A picture of the cursor's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Look {
    /// The arrow, the menus' and the world's where nothing else is chosen.
    #[default]
    Arrow,
    Hand,
    Sword,
    Bow,
    Gun,
    Talk,
    Merchant,
    Combo,
    Smith,
    HorseTrader,
    /// The world map's pin's mode (#1569).
    Pushpin,
    /// The world map's edge, its arrow (#2933).
    Edge(Edge),
    /// A horse to ride, another's to steal, one the hero may not ride, and another's that it may
    /// not ride to steal (#2936).
    Ride,
    StealHorse,
    CantRide,
    StealHorseFail,
}

/// An edge of the world map's screen, or a corner, whose arrow the cursor shows as the map
/// scrolls that way (`0x6C7920`, `MOUSE_DIRNW` …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    NorthWest,
    North,
    NorthEast,
    West,
    East,
    SouthWest,
    South,
    SouthEast,
}

impl Edge {
    /// Its arrow's texture and the arrow's point within it, the opposite of the offset at which
    /// the map pushes it (`0x6C7540`).
    fn arrow(self) -> (&'static str, (u16, u16)) {
        match self {
            Edge::NorthWest => ("mouse_dirnw", (0, 0)),
            Edge::North => ("mouse_dirn", (16, 0)),
            Edge::NorthEast => ("mouse_dirne", (32, 0)),
            Edge::West => ("mouse_dirw", (0, 16)),
            Edge::East => ("mouse_dire", (40, 16)),
            Edge::SouthWest => ("mouse_dirsw", (0, 32)),
            Edge::South => ("mouse_dirs", (16, 40)),
            Edge::SouthEast => ("mouse_dirse", (32, 32)),
        }
    }
}

impl Look {
    pub const ALL: [Look; 23] = [
        Look::Arrow,
        Look::Hand,
        Look::Sword,
        Look::Bow,
        Look::Gun,
        Look::Talk,
        Look::Merchant,
        Look::Combo,
        Look::Smith,
        Look::HorseTrader,
        Look::Pushpin,
        Look::Edge(Edge::NorthWest),
        Look::Edge(Edge::North),
        Look::Edge(Edge::NorthEast),
        Look::Edge(Edge::West),
        Look::Edge(Edge::East),
        Look::Edge(Edge::SouthWest),
        Look::Edge(Edge::South),
        Look::Edge(Edge::SouthEast),
        Look::Ride,
        Look::StealHorse,
        Look::CantRide,
        Look::StealHorseFail,
    ];

    /// Its texture's name, as the converter names the file.
    pub fn texture(self) -> &'static str {
        match self {
            Look::Arrow => opensacred_data::texture::CURSOR,
            Look::Hand => "mouse_action",
            Look::Sword => "mouse_attack",
            Look::Bow => "mouse_attacka",
            Look::Gun => "mouse_gun",
            Look::Talk => "mouse_dialog04",
            Look::Merchant => "mouse_trader",
            Look::Combo => "mouse_combo",
            Look::Smith => "mouse_blacksmith",
            Look::HorseTrader => "mouse_horsetrader",
            Look::Pushpin => "mouse_pushpin",
            Look::Edge(edge) => edge.arrow().0,
            Look::Ride => "mouse_ride",
            Look::StealHorse => "mouse_stealhorse",
            Look::CantRide => "mouse_cantride",
            Look::StealHorseFail => "mouse_stealhorsefail",
        }
    }

    /// Its point within its picture, at the scale 1: the pin's middle, which the original
    /// draws 16 pixels up and left of the pointer, and each edge's arrow's tip (`0x6C7540`), the
    /// others' corner.
    pub fn spot(self) -> (u16, u16) {
        match self {
            Look::Pushpin => (16, 16),
            Look::Edge(edge) => edge.arrow().1,
            _ => (0, 0),
        }
    }

    /// The side of the square of its texture that the cursor shows: the edges' arrows' up to
    /// 43 × 43 within 48, the others' within the top left 32 (docs/re/cursor.md, "The
    /// textures").
    pub fn side(self) -> usize {
        match self {
            Look::Edge(_) => 48,
            _ => 32,
        }
    }

    /// Its name in the overlay and the state.
    pub fn name(self) -> &'static str {
        match self {
            Look::Arrow => "arrow",
            Look::Hand => "hand",
            Look::Sword => "sword",
            Look::Bow => "bow",
            Look::Gun => "gun",
            Look::Talk => "talk",
            Look::Merchant => "merchant",
            Look::Combo => "combo",
            Look::Smith => "smith",
            Look::HorseTrader => "horse-trader",
            Look::Pushpin => "pushpin",
            Look::Edge(Edge::NorthWest) => "edge-nw",
            Look::Edge(Edge::North) => "edge-n",
            Look::Edge(Edge::NorthEast) => "edge-ne",
            Look::Edge(Edge::West) => "edge-w",
            Look::Edge(Edge::East) => "edge-e",
            Look::Edge(Edge::SouthWest) => "edge-sw",
            Look::Edge(Edge::South) => "edge-s",
            Look::Edge(Edge::SouthEast) => "edge-se",
            Look::Ride => "ride",
            Look::StealHorse => "steal-horse",
            Look::CantRide => "cant-ride",
            Look::StealHorseFail => "steal-horse-fail",
        }
    }
}

/// The cursor over a horse that is no foe (`0x611E70`'s horse branch, #2936), its owner `owner`,
/// whether the hero `may` ride it, whether the hero `rides` now and whether Shift is held: where
/// it may not, another NPC's the theft refused and any other's the horseshoe crossed; where it
/// may, a trader's the horse trader's, another's the theft, and the hero's own or one of no owner
/// the ride, but while the hero rides only with Shift held, else the arrow.
fn horse_look(owner: crate::riding::Owner, may: bool, rides: bool, shift: bool) -> Look {
    use crate::riding::Owner;
    match (may, owner) {
        (false, Owner::Another) => Look::StealHorseFail,
        (false, _) => Look::CantRide,
        (true, Owner::Trader) => Look::HorseTrader,
        (true, Owner::Another) => Look::StealHorse,
        (true, Owner::None | Owner::Hero) if rides && !shift => Look::Arrow,
        (true, Owner::None | Owner::Hero) => Look::Ride,
    }
}

/// The horse under the cursor whose description shows at its pick-box anchor (`0x611E70`,
/// `0x426650`), alive and not the hero's own, with its top-left anchor in `Frame::Screen`
/// coordinates.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Described(pub Option<(Entity, Vec2)>);

/// Fraction across a horse's screen pick box and pixels above its top edge for the horse
/// description anchor (`0x611E70`, `0x89090C`; docs/re/cursor.md, "The horses' looks").
const HORSE_TIP_FRAC: f32 = 0.75;
const HORSE_TIP_UP: f32 = 32.0;

/// The description of the horse under the cursor, at its pick-box anchor (`0x55C9F0`, style
/// `0x20B`, `0x75B390`), made as the horse comes under it and taken away as it leaves; anchored
/// in `Frame::Screen` coordinates.
#[derive(Component)]
struct HorseTip;

/// Shows the description of the horse that [`Described`] names at its pick-box anchor.
fn describe_horse(
    mut commands: Commands,
    described: Res<Described>,
    (images, assets, texts): (
        Res<crate::bar::UiImages>,
        Res<AssetServer>,
        Option<Res<Texts>>,
    ),
    sheet: crate::riding::HorseSheet,
    (parents, tips): (Query<&ChildOf>, Query<Entity, With<HorseTip>>),
    mut shown: Local<Option<(Entity, Vec2)>>,
) {
    let wanted = described.0;
    if wanted == *shown {
        return;
    }
    for tip in &tips {
        let root = parents.get(tip).map_or(tip, ChildOf::parent);
        commands.entity(root).despawn();
    }
    *shown = wanted;
    let Some((horse, at)) = wanted else {
        return;
    };
    let Some(lines) = sheet.lines(horse, texts.as_deref()) else {
        return;
    };
    let panel =
        crate::tooltip::spawn_lines_tip_left(&mut commands, (&images, &assets), (&lines, at));
    commands.entity(panel).insert(HorseTip);
}

/// The picture the cursor shows.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown(pub Look);

/// The living foe under the cursor picked by `under_cursor`, whose panel the interface shows
/// (`foe_panel`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Foe(pub Option<Entity>);

/// The entities currently pulsed by `hover` (`+0x14` bit `0x20000000`, `0x611E70`, `0x4263C0`,
/// `0x62FE03`; docs/re/cursor.md, "The point, the size, the tint and the buttons"): a hovered
/// foe (and its ridden horse, when mounted), container, door, or signpost.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Highlit(pub [Option<Entity>; 2]);

/// Whether the cursor glows (`hud`): the right button's selected art may be made now and
/// admits what lies under the cursor, nothing on the cursor (`0x612DE3`: `0x580DF0`, `0x51D840`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Glow(pub bool);

/// What lies under the cursor (`under_cursor`) that an art's launch asks for ([`admits`]): a foe,
/// the hero, a follower, another living creature, or a dead creature, as the right button picks
/// them (`making::aim`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Under {
    foe: bool,
    hero: bool,
    /// A follower of the hero alive, its friend (`0x5490B0`, #3124).
    friend: bool,
    /// A creature alive but a hero, whatever its side, over which an art on a friend is refused
    /// but the Daemon's forms (`making::aim`).
    creature: bool,
    dead: bool,
    /// The level of the creature picked, or of the corpse where it lies.
    level: Option<Level>,
}

/// Whether an art of the launch type `launch` (`making::launch`) admits what lies `under` the
/// cursor (`0x51D840`), as the right button makes it there (`making::aim`): an art on an enemy a
/// foe; on a friend (the type 2) the hero himself, his follower (#3124) or no creature, where the
/// launch test makes the hero its target (#4046), and any creature for the Daemon's forms
/// (`opensacred_rules::arts::forms`, its type 2 case); on the dead (the type 4) a dead creature
/// (#2938); one on the ground, on its maker or of any target anything (`opensacred_rules::arts::aim`).
/// The hero stands on the level `maker`, and `point` is the floor under the cursor; the launch
/// test refuses a target or a point on another level (`opensacred_rules::arts::launch_refused`).
fn admits(art: u16, launch: Option<u8>, under: Under, (maker, point): (Level, Level)) -> bool {
    let Some(launch) = launch else {
        return false;
    };
    let aimed = opensacred_rules::arts::aim(
        art,
        Some(launch),
        false,
        opensacred_rules::arts::Under {
            maker: under.hero,
            hostile: under.foe.then_some(()),
            dead: under.dead.then_some(()),
            alive: under.creature.then_some(()),
            friend: under.friend.then_some(()),
            creature: under.creature,
        },
    );
    let target = match launch {
        3 => Some(point),
        _ if aimed == opensacred_rules::arts::Aim::Itself => None,
        _ => under.level,
    };
    aimed.admitted() && !opensacred_rules::arts::launch_refused(launch, maker, target)
}

/// What is under the hand, whose name shows beside the cursor: an item, and the name of the
/// game's texts that the scripts gave it (`npcs::TextName`), or a hidden stash's text's name
/// alone (#1518).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
struct Named(Option<(Option<Dropped>, Option<String>)>);

impl Named {
    /// The item's name ([`item_name`]), of the item maker's name where `tables` are given; a
    /// stash's text.
    fn shown<'a>(&self, texts: &'a Texts, tables: Option<&Tables>) -> Option<&'a str> {
        match self.0.as_ref()? {
            (Some(dropped), text) => item_name(texts, tables, dropped, text.as_deref()),
            (None, text) => texts
                .named(text.as_deref()?)
                .filter(|name| !name.is_empty()),
        }
    }
}

/// The name of the item `dropped`, its object's key's text (`0x44A250`): the text of its text
/// name `text` where the scripts gave it one, which may have none, else of the key its object
/// came with where it has a text ([`Dropped::name_key`], a carried hero's item, #2390), else of
/// the name that the item maker gave it where it made it ([`Tables::made_name`], #1424), else its
/// type's; none for an empty one.
pub(crate) fn item_name<'a>(
    texts: &'a Texts,
    tables: Option<&Tables>,
    dropped: &Dropped,
    text: Option<&str>,
) -> Option<&'a str> {
    if text.is_none()
        && dropped.name_key != 0
        && let Some(name) = texts.id(dropped.name_key & 0x7FFF_FFFF)
    {
        return Some(name).filter(|name| !name.is_empty());
    }
    let key = text.map(str::to_owned).unwrap_or_else(|| {
        tables
            .and_then(|tables| tables.made_name(texts, dropped))
            .unwrap_or_else(|| dropped.item.to_string())
    });
    texts.named(&key).filter(|name| !name.is_empty())
}

/// The item's name's place from the cursor, in the original's pixels, and its size: the
/// tooltips' (seen, #1777: a set's helm's name of 21 characters 162 pixels wide at 1024 × 768,
/// as the tooltip's line of the same name).
const NAME_OFFSET: Vec2 = Vec2::new(24.0, 16.0);
const NAME_SIZE: f32 = crate::tooltip::FONT_SIZE;
/// An unboxed mouse event's hover quad (`0x612973`–`0x612A6C`, `0x646580`): a 2-pixel padded
/// `0x7F7F7F7F` quad from `(cx + 38, cy - 2)` behind white font-3 text at `(cx + 40, cy)`.
const EVENT_OFFSET: Vec2 = Vec2::new(38.0, -2.0);
const EVENT_PAD: f32 = 2.0;
const EVENT_BG: u32 = 0x7F7F_7F7F;

/// The node of the item's name beside the cursor.
#[derive(Component)]
struct NameTag;

/// The cursor over a living foe, by what the hero holds: a gun in either hand the pistol
/// (`0x54A340`), else a bow or a crossbow the bow (`0x54A2A0`), but in the Vampiress's night's
/// form, else the sword.
fn foe_look(holds: Option<&Holds>, by_night: bool) -> Look {
    match holds {
        Some(holds) if holds.gun => Look::Gun,
        Some(holds) if holds.ranged && !by_night => Look::Bow,
        _ => Look::Sword,
    }
}

/// The cursor over a creature that is no foe, by its trades (`+0x200`) and whether it has a
/// dialogue it may be spoken to in now, in the original's order: the merchants, the combat
/// masters, the smiths, the horse trader, then the speech bubble.
fn creature_look(trades: u32, dialogue: bool) -> Option<Look> {
    [
        (quests::MERCHANT, Look::Merchant),
        (quests::WIZARD, Look::Combo),
        (quests::SMITH, Look::Smith),
        (quests::TRADER, Look::HorseTrader),
    ]
    .into_iter()
    .find(|&(bit, _)| trades & bit != 0)
    .map(|(_, look)| look)
    .or(dialogue.then_some(Look::Talk))
}

/// The cursor's look at each frame: the arrow outside a game, while a dialogue's window shows and
/// over the interface; else by what `under_cursor` picks (`0x626C50`): a living foe its weapons'
/// look, a horse its riding/owner look, another creature its trader or dialogue look, an item, a
/// door, an active stargate (`stargates::Gate`), a container that opens, a boxed mouse event (hand
/// alone, `0x611FB8`, `0x612CBC`), or with nothing picked an unboxed mouse event/hidden stash
/// (`stashes::cell_at_zero` / `stashes::find_unboxed`; text-only events return `Look::Arrow` while
/// keeping [`Named`]), then the teleport or stairs of the cell a click sends the hero to (`pick`);
/// the pin or edge arrow while the world map's pin mode or edges hold.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their \
              filters"
)]
fn choose(
    (mut shown, mut named, mut foe_shown, mut highlit): (
        ResMut<Shown>,
        ResMut<Named>,
        ResMut<Foe>,
        ResMut<Highlit>,
    ),
    (state, window, pointer, map, ui_scale, windows): (
        Option<Res<State<AppState>>>,
        Option<Res<crate::talk::Shown>>,
        Res<Pointer>,
        Option<Res<crate::world_map::Map>>,
        Option<Res<UiScale>>,
        Query<&Window>,
    ),
    (hovered, nodes, held): (
        Option<Res<HoverMap>>,
        Query<(), With<Node>>,
        Option<Res<crate::frame::HeldBack>>,
    ),
    ((under_cursor, under_rect), (hero_ids, followers, bearers), owners, mut described, keys): (
        (
            Res<crate::under_cursor::UnderCursor>,
            Option<Res<crate::under_cursor::UnderCursorRect>>,
        ),
        (
            Query<Entity, With<Body>>,
            Query<&crate::followers::Follower>,
            Query<&crate::effects::Effects>,
        ),
        crate::riding::HorseOwners,
        ResMut<Described>,
        crate::controls::Keys,
    ),
    cameras: Query<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
    (npcs, forms, lines): (Option<Res<Npcs>>, Option<Res<Forms>>, crate::talk::Lines),
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &Mind,
            &Health,
            Option<&Talk>,
            Option<&Trades>,
        ),
        Without<Dies>,
    >,
    (items, doors, gates, containers, specials, stashes, corpses): (
        Query<(&Lying, Option<&TextName>)>,
        Query<(), With<Door>>,
        Query<(), With<crate::stargates::Gate>>,
        Query<&crate::containers::Container>,
        Query<&crate::npcs::Special>,
        Query<(Entity, &crate::stashes::Stash)>,
        Query<(&crate::npcs::Corpse, Option<&Talk>, Option<&Trades>)>,
    ),
    (heights, buildings, data, dungeons, ways, ridden): (
        Option<Res<Heights>>,
        Option<Res<Buildings>>,
        Option<Res<crate::game::Data>>,
        Option<Res<crate::daynight::Dungeons>>,
        Query<&crate::crowd::InTheWay>,
        Query<&crate::riding::Ridden>,
    ),
    heroes: Query<(
        Option<&Holding>,
        &Transform,
        &Body,
        Option<&crate::effects::Effects>,
        Option<&crate::riding::Seat>,
    )>,
    (selected, arts, pack, mut glow): (
        Res<crate::making::Selected>,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::pickup::Pack>>,
        ResMut<Glow>,
    ),
) {
    let in_game = state.is_some_and(|state| *state.get() == AppState::InGame);
    // Over a node of the interface, or where a window holds the world's clicks back (the quest
    // book's pages and bookmarks, which the pointer's picking passes through, #2507).
    let over_interface = held.is_some_and(|held| held.held())
        || hovered.is_some_and(|hovered| {
            hovered
                .values()
                .flat_map(|hits| hits.keys())
                .any(|&entity| nodes.contains(entity))
        });
    let ray = pointer
        .0
        .zip(cameras.single().ok())
        .and_then(|(cursor, (camera, view))| camera.viewport_to_world(view, cursor).ok());
    let carrying = pack.as_deref().is_some_and(|pack| pack.held.is_some());
    let hero = heroes.iter().next();
    let in_world = ray.is_some()
        && in_game
        && window.is_none()
        && !over_interface
        && !carrying
        && hero.is_some();
    let mut item = None;
    let mut stash_text_only = false;
    let mut foe_under = None;
    let mut foe_horse = None;
    let mut container_under = None;
    let mut door_under = None;
    let mut special_under = None;
    let mut described_horse = None;
    let mut target_under = None;
    let mut under = Under::default();
    let look = match (ray, hero) {
        (Some(ray), Some(hero)) if in_world => {
            let (holding, _, hero_body, ..) = hero;
            let picked = under_cursor.0;
            let by_night = forms.as_deref().is_some_and(Forms::by_night);
            // A living creature that the cursor picks: a ridden horse whose rider is not the hero
            // redirects to its rider (`0x611E70`; docs/re/cursor.md), so picking a mounted foe's
            // horse or Alt label sets `Foe` on the rider.
            let target = picked.map(|entity| {
                ridden
                    .get(entity)
                    .ok()
                    .filter(|ridden| !hero_ids.contains(ridden.rider))
                    .map_or(entity, |ridden| ridden.rider)
            });
            target_under = target;
            let creature = target.and_then(|entity| {
                let (_, _, mind, health, talk, trades) = creatures.get(entity).ok()?;
                (health.current > 0).then_some((entity, mind, talk, trades))
            });
            let under_level = target
                .and_then(|entity| {
                    crate::npcs::level_of(
                        ways.get(entity).ok(),
                        ridden.get(entity).ok(),
                        corpses.get(entity).ok().map(|(corpse, ..)| corpse),
                    )
                })
                .or_else(|| {
                    picked.and_then(|entity| {
                        crate::npcs::level_of(
                            ways.get(entity).ok(),
                            ridden.get(entity).ok(),
                            corpses.get(entity).ok().map(|(corpse, ..)| corpse),
                        )
                    })
                });
            let hero_floor = heights
                .as_deref()
                .map_or(0, |heights| heights.floor_number(hero_body.level()));
            let target_floor = heights
                .as_deref()
                .map_or(0, |heights| heights.floor_number(under_level.flatten()));
            // On building floor 2 or above, creatures and corpses on another floor are ignored
            // after storing the picked target for step-8 glow (`0x61227F`–`0x612293`;
            // docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)").
            let floor_ok = hero_floor < 2 || hero_floor == target_floor;
            // Not followed (#6945): in a network game (0x182EBEC), Shift over another peaceful
            // player's hero (+0x200 bit 0x40, 0x548FB0) sets hover highlight alone (0x611E70).
            let raw_foe = creature
                .filter(|(_, mind, ..)| mind.hostile())
                .map(|(entity, ..)| entity);
            foe_under = raw_foe.filter(|_| floor_ok);
            foe_horse = foe_under.and_then(|rider| {
                picked.filter(|&entity| {
                    entity != rider && ridden.get(entity).is_ok_and(|ridden| ridden.rider == rider)
                })
            });
            under = Under {
                foe: raw_foe.is_some(),
                hero: picked.is_some_and(|entity| hero_ids.contains(entity)),
                friend: creature.is_some_and(|(entity, ..)| {
                    followers
                        .get(entity)
                        .is_ok_and(|follower| hero_ids.contains(follower.master))
                }),
                creature: creature.is_some_and(|(entity, ..)| !hero_ids.contains(entity)),
                dead: picked.is_some_and(|entity| corpses.contains(entity)),
                level: under_level,
            };
            let living_look =
                |(entity, mind, talk, trades): (Entity, &Mind, Option<&Talk>, Option<&Trades>)| {
                    // None over a deaf one (`+0x200` bit `0x10`, `0x612692`) or one carrying
                    // `+0x1F4` bit `0x40000` (`0x612685`).
                    let dialogue = !mind.thinks.deaf()
                        && mind.flags & NO_DIALOGUE_CURSOR == 0
                        && (crate::talk::dialogue_of(talk, mind, npcs.as_deref()).is_some()
                            || (crate::talk::generic(talk, mind)
                                && lines.line(entity, mind).is_some()));
                    creature_look(trades.map_or(0, |trades| trades.0), dialogue)
                };
            let foe = foe_under.map(|_| foe_look(holding.map(|holding| &holding.0), by_night));
            // A horse that is no foe, by its owner and whether the hero may ride it; its
            // description beside the cursor unless it is the hero's own (`0x61200D`, without the
            // floor-2+ creature gate; #2936). Slain horses stay out of this branch
            // (docs/decisions/interface.md, "Dead horses show default arrow cursor").
            let horse = creature
                .filter(|(_, mind, ..)| !mind.hostile())
                .and_then(|(entity, ..)| Some((entity, owners.of(entity)?)));
            let rides = hero.4.is_some_and(|seat| seat.ridden().is_some());
            let shift = keys.pressed(crate::controls::Action::Walk);
            let screen_offset = windows.single().ok().map_or(0.0, |window| {
                let scale = ui_scale.as_deref().map_or(1.0, |scale| scale.0).max(0.01);
                (window.width() / scale - crate::bar::SCREEN.x) / 2.0
            });
            let horse_anchor = match under_rect.as_deref().and_then(|rect| rect.0) {
                Some(rect) => Vec2::new(
                    (rect.at[0] + HORSE_TIP_FRAC * rect.size[0]).trunc() - screen_offset,
                    rect.at[1] - HORSE_TIP_UP,
                ),
                None => Vec2::new(0.0, -HORSE_TIP_UP),
            };
            described_horse = horse
                .filter(|(_, (owner, _))| *owner != crate::riding::Owner::Hero)
                .map(|(entity, _)| (entity, horse_anchor));
            let horse = horse.map(|(_, (owner, may))| horse_look(owner, may, rides, shift));
            // A dead creature whose dialogue holds its body, or with trader flags, routes through
            // the non-hostile creature branch (`0x611E70`, `0x612685`; docs/re/cursor.md,
            // "The chooser's tests, in order (`0x611E70`)").
            let corpse_talk = || {
                if !floor_ok {
                    return None;
                }
                let (corpse, talk, trades) = corpses.get(picked?).ok()?;
                let dialogue = corpse.flags & NO_DIALOGUE_CURSOR == 0 && talk.is_some();
                creature_look(trades.map_or(0, |trades| trades.0), dialogue)
            };
            foe.or(horse)
                .or_else(|| creature.filter(|_| floor_ok).and_then(living_look))
                .or_else(corpse_talk)
                .or_else(|| {
                    let (lying, text) = items.get(picked?).ok()?;
                    item = Some((Some(lying.dropped.clone()), text.map(|text| text.0.clone())));
                    Some(Look::Hand)
                })
                .or_else(|| {
                    let entity = picked?;
                    doors.contains(entity).then(|| {
                        door_under = Some(entity);
                        Look::Hand
                    })
                })
                // Active stargates show the open hand (docs/decisions/interface.md, "Clicking an
                // active stargate walks to its portal cell").
                .or_else(|| gates.contains(picked?).then_some(Look::Hand))
                // A container that opens, not one emptied (`0x612843`, #1380).
                .or_else(|| {
                    let entity = picked?;
                    containers.get(entity).ok()?.opens().then(|| {
                        container_under = Some(entity);
                        Look::Hand
                    })
                })
                // A signpost or bounty board (`4993..=4999`, `cSpecial3D`, `items.pak` bit 5 set
                // and bit 22 set; `0x4263C0`): hand and hover highlight without a hover name label.
                .or_else(|| {
                    let entity = picked?;
                    specials
                        .get(entity)
                        .ok()
                        .is_some_and(crate::npcs::Special::is_signpost)
                        .then(|| {
                            special_under = Some(entity);
                            Look::Hand
                        })
                })
                // A boxed mouse event (`0x611FB8` -> `0x612CBC`) shows the hand alone without
                // drawing hover text or checking `has_function`.
                .or_else(|| {
                    let entity = picked?;
                    stashes.contains(entity).then_some(Look::Hand)
                })
                // With nothing picked, an unboxed mouse event or hidden stash at height 0 on the
                // hero's layer (`0x612909`–`0x612A88`, `0x634C50`, `stashes::find_unboxed`): a
                // text-only event (`!has_function`) keeps `Look::Arrow` while showing its text.
                .or_else(|| {
                    if picked.is_some() {
                        return None;
                    }
                    let cell = crate::stashes::cell_at_zero(ray)?;
                    let (_, _, body, ..) = hero;
                    let (_, stash) = crate::stashes::find_unboxed(
                        heights.as_deref()?,
                        body.level(),
                        cell,
                        stashes.iter(),
                    )?;
                    item = Some((None, Some(stash.text.clone())));
                    if stash.has_function {
                        Some(Look::Hand)
                    } else {
                        stash_text_only = true;
                        Some(Look::Arrow)
                    }
                })
                .or_else(|| {
                    if picked.is_some() {
                        return None;
                    }
                    let (heights, buildings) = (heights.as_deref()?, buildings.as_deref()?);
                    let (_, transform, body, ..) = hero;
                    let height = transform.translation.y;
                    let picked = pick::pick(ray, heights, buildings, (height, body.level()))?;
                    let cell = paths::cell_of(picked.point.x, picked.point.z);
                    let floor = heights.floor_number(picked.level);
                    let sends = data
                        .as_deref()
                        .is_some_and(|data| data.0.tables.stair_to(cell, floor).is_some());
                    (sends || heights.beckons(cell, picked.level)).then_some(Look::Hand)
                })
                .unwrap_or_default()
        }
        _ => Look::Arrow,
    };
    // The world map's pin's mode shows the pin (`0x6C8140`), and its edges their arrows
    // (`0x6C7920`, #2933).
    let look = match map.as_deref() {
        Some(map) if map.pin_mode() => Look::Pushpin,
        Some(map) => map.edge().map_or(look, Look::Edge),
        None => look,
    };
    shown.set_if_neq(Shown(look));
    let map_override = matches!(look, Look::Pushpin | Look::Edge(_));
    named.set_if_neq(Named(
        item.filter(|_| look == Look::Hand || (stash_text_only && !map_override)),
    ));
    foe_shown.set_if_neq(Foe(foe_under));
    highlit.set_if_neq(Highlit([
        foe_under
            .or(container_under)
            .or(door_under)
            .or(special_under),
        foe_horse,
    ]));
    described.set_if_neq(Described(described_horse));
    // Not followed (#6975): in a network game (0x182EBEC), hovering a party portrait in
    // cUI_NetPortrait (+0xCC, omitted from 0x75AA90) supplies that party member's creature id via
    // 0x75B360 -> 0x6D90E0 as the step-8 glow target (0x612D41).
    let glows = in_world
        && selected.0.zip(arts.as_deref()).is_some_and(|(art, arts)| {
            let effects = hero.and_then(|(.., effects, _)| effects);
            let riding =
                hero.and_then(|(holding, .., seat)| crate::riding::riding_with(seat, holding));
            let class = hero
                .and_then(|(holding, ..)| holding)
                .map_or(0, |holding| holding.class);
            // The art of the hero's form for the selected one (`0x552370`).
            let art = opensacred_rules::arts::right_button(art, arts.kind, |key| {
                effects.is_some_and(|effects| effects.holds_any(&[key]))
            });
            let launch = crate::making::launch(arts, art);
            let mortar =
                opensacred_rules::arts::style(art) == Some(opensacred_rules::arts::Style::Mortar);
            // The picked world point and its floor (`hero::order_target`, matching `making::aim`),
            // falling back to flat `pick::at_height` when `Buildings` is absent.
            let picked_ground = |transform: &Transform, body: &Body, ray: Ray3d| {
                heights.as_deref().zip(buildings.as_deref()).map_or_else(
                    || (pick::at_height(ray, transform.translation.y), body.level()),
                    |(heights, buildings)| {
                        crate::hero::order_target(
                            ray,
                            heights,
                            buildings,
                            data.as_deref().map(|data| &data.0.tables),
                            (transform.translation.y, body.level()),
                        )
                    },
                )
            };
            // The art's point, the foe's place for the mortar, else the picked ground under the
            // cursor, on the hero's floor and reached where it must be: the mortar's way, a
            // point's of the launch type 3 (`0x51D840`).
            let reached = || {
                let (Some((_, transform, body, ..)), Some(heights), Some(ray)) =
                    (hero, heights.as_deref(), ray)
                else {
                    return false;
                };
                let (here, level) = (transform.translation, body.level());
                let ground = || picked_ground(transform, body, ray);
                let walkable = |cell| heights.walkable_on(cell, level);
                let dungeon = dungeons
                    .as_deref()
                    .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
                // The line of the straight way's test with the flyer's flag (`0x51D840`, #3358).
                let flown = |cell| {
                    heights
                        .straight_level(cell, level)
                        .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
                };
                if !mortar {
                    return crate::making::point_reached(
                        (here, level),
                        ground(),
                        (flown, walkable),
                    );
                }
                let point = foe_under
                    .and_then(|foe| {
                        let (_, at, ..) = creatures.get(foe).ok()?;
                        let on = ways.get(foe).map_or(level, |way| way.level);
                        Some((at.translation(), on))
                    })
                    .unwrap_or_else(ground);
                crate::making::mortar_reaches((here, level), point, dungeon, flown)
            };
            // An art on an enemy, a line of sight or a way to it (`0x51DD7B`, #3361).
            let foe_reached = || {
                let (Some((_, transform, body, ..)), Some(heights), Some(foe)) =
                    (hero, heights.as_deref(), foe_under)
                else {
                    return false;
                };
                let here = transform.translation;
                creatures.get(foe).is_ok_and(|(_, at, ..)| {
                    crate::making::enemy_reached(
                        (here, body.level()),
                        at.translation(),
                        heights,
                        dungeons
                            .as_deref()
                            .is_some_and(|dungeons| dungeons.holds(here.x, here.z)),
                    )
                })
            };
            // The hero's level, and the floor under the cursor of a point of the launch type 3
            // (`0x51D840`), as `making::aim` picks it.
            let level = hero.and_then(|(_, _, body, ..)| body.level());
            let point = if launch == Some(3) {
                hero.zip(ray)
                    .map_or(level, |((_, transform, body, ..), ray)| {
                        picked_ground(transform, body, ray).1
                    })
            } else {
                level
            };
            let standing =
                hero.zip(heights.as_deref())
                    .map(|((_, transform, body, ..), heights)| {
                        crate::making::standing(heights, transform.translation, body.level())
                    });
            // A spell's lock on the effects of the living creature under the cursor, its
            // redirected target (`0x51DA76`).
            let target = target_under.filter(|&entity| {
                !hero_ids.contains(entity)
                    && creatures
                        .get(entity)
                        .is_ok_and(|(_, _, _, health, ..)| health.current > 0)
            });
            let locks = crate::making::lock_holder(
                (art, launch),
                effects,
                target.map(|entity| bearers.get(entity).ok()),
            );
            crate::making::may_make(
                arts,
                art,
                (effects, locks, (pack.as_deref(), class), riding),
                standing,
            )
            .is_ok()
                && admits(art, launch, under, (level, point))
                && (!(mortar || launch == Some(3)) || reached())
                && (launch != Some(1) || foe_reached())
        });
    glow.set_if_neq(Glow(glows));
}

/// The item's name or unboxed mouse-event text beside the cursor (`0x611E70`, `0x612973`–`0x612A6C`):
/// a lying item draws at `(cx + 24, cy + 16)` in font 1 (`NAME_SIZE`) in its item-name colour; an
/// unboxed mouse event draws a 2-pixel padded `0x7F7F7F7F` quad at `(cx + 38, cy - 2)` behind white
/// font-3 text (`place_names::SIZE` / `place_names::LINE`, no wrap).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn name_tag(
    mut commands: Commands,
    named: Res<Named>,
    pointer: Res<Pointer>,
    ui_scale: Res<UiScale>,
    (texts, tables, assets): (Option<Res<Texts>>, Option<Res<Tables>>, Res<AssetServer>),
    mut tags: Query<
        (
            Entity,
            &mut Node,
            &mut BackgroundColor,
            &mut Text,
            &mut TextFont,
            &mut LineHeight,
            &mut TextColor,
        ),
        With<NameTag>,
    >,
) {
    let name = texts
        .as_deref()
        .and_then(|texts| named.shown(texts, tables.as_deref()));
    let (Some(name), Some(at)) = (name, pointer.0) else {
        for (tag, ..) in &tags {
            commands.entity(tag).despawn();
        }
        return;
    };
    let is_event = matches!(named.0, Some((None, Some(_))));
    let (offset, padding, bg, colour, font_size, line_height) = if is_event {
        (
            EVENT_OFFSET,
            UiRect::all(Val::Px(EVENT_PAD)),
            BackgroundColor(crate::tooltip::argb(EVENT_BG)),
            Color::WHITE,
            FontSize::Px(crate::place_names::SIZE),
            LineHeight::Px(crate::place_names::LINE),
        )
    } else {
        let colour = named
            .0
            .as_ref()
            .and_then(|(dropped, _)| dropped.as_ref())
            .zip(tables.as_deref())
            .map_or(Color::WHITE, |(dropped, tables)| {
                crate::tooltip::argb(crate::tooltip::name_colour(tables, dropped))
            });
        (
            NAME_OFFSET,
            UiRect::ZERO,
            BackgroundColor(Color::NONE),
            colour,
            FontSize::Px(NAME_SIZE),
            LineHeight::default(),
        )
    };
    // The window's pixels in the interface's, which `UiScale` scales (`hud::scale`).
    let at = at / ui_scale.0.max(0.01) + offset;
    if let Ok((_, mut node, mut background, mut text, mut font, mut height, mut text_colour)) =
        tags.single_mut()
    {
        node.left = Val::Px(at.x);
        node.top = Val::Px(at.y);
        node.padding = padding;
        *background = bg;
        if text.0 != name {
            name.clone_into(&mut text.0);
        }
        font.font_size = font_size;
        *height = line_height;
        if text_colour.0 != colour {
            text_colour.0 = colour;
        }
        return;
    }
    commands.spawn((
        NameTag,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(at.x),
            top: Val::Px(at.y),
            padding,
            ..default()
        },
        bg,
        Text::new(name),
        TextFont {
            font: assets.load_tracked(FONT).into(),
            font_size,
            ..default()
        },
        line_height,
        TextColor(colour),
        TextLayout::no_wrap(),
        GlobalZIndex(10),
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
    ));
}

/// The cursor's looks.
pub struct CursorsPlugin;

impl Plugin for CursorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .add_systems(Update, (choose, name_tag, describe_horse).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_horses_look_is_its_owners_and_the_riding() {
        use crate::riding::Owner;
        // Not to be ridden: another NPC's the theft refused, any other's the horseshoe crossed.
        assert_eq!(
            horse_look(Owner::Another, false, false, false),
            Look::StealHorseFail
        );
        assert_eq!(
            horse_look(Owner::Trader, false, false, false),
            Look::CantRide
        );
        assert_eq!(horse_look(Owner::None, false, false, false), Look::CantRide);
        // To be ridden: the trader's, another's, and the ride.
        assert_eq!(
            horse_look(Owner::Trader, true, false, false),
            Look::HorseTrader
        );
        assert_eq!(
            horse_look(Owner::Another, true, true, false),
            Look::StealHorse
        );
        assert_eq!(horse_look(Owner::None, true, false, false), Look::Ride);
        assert_eq!(horse_look(Owner::Hero, true, false, false), Look::Ride);
        // While riding, the ride only with Shift held.
        assert_eq!(horse_look(Owner::Hero, true, true, false), Look::Arrow);
        assert_eq!(horse_look(Owner::Hero, true, true, true), Look::Ride);
    }

    #[test]
    fn the_cursor_glows_over_what_the_arts_launch_admits() {
        const GROUND: (Level, Level) = (None, None);
        let foe = Under {
            foe: true,
            creature: true,
            ..Under::default()
        };
        let hero = Under {
            hero: true,
            ..Under::default()
        };
        let dead = Under {
            dead: true,
            ..Under::default()
        };
        let nothing = Under::default();
        const PLAIN: u16 = 1059;
        const FORM: u16 = 1097;
        assert!(admits(PLAIN, Some(1), foe, GROUND));
        assert!(!admits(PLAIN, Some(1), nothing, GROUND));
        assert!(
            admits(PLAIN, Some(3), nothing, GROUND)
                && admits(PLAIN, Some(5), nothing, GROUND)
                && admits(PLAIN, Some(0), nothing, GROUND)
        );
        // On a friend the hero himself, or the ground, where the launch test makes him its target
        // (#4046, #5365); no other creature; on the dead a corpse (#2938).
        let other = Under {
            creature: true,
            ..Under::default()
        };
        assert!(
            admits(PLAIN, Some(2), hero, GROUND)
                && !admits(PLAIN, Some(2), foe, GROUND)
                && !admits(PLAIN, Some(2), other, GROUND)
                && admits(PLAIN, Some(2), nothing, GROUND)
        );
        // The Daemon's forms over any creature (#5365).
        assert!(admits(FORM, Some(2), foe, GROUND) && admits(FORM, Some(2), other, GROUND));
        // The hero's follower too, his friend (#3124).
        let friend = Under {
            friend: true,
            creature: true,
            ..Under::default()
        };
        assert!(admits(PLAIN, Some(2), friend, GROUND) && !admits(PLAIN, Some(1), friend, GROUND));
        assert!(admits(PLAIN, Some(4), dead, GROUND) && !admits(PLAIN, Some(4), foe, GROUND));
        assert!(!admits(PLAIN, None, foe, GROUND));
    }

    #[test]
    fn the_cursor_does_not_glow_over_a_target_or_a_point_on_another_level() {
        const PLAIN: u16 = 1059;
        let floor: Level = Some((1, 2, 3));
        let upstairs = |under: Under| Under {
            level: Some(floor),
            ..under
        };
        let foe = upstairs(Under {
            foe: true,
            ..Under::default()
        });
        let friend = upstairs(Under {
            friend: true,
            creature: true,
            ..Under::default()
        });
        let dead = upstairs(Under {
            dead: true,
            ..Under::default()
        });
        assert!(
            !admits(PLAIN, Some(1), foe, (None, None))
                && admits(PLAIN, Some(1), foe, (floor, None))
        );
        assert!(!admits(PLAIN, Some(2), friend, (None, None)));
        assert!(
            !admits(PLAIN, Some(4), dead, (None, None))
                && admits(PLAIN, Some(4), dead, (floor, floor))
        );
        // The hero himself is on his own level, whatever the picked level says.
        let hero = upstairs(Under {
            hero: true,
            ..Under::default()
        });
        assert!(admits(PLAIN, Some(2), hero, (None, None)));
        // A point on the floor under the cursor, not the hero's.
        assert!(!admits(PLAIN, Some(3), Under::default(), (None, floor)));
        assert!(!admits(PLAIN, Some(3), Under::default(), (floor, None)));
        assert!(admits(PLAIN, Some(3), Under::default(), (floor, floor)));
        // An art on its maker or of any target asks no level.
        assert!(
            admits(PLAIN, Some(0), foe, (None, floor))
                && admits(PLAIN, Some(5), foe, (None, floor))
        );
    }

    #[test]
    fn a_foe_shows_the_weapon_held() {
        let holds = |ranged, gun| Holds {
            ranged,
            gun,
            ..Holds::default()
        };
        assert_eq!(foe_look(None, false), Look::Sword);
        assert_eq!(foe_look(Some(&holds(false, false)), false), Look::Sword);
        assert_eq!(foe_look(Some(&holds(true, false)), false), Look::Bow);
        assert_eq!(foe_look(Some(&holds(true, true)), false), Look::Gun);
        // The Vampiress by night fights with her claws, whatever she holds; a gun stays a gun.
        assert_eq!(foe_look(Some(&holds(true, false)), true), Look::Sword);
        assert_eq!(foe_look(Some(&holds(true, true)), true), Look::Gun);
    }

    #[test]
    fn an_item_the_scripts_named_goes_by_its_text_name_else_by_its_type() {
        use opensacred_data::text::{message, sacred_key};
        let texts = Texts::of(&format!(
            "{} = a type's name\n{} = a quest's name\n{} = {{\"\"}}\n{} = a made name\n",
            message("6001"),
            message("QUEST_PLANT"),
            message("EMPTY"),
            message("GEN_GR_FE_RING2")
        ));
        let named_by = |item, text: Option<&str>, name_key| {
            let dropped = Dropped {
                kind: opensacred_rules::drops::Kind::Other,
                item,
                level: 0,
                key: 16,
                quality: 0,
                amount: 1,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key,
                script: None,
            };
            Named(Some((Some(dropped), text.map(str::to_owned))))
        };
        let named = |item, text: Option<&str>| named_by(item, text, 0);
        assert_eq!(named(6001, None).shown(&texts, None), Some("a type's name"));
        assert_eq!(
            named(6001, Some("quest_plant")).shown(&texts, None),
            Some("a quest's name")
        );
        // A text name of no text names the item nothing, not by its type; nor does an empty one.
        assert_eq!(named(6001, Some("NO_TEXT")).shown(&texts, None), None);
        assert_eq!(named(6001, Some("EMPTY")).shown(&texts, None), None);
        assert_eq!(named(6002, None).shown(&texts, None), None);
        assert_eq!(Named(None).shown(&texts, None), None);
        // A carried hero's item goes by the key its file kept (#2390), with the bit 31 set, else
        // where it has no text by its type's; a text name the scripts gave it goes first.
        let ring = sacred_key(b"GEN_GR_FE_RING2") | 0x8000_0000;
        assert_eq!(
            named_by(6001, None, ring).shown(&texts, None),
            Some("a made name")
        );
        assert_eq!(
            named_by(6001, None, sacred_key(b"NO_TEXT") | 0x8000_0000).shown(&texts, None),
            Some("a type's name")
        );
        assert_eq!(
            named_by(6001, Some("quest_plant"), ring).shown(&texts, None),
            Some("a quest's name")
        );
    }

    #[test]
    fn a_creature_shows_its_trade_before_its_dialogue() {
        assert_eq!(creature_look(0, false), None);
        assert_eq!(creature_look(0, true), Some(Look::Talk));
        assert_eq!(creature_look(quests::MERCHANT, true), Some(Look::Merchant));
        assert_eq!(
            creature_look(quests::SMITH | quests::WIZARD, false),
            Some(Look::Combo)
        );
        assert_eq!(creature_look(quests::SMITH, false), Some(Look::Smith));
        assert_eq!(creature_look(quests::TRADER, true), Some(Look::HorseTrader));
    }

    #[test]
    fn every_look_has_its_own_texture_and_name() {
        let textures: std::collections::HashSet<_> = Look::ALL.map(Look::texture).into();
        let names: std::collections::HashSet<_> = Look::ALL.map(Look::name).into();
        assert_eq!(
            (textures.len(), names.len()),
            (Look::ALL.len(), Look::ALL.len())
        );
    }

    #[test]
    fn a_talkable_corpse_shows_the_talk_cursor() {
        use bevy::camera::CameraProjection as _;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);
        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        world.spawn((Transform::default(), Body::standing()));
        let corpse = |talk: bool| crate::npcs::Corpse {
            creature: 83,
            class: 0,
            dialogue: talk,
            level: None,
            hostile: false,
            flags: 0,
            spell: 0,
        };
        let talkable = world
            .spawn((Dies::default(), corpse(true), Talk("DlgWillbur45".into())))
            .id();
        let silent = world.spawn((Dies::default(), corpse(false))).id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(talkable);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Talk);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(silent);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);
    }

    #[test]
    fn bit_0x40000_suppresses_dialogue_cursor_on_talk_creatures() {
        use bevy::camera::CameraProjection as _;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);
        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        world.spawn((Transform::default(), Body::standing()));
        let alive = || Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let suppressed = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(
                    Vec3::ZERO,
                    NO_DIALOGUE_CURSOR,
                    (false, true),
                    None,
                    [70.0, 180.0],
                    (677, 3),
                ),
                Talk("auftrag10".into()),
            ))
            .id();
        let normal = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (677, 3)),
                Talk("auftrag10".into()),
            ))
            .id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(suppressed);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(normal);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Talk);
    }

    #[test]
    fn picking_a_ridden_hostile_horse_targets_the_rider_as_foe_and_leaves_hero_mount_alone() {
        use bevy::camera::CameraProjection as _;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);
        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        let alive = || Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let hero = world
            .spawn((
                Body::standing(),
                Transform::default(),
                GlobalTransform::default(),
                alive(),
            ))
            .id();
        let hero_horse = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (56, 4)),
                crate::riding::Ridden::by(hero, None),
            ))
            .id();
        let mut hostile_mind =
            Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
        hostile_mind.provoked = true;
        let hostile_rider = world
            .spawn((GlobalTransform::default(), alive(), hostile_mind))
            .id();
        let foe_horse = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (56, 4)),
                crate::riding::Ridden::by(hostile_rider, None),
            ))
            .id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(foe_horse);
        app.update();
        assert_eq!(app.world().resource::<Foe>().0, Some(hostile_rider));
        assert_eq!(app.world().resource::<Shown>().0, Look::Sword);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(hero_horse);
        app.update();
        assert_eq!(app.world().resource::<Foe>().0, None);
    }

    #[test]
    fn described_horse_clears_over_ui_and_outside_the_world() {
        use crate::frame::HoldsControl as _;
        use bevy::camera::CameraProjection as _;
        #[derive(Resource, Default)]
        struct OverUi(bool);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame);
        crate::frame::held_back(&mut app);
        let mut hero = crate::hero::Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = opensacred_rules::horses::DWARF;
        app.init_resource::<OverUi>()
            .hold_clicks(|over: Res<OverUi>| !over.0)
            .insert_resource(hero)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);
        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        world.spawn((Transform::default(), Body::standing()));
        let horse = world
            .spawn((
                GlobalTransform::default(),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4)),
                crate::riding::Horse { class: 1 },
            ))
            .id();

        // Hovering a living non-owned horse in the world sets `Described`.
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(horse);
        app.update();
        assert_eq!(
            app.world().resource::<Described>().0.map(|(e, _)| e),
            Some(horse)
        );
        assert_eq!(app.world().resource::<Shown>().0, Look::CantRide);

        // Moving onto a UI window (e.g. town stash or inventory) clears `Described` even if the
        // pick had not changed yet.
        app.world_mut().resource_mut::<OverUi>().0 = true;
        app.update();
        assert_eq!(app.world().resource::<Described>().0, None);
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);

        // Returning to the world re-sets `Described`; losing the pointer clears it.
        app.world_mut().resource_mut::<OverUi>().0 = false;
        app.update();
        assert_eq!(
            app.world().resource::<Described>().0.map(|(e, _)| e),
            Some(horse)
        );
        app.world_mut().resource_mut::<Pointer>().0 = None;
        app.update();
        assert_eq!(app.world().resource::<Described>().0, None);

        // Leaving `InGame` clears `Described`.
        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(400.0, 300.0));
        app.update();
        assert_eq!(
            app.world().resource::<Described>().0.map(|(e, _)| e),
            Some(horse)
        );
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert_eq!(app.world().resource::<Described>().0, None);
    }

    #[test]
    fn text_only_stash_shows_arrow_and_keeps_named_text() {
        // `0x612909`, `0x612A6F` (#6793): a text-only `MouseEvent` (`has_function = false`) keeps
        // `Look::Arrow` while setting `Named` to its text, whereas a functional event shows
        // `Look::Hand` with its text.
        use bevy::camera::CameraProjection as _;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .insert_resource(Heights::row(&[0x40; 16]))
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);

        let world = app.world_mut();
        let target = crate::paths::centre((5, 0));
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(target.x, 1_000.0, target.y)
                    .looking_at(Vec3::new(target.x, 0.0, target.y), Vec3::Z),
            ),
        ));
        world.spawn((
            Transform::from_xyz(target.x, 0.0, target.y),
            Body::standing(),
        ));
        let stash = world
            .spawn(crate::stashes::Stash {
                cell: (5, 0),
                floor: 0,
                has_function: false,
                text: "SIGN".into(),
                look: opensacred_rules::quests::Look::Hidden,
                boxed: None,
            })
            .id();

        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);
        assert_eq!(
            app.world().resource::<Named>().0,
            Some((None, Some("SIGN".into())))
        );

        app.world_mut()
            .entity_mut(stash)
            .get_mut::<crate::stashes::Stash>()
            .expect("stash")
            .has_function = true;
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Hand);
        assert_eq!(
            app.world().resource::<Named>().0,
            Some((None, Some("SIGN".into())))
        );
    }

    #[test]
    fn boxed_mouse_event_shows_hand_without_text_or_has_function() {
        use bevy::camera::CameraProjection as _;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);

        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        world.spawn((Transform::default(), Body::standing()));
        let stash = world
            .spawn(crate::stashes::Stash {
                cell: (0, 0),
                floor: 0,
                has_function: true,
                text: "MOUSEOVER_STEIN_0010".into(),
                look: opensacred_rules::quests::Look::Hidden,
                boxed: Some([-48, -17, 50, 185]),
            })
            .id();
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(stash);

        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Hand);
        assert_eq!(app.world().resource::<Named>().0, None);

        app.world_mut()
            .entity_mut(stash)
            .get_mut::<crate::stashes::Stash>()
            .expect("stash")
            .has_function = false;
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Hand);
        assert_eq!(app.world().resource::<Named>().0, None);
    }

    #[test]
    fn signpost_shows_hand_and_highlight_without_text_while_other_special_stays_arrow() {
        use bevy::camera::CameraProjection as _;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);

        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        world.spawn((Transform::default(), Body::standing()));
        let board = world
            .spawn(crate::npcs::Special {
                kind: 4998,
                take: Some("Kopfgeldquest".into()),
            })
            .id();
        let shrub = world
            .spawn(crate::npcs::Special {
                kind: 3211,
                take: None,
            })
            .id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(board);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Hand);
        assert_eq!(app.world().resource::<Highlit>().0, [Some(board), None]);
        assert_eq!(app.world().resource::<Named>().0, None);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(shrub);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);
        assert_eq!(app.world().resource::<Highlit>().0, [None, None]);
        assert_eq!(app.world().resource::<Named>().0, None);
    }

    #[test]
    fn unboxed_mouse_event_label_uses_font_3_and_alpha_quad_and_switches_to_item() {
        use opensacred_data::text::message;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .insert_resource(Texts::of(&format!(
                "{} = Stash\n{} = Sword\n",
                message("VERSTECKMOUSEOVER"),
                message("100")
            )))
            .insert_resource(Named(Some((None, Some("VERSTECKMOUSEOVER".into())))))
            .insert_resource(Pointer(Some(Vec2::new(368.0, 361.0))))
            .insert_resource(UiScale(1.0))
            .add_systems(Update, name_tag);

        app.update();
        {
            let world = app.world_mut();
            let (node, bg, text, font, height, colour, layout) = world
                .query_filtered::<(
                    &Node,
                    &BackgroundColor,
                    &Text,
                    &TextFont,
                    &LineHeight,
                    &TextColor,
                    &TextLayout,
                ), With<NameTag>>()
                .single(world)
                .expect("event name tag");
            assert_eq!(text.0, "Stash");
            assert_eq!(node.left, Val::Px(406.0));
            assert_eq!(node.top, Val::Px(359.0));
            assert_eq!(node.padding, UiRect::all(Val::Px(2.0)));
            assert_eq!(bg.0, crate::tooltip::argb(0x7F7F_7F7F));
            assert_eq!(colour.0, Color::WHITE);
            assert_eq!(font.font_size, FontSize::Px(crate::place_names::SIZE));
            assert_eq!(*height, LineHeight::Px(crate::place_names::LINE));
            assert_eq!(layout.linebreak, bevy::text::LineBreak::NoWrap);
        }

        // Switching to a lying item updates position, font size, padding, and clears the quad.
        app.world_mut().resource_mut::<Named>().0 = Some((
            Some(Dropped {
                kind: opensacred_rules::drops::Kind::Other,
                item: 100,
                level: 0,
                key: 16,
                quality: 0,
                amount: 1,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            }),
            None,
        ));
        app.update();
        {
            let world = app.world_mut();
            let (node, bg, text, font) = world
                .query_filtered::<(&Node, &BackgroundColor, &Text, &TextFont), With<NameTag>>()
                .single(world)
                .expect("item name tag");
            assert_eq!(text.0, "Sword");
            assert_eq!(node.left, Val::Px(392.0));
            assert_eq!(node.top, Val::Px(377.0));
            assert_eq!(node.padding, UiRect::ZERO);
            assert_eq!(bg.0, Color::NONE);
            assert_eq!(font.font_size, FontSize::Px(NAME_SIZE));
        }
    }

    #[test]
    fn horse_description_anchors_to_pick_rect_stays_stationary_and_clamps_alt_label() {
        use bevy::camera::CameraProjection as _;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .insert_state(AppState::InGame)
        .insert_resource(crate::hero::Hero::new(
            String::new(),
            Default::default(),
            Vec3::ZERO,
        ))
        .init_resource::<crate::fight::Experience>()
        .init_resource::<crate::bar::UiImages>()
        .init_resource::<Shown>()
        .init_resource::<Named>()
        .init_resource::<Foe>()
        .init_resource::<Highlit>()
        .init_resource::<Glow>()
        .init_resource::<Described>()
        .init_resource::<crate::making::Selected>()
        .init_resource::<crate::riding::Owned>()
        .init_resource::<crate::talk::Atmospheres>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::under_cursor::UnderCursor>()
        .insert_resource(crate::under_cursor::UnderCursorRect(Some(
            opensacred_rules::pick::Rect {
                at: [492.0, 295.0],
                size: [230.0, 159.0],
            },
        )))
        .insert_resource(Pointer(Some(Vec2::new(520.0, 350.0))))
        .insert_resource(UiScale(1.0))
        .add_systems(Update, (choose, describe_horse).chain());

        let world = app.world_mut();
        let window_entity = world
            .spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            })
            .id();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(1024.0, 768.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1024, 768),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        world.spawn((Transform::default(), Body::standing()));
        let horse = world
            .spawn((
                GlobalTransform::default(),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4)),
                crate::riding::Horse { class: 1 },
            ))
            .id();
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(horse);

        let lay_out_and_pos = |app: &mut App| {
            let world = app.world_mut();
            let tip = world
                .query_filtered::<Entity, With<HorseTip>>()
                .single(world)
                .expect("horse tip");
            world.entity_mut(tip).insert(ComputedNode {
                unrounded_size: Vec2::new(200.0, 120.0),
                size: Vec2::new(200.0, 120.0),
                inverse_scale_factor: 1.0,
                ..default()
            });
            crate::tooltip::run_centre_tips(world);
            let node = world.get::<Node>(tip).expect("node");
            (tip, node.left, node.top)
        };

        // At 1024x768, top-left anchor is (trunc(492 + 0.75*230), 295 - 32) = (664, 263), not
        // shifted up by half height (203).
        app.update();
        let (first_tip, left, top) = lay_out_and_pos(&mut app);
        assert_eq!((left, top), (Val::Px(664.0), Val::Px(263.0)));

        // Moving pointer 80 px right keeps the same HorseTip entity stationary at (664, 263).
        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(600.0, 350.0));
        app.update();
        let (second_tip, left, top) = lay_out_and_pos(&mut app);
        assert_eq!(second_tip, first_tip);
        assert_eq!((left, top), (Val::Px(664.0), Val::Px(263.0)));

        // At 1366x768 (16:9), Frame::Screen conversion subtracts (1366 - 1024) / 2 = 171.
        app.world_mut()
            .entity_mut(window_entity)
            .get_mut::<Window>()
            .expect("window")
            .resolution = (1366, 768).into();
        app.update();
        let (_, left, top) = lay_out_and_pos(&mut app);
        assert_eq!((left, top), (Val::Px(493.0), Val::Px(263.0)));

        // Alt-label pick (UnderCursorRect(None)) anchors at (0, -32) and clamps to (16, 16).
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursorRect>()
            .0 = None;
        app.update();
        let (_, left, top) = lay_out_and_pos(&mut app);
        assert_eq!((left, top), (Val::Px(16.0), Val::Px(16.0)));
    }

    fn choose_test_app(look_at: Vec3) -> App {
        use bevy::camera::CameraProjection as _;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Named>()
            .init_resource::<Foe>()
            .init_resource::<Highlit>()
            .init_resource::<Glow>()
            .init_resource::<Described>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<crate::riding::Owned>()
            .init_resource::<crate::talk::Atmospheres>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .insert_resource(Pointer(Some(Vec2::new(400.0, 300.0))))
            .add_systems(Update, choose);
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        app.world_mut().spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(look_at.x, look_at.y + 1_000.0, look_at.z)
                    .looking_at(look_at, Vec3::Z),
            ),
        ));
        app
    }

    fn weapon_art_record(id: u16, launch: u8) -> opensacred_data::tables::WeaponArt {
        opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [10.0, 1.0],
            distance: 0,
            launch,
            factor: [1.0, 0.0],
            value_58: [0.0; 2],
            value_60: [0; 2],
            value_68: [0; 2],
            classes: u32::MAX,
            flags: 0,
        }
    }

    fn spell_record(id: u16, launch: u16) -> opensacred_data::tables::Spell {
        opensacred_data::tables::Spell {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            launch,
            regeneration: [10, 1],
            effects: [[0; 2]; 13],
            values: [[0; 2]; 3],
            caps: [0; 3],
            element: 0,
            classes: u32::MAX,
            flags: 0,
        }
    }

    fn ready_hero_arts(
        kind: u32,
        weapons: Vec<opensacred_data::tables::WeaponArt>,
        spells: Vec<opensacred_data::tables::Spell>,
    ) -> crate::arts::HeroArts {
        let ids: Vec<u16> = weapons
            .iter()
            .map(|w| w.id)
            .chain(spells.iter().map(|s| s.id))
            .collect();
        let mut arts = crate::arts::HeroArts {
            arts: opensacred_rules::arts::Arts::default(),
            kind,
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells,
                weapon_arts: weapons,
            }),
            skills: Vec::new(),
            shortening: opensacred_rules::arts::Shortening::default(),
            combo_uses: None,
            speeds: opensacred_rules::arts::Speeds::default(),
        };
        for id in ids {
            arts.learn(id, 1).expect("learn art");
        }
        arts.ready();
        arts
    }

    fn dummy_dropped() -> Dropped {
        Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item: 6001,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    #[test]
    fn carrying_an_item_or_lacking_a_hero_clears_cursor_pick_highlight_tooltips_and_glow() {
        let mut app = choose_test_app(Vec3::ZERO);
        let mut hero_res = crate::hero::Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero_res.creature = opensacred_rules::horses::DWARF;
        app.insert_resource(hero_res)
            .insert_resource(ready_hero_arts(2, vec![weapon_art_record(1015, 5)], vec![]))
            .insert_resource(crate::making::Selected(Some(1015)));
        let alive = || Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        let mut foe_mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
        foe_mind.provoked = true;
        let foe = app
            .world_mut()
            .spawn((GlobalTransform::default(), alive(), foe_mind))
            .id();
        let item = app
            .world_mut()
            .spawn(Lying {
                dropped: dummy_dropped(),
                resting: true,
                level: None,
            })
            .id();
        let horse = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4)),
                crate::riding::Horse { class: 1 },
            ))
            .id();

        let assert_cleared = |app: &App| {
            assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);
            assert_eq!(app.world().resource::<Named>().0, None);
            assert_eq!(app.world().resource::<Foe>().0, None);
            assert_eq!(app.world().resource::<Highlit>().0, [None, None]);
            assert_eq!(app.world().resource::<Described>().0, None);
            assert!(!app.world().resource::<Glow>().0);
        };

        // Carrying an item on the cursor clears every hover output and art glow.
        let mut pack = crate::pickup::Pack::default();
        pack.held = Some(crate::pickup::Held {
            key: 1,
            dropped: dummy_dropped(),
            size: (1, 1),
        });
        app.insert_resource(pack);
        for target in [foe, item, horse] {
            app.world_mut()
                .resource_mut::<crate::under_cursor::UnderCursor>()
                .0 = Some(target);
            app.update();
            assert_cleared(&app);
        }

        // Dropping the held item and despawning the hero entity still keeps everything cleared.
        app.insert_resource(crate::pickup::Pack::default());
        app.world_mut().despawn(hero);
        for target in [foe, item, horse] {
            app.world_mut()
                .resource_mut::<crate::under_cursor::UnderCursor>()
                .0 = Some(target);
            app.update();
            assert_cleared(&app);
        }
    }

    #[test]
    fn doors_and_mounted_foes_with_their_horses_populate_highlit() {
        let mut app = choose_test_app(Vec3::ZERO);
        let world = app.world_mut();
        world.spawn((Transform::default(), Body::standing()));
        let door = world.spawn(Door::for_test(false)).id();
        let alive = || Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let mut foe_mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
        foe_mind.provoked = true;
        let rider = world
            .spawn((GlobalTransform::default(), alive(), foe_mind))
            .id();
        let foe_horse = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (56, 4)),
                crate::riding::Ridden::by(rider, None),
            ))
            .id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(door);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Hand);
        assert_eq!(app.world().resource::<Highlit>().0, [Some(door), None]);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(foe_horse);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Sword);
        assert_eq!(app.world().resource::<Foe>().0, Some(rider));
        assert_eq!(
            app.world().resource::<Highlit>().0,
            [Some(rider), Some(foe_horse)]
        );
    }

    #[test]
    fn corpse_hover_honours_no_dialogue_flag_and_trader_bits() {
        let mut app = choose_test_app(Vec3::ZERO);
        let world = app.world_mut();
        world.spawn((Transform::default(), Body::standing()));
        let suppressed = world
            .spawn((
                Dies::default(),
                crate::npcs::Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: true,
                    level: None,
                    hostile: false,
                    flags: NO_DIALOGUE_CURSOR,
                    spell: 0,
                },
                Talk("DlgWillbur45".into()),
            ))
            .id();
        let merchant = world
            .spawn((
                Dies::default(),
                crate::npcs::Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: false,
                    level: None,
                    hostile: false,
                    flags: 0,
                    spell: 0,
                },
                Trades(quests::MERCHANT),
            ))
            .id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(suppressed);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(merchant);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Merchant);
    }

    #[test]
    fn stair_and_teleport_hand_runs_only_when_no_object_is_picked() {
        let target = crate::paths::centre((5, 0));
        let mut app = choose_test_app(Vec3::new(target.x, 0.0, target.y));
        app.insert_resource(Heights::row(&[0x40, 0x40, 0x40, 0x40, 0x40, 0x45]))
            .insert_resource(Buildings::default());
        let world = app.world_mut();
        world.spawn((
            Transform::from_xyz(target.x, 0.0, target.y),
            Body::standing(),
        ));
        let silent_corpse = world
            .spawn((
                Dies::default(),
                crate::npcs::Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: false,
                    level: None,
                    hostile: false,
                    flags: 0,
                    spell: 0,
                },
            ))
            .id();

        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(silent_corpse);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);

        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = None;
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Hand);
    }

    #[test]
    fn floor_two_creature_and_corpse_gate_ignores_other_floors_but_keeps_peaceful_horses() {
        use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
        let cell = |ground, flags, (x, y): (i8, i8)| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [4 - x, 4 - y],
            flags,
            ground,
        };
        let mut cells = vec![cell(0x40, 0, (4, 4)); SIDE * SIDE];
        for x in 4..=6_u8 {
            for y in 4..=6_u8 {
                cells[usize::from(y) * SIDE + usize::from(x)] =
                    cell(0xD1, 0x1, (x.cast_signed(), y.cast_signed()));
            }
        }
        let layer = || Layer {
            x: 4,
            y: 4,
            width: 4,
            height: 4,
            cells: vec![
                LayerCell {
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0xD0,
                };
                16
            ],
        };
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: vec![layer(), layer()],
            buildings: vec![Building {
                cell: u16::try_from(4 * SIDE + 4).unwrap_or_default(),
                floors: vec![1, 2],
                heights: vec![0, 4],
                open: false,
            }],
        };
        let mut heights = Heights::default();
        heights.add(&sector);
        let floor_1 = heights.floor_level((4, 4), 1);
        let floor_2 = heights.floor_level((4, 4), 2);
        assert_eq!(heights.floor_number(floor_1), 1);
        assert_eq!(heights.floor_number(floor_2), 2);

        let mut app = choose_test_app(Vec3::ZERO);
        app.insert_resource(heights)
            .insert_resource(crate::hero::Hero::new(
                String::new(),
                Default::default(),
                Vec3::ZERO,
            ));
        let world = app.world_mut();
        let hero = world
            .spawn((Transform::default(), Body::standing_on(floor_2)))
            .id();
        let alive = || Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let hostile_mind = || {
            let mut m = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
            m.provoked = true;
            m
        };
        let goblin0 = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                hostile_mind(),
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        let goblin2 = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                hostile_mind(),
                crate::crowd::InTheWay::of(4, 4, floor_2),
            ))
            .id();
        let npc0 = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (677, 3)),
                Talk("auftrag10".into()),
                Trades(quests::MERCHANT),
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        let corpse0 = world
            .spawn((
                Dies::default(),
                crate::npcs::Corpse {
                    creature: 83,
                    class: 0,
                    dialogue: true,
                    level: None,
                    hostile: false,
                    flags: 0,
                    spell: 0,
                },
                Talk("DlgWillbur45".into()),
            ))
            .id();
        let peaceful_horse0 = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4)),
                crate::riding::Horse { class: 1 },
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        let hostile_horse0 = world
            .spawn((
                GlobalTransform::default(),
                alive(),
                hostile_mind(),
                crate::riding::Horse { class: 1 },
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();

        // From floor 2 over floor-0 goblin, peaceful NPC, corpse, and hostile horse: all ignored.
        for other in [goblin0, npc0, corpse0, hostile_horse0] {
            app.world_mut()
                .resource_mut::<crate::under_cursor::UnderCursor>()
                .0 = Some(other);
            app.update();
            assert_eq!(app.world().resource::<Shown>().0, Look::Arrow);
            assert_eq!(app.world().resource::<Foe>().0, None);
            assert_eq!(app.world().resource::<Highlit>().0, [None, None]);
            assert_eq!(app.world().resource::<Described>().0, None);
        }

        // From floor 2 over floor-2 goblin: shown normally.
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(goblin2);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Sword);
        assert_eq!(app.world().resource::<Foe>().0, Some(goblin2));
        assert_eq!(app.world().resource::<Highlit>().0, [Some(goblin2), None]);

        // From floor 2 over floor-0 peaceful horse: horse cursor and description still show.
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(peaceful_horse0);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Ride);
        assert_eq!(
            app.world().resource::<Described>().0.map(|(e, _)| e),
            Some(peaceful_horse0)
        );

        // From floor 1 (< 2) over floor-0 goblin: shown normally.
        app.world_mut()
            .entity_mut(hero)
            .insert(Body::standing_on(floor_1));
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(goblin0);
        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Sword);
        assert_eq!(app.world().resource::<Foe>().0, Some(goblin0));
        assert_eq!(app.world().resource::<Highlit>().0, [Some(goblin0), None]);
    }

    #[test]
    fn living_hostile_with_talk_still_shows_foe_cursor_panel_highlight_and_art_glow() {
        let at = crate::paths::centre((0, 0));
        let mut app = choose_test_app(Vec3::new(at.x, 0.0, at.y));
        app.insert_resource(Heights::row(&[0x40; 16]))
            .insert_resource(ready_hero_arts(2, vec![weapon_art_record(1059, 1)], vec![]))
            .insert_resource(crate::making::Selected(Some(1059)));
        let world = app.world_mut();
        world.spawn((Transform::from_xyz(at.x, 0.0, at.y), Body::standing()));
        let mut mind = Mind::new(
            Vec3::new(at.x, 0.0, at.y),
            0,
            (true, false),
            None,
            [70.0, 180.0],
            (279, 0),
        );
        mind.provoked = true;
        let foe = world
            .spawn((
                GlobalTransform::from_xyz(at.x, 0.0, at.y),
                Health {
                    current: 10,
                    most: 10,
                    level: 1,
                },
                mind,
                Talk("DlgHostile".into()),
            ))
            .id();
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(foe);

        app.update();
        assert_eq!(app.world().resource::<Shown>().0, Look::Sword);
        assert_eq!(app.world().resource::<Foe>().0, Some(foe));
        assert_eq!(app.world().resource::<Highlit>().0, [Some(foe), None]);
        assert!(app.world().resource::<Glow>().0);
    }

    #[test]
    fn art_glow_uses_picked_floor_for_mortar_sloped_ground_for_launch_3_and_redirected_rider_locks()
    {
        use opensacred_data::world::{Cell, SIDE, Sector};

        // 1. Mortar 1086 on floor 1: glows on floor 1, does not glow pointing at bare ground.
        let floor_1 = Some((0, 0, 1));
        let on_floor = crate::paths::centre((5, 5));
        let off_house = crate::paths::centre((1, 1));
        let mut app = choose_test_app(Vec3::new(on_floor.x, 0.0, on_floor.y));
        let mut pack = crate::pickup::Pack::default();
        pack.worn[usize::from(opensacred_rules::arts::CANNON_SLOT)] = Some((1, dummy_dropped()));
        app.insert_resource(Heights::built_house())
            .insert_resource(Buildings::default())
            .insert_resource(pack)
            .insert_resource(ready_hero_arts(7, vec![weapon_art_record(1086, 5)], vec![]))
            .insert_resource(crate::making::Selected(Some(1086)));
        app.world_mut().spawn((
            Transform::from_xyz(on_floor.x, 0.0, on_floor.y),
            Body::standing_on(floor_1),
        ));

        app.update();
        assert!(app.world().resource::<Glow>().0);

        // Aim camera straight down onto bare ground (1, 1) outside the house.
        {
            let world = app.world_mut();
            let mut cam = world.query_filtered::<&mut GlobalTransform, With<Camera>>();
            let mut cam = cam.single_mut(world).expect("camera");
            *cam = GlobalTransform::from(
                Transform::from_xyz(off_house.x, 1_000.0, off_house.y)
                    .looking_at(Vec3::new(off_house.x, 0.0, off_house.y), Vec3::Z),
            );
        }
        app.update();
        assert!(!app.world().resource::<Glow>().0);

        // 2. Launch-3 art on sloped terrain: an angled ray hits a walkable cell at height 160
        //    behind an impassable barrier (`pick::pick`), while flat `at_height(ray, 0.0)` would
        //    land on an open reachable cell before the barrier.
        let flat_cell = |ground, height| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [height; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground,
        };
        let mut cells = vec![flat_cell(0x40, 0); SIDE * SIDE];
        // Cell (3, 0) is a cliff/wall barrier (nibble 1 = blocked); cells x >= 4 sit on a high
        // plateau at raw height 40.
        cells[3] = flat_cell(0x41, 0);
        for cell in &mut cells[4..12] {
            *cell = flat_cell(0x40, 40);
        }
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let mut sloped = Heights::default();
        sloped.add(&sector);
        let hero_at = crate::paths::centre((1, 0));
        let open_at = crate::paths::centre((2, 0));
        let plateau_at = crate::paths::centre((5, 0));
        let plateau_y = sloped
            .at(plateau_at.x, plateau_at.y)
            .expect("plateau height");
        assert!(plateau_y > 0.0);
        // Ray from above the plateau aimed toward open_at at y=0 passes through plateau_at at
        // plateau_y first!
        let dir = (Vec3::new(open_at.x, 0.0, open_at.y)
            - Vec3::new(plateau_at.x, plateau_y, plateau_at.y))
        .normalize();
        let cam_pos = Vec3::new(plateau_at.x, plateau_y, plateau_at.y) - dir * 500.0;
        let mut slope_app = choose_test_app(Vec3::ZERO);
        slope_app
            .insert_resource(sloped)
            .insert_resource(Buildings::default())
            .insert_resource(ready_hero_arts(4, vec![], vec![spell_record(10, 3)]))
            .insert_resource(crate::making::Selected(Some(10)));
        {
            let world = slope_app.world_mut();
            let mut cam = world.query_filtered::<&mut GlobalTransform, With<Camera>>();
            let mut cam = cam.single_mut(world).expect("camera");
            *cam = GlobalTransform::from(
                Transform::from_translation(cam_pos)
                    .looking_at(Vec3::new(open_at.x, 0.0, open_at.y), Vec3::Y),
            );
        }
        slope_app.world_mut().spawn((
            Transform::from_xyz(hero_at.x, 0.0, hero_at.y),
            Body::standing(),
        ));
        slope_app.update();
        assert!(!slope_app.world().resource::<Glow>().0);

        // 3. Spell lock on a mounted hostile rider suppresses Glow when hovering its Ridden horse.
        let spot = crate::paths::centre((1, 0));
        let mut lock_app = choose_test_app(Vec3::new(spot.x, 0.0, spot.y));
        lock_app
            .insert_resource(Heights::row(&[0x40; 16]))
            .insert_resource(ready_hero_arts(4, vec![], vec![spell_record(25, 1)]))
            .insert_resource(crate::making::Selected(Some(25)));
        let world = lock_app.world_mut();
        world.spawn((Transform::from_xyz(spot.x, 0.0, spot.y), Body::standing()));
        let mut rider_mind = Mind::new(
            Vec3::new(spot.x, 0.0, spot.y),
            0,
            (true, false),
            None,
            [70.0, 180.0],
            (279, 0),
        );
        rider_mind.provoked = true;
        let mut locked = crate::effects::Effects::default();
        locked.add(
            opensacred_rules::fight::Effect {
                art: 25,
                ..opensacred_rules::fight::Effect::new(0x22, 1.0)
            },
            10.0,
        );
        let alive = || Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let rider = world
            .spawn((
                GlobalTransform::from_xyz(spot.x, 0.0, spot.y),
                alive(),
                rider_mind,
                locked,
            ))
            .id();
        let foe_horse = world
            .spawn((
                GlobalTransform::from_xyz(spot.x, 0.0, spot.y),
                alive(),
                Mind::new(
                    Vec3::new(spot.x, 0.0, spot.y),
                    0,
                    (false, true),
                    None,
                    [70.0, 180.0],
                    (56, 4),
                ),
                crate::riding::Ridden::by(rider, None),
            ))
            .id();
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(foe_horse);

        lock_app.update();
        assert!(!lock_app.world().resource::<Glow>().0);

        // Clearing the rider's lock restores Glow.
        lock_app
            .world_mut()
            .entity_mut(rider)
            .insert(crate::effects::Effects::default());
        lock_app.update();
        assert!(lock_app.world().resource::<Glow>().0);
    }
}
