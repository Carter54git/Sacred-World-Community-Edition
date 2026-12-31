//! The archers' arrows (#391; docs/re/fight.md, "The archers"): a shot's arrow, `ARROW_LONG.GRN`
//! (type 3070), leaves its shooter's left hand (`Bip01 L Hand`) toward its target's place at
//! its neck's height (`Bip01 Neck`, `0x44CBB0`; [`aim`]), flies straight at 600 a second of the effects' frame for 1.5 s
//! ([`iso::fx_frame`]), ends on a cell that may
//! not be walked on but the ground's nibble 2 or at the ground, and in each frame hits its target,
//! or the first creature, nearer its way than the sum of the two sizes, alive and hostile to the
//! shooter (`0x5BB010`): the hit is the fight's ([`fight::Hit`], at range), and the arrow sticks
//! in a creature of a size above 20 for 5 s, but not in the hero (`0x5BAB40`). An arrow casts its
//! shadow as a creature does (`shadows`), its draw (`cArrow3D`, `0x5BAF00`) flattening its model
//! onto the ground or floor plane under it above the detail 0 (`shadows::Plane`, `0x5BAF79`,
//! #2380; docs/re/drawing.md, "The models' shadows"). The rules are
//! `opensacred_rules::arrows`. A creature's arrow hits the hero when its shooter is hostile to
//! the hero, and a creature of a side or type hostile to its shooter's (`0x548F60`, #670): the
//! arrows of the archers that fight a creature, and those that a creature comes in the way of.
//! The hero's shot of a special arrow ([`Special`], the Wood Elf's 1004, 1006, 1007 and 1008)
//! looses the art's own arrows, whose hits are the art's strikes, the spider arrow leaving its
//! spiders with no strike and the blades homing on their foes for a time (docs/re/arts.md, "The
//! Wood Elf's", #756), the explosive arrow and the blades leaving their trails every 40 of their
//! way (`lay_trail`, #3131); its `Rundum`, `Hardhit` and `Attacke` with a bow loose theirs (#2238,
//! #2275), and a shooter with the multi-shot as many arrows as its value, fanned. A creature with
//! the effect of deflection, the hero or any other, may turn an arrow aside (`0x561090`), and the
//! plain arrow, the `Rundum`'s and the `Attacke`'s pass through a ghost (#2276). The explosive
//! arrow and the homing blades leave a trail of green glows, a piece every 40 of their way
//! (`0x5BB7FA`–`0x5BBA6B`, #3131).

use bevy::prelude::*;
use opensacred_rules::arrows::{self, Point};
pub use opensacred_rules::arrows::{ARROW, HARD_ARROW, MULTI_ARROW, ZEAL_ARROW, size};
use opensacred_rules::minds::{self, Spot};
use opensacred_rules::particles::{ARROW_TRAIL_EVERY, ARROW_TRAIL_HALF};

use crate::crowd::InTheWay;
use crate::fight::{self, Health};
use crate::frame::{Playing, Step};
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::{Dies, Npcs, Retexture};
use crate::terrain::{Heights, Level};
use crate::{ai, iso, models, paths};

/// The bones an arrow leaves from and flies toward: the shooter's left hand (`0x44CA30`) and
/// the target's bone of kind 3, its neck, else its root (the table of bones at `0x8E7200`).
const HAND: &str = "Bip01 L Hand";
const AIM: [&str; 2] = [crate::making::NECK, "__Root"];
/// How high over its feet an arrow leaves a shooter whose model has no left hand, in world
/// units (**hypothesis**: about a hand's height; docs/decisions/fight.md, "Archers' melee switch
/// and rearming").
const HAND_HEIGHT: f32 = 80.0;

/// A shot's arrow leaving its shooter's hand toward its target (`cEventArrow`, the event 9,
/// `0x4EB700`), which the shot's clip sends at the frame of its fraction, or of its repaired
/// release (`npcs::Strikes`, `attack::Striking`; docs/decisions/fight.md, "Arrows leave the bow
/// before it swings aside"), and the combat art it is a shot of, if any; or toward a point on the
/// ground, `at`, a shot whose target names no creature (a hero's after a Ctrl click on the
/// ground, docs/re/fight.md, "The shots' chain", #3577), its arrow flying level from the hand
/// along the line to the point, its `target` [`Entity::PLACEHOLDER`].
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub shooter: Entity,
    pub target: Entity,
    pub at: Option<Vec3>,
    pub special: Option<Special>,
}

/// The combat art that a shot is of (the shooter's `+0x18E`, the art less 1000): its id, its
/// level in play, which the arrow carries (`+0x249`), its factor at that level, which the arrow's
/// strike carries (the record's `+0x1C`, `0x5BB010`), for the blades 1008 how long they fly
/// (`0x5BD2D0`), and how many arrows it looses before the multi-shot (`+0x261`, 1 but for the
/// `Rundum` and the `Attacke` with a bow).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Special {
    pub art: u16,
    pub level: u32,
    pub factor: f32,
    pub seconds: Option<f32>,
    pub count: u32,
}

/// A homing blade's own (1008, `+0x1E4` bit `0x10`): how high over its target's feet it aims
/// (the target's neck where it left), and how long until it may strike again (`+0x240`).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Homing {
    aim: f32,
    wait: f32,
}

/// A creature's size for the arrows' hits (`items.pak +0x14`, [`arrows::SIZE`] for 0,
/// [`arrows::size`]); one without, as the hero, is of [`arrows::SIZE`], the heroes' own.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Size(pub f32);

/// An arrow in flight: its flight, its shooter, its target, the level it flies on, its size, the
/// share of its hit (the multi-shot's times its art's factor, 1 for a plain single arrow; an
/// arrowproof's value for one it sent back, `0x561090`'s `+0x230`), the combat art it was shot
/// by, a homing blade's own (`Homing`), and how long one that passes through what it hits waits
/// before it may hit again (`+0x240`).
#[derive(Component)]
pub(crate) struct Arrow {
    flight: arrows::Arrow,
    shooter: Entity,
    target: Entity,
    level: Level,
    size: f32,
    share: f32,
    special: Option<Special>,
    homing: Option<Homing>,
    wait: f32,
    /// The trail it leaves, the explosive arrow's and the homing blades' (#3131).
    trail: Option<Trail>,
    /// The weapon item type that fired this arrow (`+0x20C`, `0x5BD2D0`).
    weapon: Option<u32>,
}

/// An arrow's trail (`0x5BB7FA`–`0x5BBA6B`): the length of its way since its last piece
/// (`+0x24C`), and the explosive arrow's own point that each piece moves on (`+0x250`; at its
/// place as it is shot, **hypothesis**), none for a blade, whose pieces lie where it is.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Trail {
    way: f32,
    point: Option<Vec3>,
}

/// The trails' dice (`rand()`).
#[derive(Resource)]
struct TrailDice(opensacred_rules::spawning::Rng);

impl Default for TrailDice {
    fn default() -> Self {
        Self(crate::seed::dice(0x807))
    }
}

/// The dice of the arrows' deflection (`0x561090`'s `rand`).
#[derive(Resource)]
struct Dice(opensacred_rules::spawning::Rng);

/// An arrow stuck in a creature: how long it stays there, in seconds, and its place and its
/// flight's direction in the frame of the creature's neck, else its root (`+0x264`, `+0x270`,
/// `0x5BAB40`; [`hold`], #3978).
#[derive(Component)]
pub(crate) struct Stuck {
    left: f32,
    point: Vec3,
    direction: Vec3,
}

#[cfg(test)]
impl Stuck {
    /// A dummy [`Stuck`] arrow marker for unit tests.
    pub(crate) fn for_test() -> Self {
        Self {
            left: 5.0,
            point: Vec3::ZERO,
            direction: Vec3::X,
        }
    }
}

/// A stopped arrow to stick into the creature `holder` at its turn ([`stick`]), flying along
/// `direction` as it hit.
#[derive(Component)]
struct Sticks {
    holder: Entity,
    direction: Vec3,
}

/// The creature's bone whose frame a stuck arrow keeps its place in, else its root (`0x44CB80`).
const STUCK_AT: [&str; 1] = [crate::making::NECK];

/// The kind of an arrow's projectile (`opensacred_rules::arrows::projectile`), by which its model
/// and texture are found (`npcs::Npcs::arrow`), flying or stuck.
#[derive(Component, Clone, Copy, Debug)]
struct Projectile(u32);

/// An arrow in flight as a save keeps it (#3760; the original's `cArrow3D` keeps its fields and
/// its load sets its stamp of the game's clock to its own, docs/re/saves.md, "What a load gives
/// back of the doings"): its flight, its shooter and its target by their names, where it is and
/// how it points, and what it is.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedArrow {
    flight: arrows::Arrow,
    #[serde(with = "crate::names::required")]
    shooter: Entity,
    #[serde(with = "crate::names::required")]
    target: Entity,
    level: Level,
    size: f32,
    share: f32,
    special: Option<Special>,
    homing: Option<Homing>,
    wait: f32,
    trail: Option<Trail>,
    #[serde(default)]
    weapon: Option<u32>,
    kind: u32,
    element: Option<crate::arrow_elements::Elemental>,
    at: Vec3,
    pointing: Quat,
}

impl bevy::ecs::entity::MapEntities for SavedArrow {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.shooter = mapper.get_mapped(self.shooter);
        self.target = mapper.get_mapped(self.target);
    }
}

/// An arrow stuck in a creature as a save keeps it (#3760): the creature by its name, the arrow's
/// place on it, its kind and how long it stays.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedStuck {
    #[serde(with = "crate::names::required")]
    holder: Entity,
    at: Vec3,
    pointing: Quat,
    scale: Vec3,
    kind: u32,
    left: f32,
    point: Vec3,
    direction: Vec3,
}

impl bevy::ecs::entity::MapEntities for SavedStuck {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.holder = mapper.get_mapped(self.holder);
    }
}

