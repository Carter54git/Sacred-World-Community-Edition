//! The containers that the hero opens (#1380; docs/re/containers.md): the chests, barrels, vases,
//! coffins, graves, cabinets, book stands and shrines that the scripts' `CreateObj`s place, the
//! `items.pak` category 4, the client's `cChest3D`. A left click on one gives the hero the event 7
//! and the AI's state 1 (`0x53A170`), which walks it there and, standing within 300 of it with a
//! straight line of walkable cells to it (`0x4FCC80`), sends it the event `0x21`: its own trigger
//! opens with its model's clip of the slot 170
//! (`MOTION_ACTIVATE`) and its type's sound (`0x44BCD0`, `0x695800`), its `Take:` function runs,
//! which fills it (`0x4A71F0`), and it throws what it holds to the hero (`0x5C9BA0`, #1381) and is
//! emptied for good (`+0x14` bit `0x4000`): the cursor shows no hand over it, a click on it does
//! nothing, and its sector places it again emptied. Its function's `FillChest`s (78, `0x4A02A0`;
//! `opensacred_rules::containers`) make what it holds, seeded by the hero and the container, which
//! it throws along arcs to the hero's feet (#1381).
//!
//! The container is the one that the cursor picks (`under_cursor`, #2873); the hero walks
//! to the container's own point, its way ending beside the container's closed cell, rather than
//! where the click's ground lies (#1877): the cursor on a tall container's model, the book stand
//! under the start's gazebo, finds the ground in the pond behind it.
//!
//! A town stash (5200) opens as the others, but its window shows with the inventory instead of a
//! fill (`town_stash`, #1411): emptied only while the window shows, it closes with its clip of the
//! slot 171 (`MOTION_DEACTIVATE`) and its sound as the inventory hides (`0x6ACD80`, the event
//! `0x21`).

use std::time::Duration;

use bevy::gltf::Gltf;
use bevy::prelude::*;
use opensacred_data::netscript::{Body as RecordBody, Record, Value};
use opensacred_rules::containers::{Content, Fill, Opening};
use opensacred_rules::minds::opens_within;

use crate::attack::{self, Aim};
use crate::frame::{Control, Step, Unpaused};
use crate::hero::{self, Body};
use crate::hud::Pointer;
use crate::inventory::Shown;
use crate::npcs::{Npcs, Object};
use crate::sfx;
use crate::terrain::Heights;

/// The town stash, which opens its window rather than throwing what it holds (`0x428760`).
const STASH: u32 = 5200;

/// A container: its type, by which it sounds, its model, its clips of opening (`*_ACTIVATE`) and
/// of closing (`*_DEACTIVATE`) and its animation player once it has them, its `Take:` function
/// and its own trigger, its placement, and whether it is emptied.
#[derive(Component)]
pub struct Container {
    kind: u32,
    gltf: Handle<Gltf>,
    clip: Option<AnimationNodeIndex>,
    closing: Option<AnimationNodeIndex>,
    player: Option<Entity>,
    function: Option<String>,
    trigger: Option<String>,
    index: usize,
    /// Emptied (`+0x14` bit `0x4000`): it opens no more.
    pub emptied: bool,
}

impl Container {
    /// The container of the type `kind` and the model `gltf`, its `Take:` function and its own
    /// trigger, of the placement `index`, emptied where its hero emptied it before.
    pub(crate) fn new(
        kind: u32,
        gltf: Handle<Gltf>,
        (function, trigger): (Option<String>, Option<String>),
        index: usize,
        emptied: bool,
    ) -> Self {
        Self {
            kind,
            gltf,
            clip: None,
            closing: None,
            player: None,
            function,
            trigger,
            index,
            emptied,
        }
    }

    /// Its type, an `items.pak` slot.
    pub fn kind(&self) -> u32 {
        self.kind
    }

    /// Whether the hero may open it: not emptied (a town stash only while its window shows).
    pub fn opens(&self) -> bool {
        !self.emptied
    }
}

/// How near a container the hero opens it without a walk, in world units (`0x53A856`).
const NO_WALK_WITHIN: f32 = 100.0;
/// The frames that the hero waits for its walk to a container to be ordered.
const WALK_BEGINS_WITHIN: u8 = 10;

