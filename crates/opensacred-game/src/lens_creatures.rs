//! The creatures in the lens of the world map and of the overview (#1571; docs/re/maps.md, "The
//! lens and the fog of war"; `0x6CEAB9` to `0x6CF10E`): each living or dead creature of the
//! lens's sectors marked by a dot of 6 × 6 (`WORLDMAP_WAYPOINT`) in a colour by what it is to the
//! hero, a merchant by its cursor's picture in yellow in a quad of 48 × 48, at its iso point over
//! 12 from the lens's point; within the hero's sight on both axes, beyond it on an explored cell
//! unless red, a merchant anywhere once its area is initialised.
//!
//! The sight grows by the hero's items' modifier 853 and its sets' (`fight::sight_bonus`, #1727),
//! and is 300 by day and night where the hero's sector is a dungeon's (`0x6CE916`, #3107); a
//! ridden horse is yellow under a hero, red under a hostile rider, else blue; a creature that its
//! `CreateNPC`'s tags keep (`+0x200` `0x100` or `0x200`) is white as a talkable one; and a
//! creature on a floor stands its floor's height over 8 higher (#3107).
//!
//! The dynamic quests' cyan and the debug toggle's animals, which the release's play never shows,
//! are left out (docs/re/maps.md, "The lens and the fog of war").

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::bar::UiImages;
use crate::tooltip::argb;

/// The dot's picture and side, a merchant's quad's side, and the colours (`0x6CEAB9`): blue by
/// default, the heroes' class's, a follower of the hero's, the dead's grey, the talkable's white,
/// the hostile's red and the merchants' yellow.
pub(crate) const DOT: &str = "worldmap_waypoint";
const DOT_SIDE: f32 = 6.0;
const MERCHANT_SIDE: f32 = 48.0;
const BLUE: u32 = 0xFF00_00FF;
const HERO: u32 = 0xFFFF_E400;
const FOLLOWER: u32 = 0xFFBF_B400;
const DEAD: u32 = 0xFFA0_A0A0;
const TALKS: u32 = 0xFFFF_FFFF;
const HOSTILE: u32 = 0xFFFF_0000;
const MERCHANT: u32 = 0xFFFF_FF00;
/// A ridden horse's under a hero (`0x6CEAB9`: `0xFFFFFF00`, the merchants' yellow).
const RIDDEN: u32 = 0xFFFF_FF00;
/// The creature records' classes: the heroes' and the animals' (docs/re/fight.md).
const HEROES: u8 = 1;
const ANIMALS: u8 = 6;
/// The children's types (`0x43F670`), which the lens draws blue.
const CHILDREN: [u32; 7] = [229, 230, 231, 702, 703, 704, 705];
/// The dialogue's icons below this (unsigned: 0 to 49) are its "!" and "?", not a townsperson's
/// activity (`0x54FBC0`).
const TALK_ICONS: i32 = 50;

/// Whether a creature's dialogue icon marks it talkable in the lens (`0x54FBC0`, calling
/// `0x499E90(talk, null)`): its icon lies in `0..TALK_ICONS` (unsigned `< 50`, so negative icons
/// such as −1 do not pass; docs/re/netscript.md, "The icons over the creatures").
fn talkable_icon(value: i32) -> bool {
    (0..TALK_ICONS).contains(&value)
}
/// The hero's sight in world units by day and at night (`0x6CEAB9`).
const SIGHT: f32 = 650.0;
const NIGHT_SIGHT: f32 = 350.0;
/// Its sight where its sector is a dungeon's, by day and by night (`0x6CE916`–`0x6CE94F`).
const DUNGEON_SIGHT: f32 = 300.0;
/// A creature on a floor stands its floor's height over this higher in the lens (`0x6CEAB9`).
const FLOOR_LIFT: f32 = 8.0;
/// The merchants' trades, in the order the lens tests them, and their pictures' kinds
/// (`world_map::PEOPLE`: the trader, the smith, the combat master, the horse trader).
const TRADES: [(u32, usize); 4] = [
    (opensacred_rules::quests::MERCHANT, 0),
    (opensacred_rules::quests::WIZARD, 2),
    (opensacred_rules::quests::SMITH, 1),
    (opensacred_rules::quests::TRADER, 3),
];