/// The arrows in flight and stuck, as a save keeps them.
pub fn saved(world: &mut World) -> (Vec<SavedArrow>, Vec<SavedStuck>) {
    let mut flying = world.query::<(
        &Arrow,
        &Transform,
        &Projectile,
        Option<&crate::arrow_elements::Elemental>,
    )>();
    let arrows = flying
        .iter(world)
        .map(|(arrow, at, kind, element)| SavedArrow {
            flight: arrow.flight,
            shooter: arrow.shooter,
            target: arrow.target,
            level: arrow.level,
            size: arrow.size,
            share: arrow.share,
            special: arrow.special,
            homing: arrow.homing,
            wait: arrow.wait,
            trail: arrow.trail,
            weapon: arrow.weapon,
            kind: kind.0,
            element: element.copied(),
            at: at.translation,
            pointing: at.rotation,
        })
        .collect();
    let mut stuck = world.query::<(&Stuck, &Transform, &Projectile, &ChildOf)>();
    let stuck = stuck
        .iter(world)
        .map(|(stuck, at, kind, holder)| SavedStuck {
            holder: holder.parent(),
            at: at.translation,
            pointing: at.rotation,
            scale: at.scale,
            kind: kind.0,
            left: stuck.left,
            point: stuck.point,
            direction: stuck.direction,
        })
        .collect();
    (arrows, stuck)
}

/// Makes a loaded save's arrows again, their references mapped to the loaded world's entities
/// already: each in flight where it was, flying on, one whose shooter or target is not back
/// flying on at none; each stuck in its creature where it was, but in one that is not back.
pub fn again(world: &mut World, (arrows, stuck): (Vec<SavedArrow>, Vec<SavedStuck>)) {
    let (Some(assets), Some(npcs)) = (
        world.get_resource::<AssetServer>().cloned(),
        world.get_resource::<Npcs>(),
    ) else {
        return;
    };
    let looks = |kind: u32| {
        npcs.arrow(kind)
            .map(|(model, texture, _)| (model.to_owned(), texture.map(str::to_owned)))
    };
    let arrows: Vec<_> = arrows
        .into_iter()
        .filter_map(|saved| Some((looks(saved.kind)?, saved)))
        .collect();
    let stuck: Vec<_> = stuck
        .into_iter()
        .filter(|saved| saved.holder != Entity::PLACEHOLDER)
        .filter_map(|saved| Some((looks(saved.kind)?, saved)))
        .collect();
    let count = (arrows.len(), stuck.len());
    for ((model, texture), saved) in arrows {
        let ground = world
            .get_resource::<Heights>()
            .and_then(|heights| heights.standing(saved.at.x, saved.at.z, saved.level))
            .unwrap_or(saved.at.y);
        let mut arrow = world.spawn((
            models::scene(&assets, &model),
            Transform::from_translation(saved.at)
                .with_rotation(saved.pointing)
                .with_scale(Vec3::splat(iso::MODEL_SCALE)),
            models::Ordered::default(),
            crate::shadows::Casts,
            crate::shadows::Plane(ground),
            Arrow {
                flight: saved.flight,
                shooter: saved.shooter,
                target: saved.target,
                level: saved.level,
                size: saved.size,
                share: saved.share,
                special: saved.special,
                homing: saved.homing,
                wait: saved.wait,
                trail: saved.trail,
                weapon: saved.weapon,
            },
            Projectile(saved.kind),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            arrow.insert(Retexture::load(&assets, &texture));
        }
        if let Some(element) = saved.element {
            arrow.insert(element);
        }
    }
    for ((model, texture), saved) in stuck {
        let holder_ground = world.get_entity(saved.holder).ok().map(|holder| {
            let at = holder
                .get::<GlobalTransform>()
                .map(GlobalTransform::translation)
                .or_else(|| holder.get::<Transform>().map(|t| t.translation))
                .unwrap_or(saved.at);
            let level = holder
                .get::<InTheWay>()
                .map(|way| way.level)
                .or_else(|| holder.get::<crate::npcs::Corpse>().map(|c| c.level))
                .or_else(|| holder.get::<crate::npcs::Stashed>().map(|s| s.way.level))
                .or_else(|| holder.get::<Body>().map(Body::level))
                .flatten();
            let holder_plane = holder.get::<crate::shadows::Plane>().map(|p| p.0);
            world
                .get_resource::<Heights>()
                .and_then(|heights| heights.standing(at.x, at.z, level))
                .or(holder_plane)
                .unwrap_or(at.y)
        });
        let ground = holder_ground.unwrap_or(saved.at.y);
        let mut arrow = world.spawn((
            models::scene(&assets, &model),
            Transform::from_translation(saved.at)
                .with_rotation(saved.pointing)
                .with_scale(saved.scale),
            models::Ordered::default(),
            crate::shadows::Casts,
            crate::shadows::Plane(ground),
            Stuck {
                left: saved.left,
                point: saved.point,
                direction: saved.direction,
            },
            Projectile(saved.kind),
            ChildOf(saved.holder),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            arrow.insert(Retexture::load(&assets, &texture));
        }
    }
    debug!(
        "arrows: a load's {} arrows in flight and {} stuck again",
        count.0, count.1
    );
}

/// The spider arrow's `HELF_SPINNENPFEIL` at the creature it hits, at a rate factor of 0.5
/// (`0x5BBF1A`, docs/re/sound.md).
const SPIDER_ARROW_SOUND: u32 = 2070;
const SPIDER_ARROW_RATE: f32 = 0.5;
/// The explosive arrow and the club arrow, whose hits show their sights (#3129).
const EXPLOSIVE: u16 = 1004;
const CLUB: u16 = 1007;
/// The homing blades, whose arrows leave a trail as the explosive arrow's do (#3131).
const BLADES: u16 = 1008;

/// Lays an arrow's trail along its step from `before` to `after` (`0x5BB7FA`–`0x5BBA6B`): its way
/// takes the step's length, and where it passes [`ARROW_TRAIL_EVERY`] it takes that off and lays a
/// piece (`opensacred_rules::particles::arrow_trail`, 807 by the event `0x26`) along the arrow's
/// direction, spanning [`ARROW_TRAIL_HALF`] to either side: the explosive arrow's at its own point,
/// moved on that far each time, as many as its way passed, an even line; a blade's where it is,
/// one a frame at most. Each piece lies on the arrow's `level`, as the original makes it at the
/// arrow's place (docs/re/effects.md, "Where in the frame").
fn lay_trail(
    commands: &mut Commands,
    trail: &mut Trail,
    (before, after, level): (Vec3, Vec3, Level),
    dice: &mut opensacred_rules::spawning::Rng,
) {
    let step = after - before;
    let direction = step.normalize_or_zero();
    trail.way += step.length();
    let span = crate::bolt_looks::models(direction * ARROW_TRAIL_HALF);
    let ends = (span.map(|v| -v), span);
    let mut lay = |at: Vec3| {
        crate::puffs::spawn(
            commands,
            opensacred_rules::particles::arrow_trail(ends, dice),
            at,
            crate::puffs::On::Level(level),
        );
    };
    match trail.point.as_mut() {
        Some(point) => {
            while trail.way > ARROW_TRAIL_EVERY {
                trail.way -= ARROW_TRAIL_EVERY;
                *point += direction * ARROW_TRAIL_EVERY;
                lay(*point);
            }
        }
        None => {
            if trail.way > ARROW_TRAIL_EVERY {
                trail.way -= ARROW_TRAIL_EVERY;
                lay(after);
            }
        }
    }
}

/// The arrow's `flight` in a frame of `dt` seconds from the level `level` over `heights`
/// ([`arrows::Arrow::fly`]): its way, none once it ends, and the level it took at the cell it
/// reached (the objects' move `0x5FCCB0` at `0x5BB76E`, [`Heights::flown_level`]), on which it
/// strikes. Each point it flies to is tested on the level it would take there.
fn flies(
    flight: &mut arrows::Arrow,
    level: Level,
    dt: f32,
    heights: &Heights,
) -> Option<((Spot, Spot), Level)> {
    let open = |p: Point| {
        let at = iso::from_point(p);
        let cell = paths::cell_of(at.x, at.z);
        let level = heights.flown_level(cell, level);
        arrows::open(
            heights.walkable_on(cell, level),
            heights.flown_over(cell, level),
            p.height,
            heights.standing(at.x, at.z, level),
        )
    };
    let way = flight.fly(dt, open)?;
    let at = iso::from_point(flight.at());
    Some((way, heights.flown_level(paths::cell_of(at.x, at.z), level)))
}

/// The turn of the arrow's model, which points along its +Z, toward the velocity `velocity`.
fn pointing(velocity: Point) -> Quat {
    facing(iso::from_point(velocity))
}

/// The turn of the arrow's model, which points along its +Z, toward the world's `direction`.
fn facing(direction: Vec3) -> Quat {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_arc(Vec3::Z, direction)
    }
}

/// What an arrow's way finds in a frame, the one it deals with (`0x5BBC96`–`0x5BBCC3`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    /// A creature, the hero included, which it hits or passes.
    Creature(Entity),
    /// A bubble ([`crate::bolts::Bubble`], the effect 847), which it bursts and ends at
    /// (`0x5BD149`–`0x5BD180`, #4433).
    Bubble(Entity),
}

/// What an arrow of size `size` finds on its frame's `way` ([`arrows::picks`]): its `target`
/// among the creatures `near`, each with its point and size, else the first of them, else the
/// first of the `bubbles` at their points; a bubble on its way is passed by where its target is
/// met (docs/re/fight.md, "The archers"; docs/decisions/fight.md, "An arrow's way finds
/// creatures, the hero first").
fn finds(
    way: (Spot, Spot),
    size: f32,
    near: impl IntoIterator<Item = (Entity, Spot, f32)>,
    bubbles: impl IntoIterator<Item = (Entity, Spot)>,
    target: Entity,
) -> Option<Found> {
    let reach = opensacred_rules::spells::BUBBLE_COURSE.2;
    let near = near
        .into_iter()
        .map(|(creature, at, its)| (Found::Creature(creature), at, its));
    let bubbles = bubbles
        .into_iter()
        .map(|(bubble, at)| (Found::Bubble(bubble), at, reach));
    arrows::picks(way, size, near.chain(bubbles), Found::Creature(target))
}

/// Whether an arrow of `shooter` hits what it comes on: the hero, alive when `hero` holds
/// `Some(true)`, when the shooter is hostile to it; a creature, alive when `other` holds its mind,
/// when the shooter is hostile to its side or type (`0x548F60`) and it is no follower of the hero
/// (`follows_hero`; `+0x251` 1 to 16, a player's follower, docs/re/fight.md, "The archers").
fn lands(
    shooter: &minds::Mind,
    hero: Option<bool>,
    other: Option<&minds::Mind>,
    follows_hero: bool,
) -> bool {
    match hero {
        Some(alive) => alive && shooter.hostile(),
        None => !follows_hero && other.is_some_and(|other| shooter.hostile_to(other)),
    }
}

