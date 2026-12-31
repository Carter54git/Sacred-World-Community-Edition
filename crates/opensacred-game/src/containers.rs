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
/// Lower-cased shared trigger carried by the nine dwarves' chests (type 5195) and all barrel and
/// chest `TriggerPatch` cells (docs/re/containers.md, "The triggers and the locks"). Skipped by
/// [`open`] so barrel and chest cells stay solid across the world (docs/decisions/items.md,
/// "Containers emptied by their placements").
const SHARED_CHEST_TRIGGER: &str = "chesttrigger";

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

    /// The container's trigger name (`CreateObj`'s `0x29`), if any.
    pub(crate) fn trigger(&self) -> Option<&str> {
        self.trigger.as_deref()
    }

    /// The container's open (`open`) or close (`!open`) clip and its animation player entity.
    pub(crate) fn clip(&self, open: bool) -> Option<(AnimationNodeIndex, Entity)> {
        if open { self.clip } else { self.closing }.zip(self.player)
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

/// What a container of the type `kind` sounds as it opens (`open`) or closes (`!open`), by
/// `0x695800`'s choice: the chests' and the barrels' profile 605 (5200 to 5213 and 5220), the
/// shrines' 609 (5214, 5215), the vase's 610 (5218), the book stand's 611 (5222), the graves'
/// `GRAVE_OPEN01` or `02` (324, 325) at even odds by `heads` whatever the group; none for another
/// type.
pub(crate) fn sound(kind: u32, open: bool, heads: bool) -> Option<sfx::Of> {
    let group = if open { sfx::OPEN } else { sfx::CLOSE };
    match kind {
        5200..=5213 | 5220 => Some(sfx::Of::Profile(605, group)),
        5214 | 5215 => Some(sfx::Of::Profile(609, group)),
        5218 => Some(sfx::Of::Profile(610, group)),
        5222 => Some(sfx::Of::Profile(611, group)),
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

/// Whether the hero at `hero` walks to a container at `container` to open it: `0x4B2710`'s
/// rounded Euclidean distance farther than 100 (`0x53A856`).
fn walks_to(hero: Vec3, container: Vec3) -> bool {
    (container - hero).xz().length().round() > NO_WALK_WITHIN
}

/// The hero that stands, once its way to a container it was sent to ends: on a layer that does not
/// meet the container's (`0x53BD9D`, `opensacred_rules::minds::meets`) it stops and gives up;
/// within 300 of the container's logical position (`npcs::Object`), with a straight way to it
/// ([`opens_from`]), it turns to face it (`0x44DD90`) and opens it, else it gives up. A container
/// whose trigger is barred and closed (`0x8000`) refuses opening without running `Take:`, and
/// opening skips the shared [`SHARED_CHEST_TRIGGER`] so barrel and chest cells stay solid
/// (docs/decisions/items.md, "Containers emptied by their placements"). The opening plays the
/// container's clip and its sound, opens its own trigger, runs its `Take:` function
/// (`scripts::run_function`) and the function's `FillChest`s, which fill the container and throw
/// what it holds to the hero ([`fill`], #1381), and empties it; a town stash shows its window
/// instead, emptied while the window shows.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn open(
    mut commands: Commands,
    mut containers: Query<(&Object, Option<&crate::buildings::Layered>, &mut Container)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body, &mut Opens)>,
    (mut npcs, mut heights, crowd, passes): (
        ResMut<Npcs>,
        ResMut<Heights>,
        Option<Res<crate::crowd::Crowd>>,
        hero::HeroPasses,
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
    for (hero, mut transform, mut body, mut opens) in &mut heroes {
        let Ok((at, container_layered, mut container)) = containers.get_mut(opens.0) else {
            commands.entity(hero).remove::<Opens>();
            continue;
        };
        // Sub-state 2 (`0x53BD9D`, shared with doors): abort to idle if the target container lies
        // on another layer (layers 0 and 1 count as one).
        let hero_layer = crate::buildings::Layered::at(
            &heights,
            transform.translation.x,
            transform.translation.z,
            body.level(),
        )
        .layer;
        let container_layer = container_layered.map_or_else(
            || crate::buildings::Layered::at(&heights, at.at.x, at.at.z, at.level).layer,
            |layered| layered.layer,
        );
        if !opensacred_rules::minds::meets(hero_layer, container_layer) {
            debug!(
                "containers: the hero on the layer {hero_layer} stops short of {}",
                opens.0
            );
            body.stop();
            commands.entity(hero).remove::<Opens>();
            continue;
        }
        // Its walk there, ordered for the world's next tick or begun (`hero::Body`).
        if body.target().is_some() || body.ordered() {
            opens.1 = true;
            continue;
        }
        // Farther than 100, it walks there first (`0x53A856`).
        let near = !walks_to(transform.translation, at.at);
        if !opens.1 && !near && opens.2 < WALK_BEGINS_WITHIN {
            opens.2 += 1;
            continue;
        }
        commands.entity(hero).remove::<Opens>();
        // The creatures on the line stop it per the hero's step rules (`0x53BEDC`).
        let level = body.level();
        let pass = passes.of(hero);
        let walkable = |cell| {
            heights
                .straight_level(cell, level)
                .is_some_and(|at| pass.passes(&heights, crowd.as_deref(), cell, at))
        };
        if !container.opens() || !opens_from(transform.translation, at.at, walkable) {
            continue;
        }
        // A barred closed container (`0x8000`) refuses opening without playing a clip/sound or
        // running `Take:` (docs/decisions/items.md, "Containers emptied by their placements").
        if container
            .trigger
            .as_deref()
            .is_some_and(|trigger| npcs.trigger_barred_closed(trigger))
        {
            continue;
        }
        // Turn the hero to face the container on opening (`0x44DD90`).
        let toward = (at.at - transform.translation).with_y(0.0);
        if toward.length_squared() > f32::EPSILON {
            transform.rotation = hero::facing(toward);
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
        if let Some(sound) = sound(container.kind, true, dice.0.below(2) == 0)
            .filter(|_| !crate::settings::low_sound(settings.as_deref()))
        {
            sounds.write(sfx::Play {
                sound,
                at: Some(opens.0),
                rate: (0.45, sfx::Roll::Tenths),
            });
        }
        if let Some(trigger) = container
            .trigger
            .as_deref()
            .filter(|trigger| *trigger != SHARED_CHEST_TRIGGER)
        {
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
                run_fills(world, Some(opened), fills);
            });
        }
        container.emptied = true;
        npcs.emptied.insert(container.index);
    }
}

/// The record of `FillChest` (`0x4A02A0`) and its operands' tags: a container's name (`0x01`), a
/// type (`0x02`), the value (`0x53`), the count of books (`0x86`), the count of random items
/// (`0x57`), and the forced key-15 flag (`0x9E`).
pub(crate) const FILL_CHEST: u16 = 78;
const NAME: u8 = 0x01;
const ITEM: u8 = 0x02;
const VALUE: u8 = 0x53;
const BOOKS: u8 = 0x86;
const RANDOMS: u8 = 0x57;
const FORCED: u8 = 0x9E;
/// How far about the hero a container's items land, along each axis (`0x5C9BA0`: `R(20, 50)`).
const LANDS_FROM: u32 = 20;
const LANDS_TO: u32 = 50;
/// The id that a container's seed takes for the local hero's (`0x70D6E0`, `0x71CC90`).
const HERO_ID: u32 = 1;
/// The record of a container's rolls, by which its seed's generator is made.
const FILL_ROLL: usize = 0x4A02;

/// Takes the `FillChest`s that a container's function ran out of the world's records, which a
/// container's fill carries out ([`run_fills`]).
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

/// Runs `FillChest` records `fills` (`0x4A02A0`) for an opened container `opened` or for
/// container names resolved from operand `0x01` (`0x464BD0`, including fills emitted outside a
/// container's `Take:` function).
pub(crate) fn run_fills(world: &mut World, opened: Option<Entity>, fills: Vec<Record>) {
    if fills.is_empty() {
        return;
    }
    if let Err(e) = world.run_system_cached_with(fill, (opened, fills)) {
        warn!("containers: {e}");
    }
}

/// The lower-cased container name carried by a `FillChest`'s `0x01` operand (`0x464BD0`), if any.
fn fill_target(record: &Record) -> Option<String> {
    let RecordBody::Operands(ops) = &record.body else {
        return None;
    };
    ops.iter().find_map(|op| match (op.tag, &op.value) {
        (NAME, Value::Str(name) | Value::Name(name)) if !name.is_empty() => {
            Some(name.to_ascii_lowercase())
        }
        _ => None,
    })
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

/// What a container's fill takes of its opener: its experience, its pack, its town chest, its
/// arts, the class's runes given and the survival counter.
type Opener<'w> = (
    Res<'w, crate::fight::Experience>,
    Res<'w, crate::pickup::Pack>,
    Option<Res<'w, crate::town_stash::Chest>>,
    Option<Res<'w, crate::sets::WeaponSets>>,
    Option<Res<'w, crate::arts::HeroArts>>,
    ResMut<'w, crate::rewards::RunesGiven>,
    Option<Res<'w, crate::drops::Survival>>,
);

/// The containers, the difficulty, the ground and the creatures standing on it, about which a
/// container's fill raises its creature.
type Around<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static Object,
            &'static Container,
            Option<&'static crate::npcs::ObjectName>,
        ),
    >,
    Option<Res<'w, crate::game::Difficulty>>,
    Res<'w, Heights>,
    Option<Res<'w, crate::crowd::Crowd>>,
    hero::HeroPasses<'w, 's>,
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