/// Who rides a ridden horse, by which the lens colours it (`0x6CEAB9`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rider {
    Hero,
    Hostile,
    Other,
}

/// What a creature is to the lens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kind {
    /// Its `Creature.pak` class.
    pub class: u8,
    /// Its creature type id.
    pub creature: u32,
    /// Whether its `items.pak` category is `opensacred_rules::minds::STILL_CATEGORY` (`0x20`,
    /// `0x434070`, e.g. crabs and fish, which the lens skips).
    pub still: bool,
    /// Who rides it, a ridden horse.
    pub ridden: Option<Rider>,
    /// Whether it follows the local hero.
    pub follows_hero: bool,
    /// Whether it is alive.
    pub alive: bool,
    /// Whether `0x54FBC0` marks it talkable.
    pub talks: bool,
    /// Whether it is hostile to the local hero.
    pub hostile: bool,
    /// Its merchant flags (`+0x200`).
    pub trades: u32,
}

/// A creature's mark in the lens: a dot of a colour, or a merchant's picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    Dot(u32),
    Merchant(usize),
}

impl Mark {
    /// Whether it is red, which beyond the sight hides it.
    fn red(self) -> bool {
        self == Self::Dot(HOSTILE)
    }
}

/// The mark of a creature (`0x6CEAB9`), none for still/water creatures (`items.pak` category
/// `0x20`, `0x434070`) and peaceful animals.
pub(crate) fn mark(kind: Kind) -> Option<Mark> {
    if kind.still {
        return None;
    }
    if kind.class == HEROES {
        return Some(Mark::Dot(HERO));
    }
    if let Some(rider) = kind.ridden {
        return Some(Mark::Dot(match rider {
            Rider::Hero => RIDDEN,
            Rider::Hostile => HOSTILE,
            Rider::Other => BLUE,
        }));
    }
    if CHILDREN.contains(&kind.creature) {
        return Some(Mark::Dot(BLUE));
    }
    if kind.follows_hero {
        return Some(Mark::Dot(FOLLOWER));
    }
    if !kind.alive {
        return Some(Mark::Dot(DEAD));
    }
    if kind.talks {
        return Some(Mark::Dot(TALKS));
    }
    if kind.hostile {
        return Some(Mark::Dot(HOSTILE));
    }
    if let Some(&(_, picture)) = TRADES.iter().find(|(bit, _)| kind.trades & bit != 0) {
        return Some(Mark::Merchant(picture));
    }
    (kind.class != ANIMALS).then_some(Mark::Dot(BLUE))
}

/// Whether a mark shows (`0x6CEAB9`): within the sight on both axes, beyond it on an explored
/// cell unless red, or a merchant in an area initialised.
pub(crate) fn shows(mark: Mark, within: bool, explored: bool, merchant_area: bool) -> bool {
    within || (explored && !mark.red()) || (matches!(mark, Mark::Merchant(_)) && merchant_area)
}

/// What the lens reads of a creature.
type Seen = (
    Entity,
    &'static GlobalTransform,
    &'static crate::ai::Mind,
    Option<&'static crate::fight::Health>,
    Option<&'static crate::npcs::Dies>,
    Option<&'static crate::npcs::Talk>,
    Option<&'static crate::npcs::Trades>,
    Option<&'static crate::followers::Follower>,
    (
        Option<&'static crate::riding::Ridden>,
        Option<&'static crate::crowd::InTheWay>,
    ),
);

/// The hero components read by [`Creatures`].
type SeenHero = (
    Entity,
    &'static GlobalTransform,
    &'static crate::hero::Body,
    Option<&'static crate::fight::Base>,
    Option<&'static crate::fight::Holding>,
    Option<&'static crate::fight::Combat>,
);