/// Makes the arrow of each shot that leaves (`0x4EB700`): from the shooter's left hand, or its
/// place at a hand's height, toward its target's place at its neck's height ([`aim`]), on the
/// shooter's level.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn loose(
    mut commands: Commands,
    mut shots: MessageReader<Loose>,
    npcs: Option<Res<Npcs>>,
    effects: Query<&crate::effects::Effects>,
    assets: Res<AssetServer>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    places: Query<&GlobalTransform>,
    ways: Query<&InTheWay>,
    (holdings, arms, nearest, heights): (
        Query<&fight::Holding>,
        Query<&crate::npcs::Arms>,
        Res<crate::crowd::Nearest>,
        Res<Heights>,
    ),
    mut hero_arts: Option<ResMut<crate::arts::HeroArts>>,
    heroes: Query<(), With<crate::hero::Body>>,
    hero: Option<Res<crate::hero::Hero>>,
) {
    let Some(npcs) = npcs else {
        shots.clear();
        return;
    };
    for shot in shots.read() {
        let Ok(shooter) = places.get(shot.shooter) else {
            continue;
        };
        let bone = |root: Entity, name: &str| {
            crate::making::bone(root, &[name], &children, (&bones, &worn))
        };
        let from =
            bone(shot.shooter, HAND).unwrap_or(shooter.translation() + Vec3::Y * HAND_HEIGHT);
        // Its target's place at its neck's height; or a point's, level with the hand.
        let target = match shot.at {
            Some(at) => at.with_y(from.y),
            None => match places.get(shot.target) {
                Ok(target) => target.translation(),
                Err(_) => continue,
            },
        };
        let toward = match shot.at {
            Some(_) => target,
            None => aim(
                target,
                crate::making::bone(shot.target, &AIM, &children, (&bones, &worn)),
            ),
        };
        let first = arrows::Arrow::new(iso::point(from), iso::point(toward), iso::fx_frame());
        let level = ways.get(shot.shooter).ok().and_then(|way| way.level);
        let art = shot.special.map(|special| special.art);
        let kind = arrows::projectile(art);
        let Some((model, texture, size)) = npcs.arrow(kind) else {
            continue;
        };
        // The element of the item that shoots it, its own record's (`arrows::shot_element`).
        let hands = holdings
            .get(shot.shooter)
            .map(|holding| holding.hands)
            .or_else(|_| arms.get(shot.shooter).map(crate::npcs::Arms::hands))
            .unwrap_or_default();
        let bfg = effects
            .get(shot.shooter)
            .is_ok_and(|effects| effects.holds(opensacred_rules::arts::BFG));
        let element = arrows::shot_element(
            hands.map(|values| values.map(|values| values.damage.map(|[_, most]| most))),
            bfg,
        );
        // A shooter with the multi-shot looses as many arrows as its whole value, fanned
        // (`0x4DD90E`), each lowered at its hit as any strike of its (`fight::resolve`).
        let whole = effects.get(shot.shooter).ok().and_then(|effects| {
            effects
                .list()
                .into_iter()
                .find(|effect| effect.id == arrows::MULTI_SHOT)
                .map(|effect| effect.whole)
        });
        let volley = arrows::volley(whole);
        // A shot of an art looses its own count times the multi-shot's: the `Rundum`'s and the
        // `Attacke`'s with a bow theirs (`0x4DEAA3`, #2238, #2275).
        let rundum = shot
            .special
            .filter(|special| special.art == opensacred_rules::arts::BOW_RUNDUM);
        let count = shot
            .special
            .map_or(volley, |special| arrows::volley_of(special.count, whole));
        // The `Hardhit`'s ray with a bow: its steps along the ground from the hand toward the
        // target while their cells may be walked or flown over (`0x4DCB80` at its case `0x3E`,
        // `0x636A60`, #2275).
        let ray = shot
            .special
            .filter(|special| special.art == opensacred_rules::arts::BOW_HARDHIT)
            .map(|_| {
                let walkable = |at: Spot| {
                    let cell = paths::cell_of(at.x, at.y);
                    heights.walkable_on(cell, level) || heights.flown_over(cell, level)
                };
                arrows::ray(
                    Spot::new(from.x, from.z),
                    Spot::new(toward.x, toward.z),
                    walkable,
                    iso::fx_frame(),
                )
            })
            .map(|(steps, length)| {
                // An object 887 at each step, at the hand's height (the FX event `0x68`, #2279).
                let along = (toward - from).with_y(0.0);
                for step in &steps {
                    crate::hard_rays::lay(&mut commands, Vec3::new(step.x, from.y, step.y), along);
                }
                debug!("arrows: the ray of {} reaches {length:.0}", shot.shooter);
                length
            });
        // A special arrow's strike carries its art's factor, which a factor of 0 leaves out.
        let share = shot.special.map_or(1.0, |special| {
            opensacred_rules::fight::scaled(1.0, special.factor)
        });
        // The blades home on their target for their time (`0x5BD2D0`).
        let (first, homing) = match (shot.special.and_then(|special| special.seconds), ray) {
            (Some(seconds), _) => (
                arrows::Arrow::homing(
                    iso::point(from),
                    iso::point(toward),
                    seconds,
                    iso::fx_frame(),
                ),
                Some(Homing {
                    aim: toward.y - target.y,
                    wait: 0.0,
                }),
            ),
            (None, Some(length)) => (
                arrows::Arrow::ray(iso::point(from), iso::point(toward), length),
                None,
            ),
            (None, None) => (first, None),
        };
        // The `Rundum`'s ring at its shooter as its arrows leave (`0x4DEB2A`, #2240), and the
        // start of a hero's regeneration: 1061's time, its entry's else its record's at the level
        // 0, added to every weapon art's, the group 0, whatever the class's own `Rundum`
        // (`0x4DEB8C`, `0x562470(0x582850(1061), 2, 0)`; #3297).
        if rundum.is_some() {
            crate::elf_sights::bow_rundum(&mut commands, shot.shooter);
            if heroes.contains(shot.shooter)
                && let Some(arts) = hero_arts.as_deref_mut()
            {
                arts.start_with(opensacred_rules::arts::BOW_RUNDUM, 1.0, None);
            }
        }
        // The weapon item type that fired this arrow (`+0x20C`, `0x5BD2D0`), kept across weapon
        // swaps while the arrow is in flight.
        let weapon =
            crate::sfx::armed_of(shot.shooter, hero.as_deref(), &heroes, &arms, Some(&*npcs)).kind;
        for i in 0..count {
            // The `Rundum`'s arrow `i` after the first flies at the hero's `i`-th hostile, nearest
            // first, at its neck, while the list holds one (`0x4DEAA3`); else fanned.
            let aimed = rundum
                .filter(|_| i > 0)
                .and_then(|_| nearest.hostiles.get(usize::try_from(i).ok()?))
                .and_then(|&foe| {
                    let place = places.get(foe).ok()?.translation();
                    Some(bone(foe, crate::making::NECK).unwrap_or(place))
                });
            let flight = match aimed {
                Some(at) => arrows::Arrow::new(iso::point(from), iso::point(at), iso::fx_frame()),
                None => first.turned_by(arrows::fanned_for(i, count, art), iso::fx_frame()),
            };
            debug!(
                "arrows: {} looses an arrow at {} from {:.0},{:.0},{:.0} toward {:.0},{:.0},{:.0}",
                shot.shooter, shot.target, from.x, from.y, from.z, toward.x, toward.y, toward.z
            );
            let ground = heights.standing(from.x, from.z, level).unwrap_or(from.y);
            let mut arrow = commands.spawn((
                models::scene(&assets, model),
                Transform::from_translation(from)
                    .with_rotation(pointing(flight.velocity()))
                    .with_scale(Vec3::splat(iso::MODEL_SCALE)),
                models::Ordered::default(),
                crate::shadows::Casts,
                crate::shadows::Plane(ground),
                Arrow {
                    flight,
                    shooter: shot.shooter,
                    target: shot.target,
                    level,
                    size,
                    share,
                    special: shot.special,
                    homing,
                    wait: 0.0,
                    trail: match shot.special.map(|special| special.art) {
                        Some(EXPLOSIVE) => Some(Trail {
                            way: 0.0,
                            point: Some(from),
                        }),
                        Some(BLADES) => Some(Trail {
                            way: 0.0,
                            point: None,
                        }),
                        _ => None,
                    },
                    weapon,
                },
                Projectile(kind),
                DespawnOnExit(AppState::InGame),
            ));
            if let Some(texture) = texture {
                arrow.insert(Retexture::load(&assets, texture));
            }
            if let Some((element, share)) = element {
                arrow.insert(crate::arrow_elements::Elemental { element, share });
            }
        }
    }
}