/// The container that the hero was sent to by a click, which it opens as it stands near once its
/// walk there ends, and whether the walk began, and the frames it waited for it.
#[derive(Component)]
pub struct Opens(Entity, bool, u8);

/// The hero's walk to open a container as a save keeps it (#3763): the container by its name.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedOpens {
    #[serde(with = "crate::names::required")]
    target: Entity,
    first: bool,
    count: u8,
}

impl bevy::ecs::entity::MapEntities for SavedOpens {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

impl crate::doings::Saves for Opens {
    type Saved = SavedOpens;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedOpens> {
        Some(SavedOpens {
            target: self.0,
            first: self.1,
            count: self.2,
        })
    }

    fn again(saved: SavedOpens, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self(
            crate::names::found(Some(saved.target))?,
            saved.first,
            saved.count,
        ))
    }
}

/// What a container of the type `kind` sounds as it opens, by `0x695800`'s choice: the chests'
/// and the barrels' profile 605 (5200 to 5213 and 5220), the shrines' 609 (5214, 5215), the
/// vase's 610 (5218), the book stand's 611 (5222), the graves' `GRAVE_OPEN01` or `02` (324, 325)
/// at even odds by `heads`; none for another type.
fn opening_sound(kind: u32, heads: bool) -> Option<sfx::Of> {
    match kind {
        5200..=5213 | 5220 => Some(sfx::Of::Profile(605, sfx::OPEN)),
        5214 | 5215 => Some(sfx::Of::Profile(609, sfx::OPEN)),
        5218 => Some(sfx::Of::Profile(610, sfx::OPEN)),
        5222 => Some(sfx::Of::Profile(611, sfx::OPEN)),
        5216 | 5217 | 5219 | 5223..=5226 => Some(sfx::Of::Id(if heads { 324 } else { 325 })),
        _ => None,
    }
}

/// On a press of the left button that went to no attack, the container that the cursor picks
/// (`under_cursor`), where the hero may open it, becomes the hero's to open, and the hero goes to its own point (`0x53A170`) on its level, as from a building's floor
/// out to a chest behind its wall (#1978), or stands where it is within 100 of it (`0x53A856`), in
/// place of the click's ground (`hero::steer`); any press ends the last such order.
/// A [`crate::hero::Deaf`] hero loses the press, its last order kept.
pub(crate) fn pick(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, under): (Res<Pointer>, Res<crate::under_cursor::UnderCursor>),
    aim: Res<Aim>,
    containers: Query<(&Container, &Object)>,
    mut heroes: Query<(Entity, &Transform, &mut Body), Without<crate::hero::Deaf>>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    for (hero, ..) in &heroes {
        commands.entity(hero).remove::<Opens>();
    }
    if pointer.0.is_none() || aim.0 {
        return;
    }
    let Some((container, (point, level))) = under.0.and_then(|entity| {
        let (container, object) = containers.get(entity).ok()?;
        container
            .opens()
            .then_some((entity, (object.at, object.level)))
    }) else {
        return;
    };
    for (hero, transform, mut body) in &mut heroes {
        debug!("containers: the hero goes to open {container}");
        if walks_to(transform.translation, point) {
            body.send_onto(point, level);
        } else {
            body.stop();
        }
        commands.entity(hero).insert(Opens(container, false, 0));
    }
}

/// Whether the hero at `hero` walks to a container at `container` to open it: farther than 100
/// from it (`0x53A856`).
fn walks_to(hero: Vec3, container: Vec3) -> bool {
    (container - hero).xz().length() > NO_WALK_WITHIN
}