/// The world's creatures as the lens reads them.
#[derive(SystemParam)]
pub(crate) struct Creatures<'w, 's> {
    creatures: Query<'w, 's, Seen>,
    heroes: Query<'w, 's, SeenHero>,
    clock: Option<Res<'w, crate::daynight::Clock>>,
    land: Res<'w, crate::explored::Land>,
    sectors: Res<'w, crate::explored::MapSectors>,
    streamer: Option<Res<'w, crate::sectors::Streamer>>,
    npcs: Option<Res<'w, crate::npcs::Npcs>>,
    data: Option<Res<'w, crate::game::Data>>,
    heights: Option<Res<'w, crate::terrain::Heights>>,
    dungeons: Option<Res<'w, crate::daynight::Dungeons>>,
}

impl Creatures<'_, '_> {
    /// The marks, world points and floors' lifts in the lens's pixels of the creatures in the
    /// lens's 25-sector diamond about the iso plane's `point` (`|dx| + |dy| <= 3`, `0x6CEAB9`),
    /// skipping hidden sectors when `hide_hidden` is set (the world map's lens, `0x6CA81A`).
    pub(crate) fn marks(
        &self,
        point: Vec2,
        hide_hidden: bool,
        classes: &mut HashMap<u32, u8>,
    ) -> Vec<(Vec2, f32, Mark)> {
        if classes.is_empty()
            && let Some(creatures) = self
                .data
                .as_deref()
                .and_then(|data| data.0.tables.creatures().ok())
        {
            classes.extend(
                creatures
                    .iter()
                    .map(|creature| (creature.id, creature.class)),
            );
        }
        let mut marks = Vec::new();
        let Some((hero_entity, hero_at, body, base, holding, combat)) = self.heroes.iter().next()
        else {
            return marks;
        };
        let visible_sector = |sector: (i32, i32)| {
            crate::minimap::in_diamond(sector, point)
                && !(hide_hidden
                    && self
                        .dungeons
                        .as_deref()
                        .is_some_and(|dungeons| dungeons.hides(sector)))
        };
        let hero = hero_at.translation().xz();
        let hero_cell = crate::paths::cell_of(hero.x, hero.y);
        let hero_sector = (hero_cell.0.div_euclid(64), hero_cell.1.div_euclid(64));
        if visible_sector(hero_sector) {
            let lift = self
                .heights
                .as_deref()
                .map_or(0.0, |heights| heights.lift(body.level()));
            marks.push((hero, lift / FLOOR_LIFT, Mark::Dot(HERO)));
        }
        let night = self
            .clock
            .as_deref()
            .is_some_and(|clock| clock.phase() != crate::daynight::Phase::Day);
        // The hero's items' and sets' far sight (`0x570ED0`; docs/re/items.md, "The bonus effects
        // that the code reads", #1727).
        let bonus = holding.map_or(0.0, |holding| {
            opensacred_rules::fight::sight_bonus(
                &holding.0,
                base.map_or(0, |base| base.0.id),
                crate::drops::attributes_of(combat),
            )
        });
        let dungeon = self
            .dungeons
            .as_deref()
            .is_some_and(|dungeons| dungeons.holds(hero.x, hero.y));
        let sight = if dungeon {
            DUNGEON_SIGHT
        } else if night {
            NIGHT_SIGHT
        } else {
            SIGHT
        } + bonus;
        let initialised = crate::explored::initialised(&self.sectors, self.streamer.as_deref());
        let rider = |ridden: &crate::riding::Ridden| {
            if ridden.rider == hero_entity {
                Rider::Hero
            } else if self
                .creatures
                .get(ridden.rider)
                .is_ok_and(|(_, _, mind, ..)| mind.hostile())
            {
                Rider::Hostile
            } else {
                Rider::Other
            }
        };
        for (entity, place, mind, health, dies, talk, trades, follower, (ridden, way)) in
            &self.creatures
        {
            let at = place.translation().xz();
            let cell = crate::paths::cell_of(at.x, at.y);
            let sector = (cell.0.div_euclid(64), cell.1.div_euclid(64));
            if !visible_sector(sector) {
                continue;
            }
            let kind = Kind {
                class: classes.get(&mind.creature).copied().unwrap_or(0),
                creature: mind.creature,
                still: mind.still,
                ridden: ridden.map(rider),
                follows_hero: follower.is_some_and(|follower| follower.master == hero_entity),
                alive: dies.is_none() && health.is_none_or(|health| health.current > 0),
                talks: mind.kept
                    || talk.is_some_and(|talk| {
                        self.npcs
                            .as_deref()
                            .and_then(|npcs| npcs.icon(&talk.0))
                            .is_some_and(talkable_icon)
                    }),
                hostile: mind.hostile(),
                trades: trades.map_or(0, |trades| trades.0),
            };
            let Some(mark) = mark(kind) else {
                continue;
            };
            let within = (at - hero).abs().max_element() <= sight;
            let explored = self.land.explored(cell);
            let merchant_area = self
                .streamer
                .as_deref()
                .and_then(|streamer| {
                    let sector = (
                        u32::try_from(cell.0.div_euclid(64)).ok()?,
                        u32::try_from(cell.1.div_euclid(64)).ok()?,
                    );
                    streamer.area(sector)
                })
                .is_some_and(|area| initialised.contains(&area));
            if entity != hero_entity && shows(mark, within, explored, merchant_area) {
                let lift = way
                    .zip(self.heights.as_deref())
                    .map_or(0.0, |(way, heights)| heights.lift(way.level));
                marks.push((at, lift / FLOOR_LIFT, mark));
            }
        }
        marks
    }
}