/// Flies each arrow a frame on (`0x5BB010`): it ends where it may not fly on and is gone when its
/// time is out; it comes on the hero, its target or the first creature near the part of its way it
/// flew, and hits it when it is alive and hostile to the shooter, alive too (the hero to a shooter
/// hostile to it, a creature to one of a hostile side or type), is no follower of the hero and
/// does not turn it aside by its effect of deflection (`0x561090`), sending the fight's hit at
/// range with the shooter's values (`fight::Hit`, the event 5 with the bow), and is gone, or, of
/// a type that sticks (`arrows::stuck`), sticks in a creature of a size above 20; else it flies
/// on. A special arrow's hit is of its art
/// at its level, and the club arrow's may first knock its creature back (the event 3). A homing
/// blade turns toward its target first, a creature or the hero, and ends when the target is gone
/// or dead; it passes through what it hits, striking at most every 0.5 s, and after each strike
/// takes the nearest other foe of its shooter within 316 of the one it struck, else keeps its
/// target. It flies on outside the 3 × 3 about the hero too (docs/decisions/spawning.md, "Arrows
/// fly on outside the 3 × 3").
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut hits: MessageWriter<fight::Hit>,
    mut dice: ResMut<Dice>,
    mut flying: Query<(
        Entity,
        &mut Arrow,
        &mut Transform,
        Option<&crate::arrow_elements::Elemental>,
        Option<&mut crate::shadows::Plane>,
    )>,
    shooters: Query<(&ai::Mind, &Health), Without<Dies>>,
    hero: Query<(Entity, &Transform, &Body, &Health), (Without<Arrow>, Without<Dies>)>,
    creatures: Query<
        (Entity, &Transform, &InTheWay, Option<&Size>),
        (Without<Body>, Without<Arrow>),
    >,
    places: Query<&GlobalTransform>,
    (experience, tables, mut sounds, holdings): (
        Res<fight::Experience>,
        Option<Res<crate::arts::HeroArts>>,
        MessageWriter<crate::sfx::Play>,
        Query<&fight::Holding>,
    ),
    (bubbles, mut pops, mut flashes, mut thrown): (
        Query<(Entity, &Transform), (With<crate::bolts::Bubble>, Without<Arrow>)>,
        MessageWriter<crate::bolts::Pops>,
        MessageWriter<crate::shields::Flash>,
        MessageWriter<crate::lava_bursts::Thrown>,
    ),
    (mut sparks, mut sights, mut trail_dice): (
        MessageWriter<crate::hit_sparks::Spark>,
        MessageWriter<crate::arrow_sights::Sight>,
        ResMut<TrailDice>,
    ),
    (followers, masters, ranks, wards): (
        Query<&crate::followers::Follower>,
        Query<(), With<Body>>,
        Query<&fight::Ranked>,
        Query<&crate::effects::Effects>,
    ),
) {
    // The effects' objects 776 and 778 that stop the arrows 3069 to 3071 where they follow no
    // object (`+0x68` 0) always follow one in a game of one player, so none stops an arrow here
    // (`0x5BD182`; docs/re/fight.md, "The archers").
    let dt = time.delta_secs();
    let hero = hero.iter().next();
    for (entity, mut arrow, mut transform, elemental, plane) in &mut flying {
        let level = arrow.level;
        arrow.wait = (arrow.wait - dt).max(0.0);
        if let Some(homing) = arrow.homing.as_mut() {
            homing.wait = (homing.wait - dt).max(0.0);
        }
        // A blade turns toward its target alive, a creature or the hero, and ends without one
        // (`0x5BB010`).
        if let Some(homing) = arrow.homing {
            let alive = shooters
                .get(arrow.target)
                .map(|(_, health)| health.current > 0)
                .ok()
                .or_else(|| {
                    hero.filter(|&(e, ..)| e == arrow.target)
                        .map(|(.., health)| health.current > 0)
                });
            let target = alive
                .filter(|&alive| alive)
                .and_then(|_| places.get(arrow.target).ok());
            let Some(target) = target else {
                debug!("arrows: {entity} of {} has no target", arrow.shooter);
                commands.entity(entity).despawn();
                continue;
            };
            let toward = iso::point(target.translation() + Vec3::Y * homing.aim);
            let walkable = |p: Point| {
                let at = iso::from_point(p);
                let cell = paths::cell_of(at.x, at.z);
                let level = heights.flown_level(cell, level);
                heights.walkable_on(cell, level) || heights.flown_over(cell, level)
            };
            let ground = |p: Point| {
                let at = iso::from_point(p);
                let level = heights.flown_level(paths::cell_of(at.x, at.z), level);
                heights.standing(at.x, at.z, level)
            };
            arrow
                .flight
                .home(dt, toward, walkable, ground, iso::fx_frame());
            transform.rotation = pointing(arrow.flight.velocity());
        }
        let Some((way, level)) = flies(&mut arrow.flight, level, dt, &heights) else {
            let at = transform.translation;
            debug!(
                "arrows: {entity} of {} ends at {:.0},{:.0},{:.0}",
                arrow.shooter, at.x, at.y, at.z
            );
            commands.entity(entity).despawn();
            continue;
        };
        arrow.level = level;
        let before = transform.translation;
        let at = iso::from_point(arrow.flight.at());
        transform.translation = at;
        let ground = heights.standing(at.x, at.z, level).unwrap_or(at.y);
        if let Some(mut plane) = plane {
            plane.0 = ground;
        } else {
            commands
                .entity(entity)
                .insert(crate::shadows::Plane(ground));
        }
        if let Some(trail) = arrow.trail.as_mut() {
            lay_trail(
                &mut commands,
                trail,
                (before, transform.translation, level),
                &mut trail_dice.0,
            );
        }
        // The creatures on its level, and the hero first, but its shooter where that is not its
        // target (`arrows::meets`; docs/decisions/fight.md, "An arrow's way finds creatures, the
        // hero first"); then the bubbles.
        let near = hero
            .iter()
            .filter(|&&(e, _, body, ..)| {
                body.level() == level && arrows::meets(e, arrow.shooter, arrow.target)
            })
            .map(|&(e, at, ..)| {
                (
                    e,
                    Spot::new(at.translation.x, at.translation.z),
                    arrows::SIZE,
                )
            })
            .chain(
                creatures
                    .iter()
                    .filter(|&(e, _, way, _)| {
                        arrows::meets(e, arrow.shooter, arrow.target)
                            && way.creature
                            && way.level == level
                    })
                    .map(|(e, at, _, size)| {
                        let size = size.map_or(arrows::size(0), |size| size.0);
                        (e, Spot::new(at.translation.x, at.translation.z), size)
                    }),
            );
        let on_way = bubbles
            .iter()
            .map(|(bubble, at)| (bubble, Spot::new(at.translation.x, at.translation.z)));
        let on = match finds(way, arrow.size, near, on_way, arrow.target) {
            None => continue,
            Some(Found::Creature(on)) => on,
            // A bubble bursts, and the arrow ends there, striking nothing more.
            Some(Found::Bubble(bubble)) => {
                debug!(
                    "arrows: {entity} of {} bursts the bubble {bubble} and ends",
                    arrow.shooter
                );
                pops.write(crate::bolts::Pops(bubble));
                commands.entity(entity).despawn();
                continue;
            }
        };
        // The hero, alive, to a shooter hostile to it; a creature, alive, to one of a hostile side
        // or type; the shooter alive. One the hero sent back hits a creature hostile to the hero.
        // A follower of the hero is never hit.
        let hero_shot = hero.is_some_and(|(e, ..)| e == arrow.shooter);
        let follows_hero = followers
            .get(on)
            .is_ok_and(|follower| masters.contains(follower.master));
        let hero_hit = hero.is_some_and(|(e, ..)| e == on);
        let other = shooters.get(on).ok().map(|(other, _)| &other.thinks);
        let shooter = shooters.get(arrow.shooter).ok().map(|(mind, _)| mind);
        let hits_it = match (hero_shot, shooter) {
            (true, _) => other.is_some_and(minds::Mind::hostile),
            (false, Some(shooter)) => {
                let the_hero = hero
                    .filter(|_| hero_hit)
                    .map(|(_, _, _, health)| health.current > 0);
                lands(&shooter.thinks, the_hero, other, follows_hero)
            }
            (false, None) => false,
        };
        if !hits_it {
            continue;
        }
        // A blade strikes at most every half second, passing through.
        if arrow.homing.is_some_and(|homing| homing.wait > 0.0) {
            continue;
        }
        // A creature with the effect of deflection, the hero or any other, may turn it aside by its
        // chance, the shooter's level against it (`0x561090` at `0x5BBD63`), by the first effect
        // of its list whatever another's end (docs/decisions/arts.md, "A second 26 turns spells
        // aside").
        if let Ok(held) = wards.get(on)
            && let Some(ward) = held.list().into_iter().find(|e| e.id == arrows::DEFLECTION)
            && let Ok(bearer) = places.get(on)
        {
            let bearer = bearer.translation();
            let shooter_level = if hero_shot {
                experience.level
            } else {
                shooter.map_or(0, |shooter| shooter.thinks.level)
            };
            let chance = arrows::deflection_chance(ward.level, ward.art, shooter_level);
            let roll = dice.0.unit();
            if roll <= chance {
                let random = |dice: &mut Dice| {
                    let mut unit = || dice.0.unit() * 2.0 - 1.0;
                    Point::new(Spot::new(unit(), unit()), 0.0)
                };
                let deflected = arrows::deflected(ward.art);
                debug!(
                    "arrows: {entity} of {} turned aside by {on} ({deflected:?}, {:.0} %)",
                    arrow.shooter,
                    chance * 100.0
                );
                match deflected {
                    // Sent back, and the ward of its effect's spell lit (`0x5614E1`).
                    arrows::Deflected::Back => {
                        flashes.write(crate::shields::Flash(on, ward.art));
                        let old = arrow.shooter;
                        let direction = match places.get(old) {
                            Ok(to) => {
                                let d = to.translation() - bearer;
                                Point::new(Spot::new(d.x, d.z), d.y)
                            }
                            Err(_) => random(&mut dice),
                        };
                        arrow.flight.turn(direction, iso::fx_frame());
                        arrow.shooter = on;
                        // Its target the creature that sent it back (`+0x204`): it strikes nothing
                        // while it meets that one, and then the first creature hostile to it on
                        // its way, its old shooter of no preference (#3397, #4382).
                        arrow.target = on;
                        arrow.share = ward.value;
                        transform.rotation = pointing(arrow.flight.velocity());
                    }
                    arrows::Deflected::Away => {
                        let direction = random(&mut dice);
                        arrow.flight.turn(direction, iso::fx_frame());
                        arrow.shooter = on;
                        transform.rotation = pointing(arrow.flight.velocity());
                    }
                    // Ended, and the shield of its effect's spell lit (`0x5B6620(8)`); a fire
                    // skin throws one in five off toward its shooter (`0x561751`).
                    arrows::Deflected::Gone => {
                        commands.entity(entity).despawn();
                        flashes.write(crate::shields::Flash(on, ward.art));
                        let roll = dice.0.below(arrows::FIRE_SKIN_THROWS_ONE_IN);
                        if arrows::thrown_off(ward.art, roll)
                            && let Ok(shooter) = places.get(arrow.shooter)
                        {
                            thrown.write(crate::lava_bursts::Thrown {
                                bearer,
                                shooter: shooter.translation(),
                            });
                        }
                    }
                    arrows::Deflected::Passes => {}
                }
                continue;
            }
        }
        // The plain arrow and the bow arts' pass through a ghost, and through anything for a
        // shooter of set 63's flag, hitting again at most every half second (`0x5BB010`, #2276).
        let ghost = shooters
            .get(on)
            .is_ok_and(|(mind, _)| mind.class == arrows::GHOST);
        let pierces = holdings
            .get(arrow.shooter)
            .is_ok_and(|holding| holding.0.sets.pierces());
        let projectile = arrows::projectile(arrow.special.map(|special| special.art));
        let passes = arrows::passes(projectile, ghost, pierces);
        if passes && arrow.wait > 0.0 {
            continue;
        }
        let distance = match (places.get(arrow.shooter), places.get(on)) {
            (Ok(a), Ok(b)) => (a.translation() - b.translation()).xz().length(),
            _ => 0.0,
        };
        debug!(
            "arrows: {entity} of {} hits {on} {distance:.0} from its shooter",
            arrow.shooter
        );
        let size = creatures
            .get(on)
            .ok()
            .and_then(|(.., size)| size.map(|size| size.0))
            .unwrap_or(arrows::size(0));
        let art = arrow.special.map(|special| special.art);
        let stuck = arrows::stuck(art, (passes, arrow.homing.is_some()), size, hero_hit)
            && places.contains(on);
        let direction = iso::from_point(arrow.flight.velocity()).normalize_or_zero();
        // The spider arrow stops at its first hit with no strike: its spiders about the creature
        // it hit (`0x5BB010`, `followers::spiders`), and its sound there (`0x5BBF1A`), stuck
        // there as a plain arrow is (#4220).
        if let Some(special) = arrow.special.filter(|special| special.art == 1006) {
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(SPIDER_ARROW_SOUND),
                at: Some(on),
                rate: (SPIDER_ARROW_RATE, crate::sfx::Roll::None),
            });
            if let Some(record) = tables.as_ref().and_then(|tables| {
                tables
                    .tables
                    .weapon_arts
                    .iter()
                    .find(|a| a.id == special.art)
            }) {
                let (count, level) =
                    opensacred_rules::arts::spiders(record, special.level, experience.level);
                crate::followers::spiders(&mut commands, on, count, level);
            }
            // Its smoke at the creature (the effect `0x4F`, #3129).
            sights.write(crate::arrow_sights::Sight {
                look: crate::arrow_sights::Look::Spider,
                on,
            });
            stop(&mut commands, entity, on, stuck.then_some(direction));
            continue;
        }
        // The club arrow knocks back a creature below its bound whose type a kick may move, by
        // the event 3 of its record's value, before its strike (`0x5BB010`).
        if let Some(special) = arrow.special.filter(|special| special.art == 1007)
            && let Some(mind) = other
            && arrows::club_knocks(mind.level, experience.level, special.level)
            && crate::making::may_knock(special.level, mind, crate::making::is_boss(&ranks, on))
            && let Some(record) = tables.as_ref().and_then(|tables| {
                tables
                    .tables
                    .weapon_arts
                    .iter()
                    .find(|a| a.id == special.art)
            })
            && places.contains(arrow.shooter)
        {
            let left = opensacred_rules::arts::club_knockback(record, special.level);
            debug!(
                "arrows: {entity} of {} knocks {on} back by {left}",
                arrow.shooter
            );
            commands
                .entity(on)
                .queue(crate::making::stop)
                .insert(crate::making::Knocked {
                    by: arrow.shooter,
                    left: f32::from(u16::try_from(left).unwrap_or(u16::MAX)),
                    held: 0.0,
                    throw: None,
                    unheld: false,
                });
        }
        hits.write(fight::Hit {
            fixed: None,
            kind: if arrow.special.is_some() {
                fight::Kind::Art
            } else {
                fight::Kind::Plain
            },
            word: fight::Word::None,
            ward: false,
            object: false,
            weapon: arrow.weapon,
            attacker: arrow.shooter,
            target: on,
            share: arrow.share,
            ranged: true,
            art: arrow.special.map(|special| special.level),
        });
        // The explosive arrow's sparks at a creature its strike leaves alive, their light at it,
        // the object's caster (`0x5BC958`); the club arrow's ring at the creature (`0x5BC6F9`;
        // the effect `0x55`, #3129).
        match arrow.special.map(|special| special.art) {
            Some(EXPLOSIVE) => {
                sparks.write(crate::hit_sparks::Spark {
                    art: EXPLOSIVE,
                    by: on,
                    on,
                });
            }
            Some(CLUB) => {
                sights.write(crate::arrow_sights::Sight {
                    look: crate::arrow_sights::Look::Club,
                    on,
                });
            }
            _ => {}
        }
        // A burning arrow sets its target's head burning, with its sound there, where no
        // arrow's burns there yet (`0x5BCCF4`).
        if arrows::burns_head(elemental.map(|e| e.element)) {
            crate::burning_bones::burn_by_arrow(&mut commands, on);
        }
        // One that passes through flies on, waiting before it may hit again.
        if passes {
            arrow.wait = arrows::PASSES_EVERY;
            continue;
        }
        // A blade flies on, its next target the nearest other foe of its shooter within its reach
        // of the one it struck, else the one it had (`0x600570`): the hero's foes are the
        // creatures hostile to it; a creature's those of a side or a type hostile to its own, and
        // the hero where it is hostile to the hero.
        if let Some(homing) = arrow.homing.as_mut() {
            homing.wait = arrows::BLADE_STRIKES_EVERY;
            if let Ok(struck) = places.get(on) {
                let struck = struck.translation();
                let current = arrow.target;
                let shooter = shooters
                    .get(arrow.shooter)
                    .ok()
                    .map(|(mind, _)| &mind.thinks);
                let foes = creatures
                    .iter()
                    .filter(|&(_, _, way, _)| way.creature && way.level == level)
                    .filter(|&(e, ..)| {
                        shooters.get(e).is_ok_and(|(mind, health)| {
                            health.current > 0
                                && shooter.map_or_else(
                                    || mind.hostile(),
                                    |shooter| shooter.hostile_to(&mind.thinks),
                                )
                        })
                    })
                    .map(|(e, at, ..)| (e, crate::followers::spot(at.translation)))
                    .chain(
                        hero.filter(|&(_, _, body, health)| {
                            body.level() == level
                                && health.current > 0
                                && shooter.is_some_and(minds::Mind::hostile)
                        })
                        .map(|(e, at, ..)| (e, crate::followers::spot(at.translation))),
                    );
                let struck = crate::followers::spot(struck);
                arrow.target = arrows::blade_next(current, struck, foes);
            }
            continue;
        }
        stop(&mut commands, entity, on, stuck.then_some(direction));
    }
}

