//! The bolts: the Seraphim's (#754; docs/re/arts.md, "The Seraphim's", her shots with 1018's and
//! 1019's effects, and "The Seraphim's bolts") and the Daemon's 1103's (#760, "The Daemon's").
//! While her effect 17 holds each of her shots makes two railgun bolts, the second at a later tick
//! of its clip (`opensacred_rules::arts::second_bolt_due`), and while her effect 16 holds a shot
//! beyond 200 makes one BFG bolt (`attack`); a creature under the same effects, the ice druid that
//! makes her arts, shoots them so, their damages through its spells' factor (`npcs`, #2899); her
//! 1103 makes a fan of them (`making`). A bolt leaves its shooter at the bone that its look names
//! and flies level at that bone's height, or without the bone at a hand's height over the ground
//! ([`leaving`], #2018), straight at its speed, which may slow, for its time, a little past it
//! where its system flies on ([`past`]), and ends at a cell that it may not fly through
//! (`Heights::flies_through`), the fireball and the Daemon's also where the ground rises above
//! them; in each frame it finds its shooter's foes on its level, alive, nearer it than the sum of
//! their sizes (`fight::object_foes`, a creature's the hero and its followers among them), and hits
//! them with its damages (the fight's hit of fixed damages, which always lands, #854): the
//! railgun's every one it found and goes, the BFG's every one it touches once a second, flying on
//! through them, the Daemon's the first alone and goes. The Mage's fireball flies as a bolt too, of
//! its own speed and time by its level, and strikes every creature it found at its first contact
//! and goes (`spells`, #872). Her whirlwinds and ice splinters and the Wood Elf's bubble fly as
//! bolts that strike what they touch once a beat and fly on through it ([`Strikes::Passing`]), the
//! bubble bursting where an arrow comes on it (#2128, #4433) and standing, striking on, where it
//! burst or a cell stopped it ([`Stand`]), and the creatures' fire bolt as one that strikes like
//! the fireball ([`Course::fire_bolt`]). The railgun's, the BFG's, the fireball's and the Daemon's
//! look as the original's systems (`bolt_looks`, #1092), told of each one's end, the whirlwind's
//! and the fire bolt's as their trails (`bolt_trails`), the splinters' as their icicles
//! (`ice_splinters`), the bubble's as its bush (`bubble_traps`). A bolt lies on its shooter's floor
//! of a building, and its looks hide with that floor, until it flies off the building's cells onto
//! the ground's layer (`buildings::OnLayer`; docs/re/effects.md, "Where in the frame").

use bevy::prelude::*;
use opensacred_rules::arts::{Bolt, EMPEROR_COURSE, bolt_damages_by};
use opensacred_rules::{flight, particles};

use crate::crowd::InTheWay;
use crate::effects::Effects;
use crate::fight::{self, Combat, Health};
use crate::frame::{Playing, Step};
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::Dies;
use crate::terrain::{Heights, Level};
use crate::{ai, arrows, iso, paths};

/// How high over the ground a bolt flies whose shooter has not the bone it leaves from, in world
/// units (**hypothesis**: about a hand's height, as the arrows leave a shooter without a hand).
pub(crate) const HEIGHT: f32 = 80.0;

/// The bones that a bolt leaves from, by its course's look, which it keeps the height of (the FX
/// handler's cases `0x5A52C3`, `0x5A52F1`, `0x5A49D3` and `0x5A5900`, the system flag `0x40`
/// placing it once at the bone, #2018): the railgun's, the Daemon's bolt and the bubble (the
/// event `0x47`) the shooter's right hand (bone 2), the fireball, the fire bolt and the splinters
/// the left (bone 1, the events `0x82` and `0x3F`), the BFG the staff's `weapon_fx01` (bone 15),
/// the whirlwind the shooter's root (bone 0, the event `0x37`).
fn bone_of(look: usize) -> Option<&'static [&'static str]> {
    use crate::bolt_looks::Kind;
    match (look_of(look), look) {
        (Some(Kind::Railgun | Kind::Emperor), _) | (None, BUBBLE_LOOK) => Some(&["Bip01 R Hand"]),
        (Some(Kind::Fireball), _) | (None, FIRE_BOLT_LOOK | SPLINTERS_LOOK) => {
            Some(&["Bip01 L Hand"])
        }
        (Some(Kind::Bfg), _) => Some(&["weapon_fx01"]),
        (None, WHIRLWIND_LOOK) => Some(&["__Root"]),
        (None, _) => None,
    }
}

/// Whether a bolt of the kind `kind` ends as it goes under the ground (the system flag `0x01`,
/// `0x5AA3CE`): the fireball's (`0x51`) and the Daemon's (`0x53`), not the railgun's or the BFG's
/// (`0x50`).
fn ends_underground(kind: crate::bolt_looks::Kind) -> bool {
    use crate::bolt_looks::Kind;
    matches!(kind, Kind::Fireball | Kind::Emperor)
}

/// Where a bolt of the course's look `look` leaves its shooter `shooter` standing at `at`: at
/// the bone of its system's look ([`bone_of`]), at whose height it flies on, else [`HEIGHT`] over
/// its place, following the ground.
fn leaving(
    shooter: Entity,
    at: Vec3,
    look: usize,
    (children, bones, worn): (
        &Query<&Children>,
        &Query<(&Name, &GlobalTransform)>,
        &crate::making::Worn,
    ),
) -> (Vec3, Option<f32>) {
    bone_of(look)
        .and_then(|names| crate::making::bone(shooter, names, children, (bones, worn)))
        .map_or((at + Vec3::Y * HEIGHT, None), |bone| (bone, Some(bone.y)))
}

/// A shot's bolts leaving their shooter toward `toward` (the FX events of `0x4DCB80`): the one of
/// them `only`, as the shot looses each at its own tick (`attack`, `npcs`, #3562, #4398), or all
/// of them at once.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    pub shooter: Entity,
    pub toward: Vec3,
    pub bolt: Bolt,
    pub only: Option<u32>,
}

/// What a bolt strikes as it meets creatures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Strikes {
    /// Every creature it finds in a frame, once, and it goes (the railgun's), at any frame rate
    /// (docs/decisions/arts.md, "Railgun bolt strikes each foe once").
    All,
    /// Those of its first contact alone: an older save's BFG, which its load takes as
    /// [`Strikes::Passing`] ([`again`]).
    FirstContact,
    /// The first creature it finds alone, and it goes (the Daemon's 1103's).
    First,
    /// Every creature it touches, once a beat ([`Course::beat`]), flying on through them (the
    /// Seraphim's BFG, `0x5AC485`, and the Mage's whirlwinds and splinters, once a second, and the
    /// Wood Elf's bubble).
    Passing,
    /// None: a bolt of set 64's at its shooter's hand that an older save keeps, which its load
    /// drops ([`again`]; docs/decisions/arts.md, "Set 64's bolts fly at the struck creature").
    Nothing,
}

/// How a bolt flies and strikes, and its look: its speed in units a second, how much slower it
/// grows each second, its most time, what it strikes and its look's index.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Course {
    pub speed: f32,
    pub slows: f32,
    pub life: f32,
    pub strikes: Strikes,
    #[serde(with = "crate::saves::fixed::index")]
    pub look: usize,
    /// How near it strikes a creature, with the creature's size: its own size (`items.pak
    /// +0x14`, 50 for 0).
    pub reach: f32,
    /// How long one passing through waits between its strikes (`+0x11C`).
    pub beat: f32,
    /// The reach and the factor of its burst as an arrow passes through it (the Wood Elf's
    /// bubble's, 906; #2128).
    pub bursts: Option<(f32, f32)>,
    /// How far it knocks back what it strikes, before its strike, and the level below which
    /// (the Mage's whirlwind's, `opensacred_rules::spells::whirlwind_knocks`).
    pub knocks: Option<(f32, f32)>,
    /// The sounds it plays, where read (#1173).
    pub sounds: Sounds,
}

/// A bolt's sounds, each at it, at the volume 1 and the sample's own rate: as it leaves, as it
/// hits or a cell stops it, and looping while it flies.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sounds {
    pub start: Option<u32>,
    pub hit: Option<u32>,
    pub looping: Option<u32>,
}

/// The fireball's system's sounds (`cParticleSystem_firestrike`): `MAGE_FEUERBALL_CAST` as it
/// starts (`0x76BE80`) and `MAGE_FEUERBALL_HIT` as its object hits or a cell stops it
/// (`0x76BBD0`, the flag 2); its time out plays none.
const FIREBALL_SOUNDS: Sounds = Sounds {
    start: Some(2000),
    hit: Some(2001),
    looping: None,
};
/// The railgun's shot's `SERA_PLASMASHOT` (`0x4DDE12`), and the BFG's system's
/// `SERA_PLASMASHOT_BIG` as it starts (`cParticleSystem_bfg`, `0x77F520`).
const RAILGUN_SOUND: u32 = 2072;
const BFG_SOUND: u32 = 2073;