/// Fills each `FillChest` record's target container (`0x4A02A0`)—either the container named by
/// operand `0x01` (`0x464BD0`) or `opened`—and throws what it holds to the hero (`0x5C9BA0`): its
/// items made by the item maker of the contents at their levels and keys (`0x5D57C0`, #2858) and
/// its gold, each flying from that target container to a point `R(20, 50)` from the hero along
/// each axis, and a creature raised about the hero ([`raise`]).
fn fill(
    In((opened, fills)): In<(Option<Entity>, Vec<Record>)>,
    mut commands: Commands,
    (tables, mut dice, assets, npcs): Making,
    (experience, pack, chest, sets, arts, mut given, played): Opener,
    (containers, difficulty, heights, crowd, passes): Around,
    (heroes, lying, live): (
        Query<Hero>,
        Query<&crate::drops::Lying>,
        Option<Res<crate::scripts::ScriptState>>,
    ),
) {
    let (Some(tables), Some(npcs), Some((hero, hero_at, base, body, (holding, combat)))) =
        (tables.as_deref(), npcs.as_deref(), heroes.iter().next())
    else {
        return;
    };
    if fills.is_empty() {
        return;
    }
    let level = experience.0.level;
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let spawn_item = live.as_deref().map_or(
        opensacred_rules::containers::DEFAULT_SPAWN_ITEM,
        crate::scripts::ScriptState::spawn_item,
    );
    let mut opener = crate::drops::hero(base, level, holding);
    crate::drops::carrying(
        &mut opener,
        (&pack, chest.as_deref(), sets.as_deref()),
        arts.as_deref(),
        tables,
    );
    let icon_in_world = lying
        .iter()
        .any(|lying| (5101..=5106).contains(&lying.dropped.item))
        || pack
            .items
            .iter()
            .any(|(_, dropped)| (5101..=5106).contains(&dropped.item));
    let bonus = crate::drops::opener_bonus(
        tables,
        played
            .as_deref()
            .unwrap_or(&crate::drops::Survival::default()),
        base.id,
        (holding, combat),
    );
    enum Built {
        Drop(Box<opensacred_rules::drops::Dropped>),
        Creature(u32),
    }
    let hero_point = hero_at.translation;
    let gold_level = npcs.gold_level(level, hero_point);
    for record in &fills {
        let target = match fill_target(record) {
            Some(name) => {
                let found = containers
                    .iter()
                    .find(|(.., object_name)| object_name.is_some_and(|n| n.0 == name))
                    .map(|(entity, ..)| entity);
                if found.is_none() {
                    warn!("containers: FillChest target {name:?} not found");
                }
                found
            }
            None => opened,
        };
        let Some(target) = target else {
            continue;
        };
        let Ok((_, at, container, _)) = containers.get(target) else {
            continue;
        };
        // The seed of the hero and the container (`0x4A0705`), re-seeded fresh per `FillChest`.
        let seed = opensacred_rules::containers::seed(
            (base.id, HERO_ID, experience.0.points),
            (
                whole(at.at.x),
                whole(at.at.z),
                u32::try_from(container.index).unwrap_or(u32::MAX),
            ),
        );
        let seed_lo = u32::try_from(seed & 0xFFFF_FFFF).unwrap_or(0);
        let seed_hi = u32::try_from(seed >> 32).unwrap_or(0);
        // The levels of the container's sector, which hold its items' (`0x5D57C0`), and of the
        // hero's, which hold its gold's (`0x4A0CE5`).
        let (sector, levels) = npcs.levels_at(at.at);
        let mut rolls = opensacred_rules::spawning::Rng::of(seed_lo, seed_hi, FILL_ROLL);
        let made = {
            let mut opening = Opening {
                hero: &opener,
                gold_level,
                sector,
                levels,
                bonus,
                rules: tables.rules(),
                spawn_item,
                raises: Opening::raising(container.kind),
                icon_in_world,
                given: &mut given.0,
            };
            opensacred_rules::containers::fill(
                &fill_of(record),
                &mut opening,
                tables.catalogue(),
                (&mut rolls, &mut dice.0),
                |item| tables.price(item),
                |content, rolls| match content {
                    Content::Creature(creature) => Some((Built::Creature(creature), 0)),
                    Content::Item { item, level, key } => {
                        let dropped = crate::drops::contained_with(
                            tables,
                            (rolls, difficulty),
                            (item, level, key),
                        )?;
                        let worth = tables.worth(&dropped);
                        Some((Built::Drop(Box::new(dropped)), worth))
                    }
                    Content::Gold { pile, amount } => {
                        let mut dropped = crate::drops::contained_with(
                            tables,
                            (rolls, difficulty),
                            (pile, 0, 0),
                        )?;
                        dropped.amount = amount.max(1);
                        let worth = tables.worth(&dropped);
                        Some((Built::Drop(Box::new(dropped)), worth))
                    }
                },
            )
        };
        for content in made {
            let dropped = match content {
                Built::Drop(dropped) => *dropped,
                Built::Creature(creature) => {
                    // The point that `FillChest` asks for is two of its own values, which no test
                    // passes (`0x4A07D0`): the first free point about the hero.
                    let place = crate::paths::about_hero(
                        (passes.of(hero), hero_point, body.level()),
                        (&heights, crowd.as_deref()),
                        false,
                    );
                    raise(&mut commands, creature, place, level);
                    continue;
                }
            };
            // `cChest3D::dropItems` (`0x5C9F2A`–`0x5C9F51`): every thrown category-28 rune
            // increments player statistics `+0x5710` (`0x424690`).
            if dropped.kind == opensacred_rules::drops::Kind::Rune {
                given.one_more();
            }
            // `0x4A1439` re-seeds from time before `0x5C9BA0` draws the landing offsets.
            let mut aside = || {
                let along = dice.0.below(LANDS_TO - LANDS_FROM + 1) + LANDS_FROM;
                let along = f32::from(u16::try_from(along).unwrap_or(0));
                if dice.0.below(2) == 0 { along } else { -along }
            };
            let to = hero_point + Vec3::new(aside(), 0.0, aside());
            debug!(
                "containers: {target} throws {} at {} of the key {} ({})",
                dropped.item, dropped.level, dropped.key, dropped.amount
            );
            crate::drops::throw_to(
                &mut commands,
                (&assets, tables),
                (at.at, to, body.level()),
                dropped,
            );
        }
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
        heading: None,
        items: Vec::new(),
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
    (mut sounds, settings): (
        MessageWriter<sfx::Play>,
        Option<Res<crate::settings::Settings>>,
    ),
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
    if !crate::settings::low_sound(settings.as_deref()) {
        sounds.write(sfx::Play {
            sound: sfx::Of::Profile(605, sfx::CLOSE),
            at: Some(stash),
            rate: (0.45, sfx::Roll::Tenths),
        });
    }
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
        let profile = |kind, open| match sound(kind, open, true) {
            Some(sfx::Of::Profile(profile, group)) => Some((profile, group)),
            _ => None,
        };
        assert_eq!(profile(5207, true), Some((605, sfx::OPEN)));
        assert_eq!(profile(5207, false), Some((605, sfx::CLOSE)));
        assert_eq!(profile(5214, true), Some((609, sfx::OPEN)));
        assert_eq!(profile(5218, true), Some((610, sfx::OPEN)));
        assert_eq!(profile(5222, true), Some((611, sfx::OPEN)));
        assert!(matches!(sound(5216, true, true), Some(sfx::Of::Id(324))));
        assert!(matches!(sound(5216, false, false), Some(sfx::Of::Id(325))));
        assert!(sound(5195, true, true).is_none());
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

    #[test]
    fn containers_open_applies_unseen_riding_trampling_and_wading_rules() {
        use bevy::ecs::system::RunSystemOnce;
        #[derive(Clone, Copy)]
        enum Setup {
            FootHostile,
            UnseenHostile,
            RidingPeaceful,
            TramplingPeaceful,
            FootWater,
            DaemonWadingWater,
        }
        let opens_chest = |setup: Setup| {
            let mut world = World::new();
            world.insert_resource(Npcs::bare(&[]));
            world.insert_resource(hero::GameSpeed(1.0));
            world.init_resource::<crate::town_stash::Opened>();
            world.init_resource::<Shown>();
            world.insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 0,
            )));
            world.init_resource::<Messages<sfx::Play>>();
            let mut hero_res = hero::Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero_res.creature = match setup {
                Setup::DaemonWadingWater => 9,
                _ => 3,
            };
            world.insert_resource(hero_res);

            let mut row = [0x40_u8; 8];
            if matches!(setup, Setup::FootWater | Setup::DaemonWadingWater) {
                // Wadable low nibble 2 (`WATERA` 0x92, heights 0 < 2).
                row[2] = 0x92;
                row[3] = 0x92;
            }
            let mut heights = Heights::row(&row);
            // Close row 1 along the line so `ways::straight` cannot bypass a single isolated cell
            // (`y = -1` is unloaded).
            for x in 1..=5 {
                heights.occupy((x, 1), None);
            }
            world.insert_resource(heights);

            let hero_pos = crate::iso::ground(1.5, 0.5);
            let chest_pos = crate::iso::ground(4.5, 0.5);
            let chest = world
                .spawn((
                    Object {
                        at: chest_pos,
                        level: None,
                    },
                    Container::new(5201, Handle::default(), (None, None), 0, false),
                ))
                .id();
            let hero = world
                .spawn((
                    Transform::from_translation(hero_pos),
                    Body::standing(),
                    Opens(chest, true, 0),
                ))
                .id();
            let mut crowd = crate::crowd::Crowd::default();
            crowd.add((1, 0), hero, crate::crowd::InTheWay::of(0, 0, None));
            match setup {
                Setup::FootHostile | Setup::UnseenHostile => {
                    let foe = world.spawn_empty().id();
                    crowd.add(
                        (3, 0),
                        foe,
                        crate::crowd::InTheWay::of(0, crate::crowd::flags_word([0x12]), None),
                    );
                    if matches!(setup, Setup::UnseenHostile) {
                        world.entity_mut(hero).insert(crate::spells::Unseen {
                            after: 0.0,
                            left: 10.0,
                        });
                    }
                }
                Setup::RidingPeaceful | Setup::TramplingPeaceful => {
                    let npc = world.spawn_empty().id();
                    crowd.add((3, 0), npc, crate::crowd::InTheWay::of(0, 0, None));
                    let mut horse = world.spawn_empty();
                    if matches!(setup, Setup::TramplingPeaceful) {
                        horse.insert(crate::trample::Trampling::for_test());
                    }
                    let horse = horse.id();
                    world.entity_mut(hero).insert(crate::riding::Seat::Riding {
                        horse,
                        speeds: [200.0, 300.0],
                        offset: Vec3::ZERO,
                    });
                }
                Setup::DaemonWadingWater => {
                    let mut effects = crate::effects::Effects::default();
                    effects.add(
                        opensacred_rules::fight::Effect {
                            art: u32::from(opensacred_rules::arts::FORM),
                            ..opensacred_rules::fight::Effect::new(50, 0.0)
                        },
                        30.0,
                    );
                    world.entity_mut(hero).insert(effects);
                }
                Setup::FootWater => {}
            }
            world.insert_resource(crowd);
            world.run_system_once(open).unwrap();
            world.get::<Container>(chest).unwrap().emptied
        };
        assert!(!opens_chest(Setup::FootHostile));
        assert!(opens_chest(Setup::UnseenHostile));
        assert!(!opens_chest(Setup::RidingPeaceful));
        assert!(opens_chest(Setup::TramplingPeaceful));
        assert!(!opens_chest(Setup::FootWater));
        assert!(opens_chest(Setup::DaemonWadingWater));
    }

    #[test]
    fn closing_town_stash_at_low_sound_quality_clicks_without_profile_605() {
        let run = |sound_quality: u8| {
            let mut app = App::new();
            let stash = app
                .world_mut()
                .spawn(Container::new(
                    5209,
                    Handle::default(),
                    (None, None),
                    0,
                    true,
                ))
                .id();
            let mut settings = crate::settings::Settings::default();
            settings.sound.quality = sound_quality;
            app.insert_resource(Shown(false))
                .insert_resource(crate::town_stash::Opened(Some(stash)))
                .insert_resource(Npcs::bare(&[]))
                .init_resource::<Heights>()
                .init_resource::<hero::GameSpeed>()
                .insert_resource(settings)
                .add_message::<sfx::Play>()
                .add_systems(Update, close_stash);
            app.update();
            app.world_mut()
                .resource_mut::<bevy::prelude::Messages<sfx::Play>>()
                .drain()
                .map(|play| play.sound)
                .collect::<Vec<_>>()
        };
        assert_eq!(run(0), [sfx::Of::Id(crate::inventory::CLICK)]);
        assert_eq!(
            run(1),
            [
                sfx::Of::Id(crate::inventory::CLICK),
                sfx::Of::Profile(605, sfx::CLOSE),
            ]
        );
    }

    #[test]
    fn walks_to_uses_rounded_euclidean_root_100() {
        // `0x53A856` / `0x4B2710` (#6784): rounded root `<= 100` opens without walking.
        let hero = Vec3::new(1000.0, 0.0, 1000.0);
        assert!(!walks_to(hero, Vec3::new(1100.4, 0.0, 1000.0)));
        assert!(walks_to(hero, Vec3::new(1100.6, 0.0, 1000.0)));
    }

    #[test]
    fn open_aborts_across_unmet_building_layers_and_opens_between_floor_1_and_ground() {
        // `0x53BD9D` (#6785): floor 2 cannot open a ground container (both standing and walking),
        // while floor 1 meets ground (`meets(1, 0)`).
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};

        let make_heights = || {
            let mut cells = vec![
                Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                SIDE * SIDE
            ];
            for x in 4..=6_i8 {
                for y in 4..=6_i8 {
                    let idx =
                        usize::try_from(y).unwrap_or(0) * SIDE + usize::try_from(x).unwrap_or(0);
                    cells[idx].flags = 0x1;
                    cells[idx].offsets = [4 - x, 4 - y];
                }
            }
            let floor_cells = vec![
                LayerCell {
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0xD0,
                };
                16
            ];
            let sector = Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0; 2],
                cells,
                statics: Vec::new(),
                layers: vec![
                    Layer {
                        x: 4,
                        y: 4,
                        width: 4,
                        height: 4,
                        cells: floor_cells.clone(),
                    },
                    Layer {
                        x: 4,
                        y: 4,
                        width: 4,
                        height: 4,
                        cells: floor_cells,
                    },
                ],
                buildings: vec![Building {
                    cell: u16::try_from(4 * SIDE + 4).unwrap_or_default(),
                    floors: vec![1, 2],
                    heights: vec![0, 100],
                    open: false,
                }],
            };
            let mut heights = Heights::default();
            heights.add(&sector);
            heights
        };

        let run = |floor: usize, walking: bool| {
            let heights = make_heights();
            let hero_level = heights
                .on_floor((5, 5), floor)
                .expect("test building has requested floor");
            let mut world = World::new();
            world.insert_resource(Npcs::bare(&[]));
            world.insert_resource(hero::GameSpeed(1.0));
            world.init_resource::<crate::town_stash::Opened>();
            world.init_resource::<Shown>();
            world.insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 0,
            )));
            world.init_resource::<Messages<sfx::Play>>();
            world.insert_resource(hero::Hero::new(
                String::new(),
                Default::default(),
                Vec3::ZERO,
            ));
            let chest_pos = crate::iso::ground(6.5, 5.5);
            let hero_pos = crate::iso::ground(5.5, 5.5);
            let chest_layered = crate::buildings::Layered::of(&heights, None, 0);
            world.insert_resource(heights);
            let chest = world
                .spawn((
                    Object {
                        at: chest_pos,
                        level: None,
                    },
                    chest_layered,
                    Container::new(5201, Handle::default(), (None, None), 0, false),
                ))
                .id();
            let mut body = Body::standing_on(Some(hero_level));
            if walking {
                body.send_onto(chest_pos, Some(hero_level));
            }
            let hero = world
                .spawn((
                    Transform::from_translation(hero_pos),
                    body,
                    Opens(chest, !walking, 0),
                ))
                .id();
            world.run_system_once(open).unwrap();
            (
                world.get::<Container>(chest).unwrap().emptied,
                world.get::<Opens>(hero).is_some(),
                world.get::<Body>(hero).unwrap().ordered(),
            )
        };
        // Floor 2 standing within 100 of ground chest: aborts without opening.
        assert_eq!(run(2, false), (false, false, false));
        // Floor 2 walking toward ground chest: stops walk and removes `Opens`.
        assert_eq!(run(2, true), (false, false, false));
        // Floor 1 standing within 100 of ground chest: meets(1, 0), opens cleanly.
        assert_eq!(run(1, false), (true, false, false));
    }

    #[test]
    fn open_turns_hero_to_face_container_and_town_stash() {
        // `0x44DD90` (#6786): opening a regular container or town stash rotates hero to face it.
        use bevy::ecs::system::RunSystemOnce;

        for kind in [5201_u32, STASH] {
            let mut world = World::new();
            world.insert_resource(Npcs::bare(&[]));
            world.insert_resource(hero::GameSpeed(1.0));
            world.init_resource::<crate::town_stash::Opened>();
            world.init_resource::<Shown>();
            world.insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 0,
            )));
            world.init_resource::<Messages<sfx::Play>>();
            world.insert_resource(hero::Hero::new(
                String::new(),
                Default::default(),
                Vec3::ZERO,
            ));
            let heights = Heights::row(&[0x40; 8]);
            let hero_pos = crate::iso::ground(2.5, 0.5);
            let chest_pos = crate::iso::ground(1.5, 0.5);
            let layered = crate::buildings::Layered::of(&heights, None, 0);
            world.insert_resource(heights);
            let chest = world
                .spawn((
                    Object {
                        at: chest_pos,
                        level: None,
                    },
                    layered,
                    Container::new(kind, Handle::default(), (None, None), 0, false),
                ))
                .id();
            let hero = world
                .spawn((
                    Transform::from_translation(hero_pos),
                    Body::standing(),
                    Opens(chest, true, 0),
                ))
                .id();
            world.run_system_once(open).unwrap();
            assert!(world.get::<Container>(chest).unwrap().emptied);
            let expected = hero::facing((chest_pos - hero_pos).with_y(0.0));
            let actual = world.get::<Transform>(hero).unwrap().rotation;
            assert!(
                actual.angle_between(expected) < 1e-4,
                "kind {kind}: actual {actual:?} vs expected {expected:?}"
            );
        }
    }

    #[test]
    fn fill_reseeds_per_record_uses_chest_rolls_for_items_and_global_dice_for_throws() {
        // `0x4A0705`, `0x5D57C0`, `0x4A1439`, `0x5C9BA0` (#6787):
        // Two identical `FillChest` records re-seed fresh per record (so record 2 yields the same
        // `Dropped` item as record 1), item making uses chest-seeded rolls (so two runs with
        // different global `Dice` seeds yield identical `Dropped` items), while `0x5C9BA0` throw
        // landing targets (`aside`) vary with global `Dice`.
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::tables::Item;
        use opensacred_rules::fight::Base;

        let item_row = |slot, category: u8| Item {
            slot,
            kind: 0,
            class: 0,
            subclass: 0,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0; 10],
        };
        let record = || Record {
            kind: FILL_CHEST,
            body: RecordBody::Operands(vec![opensacred_data::netscript::Operand {
                tag: ITEM,
                value: Value::I32(2149),
            }]),
        };

        let run_fill = |global_seed: usize| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .insert_resource(
                    crate::drops::Tables::of_items(&[(2149, 5, 0)])
                        .with_catalogue(&[item_row(2149, 5)]),
                )
                .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                    11,
                    22,
                    global_seed,
                )))
                .insert_resource(Npcs::bare(&[]))
                .insert_resource(crate::fight::Experience(
                    opensacred_rules::fight::Experience::default(),
                ))
                .init_resource::<crate::pickup::Pack>()
                .init_resource::<crate::rewards::RunesGiven>()
                .insert_resource(Heights::row(&[0x40; 8]));

            let chest_pos = crate::iso::ground(2.5, 0.5);
            let hero_pos = crate::iso::ground(1.5, 0.5);
            let chest = app
                .world_mut()
                .spawn((
                    Object {
                        at: chest_pos,
                        level: None,
                    },
                    Container::new(5201, Handle::default(), (None, None), 7, false),
                ))
                .id();
            app.world_mut().spawn((
                Transform::from_translation(hero_pos),
                crate::fight::Base(Base::default()),
                Body::standing(),
            ));
            app.world_mut()
                .run_system_once_with(fill, (Some(chest), vec![record(), record()]))
                .unwrap();

            let mut q = app
                .world_mut()
                .query::<(&crate::drops::Lying, &crate::drops::Flying)>();
            let out: Vec<_> = q
                .iter(app.world())
                .map(|(lying, flying)| (lying.dropped.clone(), flying.arc_to().expect("arc")))
                .collect();
            out
        };

        let run_a = run_fill(1);
        let run_b = run_fill(999);
        assert_eq!(run_a.len(), 2);
        assert_eq!(run_b.len(), 2);
        // Record 1 and record 2 inside a run produce identical `Dropped` items (per-record re-seed).
        assert_eq!(run_a[0].0, run_a[1].0);
        // Changing global `Dice` keeps `Dropped` items identical while changing throw targets.
        assert_eq!(run_a[0].0, run_b[0].0);
        assert_eq!(run_a[1].0, run_b[1].0);
        assert_ne!((run_a[0].1, run_a[1].1), (run_b[0].1, run_b[1].1));
    }

    #[test]
    fn fill_increments_runes_given_for_thrown_runes_only_and_saturates() {
        // `0x5C9F2A`–`0x5C9F51`, `0x424690` (#6807): throwing a category-28 rune increments
        // `RunesGiven` once (non-runes do not), saturating at `65_534` (`0xFFFE`).
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::tables::Item;
        use opensacred_rules::fight::Base;

        let item_row = |slot, category: u8| Item {
            slot,
            kind: 0,
            class: 0,
            subclass: 0,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0; 10],
        };
        let record_of = |id: i32| Record {
            kind: FILL_CHEST,
            body: RecordBody::Operands(vec![opensacred_data::netscript::Operand {
                tag: ITEM,
                value: Value::I32(id),
            }]),
        };

        let run_with = |start_given: u32| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .insert_resource(
                    crate::drops::Tables::of_items(&[(5394, 28, 0), (2149, 5, 0)])
                        .with_catalogue(&[item_row(5394, 28), item_row(2149, 5)]),
                )
                .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                    1, 2, 3,
                )))
                .insert_resource(Npcs::bare(&[]))
                // Hero level 1 (<= 2) so `replaced_rune` never replaces rune 5394.
                .insert_resource(crate::fight::Experience(
                    opensacred_rules::fight::Experience::default(),
                ))
                .init_resource::<crate::pickup::Pack>()
                .insert_resource(crate::rewards::RunesGiven(start_given))
                .insert_resource(Heights::row(&[0x40; 8]));

            let chest_pos = crate::iso::ground(2.5, 0.5);
            let hero_pos = crate::iso::ground(1.5, 0.5);
            let chest = app
                .world_mut()
                .spawn((
                    Object {
                        at: chest_pos,
                        level: None,
                    },
                    Container::new(5201, Handle::default(), (None, None), 3, false),
                ))
                .id();
            app.world_mut().spawn((
                Transform::from_translation(hero_pos),
                crate::fight::Base(Base::default()),
                Body::standing(),
            ));
            app.world_mut()
                .run_system_once_with(fill, (Some(chest), vec![record_of(5394), record_of(2149)]))
                .unwrap();
            app.world().resource::<crate::rewards::RunesGiven>().0
        };

        assert_eq!(run_with(5), 6);
        assert_eq!(run_with(65_534), 65_534);
    }

    #[test]
    fn fill_resolves_0x01_named_container_and_handles_world_records_outside_take() {
        // `0x4A02A0`, `0x464BD0` (#6798) and `BalanceSpawnItem` (`0x475EBE`, #6797):
        // A `FillChest` naming container B via `0x01` throws from B's position (even while
        // container A opens, or when emitted into `WorldRecords` outside `Take:`), and respects
        // live `BalanceSpawnItem` weights from `scripts::ScriptState`.
        use opensacred_data::netscript::Operand;
        use opensacred_data::tables::Item;
        use opensacred_rules::fight::Base;

        let item_row = |slot, category: u8| Item {
            slot,
            kind: 0,
            class: 0,
            subclass: 0,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0; 10],
        };
        let make_app = |spawn_weights: Option<&str>| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .insert_resource(
                    crate::drops::Tables::of_items(&[(5132, 15, 0), (2149, 5, 0)])
                        .with_catalogue(&[item_row(5132, 15), item_row(2149, 5)]),
                )
                .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                    1, 2, 3,
                )))
                .insert_resource(Npcs::bare(&[]))
                .insert_resource(crate::fight::Experience(
                    opensacred_rules::fight::Experience::default(),
                ))
                .init_resource::<crate::pickup::Pack>()
                .init_resource::<crate::rewards::RunesGiven>()
                .insert_resource(Heights::row(&[0x40; 16]));
            if let Some(body) = spawn_weights {
                let (mut live, vm) = crate::scripts::scripts_of(&[(
                    "balance.luau",
                    &format!(
                        "local F = {{}}\nF[\"set\"] = function()\n{body}\nreturn true\nend\nreturn F"
                    ),
                )]);
                live.run_named(&vm, "set");
                app.insert_resource(live);
            }
            app
        };

        let pos_a = crate::iso::ground(1.5, 0.5);
        let pos_b = crate::iso::ground(10.5, 0.5);
        let hero_pos = crate::iso::ground(5.5, 0.5);

        // 1. Named `0x01` inside `Take:` of container A targets container B (throws from `pos_b`).
        let mut app = make_app(Some(
            "balance_spawn_item { _0B = { -1, 101, 20, 0, 0, 0, 0, 0 } }",
        ));
        let chest_a = app
            .world_mut()
            .spawn((
                Object {
                    at: pos_a,
                    level: None,
                },
                Container::new(5201, Handle::default(), (None, None), 1, false),
                crate::npcs::ObjectName("chest_a".to_owned()),
            ))
            .id();
        app.world_mut().spawn((
            Object {
                at: pos_b,
                level: None,
            },
            Container::new(5201, Handle::default(), (None, None), 2, false),
            crate::npcs::ObjectName("chest_b".to_owned()),
        ));
        app.world_mut().spawn((
            Transform::from_translation(hero_pos),
            crate::fight::Base(Base::default()),
            Body::standing(),
        ));
        let named_record = Record {
            kind: FILL_CHEST,
            body: RecordBody::Operands(vec![
                Operand {
                    tag: NAME,
                    value: Value::Str("Chest_B".to_owned()),
                },
                Operand {
                    tag: VALUE,
                    value: Value::I32(500),
                },
            ]),
        };
        let missing_record = Record {
            kind: FILL_CHEST,
            body: RecordBody::Operands(vec![
                Operand {
                    tag: NAME,
                    value: Value::Str("No_Such_Chest".to_owned()),
                },
                Operand {
                    tag: VALUE,
                    value: Value::I32(500),
                },
            ]),
        };
        run_fills(
            app.world_mut(),
            Some(chest_a),
            vec![named_record.clone(), missing_record],
        );
        let thrown: Vec<Vec3> = app
            .world_mut()
            .query_filtered::<&Transform, With<crate::drops::Flying>>()
            .iter(app.world())
            .map(|t| t.translation)
            .collect();
        assert_eq!(thrown.len(), 1);
        assert!((thrown[0].xz() - pos_b.xz()).length() < 1.0);

        // 2. Setting `B[0] = 100` via `BalanceSpawnItem` makes every value roll empty.
        let mut empty_app = make_app(Some(
            "balance_spawn_item { _0B = { 100, 101, 20, 0, 0, 0, 0, 0 } }",
        ));
        empty_app.world_mut().spawn((
            Object {
                at: pos_b,
                level: None,
            },
            Container::new(5201, Handle::default(), (None, None), 2, false),
            crate::npcs::ObjectName("chest_b".to_owned()),
        ));
        empty_app.world_mut().spawn((
            Transform::from_translation(hero_pos),
            crate::fight::Base(Base::default()),
            Body::standing(),
        ));
        run_fills(empty_app.world_mut(), None, vec![named_record.clone()]);
        let empty_thrown = empty_app
            .world_mut()
            .query_filtered::<Entity, With<crate::drops::Flying>>()
            .iter(empty_app.world())
            .count();
        assert_eq!(empty_thrown, 0);

        // 3. `FillChest` emitted into `WorldRecords` outside `Take:` is dispatched by
        // `npcs::script_records` and throws from container B without staying in `WorldRecords`.
        let mut world_app = make_app(Some(
            "balance_spawn_item { _0B = { -1, 101, 20, 0, 0, 0, 0, 0 } }",
        ));
        world_app
            .insert_resource(crate::sectors::Streamer::empty(std::sync::Arc::new(
                crate::sectors::Shared {
                    assets: std::path::PathBuf::new(),
                    world: opensacred_data::world::World {
                        sectors: Vec::new(),
                        sheets: Vec::new(),
                        atlases: Vec::new(),
                        assembled_from: Vec::new(),
                    },
                    sprites: opensacred_data::world::Sprites {
                        sprites: Vec::new(),
                    },
                    tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                    shadows: None,
                },
            )))
            .init_resource::<crate::npcs::AreaChanges>()
            .init_resource::<crate::npcs::Morphs>()
            .init_resource::<crate::npcs::ScriptAttacks>()
            .init_resource::<crate::creature_casts::PendingCasts>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(crate::scripts::WorldRecords(vec![named_record]))
            .add_message::<crate::scripts::ScriptLine>()
            .add_message::<crate::pickup::Taken>()
            .add_message::<sfx::Play>()
            .add_systems(Update, crate::npcs::script_records);
        world_app.world_mut().spawn((
            Object {
                at: pos_b,
                level: None,
            },
            Container::new(5201, Handle::default(), (None, None), 2, false),
            crate::npcs::ObjectName("chest_b".to_owned()),
        ));
        world_app.world_mut().spawn((
            Transform::from_translation(hero_pos),
            crate::fight::Base(Base::default()),
            Body::standing(),
        ));
        world_app.update();
        let outside_thrown: Vec<Vec3> = world_app
            .world_mut()
            .query_filtered::<&Transform, With<crate::drops::Flying>>()
            .iter(world_app.world())
            .map(|t| t.translation)
            .collect();
        assert_eq!(outside_thrown.len(), 1);
        assert!((outside_thrown[0].xz() - pos_b.xz()).length() < 1.0);
    }

    #[test]
    fn shared_chest_trigger_stays_closed_and_barred_closed_container_refuses_opening() {
        let mut app = App::new();
        let mut npcs = Npcs::bare(&[]);
        npcs.set_trigger_for_test("chesttrigger", vec![(6, 0, 0)], false, false);
        npcs.set_trigger_for_test("own_trigger", vec![(7, 0, 0)], false, false);
        npcs.set_trigger_for_test("barred_closed", vec![], false, true);
        npcs.set_trigger_for_test("barred_open", vec![], true, true);

        let mut heights = Heights::row(&[0x40; 8]);
        heights.occupy((6, 0), None);
        heights.occupy((7, 0), None);

        let (script_state, script_vm) = crate::scripts::scripts_of(&[(
            "containers.luau",
            "local F = {}\n\
             F[\"take_barred\"] = function()\n\
               set_var { _01 = \"barred_ran\", _0B = 1 }\n\
               return true\n\
             end\n\
             F[\"take_open\"] = function()\n\
               set_var { _01 = \"open_ran\", _0B = 1 }\n\
               return true\n\
             end\n\
             return F",
        )]);
        app.insert_resource(npcs)
            .insert_resource(heights)
            .insert_resource(hero::GameSpeed(1.0))
            .init_resource::<crate::town_stash::Opened>()
            .init_resource::<Shown>()
            .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 0,
            )))
            .init_resource::<crate::scripts::Infos>()
            .init_resource::<crate::scripts::Popups>()
            .init_resource::<crate::scripts::ObjStates>()
            .init_resource::<crate::scripts::BuildingStates>()
            .init_resource::<crate::scripts::Healths>()
            .init_resource::<crate::scripts::WorldRecords>()
            .add_message::<sfx::Play>()
            .insert_resource(script_state)
            .insert_non_send(script_vm)
            .add_systems(Update, open);

        let hero_pos = crate::iso::ground(1.5, 0.5);
        let chest_pos = crate::iso::ground(2.5, 0.5);
        let dwarf_1 = app
            .world_mut()
            .spawn((
                Object {
                    at: chest_pos,
                    level: None,
                },
                Container::new(
                    5195,
                    Handle::default(),
                    (None, Some("chesttrigger".to_owned())),
                    10,
                    false,
                ),
            ))
            .id();
        let dwarf_2 = app
            .world_mut()
            .spawn((
                Object {
                    at: chest_pos,
                    level: None,
                },
                Container::new(
                    5195,
                    Handle::default(),
                    (None, Some("chesttrigger".to_owned())),
                    11,
                    false,
                ),
            ))
            .id();
        let own = app
            .world_mut()
            .spawn((
                Object {
                    at: chest_pos,
                    level: None,
                },
                Container::new(
                    5201,
                    Handle::default(),
                    (None, Some("own_trigger".to_owned())),
                    12,
                    false,
                ),
            ))
            .id();
        let barred_closed = app
            .world_mut()
            .spawn((
                Object {
                    at: chest_pos,
                    level: None,
                },
                Container::new(
                    5201,
                    Handle::default(),
                    (
                        Some("take_barred".to_owned()),
                        Some("barred_closed".to_owned()),
                    ),
                    13,
                    false,
                ),
            ))
            .id();
        let barred_open = app
            .world_mut()
            .spawn((
                Object {
                    at: chest_pos,
                    level: None,
                },
                Container::new(
                    5201,
                    Handle::default(),
                    (Some("take_open".to_owned()), Some("barred_open".to_owned())),
                    14,
                    false,
                ),
            ))
            .id();
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(hero_pos), Body::standing()))
            .id();

        // 1. Two dwarves' chests sharing `chesttrigger` both empty cleanly without opening
        // `chesttrigger` or freeing its `TriggerPatch` barrel cell `(6, 0)`.
        app.world_mut()
            .entity_mut(hero)
            .insert(Opens(dwarf_1, true, 0));
        app.update();
        assert!(app.world().get::<Container>(dwarf_1).unwrap().emptied);
        assert!(
            !app.world()
                .resource::<Npcs>()
                .trigger_open_for_test("chesttrigger")
        );
        assert!(
            !app.world().resource::<Heights>().walkable_on((6, 0), None),
            "chesttrigger barrel cell must remain solid"
        );
        app.world_mut()
            .entity_mut(hero)
            .insert(Opens(dwarf_2, true, 0));
        app.update();
        assert!(app.world().get::<Container>(dwarf_2).unwrap().emptied);
        assert!(
            !app.world()
                .resource::<Npcs>()
                .trigger_open_for_test("chesttrigger")
        );

        // 2. A container with its own dedicated trigger opens it and frees its cell `(7, 0)`.
        app.world_mut().entity_mut(hero).insert(Opens(own, true, 0));
        app.update();
        assert!(app.world().get::<Container>(own).unwrap().emptied);
        assert!(
            app.world()
                .resource::<Npcs>()
                .trigger_open_for_test("own_trigger")
        );
        assert!(app.world().resource::<Heights>().walkable_on((7, 0), None));

        // 3. A barred closed (`0x8000`) container refuses opening: no sound, no `Take:`, not emptied.
        app.world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .clear();
        app.world_mut()
            .entity_mut(hero)
            .insert(Opens(barred_closed, true, 0));
        app.update();
        assert!(!app.world().get::<Container>(barred_closed).unwrap().emptied);
        assert!(!app.world().resource::<Npcs>().emptied.contains(&13));
        assert!(app.world().resource::<Messages<sfx::Play>>().is_empty());
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("barred_ran"),
            0
        );

        // 4. Once unbarred, the same container opens cleanly, plays sound, and runs `Take:` once.
        app.world_mut().resource_mut::<Npcs>().set_trigger_for_test(
            "barred_closed",
            vec![],
            false,
            false,
        );
        app.world_mut()
            .entity_mut(hero)
            .insert(Opens(barred_closed, true, 0));
        app.update();
        assert!(app.world().get::<Container>(barred_closed).unwrap().emptied);
        assert!(app.world().resource::<Npcs>().emptied.contains(&13));
        assert!(!app.world().resource::<Messages<sfx::Play>>().is_empty());
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("barred_ran"),
            1
        );

        // 5. A barred open (`0x8001`) container still opens, runs `Take:`, and empties once.
        app.world_mut()
            .entity_mut(hero)
            .insert(Opens(barred_open, true, 0));
        app.update();
        assert!(app.world().get::<Container>(barred_open).unwrap().emptied);
        assert!(app.world().resource::<Npcs>().emptied.contains(&14));
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("open_ran"),
            1
        );
    }
}