/// Stops the arrow `entity` at its hit on `on`: stuck in it along its flight's world `direction`
/// where it sticks (`0x5BAB40`, [`stick`]), else gone.
fn stop(commands: &mut Commands, entity: Entity, on: Entity, direction: Option<Vec3>) {
    match direction {
        Some(direction) => {
            commands.entity(entity).remove::<Arrow>().insert(Sticks {
                holder: on,
                direction,
            });
        }
        None => commands.entity(entity).despawn(),
    }
}

/// Sticks each stopped arrow into its creature (`0x5BAB40`; docs/re/effects.md, "The arrows'
/// elements", #3978): its ray from where it is along its flight meets the creature's posed
/// triangles, but those of its held items and the arrows stuck in it already, nearest first, and
/// it is kept 8.5 back from there, its place and its direction kept in the frame of the
/// creature's neck, else its root; an arrow whose ray meets none of them ends there.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn stick(
    mut commands: Commands,
    mut sticking: Query<(Entity, &mut Transform, &Sticks)>,
    (points, meshes): (crate::vertices::ModelPoints, Res<Assets<Mesh>>),
    skipped: Query<
        (),
        Or<(
            With<Stuck>,
            With<crate::npcs::Wielded>,
            With<crate::npcs::Shouldered>,
        )>,
    >,
    places: Query<&GlobalTransform>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
) {
    for (entity, mut transform, sticks) in &mut sticking {
        let holder = sticks.holder;
        let (Ok(root), true) = (places.get(holder), sticks.direction != Vec3::ZERO) else {
            commands.entity(entity).despawn();
            continue;
        };
        let triangles = points.triangles(holder, &meshes, |e| skipped.contains(e));
        let Some(at) = arrows::stuck_at(
            transform.translation.to_array(),
            sticks.direction.to_array(),
            triangles,
        ) else {
            debug!("arrows: {entity}'s ray meets {holder} nowhere; it sticks not");
            commands.entity(entity).despawn();
            continue;
        };
        let frame = neck_of(holder, (&children, &bones, &worn)).unwrap_or(*root);
        let point = frame
            .affine()
            .inverse()
            .transform_point3(Vec3::from_array(at));
        let direction = (frame.rotation().inverse() * sticks.direction).normalize_or_zero();
        let world = Transform::from_translation(Vec3::from_array(at))
            .with_rotation(facing(sticks.direction))
            .with_scale(transform.scale);
        *transform = GlobalTransform::from(world).reparented_to(root);
        commands.entity(entity).remove::<Sticks>().insert((
            Stuck {
                left: arrows::STICKS_FOR,
                point,
                direction,
            },
            ChildOf(holder),
        ));
    }
}

/// The world pose of the neck of the creature `holder`, where its model has one (`0x44CB80`).
fn neck_of(
    holder: Entity,
    (children, bones, worn): (
        &Query<&Children>,
        &Query<(&Name, &GlobalTransform)>,
        &crate::making::Worn,
    ),
) -> Option<GlobalTransform> {
    crate::making::bone_entity(holder, &STUCK_AT, children, (bones, worn))
        .and_then(|bone| bones.get(bone).ok())
        .map(|(_, at)| *at)
}

