//! The overview map (docs/re/maps.md, "The overview map"): while Tab or the middle button
//! is held (`cUI_OverviewMap`, `UI_WND_OVERVIEWMAP`, `0x6C6C50`), unless the world map shows or
//! the game is paused, the lens over the world in a view of 700 × 525 at (162, 120) about the
//! hero's raised camera point (`hero_point`, `raised`): the minimap's ground at the alpha 255
//! less `MINIMAP_ALPHA` (`[interface] map_alpha`, 127 by default, so 128), at least 96, its fog
//! of war over the land explored, opaque with `EXPLOREMAP` (`[interface] explore_map`) and half
//! black without, the quests' icons and titles, and the compass's markers' arrows on the view's
//! edges; over it the hero's cross, the difficulty's name, and the dialogue's frame about the
//! view. The game goes on, and the clicks reach the world.
//!
//! The region's line under the difficulty's name: the region of the hero's area, the kills that
//! remain in it and its total (#1574, `regions`).
//!
//! The creatures' marks as the lens draws them (#1571, `lens_creatures`), and the scripts'
//! places and the pin as the world map's lens draws them (#2932, `world_map::places_in_lens`).

use bevy::prelude::*;
use bevy::text::FontSize;
use opensacred_rules::quests::Marker;

use crate::bar::{self, UiImages};
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::lines::Texts;
use crate::pause::Play;
use crate::tooltip::argb;

/// The view (`0x759AF0`).
const VIEW: Rect = Rect {
    min: Vec2::new(162.0, 120.0),
    max: Vec2::new(862.0, 645.0),
};
/// The least alpha of the ground, which the lens raises a lower one to (`0x6CCBD0`).
const LEAST_ALPHA: u8 = 96;

/// The ground's alpha for the map's transparency `map_alpha` (`0x6C6CF2`): 255 less it, at least
/// [`LEAST_ALPHA`].
fn ground_alpha(map_alpha: u8) -> f32 {
    f32::from(u8::MAX.saturating_sub(map_alpha).max(LEAST_ALPHA)) / 255.0
}
/// The hero's cross, two white lines (**measured**).
const CROSS: [(Vec2, Vec2); 2] = [
    (Vec2::new(501.0, 379.0), Vec2::new(522.0, 389.0)),
    (Vec2::new(522.0, 379.0), Vec2::new(501.0, 389.0)),
];
/// The texts: the font 3, AntiquaSSK 16, in `0xFFFFFF80` from (170, 124), 25 apart
/// (**measured**), and the difficulties' names (`0x182EE44`).
const TEXT_AT: Vec2 = Vec2::new(170.0, 124.0);
const TEXT_SIZE: f32 = 24.0;
/// Vertical nudge (`y = 126` vs original `124`) to match font 3's baseline in Bevy's text layout
/// (docs/decisions/interface.md, "Texts placed by Bevy's layout").
const TEXT_DROP: f32 = 2.0;
const TEXT_COLOUR: u32 = 0xFFFF_FF80;
const TEXT_STEP: f32 = 25.0;
const DIFFICULTIES: [&str; 5] = [
    "UI_DIFFICULTY_BRONZE",
    "UI_DIFFICULTY_SILVER",
    "UI_DIFFICULTY_GOLD",
    "UI_DIFFICULTY_PLATINUM",
    "UI_DIFFICULTY_NIOB",
];
/// The markers' arrows (`GUI_main_07`): the top's, the bottom's, the left's and the right's
/// images, the markers' colours (`0x9E124C`: the main quest's, the side quest's and the world
/// map's pin's), the rectangle their points stand on, the view's shrunk by 8 on each side
/// (`0x6CFADC`), and the half side of the square each picture is squeezed into about its point
/// (`0x890954`, #3245).
const ARROWS: [u32; 4] = [234, 235, 236, 237];
const ARROW_COLOURS: [u32; 3] = [0xFFFF_FF00, 0xFF00_00FF, 0xFFFF_0000];
const ARROWS_RECT: Rect = Rect {
    min: Vec2::new(170.0, 128.0),
    max: Vec2::new(854.0, 637.0),
};
const ARROW_HALF: f32 = 6.0;

/// State of the open overview's lens plane: the anchor iso point its children are positioned
/// against, the hero's latest iso point and centre sector, and the interface settings it was
/// built with.
#[derive(Clone, Copy, Debug)]
struct Laid {
    /// The iso point placed at `(512, 384)` on [`Plane`] when the overview opened.
    origin: Vec2,
    /// The hero's current iso point, used to filter the active 25-sector diamond.
    current: Vec2,
    /// The centre sector `(x, y)` whose 25-sector ground and fog diamond is spawned on [`Plane`].
    sector: (i32, i32),
    /// The ground alpha the tiles were built with.
    alpha: f32,
    /// Whether unexplored fog tiles were built opaque (`explore_map`).
    opaque: bool,
}