/// The hero that stands, once its way to a container it was sent to ends: within 300 of the
/// container's logical position (`npcs::Object`), with a straight way to it ([`opens_from`]), it
/// opens it, else it gives up. The opening plays the container's clip and its sound, opens its
/// own trigger, runs its `Take:` function (`scripts::run_function`) and the function's
/// `FillChest`s, which fill the container and throw what it holds to the hero ([`fill`], #1381),
/// and empties it; a town stash shows its window instead, emptied while the window shows.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn open(
    mut commands: Commands,
    mut containers: Query<(&Object, &mut Container)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut heroes: Query<(Entity, &Transform, &Body, &mut Opens)>,
    (mut npcs, mut heights, crowd): (
        ResMut<Npcs>,
        ResMut<Heights>,
        Option<Res<crate::crowd::Crowd>>,
    ),
    (speed, mut stash): (
        Res<hero::GameSpeed>,
        (ResMut<crate::town_stash::Opened>, ResMut<Shown>),
    ),
    mut dice: ResMut<crate::drops::Dice>,
    (mut sounds, settings): (
        MessageWriter<sfx::Play>,
        Option<Res<crate::settings::Settings>>,
    ),
) {
    for (hero, transform, body, mut opens) in &mut heroes {
        // Its walk there, ordered for the world's next tick or begun (`hero::Body`).
        if body.target().is_some() || body.ordered() {
            opens.1 = true;
            continue;
        }
        let Ok((at, mut container)) = containers.get_mut(opens.0) else {
            commands.entity(hero).remove::<Opens>();
            continue;
        };
        // Farther than 100, it walks there first (`0x53A856`).
        let near = !walks_to(transform.translation, at.at);
        if !opens.1 && !near && opens.2 < WALK_BEGINS_WITHIN {
            opens.2 += 1;
            continue;
        }
        commands.entity(hero).remove::<Opens>();
        // The hostile creatures on the line stop it (`0x53BEDC` with the container's id, #3360).
        let level = body.level();
        let walkable = |cell| {
            heights.walkable_on(cell, level)
                && crowd
                    .as_deref()
                    .is_none_or(|crowd| !crowd.stops(cell, level, hero, true))
        };
        if !container.opens() || !opens_from(transform.translation, at.at, walkable) {
            continue;
        }
        debug!(
            "containers: the hero opens {} ({})",
            opens.0, container.kind
        );
        if let (Some(clip), Some(player)) = (container.clip, container.player)
            && let Ok((mut player, mut transitions)) = players.get_mut(player)
        {
            transitions
                .play(&mut player, clip, Duration::ZERO)
                .set_speed(speed.0);
        }
        // No sound at the lowest sound quality (`0x695865`).
        if let Some(sound) = opening_sound(container.kind, dice.0.below(2) == 0)
            .filter(|_| !crate::settings::low_sound(settings.as_deref()))
        {
            sounds.write(sfx::Play {
                sound,
                at: Some(opens.0),
                rate: (0.45, sfx::Roll::Tenths),
            });
        }
        if let Some(trigger) = &container.trigger {
            crate::npcs::open_container_trigger(&mut npcs, &mut heights, trigger);
        }
        if container.kind == STASH {
            // Its window with the inventory, emptied while it shows (`0x6ACFC0`).
            container.emptied = true;
            stash.0.0 = Some(opens.0);
            // The stash's window's show plays its (14, 2, 24), `UI_CLICK01` (`0x6ACD80`), and the
            // inventory's its own as it shows with it (#1767).
            crate::inventory::play(&mut sounds, crate::inventory::CLICK);
            if !stash.1.0 {
                stash.1.0 = true;
            }
            continue;
        }
        if let Some(function) = container.function.clone() {
            let opened = opens.0;
            commands.queue(move |world: &mut World| {
                match crate::scripts::run_function(world, &function) {
                    Ok(lines) => {
                        for line in lines {
                            debug!("containers: {line}");
                        }
                    }
                    Err(e) => warn!("containers: {e}"),
                }
                let fills = take_fills(world);
                if let Err(e) = world.run_system_cached_with(fill, (opened, fills)) {
                    warn!("containers: {e}");
                }
            });
        }
        container.emptied = true;
        npcs.emptied.insert(container.index);
    }
}