/// Holds each stuck arrow at its creature's neck at each frame, by the neck's pose of the frame
/// before (`0x5BB010`'s stuck branch, `0x5BB083`–`0x5BB342`): its place and its direction turned
/// out of the neck's frame, its model along its direction, its own scale kept, and its shadow's
/// plane on the ground or floor under it (`0x5BAF00`, `0x449950`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their optional components"
)]
fn hold(
    mut commands: Commands,
    heights: Res<Heights>,
    mut stuck: Query<(
        Entity,
        &mut Transform,
        &Stuck,
        &ChildOf,
        Option<&mut crate::shadows::Plane>,
    )>,
    places: Query<&GlobalTransform>,
    holders: Query<
        (
            Option<&InTheWay>,
            Option<&crate::npcs::Corpse>,
            Option<&crate::npcs::Stashed>,
            Option<&Body>,
            Option<&crate::shadows::Plane>,
        ),
        Without<Stuck>,
    >,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
) {
    for (entity, mut transform, stuck, holder, plane) in &mut stuck {
        let Ok(root) = places.get(holder.parent()) else {
            continue;
        };
        let frame = neck_of(holder.parent(), (&children, &bones, &worn)).unwrap_or(*root);
        let at = frame.transform_point(stuck.point);
        let direction = frame.rotation() * stuck.direction;
        // Its scale in the world, its creature's times its own.
        let scale = root.compute_transform().scale * transform.scale;
        let world = Transform::from_translation(at)
            .with_rotation(facing(direction))
            .with_scale(scale);
        *transform = GlobalTransform::from(world).reparented_to(root);
        let (level, holder_plane) = holders.get(holder.parent()).ok().map_or(
            (None, None),
            |(way, corpse, stashed, body, hp)| {
                let level = way
                    .map(|way| way.level)
                    .or_else(|| corpse.map(|c| c.level))
                    .or_else(|| stashed.map(|s| s.way.level))
                    .or_else(|| body.map(Body::level))
                    .flatten();
                (level, hp.map(|p| p.0))
            },
        );
        let ground = heights
            .standing(at.x, at.z, level)
            .or(holder_plane)
            .unwrap_or(root.translation().y);
        if let Some(mut plane) = plane {
            plane.0 = ground;
        } else {
            commands
                .entity(entity)
                .insert(crate::shadows::Plane(ground));
        }
    }
}

/// Takes each stuck arrow away when its time is out.
fn unstick(mut commands: Commands, time: Res<Time>, mut stuck: Query<(Entity, &mut Stuck)>) {
    for (entity, mut stuck) in &mut stuck {
        stuck.left -= time.delta_secs();
        if stuck.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// The archers' arrows.
pub struct ArrowsPlugin;

impl Plugin for ArrowsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(crate::seed::dice(3)))
            .init_resource::<TrailDice>()
            .add_message::<Loose>()
            .add_systems(
                Update,
                (loose, fly, stick, hold, unstick)
                    .chain()
                    .after(Step::Npcs)
                    .in_set(Playing),
            );
    }
}