/// Whether the overview shows, and the layout state of its open lens.
#[derive(Resource, Debug, Default)]
pub struct Overview {
    pub shown: bool,
    laid: Option<Laid>,
}

/// The overview's container, its view's plane, its sub-layers, and the markers' arrows.
#[derive(Component)]
struct OverviewRoot;
#[derive(Component)]
struct Plane;
/// Container for the 25-sector minimap ground tiles inside [`Plane`].
#[derive(Component)]
struct GroundLayer;
/// Container for the 25-sector fog-of-war diamonds inside [`Plane`].
#[derive(Component)]
struct FogLayer;
#[derive(Component)]
struct Arrow(usize);
/// The region's line, under the difficulty's name.
#[derive(Component)]
struct RegionLine;
/// The quests' icons and titles of the overview's lens, holding the entries last built into it.
#[derive(Component)]
struct QuestLayer(Vec<crate::world_map::LensQuest>);
/// The scripts' places and the pin of the overview's lens, holding what was last built into it.
#[derive(Component)]
struct PlaceLayer {
    /// The explored places currently drawn.
    visible: Vec<crate::world_map::LensPlace>,
    /// The total number of script map places when last checked.
    total: usize,
    /// The world map pin's target when last built.
    pin: Option<Vec2>,
    /// The centre sector when places were last filtered.
    sector: (i32, i32),
}

/// The edge of [`ARROWS_RECT`] that a ray from its middle along `direction` leaves it by, 0 the
/// top, 1 the bottom, 2 the left and 3 the right, and where (`0x6CFB56` to `0x6CFDE7`): the
/// middle at the rectangle's corner and its whole half sides, the place along the edge at the
/// direction's slope times the half side as it is.
fn edge_of(direction: Vec2) -> Option<(usize, Vec2)> {
    if direction == Vec2::ZERO {
        return None;
    }
    let size = ARROWS_RECT.size();
    let middle = ARROWS_RECT.min + (size / 2.0).floor();
    let half = size / 2.0;
    if direction.x.abs() * size.y <= direction.y.abs() * size.x {
        let x = middle.x + direction.x / direction.y.abs() * half.y;
        Some(if direction.y < 0.0 {
            (0, Vec2::new(x, ARROWS_RECT.min.y))
        } else {
            (1, Vec2::new(x, ARROWS_RECT.max.y))
        })
    } else {
        let y = middle.y + direction.y / direction.x.abs() * half.x;
        Some(if direction.x < 0.0 {
            (2, Vec2::new(ARROWS_RECT.min.x, y))
        } else {
            (3, Vec2::new(ARROWS_RECT.max.x, y))
        })
    }
}

/// The top left corner of the square an arrow's picture is squeezed into about its point `at`,
/// in whole pixels as the original truncates it.
fn arrow_corner(at: Vec2) -> Vec2 {
    (at - Vec2::splat(ARROW_HALF)).trunc()
}

/// Tab or the middle button held shows the overview, unless the world map shows, the game is
/// paused (`cEngine_receiveEvent`), the console, portals, cinema, or a covering modal holds input.
fn hold(
    keys: crate::controls::Keys,
    buttons: Res<ButtonInput<MouseButton>>,
    (map, play): (Res<crate::world_map::Map>, Res<State<Play>>),
    (console, cinema): (
        Option<Res<crate::console::Console>>,
        Option<Res<crate::cinema::Look>>,
    ),
    modals: crate::inventory::Modals,
    mut overview: ResMut<Overview>,
) {
    let held =
        keys.pressed(crate::controls::Action::Overview) || buttons.pressed(MouseButton::Middle);
    let free = !map.shown
        && *play.get() == Play::Running
        && !console.is_some_and(|console| console.is_open())
        && !modals.blocks()
        && crate::cinema::free(cinema);
    let shown = held && free;
    if overview.shown != shown {
        overview.shown = shown;
    }
}

/// The hero's place, body and leap, of which [`hero_point`] takes its point.
type Heroes<'w, 's> = Query<
    'w,
    's,
    (
        &'static GlobalTransform,
        &'static crate::hero::Body,
        Has<crate::making::Leap>,
    ),
>;

/// The camera's point on the iso plane, which the lens shows (`0x6113C0`, `0x6113D0`;
/// docs/re/maps.md, "The overview map"; docs/decisions/drawing.md, "Camera on the hero at the
/// grid's rim", "Camera without the view's lag and offset"): the hero's point, which the camera
/// looks at (`hero::follow`, `hero::seen_at`), raised on the screen by its height.
fn hero_point(heroes: &Heroes, heights: &crate::terrain::Heights) -> Option<Vec2> {
    let (at, body, leaping) = heroes.iter().next()?;
    Some(raised(crate::hero::seen_at(
        at.translation(),
        leaping,
        body.level(),
        heights,
    )))
}