impl Course {
    /// The course of the Seraphim's bolt `bolt`.
    pub fn of(bolt: Bolt) -> Self {
        let (speed, life) = bolt.flight();
        let (strikes, look) = if bolt.goes() {
            (Strikes::All, 0)
        } else {
            (Strikes::Passing, 1)
        };
        Self {
            speed,
            slows: 0.0,
            life,
            strikes,
            look,
            reach: arrows::size(0),
            beat: 1.0,
            bursts: None,
            knocks: None,
            sounds: Sounds {
                start: Some(if bolt.goes() {
                    RAILGUN_SOUND
                } else {
                    BFG_SOUND
                }),
                ..Sounds::default()
            },
        }
    }

    /// The course of the Mage's whirlwinds and ice splinters, of their speed, time and reach
    /// (`opensacred_rules::spells::WHIRLWIND_COURSE`, `SPLINTERS_COURSE`).
    pub fn passing((speed, life, reach): (f32, f32, f32), look: usize) -> Self {
        Self {
            speed,
            slows: 0.0,
            life,
            strikes: Strikes::Passing,
            look,
            reach,
            beat: 1.0,
            bursts: None,
            knocks: None,
            sounds: Sounds::default(),
        }
    }

    /// The course of the Mage's fireball at the level `level` (the object 778, `0x76BE80`), a
    /// `hero`'s or a creature's, which is slower: every creature of its first contact, once, and
    /// it goes (`0x5ABD80` at `0x5AC015`), with its system's sounds ([`FIREBALL_SOUNDS`]); it flies
    /// level (docs/decisions/arts.md, "Fireball's level flight").
    pub fn fireball(level: u32, hero: bool) -> Self {
        Self {
            speed: opensacred_rules::spells::fireball_speed(level, hero),
            slows: 0.0,
            life: opensacred_rules::spells::fireball_life(level),
            strikes: Strikes::All,
            look: 3,
            reach: arrows::size(0),
            beat: 1.0,
            bursts: None,
            knocks: None,
            sounds: FIREBALL_SOUNDS,
        }
    }

    /// The course of the fire bolt of Anducar, his demon and Sharifo (the spell 52's
    /// `FX_SHADDAR_MAGIC`, 922; docs/re/arts.md, "The creatures' own spells"): straight on at
    /// [`FIRE_BOLT_COURSE`]'s speed for its seconds, every creature of its first contact, once
    /// at any frame rate (docs/decisions/arts.md, "Fire bolt strikes each foe once"), its size 0
    /// so [`arrows::size`]'s; drawn as its trail (`bolt_trails`).
    pub fn fire_bolt() -> Self {
        let (speed, life) = FIRE_BOLT_COURSE;
        Self {
            speed,
            slows: 0.0,
            life,
            strikes: Strikes::All,
            look: FIRE_BOLT_LOOK,
            reach: arrows::size(0),
            beat: 1.0,
            bursts: None,
            knocks: None,
            sounds: Sounds::default(),
        }
    }

    /// The course of a bolt of the Daemon's 1103 (`cParticleSystem_emperor`).
    pub fn emperor() -> Self {
        let (speed, slows, life) = EMPEROR_COURSE;
        Self {
            speed,
            slows,
            life,
            strikes: Strikes::First,
            look: 2,
            reach: arrows::size(0),
            beat: 1.0,
            bursts: None,
            knocks: None,
            sounds: Sounds::default(),
        }
    }
}

/// A bolt leaving its shooter along `direction` on the ground, of its course and its damages,
/// after `wait` seconds.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub shooter: Entity,
    pub direction: Vec2,
    pub course: Course,
    pub damages: [f32; 4],
    pub wait: f32,
}

/// A bolt that an arrow coming on it bursts, the Wood Elf's bubble (847, `0x797D80`'s
/// signal 8; #2128): whether a hero cast it, its direction on the ground and its seconds, which
/// its look takes (`bubble_traps`), and its stand once a cell stopped it or an arrow burst it.
#[derive(Component, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Bubble {
    pub(crate) hero: bool,
    pub(crate) direction: Vec2,
    pub(crate) seconds: f32,
    #[serde(default)]
    pub(crate) stand: Option<Stand>,
}

/// A bubble that stands, at the speed 0, gathering and striking once a beat as it flew, until it
/// ends (docs/re/effects.md, "The bubble"): whether an arrow burst it, and its seconds left.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stand {
    /// Whether an arrow burst it, its glows living on; else a cell stopped it, its bush
    /// shrinking away.
    pub(crate) burst: bool,
    /// Its seconds left: its glows' life ([`particles::BUBBLE_GLOWS_LIVE`]), or its bush's
    /// shrinking away from its share where it stopped ([`particles::bubble_shrinks_for`]).
    pub(crate) left: f32,
}

/// The bursting of a [`Bubble`] by an arrow (`arrows`, `0x5BD149`–`0x5BD180`).
#[derive(Message, Debug, Clone, Copy)]
pub(crate) struct Pops(pub(crate) Entity);

/// A bolt in flight: its course, its shooter, its direction on the ground, the level it flies on,
/// its damages, how long until it leaves and how long it has flown. It ends as its place lies
/// outside the 3 × 3 about the hero, its sector's leave or its flight's own, as the original's
/// bolt, of no persistent type and following nothing, is destroyed by the exit or the next tick
/// (`sectors::EndsIdle`; docs/re/effects.md, "The set-up: one system per type").
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
struct Flying {
    course: Course,
    shooter: Entity,
    direction: Vec2,
    level: Level,
    damages: [f32; 4],
    wait: f32,
    flown: f32,
    /// How long until it strikes again, one passing through (`+0x11C`).
    cooldown: f32,
    /// Its system's look, and the height it flies level at where it left from its bone.
    kind: Option<crate::bolt_looks::Kind>,
    level_at: Option<f32>,
}

/// A bolt in flight as a save keeps it (#3760; the original's `cObjectFX` keeps its fields and
/// its load sets its stamp of the game's clock to its own, docs/re/saves.md, "What a load gives
/// back of the doings"): its course, its shooter by its name, where it is, and how it has flown;
/// its look, its trail and its loop come of its course again, made anew.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedBolt {
    course: Course,
    #[serde(with = "crate::names::required")]
    shooter: Entity,
    hero: bool,
    direction: Vec2,
    level: Level,
    damages: [f32; 4],
    wait: f32,
    flown: f32,
    cooldown: f32,
    level_at: Option<f32>,
    bubble: Option<Bubble>,
    at: Vec3,
    /// Its trail's look as it was (#3774).
    trail: Option<crate::bolt_trails::SavedTrail>,
    /// Its ice splinters as they were (#3775).
    splinters: Option<crate::ice_splinters::SavedSplinters>,
    /// Its bubble's look as it was (#3814).
    bubble_look: Option<crate::bubble_traps::SavedLook>,
}

impl bevy::ecs::entity::MapEntities for SavedBolt {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.shooter = mapper.get_mapped(self.shooter);
    }
}

/// The bolts in flight, as a save keeps them.
pub fn saved(world: &mut World) -> Vec<SavedBolt> {
    let mut heroes = world.query_filtered::<Entity, With<Body>>();
    let hero = heroes.iter(world).next();
    let (trails, _) = crate::bolt_trails::saved(world);
    let (splinters, _) = crate::ice_splinters::saved(world);
    let splinters_of = |entity: Entity| {
        splinters
            .iter()
            .find(|(bolt, _)| *bolt == entity)
            .map(|(_, splinters)| splinters.clone())
    };
    let trail_of = |entity: Entity| {
        trails
            .iter()
            .find(|(bolt, _)| *bolt == entity)
            .map(|(_, trail)| trail.clone())
    };
    let mut flying = world.query::<(Entity, &Flying, &Transform, Option<&Bubble>)>();
    flying
        .iter(world)
        .map(|(entity, bolt, at, bubble)| SavedBolt {
            course: bolt.course,
            shooter: bolt.shooter,
            hero: Some(bolt.shooter) == hero,
            direction: bolt.direction,
            level: bolt.level,
            damages: bolt.damages,
            wait: bolt.wait,
            flown: bolt.flown,
            cooldown: bolt.cooldown,
            level_at: bolt.level_at,
            bubble: bubble.copied(),
            at: at.translation,
            trail: trail_of(entity),
            splinters: splinters_of(entity),
            bubble_look: crate::bubble_traps::saved_look(world, entity),
        })
        .collect()
}