/// The record of `FillChest` (`0x4A02A0`) and its operands' tags: a container's name, a type, the
/// value, the count of books and the count of random items.
const FILL_CHEST: u16 = 78;
const NAME: u8 = 0x01;
const ITEM: u8 = 0x02;
const VALUE: u8 = 0x53;
const BOOKS: u8 = 0x86;
const RANDOMS: u8 = 0x57;
const FORCED: u8 = 0x9E;
/// How far about the hero a container's items land, along each axis (`0x5C9BA0`: `R(20, 50)`).
const LANDS_FROM: u32 = 20;
const LANDS_TO: u32 = 50;
/// The id that a container's seed takes for the local hero's (**hypothesis**: the player's).
const HERO_ID: u32 = 1;
/// The record of a container's rolls, by which its seed's generator is made.
const FILL_ROLL: usize = 0x4A02;

/// Takes the `FillChest`s that a container's function ran out of the world's records, which a
/// container's fill carries out (`fill`).
fn take_fills(world: &mut World) -> Vec<Record> {
    let Some(mut records) = world.get_resource_mut::<crate::scripts::WorldRecords>() else {
        return Vec::new();
    };
    let (fills, others) = std::mem::take(&mut records.0)
        .into_iter()
        .partition(|record| record.kind == FILL_CHEST);
    records.0 = others;
    fills
}

/// A `FillChest`'s operands ([`Fill`]).
fn fill_of(record: &Record) -> Fill {
    let RecordBody::Operands(ops) = &record.body else {
        return Fill::default();
    };
    let number = |tag: u8| {
        ops.iter().find_map(|op| match (op.tag, &op.value) {
            (t, Value::I32(n)) if t == tag => Some(*n),
            (t, Value::U16(n)) if t == tag => Some(i32::from(*n)),
            (t, Value::U8(n)) if t == tag => Some(i32::from(*n)),
            _ => None,
        })
    };
    Fill {
        value: number(VALUE),
        item: number(ITEM).and_then(|n| u32::try_from(n).ok()),
        books: number(BOOKS)
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        randoms: number(RANDOMS)
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        named: ops.iter().any(|op| op.tag == NAME),
        forced: ops.iter().any(|op| op.tag == FORCED),
    }
}

/// What a container's fill makes its contents by: the drops' tables and dice, the assets and the
/// NPCs, whose sectors' levels hold the items'.
type Making<'w> = (
    Option<Res<'w, crate::drops::Tables>>,
    ResMut<'w, crate::drops::Dice>,
    Res<'w, AssetServer>,
    Option<Res<'w, Npcs>>,
);

/// What a container's fill takes of its opener: its experience, its pack, its arts, the class's
/// runes given and the survival counter.
type Opener<'w> = (
    Res<'w, crate::fight::Experience>,
    Res<'w, crate::pickup::Pack>,
    Option<Res<'w, crate::arts::HeroArts>>,
    ResMut<'w, crate::rewards::RunesGiven>,
    Option<Res<'w, crate::drops::Survival>>,
);

/// The containers, the difficulty, the ground and the creatures standing on it, about which a
/// container's fill raises its creature.
type Around<'w, 's> = (
    Query<'w, 's, (&'static Object, &'static Container)>,
    Option<Res<'w, crate::game::Difficulty>>,
    Res<'w, Heights>,
    Option<Res<'w, crate::crowd::Crowd>>,
);

/// The hero as a container's fill reads it: its entity, its place, its base values, its body and
/// what it holds.
type Hero = (
    Entity,
    &'static Transform,
    &'static crate::fight::Base,
    &'static Body,
    (
        Option<&'static crate::fight::Holding>,
        Option<&'static crate::fight::Combat>,
    ),
);