/// The iso plane's point where the world point `at` shows: its ground's point raised by its
/// height (`0x44D820`).
fn raised(at: Vec3) -> Vec2 {
    crate::minimap::iso(at.xz()) - Vec2::Y * crate::iso::pixels_of(at.y)
}

/// Makes the overview as it shows, moves its plane as the hero walks, incrementally swaps only
/// the entering and leaving sectors of its 25-sector ground and fog diamond when crossing a
/// sector boundary, and takes it away as it hides.
#[expect(
    clippy::too_many_arguments,
    reason = "the overview, its pieces, the land explored, the quests and the hero"
)]
#[expect(
    clippy::type_complexity,
    reason = "grouped queries for the overview's persistent layers"
)]
fn show(
    mut commands: Commands,
    mut overview: ResMut<Overview>,
    (images, assets, mut pictures): (Res<UiImages>, Res<AssetServer>, ResMut<Assets<Image>>),
    (minimaps, land, texts): (
        Res<crate::minimap::Minimaps>,
        Res<crate::explored::Land>,
        Option<Res<Texts>>,
    ),
    (difficulty, settings): (
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::settings::Settings>>,
    ),
    roots: Query<Entity, With<OverviewRoot>>,
    (mut planes, ground_layers, fog_layers): (
        Query<&mut Node, With<Plane>>,
        Query<Entity, With<GroundLayer>>,
        Query<Entity, With<FogLayer>>,
    ),
    (ground_tiles, fog_sectors): (
        Query<(Entity, &crate::minimap::GroundTile, &ChildOf)>,
        Query<(Entity, &crate::minimap::FogSector, &ChildOf)>,
    ),
    (heroes, heights): (Heroes, Res<crate::terrain::Heights>),
    (live, seek, map): (
        Option<Res<crate::scripts::ScriptState>>,
        crate::compass::Seek,
        Option<Res<crate::world_map::Map>>,
    ),
) {
    let point = hero_point(&heroes, &heights).filter(|_| overview.shown);
    let Some(point) = point else {
        for root in &roots {
            commands.entity(root).despawn();
        }
        overview.laid = None;
        return;
    };
    let world = crate::minimap::world(point);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a sector of the world, within its 128"
    )]
    let sector = (
        (world.x / (64.0 * crate::iso::CELL)).floor() as i32,
        (world.y / (64.0 * crate::iso::CELL)).floor() as i32,
    );
    let interface = settings
        .as_deref()
        .map(|settings| settings.interface.clone())
        .unwrap_or_default();
    let alpha = ground_alpha(interface.map_alpha);
    let opaque = interface.explore_map;
    if let (Some(laid), Ok(mut plane), Ok(ground_layer), Ok(fog_layer)) = (
        overview.laid.as_mut(),
        planes.single_mut(),
        ground_layers.single(),
        fog_layers.single(),
    ) && laid.alpha == alpha
        && laid.opaque == opaque
        && !roots.is_empty()
    {
        let offset = (laid.origin - point) / 12.0 - VIEW.min;
        let left = Val::Px(offset.x);
        let top = Val::Px(offset.y);
        if plane.left != left || plane.top != top {
            plane.left = left;
            plane.top = top;
        }
        laid.current = point;
        if laid.sector != sector {
            laid.sector = sector;
            crate::minimap::sync_ground(
                &mut commands,
                ground_layer,
                (&minimaps, &assets),
                (sector, laid.origin),
                (alpha, None),
                &ground_tiles,
            );
            crate::minimap::sync_fog(
                &mut commands,
                fog_layer,
                (&minimaps, &land, &mut pictures),
                (sector, laid.origin),
                (opaque, None),
                &fog_sectors,
            );
        }
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let root = commands
        .spawn((
            OverviewRoot,
            crate::cinema::Interface,
            crate::backpack::screen(),
            GlobalZIndex(1),
        ))
        .id();
    let mut view = bar::placed(VIEW.min, VIEW.size());
    view.overflow = Overflow::clip();
    let view = commands.spawn((view, Pickable::IGNORE)).id();
    commands.entity(root).add_child(view);
    let plane = commands
        .spawn((Plane, bar::placed(-VIEW.min, bar::SCREEN), Pickable::IGNORE))
        .id();
    commands.entity(view).add_child(plane);
    let ground_layer = commands
        .spawn((
            GroundLayer,
            bar::placed(Vec2::ZERO, bar::SCREEN),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(ground_layer);
    let fog_layer = commands
        .spawn((
            FogLayer,
            bar::placed(Vec2::ZERO, bar::SCREEN),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(fog_layer);
    crate::minimap::sync_ground(
        &mut commands,
        ground_layer,
        (&minimaps, &assets),
        (sector, point),
        (alpha, None),
        &ground_tiles,
    );
    crate::minimap::sync_fog(
        &mut commands,
        fog_layer,
        (&minimaps, &land, &mut pictures),
        (sector, point),
        (opaque, None),
        &fog_sectors,
    );
    let pin = map.as_deref().and_then(crate::world_map::Map::pin_target);
    let (listed_quests, visible_places, total_places) = live.as_deref().map_or_else(
        || (Vec::new(), Vec::new(), 0),
        |live| {
            let quests = crate::world_map::lens_quests(live, &seek, None, point);
            let places = live.map_places();
            let visible = crate::world_map::visible_places(places, &land, None, point);
            (quests, visible, places.len())
        },
    );
    let quest_layer = commands
        .spawn((
            QuestLayer(listed_quests.clone()),
            bar::placed(Vec2::ZERO, bar::SCREEN),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(quest_layer);
    let place_layer = commands
        .spawn((
            PlaceLayer {
                visible: visible_places.clone(),
                total: total_places,
                pin,
                sector,
            },
            bar::placed(Vec2::ZERO, bar::SCREEN),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(place_layer);
    let creature_layer = commands
        .spawn((
            CreatureLayer::default(),
            bar::placed(Vec2::ZERO, bar::SCREEN),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(creature_layer);
    if live.is_some() {
        crate::world_map::spawn_quests_in_lens(
            &mut commands,
            quest_layer,
            (&images, &assets, texts.as_deref()),
            &listed_quests,
            point,
        );
        crate::world_map::spawn_places_in_lens(
            &mut commands,
            place_layer,
            (&images, &assets),
            (&visible_places, pin),
            point,
        );
    }
    overview.laid = Some(Laid {
        origin: point,
        current: point,
        sector,
        alpha,
        opaque,
    });
    // The hero's cross over the lens.
    for (from, to) in CROSS {
        let length = from.distance(to);
        let middle = (from + to) / 2.0;
        let turn = (to - from).to_angle();
        let line = commands
            .spawn((
                bar::placed(
                    middle - Vec2::new(length / 2.0, 0.5),
                    Vec2::new(length, 1.0),
                ),
                UiTransform::from_rotation(Rot2::radians(turn)),
                BackgroundColor(Color::WHITE),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(line);
    }
    // The difficulty's name.
    let index = difficulty.map_or(0, |difficulty| difficulty.0.index());
    let key = DIFFICULTIES[index.min(DIFFICULTIES.len() - 1)];
    let name = texts
        .as_deref()
        .and_then(|texts| texts.named(key))
        .unwrap_or(key);
    let lettering = || {
        (
            TextFont {
                font: assets.load_tracked(FONT).into(),
                font_size: FontSize::Px(TEXT_SIZE),
                ..default()
            },
            TextLayout {
                linebreak: bevy::text::LineBreak::NoWrap,
                ..default()
            },
            TextColor(argb(TEXT_COLOUR)),
            Pickable::IGNORE,
        )
    };
    let line = |n: f32| {
        bar::placed(
            TEXT_AT + Vec2::new(0.0, TEXT_DROP + TEXT_STEP * n),
            Vec2::new(VIEW.width(), 32.0),
        )
    };
    let text = commands
        .spawn((line(0.0), Text::new(name), lettering()))
        .id();
    commands.entity(root).add_child(text);
    // Not followed (#6905): draw UI_TOOLTIP_HARDCORE between the difficulty line and the region
    // line when hardcore mode (0x182EE50) is set (0x6C6C50; docs/re/maps.md, "The overview map").
    // The region's line under it, written as the counts change.
    let region = commands
        .spawn((RegionLine, line(1.0), Text::default(), lettering()))
        .id();
    commands.entity(root).add_child(region);
    // The markers' arrows, placed as they show.
    for marker in 0..ARROW_COLOURS.len() {
        let arrow = commands
            .spawn((
                Arrow(marker),
                ImageNode::default(),
                bar::placed(Vec2::ZERO, Vec2::ZERO),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(arrow);
    }
    // The frame about the view, over the lens.
    let frame = commands
        .spawn((bar::placed(VIEW.min, VIEW.size()), Pickable::IGNORE))
        .id();
    commands.entity(root).add_child(frame);
    for (image, node) in crate::talk::frame(&images, &assets, VIEW.width()) {
        let piece = commands.spawn((image, node, Pickable::IGNORE)).id();
        commands.entity(frame).add_child(piece);
    }
}

/// Puts each marker's arrow where the ray toward the marker leaves the view shrunk by 8, its
/// picture squeezed into the 12 × 12 square about that point (`0x6CCBD0`'s end): the main
/// quest's, the side quest's and the world map's pin's, the direction the compass's
/// ([`crate::compass::direction`], #3244).
fn arrows(
    overview: Res<Overview>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    heroes: Query<&GlobalTransform, With<crate::hero::Body>>,
    map: Res<crate::world_map::Map>,
    (live, seek): (
        Option<Res<crate::scripts::ScriptState>>,
        crate::compass::Seek,
    ),
    mut arrows: Query<(&Arrow, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let hero = heroes.iter().next().map(|hero| hero.translation().xz());
    let Some(hero) = hero.filter(|_| overview.shown) else {
        return;
    };
    for (arrow, mut picture, mut node, mut visibility) in &mut arrows {
        let target = match arrow.0 {
            0 | 1 => live.as_deref().and_then(|live| {
                let marker = if arrow.0 == 0 {
                    Marker::Main
                } else {
                    Marker::Side
                };
                seek.aim(live, hero, marker)
            }),
            // Resolves independent of the quest log (docs/decisions/interface.md, "Map and
            // blinking pins independent of the quest log").
            _ => map
                .pin_target()
                .map(|pin| seek.aim_at(live.as_deref(), (hero, pin), None)),
        };
        let place = target.and_then(|target| edge_of(crate::compass::direction(hero, target)));
        let Some((edge, at)) = place else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let index = ARROWS[edge];
        let (image, mut piece) = bar::piece(&images, &assets, index, Vec2::ZERO, Vec2::ZERO);
        let corner = arrow_corner(at);
        let wanted_image = image.with_color(argb(ARROW_COLOURS[arrow.0]));
        if picture.image.id() != wanted_image.image.id()
            || picture.rect != wanted_image.rect
            || picture.color != wanted_image.color
            || picture.flip_x != wanted_image.flip_x
            || picture.flip_y != wanted_image.flip_y
        {
            *picture = wanted_image;
        }
        piece.left = Val::Px(corner.x);
        piece.top = Val::Px(corner.y);
        piece.width = Val::Px(2.0 * ARROW_HALF);
        piece.height = Val::Px(2.0 * ARROW_HALF);
        node.set_if_neq(piece);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// Writes the region's line of the hero's area (#1574): none where the area is of no region.
fn region_line(
    overview: Res<Overview>,
    (region_kills, streamer, texts): (
        Res<crate::regions::RegionKills>,
        Option<Res<crate::sectors::Streamer>>,
        Option<Res<Texts>>,
    ),
    heroes: Query<&GlobalTransform, With<crate::hero::Body>>,
    mut lines: Query<&mut Text, With<RegionLine>>,
) {
    if !overview.shown {
        return;
    }
    let line = heroes
        .iter()
        .next()
        .zip(streamer.as_deref())
        .and_then(|(hero, streamer)| {
            let at = hero.translation();
            streamer.area(crate::music::sector_of(at.x, at.z))
        })
        .and_then(|area| region_kills.line(area, texts.as_deref()))
        .unwrap_or_default();
    for mut text in &mut lines {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}

/// Despawns the non-composite children of `parent` so any `ui_layers::Composite` anchored inside
/// `parent` survives a layer content refresh without dropping its band to untrusted.
fn despawn_layer_children(
    commands: &mut Commands,
    parent: Entity,
    children: &Query<&Children>,
    composites: &Query<(), With<crate::ui_layers::Composite>>,
) {
    let Ok(list) = children.get(parent) else {
        return;
    };
    for child in list.iter() {
        if !composites.contains(child) {
            commands.entity(child).despawn();
        }
    }
}

/// Refreshes the open overview's fog of war, explored places and quest markers in place as the
/// hero walks and crosses sector boundaries.
#[expect(
    clippy::too_many_arguments,
    reason = "the overview's layers, the land explored, the quests and the assets"
)]
fn refresh(
    mut commands: Commands,
    overview: Res<Overview>,
    (images, assets, mut pictures): (Res<UiImages>, Res<AssetServer>, ResMut<Assets<Image>>),
    (land, texts): (Res<crate::explored::Land>, Option<Res<Texts>>),
    (live, seek, map): (
        Option<Res<crate::scripts::ScriptState>>,
        crate::compass::Seek,
        Option<Res<crate::world_map::Map>>,
    ),
    mut fog_tiles: Query<(&mut crate::minimap::FogTile, &mut ImageNode)>,
    mut place_layers: Query<(Entity, &mut PlaceLayer)>,
    mut quest_layers: Query<(Entity, &mut QuestLayer)>,
    (children, composites): (
        Query<&Children>,
        Query<(), With<crate::ui_layers::Composite>>,
    ),
) {
    let Some(laid) = overview.laid.filter(|_| overview.shown) else {
        return;
    };
    let land_changed = land.is_changed();
    if land_changed {
        crate::minimap::refresh_fog(&land, &mut pictures, &mut fog_tiles);
    }
    let Some(live) = live.as_deref() else {
        return;
    };
    let pin = map.as_deref().and_then(crate::world_map::Map::pin_target);
    if let Ok((entity, mut layer)) = place_layers.single_mut() {
        let places = live.map_places();
        if land_changed
            || layer.sector != laid.sector
            || places.len() != layer.total
            || pin != layer.pin
        {
            let visible = crate::world_map::visible_places(places, &land, None, laid.current);
            layer.total = places.len();
            layer.sector = laid.sector;
            if visible != layer.visible || pin != layer.pin {
                despawn_layer_children(&mut commands, entity, &children, &composites);
                crate::world_map::spawn_places_in_lens(
                    &mut commands,
                    entity,
                    (&images, &assets),
                    (&visible, pin),
                    laid.origin,
                );
                layer.visible = visible;
                layer.pin = pin;
            }
        }
    }
    if let Ok((entity, mut layer)) = quest_layers.single_mut() {
        let listed = crate::world_map::lens_quests(live, &seek, None, laid.current);
        if listed != layer.0 {
            despawn_layer_children(&mut commands, entity, &children, &composites);
            crate::world_map::spawn_quests_in_lens(
                &mut commands,
                entity,
                (&images, &assets, texts.as_deref()),
                &listed,
                laid.origin,
            );
            layer.0 = listed;
        }
    }
}

/// The creatures' marks layer of the overview's lens, reusing pooled mark nodes across frames.
#[derive(Component, Default)]
struct CreatureLayer {
    /// Pooled child [`crate::lens_creatures::MarkNode`] entities kept under this layer.
    marks: Vec<Entity>,
}

/// Updates the creatures' marks in the overview's plane in place each frame (#1571, `lens_creatures`).
fn marks(
    mut commands: Commands,
    overview: Res<Overview>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    creatures: crate::lens_creatures::Creatures,
    mut layers: Query<(Entity, &mut CreatureLayer)>,
    mut mark_nodes: Query<
        (&mut Node, &mut ImageNode, &mut Visibility),
        With<crate::lens_creatures::MarkNode>,
    >,
    mut classes: Local<std::collections::HashMap<u32, u8>>,
) {
    let (Some(laid), Ok((entity, mut layer))) = (
        overview.laid.filter(|_| overview.shown),
        layers.single_mut(),
    ) else {
        return;
    };
    let marks = creatures.marks(laid.current, false, &mut classes);
    crate::lens_creatures::sync(
        &mut commands,
        (entity, &mut layer.marks),
        (&images, &assets),
        &marks,
        laid.origin,
        &mut mark_nodes,
    );
}

/// A new game's overview, hidden.
fn reset(mut overview: ResMut<Overview>) {
    *overview = Overview::default();
}

/// The overview map.
pub struct OverviewPlugin;

impl Plugin for OverviewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Overview>()
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(
                Update,
                (hold, show, refresh, marks, arrows, region_line)
                    .chain()
                    .after(crate::frame::Step::Follow)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lens_shows_the_heros_place_raised_by_its_height() {
        let ground = Vec3::new(3_000.0, 0.0, 2_000.0);
        assert!((raised(ground) - crate::minimap::iso(ground.xz())).length() < 1e-3);
        let up = raised(ground + Vec3::Y * 50.0) - raised(ground);
        assert!(up.x.abs() < 1e-3 && (up.y + crate::iso::pixels_of(50.0)).abs() < 1e-3);
    }

    #[test]
    fn the_grounds_alpha_is_the_transparencys_complement_at_least_96() {
        assert_eq!(ground_alpha(127), 128.0 / 255.0);
        assert_eq!(ground_alpha(0), 1.0);
        assert_eq!(ground_alpha(200), 96.0 / 255.0);
        assert_eq!(ground_alpha(254), 96.0 / 255.0);
    }

    #[test]
    fn a_markers_arrow_stands_where_its_ray_leaves_the_view_shrunk_by_8() {
        assert_eq!(ARROWS_RECT.min, VIEW.min + 8.0);
        assert_eq!(ARROWS_RECT.max, VIEW.max - 8.0);
        // Straight left: the left edge, at the middle's height.
        let (edge, at) = edge_of(Vec2::new(-10.0, 0.0)).unwrap_or_default();
        assert_eq!(edge, 2);
        assert_eq!(at, Vec2::new(170.0, 382.0));
        // The Seraphim's start's novice, (−188, 341) of `0x4A5980`: the bottom edge, the square
        // from (365, 631) to (377, 643), where the original's 11 × 11 texels show at (366, 632).
        let (edge, at) = edge_of(Vec2::new(-188.0, 341.0)).unwrap_or_default();
        assert_eq!(edge, 1);
        assert_eq!(at.y, 637.0);
        assert_eq!(arrow_corner(at), Vec2::new(365.0, 631.0));
        // Up and right, steeper than the corner: the top; flatter: the right.
        assert_eq!(edge_of(Vec2::new(600.0, -509.0)).map(|(e, _)| e), Some(0));
        assert_eq!(edge_of(Vec2::new(700.0, -509.0)).map(|(e, _)| e), Some(3));
        assert!(edge_of(Vec2::ZERO).is_none());
    }

    #[test]
    fn walking_within_one_sector_refreshes_the_open_overviews_fog_in_place() {
        use opensacred_rules::explored::Stamp;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Font>()
            .init_resource::<Overview>()
            .init_resource::<UiImages>()
            .insert_resource(crate::minimap::Minimaps::for_test_grid(
                (47..=53).flat_map(|x| (36..=42).map(move |y| (x, y))),
            ))
            .init_resource::<crate::explored::Land>()
            .init_resource::<crate::terrain::Heights>()
            .add_systems(Update, (show, refresh).chain());

        let start = crate::paths::centre((3236, 2511));
        app.world_mut()
            .resource_mut::<crate::explored::Land>()
            .stamp((3236, 2511), Stamp::Night);
        let hero = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(start.x, 0.0, start.y)),
                crate::hero::Body::standing(),
            ))
            .id();
        app.world_mut().resource_mut::<Overview>().shown = true;

        // First frame: overview builds its root, plane and fog tiles.
        app.update();
        let root_before = app
            .world_mut()
            .query_filtered::<Entity, With<OverviewRoot>>()
            .single(app.world())
            .expect("overview root spawned");
        let fog_handles = |world: &mut World| -> Vec<AssetId<Image>> {
            let mut q = world.query_filtered::<&ImageNode, With<crate::minimap::FogTile>>();
            q.iter(world).map(|node| node.image.id()).collect()
        };
        let before_ids = fog_handles(app.world_mut());
        assert_eq!(before_ids.len(), 25);

        // Hero walks within sector (50, 39) to an unexplored cell and stamps it.
        let walked = crate::paths::centre((3236, 2541));
        app.world_mut()
            .entity_mut(hero)
            .insert(GlobalTransform::from_translation(Vec3::new(
                walked.x, 0.0, walked.y,
            )));
        app.world_mut()
            .resource_mut::<crate::explored::Land>()
            .stamp((3236, 2541), Stamp::Night);
        app.update();

        // The same OverviewRoot stays alive (no full rebuild), while the stamped sector's fog
        // image is replaced with an updated bitmap that clears (3236, 2541)'s texel.
        let root_after = app
            .world_mut()
            .query_filtered::<Entity, With<OverviewRoot>>()
            .single(app.world())
            .expect("overview root still alive");
        assert_eq!(root_after, root_before);
        let after_ids = fog_handles(app.world_mut());
        assert_ne!(after_ids, before_ids);
        let changed: Vec<AssetId<Image>> = before_ids
            .iter()
            .zip(&after_ids)
            .filter_map(|(a, b)| (a != b).then_some(*b))
            .collect();
        assert_eq!(changed.len(), 1);
        // Cell (3236, 2541) is (36, 45) in sector (50, 39), texel (18, 22) of its 32 × 32 fog.
        let updated = app
            .world()
            .resource::<Assets<Image>>()
            .get(changed[0])
            .expect("updated fog image");
        let data = updated.data.as_ref().expect("fog texels");
        assert_eq!(data[(22 * 32 + 18) * 4 + 3], 0);
        assert_eq!(data[3], u8::MAX);

        // A frame with no new cells explored replaces no fog image.
        app.update();
        assert_eq!(fog_handles(app.world_mut()), after_ids);
    }

    #[test]
    fn tab_and_middle_click_do_not_open_over_modals_portals_cinema_or_halt() {
        let run_case = |setup: fn(&mut App),
                        start_shown: bool,
                        key: Option<KeyCode>,
                        button: Option<MouseButton>|
         -> bool {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
                .init_state::<AppState>()
                .add_sub_state::<Play>()
                .add_sub_state::<crate::pause::Exporting>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .insert_resource(crate::controls::Controls::default())
                .init_resource::<crate::world_map::Map>()
                .insert_resource(Overview {
                    shown: start_shown,
                    laid: None,
                })
                .add_systems(Update, hold);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::InGame);
            app.update();
            setup(&mut app);
            if let Some(key) = key {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(key);
            }
            if let Some(button) = button {
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(button);
            }
            app.update();
            app.world().resource::<Overview>().shown
        };

        type Setup = fn(&mut App);
        let blockers: [(&str, Setup); 6] = [
            ("Exporting::Shown", |app| {
                app.world_mut()
                    .resource_mut::<NextState<Play>>()
                    .set(Play::Paused);
                app.update();
                app.world_mut()
                    .resource_mut::<NextState<crate::pause::Exporting>>()
                    .set(crate::pause::Exporting::Shown);
                app.update();
            }),
            ("purchase::Asking", |app| {
                app.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 100,
                });
            }),
            ("stables::Opened", |app| {
                let opened = crate::stables::opened(app.world_mut(), None, None);
                app.insert_resource(opened);
            }),
            ("portals::Menu", |app| {
                app.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("Halt", |app| {
                app.insert_resource(crate::pause::Halt::for_test_held());
            }),
            ("cinema", |app| {
                app.insert_resource(crate::cinema::Look::for_test_shown());
            }),
        ];

        for (label, setup) in blockers {
            assert!(
                !run_case(setup, false, Some(KeyCode::Tab), None),
                "{label} must block Tab"
            );
            assert!(
                !run_case(setup, false, None, Some(MouseButton::Middle)),
                "{label} must block middle click"
            );
        }

        // An already-shown overview hides immediately when cinema starts.
        assert!(!run_case(
            |app| {
                app.insert_resource(crate::cinema::Look::for_test_shown());
            },
            true,
            Some(KeyCode::Tab),
            None,
        ));

        // Control: with no blocker, Tab shows the overview.
        assert!(run_case(|_| {}, false, Some(KeyCode::Tab), None));
    }

    #[test]
    fn crossing_a_sector_boundary_keeps_overview_root_and_overlapping_tiles_alive() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Font>()
            .init_resource::<Overview>()
            .insert_resource(UiImages::test_files(&[(
                crate::lens_creatures::DOT,
                "textures/texture/dot.ktx2",
            )]))
            .insert_resource(crate::minimap::Minimaps::for_test_grid(
                (45..=55).flat_map(|x| (34..=44).map(move |y| (x, y))),
            ))
            .init_resource::<crate::explored::Land>()
            .init_resource::<crate::explored::MapSectors>()
            .init_resource::<crate::terrain::Heights>()
            .add_systems(Update, (show, refresh, marks).chain());

        // Start in sector (50, 39), just southeast of the x = 3200 boundary.
        let start = crate::paths::centre((3202, 2511));
        let hero = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(start.x, 0.0, start.y)),
                crate::hero::Body::standing(),
            ))
            .id();
        app.world_mut().resource_mut::<Overview>().shown = true;

        app.update();
        let root_before = app
            .world_mut()
            .query_filtered::<Entity, With<OverviewRoot>>()
            .single(app.world())
            .expect("overview root spawned");
        let plane_before = app
            .world_mut()
            .query_filtered::<Entity, With<Plane>>()
            .single(app.world())
            .expect("plane spawned");
        let arrows_before: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<Arrow>>()
            .iter(app.world())
            .collect();
        let marks_before: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<crate::lens_creatures::MarkNode>>()
            .iter(app.world())
            .collect();
        assert_eq!(marks_before.len(), 1);
        let fog_before: std::collections::HashMap<Entity, AssetId<Image>> = app
            .world_mut()
            .query_filtered::<(Entity, &ImageNode), With<crate::minimap::FogTile>>()
            .iter(app.world())
            .map(|(e, img)| (e, img.image.id()))
            .collect();
        assert_eq!(fog_before.len(), 25);

        // Cross northwest into sector (49, 39): OverviewRoot, Plane, Arrows, MarkNode, and the
        // 18 overlapping fog tiles must all remain the exact same entities.
        let across = crate::paths::centre((3197, 2511));
        app.world_mut()
            .entity_mut(hero)
            .insert(GlobalTransform::from_translation(Vec3::new(
                across.x, 0.0, across.y,
            )));
        app.update();

        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<OverviewRoot>>()
                .single(app.world())
                .unwrap(),
            root_before
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Plane>>()
                .single(app.world())
                .unwrap(),
            plane_before
        );
        let arrows_after: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<Arrow>>()
            .iter(app.world())
            .collect();
        assert_eq!(arrows_after, arrows_before);
        let marks_after: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<crate::lens_creatures::MarkNode>>()
            .iter(app.world())
            .collect();
        assert_eq!(marks_after, marks_before);
        let fog_after: std::collections::HashMap<Entity, AssetId<Image>> = app
            .world_mut()
            .query_filtered::<(Entity, &ImageNode), With<crate::minimap::FogTile>>()
            .iter(app.world())
            .map(|(e, img)| (e, img.image.id()))
            .collect();
        assert_eq!(fog_after.len(), 25);
        let kept_fog = fog_before
            .iter()
            .filter(|&(e, id)| fog_after.get(e) == Some(id))
            .count();
        assert_eq!(kept_fog, 18);

        // Cross southeast back into sector (50, 39): OverviewRoot still stays alive.
        app.world_mut()
            .entity_mut(hero)
            .insert(GlobalTransform::from_translation(Vec3::new(
                start.x, 0.0, start.y,
            )));
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<OverviewRoot>>()
                .single(app.world())
                .unwrap(),
            root_before
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<crate::minimap::FogTile>>()
                .iter(app.world())
                .count(),
            25
        );
    }
}