/// Makes a loaded save's bolts again where they flew, their shooters mapped to the loaded world's
/// entities already, one whose shooter is not back flying on from none; each on its level's floor
/// over a building's cells, else on the ground's layer. A bolt that strikes nothing, one of set
/// 64's at its shooter's hand in an older save, is dropped; an older save's BFG of its first
/// contact alone strikes once a beat.
pub fn again(world: &mut World, mut bolts: Vec<SavedBolt>) {
    bolts.retain(|saved| saved.course.strikes != Strikes::Nothing);
    for saved in &mut bolts {
        if saved.course.strikes == Strikes::FirstContact {
            saved.course.strikes = Strikes::Passing;
        }
    }
    let count = bolts.len();
    let layers: Vec<Option<crate::buildings::Layered>> = bolts
        .iter()
        .map(|saved| {
            world
                .get_resource::<Heights>()
                .and_then(|heights| crate::buildings::layer_at(heights, saved.at, saved.level))
        })
        .collect();
    let mut commands = world.commands();
    for (saved, layered) in bolts.into_iter().zip(layers) {
        let mut bolt = commands.spawn((
            Transform::from_translation(saved.at),
            if saved.wait > 0.0 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            Flying {
                course: saved.course,
                shooter: saved.shooter,
                direction: saved.direction,
                level: saved.level,
                damages: saved.damages,
                wait: saved.wait,
                flown: saved.flown,
                cooldown: saved.cooldown,
                kind: look_of(saved.course.look),
                level_at: saved.level_at,
            },
            crate::buildings::OnLayer { of: None, layered },
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(bubble) = saved.bubble {
            bolt.insert(bubble);
        }
        // Its trail as it was, which its look takes (#3774).
        if let Some(trail) = saved.trail {
            bolt.insert(crate::fx::Resumes(trail));
        }
        // Its ice splinters as they were (#3775).
        if let Some(splinters) = saved.splinters {
            bolt.insert(crate::fx::Resumes(splinters));
        }
        // Its bubble's look as it was (#3814).
        if let Some(look) = saved.bubble_look {
            bolt.insert(crate::fx::Resumes(look));
        }
        // Restarts the bolt's sound loop as well (docs/decisions/saves.md, "Effect loops sound
        // again after a load").
        dress(&mut bolt, saved.course, saved.direction, saved.hero);
    }
    world.flush();
    debug!("bolts: a load's {count} bolts in flight again");
}

/// Gives a bolt the look, the trail and the loop of its course: its system's, the whirlwind's or
/// the fire bolt's trail, the ice splinters', and its system's loop while it flies (`hums`).
fn dress(bolt: &mut EntityCommands<'_>, course: Course, direction: Vec2, hero: bool) {
    if let Some(trail) = trail_of(course.look) {
        bolt.insert(crate::bolt_trails::Trail(trail));
    }
    if course.look == SPLINTERS_LOOK {
        bolt.insert(crate::ice_splinters::Splinters { hero, direction });
    }
    if let Some(kind) = look_of(course.look) {
        let id = bolt.id();
        crate::bolt_looks::spawn(bolt.commands_mut(), id, kind, direction, hero);
    }
    if let Some(looping) = course.sounds.looping {
        bolt.insert(crate::hums::Hum(looping));
    }
}

/// The look of a system of its own, by the course's look (`bolt_looks`).
fn look_of(look: usize) -> Option<crate::bolt_looks::Kind> {
    use crate::bolt_looks::Kind;
    match look {
        0 => Some(Kind::Railgun),
        1 => Some(Kind::Bfg),
        2 => Some(Kind::Emperor),
        3 => Some(Kind::Fireball),
        _ => None,
    }
}

/// The trail of a course's look (`bolt_trails`): the whirlwind's dust and the fire bolt's smoke.
fn trail_of(look: usize) -> Option<opensacred_rules::particles::TrailKind> {
    use opensacred_rules::particles::TrailKind;
    match look {
        WHIRLWIND_LOOK => Some(TrailKind::Windstrike),
        FIRE_BOLT_LOOK => Some(TrailKind::Shaddar),
        _ => None,
    }
}

/// How long a bolt flies, gathers and strikes on past its time ([`Course::life`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Past {
    /// Not at all: its time's update is its last.
    None,
    /// As long as its last particles live, for these seconds.
    For(f32),
    /// One update more.
    Update,
}

/// How a bolt of the course's look `look` flies on past its time, its system's run at its time's
/// end clearing none of its flags (docs/re/effects.md, "Their flight"): the whirlwind until its
/// last puff dies (`0x789EA0`, [`particles::WINDSTRIKE_LIVES`]), the emperor until its last ray
/// dies (`0x7BDA50`, [`particles::EMPEROR_RAYS_LIVE`]), the ice splinters one update more as their
/// burst waits for their next run (`0x78CD10`), the others not.
fn past(look: usize) -> Past {
    match (look_of(look), look) {
        (Some(crate::bolt_looks::Kind::Emperor), _) => Past::For(particles::EMPEROR_RAYS_LIVE),
        (None, WHIRLWIND_LOOK) => Past::For(particles::WINDSTRIKE_LIVES),
        (None, SPLINTERS_LOOK) => Past::Update,
        _ => Past::None,
    }
}

/// The Mage's whirlwind's look (831).
const WHIRLWIND_LOOK: usize = 4;

/// The ice splinters' look (839).
const SPLINTERS_LOOK: usize = 5;

/// The Wood Elf's bubble's look (847).
const BUBBLE_LOOK: usize = 6;

/// The fire bolt's look (922).
const FIRE_BOLT_LOOK: usize = 7;
/// The fire bolt's speed in units a second and its seconds (its start `0x7AAC20`: the speed `+0x98`
/// at `0x7AADBA`, the seconds `+0x20A4` at `0x7AAD06`).
const FIRE_BOLT_COURSE: (f32, f32) = (150.0, 2.0);

/// Whether a bolt of the look `look` asks its target's magic defence before it strikes
/// (`0x561860`, #2277; `opensacred_rules::spells::warded`): the railgun's (801), the BFG's (875),
/// the fireball's (778), the whirlwind's (831), the splinters' (839) and the bubble's (847) do;
/// the Daemon's of 1103 (1159) and the fire bolt (922) do not.
fn warded(look: usize) -> bool {
    !matches!(look, 2 | FIRE_BOLT_LOOK)
}

/// Makes the launches of each shot of bolts, the Seraphim's or a creature's under her effects
/// (#2899): its bolts along the line on the ground to `toward` (with none, its shooter's facing),
/// of the damages of the bolt's record by [`Bolt::level`] and its multipliers, a creature's
/// through its spells' factor at that level (`0x5ABD80`'s `0x56A800`), at once: the one bolt a
/// shot names ([`Fire::only`]), or all of them.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn fire(
    mut shots: MessageReader<Fire>,
    mut launches: MessageWriter<Launch>,
    (arts, rules): (
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::fight::Rules>>,
    ),
    shooters: Query<(
        &Transform,
        Option<&Combat>,
        Option<&Effects>,
        Option<&Health>,
        Has<Body>,
    )>,
) {
    let Some(arts) = arts else {
        shots.clear();
        return;
    };
    for shot in shots.read() {
        let Ok((at, combat, effects, health, hero)) = shooters.get(shot.shooter) else {
            continue;
        };
        let effect_whole = effects
            .and_then(|effects| {
                effects
                    .list()
                    .into_iter()
                    .find(|effect| effect.id == shot.bolt.effect())
            })
            .map(|effect| effect.whole);
        let art_level = if hero {
            arts.arts.level_in_play(
                shot.bolt.art(),
                opensacred_rules::arts::Creature {
                    kind: arts.kind,
                    level: health.map_or(1, |health| health.level),
                    player: true,
                },
            )
        } else {
            Some(opensacred_rules::fight::creature_spell_base(
                health.map_or(1, |health| health.level),
            ))
        };
        let level = shot.bolt.level(effect_whole, art_level);
        let Some(spell) = arts
            .tables
            .spells
            .iter()
            .find(|spell| spell.id == shot.bolt.spell())
        else {
            warn!("bolts: no record {} of the first table", shot.bolt.spell());
            continue;
        };
        // The railgun's by the spells' multipliers, the BFG's by the weapons' (`0x4D2310`).
        let multipliers = combat.map_or([1.0; 4], |combat| {
            if shot.bolt.spells() {
                combat.spells
            } else {
                combat.multipliers
            }
        });
        // A creature's through its spells' factor at the effect's level (`0x56A800`).
        let factor = match (hero, &rules) {
            (false, Some(rules)) => rules
                .0
                .creature_spell_damage(u32::try_from(level).unwrap_or(1)),
            _ => 1.0,
        };
        let damages = bolt_damages_by(spell, level, multipliers, factor);
        let direction = (shot.toward - at.translation)
            .xz()
            .try_normalize()
            .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
        debug!(
            "bolts: {} fires {} {:?} of {damages:?}",
            shot.shooter,
            shot.bolt.count(),
            shot.bolt
        );
        for i in 0..shot.bolt.count() {
            if shot.only.is_some_and(|only| only != i) {
                continue;
            }
            let mut course = Course::of(shot.bolt);
            // The railgun's sound once a shot, with its first bolt (`0x4DDE12`).
            if i > 0 {
                course.sounds.start = None;
            }
            launches.write(Launch {
                shooter: shot.shooter,
                direction,
                course,
                damages,
                wait: 0.0,
            });
        }
    }
}