/// Fills the container `opened` by its `FillChest`s `fills` (`0x4A02A0`) and throws what it holds
/// to the hero (`0x5C9BA0`): its items made by the item maker of the contents at their levels and
/// keys (`0x5D57C0`, #2858) and its gold, each flying from the container to a point `R(20, 50)`
/// from the hero along each axis, and a creature raised about the hero ([`raise`]).
fn fill(
    In((opened, fills)): In<(Entity, Vec<Record>)>,
    mut commands: Commands,
    (tables, mut dice, assets, npcs): Making,
    (experience, pack, arts, mut given, played): Opener,
    (containers, difficulty, heights, crowd): Around,
    heroes: Query<Hero>,
    lying: Query<&crate::drops::Lying>,
) {
    let (
        Some(tables),
        Some(npcs),
        Ok((at, container)),
        Some((hero, hero_at, base, body, (holding, combat))),
    ) = (
        tables.as_deref(),
        npcs.as_deref(),
        containers.get(opened),
        heroes.iter().next(),
    )
    else {
        return;
    };
    if fills.is_empty() {
        return;
    }
    let level = experience.0.level;
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let mut opener = crate::drops::hero(base, level);
    crate::drops::carrying(&mut opener, &pack, arts.as_deref(), tables);
    let icon_in_world = lying
        .iter()
        .any(|lying| (5101..=5106).contains(&lying.dropped.item))
        || pack
            .items
            .iter()
            .any(|(_, dropped)| (5101..=5106).contains(&dropped.item));
    // The seed of the hero and the container (`0x4A0705`).
    let seed = opensacred_rules::containers::seed(
        (base.id, HERO_ID, experience.0.points),
        (
            whole(at.at.x),
            whole(at.at.z),
            u32::try_from(container.index).unwrap_or(u32::MAX),
        ),
    );
    let mut rolls = opensacred_rules::spawning::Rng::of(
        u32::try_from(seed & 0xFFFF_FFFF).unwrap_or(0),
        u32::try_from(seed >> 32).unwrap_or(0),
        FILL_ROLL,
    );
    // The levels of the container's sector, which hold its items' (`0x5D57C0`), and of the
    // hero's, which hold its gold's (`0x4A0CE5`).
    let (sector, levels) = npcs.levels_at(at.at);
    let bonus = crate::drops::opener_bonus(
        tables,
        played
            .as_deref()
            .unwrap_or(&crate::drops::Survival::default()),
        (holding, combat),
    );
    let mut opening = Opening {
        hero: &opener,
        gold_level: npcs.gold_level(level, hero_at.translation),
        sector,
        levels,
        bonus,
        rules: tables.rules(),
        raises: Opening::raising(container.kind),
        icon_in_world,
        given: &mut given.0,
    };
    let mut made = Vec::new();
    for record in &fills {
        made.extend(opensacred_rules::containers::fill(
            &fill_of(record),
            &mut opening,
            tables.catalogue(),
            |item| tables.price(item),
            &mut rolls,
        ));
    }
    let hero_point = hero_at.translation;
    for content in made {
        let (item, made_at, key, amount) = match content {
            Content::Item { item, level, key } => (item, level, key, None),
            Content::Gold { pile, amount } => (pile, 0, 0, Some(amount)),
            Content::Creature(creature) => {
                // The point that `FillChest` asks for is two of its own values, which no test
                // passes (`0x4A07D0`): the first free point about the hero.
                let place = crate::paths::about_hero(
                    (hero, hero_point, body.level()),
                    (&heights, crowd.as_deref()),
                    false,
                );
                raise(&mut commands, creature, place, level);
                continue;
            }
        };
        let Some(mut dropped) =
            crate::drops::contained(tables, (&mut dice, difficulty), (item, made_at, key))
        else {
            continue;
        };
        if let Some(amount) = amount {
            dropped.amount = amount.max(1);
        }
        let mut aside = || {
            let along = rolls.below(LANDS_TO - LANDS_FROM + 1) + LANDS_FROM;
            let along = f32::from(u16::try_from(along).unwrap_or(0));
            if rolls.below(2) == 0 { along } else { -along }
        };
        let to = hero_point + Vec3::new(aside(), 0.0, aside());
        debug!(
            "containers: {opened} throws {item} at {made_at} of the key {key} ({})",
            dropped.amount
        );
        crate::drops::throw_to(
            &mut commands,
            (&assets, tables),
            (at.at, to, body.level()),
            dropped,
        );
    }
}