/// A pooled creature-mark UI node managed by [`sync`].
#[derive(Component)]
pub(crate) struct MarkNode;

/// Resolves a creature mark into its texture path, layout box, and tint colour relative to a
/// plane whose screen point `(512, 384)` shows `point`.
fn mark_visual<'a>(
    images: &'a UiImages,
    dot: Option<&'a str>,
    (at, lift, mark): (Vec2, f32, Mark),
    point: Vec2,
) -> Option<(&'a str, Node, Color)> {
    let place = (crate::minimap::iso(at) - point.trunc()) / 12.0 + Vec2::new(512.0, 384.0)
        - Vec2::new(0.0, lift);
    let (file, side, colour) = match mark {
        Mark::Dot(colour) => (dot, DOT_SIDE, colour),
        Mark::Merchant(kind) => (
            crate::world_map::PEOPLE
                .get(kind)
                .and_then(|name| images.file(name)),
            MERCHANT_SIDE,
            MERCHANT,
        ),
    };
    let file = file?;
    Some((
        file,
        crate::bar::placed(place - Vec2::splat(side / 2.0), Vec2::splat(side)),
        argb(colour),
    ))
}

/// Spawns the marks `marks` as the children of `parent`, a plane whose screen point
/// (512, 384) shows the iso point `point`.
pub(crate) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    (images, assets): (&UiImages, &AssetServer),
    marks: &[(Vec2, f32, Mark)],
    point: Vec2,
) {
    let dot = images.file(DOT);
    for &entry in marks {
        let Some((file, node, colour)) = mark_visual(images, dot, entry, point) else {
            continue;
        };
        let child = commands
            .spawn((
                ImageNode::new(crate::hud::image(assets, file.to_owned())).with_color(colour),
                node,
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(child);
    }
}

/// Synchronises `marks` into pooled [`MarkNode`] children of `parent` anchored at `point`,
/// updating existing nodes in place and hiding unused ones so steady frames neither spawn nor
/// despawn UI entities.
pub(crate) fn sync(
    commands: &mut Commands,
    (parent, pool): (Entity, &mut Vec<Entity>),
    (images, assets): (&UiImages, &AssetServer),
    marks: &[(Vec2, f32, Mark)],
    point: Vec2,
    nodes: &mut Query<(&mut Node, &mut ImageNode, &mut Visibility), With<MarkNode>>,
) {
    let dot = images.file(DOT);
    let mut used = 0;
    for &entry in marks {
        let Some((file, wanted_node, colour)) = mark_visual(images, dot, entry, point) else {
            continue;
        };
        let handle = crate::hud::image(assets, file.to_owned());
        if let Some(&entity) = pool.get(used)
            && let Ok((mut node, mut picture, mut visibility)) = nodes.get_mut(entity)
        {
            node.set_if_neq(wanted_node);
            if picture.image.id() != handle.id() {
                picture.image = handle;
            }
            if picture.color != colour {
                picture.color = colour;
            }
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            let entity = commands
                .spawn((
                    MarkNode,
                    ImageNode::new(handle).with_color(colour),
                    wanted_node,
                    Visibility::Inherited,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(parent).add_child(entity);
            if used < pool.len() {
                pool[used] = entity;
            } else {
                pool.push(entity);
            }
        }
        used += 1;
    }
    for &entity in &pool[used..] {
        if let Ok((_, _, mut visibility)) = nodes.get_mut(entity) {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_creatures_mark_follows_the_lens_order() {
        let townsperson = Kind {
            class: 2,
            creature: 644,
            alive: true,
            ..Kind::default()
        };
        assert_eq!(mark(townsperson), Some(Mark::Dot(BLUE)));
        assert_eq!(
            mark(Kind {
                class: HEROES,
                ..townsperson
            }),
            Some(Mark::Dot(HERO))
        );
        let wolf = Kind {
            class: ANIMALS,
            hostile: true,
            ..townsperson
        };
        assert_eq!(mark(wolf), Some(Mark::Dot(HOSTILE)));
        assert_eq!(
            mark(Kind {
                alive: false,
                ..wolf
            }),
            Some(Mark::Dot(DEAD))
        );
        assert_eq!(
            mark(Kind {
                hostile: false,
                ..wolf
            }),
            None
        );
        assert_eq!(
            mark(Kind {
                trades: opensacred_rules::quests::TRADER,
                ..townsperson
            }),
            Some(Mark::Merchant(3))
        );
        assert_eq!(
            mark(Kind {
                talks: true,
                trades: opensacred_rules::quests::MERCHANT,
                ..townsperson
            }),
            Some(Mark::Dot(TALKS))
        );
        assert_eq!(
            mark(Kind {
                creature: 703,
                ..wolf
            }),
            Some(Mark::Dot(BLUE))
        );
        assert_eq!(
            mark(Kind {
                still: true,
                creature: 644,
                ..townsperson
            }),
            None
        );
        assert_eq!(
            mark(Kind {
                still: false,
                creature: 164,
                ..townsperson
            }),
            Some(Mark::Dot(BLUE))
        );
        // A ridden horse by its rider, before the children and the dead: yellow under a hero, red
        // under a hostile rider, else blue (#3107).
        let horse = Kind {
            class: 4,
            alive: false,
            ..townsperson
        };
        for (rider, colour) in [
            (Rider::Hero, RIDDEN),
            (Rider::Hostile, HOSTILE),
            (Rider::Other, BLUE),
        ] {
            assert_eq!(
                mark(Kind {
                    ridden: Some(rider),
                    ..horse
                }),
                Some(Mark::Dot(colour))
            );
        }
        assert_eq!(mark(horse), Some(Mark::Dot(DEAD)));
        // Beyond the sight: a red one hides, a merchant shows in an area initialised.
        assert!(!shows(Mark::Dot(HOSTILE), false, true, true));
        assert!(shows(Mark::Dot(BLUE), false, true, false));
        assert!(shows(Mark::Merchant(0), false, false, true));
        assert!(!shows(Mark::Dot(BLUE), false, false, true));
        // Only dialogue icons in 0..50 (unsigned < 50) mark a creature talkable; negative values
        // such as −1 do not pass (`0x54FBC0`).
        assert!(!talkable_icon(-1));
        assert!(talkable_icon(0));
        assert!(talkable_icon(8));
        assert!(talkable_icon(13));
        assert!(talkable_icon(49));
        assert!(!talkable_icon(50));
    }

    #[test]
    fn traders_render_as_merchants_and_hidden_icon_talkables_as_white_dots() {
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        world.init_resource::<crate::explored::Land>();
        world.init_resource::<crate::explored::MapSectors>();
        world.insert_resource(crate::npcs::Npcs::with_icons(&[("auftrag10", 8)]));
        world.spawn((crate::hero::Body::standing(), GlobalTransform::default()));
        let mind = |creature| {
            let mut m = crate::ai::Mind::new(
                Vec3::ZERO,
                0,
                (false, true),
                None,
                [70.0, 180.0],
                (creature, 3),
            );
            m.side = 3;
            m
        };
        // A merchant with `Trades(MERCHANT)` and no `Talk` must yield `Mark::Merchant(0)`, not
        // `Mark::Dot(TALKS)`.
        world.spawn((
            GlobalTransform::from_xyz(100.0, 0.0, 0.0),
            mind(322),
            crate::npcs::Trades(opensacred_rules::quests::MERCHANT),
        ));
        // A creature with `Talk` (even when its icon is hidden `8`/`13` with no `Icon` component)
        // yields `Mark::Dot(TALKS)`.
        world.spawn((
            GlobalTransform::from_xyz(200.0, 0.0, 0.0),
            mind(644),
            crate::npcs::Talk("auftrag10".into()),
        ));
        // Empty or unknown Talk dialogue must NOT default to talkable (0x54FBC0: 0 < +0x245).
        world.spawn((
            GlobalTransform::from_xyz(250.0, 0.0, 0.0),
            mind(644),
            crate::npcs::Talk(String::new()),
        ));
        world.spawn((
            GlobalTransform::from_xyz(300.0, 0.0, 0.0),
            mind(644),
            crate::npcs::Talk("NoSuchTalk".into()),
        ));
        // A still creature (items.pak category 0x20) is skipped even outside 163..=166.
        let mut still_mind = mind(644);
        still_mind.still = true;
        world.spawn((GlobalTransform::from_xyz(350.0, 0.0, 0.0), still_mind));

        let mut state: SystemState<Creatures> = SystemState::new(&mut world);
        let creatures = state.get(&world).unwrap();
        let mut classes = HashMap::from([(322, 2), (644, 2)]);
        let marks = creatures.marks(Vec2::ZERO, false, &mut classes);
        assert!(
            marks
                .iter()
                .any(|&(at, _, m)| at == Vec2::new(100.0, 0.0) && m == Mark::Merchant(0)),
            "merchant should render as Mark::Merchant(0), got {marks:?}"
        );
        assert!(
            marks
                .iter()
                .any(|&(at, _, m)| at == Vec2::new(200.0, 0.0) && m == Mark::Dot(TALKS)),
            "talkable should render as Mark::Dot(TALKS), got {marks:?}"
        );
        assert!(
            marks
                .iter()
                .any(|&(at, _, m)| at == Vec2::new(250.0, 0.0) && m == Mark::Dot(BLUE)),
            "empty Talk must render as blue, got {marks:?}"
        );
        assert!(
            marks
                .iter()
                .any(|&(at, _, m)| at == Vec2::new(300.0, 0.0) && m == Mark::Dot(BLUE)),
            "unknown Talk must render as blue, got {marks:?}"
        );
        assert!(
            !marks.iter().any(|&(at, _, _)| at == Vec2::new(350.0, 0.0)),
            "still creature must be skipped, got {marks:?}"
        );
    }

    #[test]
    fn hero_dot_applies_upper_floor_height_lift() {
        use bevy::ecs::system::SystemState;

        let floor = (50, 39, 2);
        let at = crate::paths::centre((50 * 64 + 10, 39 * 64 + 10));
        let iso = crate::minimap::iso(at);

        let mut world = World::new();
        world.init_resource::<crate::explored::Land>();
        world.init_resource::<crate::explored::MapSectors>();
        world.insert_resource(crate::terrain::Heights::for_test_lift(floor, 80.0));
        let hero = world
            .spawn((
                crate::hero::Body::standing_on(Some(floor)),
                GlobalTransform::from_xyz(at.x, 0.0, at.y),
            ))
            .id();

        let mut state: SystemState<Creatures> = SystemState::new(&mut world);
        let mut classes = HashMap::new();
        let marks = state.get(&world).unwrap().marks(iso, false, &mut classes);
        assert_eq!(marks, vec![(at, 80.0 / FLOOR_LIFT, Mark::Dot(HERO))]);

        // Ground level yields 0.0 lift.
        world
            .entity_mut(hero)
            .insert(crate::hero::Body::standing_on(None));
        let marks = state.get(&world).unwrap().marks(iso, false, &mut classes);
        assert_eq!(marks, vec![(at, 0.0, Mark::Dot(HERO))]);
    }

    #[test]
    fn marks_follow_the_25_sector_diamond_and_hidden_filter_including_hero() {
        use bevy::ecs::system::SystemState;
        use opensacred_rules::explored::Stamp;

        let cell_in = |(sx, sy): (i32, i32)| (sx * 64 + 32, sy * 64 + 32);
        let centre = cell_in((50, 39));
        let tip = cell_in((53, 39)); // |dx| + |dy| == 3 (inside diamond)
        let corner = cell_in((52, 41)); // |dx| == 2, |dy| == 2 (outside diamond)
        let hidden = cell_in((51, 39)); // hidden dungeon sector inside diamond

        let mut land = crate::explored::Land::default();
        for cell in [centre, tip, corner, hidden] {
            land.stamp(cell, Stamp::Night);
        }

        let mut world = World::new();
        world.insert_resource(land);
        world.init_resource::<crate::explored::MapSectors>();
        world.insert_resource(crate::daynight::Dungeons::with_sectors([(51, 39)]));

        let hero_pos = crate::paths::centre(centre);
        let tip_pos = crate::paths::centre(tip);
        let corner_pos = crate::paths::centre(corner);
        let hidden_pos = crate::paths::centre(hidden);

        let hero = world
            .spawn((
                crate::hero::Body::standing(),
                GlobalTransform::from_xyz(hero_pos.x, 0.0, hero_pos.y),
            ))
            .id();
        let make_mind = || {
            let mut m =
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (644, 3));
            m.side = 3;
            m
        };
        for pos in [tip_pos, corner_pos, hidden_pos] {
            world.spawn((GlobalTransform::from_xyz(pos.x, 0.0, pos.y), make_mind()));
        }

        let mut state: SystemState<Creatures> = SystemState::new(&mut world);
        let mut classes = HashMap::from([(644, 2)]);
        let iso_centre = crate::minimap::iso(hero_pos);

        // World-map lens (`hide_hidden = true`): keeps hero & tip, drops square corner & hidden.
        let world_marks = state
            .get(&world)
            .unwrap()
            .marks(iso_centre, true, &mut classes);
        assert!(
            world_marks
                .iter()
                .any(|&(at, _, m)| at == hero_pos && m == Mark::Dot(HERO))
        );
        assert!(world_marks.iter().any(|&(at, _, _)| at == tip_pos));
        assert!(!world_marks.iter().any(|&(at, _, _)| at == corner_pos));
        assert!(!world_marks.iter().any(|&(at, _, _)| at == hidden_pos));

        // Overview lens (`hide_hidden = false`): includes hidden sector, still drops square corner.
        let overview_marks = state
            .get(&world)
            .unwrap()
            .marks(iso_centre, false, &mut classes);
        assert!(overview_marks.iter().any(|&(at, _, _)| at == tip_pos));
        assert!(!overview_marks.iter().any(|&(at, _, _)| at == corner_pos));
        assert!(overview_marks.iter().any(|&(at, _, _)| at == hidden_pos));

        // Lens pointed far away at (10, 10): hero is omitted.
        let far_iso = crate::minimap::iso(crate::paths::centre(cell_in((10, 10))));
        let far_marks = state
            .get(&world)
            .unwrap()
            .marks(far_iso, true, &mut classes);
        assert!(!far_marks.iter().any(|&(_, _, m)| m == Mark::Dot(HERO)));

        // Hero standing inside hidden sector (51, 39): omitted on world-map lens, shown on overview.
        world
            .entity_mut(hero)
            .insert(GlobalTransform::from_xyz(hidden_pos.x, 0.0, hidden_pos.y));
        let hidden_world = state
            .get(&world)
            .unwrap()
            .marks(iso_centre, true, &mut classes);
        assert!(!hidden_world.iter().any(|&(_, _, m)| m == Mark::Dot(HERO)));
        let hidden_overview = state
            .get(&world)
            .unwrap()
            .marks(iso_centre, false, &mut classes);
        assert!(
            hidden_overview
                .iter()
                .any(|&(_, _, m)| m == Mark::Dot(HERO))
        );
    }

    #[test]
    fn sync_reuses_mark_nodes_in_place_and_hides_unused_slots() {
        use bevy::ecs::system::RunSystemOnce;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .insert_resource(UiImages::test_files(&[(DOT, "textures/texture/dot.ktx2")]));
        let parent = app.world_mut().spawn_empty().id();
        let mut pool = Vec::new();

        let run_sync = |app: &mut App, pool: &mut Vec<Entity>, marks: Vec<(Vec2, f32, Mark)>| {
            let mut local = std::mem::take(pool);
            let out = app
                .world_mut()
                .run_system_once(
                    move |mut commands: Commands,
                          images: Res<UiImages>,
                          assets: Res<AssetServer>,
                          mut nodes: Query<
                        (&mut Node, &mut ImageNode, &mut Visibility),
                        With<MarkNode>,
                    >| {
                        sync(
                            &mut commands,
                            (parent, &mut local),
                            (&images, &assets),
                            &marks,
                            Vec2::ZERO,
                            &mut nodes,
                        );
                        local.clone()
                    },
                )
                .unwrap();
            *pool = out;
        };

        // First frame with 2 marks spawns 2 pooled nodes.
        run_sync(
            &mut app,
            &mut pool,
            vec![
                (Vec2::new(100.0, 200.0), 0.0, Mark::Dot(HERO)),
                (Vec2::new(300.0, 400.0), 0.0, Mark::Dot(BLUE)),
            ],
        );
        assert_eq!(pool.len(), 2);
        let first_ids = pool.clone();

        // Second frame with 2 moved marks reuses the exact same 2 entities.
        run_sync(
            &mut app,
            &mut pool,
            vec![
                (Vec2::new(150.0, 220.0), 0.0, Mark::Dot(HERO)),
                (Vec2::new(350.0, 420.0), 0.0, Mark::Dot(HOSTILE)),
            ],
        );
        assert_eq!(pool, first_ids);
        assert_eq!(
            app.world().get::<Visibility>(pool[0]),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            app.world().get::<Visibility>(pool[1]),
            Some(&Visibility::Inherited)
        );

        // Shrinking to 1 mark keeps the second entity pooled and hidden.
        run_sync(
            &mut app,
            &mut pool,
            vec![(Vec2::new(150.0, 220.0), 0.0, Mark::Dot(HERO))],
        );
        assert_eq!(pool, first_ids);
        assert_eq!(
            app.world().get::<Visibility>(pool[0]),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            app.world().get::<Visibility>(pool[1]),
            Some(&Visibility::Hidden)
        );

        // Growing to 3 marks unhides slot 1 and spawns only 1 new node.
        run_sync(
            &mut app,
            &mut pool,
            vec![
                (Vec2::new(150.0, 220.0), 0.0, Mark::Dot(HERO)),
                (Vec2::new(350.0, 420.0), 0.0, Mark::Dot(BLUE)),
                (Vec2::new(500.0, 600.0), 0.0, Mark::Dot(TALKS)),
            ],
        );
        assert_eq!(pool.len(), 3);
        assert_eq!(&pool[..2], &first_ids[..]);
        assert_eq!(
            app.world().get::<Visibility>(pool[1]),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            app.world().get::<Visibility>(pool[2]),
            Some(&Visibility::Inherited)
        );
    }
}