/// Makes the bolt of each launch where its shooter stands, on its level, at its bone or at
/// [`HEIGHT`] ([`leaving`]): the hero's, or a creature's that casts (#1852); its system's start's
/// sound at it, where it has one.
fn launch(
    mut commands: Commands,
    mut launches: MessageReader<Launch>,
    heights: Res<Heights>,
    shooters: Query<(&Transform, Option<&Body>, Option<&InTheWay>)>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    for launched in launches.read() {
        let Ok((at, body, way)) = shooters.get(launched.shooter) else {
            continue;
        };
        let level = match (body, way) {
            (Some(body), _) => body.level(),
            (None, Some(way)) => way.level,
            (None, None) => None,
        };
        let system = look_of(launched.course.look);
        let trail = trail_of(launched.course.look);
        let splinters = launched.course.look == SPLINTERS_LOOK;
        // Every course's look is drawn as its own; a look of none makes no bolt.
        let own =
            system.is_some() || trail.is_some() || splinters || launched.course.look == BUBBLE_LOOK;
        if !own {
            continue;
        }
        let (start, level_at) = leaving(
            launched.shooter,
            at.translation,
            launched.course.look,
            (&children, &bones, &worn),
        );
        debug!(
            "bolts: {:?} of {} leaves at {start}, its shooter at {}",
            system, launched.shooter, at.translation
        );
        let mut bolt = commands.spawn((
            Transform::from_translation(start),
            if launched.wait > 0.0 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            Flying {
                course: launched.course,
                shooter: launched.shooter,
                direction: launched.direction.normalize_or(Vec2::Y),
                level,
                damages: launched.damages,
                wait: launched.wait,
                flown: 0.0,
                cooldown: 0.0,
                kind: system,
                level_at,
            },
            // Made at its shooter's place on the shooter's floor (`0x5FBA40`).
            crate::buildings::OnLayer {
                of: None,
                layered: crate::buildings::layer_at(&heights, at.translation, level),
            },
            DespawnOnExit(AppState::InGame),
        ));
        if launched.course.bursts.is_some() {
            bolt.insert(Bubble {
                hero: body.is_some(),
                direction: launched.direction,
                seconds: launched.course.life,
                stand: None,
            });
        }
        // Its look, its trail and its loop while it flies (`crate::hums`).
        dress(
            &mut bolt,
            launched.course,
            launched.direction,
            body.is_some(),
        );
        // The railgun's once a shot, with its first bolt (`0x4DDE12` after `0x4DDD2A`'s object).
        if let Some(start) = launched.course.sounds.start
            && launched.wait <= 0.0
        {
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(start),
                at: Some(bolt.id()),
                rate: (0.5, crate::sfx::Roll::None),
            });
        }
    }
}