/// Raises the creature `creature` at the level `level` in the cell `(x, y)` on the floor `floor`,
/// as a grave or a shrine does where its value gives nothing (`0x4A0786`), the place about the
/// hero that `0x45FF80` gives it (`paths::about_hero`, #2858).
fn raise(
    commands: &mut Commands,
    creature: u32,
    ((x, y), floor): (crate::paths::Cell, i32),
    level: u32,
) {
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let spawn = crate::npcs::Spawn {
        creature,
        cells: vec![(x, y)],
        floor,
        level: Some(level),
        rank: crate::fight::Rank::Common,
        hostile: None,
        immortal: false,
        roams: false,
    };
    commands.queue(move |world: &mut World| {
        match world.run_system_cached_with(crate::npcs::spawn_creatures, spawn) {
            Ok(Ok(made)) => debug!("containers: raised {creature}: {made:?}"),
            Ok(Err(e)) => warn!("containers: {e}"),
            Err(e) => warn!("containers: {e}"),
        }
    });
}

/// A world coordinate as a whole number, as the object's `+0x1C` and `+0x20` hold it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a world coordinate, far within the integers' range"
)]
fn whole(value: f32) -> i32 {
    value as i32
}

/// Whether a hero standing at `hero` opens the container at `container`: within
/// [`OPENS_WITHIN`](opensacred_rules::minds::OPENS_WITHIN) of it on the ground, rounded ([`opens_within`]), and with a straight way from
/// it to the container (`0x53BEDC`, `0x4FCC80`, `paths::straight`), which lets the container's own
/// closed cell through as the line's last.
fn opens_from(hero: Vec3, container: Vec3, walkable: impl Fn(crate::paths::Cell) -> bool) -> bool {
    opens_within((container - hero).xz().length())
        && crate::paths::straight(hero.xz(), container.xz(), walkable)
}

/// Gives each container's animation player its clips of opening and of closing, the opening's
/// played to its end at once for one emptied before (its sector placed again;
/// docs/decisions/items.md, "Containers emptied by their placements").
fn clips(
    mut commands: Commands,
    mut containers: Query<&mut Container>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut players: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
    parents: Query<&ChildOf>,
) {
    for (entity, mut player) in &mut players {
        // The container this player belongs to: the nearest ancestor with `Container`.
        let mut ancestor = entity;
        let container = loop {
            if containers.contains(ancestor) {
                break Some(ancestor);
            }
            match parents.get(ancestor) {
                Ok(parent) => ancestor = parent.parent(),
                Err(_) => break None,
            }
        };
        let Some(Ok(mut container)) = container.map(|container| containers.get_mut(container))
        else {
            continue;
        };
        let Some(gltf) = gltfs.get(&container.gltf) else {
            continue;
        };
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let mut named = |end: &str| {
            gltf.named_animations
                .iter()
                .find(|(name, _)| name.ends_with(end))
                .map(|(_, clip)| graph.add_clip(clip.clone(), 1.0, root))
        };
        let opening = named("_ACTIVATE");
        container.closing = named("_DEACTIVATE");
        container.clip = opening;
        container.player = Some(entity);
        let mut transitions = AnimationTransitions::new();
        if let Some(clip) = opening.filter(|_| container.emptied) {
            // Its last pose at once: the clip at a speed that ends it in a frame.
            transitions
                .play(&mut player, clip, Duration::ZERO)
                .set_speed(crate::npcs::AT_ONCE);
        }
        commands
            .entity(entity)
            .insert((AnimationGraphHandle(graphs.add(graph)), transitions));
    }
}

/// As the inventory hides with a town stash's window shown, the window hides with it (`0x6ACD80`):
/// its (14, 2, 24), `UI_CLICK01` (seen, #1767); the stash is no more emptied and its trigger
/// closes, its lid with its clip of closing and its sound (the event `0x21`, `0x416280`, the sound
/// group 3).
fn close_stash(
    (shown, mut opened): (Res<Shown>, ResMut<crate::town_stash::Opened>),
    mut containers: Query<&mut Container>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    (mut npcs, mut heights, speed): (ResMut<Npcs>, ResMut<Heights>, Res<hero::GameSpeed>),
    mut sounds: MessageWriter<sfx::Play>,
) {
    let Some(stash) = opened.0.filter(|_| !shown.0) else {
        return;
    };
    opened.0 = None;
    crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    let Ok(mut container) = containers.get_mut(stash) else {
        return;
    };
    container.emptied = false;
    if let (Some(clip), Some(player)) = (container.closing, container.player)
        && let Ok((mut player, mut transitions)) = players.get_mut(player)
    {
        transitions
            .play(&mut player, clip, Duration::ZERO)
            .set_speed(speed.0);
    }
    sounds.write(sfx::Play {
        sound: sfx::Of::Profile(605, sfx::CLOSE),
        at: Some(stash),
        rate: (0.45, sfx::Roll::Tenths),
    });
    if let Some(trigger) = &container.trigger {
        crate::npcs::close_container_trigger(&mut npcs, &mut heights, trigger);
    }
    debug!("containers: the town stash {stash} closes");
}