/// Where a shot at a target whose place is `place` aims, its bone of the kind 3 at `bone`: over
/// the place at the bone's height, its neck's else its root's, the place where it has neither
/// (`0x4DCB80` with `0x44CBB0` of 1, no jitter, and the place put into the frame, `0x6239C0`;
/// docs/re/fight.md, "The archers", #4432).
fn aim(place: Vec3, bone: Option<Vec3>) -> Vec3 {
    bone.map_or(place, |bone| place.with_y(bone.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_aims_over_its_targets_place_at_its_necks_height() {
        // #4432: a neck 20 ahead of the place and 90 up: over the place, 90 up.
        let place = Vec3::new(100.0, 0.0, 200.0);
        assert_eq!(
            aim(place, Some(Vec3::new(120.0, 90.0, 200.0))),
            Vec3::new(100.0, 90.0, 200.0)
        );
        // Neither neck nor root: the place.
        assert_eq!(aim(place, None), place);
    }

    /// The levels at the cells that an arrow loosed at the height 40 from the centre of cell
    /// `from` toward that of `to`, on `level`, reaches frame by frame over the tests' built
    /// house, until its flight ends or it passes `to`'s row.
    fn flown(from: (i32, i32), to: (i32, i32), level: Level) -> Vec<((i32, i32), Level)> {
        let heights = Heights::built_house();
        let centre = |(x, y): (i32, i32)| {
            let cell = |n: i32| (f32::from(i16::try_from(n).unwrap()) + 0.5) * crate::iso::CELL;
            Point::new(Spot::new(cell(x), cell(y)), 40.0)
        };
        let mut flight = arrows::Arrow::new(centre(from), centre(to), iso::fx_frame());
        let mut level = level;
        let mut reached = Vec::new();
        while let Some((_, next)) = flies(&mut flight, level, 0.02, &heights) {
            level = next;
            let at = iso::from_point(flight.at());
            let cell = paths::cell_of(at.x, at.z);
            if reached.last() != Some(&(cell, level)) {
                reached.push((cell, level));
            }
            if (cell.1 - to.1).signum() != (from.1 - to.1).signum() {
                break;
            }
        }
        reached
    }

    #[test]
    fn an_arrow_takes_the_floor_of_the_cells_it_crosses() {
        let floor = Some((0, 0, 1));
        // From the floor 1 inside out through the door: the floor over the door and its exit,
        // the ground beyond, where it flies on.
        let out = flown((5, 5), (5, 10), floor);
        assert_eq!(
            out[..4],
            [
                ((5, 5), floor),
                ((5, 6), floor),
                ((5, 7), floor),
                ((5, 8), None)
            ]
        );
        assert!(out.iter().any(|&(cell, _)| cell == (5, 10)));
        // From the ground in through the door: the ground over the exit and the door, the floor
        // 1 on the building's mass, where it flies on to the back wall.
        let inward = flown((5, 10), (5, 3), None);
        let at = |cell| {
            inward
                .iter()
                .find(|&&(c, _)| c == cell)
                .map(|&(_, level)| level)
        };
        assert_eq!(
            (at((5, 7)), at((5, 6)), at((5, 5))),
            (Some(None), Some(None), Some(floor))
        );
        // At the back wall from the ground, whose floor 1 may not be walked on there, it ends
        // short of the wall.
        let walled = flown((5, 1), (5, 6), None);
        assert_eq!(
            walled.last().map(|&(cell, level)| (cell, level)),
            Some(((5, 3), None))
        );
    }

    #[test]
    fn a_save_keeps_the_arrows_in_flight_and_stuck_by_their_creatures_names() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let world = app.world_mut();
        let shooter = world.spawn(Named(Id::Placed(4))).id();
        let target = world.spawn(Named(Id::Hero)).id();
        let flight = arrows::Arrow::new(
            Point {
                ground: Spot::new(0.0, 0.0),
                height: 10.0,
            },
            Point {
                ground: Spot::new(300.0, 0.0),
                height: 10.0,
            },
            iso::fx_frame(),
        );
        world.spawn((
            Arrow {
                flight,
                shooter,
                target,
                level: None,
                size: 50.0,
                share: 1.0,
                special: None,
                homing: None,
                wait: 0.0,
                trail: None,
                weapon: None,
            },
            Transform::from_xyz(120.0, 10.0, 0.0),
            Projectile(3),
        ));
        world.spawn((
            Stuck {
                left: 3.5,
                point: Vec3::new(4.0, 5.0, 6.0),
                direction: Vec3::X,
            },
            Transform::from_xyz(1.0, 2.0, 3.0),
            Projectile(3),
            ChildOf(target),
        ));
        let (arrows, stuck) = saved(world);
        assert_eq!((arrows.len(), stuck.len()), (1, 1));
        let mut refs = Refs::default();
        let mut saving = Saving {
            world: app.world(),
            refs: &mut refs,
        };
        let kept = (mapped(arrows, &mut saving), mapped(stuck, &mut saving));
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, (Vec<SavedArrow>, Vec<SavedStuck>)) =
            ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..5).map(|_| ()));
        let hero = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let mut loading = Loading {
            refs: &refs,
            names: loaded.world().resource::<Names>(),
            lost: 0,
        };
        let (arrows, stuck) = (mapped(kept.0, &mut loading), mapped(kept.1, &mut loading));
        // Its shooter not back, its target the loaded hero; the stuck one on the hero.
        assert_eq!(
            (arrows[0].shooter, arrows[0].target),
            (Entity::PLACEHOLDER, hero)
        );
        assert_eq!(arrows[0].flight, flight);
        assert_eq!(arrows[0].at, Vec3::new(120.0, 10.0, 0.0));
        assert_eq!((stuck[0].holder, stuck[0].left), (hero, 3.5));
        assert_eq!(
            (stuck[0].point, stuck[0].direction),
            (Vec3::new(4.0, 5.0, 6.0), Vec3::X)
        );
    }

    /// Lays a trail along the steps `steps` from the origin along +x: the places of its pieces,
    /// one list a step.
    fn laid(mut trail: Trail, steps: &[f32]) -> Vec<Vec<Vec3>> {
        let mut world = World::new();
        let mut dice = crate::seed::dice(1);
        let mut at = Vec3::ZERO;
        let mut places = Vec::new();
        for &step in steps {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            {
                let mut commands = Commands::new(&mut queue, &world);
                lay_trail(
                    &mut commands,
                    &mut trail,
                    (at, at + Vec3::X * step, None),
                    &mut dice,
                );
            }
            queue.apply(&mut world);
            at += Vec3::X * step;
            let mut pieces: Vec<Vec3> = world
                .query_filtered::<&Transform, With<crate::puffs::Unmade>>()
                .iter(&world)
                .map(|transform| transform.translation)
                .collect();
            pieces.sort_by(|a, b| a.x.total_cmp(&b.x));
            let earlier: usize = places.iter().map(Vec::len).sum();
            places.push(pieces.split_off(earlier));
        }
        places
    }

    #[test]
    fn an_explosive_arrow_lays_its_trail_every_40_and_a_blade_one_a_frame_at_most() {
        // The explosive arrow's own point moves on 40 a piece, as many as its way passed.
        let explosive = Trail {
            way: 0.0,
            point: Some(Vec3::ZERO),
        };
        let pieces = laid(explosive, &[100.0, 30.0, 10.0]);
        assert_eq!(pieces[0], [Vec3::X * 40.0, Vec3::X * 80.0]);
        assert_eq!(pieces[1], [Vec3::X * 120.0]);
        assert!(pieces[2].is_empty());
        // A blade's lies where it is, one a frame, its way kept for the next.
        let blade = Trail {
            way: 0.0,
            point: None,
        };
        let pieces = laid(blade, &[100.0, 0.0, 0.0]);
        assert_eq!(pieces[0], [Vec3::X * 100.0]);
        assert_eq!(pieces[1], [Vec3::X * 100.0]);
        assert!(pieces[2].is_empty());
    }

    #[test]
    fn an_arrow_hits_the_hero_or_a_creature_hostile_to_its_shooter() {
        let mind = |creature, side| {
            let mut mind = minds::Mind::new(
                Spot::default(),
                0,
                (false, false),
                None,
                [100.0, 200.0],
                (creature, 0),
            );
            mind.side = side;
            mind
        };
        // A thief of the side 2, hostile to the hero; the boss of the start, of the side 3,
        // peaceful to it; a bear of the side 2, hostile to the boss (the sides' table).
        let thief = mind(313, 2);
        let boss = mind(689, 3);
        let bear = mind(537, 2);
        assert!(thief.hostile() && !boss.hostile() && boss.hostile_to(&bear));
        // The thief's arrow hits the hero alive, not dead; the boss's never hits the hero.
        assert!(lands(&thief, Some(true), None, false));
        assert!(!lands(&thief, Some(false), None, false));
        assert!(!lands(&boss, Some(true), None, false));
        // The boss's arrow hits the bear, alive, not a creature of its own side nor a dead bear;
        // the thief's flies on through the bear, of its side.
        assert!(lands(&boss, None, Some(&bear), false));
        assert!(!lands(&boss, None, Some(&mind(689, 3)), false));
        assert!(!lands(&boss, None, None, false));
        assert!(!lands(&thief, None, Some(&bear), false));
        // The thief's arrow flies on through the hero's follower, of the hired side, whom it
        // would hit as any creature of that side (#4383).
        let hired = mind(537, crate::followers::HIRED_SIDE);
        assert!(lands(&thief, None, Some(&hired), false));
        assert!(!lands(&thief, None, Some(&hired), true));
    }

    #[test]
    fn an_arrow_ends_at_a_bubble_on_its_way_unless_it_meets_its_target_there() {
        let mut world = World::new();
        let (goblin, bubble) = (world.spawn_empty().id(), world.spawn_empty().id());
        let goblin_at = (goblin, Spot::new(300.0, 0.0), arrows::size(0));
        let bubble_at = (bubble, Spot::new(150.0, 0.0));
        // Loosed at a goblin 300 off, a bubble 150 off on its line: the frame that reaches the
        // bubble finds it, and the goblin is not struck.
        let way = (Spot::new(140.0, 0.0), Spot::new(150.0, 0.0));
        assert_eq!(
            finds(way, 50.0, [goblin_at], [bubble_at], goblin),
            Some(Found::Bubble(bubble))
        );
        // The goblin and the bubble both within one frame's reach: the goblin, the bubble whole.
        let near = (Spot::new(160.0, 0.0), Spot::new(250.0, 0.0));
        assert_eq!(
            finds(near, 50.0, [goblin_at], [bubble_at], goblin),
            Some(Found::Creature(goblin))
        );
        // Another creature met there, not its target, comes before the bubble.
        let other = world.spawn_empty().id();
        let beside = (other, Spot::new(150.0, 10.0), arrows::size(0));
        assert_eq!(
            finds(way, 50.0, [goblin_at, beside], [bubble_at], goblin),
            Some(Found::Creature(other))
        );
        assert_eq!(finds(way, 50.0, [goblin_at], [], goblin), None);
    }

    /// Flies an arrow of `shooter` 0.05 s from the centre of the tests' built house's cell (5, 10)
    /// toward (5, 8), a bear standing where it starts holding `held`, the hero beside: the bear,
    /// the arrow and the world after the frame.
    fn shot_at_a_bear(
        shooter: impl FnOnce(&mut World, Entity) -> Entity,
        held: Option<crate::effects::Effects>,
    ) -> (Entity, Entity, World) {
        use bevy::ecs::system::RunSystemOnce;
        let centre = |y: f32| Point::new(Spot::new(5.5, y + 0.5) * crate::iso::CELL, 40.0);
        let (from, to) = (centre(10.0), centre(8.0));
        let (start, hero_at) = (
            iso::from_point(from),
            iso::from_point(from) + Vec3::Z * 300.0,
        );
        let mut world = flying_world();
        let health = Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let mut bear = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [10.0, 20.0], (537, 0));
        bear.side = 2;
        let bear = world
            .spawn((
                Transform::from_translation(start),
                GlobalTransform::from_translation(start),
                InTheWay {
                    stands: opensacred_rules::ways::InTheWay {
                        stops: true,
                        hostile: true,
                        creature: true,
                    },
                    level: None,
                },
                bear,
                health,
            ))
            .id();
        if let Some(held) = held {
            world.entity_mut(bear).insert(held);
        }
        world.spawn((
            Transform::from_translation(hero_at),
            GlobalTransform::from_translation(hero_at),
            Body::standing(),
            health,
        ));
        let shooter = shooter(&mut world, bear);
        let arrow = world
            .spawn((
                Arrow {
                    flight: arrows::Arrow::new(from, to, iso::fx_frame()),
                    shooter,
                    target: bear,
                    level: None,
                    size: 50.0,
                    share: 1.0,
                    special: None,
                    homing: None,
                    wait: 0.0,
                    trail: None,
                    weapon: None,
                },
                Transform::from_translation(start),
            ))
            .id();
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(0.05));
        world.run_system_once(fly).unwrap();
        (bear, arrow, world)
    }

    /// A world over the tests' built house in which [`fly`] may run, its time 0.05 s on.
    fn flying_world() -> World {
        use bevy::ecs::message::Messages;
        let mut world = World::new();
        world.insert_resource(Heights::built_house());
        world.insert_resource(Dice(crate::seed::dice(3)));
        world.init_resource::<TrailDice>();
        world.init_resource::<Time>();
        world.init_resource::<fight::Experience>();
        world.init_resource::<Messages<fight::Hit>>();
        world.init_resource::<Messages<crate::sfx::Play>>();
        world.init_resource::<Messages<crate::bolts::Pops>>();
        world.init_resource::<Messages<crate::shields::Flash>>();
        world.init_resource::<Messages<crate::lava_bursts::Thrown>>();
        world.init_resource::<Messages<crate::hit_sparks::Spark>>();
        world.init_resource::<Messages<crate::arrow_sights::Sight>>();
        world
    }

    /// A dryad's blades home on the hero, its target, and after their strike on the nearest
    /// creature within their reach that the dryad may fight, not on its friend nearer (#4930).
    #[test]
    fn a_creatures_blade_homes_on_the_hero_and_then_on_its_shooters_nearest_foe() {
        use bevy::ecs::message::Messages;
        use bevy::ecs::system::RunSystemOnce;
        let centre = |y: f32| Point::new(Spot::new(5.5, y + 0.5) * crate::iso::CELL, 40.0);
        let (from, to) = (centre(10.0), centre(8.0));
        let start = iso::from_point(from);
        let mut world = flying_world();
        let health = Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let mind = |creature, side| {
            let mut mind = ai::Mind::new(
                Vec3::ZERO,
                0,
                (false, false),
                None,
                [10.0, 20.0],
                (creature, 0),
            );
            mind.side = side;
            mind
        };
        let creature = |world: &mut World, at: Vec3, mind: ai::Mind| {
            world
                .spawn((
                    Transform::from_translation(at),
                    GlobalTransform::from_translation(at),
                    InTheWay {
                        stands: opensacred_rules::ways::InTheWay {
                            stops: true,
                            hostile: true,
                            creature: true,
                        },
                        level: None,
                    },
                    mind,
                    health,
                ))
                .id()
        };
        let hero = world
            .spawn((
                Transform::from_translation(start),
                GlobalTransform::from_translation(start),
                Body::standing(),
                health,
            ))
            .id();
        // A dryad of the side 2, hostile to the hero, 300 off; a bear of its side 100 from the
        // hero, and the start's boss of the side 3, hostile to the side 2, 200 from it.
        let dryad = creature(&mut world, start + Vec3::Z * 300.0, mind(218, 2));
        creature(&mut world, start + Vec3::X * 100.0, mind(537, 2));
        let boss = creature(&mut world, start - Vec3::X * 200.0, mind(689, 3));
        let blade = world
            .spawn((
                Arrow {
                    flight: arrows::Arrow::homing(from, to, 5.0, iso::fx_frame()),
                    shooter: dryad,
                    target: hero,
                    level: None,
                    size: 50.0,
                    share: 1.0,
                    special: Some(Special {
                        art: BLADES,
                        level: 3,
                        factor: 0.85,
                        seconds: Some(5.0),
                        count: 1,
                    }),
                    homing: Some(Homing::default()),
                    wait: 0.0,
                    trail: None,
                    weapon: None,
                },
                Transform::from_translation(start),
            ))
            .id();
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(0.05));
        world.run_system_once(fly).unwrap();
        // It struck the hero, flies on, and takes the boss next.
        let hits: Vec<_> = world
            .resource::<Messages<fight::Hit>>()
            .iter_current_update_messages()
            .map(|hit| (hit.attacker, hit.target))
            .collect();
        assert_eq!(hits, [(dryad, hero)]);
        assert_eq!(
            world.get::<Arrow>(blade).map(|arrow| arrow.target),
            Some(boss)
        );
    }

    /// The boss of the start, of the side 3, hostile to the bear's side 2, 300 behind it.
    fn boss(world: &mut World, bear: Entity) -> Entity {
        let at = world.get::<Transform>(bear).unwrap().translation + Vec3::Z * 300.0;
        let mut boss = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [10.0, 20.0], (689, 0));
        boss.side = 3;
        world
            .spawn((
                Transform::from_translation(at),
                GlobalTransform::from_translation(at),
                boss,
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id()
    }

    /// Effects of deflection keyed by `art`, of the arrowproof's level `level` and value 1.2.
    fn deflection(art: u32, level: u16) -> crate::effects::Effects {
        let mut held = crate::effects::Effects::default();
        held.add(
            opensacred_rules::fight::Effect {
                id: arrows::DEFLECTION,
                whole: 0,
                value: 1.2,
                art,
                level,
            },
            48.0,
        );
        held
    }

    #[test]
    fn a_creature_under_the_effect_of_deflection_turns_an_arrow_aside() {
        use bevy::ecs::message::Messages;
        let hits = |world: &World| world.resource::<Messages<fight::Hit>>().len();
        // Unwarded, the bear takes the boss's arrow.
        let (_, _, world) = shot_at_a_bear(boss, None);
        assert_eq!(hits(&world), 1);
        // Under a holy shield it ends the arrow, unstruck, the shield lit (#4924).
        let (bear, arrow, world) = shot_at_a_bear(boss, Some(deflection(0x16, 1000)));
        assert_eq!(hits(&world), 0);
        assert!(world.get_entity(arrow).is_err());
        let flashes: Vec<_> = world
            .resource::<Messages<crate::shields::Flash>>()
            .iter_current_update_messages()
            .map(|&crate::shields::Flash(bearer, art)| (bearer, art))
            .collect();
        assert_eq!(flashes, [(bear, 0x16)]);
        // Under an arrowproof it sends the hero's arrow back as its own, its share the effect's
        // value.
        let hero = |world: &mut World, _| {
            world
                .query_filtered::<Entity, With<Body>>()
                .single(world)
                .unwrap()
        };
        let (bear, arrow, world) = shot_at_a_bear(hero, Some(deflection(0x415, 1000)));
        assert_eq!(hits(&world), 0);
        let sent = world.get::<Arrow>(arrow).unwrap();
        assert_eq!((sent.shooter, sent.target, sent.share), (bear, bear, 1.2));
        // And its ward lit.
        let flashes: Vec<_> = world
            .resource::<Messages<crate::shields::Flash>>()
            .iter_current_update_messages()
            .map(|&crate::shields::Flash(bearer, art)| (bearer, art))
            .collect();
        assert_eq!(flashes, [(bear, 0x415)]);
    }

    #[test]
    fn an_arrow_points_its_tip_along_its_flight() {
        let velocity = Point::new(Spot::new(600.0, 0.0), 0.0);
        let tip = pointing(velocity) * Vec3::Z;
        assert!((tip - Vec3::X).length() < 1e-5, "{tip}");
        let up = pointing(Point::new(Spot::new(0.0, 300.0), 300.0)) * Vec3::Z;
        assert!(
            (up - Vec3::new(0.0, 1.0, 1.0).normalize()).length() < 1e-5,
            "{up}"
        );
        assert_eq!(pointing(Point::default()), Quat::IDENTITY);
    }

    #[test]
    fn a_bow_rundums_arrows_after_the_first_fly_at_the_heros_hostiles_by_their_entries() {
        // docs/re/arts.md, "The `Rundum` with a bow (1061)": the first flies at the target, and
        // the arrow `i` after it, counted from 0 the target's, at the entry `i` of the hero's
        // hostiles counted from 0, nearest first, while the list holds one, else fanned; so the
        // nearest takes no arrow but the target's, and a target that is the second nearest two.
        use bevy::asset::AssetApp;
        use opensacred_rules::arts::BOW_RUNDUM;
        let rundum = arrows::projectile(Some(BOW_RUNDUM));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .add_message::<Loose>()
            .insert_resource(Heights::row(&[]))
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(Npcs::bare(&[rundum]))
            .add_systems(Update, loose);
        let world = app.world_mut();
        let here = Vec3::new(300.0, 0.0, 300.0);
        let shooter = world.spawn(GlobalTransform::from_translation(here)).id();
        let places = [
            Vec3::new(400.0, 0.0, 300.0),
            Vec3::new(300.0, 0.0, 450.0),
            Vec3::new(150.0, 0.0, 300.0),
        ];
        let foes: Vec<Entity> = places
            .iter()
            .map(|&place| world.spawn(GlobalTransform::from_translation(place)).id())
            .collect();
        world.resource_mut::<crate::crowd::Nearest>().hostiles = foes.clone();
        world.write_message(Loose {
            shooter,
            target: foes[1],
            at: None,
            special: Some(Special {
                art: BOW_RUNDUM,
                level: 3,
                factor: 1.0,
                seconds: None,
                count: 4,
            }),
        });
        app.update();
        // Each arrow's way along the ground, in the order loosed.
        let flights: Vec<Vec2> = app
            .world_mut()
            .query::<&Arrow>()
            .iter(app.world())
            .map(|arrow| iso::from_point(arrow.flight.velocity()).xz().normalize())
            .collect();
        let at = |flight: Vec2| {
            places
                .iter()
                .position(|place| flight.distance((*place - here).xz().normalize()) < 1e-3)
        };
        let aimed: Vec<Option<usize>> = flights.into_iter().map(at).collect();
        assert_eq!(aimed, [Some(1), Some(1), Some(2), None]);
    }

    #[test]
    fn arrow_keeps_firing_weapon_across_mid_flight_swap_and_save_roundtrip() {
        use bevy::asset::AssetApp;
        let plain = arrows::projectile(None);
        let mut hero_res = crate::hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero_res.armed = crate::sfx::Armed {
            class: 4,
            weapon: Some(501),
            kind: Some(7902),
            gun: false,
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .add_message::<Loose>()
            .insert_resource(Heights::row(&[]))
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(Npcs::bare(&[plain]))
            .insert_resource(hero_res)
            .add_systems(Update, loose);
        let world = app.world_mut();
        let shooter = world
            .spawn((
                crate::hero::Body::standing(),
                GlobalTransform::from_xyz(100.0, 0.0, 100.0),
            ))
            .id();
        let target = world
            .spawn(GlobalTransform::from_xyz(300.0, 0.0, 100.0))
            .id();
        world.write_message(Loose {
            shooter,
            target,
            at: None,
            special: None,
        });
        app.update();

        // Swap the hero's held weapon mid-flight to a sword (7900); the arrow retains bow 7902.
        app.world_mut().resource_mut::<crate::hero::Hero>().armed = crate::sfx::Armed {
            class: 1,
            weapon: Some(500),
            kind: Some(7900),
            gun: false,
        };
        let weapons: Vec<Option<u32>> = app
            .world_mut()
            .query::<&Arrow>()
            .iter(app.world())
            .map(|arrow| arrow.weapon)
            .collect();
        assert_eq!(weapons, [Some(7902)]);

        // Save/load round-trip preserves `weapon`, and legacy SavedArrow JSON without `weapon`
        // defaults to `None`.
        let (saved_arrows, _) = saved(app.world_mut());
        assert_eq!(saved_arrows.len(), 1);
        assert_eq!(saved_arrows[0].weapon, Some(7902));
        let mut json = serde_json::to_value(saved_arrows[0]).expect("SavedArrow as JSON");
        json.as_object_mut().unwrap().remove("weapon");
        let legacy: SavedArrow = serde_json::from_value(json).expect("legacy SavedArrow");
        assert_eq!(legacy.weapon, None);
    }

    #[test]
    fn arrows_keep_shadow_plane_on_ground_through_flight_stick_and_save_reload() {
        use std::time::Duration;

        use bevy::asset::AssetApp;
        use bevy::render::storage::ShaderBuffer;
        use bevy::time::TimeUpdateStrategy;

        // docs/re/drawing.md, "The models' shadows" (`0x5BAF00`, `0x449950`): flying, stuck, and
        // reloaded arrows carry `shadows::Plane(ground_y)` so `shadows::ground` projects onto the
        // ground/floor height rather than airborne or local-child `Transform.translation.y`.
        let plain = arrows::projectile(None);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .init_asset::<ShaderBuffer>()
            .init_resource::<crate::shadows::Grounds>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_message::<Loose>()
            .add_message::<fight::Hit>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::bolts::Pops>()
            .add_message::<crate::shields::Flash>()
            .add_message::<crate::lava_bursts::Thrown>()
            .add_message::<crate::hit_sparks::Spark>()
            .add_message::<crate::arrow_sights::Sight>()
            .insert_resource(Dice(crate::seed::dice(3)))
            .init_resource::<TrailDice>()
            .init_resource::<fight::Experience>()
            .insert_resource(Heights::row(&[0x40; 20]))
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(Npcs::bare(&[plain]))
            .add_systems(Update, (loose, fly, hold, crate::shadows::ground).chain());

        let from = iso::ground(2.5, 0.5);
        let to = iso::ground(15.5, 0.5);
        let shooter = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                GlobalTransform::from_translation(from),
            ))
            .id();
        let target = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(to))
            .id();
        app.world_mut().write_message(Loose {
            shooter,
            target,
            at: None,
            special: None,
        });
        app.update();

        let flying = app
            .world_mut()
            .query_filtered::<Entity, With<Arrow>>()
            .single(app.world())
            .expect("spawned flying arrow");
        assert!(app.world().get::<Transform>(flying).unwrap().translation.y > from.y + 5.0);
        assert_eq!(
            app.world()
                .get::<crate::shadows::Plane>(flying)
                .map(|p| p.0),
            Some(from.y)
        );
        app.world_mut()
            .entity_mut(flying)
            .insert(models::Ordered::with_slot(1));
        app.update();
        assert!(app.world().get::<Transform>(flying).unwrap().translation.y > from.y + 5.0);
        assert_eq!(
            app.world()
                .get::<crate::shadows::Plane>(flying)
                .map(|p| p.0),
            Some(from.y)
        );
        assert_eq!(
            app.world().resource::<crate::shadows::Grounds>().root_y(1),
            Some(from.y)
        );

        // Stuck arrow is `ChildOf(holder)` with non-zero local `Transform.y`, yet keeps ground `0.0`.
        let holder = app
            .world_mut()
            .spawn((
                Transform::from_translation(to),
                GlobalTransform::from_translation(to),
                InTheWay::of(0, 0, None),
            ))
            .id();
        let stuck = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 40.0, 0.0),
                models::Ordered::with_slot(2),
                crate::shadows::Casts,
                Stuck {
                    left: 5.0,
                    point: Vec3::new(0.0, 40.0, 0.0),
                    direction: Vec3::X,
                },
                Projectile(plain),
                ChildOf(holder),
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<crate::shadows::Plane>(stuck).map(|p| p.0),
            Some(to.y)
        );
        assert_eq!(
            app.world().resource::<crate::shadows::Grounds>().root_y(2),
            Some(to.y)
        );

        // Save and reload via `again`: both flying and stuck arrows spawn with `shadows::Plane`.
        let (saved_arrows, saved_stuck) = saved(app.world_mut());
        assert_eq!(saved_arrows.len(), 1);
        assert_eq!(saved_stuck.len(), 1);
        app.world_mut().despawn(flying);
        app.world_mut().despawn(stuck);
        again(app.world_mut(), (saved_arrows, saved_stuck));
        let reloaded_flying = app
            .world_mut()
            .query_filtered::<&crate::shadows::Plane, With<Arrow>>()
            .single(app.world())
            .expect("reloaded flying arrow plane")
            .0;
        let reloaded_stuck = app
            .world_mut()
            .query_filtered::<&crate::shadows::Plane, With<Stuck>>()
            .single(app.world())
            .expect("reloaded stuck arrow plane")
            .0;
        assert_eq!(reloaded_flying, from.y);
        assert_eq!(reloaded_stuck, to.y);
    }
}