/// Flies each bolt a frame on (`0x5A6680`) and hits what it comes on (`0x5AB490`, `0x5ABD80`),
/// telling its look of its end (`bolt_looks::Ended`); one whose shooter is gone from the world
/// ends at once ([`fight::caster_here`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    (
        mut hits,
        ranks,
        (mut sounds, mut points),
        mut ends,
        mut pops,
        experience,
        (holdings, mut dice, rules, minds),
    ): (
        MessageWriter<fight::Hit>,
        Query<&fight::Ranked>,
        (
            MessageWriter<crate::sfx::Play>,
            MessageWriter<crate::sfx::PlayAt>,
        ),
        MessageWriter<crate::bolt_looks::Ended>,
        MessageReader<Pops>,
        Option<Res<fight::Experience>>,
        (
            Query<(
                Option<&fight::Base>,
                Option<&fight::Holding>,
                Option<&fight::Combat>,
            )>,
            ResMut<Dice>,
            Option<Res<fight::Rules>>,
            Query<(&ai::Mind, &Transform), Without<Flying>>,
        ),
    ),
    mut flying: Query<(
        Entity,
        &mut Flying,
        &mut Transform,
        &mut Visibility,
        Option<&mut crate::buildings::OnLayer>,
        Option<&mut Bubble>,
    )>,
    (shooters, heroes, children, bones, worn, mut wards): (
        Query<&Transform, (With<Body>, Without<Flying>)>,
        Query<(Entity, &Transform, &Body, &Health), (Without<Flying>, Without<Dies>)>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
        fight::Wards,
    ),
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Flying>, Without<Dies>),
    >,
) {
    let dt = time.delta_secs();
    let popped: Vec<Entity> = pops.read().map(|pops| pops.0).collect();
    for (entity, mut bolt, mut transform, mut visibility, on, mut bubble) in &mut flying {
        // A bolt that waits leaves its shooter's place as its time comes.
        if bolt.wait > 0.0 {
            bolt.wait -= dt;
            if let Ok(shooter) = shooters.get(bolt.shooter) {
                let (start, level_at) = leaving(
                    bolt.shooter,
                    shooter.translation,
                    bolt.course.look,
                    (&children, &bones, &worn),
                );
                transform.translation = start;
                bolt.level_at = level_at;
            }
            if bolt.wait <= 0.0 {
                *visibility = Visibility::Inherited;
            }
            continue;
        }
        if !fight::caster_here((
            shooters.contains(bolt.shooter),
            minds.get(bolt.shooter).ok().map(|(mind, _)| &mind.thinks),
        )) {
            debug!(
                "bolts: {entity}'s shooter {} is gone, and it ends",
                bolt.shooter
            );
            ends.write(crate::bolt_looks::Ended {
                bolt: entity,
                at: transform.translation,
                hit: None,
                timed: false,
                at_once: true,
            });
            commands.entity(entity).despawn();
            continue;
        }
        let course = bolt.course;
        // A bubble that stands, where a cell stopped it or an arrow burst it, moves no more.
        let stands = bubble.as_ref().and_then(|bubble| bubble.stand);
        let speed = if stands.is_some() {
            0.0
        } else {
            flight::bolt_speed(course.speed, course.slows, bolt.flown)
                * flight::scale(iso::fx_frame(), iso::spot(bolt.direction))
        };
        let before = bolt.flown;
        bolt.flown += dt;
        let step = bolt.direction * speed * dt;
        let ground = transform.translation.xz() + step;
        let cell = paths::cell_of(ground.x, ground.y);
        // A step outside the loaded sectors leaves it where it was, to strike and test its cell
        // there and end at once (`0x5AA42C`, `0x5AA463`).
        let outside = !heights.holds(cell);
        let (ground, cell) = if outside {
            let here = transform.translation.xz();
            (here, paths::cell_of(here.x, here.y))
        } else {
            (ground, cell)
        };
        let standing = heights.standing(ground.x, ground.y, bolt.level);
        // A fireball or the Daemon's bolt under the ground ends at once, after its strike
        // (`+0x74`'s bit `0x1`).
        let under = bolt.kind.is_some_and(ends_underground)
            && bolt
                .level_at
                .zip(standing)
                .is_some_and(|(flies, ground)| flies < ground);
        // Its shooter's foes: the hero's the creatures hostile to the hero, a creature's (#1852)
        // the hero and its followers among them (`0x5AB490`).
        let (by, flies_on) = (bolt.shooter, bolt.level);
        let foes = |reach: f32, at: Vec2| {
            let shooter = (
                by,
                shooters.contains(by),
                minds.get(by).ok().map(|(mind, _)| mind),
            );
            fight::object_foes(
                shooter,
                heroes
                    .iter()
                    .map(|(hero, place, body, health)| (hero, place.translation, body, health)),
                creatures
                    .iter()
                    .map(|(target, place, way, mind, health, size)| {
                        (target, place.translation, way, mind, health, size)
                    }),
                flies_on,
            )
            .into_iter()
            .filter(|&(_, place, size)| (place - at).length() < reach + size)
            .map(|(target, ..)| target)
            .collect::<Vec<Entity>>()
        };
        // Its time is out, or the time it flies on past it.
        let timed = match past(course.look) {
            Past::None => bolt.flown >= course.life,
            Past::For(more) => bolt.flown >= course.life + more,
            Past::Update => before >= course.life,
        };
        // A bubble that an arrow comes on bursts where it is, striking about it at its factor,
        // and stands there while its glows live; one burst already bursts no more.
        if popped.contains(&entity)
            && let Some(bubble) = bubble.as_deref_mut()
            && !bubble.stand.is_some_and(|stand| stand.burst)
        {
            debug!("bolts: {entity} of {} bursts", bolt.shooter);
            if let Some((reach, factor)) = course.bursts {
                for target in foes(reach, transform.translation.xz()) {
                    debug!("bolts: {entity} bursts on {target}");
                    hits.write(fight::Hit {
                        attacker: bolt.shooter,
                        target,
                        share: 1.0,
                        ranged: false,
                        art: None,
                        fixed: Some(bolt.damages.map(|d| (d * factor).trunc())),
                        kind: fight::Kind::Plain,
                        word: fight::Word::None,
                        ward: true,
                        object: true,
                        weapon: None,
                    });
                }
            }
            bubble.stand = Some(Stand {
                burst: true,
                left: particles::BUBBLE_GLOWS_LIVE,
            });
        }
        if !outside {
            let height = bolt
                .level_at
                .unwrap_or_else(|| standing.unwrap_or(transform.translation.y - HEIGHT) + HEIGHT);
            transform.translation = Vec3::new(ground.x, height, ground.y);
            // Off the building's cells it comes onto the ground's layer for good.
            if let Some(mut on) = on {
                let layered = crate::buildings::moved(&heights, on.layered, ground.x, ground.y);
                if on.layered != layered {
                    on.layered = layered;
                }
            }
        }
        bolt.cooldown = (bolt.cooldown - dt).max(0.0);
        // It strikes at its new place before its cell, its time or the ground can end it, so that
        // its last step strikes too (`0x5AB490` before `0x5A6AB9` and its system's run; docs/re/
        // effects.md, "Their flight").
        let hit = 'strike: {
            if bolt.cooldown > 0.0 {
                break 'strike None;
            }
            // Its shooter's foes on its level, alive, nearer than the two sizes.
            let mut struck = foes(course.reach, ground);
            if struck.is_empty() {
                break 'strike None;
            }
            if course.strikes == Strikes::First {
                struck.truncate(1);
            }
            // Its system's hit's sound, at the creature it hits first, the bolt going in this frame.
            if let Some(hit) = course.sounds.hit {
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(hit),
                    at: struck.first().copied(),
                    rate: (0.5, crate::sfx::Roll::None),
                });
            }
            // The whirlwind's knockback first, on each of no big type below its level that turns
            // it not aside by a test of its own, before the strike's (`0x5AD135`, `0x561860`):
            // a creature's whirlwind's on the hero too, below it by the hero's level (#2901), which
            // holds it 3 s before the strike after it is resolved, so that the hold makes that
            // strike's blow 0 (`0x5AD30D` before `0x5AD3A6`; `0x56E38D`; docs/re/ai.md, "A
            // whirlwind's bolts", #4152): the strikes of this frame's bolts are resolved at the next
            // frame's (`fight::resolve` before `Step::Npcs`), the hold in place. Its sender is the
            // bolt's caster (`+0x54`, `0x5AD27A`), so that the struck slide away from the caster's
            // place, dying or not, along the bolts' way (`0x594D12`; #3305).
            if let Some((left, below)) = course.knocks {
                for &target in &struck {
                    if heroes.contains(target) {
                        let level = experience
                            .as_deref()
                            .map_or(1, |experience| experience.level);
                        if !opensacred_rules::spells::whirlwind_knocks_back(
                            below, level, false, false,
                        ) {
                            continue;
                        }
                        // Turned aside, the spellproof's shares the strike's damages and its
                        // object flashes, as at the strike's own test.
                        if let Some(turned) = wards.turned_aside(bolt.shooter, target) {
                            fight::turned_by(&mut commands, target, turned, Some(bolt.damages));
                            continue;
                        }
                        // Its set 55 or its stonewall refuses it, its slide going on as it was
                        // (`knock_down::refuses`).
                        let params = rules
                            .as_deref()
                            .map_or(opensacred_rules::fight::RARE, |rules| {
                                rules.rare(opensacred_rules::fight::STONEWALL)
                            });
                        let refused = holdings.get(target).is_ok_and(|(base, holding, combat)| {
                            let attributes = combat.map_or([0.0; 6], |combat| combat.attributes);
                            crate::knock_down::refuses(
                                base.map_or(0, |base| base.id),
                                holding,
                                (attributes, params),
                                &mut dice.0,
                            )
                        });
                        if refused {
                            debug!("bolts: the hero's set refuses {entity}'s knock-back");
                        } else {
                            debug!("bolts: {entity} knocks the hero back {left:.0}");
                            crate::knock_down::hold(&mut commands, target, bolt.shooter, left);
                        }
                        continue;
                    }
                    let boss = ranks
                        .get(target)
                        .is_ok_and(|rank| rank.0 == fight::Rank::Boss);
                    let Ok((_, _, _, mind, ..)) = creatures.get(target) else {
                        continue;
                    };
                    if !opensacred_rules::spells::whirlwind_knocks_back(
                        below, mind.level, boss, mind.big,
                    ) {
                        continue;
                    }
                    if let Some(turned) = wards.turned_aside(bolt.shooter, target) {
                        fight::turned_by(&mut commands, target, turned, Some(bolt.damages));
                        continue;
                    }
                    debug!("bolts: {entity} knocks {target} back {left:.0}");
                    commands.entity(target).queue(crate::making::stop).insert(
                        crate::making::Knocked {
                            by: bolt.shooter,
                            left,
                            held: 0.0,
                            throw: None,
                            unheld: false,
                        },
                    );
                }
            }
            for &target in &struck {
                debug!(
                    "bolts: {entity} of {} hits {target} for {:?}",
                    bolt.shooter, bolt.damages
                );
                hits.write(fight::Hit {
                    attacker: bolt.shooter,
                    target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(bolt.damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: warded(course.look),
                    object: true,
                    weapon: None,
                });
            }
            match course.strikes {
                Strikes::Passing | Strikes::FirstContact => bolt.cooldown = course.beat,
                Strikes::Nothing => {}
                Strikes::All | Strikes::First => break 'strike struck.first().copied(),
            }
            None
        };
        // A hit ends it as a hit, under the ground too (`+0x74`'s 2 over its 1).
        if hit.is_some() {
            ends.write(crate::bolt_looks::Ended {
                bolt: entity,
                at: transform.translation,
                hit,
                timed: false,
                at_once: false,
            });
            commands.entity(entity).despawn();
            continue;
        }
        // A bubble that stands ends with its glows or its bush, its time and its cell aside; its
        // seconds count from the frame after its burst or its stop.
        if let Some(bubble) = bubble.as_deref_mut()
            && let Some(stand) = bubble.stand
        {
            let left = stand.left - if stands.is_some() { dt } else { 0.0 };
            if left > 0.0 {
                bubble.stand = Some(Stand { left, ..stand });
            } else {
                debug!("bolts: {entity}, standing, ends");
                ends.write(crate::bolt_looks::Ended {
                    bolt: entity,
                    at: transform.translation,
                    hit: None,
                    timed: false,
                    at_once: false,
                });
                commands.entity(entity).despawn();
            }
            continue;
        }
        let stopped = !heights.flies_through(cell, bolt.level);
        let gone = under || outside;
        // A bubble that a cell stops stands there as its bush shrinks away (`+0x74`'s bit `0x2`).
        if stopped
            && !timed
            && !gone
            && let Some(bubble) = bubble.as_deref_mut()
        {
            debug!("bolts: a cell stops {entity}, which stands as it shrinks");
            bubble.stand = Some(Stand {
                burst: false,
                left: particles::bubble_shrinks_for(bolt.flown, bubble.seconds),
            });
            continue;
        }
        if stopped || (timed && !gone) {
            debug!(
                "bolts: {entity} of {} ends at {:.0},{:.0}",
                bolt.shooter, ground.x, ground.y
            );
            // A cell that stops it plays its hit's sound where it stops, as a hit does; its time
            // out plays none.
            if let Some(hit) = course.sounds.hit.filter(|_| !timed) {
                points.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(hit),
                    point: transform.translation,
                    rate: (0.5, crate::sfx::Roll::None),
                    factor: 1.0,
                });
            }
            ends.write(crate::bolt_looks::Ended {
                bolt: entity,
                at: transform.translation,
                hit: None,
                timed,
                at_once: false,
            });
            commands.entity(entity).despawn();
        } else if gone {
            debug!(
                "bolts: {entity} goes under the ground or out of the loaded sectors and ends, at \
                 {:?} over {standing:?}",
                bolt.level_at
            );
            ends.write(crate::bolt_looks::Ended {
                bolt: entity,
                at: transform.translation,
                hit: None,
                timed: false,
                at_once: true,
            });
            commands.entity(entity).despawn();
        }
    }
}

/// The bolts' systems, after which their looks follow them (`bolt_looks`).
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Flown;

/// The dice of the hero's refusal of a whirlwind's knock-back (`0x55D260`'s `rand`, #3437).
#[derive(Resource)]
struct Dice(opensacred_rules::spawning::Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x3437))
    }
}

/// The bolts.
pub struct BoltsPlugin;