/// The containers that the hero opens.
pub struct ContainersPlugin;

impl Plugin for ContainersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // After the click's walk, which it replaces, and before the items', which take
                // the click from it (`pickup::pick`).
                pick.in_set(Control)
                    .in_set(crate::frame::OnWorld)
                    .after(attack::aim)
                    .after(hero::steer)
                    .before(crate::pickup::pick),
                open.after(hero::run),
            )
                .in_set(Unpaused)
                .in_set(Step::HeroMove),
        )
        .add_systems(Update, clips)
        .add_systems(
            Update,
            close_stash
                .after(crate::inventory::Opened)
                .run_if(in_state(crate::game::AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_walks_to_a_container_farther_than_100() {
        let container = Vec3::new(1000.0, 0.0, 1000.0);
        assert!(!walks_to(Vec3::new(1060.0, 50.0, 1080.0), container));
        assert!(walks_to(Vec3::new(1060.0, 0.0, 1081.0), container));
    }

    #[test]
    fn the_hero_opens_a_container_it_stands_within_300_of() {
        let container = Vec3::new(1000.0, 0.0, 1000.0);
        let open = |_| true;
        assert!(opens_from(
            container + Vec3::new(200.0, 50.0, 200.0),
            container,
            open
        ));
        assert!(!opens_from(
            container + Vec3::new(250.0, 0.0, 250.0),
            container,
            open
        ));
        // Rounded to the nearest, 300.4 off (#4424).
        assert!(opens_from(
            container + Vec3::new(300.4, 0.0, 0.0),
            container,
            open
        ));
    }

    #[test]
    fn a_wall_between_keeps_a_container_shut_but_its_own_closed_cell_does_not() {
        let at = |x, y| {
            let point = crate::paths::centre((x, y));
            Vec3::new(point.x, 0.0, point.y)
        };
        // The container stands on its closed cell (6, 2), a wall along the column 4.
        let walkable = |(x, y): crate::paths::Cell| x != 4 && (x, y) != (6, 2);
        assert!(opens_from(at(5, 2), at(6, 2), walkable));
        assert!(opens_from(at(5, 4), at(6, 2), walkable));
        assert!(!opens_from(at(3, 2), at(6, 2), walkable));
    }

    #[test]
    fn a_container_sounds_by_its_type() {
        let profile = |kind| match opening_sound(kind, true) {
            Some(sfx::Of::Profile(profile, group)) => Some((profile, group)),
            _ => None,
        };
        assert_eq!(profile(5207), Some((605, sfx::OPEN)));
        assert_eq!(profile(5214), Some((609, sfx::OPEN)));
        assert_eq!(profile(5218), Some((610, sfx::OPEN)));
        assert_eq!(profile(5222), Some((611, sfx::OPEN)));
        assert!(matches!(opening_sound(5216, true), Some(sfx::Of::Id(324))));
        assert!(matches!(opening_sound(5216, false), Some(sfx::Of::Id(325))));
        assert!(opening_sound(5195, true).is_none());
    }

    #[test]
    fn an_emptied_container_or_a_stash_opens_no_more() {
        let container =
            |kind, emptied| Container::new(kind, Handle::default(), (None, None), 0, emptied);
        assert!(container(5201, false).opens());
        assert!(!container(5201, true).opens());
        assert!(container(STASH, false).opens());
        assert!(!container(STASH, true).opens());
    }
}