impl Plugin for BoltsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .add_message::<Fire>()
            .add_message::<Launch>()
            .add_message::<Pops>()
            .add_systems(
                Update,
                (fire, launch, fly)
                    .chain()
                    .after(Step::Models)
                    .in_set(Playing)
                    .in_set(Flown),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bolts_leave_from_their_systems_bones() {
        use crate::bolt_looks::Kind;
        assert_eq!(bone_of(0), Some(&["Bip01 R Hand"][..]));
        assert_eq!(bone_of(2), Some(&["Bip01 R Hand"][..]));
        assert_eq!(bone_of(3), Some(&["Bip01 L Hand"][..]));
        assert_eq!(bone_of(1), Some(&["weapon_fx01"][..]));
        assert_eq!(bone_of(WHIRLWIND_LOOK), Some(&["__Root"][..]));
        assert_eq!(bone_of(FIRE_BOLT_LOOK), Some(&["Bip01 L Hand"][..]));
        assert_eq!(bone_of(SPLINTERS_LOOK), Some(&["Bip01 L Hand"][..]));
        assert_eq!(bone_of(BUBBLE_LOOK), Some(&["Bip01 R Hand"][..]));
        assert_eq!(bone_of(8), None);
        // The flag 0x01: the fireball's and the Daemon's end under the ground.
        assert!(ends_underground(Kind::Fireball) && ends_underground(Kind::Emperor));
        assert!(!ends_underground(Kind::Railgun) && !ends_underground(Kind::Bfg));
    }

    /// A world of one bolt of `course`, `flown` seconds on, over a row of the one cell `ground`,
    /// flown a frame in which no time passes, so that it tests the cell it stands in; the hero
    /// shoots it.
    fn flown_once(ground: u8, course: Course, flown: f32) -> World {
        flown_by(ground, course, flown, |world| {
            world.spawn((Transform::default(), Body::standing())).id()
        })
    }

    /// [`flown_once`], of the shooter that `shooter` makes.
    fn flown_by(
        ground: u8,
        course: Course,
        flown: f32,
        shooter: impl FnOnce(&mut World) -> Entity,
    ) -> World {
        stepped(
            &[ground],
            lookless(course),
            (flown, 0.0),
            Vec2::X,
            shooter,
            |_| {},
        )
    }

    /// `course` of no look of its own, so that its bolt takes no system's.
    fn lookless(course: Course) -> Course {
        Course {
            look: usize::MAX,
            ..course
        }
    }

    /// A world of one bolt of `course` and its look at the centre of the cell (0, 0), `flown.0`
    /// seconds on, over the row of the cells `grounds`, flown a frame of `flown.1` seconds along
    /// `direction` after `more` adds to the world; the shooter is `shooter`'s.
    fn stepped(
        grounds: &[u8],
        course: Course,
        (flown, dt): (f32, f32),
        direction: Vec2,
        shooter: impl FnOnce(&mut World) -> Entity,
        more: impl FnOnce(&mut World),
    ) -> World {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Heights::row(grounds));
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(dt));
        world.insert_resource(time);
        world.init_resource::<Dice>();
        world.init_resource::<Messages<fight::Hit>>();
        world.init_resource::<Messages<crate::sfx::Play>>();
        world.init_resource::<Messages<crate::sfx::PlayAt>>();
        world.init_resource::<Messages<crate::bolt_looks::Ended>>();
        world.init_resource::<Messages<Pops>>();
        let shooter = shooter(&mut world);
        let centre = paths::centre((0, 0));
        again(
            &mut world,
            vec![SavedBolt {
                course,
                shooter,
                hero: true,
                direction,
                level: None,
                damages: [0.0, 0.0, 40.0, 0.0],
                wait: 0.0,
                flown,
                cooldown: 0.0,
                level_at: None,
                bubble: None,
                at: Vec3::new(centre.x, 0.0, centre.y),
                trail: None,
                splinters: None,
                bubble_look: None,
            }],
        );
        more(&mut world);
        world.run_system_once(fly).expect("the bolts fly");
        world
    }

    #[test]
    fn a_bolts_last_step_strikes_before_its_cell_its_time_or_the_sectors_end_it() {
        // docs/re/effects.md, "Their flight": the step gathers and strikes at its new place
        // (`0x5AB490`) before the cell's test (`0x5A6AB9`) and its system's run, which ends it
        // by its time; a step out of the loaded sectors strikes where it was and ends it at once
        // (`0x5AA463`).
        let course = Course::fire_bolt();
        let dt = 0.2;
        let centre = paths::centre((0, 0));
        let step = flight::bolt_speed(course.speed, course.slows, 0.0)
            * flight::scale(iso::fx_frame(), iso::spot(Vec2::X))
            * dt;
        let ahead = centre + Vec2::X * step;
        assert_eq!(
            paths::cell_of(ahead.x, ahead.y),
            (1, 0),
            "a step into the next cell"
        );
        let stops = [0x40, 0x46, 0x46];
        let grass = [0x40, 0x40, 0x40];
        for (grounds, flown, direction, foe, at, at_once) in [
            (&stops, 0.0, Vec2::X, Some(ahead), ahead, false),
            (
                &grass,
                course.life - dt / 2.0,
                Vec2::X,
                Some(ahead),
                ahead,
                false,
            ),
            (&grass, 0.0, -Vec2::X, Some(centre), centre, false),
            (&stops, 0.0, Vec2::X, None, ahead, false),
            (&grass, course.life - dt / 2.0, Vec2::X, None, ahead, false),
            (&grass, 0.0, -Vec2::X, None, centre, true),
        ] {
            let case = format!("{grounds:x?}, {flown} s, {direction}, the foe at {foe:?}");
            let mut world = stepped(
                grounds,
                lookless(course),
                (flown, dt),
                direction,
                |world| world.spawn((Transform::default(), Body::standing())).id(),
                |world| {
                    if let Some(at) = foe {
                        world.spawn(foe_at(Vec3::new(at.x, 0.0, at.y)));
                    }
                },
            );
            assert_eq!(world.query::<&Flying>().iter(&world).count(), 0, "{case}");
            let hits = world
                .resource::<Messages<fight::Hit>>()
                .iter_current_update_messages()
                .count();
            assert_eq!(hits, usize::from(foe.is_some()), "{case}");
            let ended: Vec<(Vec2, bool, bool)> = world
                .resource::<Messages<crate::bolt_looks::Ended>>()
                .iter_current_update_messages()
                .map(|ended| (ended.at.xz(), ended.hit.is_some(), ended.at_once))
                .collect();
            assert_eq!(ended.len(), 1, "{case}");
            let (place, hit, once) = ended[0];
            assert!(place.distance(at) < 1e-3, "{case}: ends at {place}");
            assert_eq!((hit, once), (foe.is_some(), at_once), "{case}");
        }
    }

    #[test]
    fn a_bfg_strikes_what_it_touches_once_a_second_as_it_flies_on() {
        // docs/re/effects.md, "The BFG (875)": its own cooldown of 1 s (`0x5AC485`, `0x5AC4B1`),
        // a strike at each update where it is over and the gathering found a foe, flying on.
        let course = Course {
            speed: 0.0,
            ..Course::of(Bolt::Bfg)
        };
        assert_eq!(course.strikes, Strikes::Passing);
        let centre = paths::centre((0, 0));
        let mut world = stepped(
            &[0x40, 0x40, 0x40],
            lookless(course),
            (0.0, 0.25),
            Vec2::X,
            |world| world.spawn((Transform::default(), Body::standing())).id(),
            |world| {
                world.spawn(foe_at(Vec3::new(centre.x, 0.0, centre.y)));
            },
        );
        let hits = |world: &World| {
            world
                .resource::<Messages<fight::Hit>>()
                .iter_current_update_messages()
                .count()
        };
        assert_eq!(hits(&world), 1);
        // Three frames under its cooldown, then a strike at the fourth, 1 s on.
        let mut counts = Vec::new();
        for _ in 0..8 {
            use bevy::ecs::system::RunSystemOnce;
            world.run_system_once(fly).expect("the bolts fly");
            counts.push(hits(&world));
        }
        assert_eq!(counts, [1, 1, 1, 2, 2, 2, 2, 3]);
        assert_eq!(world.query::<&Flying>().iter(&world).count(), 1);
    }

    #[test]
    fn the_whirlwind_and_the_emperor_fly_on_past_their_time_and_the_splinters_one_update() {
        // docs/re/effects.md, "Their flight": their systems' runs at their time's end clear no
        // flag, so that they fly, gather and strike on.
        let dt = 1.0 / 60.0;
        let grass = [0x40, 0x40, 0x40];
        let centre = paths::centre((0, 0));
        let hero = |world: &mut World| world.spawn((Transform::default(), Body::standing())).id();
        // Flown a frame from `flown` seconds, a foe ahead or none: whether it still flies, the
        // hits, and its end's (hit, timed).
        let run = |course: Course, flown: f32, foe: bool| {
            let step = flight::bolt_speed(course.speed, course.slows, flown)
                * flight::scale(iso::fx_frame(), iso::spot(Vec2::X))
                * dt;
            let ahead = centre + Vec2::X * step;
            let mut world = stepped(&grass, course, (flown, dt), Vec2::X, hero, |world| {
                if foe {
                    world.spawn(foe_at(Vec3::new(ahead.x, 0.0, ahead.y)));
                }
            });
            let flies = world.query::<&Flying>().iter(&world).count() == 1;
            let hits = world
                .resource::<Messages<fight::Hit>>()
                .iter_current_update_messages()
                .count();
            let ended = world
                .resource::<Messages<crate::bolt_looks::Ended>>()
                .iter_current_update_messages()
                .map(|ended| (ended.hit.is_some(), ended.timed))
                .next();
            (flies, hits, ended)
        };
        let whirlwind = Course::passing(opensacred_rules::spells::WHIRLWIND_COURSE, WHIRLWIND_LOOK);
        let emperor = Course::emperor();
        assert_eq!(past(whirlwind.look), Past::For(particles::WINDSTRIKE_LIVES));
        assert_eq!(past(emperor.look), Past::For(particles::EMPEROR_RAYS_LIVE));
        assert_eq!(past(Course::fire_bolt().look), Past::None);
        for (course, more) in [
            (whirlwind, particles::WINDSTRIKE_LIVES),
            (emperor, particles::EMPEROR_RAYS_LIVE),
        ] {
            let life = course.life;
            assert_eq!(run(course, life, false), (true, 0, None), "{course:?}");
            assert_eq!(
                run(course, life + more - 1.5 * dt, false),
                (true, 0, None),
                "{course:?}"
            );
            assert_eq!(
                run(course, life + more - dt / 2.0, false),
                (false, 0, Some((false, true))),
                "{course:?}"
            );
        }
        // Past its time the whirlwind strikes and flies on, the emperor strikes and flares.
        assert_eq!(run(whirlwind, whirlwind.life + 0.2, true), (true, 1, None));
        assert_eq!(
            run(emperor, emperor.life + 0.05, true),
            (false, 1, Some((true, false)))
        );
        // The splinters fly one update past their time, and end at the next.
        let splinters = Course::passing(opensacred_rules::spells::SPLINTERS_COURSE, SPLINTERS_LOOK);
        assert_eq!(past(splinters.look), Past::Update);
        let life = splinters.life;
        assert_eq!(run(splinters, life - dt / 2.0, false), (true, 0, None));
        assert_eq!(
            run(splinters, life + dt / 2.0, true),
            (false, 1, Some((false, true)))
        );
        // The fire bolt's time's update is its last.
        let fire = Course::fire_bolt();
        assert_eq!(
            run(fire, fire.life - dt / 2.0, false),
            (false, 0, Some((false, true)))
        );
    }

    #[test]
    fn a_bubble_stopped_by_a_cell_or_burst_by_an_arrow_stands_and_strikes_on_its_beat_to_its_end() {
        // docs/re/effects.md, "The bubble": at the speed 0 where a cell stopped it or an arrow
        // burst it, it gathers at every update and strikes every 0.5 s, its beat carried on,
        // until its bush shrinks away or its glows die.
        use bevy::ecs::system::RunSystemOnce;
        let course = Course {
            beat: opensacred_rules::spells::BUBBLE_BEAT,
            bursts: Some(opensacred_rules::spells::BURST),
            ..lookless(Course::passing(
                opensacred_rules::spells::BUBBLE_COURSE,
                BUBBLE_LOOK,
            ))
        };
        let dt = 0.25;
        let centre = paths::centre((0, 0));
        let ahead = centre
            + Vec2::X
                * flight::bolt_speed(course.speed, 0.0, 0.0)
                * flight::scale(iso::fx_frame(), iso::spot(Vec2::X))
                * dt;
        assert_eq!(paths::cell_of(ahead.x, ahead.y), (1, 0));
        let hero = |world: &mut World| world.spawn((Transform::default(), Body::standing())).id();
        // A bubble 3 s on, its foe where its step takes it, an arrow's burst or none; the frames
        // it stands and the hits after each.
        let run = |grounds: &[u8], pops: bool| {
            let mut world = stepped(grounds, course, (3.0, dt), Vec2::X, hero, |world| {
                let bolt = world
                    .query_filtered::<Entity, With<Flying>>()
                    .single(world)
                    .unwrap();
                world.entity_mut(bolt).insert(Bubble {
                    hero: true,
                    direction: Vec2::X,
                    seconds: course.life,
                    stand: None,
                });
                world.spawn(foe_at(Vec3::new(ahead.x, 0.0, ahead.y)));
                if pops {
                    world.resource_mut::<Messages<Pops>>().write(Pops(bolt));
                }
            });
            let hits = |world: &World| {
                world
                    .resource::<Messages<fight::Hit>>()
                    .iter_current_update_messages()
                    .count()
            };
            let mut counts = vec![hits(&world)];
            let at = world
                .query::<(&Flying, &Transform)>()
                .single(&world)
                .unwrap()
                .1
                .translation;
            assert!(at.xz().distance(ahead) < 1e-3);
            while world.query::<&Flying>().iter(&world).count() == 1 && counts.len() < 20 {
                // It stands where it stopped or burst; the arrow's message, which each run reads
                // anew, bursts it no more.
                let (_, now) = world
                    .query::<(&Flying, &Transform)>()
                    .single(&world)
                    .unwrap();
                assert_eq!(now.translation, at);
                world.run_system_once(fly).expect("the bolts fly");
                counts.push(hits(&world));
            }
            counts
        };
        // Stopped at its share 1: it shrinks away in half a second, striking once more.
        assert_eq!(run(&[0x40, 0x46, 0x46], false), [1, 1, 2]);
        // Burst: its burst's strike and its own, then one every 0.5 s while its glows live.
        assert_eq!(run(&[0x40, 0x40, 0x40], true), [2, 2, 3, 3, 4, 4, 5, 5]);
    }

    #[test]
    fn the_whirlwinds_knock_asks_its_targets_ward_by_a_test_of_its_own() {
        // docs/re/arts.md, "The Mage's other spells": the whirlwind's object knocks its target
        // back only where `0x561860` turns the spell not aside (`0x5AD27A`–`0x5AD30D`), and its
        // strike asks it again (`0x5AD31F`): a foe of a magic defence far above its caster's
        // level is not knocked, and the strike goes to it all the same, to be resolved.
        let course = Course {
            speed: 0.0,
            knocks: Some((60.0, 100.0)),
            ..Course::passing(opensacred_rules::spells::WHIRLWIND_COURSE, WHIRLWIND_LOOK)
        };
        let centre = paths::centre((0, 0));
        let knocked = |ward: i16| {
            let mut world = stepped(
                &[0x40, 0x40, 0x40],
                lookless(course),
                (0.0, 0.25),
                Vec2::X,
                |world| world.spawn((Transform::default(), Body::standing())).id(),
                |world| {
                    world.insert_resource(fight::Dice::fixed());
                    let mut item = opensacred_rules::fight::ItemValues::default();
                    item.bonuses[0] = opensacred_rules::fight::Bonus {
                        condition: 0,
                        effect: opensacred_rules::fight::MAGIC_DEFENCE,
                        value: ward,
                    };
                    world.spawn((
                        foe_at(Vec3::new(centre.x, 0.0, centre.y)),
                        crate::npcs::Arms::wearing_values(item),
                    ));
                },
            );
            let knocked = world
                .query::<&crate::making::Knocked>()
                .iter(&world)
                .count();
            let hits: Vec<bool> = world
                .resource::<Messages<fight::Hit>>()
                .iter_current_update_messages()
                .map(|hit| hit.ward)
                .collect();
            (knocked, hits)
        };
        assert_eq!(knocked(0), (1, vec![true]));
        assert_eq!(knocked(30_000), (0, vec![true]));
    }

    /// A creature hostile to the hero at `at`, alive, on the ground.
    fn foe_at(at: Vec3) -> impl Bundle {
        let mut mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [10.0, 20.0], (76, 2));
        mind.side = 2;
        (
            Transform::from_translation(at),
            InTheWay {
                stands: opensacred_rules::ways::InTheWay {
                    stops: true,
                    hostile: true,
                    creature: true,
                },
                level: None,
            },
            mind,
            Health {
                current: 50,
                most: 50,
                level: 1,
            },
        )
    }

    #[test]
    fn a_bolt_ends_at_a_stair_and_a_teleport_and_flies_on_over_water() {
        // `0x5A6680` (docs/re/arts.md, "The flight"): a bolt ends at a cell of the kinds 3 and 5
        // to 10 (`0x636D70`) or one that `0x636D20` refuses; water, which an arrow flies over,
        // it passes.
        for (ground, ends) in [
            (0x46, true),
            (0x43, true),
            (0x41, true),
            (0x42, false),
            (0x40, false),
        ] {
            let mut world = flown_once(ground, Course::emperor(), 0.0);
            let flying = world.query::<&Flying>().iter(&world).count();
            assert_eq!(flying == 0, ends, "the ground {ground:#x}");
        }
    }

    #[test]
    fn a_bolt_ends_as_its_place_lies_outside_the_3_x_3_about_the_hero() {
        // docs/re/effects.md, "The set-up: one system per type": a bolt, of no persistent type
        // and following nothing, is destroyed by its sector's exit or the next tick there.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = flown_once(0x40, Course::emperor(), 0.0);
        let mut bolts = world.query_filtered::<Entity, With<Flying>>();
        let bolt = bolts.single(&world).expect("one bolt");
        assert!(world.get::<crate::sectors::EndsIdle>(bolt).is_some());
        // Its shooter, the hero, a sector away, it flies on; two sectors away, it ends.
        let size = crate::iso::CELL * opensacred_data::world::SIDE as f32;
        let hero = world
            .query_filtered::<Entity, With<Body>>()
            .single(&world)
            .expect("the hero");
        for (x, stands) in [(1.5, true), (2.5, false)] {
            world
                .entity_mut(hero)
                .insert(Transform::from_xyz(x * size, 0.0, 0.5 * size));
            world.run_system_once(crate::sectors::end_idle).unwrap();
            assert_eq!(world.get_entity(bolt).is_ok(), stands, "{x}");
        }
    }

    #[test]
    fn a_bolt_ends_at_once_with_its_shooter_gone_and_flies_on_with_its_creature_there() {
        // docs/re/arts.md, "The objects' systems": the gathering of its targets ends its system
        // at once where its caster's stamp differs (`0x5AB4ED`–`0x5AB508`).
        let mind = || {
            ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (312, 10),
            )
        };
        let mut world = flown_by(0x40, Course::emperor(), 0.0, |world| {
            world.spawn((Transform::default(), mind())).id()
        });
        assert_eq!(world.query::<&Flying>().iter(&world).count(), 1);
        let mut world = flown_by(0x40, Course::emperor(), 0.0, |world| {
            let gone = world.spawn((Transform::default(), mind())).id();
            world.despawn(gone);
            gone
        });
        assert_eq!(world.query::<&Flying>().iter(&world).count(), 0);
        let ended: Vec<(bool, bool)> = world
            .resource::<Messages<crate::bolt_looks::Ended>>()
            .iter_current_update_messages()
            .map(|ended| (ended.at_once, ended.hit.is_some()))
            .collect();
        assert_eq!(ended, vec![(true, false)]);
    }

    #[test]
    fn a_fireball_stopped_by_a_cell_sounds_its_hit_and_one_timed_out_nothing() {
        // docs/re/effects.md, "The fireball (778)": `MAGE_FEUERBALL_HIT` at its hit or a cell that
        // stops it, none at its time's end.
        let fireball = Course::fireball(1, true);
        for (ground, flown, sounds) in [
            (0x46, 0.0, vec![2001]),
            (0x40, fireball.life, vec![]),
            (0x46, fireball.life, vec![]),
        ] {
            let mut world = flown_once(ground, fireball, flown);
            assert_eq!(
                world.query::<&Flying>().iter(&world).count(),
                0,
                "the ground {ground:#x}, {flown} s"
            );
            let played: Vec<u32> = world
                .resource::<Messages<crate::sfx::PlayAt>>()
                .iter_current_update_messages()
                .map(|play| match play.sound {
                    crate::sfx::Of::Id(id) => id,
                    crate::sfx::Of::Profile(..) => 0,
                })
                .collect();
            assert_eq!(played, sounds, "the ground {ground:#x}, {flown} s");
        }
    }

    #[test]
    fn a_load_drops_an_older_saves_bolt_at_the_hand_and_has_its_bfg_strike_once_a_beat() {
        let mut world = World::new();
        let shooter = world.spawn_empty().id();
        // Of no look of their own, so that they take no system's.
        let saved = |strikes| SavedBolt {
            course: Course {
                strikes,
                look: usize::MAX,
                ..Course::emperor()
            },
            shooter,
            hero: true,
            direction: Vec2::X,
            level: None,
            damages: [0.0, 0.0, 40.0, 0.0],
            wait: 0.0,
            flown: 0.0,
            cooldown: 0.0,
            level_at: None,
            bubble: None,
            at: Vec3::ZERO,
            trail: None,
            splinters: None,
            bubble_look: None,
        };
        again(
            &mut world,
            vec![
                saved(Strikes::Nothing),
                saved(Strikes::First),
                saved(Strikes::FirstContact),
            ],
        );
        let mut strikes: Vec<Strikes> = world
            .query::<&Flying>()
            .iter(&world)
            .map(|bolt| bolt.course.strikes)
            .collect();
        strikes.sort_by_key(|strikes| *strikes == Strikes::Passing);
        assert_eq!(strikes, [Strikes::First, Strikes::Passing]);
    }

    #[test]
    fn seraphim_bolts_take_art_level_for_801_and_effect_or_art_level_for_875() {
        // docs/re/arts.md, "The Seraphim's bolts" (#5374): 801 takes the Seraphim's level in play
        // of 1019 whatever her effect 17's whole value (and a creature's `level / 5 + 1`); 875
        // takes effect 16's whole value when >= 2, else her level in play of 1018.
        let mut railgun = opensacred_data::tables::Spell {
            id: 51,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            launch: 0,
            regeneration: [0; 2],
            effects: [[0; 2]; 13],
            values: [[0; 2]; 3],
            caps: [0; 3],
            element: 0,
            classes: 0,
            flags: 0,
        };
        railgun.effects[0] = [5, 3];
        railgun.effects[2] = [6, 4];
        let mut bfg = opensacred_data::tables::Spell {
            id: 8,
            ..railgun.clone()
        };
        bfg.effects[0] = [30, 20];
        bfg.effects[2] = [0, 0];
        let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![railgun, bfg],
            weapon_arts: Vec::new(),
        });
        let entry = |id: u16, level: u8| opensacred_data::heroes::HeroArt {
            table: 2,
            id,
            level,
            bonus: 0,
            flags: 0,
            time: 10.0,
            factor: 1.0,
            remaining: 0.0,
        };
        let mut hero_arts = crate::arts::HeroArts::new_game(
            &crate::tables::Tables::new(std::path::Path::new("no assets")),
            1,
            &[entry(1018, 3), entry(1019, 4)],
            Vec::new(),
            None,
        );
        hero_arts.tables = tables;
        let run = |bolt: Bolt, whole: i32, hero: bool, creature_level: u32| -> [f32; 4] {
            let mut app = App::new();
            app.insert_resource(hero_arts.clone())
                .add_message::<Fire>()
                .add_message::<Launch>()
                .add_systems(Update, fire);
            let mut effects = Effects::default();
            effects.add(
                opensacred_rules::fight::Effect {
                    id: bolt.effect(),
                    whole,
                    value: 0.0,
                    art: u32::from(bolt.art()),
                    level: 0,
                },
                30.0,
            );
            let health = Health {
                current: 100,
                most: 100,
                level: creature_level,
            };
            let shooter = if hero {
                app.world_mut()
                    .spawn((Transform::default(), Body::standing(), effects, health))
                    .id()
            } else {
                app.world_mut()
                    .spawn((Transform::default(), effects, health))
                    .id()
            };
            app.world_mut().write_message(Fire {
                shooter,
                toward: Vec3::X * 100.0,
                bolt,
                only: Some(0),
            });
            app.update();
            app.world()
                .resource::<Messages<Launch>>()
                .iter_current_update_messages()
                .next()
                .expect("launch written")
                .damages
        };
        // 801 by hero with 1019 at level 4 takes level 4 (5+12=17, 6+16=22), ignoring whole 9.
        assert_eq!(run(Bolt::Railgun, 9, true, 1), [17.0, 0.0, 22.0, 0.0]);
        // 801 by creature at level 15 takes 15/5 + 1 = 4 (5+12=17, 6+16=22).
        assert_eq!(run(Bolt::Railgun, 9, false, 15), [17.0, 0.0, 22.0, 0.0]);
        // 875 with effect 16 whole 1 (< 2) and 1018 at level 3 takes level 3 (30+60=90).
        assert_eq!(run(Bolt::Bfg, 1, true, 1), [90.0, 0.0, 0.0, 0.0]);
        // 875 with effect 16 whole 5 (>= 2) takes level 5 (30+100=130).
        assert_eq!(run(Bolt::Bfg, 5, true, 1), [130.0, 0.0, 0.0, 0.0]);
    }
}
