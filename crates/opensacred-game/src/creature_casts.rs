//! The creatures' casts (docs/re/ai.md, "The creatures' spells"; #1852): a caster's decision in
//! its melee (`ai`, `opensacred_rules::minds::Mind::cast`) orders a cast, whose clip of its spell
//! and type (`opensacred_rules::casts::clip`) plays at the creature's speed, and whose spell acts
//! at its share of the clip (`npcs::ClipActs`), at the level a creature makes a spell it lacks
//! (`fight::Rules::creature_spell_level`), its damage times `MagieAll`'s factor
//! (`fight::Rules::creature_spell_damage`), and whose clip's end gives the creature its melee
//! again from its start (`opensacred_rules::minds::Mind::cast_ends`). The game follows the mark
//! 1's spells as the hero's make them, striking the hero: the magic skeletons' fireball and the
//! mummies' whirlwind (`bolts`), the mummy 03's lightning and the orc shaman's meteors (`spells`),
//! and their flesh to stone, which holds the hero (`hero_held`); the dragons' meteors; the big
//! demons' eye lasers and their homing fire ([`HomingFire`]), whose records of no damage land the
//! demon's own strike (`fight::resolve`); the mark 8's magicians' spells: theirs of the hero's
//! and the mark 1's, the plant cage, which holds the hero, the fire bolt and the goblin mages' ball
//! ([`Ball`]), the purgatory, the bubble and the thorns, and their heals and shields of their
//! friends; the black magicians' raising of a dead monster, Anducar's demon's rings of flames
//! ([`Flame`]) and the terror sprinter mage's aura ([`SprintersAura`]); the casters of marks of
//! their own: the ice elf's holy light and holy shield, the ice druid's blades of light, the god's
//! child's chain lightning, leaping as the hero's (`spells::chain_lightning`, #2900), Anducar's
//! guard's homing fire and the demon prince's fan of flames;
//! the magicians' summon ([`Summoning`], #1869); and the pseudo-spells of what a creature makes of
//! its own: the medium spider's shot (#2067), the dragons' breath of fire (`dragon_fires`), the
//! giant spider's, the crab queen's and the flowers' spit (`spits`), the flowers' leap (#2231) and
//! the lich's and the animated conjurer's traps (#2731).
//!
//! A script's `Attack` of a spell's art orders a cast too ([`ScriptCast`], #1871), and the dryad
//! druid sets its thorns after its blink ([`DruidThorns`], #1883).

use bevy::prelude::*;
use opensacred_rules::arts::bolt_damages_by;
use opensacred_rules::particles::{GoblinLanding, SpikesKind};
use opensacred_rules::{casts, spells};

use crate::ai::Mind;
use crate::crowd::InTheWay;
use crate::frame::Playing;
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::{ClipActs, Dies, ScriptClip};
use crate::terrain::{Heights, Level};

/// The spells of the casts that the game follows: the mark 1's, the magicians', the creatures'
/// own and their pseudo-spells (the shot, the spit, the leap, the traps, the dragons' fire, the
/// ghoul's fireball); among them every spell that the fills' `MakeGroup` and the scripts'
/// `CreateNPC` give a magician of the mark 8 (docs/re/ai.md, "The creatures' spells").
const FOLLOWED: [u16; 36] = [
    casts::SPIDER_SHOT,
    casts::GHOUL_FIREBALL,
    casts::SPIT,
    casts::FLOWER_LEAP,
    casts::VENOM,
    casts::BOMB,
    casts::DRAGON_FIRE,
    casts::HOLY_LIGHT,
    casts::BLADES,
    casts::HOLY_SHIELD,
    casts::CHAIN,
    casts::GUARDS_FIRE,
    casts::FAN_OF_FLAMES,
    casts::RAISING,
    casts::RINGS,
    casts::SPRINTERS_AURA,
    casts::HEAL,
    casts::FIRE_SKIN,
    casts::STONE_SKIN,
    spells::PURGATORY,
    spells::BUBBLE,
    spells::THORNS,
    spells::FIREBALL,
    spells::WHIRLWIND,
    spells::LIGHTNING,
    spells::METEORS,
    spells::STONE,
    casts::SUMMON,
    casts::EYE_LASERS,
    casts::DEMON_FIRE,
    spells::SPLINTERS,
    casts::CAGE,
    FIRE_BOLT,
    BALL,
    spells::TELEPORT,
    spells::SPIRAL,
];

/// The creatures' own fire bolt (52) and the goblin mages' ball (53).
const FIRE_BOLT: u16 = 52;
const BALL: u16 = 53;

/// Whether the game follows a creature's cast of the spell `spell`: a spell that no creature of
/// the data casts is not, its caster standing facing its target (`ai`).
pub fn follows(spell: u16) -> bool {
    FOLLOWED.contains(&spell)
}

/// Whether a creature of type `creature` is a caster whose spell the game follows: of the mark 1,
/// a dragon, a big demon (#1853), a magician of the mark 8 (#1854), a caster of a mark of its
/// own (#1855) or one that makes its own as it comes on (`casts::coming_on`).
pub fn casts(creature: u32) -> bool {
    casts::coming_on(creature).is_some()
        || casts::own_mark(creature).is_some()
        || casts::dragon(creature)
        || casts::big_demon(creature)
        || casts::mark_8(creature)
        || casts::mark_1(creature).is_some_and(|(spell, _)| FOLLOWED.contains(&spell))
}

/// A big demon's eyes' bones, whence its lasers leave (`0x527392`, `0x52741C`), and their height
/// over its feet in the models' frame on a model without them (**estimate**).
const EYES: [&[&str]; 2] = [&["Left_EyeBone_FX"], &["Right_EyeBone_FX"]];
const EYES_HIGH: f32 = 165.0;

/// Whether a big demon's lasers from its eyes at `eyes` reach the target's place `to`: either
/// beam's line, each tested from its own eye in the cells that `passes` takes (`0x527392`,
/// `0x604030`).
fn lasers_reach(
    eyes: impl IntoIterator<Item = Vec3>,
    to: Vec3,
    passes: impl Fn(crate::paths::Cell) -> bool,
) -> bool {
    eyes.into_iter()
        .any(|eye| crate::paths::laser_reaches(eye, to, &passes))
}

/// A homing fire of a creature (the big demons' `FX_DAEMONFIRE`, 910, of the spell 50, and
/// Anducar's guard's, of 70; docs/re/arts.md, "The creatures' own spells"): held at its caster
/// for its charge, then flying at [`casts::HOMING_SPEED`] toward its target's neck in the effects'
/// frame, turning by at most [`casts::HOMING_TURN`] radians a second, for [`casts::HOMING_FLIGHT`] seconds; at its first
/// contact with the hero, on its level and within its size and the hero's, it bursts and strikes
/// it once with its damages. The big demons' flies too
/// (docs/decisions/arts.md, "Big demons' fire flies to its target").
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HomingFire {
    /// Its caster, at whose hand it charges.
    #[serde(with = "crate::names::required")]
    caster: Entity,
    /// The creature it homes on.
    #[serde(with = "crate::names::required")]
    target: Entity,
    /// Its charge's seconds left.
    charge: f32,
    /// Its flight's seconds left.
    left: f32,
    /// Its heading's part along the ground, a unit.
    direction: Vec2,
    /// Its heading's rise, the world heading's upward part, which its flight keeps from one move
    /// to the next as the original's keeps its heading in three dimensions (`0x5A7DBF` to
    /// `0x5A853E`; docs/re/effects.md, "The homing fires"); 0 in a save made before it was kept.
    #[serde(default)]
    rise: f32,
    /// Its size, within which and the hero's it strikes.
    size: f32,
    damages: [f32; 4],
    level: Level,
}

impl HomingFire {
    /// Its heading in the world, a unit: its part along the ground and its rise.
    fn heading(&self) -> Vec3 {
        let rise = self.rise.clamp(-1.0, 1.0);
        let along = self.direction.normalize_or(Vec2::X) * (1.0 - rise * rise).sqrt();
        Vec3::new(along.x, rise, along.y)
    }

    /// Keeps the heading `heading` of the world for its next move: its part along the ground,
    /// the one before where it points straight up or down, and its rise.
    fn keep(&mut self, heading: Vec3) {
        let heading = heading.normalize_or(self.heading());
        self.direction = heading.xz().normalize_or(self.direction);
        self.rise = heading.y;
    }
}

/// A creature's cast's object as a save keeps it (#3769), as the original's save keeps its FX
/// object: its state, its references by their names, its place, and what its look is made of
/// (a homing fire's kind, a flame's spikes and whether it shows yet, a ball's variant); a load
/// makes it again there, its look anew, and leaves out one whose caster it finds not. A
/// summoning's sign and the terror sprinters' aura's look are left to their looks.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SavedCastObject {
    HomingFire {
        fire: HomingFire,
        at: Vec3,
        kind: Option<opensacred_rules::particles::HomingKind>,
        /// Its flames as they were (#3779).
        look: Option<crate::homing_fires::SavedLook>,
    },
    Flame {
        flame: Flame,
        at: Vec3,
        shows: bool,
        spikes: Option<crate::spikes::Raise>,
        /// Its spikes' look as it was (#3776).
        raised: Option<opensacred_rules::particles::Spikes>,
    },
    Summoning {
        summoning: Summoning,
        at: Vec3,
    },
    SprintersAura {
        aura: SprintersAura,
        at: Vec3,
    },
    Ball {
        ball: Ball,
        at: Vec3,
        thrown: Option<u16>,
        /// Its look as it was (#3779).
        look: Option<crate::trap_balls::SavedLook>,
    },
}

impl bevy::ecs::entity::MapEntities for SavedCastObject {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        match self {
            Self::HomingFire { fire, .. } => {
                fire.caster = mapper.get_mapped(fire.caster);
                fire.target = mapper.get_mapped(fire.target);
            }
            Self::Flame { flame, .. } => flame.caster = mapper.get_mapped(flame.caster),
            Self::Summoning { summoning, .. } => {
                summoning.caster = mapper.get_mapped(summoning.caster);
            }
            Self::SprintersAura { aura, .. } => aura.mage = mapper.get_mapped(aura.mage),
            Self::Ball { ball, .. } => ball.caster = mapper.get_mapped(ball.caster),
        }
    }
}

impl SavedCastObject {
    /// Its caster, whom the load must find.
    fn caster(&self) -> Entity {
        match self {
            Self::HomingFire { fire, .. } => fire.caster,
            Self::Flame { flame, .. } => flame.caster,
            Self::Summoning { summoning, .. } => summoning.caster,
            Self::SprintersAura { aura, .. } => aura.mage,
            Self::Ball { ball, .. } => ball.caster,
        }
    }
}

/// The creatures' casts' objects in `world` as a save keeps them (#3769).
pub(crate) fn saved_objects(world: &mut World) -> Vec<SavedCastObject> {
    let mut objects = Vec::new();
    let mut fires = world.query::<(
        Entity,
        &HomingFire,
        &Transform,
        Option<&crate::homing_fires::Flames>,
    )>();
    objects.extend(fires.iter(world).map(|(entity, fire, at, flames)| {
        SavedCastObject::HomingFire {
            fire: fire.clone(),
            at: at.translation,
            kind: flames.map(|flames| flames.0),
            look: crate::homing_fires::saved_look(world, entity),
        }
    }));
    let mut flames = world.query::<(
        &Flame,
        &Transform,
        Option<&Visibility>,
        Option<&crate::spikes::Raise>,
    )>();
    objects.extend(
        flames
            .iter(world)
            .map(|(flame, at, shown, spikes)| SavedCastObject::Flame {
                flame: flame.clone(),
                at: at.translation,
                shows: shown.is_some_and(|shown| *shown != Visibility::Hidden),
                spikes: spikes.copied(),
                raised: spikes.and_then(|spikes| crate::spikes::saved_spikes(world, spikes.ground)),
            }),
    );
    let mut summonings = world.query::<(&Summoning, &Transform)>();
    objects.extend(
        summonings
            .iter(world)
            .map(|(summoning, at)| SavedCastObject::Summoning {
                summoning: *summoning,
                at: at.translation,
            }),
    );
    let mut auras = world.query::<(&SprintersAura, &Transform)>();
    objects.extend(
        auras
            .iter(world)
            .map(|(aura, at)| SavedCastObject::SprintersAura {
                aura: aura.clone(),
                at: at.translation,
            }),
    );
    let mut balls = world.query::<(
        Entity,
        &Ball,
        &Transform,
        Option<&crate::trap_balls::Thrown>,
    )>();
    objects.extend(
        balls
            .iter(world)
            .map(|(entity, ball, at, thrown)| SavedCastObject::Ball {
                ball: ball.clone(),
                at: at.translation,
                thrown: thrown.map(|thrown| thrown.0),
                look: crate::trap_balls::saved_look(world, entity),
            }),
    );
    objects
}

/// Makes a loaded save's casts' objects again where they were (#3769), each going on as it
/// went, its look anew.
pub(crate) fn objects_again(world: &mut World, objects: Vec<SavedCastObject>) {
    for object in objects {
        if crate::names::found(Some(object.caster())).is_none() {
            continue;
        }
        let gone = DespawnOnExit(AppState::InGame);
        match object {
            SavedCastObject::HomingFire {
                fire,
                at,
                kind,
                look,
            } => {
                let mut made = world.spawn((
                    fire,
                    Transform::from_translation(at),
                    Visibility::Inherited,
                    gone,
                ));
                if let Some(kind) = kind {
                    made.insert(crate::homing_fires::Flames(kind));
                }
                if let Some(look) = look {
                    made.insert(crate::fx::Resumes(look));
                }
            }
            SavedCastObject::Flame {
                flame,
                at,
                shows,
                spikes,
                raised,
            } => {
                let mut made = world.spawn((
                    flame,
                    Transform::from_translation(at),
                    if shows {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                    gone,
                ));
                if let Some(spikes) = spikes {
                    made.insert(spikes);
                }
                if let Some(raised) = raised {
                    made.insert(crate::fx::Resumes(raised));
                }
            }
            SavedCastObject::Summoning { summoning, at } => {
                world.spawn((summoning, Transform::from_translation(at), gone));
            }
            SavedCastObject::SprintersAura { aura, at } => {
                world.spawn((aura, Transform::from_translation(at), gone));
            }
            SavedCastObject::Ball {
                ball,
                at,
                thrown,
                look,
            } => {
                let mut made = world.spawn((
                    ball,
                    Transform::from_translation(at),
                    Visibility::Inherited,
                    gone,
                ));
                if let Some(thrown) = thrown {
                    made.insert(crate::trap_balls::Thrown(thrown));
                }
                if let Some(look) = look {
                    made.insert(crate::fx::Resumes(look));
                }
            }
        }
    }
}

/// A creature's cast in course, until its clip ends: its spell and its variant, its target and
/// the target's place as the cast was ordered, and whether its clip has begun.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Casting {
    spell: u16,
    variant: u8,
    #[serde(with = "crate::names::required")]
    target: Entity,
    point: Vec3,
    begun: bool,
}

impl bevy::ecs::entity::MapEntities for Casting {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// A creature's cast under way, which a save keeps with its target by its name (#3766), a
/// target that the load finds not none's ([`Entity::PLACEHOLDER`]), as a target gone in play: the
/// cast plays on and ends; its clip, the scripts' clip, plays anew at a load
/// ([`crate::npcs::SavedScriptClip`]).
impl crate::doings::Saves for Casting {
    type Saved = Casting;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(self.clone())
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl Casting {
    pub fn new(spell: u16, variant: u8, target: Entity, point: Vec3) -> Self {
        Self {
            spell,
            variant,
            target,
            point,
            begun: false,
        }
    }
}

/// A cast that a script's `Attack` of a spell's art orders, at once or at its turn (the event
/// `0x105`; #1871): its spell, its target (`Entity::PLACEHOLDER` for a place) and its target's
/// place as it was ordered, made a [`Casting`] at its target's place as it comes. A save keeps it
/// as a cast at that place (`npcs::SavedQueue`, #2890): the target's entity is the run's own.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScriptCast {
    spell: u16,
    #[serde(skip, default = "at_a_place")]
    target: Entity,
    point: Vec3,
}

/// The target of a cast at a place ([`ScriptCast`]).
fn at_a_place() -> Entity {
    Entity::PLACEHOLDER
}

impl ScriptCast {
    pub fn new(spell: u16, target: Entity, point: Vec3) -> Self {
        Self {
            spell,
            target,
            point,
        }
    }
}

/// The scripts' casts at once by creatures that their runs make, which come in a later frame
/// (#1871): each caster's name, its cast, and how long it still waits.
#[derive(Resource, Default)]
pub struct PendingCasts(Vec<(String, ScriptCast, f32)>);

impl PendingCasts {
    /// Keeps `cast` for the creature of the name `name` until it comes, for [`PENDING`] seconds.
    pub fn wait(&mut self, name: String, cast: ScriptCast) {
        self.0.push((name, cast, PENDING));
    }
}

/// How long a script's cast waits for its caster to come.
const PENDING: f32 = 2.0;

/// Gives each pending cast to its caster once it comes, or drops it after its wait.
fn pending(
    mut commands: Commands,
    time: Res<Time>,
    mut pending: ResMut<PendingCasts>,
    named: Query<(Entity, &crate::npcs::ScriptName), Without<Dies>>,
) {
    if pending.0.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    pending.0.retain_mut(|(name, cast, left)| {
        if let Some((caster, _)) = named.iter().find(|(_, named)| named.0 == *name) {
            debug!("creature_casts: {caster}, {name}, comes for its script's cast");
            commands.entity(caster).insert(*cast);
            return false;
        }
        *left -= dt;
        *left > 0.0
    });
}

/// Makes each script's cast a [`Casting`] at its target's place, or at its point where the target
/// is gone or a place.
fn ordered(
    mut commands: Commands,
    casts: Query<(Entity, &ScriptCast), Without<Casting>>,
    places: Query<&GlobalTransform>,
) {
    for (entity, cast) in &casts {
        let point = places
            .get(cast.target)
            .map_or(cast.point, GlobalTransform::translation);
        debug!(
            "creature_casts: {entity} casts {} at {} by a script",
            cast.spell, cast.target
        );
        commands
            .entity(entity)
            .remove::<ScriptCast>()
            .insert(Casting::new(cast.spell, 0, cast.target, point));
    }
}

/// How far a flower leaps at most, the eiterblume's and the spinneling's panther's leap
/// (`0x509F0F`): its reach at the creature's level of the art, by the art's record where the
/// tables hold it.
fn flower_reach(
    arts: Option<&crate::arts::HeroArts>,
    rules: &crate::fight::Rules,
    (level, rank): (u32, Option<&crate::fight::Ranked>),
) -> u32 {
    let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
    let level = rules.0.creature_spell_level(level, rank);
    arts.and_then(|arts| {
        arts.tables
            .weapon_arts
            .iter()
            .find(|art| art.id == casts::FLOWER_LEAP)
    })
    .map_or(400 + 50 * level, |record| {
        opensacred_rules::arts::panther_reach(record, level)
    })
}

/// Begins each cast's clip: its slot by spell and type, its spell acting at the spell's share
/// (`0x521D60`); a flower's leap's at the panther's rate by its reach (`0x50A02D`); a trap's
/// its model's (`casts::trap_clip`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn begin(
    mut commands: Commands,
    mut casting: Query<
        (
            Entity,
            &mut Casting,
            &Mind,
            Option<&crate::fight::Combat>,
            Option<&crate::fight::Ranked>,
            Option<&crate::npcs::Npc>,
        ),
        Without<Dies>,
    >,
    (arts, rules, npcs): (
        Option<Res<crate::arts::HeroArts>>,
        Res<crate::fight::Rules>,
        Option<Res<crate::npcs::Npcs>>,
    ),
    mut sights: MessageWriter<crate::cast_sights::CreatureCast>,
) {
    for (entity, mut cast, mind, combat, rank, npc) in &mut casting {
        if cast.begun {
            continue;
        }
        cast.begun = true;
        if casts::throws_trap(cast.spell) {
            // A trap thrown as the Dark Elf's executor throws it: its clip once at the rate 1.0,
            // the ball as its share passes (`0x50A0FA`, `0x509987`, #2731).
            let slot = casts::trap_clip(|slot| {
                npc.zip(npcs.as_deref())
                    .is_some_and(|(npc, npcs)| npcs.has_slot(npc, slot))
            });
            debug!(
                "creature_casts: {entity} throws the trap {} by its clip {slot}",
                cast.spell
            );
            commands
                .entity(entity)
                .insert(ScriptClip::thrown(slot, casts::TRAP_THROWN));
            continue;
        }
        let slot = casts::clip(cast.spell, mind.creature, casts::dragon(mind.creature));
        // Its cast's sights in its hands (`0x51E110`; `cast_sights`), on its clip's rate.
        sights.write(crate::cast_sights::CreatureCast {
            caster: entity,
            spell: cast.spell,
            rate: opensacred_rules::arts::cast_rate(
                combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast),
            ),
        });
        let played = acts_after(cast.spell, mind.creature);
        debug!(
            "creature_casts: {entity} casts {} (variant {}) by its clip {slot}",
            cast.spell, cast.variant
        );
        let clip = if cast.spell == casts::FLOWER_LEAP {
            // The flowers' clip 144 at the panther's rate by its reach, as the hero's 182
            // (`0x509FF5`, `0x50A02D`; #3160).
            let reach = flower_reach(arts.as_deref(), &rules, (mind.level, rank));
            ScriptClip::leap(slot, opensacred_rules::arts::panther_rate(reach), played)
        } else {
            ScriptClip::casting(slot, played)
        };
        commands.entity(entity).insert(clip);
    }
}

/// The share of its cast's clip played at which a creature of the type `creature` makes its
/// spell `spell` act: a spell once the share left falls below the spell's (`0x51D150`,
/// `0x521D60`; [`spells::share`]), at the clip's end for one of no share; the spider's shot, the
/// fire ghoul's fireball and the dragon's breath as the clip starts (`0x4E3464`); the giant
/// spider's and the crab queen's spit at its share (`0x4E4CF0`'s sub-state 5); the flowers' leap
/// once the share left falls below 0.7 (`0x507DC9`).
fn acts_after(spell: u16, creature: u32) -> f32 {
    match spell {
        casts::SPIDER_SHOT | casts::DRAGON_FIRE | casts::GHOUL_FIREBALL => 0.0,
        casts::SPIT => casts::spit_at(creature),
        casts::FLOWER_LEAP => 1.0 - opensacred_rules::arts::PANTHER_LEAPS,
        _ => spells::share(spell).map_or(1.0, |left| 1.0 - left),
    }
}

/// Makes each cast's spell act once its clip passes its share, at the creature's spell's level,
/// its damage `MagieAll`'s share of the hero's, as the hero's spell acts (`spells`): the
/// fireball a bolt toward its target's place, the whirlwind a fan of bolts along the line to it,
/// the lightning a strike on its target, the meteors a hail about its target's place as the cast
/// was ordered, the stone the effect 15 on the hero for 3 s, as a creature casts it (`0x52494F`,
/// `0x5B5CC8`), refused on a hero that an effect of the stone holds already (`0x582B00`), or on the
/// creature that the hero's set 52 turned it onto (#3437), which it stuns as long; and each
/// other spell that the game follows as its arm tells. The act clears the caster's `+0x200` bit
/// `0x10` (`opensacred_rules::minds::Mind::cast_acts`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn act(
    mut commands: Commands,
    mut acting: Query<
        (
            Entity,
            &Casting,
            &Transform,
            (&mut Mind, &InTheWay),
            Option<&crate::fight::Ranked>,
            (Option<&crate::fight::Combat>, Option<&crate::npcs::Arms>),
            Option<&ScriptClip>,
        ),
        With<ClipActs>,
    >,
    places: Query<&GlobalTransform>,
    (held, children, bones, worn): (
        Query<Option<&crate::effects::Effects>>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (heights, mut weather, mut sounds, animations): (
        Res<Heights>,
        Option<ResMut<crate::weather::Weather>>,
        MessageWriter<crate::sfx::Play>,
        Res<Assets<AnimationClip>>,
    ),
    (arts, rules, mut dice): (
        Option<Res<crate::arts::HeroArts>>,
        Res<crate::fight::Rules>,
        ResMut<crate::spells::Dice>,
    ),
    (mut launches, mut hits, mut healths, mut points, mut spat, mut small_fires): (
        MessageWriter<crate::bolts::Launch>,
        MessageWriter<crate::fight::Hit>,
        Query<&mut crate::fight::Health>,
        MessageWriter<crate::sfx::PlayAt>,
        MessageWriter<crate::spits::Spat>,
        MessageWriter<crate::fx::SmallFire>,
    ),
) {
    for (entity, cast, at, (mut mind, way), rank, (combat, arms), clip) in &mut acting {
        commands.entity(entity).remove::<ClipActs>();
        mind.thinks.cast_acts();
        if cast.spell == casts::FLOWER_LEAP {
            // The flowers' panther's leap (`0x506770` at `0x507DC9`; #2231): to the target's
            // place, held to its reach at the creature's level of the art, where it may stand,
            // three times as high as the hero's, in half its clip's time at its rate by the
            // reach (#3160); its sound.
            let here = at.translation;
            let toward = places
                .get(cast.target)
                .map_or(cast.point, GlobalTransform::translation);
            let reach = flower_reach(arts.as_deref(), &rules, (mind.level, rank));
            let [x, z] = opensacred_rules::arts::panther_point(
                here.xz().into(),
                toward.xz().into(),
                reach,
                false,
            );
            let to = Vec3::new(x, here.y, z);
            if !heights.walkable_on(crate::paths::cell_of(to.x, to.z), way.level) {
                debug!("creature_casts: {entity} may not stand at its leap's point");
                continue;
            }
            let seconds = clip
                .and_then(|clip| clip.length(&animations))
                .unwrap_or(1.0)
                / opensacred_rules::arts::panther_rate(reach);
            let distance = (to - here).xz().length();
            commands.entity(entity).insert(crate::making::Leap {
                from: here,
                to,
                time: seconds * opensacred_rules::arts::PANTHER_FLIGHT,
                flown: 0.0,
                peak: opensacred_rules::arts::jump_height(distance, 0.5)
                    * casts::FLOWER_LEAP_HIGHER,
                stops: opensacred_rules::arts::flight_stops(mind.thinks.creature),
            });
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(casts::FLOWER_LEAP_SOUND),
                at: Some(entity),
                rate: (0.5, crate::sfx::Roll::None),
            });
            info!("creature_casts: {entity} leaps {distance:.0} to {to}");
            continue;
        }
        if casts::throws_trap(cast.spell) {
            // The lich's venom or the animated conjurer's explosive charge (#2731): its ball from
            // its right hand (the bone 2, `0x5A55B2`) to the hero's place at the order, at the
            // creature's level of a spell, its strikes through its spells' factor (`0x5ABD80`).
            let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
            let level = rules.0.creature_spell_level(mind.level, rank);
            let factor = rules.0.creature_spell_damage(level);
            let multipliers = combat
                .map_or([1.0; 4], |combat| combat.spells)
                .map(|multiplier| scaled(multiplier, factor));
            let from = crate::making::bone(entity, &[BALL_HAND], &children, (&bones, &worn))
                .unwrap_or(at.translation + Vec3::Y * crate::bolts::HEIGHT);
            // Its strikes' factor by its skills and its third attribute, with no points spent
            // (`0x5AC6E9`).
            let skills = arms.map(|arms| arms.skills(mind.level)).unwrap_or_default();
            let trap = rules.0.trap_factor(
                &skills,
                (combat.map_or(0.0, |combat| combat.attributes[2]), 0),
            );
            crate::spells::throw_trap(
                &mut commands,
                entity,
                (cast.spell, level),
                (multipliers, trap),
                (from, cast.point, way.level),
            );
            info!(
                "creature_casts: {entity} throws the trap {} at {}",
                cast.spell, cast.point
            );
            continue;
        }
        if cast.spell == casts::SPIT {
            // The giant spider's and the crab queen's spit (`0x4E5A2A`; `spits`), and the flowers',
            // which their own mark's decision sends the same way (#2226).
            spat.write(crate::spits::Spat {
                spitter: entity,
                target: cast.target,
            });
            continue;
        }
        if cast.spell == casts::SPIDER_SHOT {
            // The spider's shot (`0x4E369E`): the railgun's bolt from it toward its target, its
            // own strike (no record), and its sound in four cases of five.
            let here = at.translation;
            let toward = places
                .get(cast.target)
                .map_or(cast.point, GlobalTransform::translation);
            let direction = (toward - here)
                .xz()
                .try_normalize()
                .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
            launches.write(crate::bolts::Launch {
                shooter: entity,
                direction,
                course: crate::bolts::Course::of(opensacred_rules::arts::Bolt::Railgun),
                damages: [0.0; 4],
                wait: 0.0,
            });
            if let Some(sound) = casts::spider_shot_sound(dice.0.below(5)) {
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(sound),
                    at: Some(entity),
                    rate: (0.5, crate::sfx::Roll::None),
                });
            }
            info!("creature_casts: {entity} shoots a railgun's bolt at {toward}");
            commands.entity(entity).insert(ShotHeld::default());
            continue;
        }
        if cast.spell == casts::DRAGON_FIRE {
            // The dragon's breath of fire (`0x4E3B30`) at its head, of its type's variant.
            let variant = opensacred_rules::particles::dragon_fire_variant(mind.creature);
            crate::dragon_fires::breathe(
                &mut commands,
                &mut sounds,
                (entity, at.translation),
                variant,
            );
            info!("creature_casts: {entity} breathes fire");
            continue;
        }
        // The fire ghoul's fireball strikes as the spell's (`0x5ABD80`'s hit `0x5AC015`).
        let spell = if cast.spell == casts::GHOUL_FIREBALL {
            spells::FIREBALL
        } else {
            cast.spell
        };
        let Some(record) = arts
            .as_ref()
            .and_then(|arts| arts.tables.spells.iter().find(|s| s.id == spell))
        else {
            continue;
        };
        let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
        // The fire ghoul's fireball at a fifth of its level, none below 5 (`0x4E3A84`, #3262).
        let level = if cast.spell == casts::GHOUL_FIREBALL {
            let Some(level) = casts::ghoul_fireball_level(mind.level) else {
                continue;
            };
            level
        } else {
            rules.0.creature_spell_level(mind.level, rank)
        };
        let factor = rules.0.creature_spell_damage(level);
        let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
        let damages = bolt_damages_by(
            record,
            i32::try_from(level).unwrap_or(1),
            multipliers,
            factor,
        );
        let here = at.translation;
        let target = places.get(cast.target).map(GlobalTransform::translation);
        let toward = target.unwrap_or(cast.point);
        let line = (toward - here).xz();
        let direction = line
            .try_normalize()
            .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
        info!(
            "creature_casts: {entity} casts {} at {toward} with {damages:?}",
            cast.spell
        );
        match spell {
            spells::FIREBALL => {
                launches.write(crate::bolts::Launch {
                    shooter: entity,
                    direction,
                    course: crate::bolts::Course::fireball(level, false),
                    damages,
                    wait: 0.0,
                });
            }
            spells::WHIRLWIND | spells::SPLINTERS => {
                // The hero's fan (`0x524EA2`, `0x5258B5`), the whirlwind's knocking the hero back
                // at each strike as its own knock the creatures (`0x5AD135`, #2901).
                let course = if cast.spell == spells::WHIRLWIND {
                    crate::bolts::Course {
                        knocks: Some(spells::whirlwind_knocks(record, level, mind.level)),
                        ..crate::bolts::Course::passing(spells::WHIRLWIND_COURSE, 4)
                    }
                } else {
                    crate::bolts::Course::passing(spells::SPLINTERS_COURSE, 5)
                };
                let distance = crate::spells::in_frame(line).length();
                for angle in spells::fan(cast.spell, spells::count(record, level), distance) {
                    launches.write(crate::bolts::Launch {
                        shooter: entity,
                        direction: crate::spells::fanned(direction, angle),
                        course,
                        damages,
                        wait: 0.0,
                    });
                }
            }
            spells::LIGHTNING => {
                let Ok(place) = target else {
                    continue;
                };
                hits.write(crate::fight::Hit {
                    attacker: entity,
                    target: cast.target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(damages),
                    kind: crate::fight::Kind::Plain,
                    word: crate::fight::Word::None,
                    ward: true,
                    object: true,
                });
                crate::lightning_strikes::strike(&mut commands, cast.target, place, false);
            }
            spells::STONE | casts::CAGE => {
                // The stone, or the plant cage about the hero (its objects 849, `0x52494F`): the
                // effect 15 keyed by its spell, refused on a hero held by it already, 3 s as a
                // creature casts it (`0x5B5CC8`).
                let Ok(effects) = held.get(cast.target) else {
                    continue;
                };
                if effects.is_some_and(|effects| effects.holds_any(&[cast.spell])) {
                    continue;
                }
                let seconds =
                    f32::from(u16::try_from(spells::holds(record, level, false)).unwrap_or(3));
                if cast.spell == spells::STONE {
                    let effect = opensacred_rules::fight::Effect {
                        id: spells::HELD,
                        whole: 0,
                        value: 0.0,
                        art: u32::from(cast.spell),
                        level: 0,
                    };
                    commands
                        .entity(cast.target)
                        .entry::<crate::effects::Effects>()
                        .or_default()
                        .and_modify(move |mut effects| effects.add(effect, seconds));
                    // The stone's sight and skin as long (822, `stones`); its effect 15 freezes
                    // the hero (`hero_held`) or a creature that set 52 turned it onto
                    // (`npc_time`) in what it does.
                    crate::stones::stone(&mut commands, cast.target, seconds);
                } else {
                    // The cages about the hero (849, `plant_cages`), or about the creature that
                    // set 52 turned them onto, which hold it as they have grown (#3166).
                    let cages = spells::count(record, level);
                    crate::plant_cages::cage(&mut commands, cast.target, cages, (false, seconds));
                }
            }
            casts::HEAL => {
                // Its friend's health by the record's value 0 at its level (`0x5229EF`; no magic
                // lore for a creature, **hypothesis**).
                let health = spells::healing(record, level, 0.0);
                if let Ok(mut friend) = healths.get_mut(cast.target) {
                    friend.current = friend.current.saturating_add(health).min(friend.most);
                    info!(
                        "creature_casts: {entity} heals {} by {health}, to {}",
                        cast.target, friend.current
                    );
                    crate::healings::heal(&mut commands, cast.target, false);
                    crate::effects::heal_cures(&mut commands, cast.target);
                }
            }
            casts::FIRE_SKIN | casts::STONE_SKIN => {
                let rate = opensacred_rules::arts::cast_rate(
                    combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast),
                );
                crate::spells::skin(
                    &mut commands,
                    (record, level),
                    (entity, cast.target, way.level),
                    rate,
                    damages,
                );
            }
            spells::TELEPORT => {
                // Along the line to its target as far as the spell's value at its level, to the
                // last point where it may stand, as the hero's and a script's (`0x522742`).
                let rate = opensacred_rules::arts::cast_rate(
                    combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast),
                );
                crate::script_attacks::cast_teleport(
                    &mut commands,
                    &heights,
                    entity,
                    (here, toward, way.level),
                    (spells::value(record, 0, level), rate),
                );
            }
            spells::SPIRAL => {
                // Its flames about its place, striking its foes (`spells::spiral_flames`).
                crate::spells::spiral_flames(
                    &mut commands,
                    false,
                    (record, level),
                    (entity, here, way.level),
                    damages,
                );
            }
            spells::PURGATORY => {
                crate::spells::purgatory(
                    &mut commands,
                    false,
                    (record, level),
                    (entity, way.level),
                    cast.point,
                    damages,
                );
            }
            spells::THORNS => {
                crate::spells::thorns(
                    &mut commands,
                    (&mut dice, &heights),
                    &mut points,
                    (record, level),
                    (entity, way.level, false),
                    (toward, crate::spells::THORNS_SCATTER),
                    damages,
                );
            }
            spells::BUBBLE => {
                let mut course = crate::bolts::Course::passing(spells::BUBBLE_COURSE, 6);
                course.beat = spells::BUBBLE_BEAT;
                course.bursts = Some(spells::BURST);
                launches.write(crate::bolts::Launch {
                    shooter: entity,
                    direction,
                    course,
                    damages,
                    wait: 0.0,
                });
            }
            casts::HOLY_LIGHT | casts::BLADES => {
                // About the target's place, or about the caster it follows, striking the hero; the
                // blades' key on their caster for their time (`0x582B00`).
                let follows = (cast.spell == casts::BLADES).then_some(entity);
                crate::spells::strikes_about(
                    &mut commands,
                    (record, level),
                    (entity, follows, way.level),
                    if follows.is_some() { here } else { toward },
                    damages,
                );
                if follows.is_some() {
                    let key = opensacred_rules::fight::Effect {
                        id: spells::BORNE,
                        whole: 0,
                        value: 0.0,
                        art: u32::from(cast.spell),
                        level: 0,
                    };
                    let seconds = f32::from(
                        u16::try_from(spells::value(record, 0, level)).unwrap_or(u16::MAX),
                    );
                    commands
                        .entity(entity)
                        .entry::<crate::effects::Effects>()
                        .or_default()
                        .and_modify(move |mut effects| effects.add(key, seconds));
                }
            }
            casts::HOLY_SHIELD => {
                let (effect, seconds) = spells::holy_shield(record, level);
                crate::shields::show(&mut commands, crate::shields::Kind::Holy, entity, seconds);
                commands
                    .entity(entity)
                    .entry::<crate::effects::Effects>()
                    .or_default()
                    .and_modify(move |mut effects| effects.add(effect, seconds));
            }
            casts::CHAIN => {
                // Its first strike on its target at once where its bolt reaches it, and its leaps
                // on to the creatures hostile to the caster and back to the hero (`0x526CAA`,
                // `0x5B46CA`; #2900, #3158), `min(2 + L, 8)` strikes in all.
                if target.is_err() {
                    continue;
                }
                crate::spells::chain_lightning(
                    &mut commands,
                    (entity, cast.target),
                    spells::value(record, 0, level),
                    damages,
                    way.level,
                );
            }
            casts::GUARDS_FIRE => {
                // The guard's fire charging at its hand, then homing (`0x528E97`), and its sound
                // as it starts (`SOUND_FX_TORCH_HIT01`).
                let mut fire = commands.spawn((
                    HomingFire {
                        caster: entity,
                        target: cast.target,
                        charge: GUARDS_FIRE_CHARGE,
                        left: casts::HOMING_FLIGHT,
                        direction,
                        rise: 0.0,
                        size: GUARDS_FIRE_SIZE,
                        damages,
                        level: way.level,
                    },
                    Transform::from_translation(here + Vec3::Y * crate::bolts::HEIGHT),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
                fire.insert(crate::homing_fires::Flames(
                    opensacred_rules::particles::HomingKind::Guard,
                ));
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(GUARDS_FIRE_SOUND),
                    at: Some(entity),
                    rate: (0.4, crate::sfx::Roll::Share(0.2)),
                });
            }
            casts::FAN_OF_FLAMES => {
                // `FAN_ROWS` rows along the line to the target, widening every `FAN_WIDENS` rows,
                // each flame where it may be walked on, bursting as the wave from the prince comes
                // to it; its strikes of the one kind of the prince's type.
                // Not followed (#5420): the fan's act plays 2095 and 2064.
                let kind = match mind.creature {
                    185 => Some(3),
                    250 => Some(1),
                    251 => Some(2),
                    252 => Some(0),
                    _ => None,
                };
                let damages = kind.map_or(damages, |kind| {
                    let mut one = [0.0; 4];
                    one[kind] = damages[kind];
                    one
                });
                for k in 0..FAN_ROWS {
                    let side = i8::try_from(k / FAN_WIDENS).unwrap_or(0);
                    for j in -side..=side {
                        let turned = Vec2::from_angle(FAN_TURN * f32::from(j)).rotate(direction);
                        let along = f32::from(k) * FAN_STEP;
                        let at = here + Vec3::new(turned.x, 0.0, turned.y) * along;
                        if !heights.walkable_on(crate::paths::cell_of(at.x, at.z), way.level) {
                            continue;
                        }
                        let mut flame = commands.spawn((
                            Flame {
                                caster: entity,
                                wait: along / FAN_WAVE,
                                left: FAN_LIFE,
                                cooldown: 0.0,
                                damages,
                                level: way.level,
                                size: FAN_SIZE,
                                moving_only: false,
                            },
                            Transform::from_translation(at + Vec3::Y * crate::bolts::HEIGHT),
                            Visibility::Hidden,
                            DespawnOnExit(AppState::InGame),
                        ));
                        // Its spikes, the wave from the prince, in his type's glow (`spikes`).
                        flame.insert(crate::spikes::Raise {
                            kind: SpikesKind::Prince,
                            ground: Vec3::new(
                                at.x,
                                heights.standing(at.x, at.z, way.level).unwrap_or(at.y),
                                at.z,
                            ),
                            origin: here,
                            glow: SpikesKind::prince_glow(mind.creature),
                        });
                    }
                }
            }
            casts::SUMMON => {
                // About its target at its own distance from it, the first point a creature may
                // stand on; some 1.5 s later its type's creature stands there (#1869).
                let Ok(place) = target else {
                    continue;
                };
                let distance = (place - here).xz().length().round();
                let start = u16::try_from(dice.0.below(361)).unwrap_or(0);
                let stands = |(x, z): (f32, f32)| {
                    heights.walkable_on(crate::paths::cell_of(x, z), way.level)
                };
                let Some((x, z)) = casts::summon_point((place.x, place.z), distance, start, stands)
                else {
                    debug!("creature_casts: {entity} finds no place to summon at");
                    continue;
                };
                let creature = casts::summoned(mind.creature, dice.0.below(2));
                crate::followers::summoning_sound(&mut commands, Vec3::new(x, here.y, z));
                crate::summon_looks::spawn(&mut commands, Vec3::new(x, here.y, z), entity);
                commands.spawn((
                    Summoning {
                        caster: entity,
                        creature,
                        level: mind.level,
                        side: mind.side,
                        floor: way.level,
                        left: SUMMONS,
                        hired: false,
                    },
                    Transform::from_xyz(x, here.y, z),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            casts::RAISING => {
                // The nearest dead monster of its sector that it may raise stands up whole
                // (`0x523220`; docs/decisions/ai.md, "The raising's nearest dead").
                let caster = mind.creature;
                commands.queue(move |world: &mut World| raise(world, entity, caster, here));
            }
            casts::RINGS => {
                // Its flames about its target's place on the cells that may be walked on, each
                // bursting as the wave from that place comes to it (`0x528B72`).
                let Ok(place) = target else {
                    continue;
                };
                for (radius, count) in casts::RINGS_OF_FLAMES {
                    for k in 0..count {
                        let angle = std::f32::consts::TAU * f32::from(k) / f32::from(count);
                        let at = place + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius;
                        if !heights.walkable_on(crate::paths::cell_of(at.x, at.z), way.level) {
                            continue;
                        }
                        let mut flame = commands.spawn((
                            Flame {
                                caster: entity,
                                wait: radius / casts::FLAMES_WAVE,
                                left: casts::FLAMES_LIFE,
                                cooldown: 0.0,
                                damages,
                                level: way.level,
                                size: casts::FLAMES_SIZE,
                                moving_only: true,
                            },
                            Transform::from_translation(at + Vec3::Y * crate::bolts::HEIGHT),
                            Visibility::Hidden,
                            DespawnOnExit(AppState::InGame),
                        ));
                        // Its spikes, the wave from its target's place, in white (`spikes`).
                        flame.insert(crate::spikes::Raise {
                            kind: SpikesKind::Demon,
                            ground: Vec3::new(
                                at.x,
                                heights.standing(at.x, at.z, way.level).unwrap_or(at.y),
                                at.z,
                            ),
                            origin: place,
                            glow: [1.0; 4],
                        });
                    }
                }
            }
            casts::SPRINTERS_AURA => {
                // The mage's own key for the aura's life, and the aura that spreads to the
                // sprinters about it (`0x7C1390`).
                let effect = opensacred_rules::fight::Effect {
                    id: SPRINTERS_AURA_KEY,
                    whole: 0,
                    value: 0.0,
                    art: u32::from(cast.spell),
                    level: 0,
                };
                commands
                    .entity(entity)
                    .entry::<crate::effects::Effects>()
                    .or_default()
                    .and_modify(move |mut effects| {
                        effects.add(effect, casts::SPRINTERS_AURA_LIFE);
                    });
                let mut given = spells::effects(record, level);
                let seconds = given.first().map_or(
                    f32::from(u16::try_from(spells::value(record, 0, level)).unwrap_or(0)),
                    |&(_, seconds)| seconds,
                );
                given.push((
                    opensacred_rules::fight::Effect {
                        id: SPRINTERS_DAMAGE,
                        whole: 0,
                        value: SPRINTERS_DAMAGE_VALUE,
                        art: u32::from(cast.spell),
                        level: 0,
                    },
                    seconds,
                ));
                commands.spawn((
                    SprintersAura {
                        mage: entity,
                        left: casts::SPRINTERS_AURA_LIFE,
                        cooldown: 0.0,
                        given,
                    },
                    Transform::from_translation(here),
                    DespawnOnExit(AppState::InGame),
                ));
                crate::terror_sprinters::show(
                    &mut commands,
                    crate::terror_sprinters::Aura {
                        bearer: entity,
                        copy: false,
                        seconds: casts::SPRINTERS_AURA_LIFE,
                    },
                );
            }
            FIRE_BOLT => {
                launches.write(crate::bolts::Launch {
                    shooter: entity,
                    direction,
                    course: crate::bolts::Course::fire_bolt(),
                    damages,
                    wait: 0.0,
                });
            }
            BALL => {
                // Thrown to the order's point in the traps' arc (`0x527949`), the goblin mage
                // 127's jittered by up to 100 along each axis, onto a point a creature may stand
                // on (#1869).
                let mut to = cast.point;
                if mind.creature == 127 {
                    let mut jitter = || i16::try_from(dice.0.below(201)).unwrap_or(100) - 100;
                    let jitter = (jitter(), jitter());
                    let stands = |(x, z): (f32, f32)| {
                        heights.walkable_on(crate::paths::cell_of(x, z), way.level)
                    };
                    let (x, z) = casts::goblin_point((to.x, to.z), jitter, stands);
                    to = Vec3::new(x, to.y, z);
                }
                // From its right hand (the bone 2, `0x5A55B2`, #2112).
                let from = crate::making::bone(entity, &[BALL_HAND], &children, (&bones, &worn))
                    .unwrap_or(here + Vec3::Y * crate::bolts::HEIGHT);
                commands.spawn((
                    Ball {
                        caster: entity,
                        from,
                        to,
                        flown: 0.0,
                        damages,
                        level: way.level,
                        heal: arts.as_ref().and_then(|arts| {
                            arts.tables
                                .spells
                                .iter()
                                .find(|s| s.id == spells::HEALING)
                                .cloned()
                        }),
                    },
                    crate::trap_balls::Thrown(BALL),
                    Transform::from_translation(from),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(BALL_SOUND),
                    at: Some(entity),
                    rate: (1.0, crate::sfx::Roll::None),
                });
            }
            casts::EYE_LASERS => {
                // Its two beams to the target's place, which land the demon's own strike where
                // either's line reaches it (`0x527392`, `0x604030`, #2123).
                let Ok(place) = target else {
                    continue;
                };
                let eyes = EYES.map(|eye| {
                    crate::making::bone(entity, eye, &children, (&bones, &worn)).unwrap_or(here)
                });
                let reaches = lasers_reach(eyes, place, |cell| heights.passes(cell, way.level));
                // A laser beam from each eye to the target's neck (`beams`, #2119).
                for eye in EYES {
                    crate::beams::lay(
                        &mut commands,
                        (
                            crate::beams::End::Bone(entity, eye, EYES_HIGH),
                            crate::beams::End::neck(cast.target),
                        ),
                        opensacred_rules::particles::LASER_BEAM,
                    );
                }
                if reaches {
                    hits.write(crate::fight::Hit {
                        attacker: entity,
                        target: cast.target,
                        share: 1.0,
                        ranged: false,
                        art: None,
                        fixed: Some(damages),
                        kind: crate::fight::Kind::Plain,
                        word: crate::fight::Word::None,
                        ward: true,
                        object: false,
                    });
                    // Its impact at the target, the object 909 (`0x7A68A0`, #3152).
                    let on = cast.target;
                    commands.queue(move |world: &mut World| {
                        world.write_message(crate::laser_impacts::Impact { on });
                    });
                }
            }
            casts::DEMON_FIRE => {
                // A small fire at its feet that strikes nothing (`0x527669`, #2898).
                small_fires.write(crate::fx::SmallFire {
                    caster: None,
                    at: here,
                    object: None,
                    level: way.level,
                    breath: false,
                });
                // Its fire charging at its hand, a jolt of the screen and its sound (`0x5274ED`).
                let mut fire = commands.spawn((
                    HomingFire {
                        caster: entity,
                        target: cast.target,
                        charge: casts::DEMON_FIRE_CHARGE,
                        left: casts::HOMING_FLIGHT,
                        direction,
                        rise: 0.0,
                        size: casts::DEMON_FIRE_SIZE,
                        damages,
                        level: way.level,
                    },
                    Transform::from_translation(here + Vec3::Y * crate::bolts::HEIGHT),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
                fire.insert(crate::homing_fires::Flames(
                    opensacred_rules::particles::HomingKind::Demon,
                ));
                if let Some(weather) = weather.as_mut() {
                    weather.set(opensacred_rules::weather::Event::Jolt(DEMON_FIRE_JOLT));
                }
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(DEMON_FIRE_SOUND),
                    at: Some(entity),
                    rate: (0.49, crate::sfx::Roll::Share(0.02)),
                });
            }
            spells::METEORS => {
                crate::spells::meteors(
                    &mut commands,
                    &mut dice,
                    (record, level),
                    (entity, way.level),
                    cast.point,
                    damages,
                );
            }
            _ => {}
        }
    }
}

/// Raises the nearest dead creature of the caster's sector that it may raise (`0x523220`; #1856;
/// docs/decisions/ai.md, "The raising's nearest dead"): it stands up on its cell as itself
/// ([`raising`]), its flags' [`casts::RAISED`] set, with a ring about it (`FX_REANIMATE`, 924,
/// `reanimations`).
fn raise(world: &mut World, caster: Entity, kind: u32, here: Vec3) {
    let Some((corpse, remade)) = raising(world, kind, here) else {
        debug!("creature_casts: {caster} finds no dead to raise");
        return;
    };
    let creature = remade.request.creature;
    for raised in remade.make(world) {
        let Ok(mut risen) = world.get_entity_mut(raised) else {
            continue;
        };
        if let Some(mut mind) = risen.get_mut::<Mind>() {
            mind.flags |= casts::RAISED;
        }
        info!("creature_casts: {caster} raises {corpse}, a {creature}, as {raised}");
        if let Some(at) = risen.get::<Transform>().map(|at| at.translation) {
            crate::reanimations::ring_in(world, at);
        }
    }
}

/// The dead creature nearest `here` in its sector that a caster of the type `kind` may raise
/// (`casts::raisable`), and what it stands up as: the same creature of its type, level and rank,
/// whole, hostile as it was, its flags word, mark and items its own (`0x523220`,
/// `undead::remake`'s same object).
fn raising(world: &mut World, kind: u32, here: Vec3) -> Option<(Entity, crate::undead::Remade)> {
    let sector = crate::music::sector_of(here.x, here.z);
    let mut corpses = world.query::<(Entity, &crate::npcs::Corpse, &Transform)>();
    let (corpse, dead) = corpses
        .iter(world)
        .filter(|(_, corpse, at)| {
            crate::music::sector_of(at.translation.x, at.translation.z) == sector
                && casts::raisable(kind, (corpse.creature, corpse.class), corpse.hostile)
        })
        .min_by(|a, b| {
            let d = |at: &Transform| (at.translation - here).xz().length();
            d(a.2).total_cmp(&d(b.2))
        })
        .map(|(entity, corpse, _)| (entity, *corpse))?;
    let level = world.get::<crate::fight::Health>(corpse)?.level;
    let remade = crate::undead::Remade::of(
        world,
        corpse,
        (dead.creature, level, dead.hostile),
        (dead.level, true),
    )?;
    Some((corpse, remade))
}

/// A creature's summoning (the object 777, `FX_BIGSUMMON`, of the spell 3): its caster, the
/// creature it makes, of the caster's level and side, on the caster's level, and the time until
/// it makes it (seen in the original, #1869: the black magician 264 of level 30 and the side 14
/// summoned a 567 of level 30 and the side 14, hostile, not hired; the level the caster's is a
/// **hypothesis** of that one case); or the goblin mages' ball's ring's (`0x5A7531`), whose
/// creature its caster hires ([`Hired`]). One whose sector leaves the 3 × 3 about the hero first
/// makes none, as the original's 777 ends there (`sectors::EndsIdle`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "CreatureSummoning")]
#[require(crate::sectors::EndsIdle)]
pub struct Summoning {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    creature: u32,
    level: u32,
    side: u8,
    floor: Level,
    left: f32,
    hired: bool,
}

/// How long a summoning takes to make its creature: its phase, at 2 a second, passing 3.0, as the
/// heroes' (`followers`).
const SUMMONS: f32 = 1.5;

/// A creature that a creature's summon made, its caster's while it lives: a magician with one
/// summons none (`casts::mage_spell`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Summoned(#[serde(with = "crate::names::required")] pub Entity);

impl bevy::ecs::entity::MapEntities for Summoned {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.0 = mapper.get_mapped(self.0);
    }
}

/// A summoned creature's summoner, which a save keeps by its name (#3766).
impl crate::doings::Saves for Summoned {
    type Saved = Summoned;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self(crate::names::found(Some(saved.0))?))
    }
}

/// A creature that a creature hired, the goblin mages' ball's ring's (`sdk_HIRE`'s branch of a
/// creature master, `0x54CF70`): of its master's side, its flags word 1, in its master's list and
/// so in no follower's ways (no master at `+0x251`, no flag `0x100`), it fights as any creature
/// of its side; its master dismisses it as it dies ([`dismiss`], #3224).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hired;

impl bevy::ecs::entity::MapEntities for Hired {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A creature hired by its summoner, which a save keeps (#3766).
impl crate::doings::Saves for Hired {
    type Saved = Hired;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// How far from its home a dismissed creature's home moves to it (`0x54D380`).
const DISMISSED_HOME: f32 = 600.0;

/// Dismisses each creature that a creature hired as its master dies or goes (`0x54D380`): out of
/// its master's list, stopped where it does not fight, and its home moved to its place where that
/// lies farther than 600 from it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn dismiss(
    mut commands: Commands,
    mut hired: Query<(Entity, &Summoned, &mut Mind, &Transform), (With<Hired>, Without<Dies>)>,
    masters: Query<(), Without<Dies>>,
) {
    for (entity, summoned, mut mind, at) in &mut hired {
        if masters.contains(summoned.0) {
            continue;
        }
        debug!(
            "creature_casts: {entity} is dismissed by its master {}",
            summoned.0
        );
        let mut dismissed = commands.entity(entity);
        dismissed.remove::<(Summoned, Hired)>();
        if !mind.fighting() {
            dismissed.remove::<crate::npcs::Walk>();
        }
        let here = opensacred_rules::minds::Spot::new(at.translation.x, at.translation.z);
        let (dx, dy) = (here.x - mind.home.x, here.y - mind.home.y);
        if dx.hypot(dy) > DISMISSED_HOME {
            mind.home = here;
        }
    }
}

/// Makes the creature of each summoning whose time is up.
fn summon(
    mut commands: Commands,
    time: Res<Time>,
    mut summonings: Query<(Entity, &mut Summoning, &Transform)>,
) {
    for (entity, mut summoning, at) in &mut summonings {
        summoning.left -= time.delta_secs();
        if summoning.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let (summoning, at) = (*summoning, at.translation);
        commands.queue(move |world: &mut World| make_summoned(world, summoning, at));
    }
}

/// Makes `summoning`'s creature at `at`, hostile, of its caster's level and side, a common one;
/// the goblin god's child of a ring with its wand in its right hand
/// (`GoblinLanding::summoned_wand`).
fn make_summoned(world: &mut World, summoning: Summoning, at: Vec3) {
    // Goblin balls can keep missing an unreachable target indefinitely. Count
    // living ring summons at materialisation, including earlier rings this tick.
    const MAX_GOBLINS_PER_MAGE: usize = 6;
    if summoning.hired && matches!(summoning.creature, 76 | 142) {
        let mut minions = world.query_filtered::<&Summoned, (With<Hired>, Without<Dies>)>();
        if minions.iter(world).filter(|by| by.0 == summoning.caster)
            .take(MAX_GOBLINS_PER_MAGE).count() >= MAX_GOBLINS_PER_MAGE
        {
            return;
        }
    }
    let floor = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.floor(summoning.floor))
        .map_or(0, |(_, floor)| i32::from(floor));
    let (x, y) = crate::paths::cell_of(at.x, at.z);
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let (request, wand) = summoned(&summoning, (x, y), floor);
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("creature_casts: no {} is summoned: {e}", summoning.creature);
            return;
        }
        Err(e) => {
            warn!("creature_casts: no {} is summoned: {e}", summoning.creature);
            return;
        }
    };
    for entity in made {
        info!(
            "creature_casts: {} summons {entity}, a {} of level {}",
            summoning.caster, summoning.creature, summoning.level
        );
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut mind) = creature.get_mut::<Mind>() {
            mind.side = summoning.side;
        }
        creature.insert(Summoned(summoning.caster));
        if summoning.hired {
            creature.insert(Hired);
        }
        if let Some(wand) = wand {
            creature.insert(crate::npcs::Rearms::right(wand));
        }
    }
}

/// The request that makes `summoning`'s creature in the global cell `cell` on the floor `floor`,
/// and the item it then takes into its right hand.
fn summoned(
    summoning: &Summoning,
    cell: (u32, u32),
    floor: i32,
) -> (crate::npcs::Spawn, Option<u32>) {
    let wand = summoning
        .hired
        .then(|| GoblinLanding::summoned_wand(summoning.creature))
        .flatten();
    let request = crate::npcs::Spawn {
        creature: summoning.creature,
        cells: vec![cell],
        floor,
        level: Some(summoning.level),
        // The god's child's boss's bit its caster's hire clears at once (`sdk_HIRE` at
        // `0x5B4680`).
        rank: crate::fight::Rank::Common,
        hostile: Some(true),
        immortal: false,
        roams: false,
    };
    (request, wand)
}

/// A flame of Anducar's demon's rings (`FX_ANDUCAR_DEMON`, 1163, of the spell 69) or of the demon
/// prince's fan (`FX_DAEMONENFUERST`, 1166, of 71): it waits for its wave, then for its life
/// strikes once a second each foe of its caster within its size and the foe's, on its level, the
/// rings' only one that walks or fights (`0x5B1947`, `0x5B1AF0`).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "CreatureFlame")]
pub struct Flame {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    wait: f32,
    left: f32,
    cooldown: f32,
    damages: [f32; 4],
    level: Level,
    size: f32,
    moving_only: bool,
}

/// The rows of the demon prince's fan of flames, out from him (the count tested at `0x52929F`, in
/// the act's case `0x528FD9`).
const FAN_ROWS: u8 = 10;
/// The rows over which the fan widens by a flame on each side (the two divisions at
/// `0x52907B`–`0x52908B` and `0x52908D`–`0x5290A3`).
const FAN_WIDENS: u8 = 3;
/// The step between the fan's rows, in the world's units (the float `0x890998`, at `0x5290B3`).
const FAN_STEP: f32 = 100.0;
/// The turn between neighbouring flames of a row of the fan, in radians (the float `0x8907C4`, at
/// `0x529102`).
const FAN_TURN: f32 = 0.25;

/// The demon prince's fan's wave, its flames' life (rise, burn, fade) and their size
/// (`0x7C0CC0`); Anducar's guard's fire's charge, size and sound as it starts (`0x7BFA90`).
const FAN_WAVE: f32 = 550.0;
const FAN_LIFE: f32 = 1.5;
const FAN_SIZE: f32 = 70.0;
const GUARDS_FIRE_CHARGE: f32 = 0.9;
const GUARDS_FIRE_SIZE: f32 = 50.0;
const GUARDS_FIRE_SOUND: u32 = 708;

/// The sounds of Anducar's guard's fire in its run (`0x7BF720`), at the fire: as its charge ends
/// and it leaves (`SPELL_FIRESTRIKE`) and as it bursts (`MAGE_FEUERBALL_HIT`; docs/re/effects.md,
/// "The homing fires").
const GUARDS_FIRE_LEAVES: u32 = 2091;
const GUARDS_FIRE_BURSTS: u32 = 2001;

/// Burns each flame of the rings and of the fan ([`Flame`]): its caster's foes
/// (`fight::object_foes`), the rings' where they walk or fight: the hero moving, attacking or
/// striking, a creature walking or in a fight (its action 1, or `0x4EB890`'s target).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    mut flames: Query<(Entity, &mut Flame, &Transform, &mut Visibility)>,
    heroes: Query<
        (
            Entity,
            &GlobalTransform,
            &Body,
            &crate::fight::Health,
            Has<crate::attack::Attack>,
            Has<crate::attack::Striking>,
        ),
        Without<Dies>,
    >,
    (minds, creatures): (Query<&Mind>, Foes),
    mut hits: MessageWriter<crate::fight::Hit>,
) {
    let dt = time.delta_secs();
    for (entity, mut flame, at, mut visibility) in &mut flames {
        if flame.wait > 0.0 {
            flame.wait -= dt;
            continue;
        }
        *visibility = Visibility::Inherited;
        flame.left -= dt;
        if flame.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        flame.cooldown = (flame.cooldown - dt).max(0.0);
        if flame.cooldown > 0.0 {
            continue;
        }
        let moves = |target| {
            heroes.get(target).map_or_else(
                |_| {
                    creatures
                        .get(target)
                        .is_ok_and(|(.., mind, _, _, walks)| walks || mind.fighting())
                },
                |(_, _, body, _, attacks, strikes)| body.moving().is_some() || attacks || strikes,
            )
        };
        let here = at.translation.xz();
        let struck: Vec<Entity> = foes_of(
            (
                flame.caster,
                heroes.contains(flame.caster),
                minds.get(flame.caster).ok(),
            ),
            heroes
                .iter()
                .map(|(hero, place, body, health, ..)| (hero, place.translation(), body, health)),
            &creatures,
            flame.level,
        )
        .into_iter()
        .filter(|&(target, place, size)| {
            (place - here).length() < flame.size + size && (!flame.moving_only || moves(target))
        })
        .map(|(target, ..)| target)
        .collect();
        for &target in &struck {
            debug!(
                "creature_casts: a flame of {} strikes {target}",
                flame.caster
            );
            hits.write(crate::fight::Hit {
                attacker: flame.caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(flame.damages),
                kind: crate::fight::Kind::Plain,
                word: crate::fight::Word::None,
                ward: false,
                object: true,
            });
        }
        if !struck.is_empty() {
            flame.cooldown = 1.0;
        }
    }
}

/// The creatures alive, none a hero, that a cast's object may strike, with whether each walks
/// (`npcs::Walk`).
type Foes<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlobalTransform,
        &'static InTheWay,
        &'static Mind,
        &'static crate::fight::Health,
        Option<&'static crate::arrows::Size>,
        Has<crate::npcs::Walk>,
    ),
    (Without<Body>, Without<Dies>),
>;

/// The foes of `caster` among `heroes` and `creatures` on the level `on`, each with its place on
/// the ground and its size (`fight::object_foes`).
fn foes_of<'a>(
    caster: (Entity, bool, Option<&Mind>),
    heroes: impl IntoIterator<Item = (Entity, Vec3, &'a Body, &'a crate::fight::Health)>,
    creatures: &'a Foes,
    on: Level,
) -> Vec<(Entity, Vec2, f32)> {
    crate::fight::object_foes(
        caster,
        heroes,
        creatures
            .iter()
            .map(|(target, place, way, mind, health, size, _)| {
                (target, place.translation(), way, mind, health, size)
            }),
        on,
    )
}

/// The terror sprinter mage's aura (`FX_TERRORSPRINTER`, 1167, of the spell 72): it follows the
/// mage for its life, and once a second gives each terror sprinter within its reach that holds
/// no effect keyed by 72 the aura's copy: the record's effects and the physical damage's effect,
/// keyed by 72, for the record's value 0 in seconds (`0x5B1C20`).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SprintersAura {
    #[serde(with = "crate::names::required")]
    mage: Entity,
    left: f32,
    cooldown: f32,
    given: Vec<(opensacred_rules::fight::Effect, f32)>,
}

/// The effect the aura gives the mage, its key for the aura's life, and the physical damage's
/// effect of its copy.
const SPRINTERS_AURA_KEY: u32 = 35;
const SPRINTERS_DAMAGE: u32 = 3;
const SPRINTERS_DAMAGE_VALUE: f32 = 4.0;

/// Whether a creature at `at` on the ground of the size `size` stands in a sprinters' aura at
/// `here`: within the aura's size and its own (`0x5B1C20`).
fn in_aura(here: Vec2, at: Vec2, size: f32) -> bool {
    (at - here).length() < casts::SPRINTERS_AURA_REACH + size
}

/// Spreads each sprinters' aura ([`SprintersAura`]): none while its mage stands off the timer
/// (`sectors::OffTimer`), its time and cooldown running on, as the original's aura stands with its
/// mage's idle sector (docs/decisions/spawning.md, "Following effects go with their bearers").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn spread(
    mut commands: Commands,
    time: Res<Time>,
    mut auras: Query<(Entity, &mut SprintersAura, &mut Transform)>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &Mind,
            Option<&crate::effects::Effects>,
            Option<&crate::arrows::Size>,
            Has<crate::sectors::OffTimer>,
        ),
        Without<Dies>,
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut aura, mut transform) in &mut auras {
        aura.left -= dt;
        let Ok((_, mage, .., idle)) = creatures.get(aura.mage) else {
            commands.entity(entity).despawn();
            continue;
        };
        if aura.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = mage.translation();
        aura.cooldown = (aura.cooldown - dt).max(0.0);
        if aura.cooldown > 0.0 || idle {
            continue;
        }
        let here = transform.translation.xz();
        for (sprinter, at, mind, effects, size, _) in &creatures {
            let size = size.map_or(opensacred_rules::arrows::size(0), |size| size.0);
            if casts::sprinter(mind.creature)
                && in_aura(here, at.translation().xz(), size)
                && !effects.is_some_and(|effects| effects.holds_any(&[casts::SPRINTERS_AURA]))
            {
                debug!(
                    "creature_casts: the aura of {} reaches {sprinter}",
                    aura.mage
                );
                let given = aura.given.clone();
                crate::terror_sprinters::show(
                    &mut commands,
                    crate::terror_sprinters::Aura {
                        bearer: sprinter,
                        copy: true,
                        seconds: given.first().map_or(0.0, |&(_, seconds)| seconds),
                    },
                );
                commands
                    .entity(sprinter)
                    .entry::<crate::effects::Effects>()
                    .or_default()
                    .and_modify(move |mut effects| {
                        for (effect, seconds) in given {
                            effects.add(effect, seconds);
                        }
                    });
                aura.cooldown = 1.0;
            }
        }
    }
}

/// The ball's sound as it starts (`SOUND_FX_DELF_WURFCAST`).
const BALL_SOUND: u32 = 2057;

/// A goblin mage's ball (the spell 53's `FX_BALL`, 867; docs/re/arts.md, "The creatures' own
/// spells"): it flies the traps' arc from its caster to its point over 2/3 s, and landing strikes
/// once each within its size 20 and theirs, on its level, hostile to its caster, the hero and her
/// followers (#3167), with its damages, its impact cracking the ground under each (786,
/// `0x5AED3E`), and heals each creature there not hostile to its caster, the hero too, by the
/// spell 7 at a quarter of its caster's level (784, `0x5A7336`); landing on no creature, it traces
/// its ring there and summons its caster's creature (`0x5A7531`, `goblin_impacts`).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "CreatureBall")]
pub struct Ball {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    from: Vec3,
    to: Vec3,
    flown: f32,
    damages: [f32; 4],
    level: Level,
    /// The spell 7's record, which its heal takes.
    heal: Option<opensacred_data::tables::Spell>,
}

/// How fast a ball's share of its arc grows a second, its size, and the bone it leaves.
const BALL_RATE: f32 = 1.5;
const BALL_SIZE: f32 = 20.0;
const BALL_HAND: &str = "Bip01 R Hand";

/// Heals `whom`, of its `health`, by a ball's spell 7 `record` at a quarter of its `caster`'s
/// level, no magic lore, with its sight and its cures (`0x5A7336`); none without the record.
fn ball_heals(
    commands: &mut Commands,
    (whom, health): (Entity, &mut crate::fight::Health),
    record: Option<&opensacred_data::tables::Spell>,
    caster: &Mind,
) {
    let Some(record) = record else {
        return;
    };
    let level = opensacred_rules::particles::ball_heal_level(caster.level);
    let heals = spells::healing(record, level, 0.0);
    health.current = health.current.saturating_add(heals).min(health.most);
    debug!("creature_casts: a ball heals {whom} by {heals}");
    crate::healings::heal(commands, whom, false);
    crate::effects::heal_cures(commands, whom);
}

/// Flies each ball along its arc, `start + (point − start)·s` and `60·(1 − 4(s − 0.5)²)` higher in
/// the models' frame (`opensacred_rules::arts::ball_rise`), and lands it at `s` 1 (the update at
/// `0x5A7179`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn throw(
    mut commands: Commands,
    time: Res<Time>,
    mut balls: Query<(Entity, &mut Ball, &mut Transform)>,
    mut heroes: Query<(Entity, &GlobalTransform, &Body, &mut crate::fight::Health), Without<Dies>>,
    (mut creatures, sizes, minds): (
        Query<
            (Entity, &GlobalTransform, &mut crate::fight::Health, &Mind),
            (Without<Body>, Without<Dies>),
        >,
        Query<&crate::arrows::Size>,
        Query<&Mind>,
    ),
    mut hits: MessageWriter<crate::fight::Hit>,
) {
    for (entity, mut ball, mut transform) in &mut balls {
        ball.flown = (ball.flown + BALL_RATE * time.delta_secs()).min(1.0);
        let s = ball.flown;
        let rise = opensacred_rules::arts::ball_rise(s) * crate::iso::MODEL_SCALE;
        transform.translation = ball.from + (ball.to - ball.from) * s + Vec3::Y * rise;
        // Not followed (#5419): a cell that may not be walked on breaks the ball before it lands.
        if s < 1.0 {
            continue;
        }
        let caster = minds.get(ball.caster).ok().cloned();
        let mut gathered = false;
        for (hero, at, body, mut health) in &mut heroes {
            // The hero gathered, struck where its caster is hostile to her, or gone, else healed.
            if body.level() == ball.level
                && health.current > 0
                && (at.translation().xz() - ball.to.xz()).length()
                    < BALL_SIZE + opensacred_rules::arrows::size(0)
            {
                debug!(
                    "creature_casts: the ball of {} lands on {hero}",
                    ball.caster
                );
                gathered = true;
                if let Some(caster) = caster.as_ref().filter(|caster| !caster.hostile()) {
                    ball_heals(
                        &mut commands,
                        (hero, &mut health),
                        ball.heal.as_ref(),
                        caster,
                    );
                    continue;
                }
                crate::goblin_impacts::spawn(&mut commands, at.translation(), GoblinLanding::Hit);
                hits.write(crate::fight::Hit {
                    attacker: ball.caster,
                    target: hero,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(ball.damages),
                    kind: crate::fight::Kind::Plain,
                    word: crate::fight::Word::None,
                    ward: true,
                    object: true,
                });
            }
        }
        // Each creature alive within its size and the creature's (`0x5AB8E0`) hostile to its
        // caster struck, its impact under it (`0x5AED3E`), and each not hostile healed by the
        // spell 7 at a quarter of the caster's level, no magic lore (`0x5A7336`); landing on
        // none, its ring at its place and its caster's creature summoned there once the ring's
        // turn passes π (`0x5A7531`, `0x774730`).
        for (creature, at, mut health, mind) in &mut creatures {
            let size = sizes
                .get(creature)
                .map_or(opensacred_rules::arrows::size(0), |size| size.0);
            if health.current == 0
                || (at.translation().xz() - ball.to.xz()).length() >= BALL_SIZE + size
            {
                continue;
            }
            gathered = true;
            let Some(caster) = caster.as_ref() else {
                continue;
            };
            if caster.hostile_to(mind) {
                debug!(
                    "creature_casts: the ball of {} lands on {creature}",
                    ball.caster
                );
                crate::goblin_impacts::spawn(&mut commands, at.translation(), GoblinLanding::Hit);
                hits.write(crate::fight::Hit {
                    attacker: ball.caster,
                    target: creature,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(ball.damages),
                    kind: crate::fight::Kind::Plain,
                    word: crate::fight::Word::None,
                    ward: true,
                    object: true,
                });
                continue;
            }
            ball_heals(
                &mut commands,
                (creature, &mut health),
                ball.heal.as_ref(),
                caster,
            );
        }
        if !gathered && let Some(mind) = caster.as_ref() {
            let landing = GoblinLanding::missed_by(mind.creature);
            debug!(
                "creature_casts: the ball of {} lands on nobody: {landing:?}",
                ball.caster
            );
            crate::goblin_impacts::spawn(&mut commands, ball.to, landing);
            if let Some(creature) = landing.summoned() {
                commands.spawn((
                    Summoning {
                        caster: ball.caster,
                        creature,
                        level: mind.level,
                        side: mind.side,
                        floor: ball.level,
                        left: opensacred_rules::particles::GOBLIN_SUMMONS,
                        hired: true,
                    },
                    Transform::from_translation(ball.to),
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
        commands.entity(entity).despawn();
    }
}
/// The jolt of the screen as a big demon's fire leaves (`0x527716`) and its sound
/// (`SOUND_FX_VAMP_SPRUNG_HIT`).
const DEMON_FIRE_JOLT: u32 = 18;
const DEMON_FIRE_SOUND: u32 = 2084;

/// Flies each homing fire a frame on (the object update's flag `0x10000`, `0x5A7DBF`): held at its
/// caster while it charges, then toward its target's neck while its target lives, else toward the
/// nearest foe of its caster within the hunters' reach (`0x600570`,
/// `opensacred_rules::shaddar::nearest`), else toward its caster's jittered, turning by at most
/// its turn a second, its speed and its turn the effects' frame's in three dimensions
/// (`spells::homing`, #4234), ending at its time, at a cell it may not pass, as it bursts on its
/// caster's foes within its size and theirs (`0x5B1A3D`), or at once with no burst where its target
/// is taken out of the world; Anducar's guard's sounds as it leaves and as it bursts.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn home(
    mut commands: Commands,
    (time, heights, entities): (Res<Time>, Res<Heights>, &bevy::ecs::entity::Entities),
    mut fires: Query<(
        Entity,
        &mut HomingFire,
        &mut Transform,
        Option<&crate::homing_fires::Flames>,
    )>,
    places: Query<&GlobalTransform, Without<HomingFire>>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (heroes, minds, creatures, dying, mut dice): (
        Query<(Entity, &GlobalTransform, &Body, &crate::fight::Health), Without<Dies>>,
        Query<&Mind>,
        Foes,
        Query<(), With<Dies>>,
        ResMut<crate::spells::Dice>,
    ),
    (mut hits, mut bursts, (mut sounds, mut points)): (
        MessageWriter<crate::fight::Hit>,
        MessageWriter<crate::homing_fires::Bursts>,
        (
            MessageWriter<crate::sfx::Play>,
            MessageWriter<crate::sfx::PlayAt>,
        ),
    ),
) {
    let dt = time.delta_secs();
    for (entity, mut fire, mut transform, flames) in &mut fires {
        let guards =
            flames.is_some_and(|flames| flames.0 == opensacred_rules::particles::HomingKind::Guard);
        // Its rate's factor 0.4 and up to 0.2 more, as its start's.
        let rate = (0.4, crate::sfx::Roll::Share(0.2));
        let mut burst = |at: Vec3| {
            bursts.write(crate::homing_fires::Bursts { fire: entity, at });
            if guards {
                points.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(GUARDS_FIRE_BURSTS),
                    point: at,
                    rate,
                    factor: 1.0,
                });
            }
        };
        if fire.charge > 0.0 {
            fire.charge -= dt;
            if fire.charge <= 0.0 && guards {
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(GUARDS_FIRE_LEAVES),
                    at: Some(entity),
                    rate,
                });
            }
            // In its caster's right hand (the bone 14, `0x5A3840`'s cases `0x7A` and `0xA8`).
            let hand = crate::making::bone(fire.caster, &FIRE_HAND, &children, (&bones, &worn))
                .or_else(|| {
                    places
                        .get(fire.caster)
                        .ok()
                        .map(|at| at.translation() + Vec3::Y * crate::bolts::HEIGHT)
                });
            if let Some(hand) = hand {
                transform.translation = hand;
            }
            continue;
        }
        // Its target's object destroyed, its stamp `+0x64` is another's (`0x5A7E16`–`0x5A7E29`):
        // it ends at once, bursting not, where one whose target dies flies on.
        if !entities.contains(fire.target) {
            debug!(
                "creature_casts: the fire of {} ends, its target {} gone",
                fire.caster, fire.target
            );
            commands.entity(entity).despawn();
            continue;
        }
        fire.left -= dt;
        let here = transform.translation;
        let caster = (
            fire.caster,
            heroes.contains(fire.caster),
            minds.get(fire.caster).ok(),
        );
        let foes = |on| {
            foes_of(
                caster,
                heroes
                    .iter()
                    .map(|(hero, place, body, health)| (hero, place.translation(), body, health)),
                &creatures,
                on,
            )
        };
        // Its target dead, the nearest foe of its caster within the hunters' reach of it becomes
        // its target (`0x600570`).
        if dying.contains(fire.target)
            && let Some(next) = opensacred_rules::shaddar::nearest(
                foes(fire.level)
                    .into_iter()
                    .map(|(foe, place, _)| (foe, (place - here.xz()).length_squared())),
            )
        {
            debug!(
                "creature_casts: the fire of {} turns from {} to {next}",
                fire.caster, fire.target
            );
            fire.target = next;
        }
        // Toward its target's neck, else its root, in three dimensions of the effects' frame
        // (`0x44CBB0` of the kind 3 with no jitter; #4229), its heading's rise kept from one move
        // to the next (`HomingFire::heading`); its target dead, toward its caster's, jittered by
        // `100·U − 50` along the frame's two axes on the ground, its height kept.
        let (seeks, jitter) = if dying.contains(fire.target) {
            let [x, y] = [0; 2].map(|_| 100.0 * dice.0.unit() - 50.0);
            (fire.caster, crate::iso::flight_3d([x, y, 0.0]))
        } else {
            (fire.target, Vec3::ZERO)
        };
        let aim = crate::making::bone(seeks, &[crate::making::NECK], &children, (&bones, &worn))
            .or_else(|| places.get(seeks).ok().map(GlobalTransform::translation))
            .map(|aim| aim + jitter);
        let heading = fire.heading();
        let (turned, step) = match aim {
            Some(aim) => crate::spells::homing(
                heading,
                aim - here,
                |angle| angle.min(casts::HOMING_TURN * dt),
                casts::HOMING_SPEED * dt,
            ),
            None => (
                heading,
                crate::iso::flight_3d(
                    (Vec3::from(crate::iso::in_flight_3d(heading)).normalize_or(Vec3::X)
                        * casts::HOMING_SPEED
                        * dt)
                        .into(),
                ),
            ),
        };
        fire.keep(turned);
        let next = here + step;
        let ground = next.xz();
        let cell = crate::paths::cell_of(ground.x, ground.y);
        if fire.left <= 0.0 || !heights.passes(cell, fire.level) {
            // A cell that stops it bursts it (its word `+0x74`'s bit `0x2`); its flight's end does
            // not.
            if fire.left > 0.0 {
                burst(transform.translation);
            }
            commands.entity(entity).despawn();
            continue;
        }
        // Never under the ground.
        let height = heights
            .standing(ground.x, ground.y, fire.level)
            .map_or(next.y, |floor| next.y.max(floor));
        transform.translation = Vec3::new(ground.x, height, ground.y);
        let struck: Vec<Entity> = foes(fire.level)
            .into_iter()
            .filter(|&(_, place, size)| (place - ground).length() < fire.size + size)
            .map(|(foe, ..)| foe)
            .collect();
        if struck.is_empty() {
            continue;
        }
        for target in struck {
            debug!(
                "creature_casts: the fire of {} bursts on {target}",
                fire.caster
            );
            hits.write(crate::fight::Hit {
                attacker: fire.caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(fire.damages),
                kind: crate::fight::Kind::Plain,
                word: crate::fight::Word::None,
                ward: false,
                object: true,
            });
        }
        burst(transform.translation);
        commands.entity(entity).despawn();
    }
}

/// The bone in whose hand a homing fire charges (`Bip01 R Finger31`, the bone 14 of `0x44CBB0`'s
/// table).
const FIRE_HAND: [&str; 1] = ["Bip01 R Finger31"];

/// A medium spider's shot that holds it in its attack (`npcs`' `hold_shots`, #3697): until a world
/// tick at which its standing clip's loop has less than 0.05 left
/// (`opensacred_rules::casts::shot_ends`), then the ticks after it that are left.
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub(crate) struct ShotHeld(pub(crate) Option<u8>);

impl bevy::ecs::entity::MapEntities for ShotHeld {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A medium spider's shot that holds it, which a save keeps (#3766).
impl crate::doings::Saves for ShotHeld {
    type Saved = ShotHeld;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Ends each cast whose clip has ended (`0x51D150`'s sub-state 4), the creature taking its melee
/// up again from its start; a spider's shot once it holds it no more ([`ShotHeld`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
fn end(
    mut commands: Commands,
    mut ended: Query<(Entity, &Casting, &mut Mind), (Without<ScriptClip>, Without<ShotHeld>)>,
) {
    for (entity, cast, mut mind) in &mut ended {
        if cast.begun {
            commands.entity(entity).remove::<Casting>();
            mind.cast_ends();
            if mind.thinks.turns_to_hero() {
                mind.takes_hero();
            }
        }
    }
}

/// A damage times a factor, a float as the strikes' damages are.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a spell's damage, far within the floats' range"
)]
pub(crate) fn scaled(damage: f32, factor: f64) -> f32 {
    (f64::from(damage) * factor) as f32
}

/// The dryad druid's blink just done (#1883): from where and to where it blinked, its target's
/// place and its level, by which it sets its thorns ([`druid_thorns`]).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DruidThorns {
    pub from: Vec3,
    pub to: Vec3,
    pub target: Vec3,
    pub level: u32,
}

/// The battle fog's sight (868, `battle_fogs`) at each end of the dryad druid's blink, its disc as
/// the fog's sights' for a second (its time not read, **estimate**).
const BLINK_PUFF: f32 = 1.0;
/// Sets the dryad druid's thorns after its blink (`0x4D2E10`): a puff of the battle fog at each
/// end, then each group of `casts::druid_thorns` about its target's place, of the thorns'
/// record at the group's spell's level, their damage `MagieAll`'s share at that level (as its
/// casts', **hypothesis** for this path), scattered 0 to 100 beyond each centre where they may
/// stand, the thorns' sound at every fifth of a group (`0x4D3091`, `spells::thorns`).
fn druid_thorns(
    mut commands: Commands,
    druids: Query<(
        Entity,
        &DruidThorns,
        &InTheWay,
        Option<&crate::fight::Combat>,
    )>,
    (heights, arts, rules, mut dice): (
        Res<Heights>,
        Option<Res<crate::arts::HeroArts>>,
        Res<crate::fight::Rules>,
        ResMut<crate::spells::Dice>,
    ),
    mut points: MessageWriter<crate::sfx::PlayAt>,
) {
    for (entity, blink, way, combat) in &druids {
        commands.entity(entity).remove::<DruidThorns>();
        for (at, variant) in [
            (blink.from, crate::battle_fogs::Variant::Leaves),
            (blink.to, crate::battle_fogs::Variant::Lands),
        ] {
            crate::battle_fogs::rise(&mut commands, at, BLINK_PUFF, variant);
        }
        let Some(record) = arts
            .as_ref()
            .and_then(|arts| arts.tables.spells.iter().find(|s| s.id == spells::THORNS))
        else {
            continue;
        };
        let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
        for ((x, y), level) in casts::druid_thorns(blink.level) {
            let factor = rules.0.creature_spell_damage(level);
            let damages = bolt_damages_by(
                record,
                i32::try_from(level).unwrap_or(1),
                multipliers,
                factor,
            );
            let centre = blink.target + Vec3::new(x, 0.0, y);
            crate::spells::thorns(
                &mut commands,
                (&mut dice, &heights),
                &mut points,
                (record, level),
                (entity, way.level, false),
                (centre, casts::DRUID_SCATTER),
                damages,
            );
        }
    }
}

/// The creatures' casts.
pub struct CreatureCastsPlugin;

impl Plugin for CreatureCastsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingCasts>().add_systems(
            Update,
            (
                (pending, ordered, begin, act, end).chain(),
                (summon, dismiss),
                home,
                throw,
                burn,
                spread,
                druid_thorns,
            )
                .in_set(Playing),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_creatures_spell_acts_once_its_share_left_of_the_clip_falls_below_the_spells() {
        // docs/re/ai.md, "The creatures' spells" (#5456): the share played its share left's rest.
        let at = |spell| acts_after(spell, 76);
        assert!((at(spells::FIREBALL) - 0.34).abs() < 1e-6);
        assert!((at(spells::HEALING) - 0.5).abs() < 1e-6);
        // The teleport at once; one of no share, as 9, at the clip's end.
        assert!([at(spells::TELEPORT), at(casts::SPIDER_SHOT)] == [0.0; 2]);
        assert!((at(9) - 1.0).abs() < 1e-6);
        // The spit at its own share of the clip played, the flowers' later.
        assert!((at(casts::SPIT) - casts::SPIT_AT).abs() < 1e-6);
        assert!((acts_after(casts::SPIT, 186) - casts::spit_at(186)).abs() < 1e-6);
    }

    #[test]
    fn a_raised_dead_stands_up_as_itself_of_its_rank_and_most_health_its_items_its_own() {
        // docs/re/arts.md, "The creatures' own spells", 43 (#5404): the black magicians' raising
        // stands the same creature up, the nearest of its sector, so that a champion stays one.
        let mut world = World::new();
        world.insert_resource(Heights::row(&[0x40; 12]));
        let cell = |x: f32| Vec3::new(x * crate::iso::CELL, 0.0, 0.5 * crate::iso::CELL);
        let corpse = |world: &mut World, x, rank, most| {
            world
                .spawn((
                    crate::npcs::Corpse {
                        creature: 76,
                        class: 0,
                        dialogue: false,
                        level: None,
                        hostile: true,
                        flags: 0,
                    },
                    Transform::from_translation(cell(x)),
                    crate::fight::Health {
                        current: 0,
                        most,
                        level: 12,
                    },
                    crate::fight::Ranked(rank),
                    crate::npcs::Arms::holding_bow(1234),
                ))
                .id()
        };
        let champion = corpse(&mut world, 3.5, crate::fight::Rank::Champion, 900);
        corpse(&mut world, 8.5, crate::fight::Rank::Common, 100);
        let (raised, remade) = raising(&mut world, 263, cell(0.5)).expect("a dead to raise");
        assert_eq!(raised, champion);
        assert_eq!(
            remade.request,
            crate::npcs::Spawn {
                creature: 76,
                cells: vec![(3, 0)],
                floor: 0,
                level: Some(12),
                rank: crate::fight::Rank::Champion,
                hostile: Some(true),
                immortal: false,
                roams: false,
            }
        );
        assert_eq!(remade.most(), Some(900));
        let items = remade.carried.as_ref().map(crate::npcs::KeptItems::items);
        assert_eq!(items, Some(vec![1234]));
        // A black magician raises none of its own kind.
        world
            .query::<&mut crate::npcs::Corpse>()
            .iter_mut(&mut world)
            .for_each(|mut corpse| {
                corpse.creature = 264;
            });
        assert!(raising(&mut world, 263, cell(0.5)).is_none());
    }

    #[test]
    fn a_big_demons_lasers_strike_where_either_eyes_line_reaches() {
        let cell = |x: f32, y: f32| Vec3::new(x * crate::iso::CELL, 0.0, y * crate::iso::CELL);
        let (left, right, target) = (cell(0.5, 0.5), cell(0.5, 2.5), cell(10.5, 0.5));
        // A wall's cell on the left eye's line alone.
        let wall = |c: crate::paths::Cell| c != (5, 0);
        assert!(!crate::paths::laser_reaches(left, target, wall));
        assert!(crate::paths::laser_reaches(right, target, wall));
        assert!(lasers_reach([left, right], target, wall));
        assert!(!lasers_reach([left, left], target, wall));
        // Neither line clear: no strike.
        let walls = |c: crate::paths::Cell| c.0 != 5;
        assert!(!lasers_reach([left, right], target, walls));
    }

    #[test]
    fn a_sprinters_aura_reaches_within_its_size_and_the_sprinters() {
        let reach = casts::SPRINTERS_AURA_REACH;
        let size = opensacred_rules::arrows::size(0);
        assert!(in_aura(
            Vec2::ZERO,
            Vec2::new(reach + size - 1.0, 0.0),
            size
        ));
        assert!(!in_aura(Vec2::ZERO, Vec2::new(reach + size, 0.0), size));
        assert!(in_aura(Vec2::ZERO, Vec2::new(0.0, reach + 19.0), 20.0));
    }

    #[test]
    fn a_sprinters_aura_of_a_mage_off_the_timer_gives_nothing_its_time_running_on() {
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ))
            .add_systems(Update, spread);
        let mind = |creature| {
            Mind::new(
                Vec3::ZERO,
                0,
                (false, false),
                None,
                [70.0, 180.0],
                (creature, 3),
            )
        };
        let world = app.world_mut();
        let mage = world
            .spawn((
                GlobalTransform::default(),
                mind(212),
                crate::sectors::OffTimer,
            ))
            .id();
        let sprinter = world
            .spawn((GlobalTransform::from_xyz(10.0, 0.0, 0.0), mind(211)))
            .id();
        let given = opensacred_rules::fight::Effect {
            id: SPRINTERS_DAMAGE,
            whole: 0,
            value: SPRINTERS_DAMAGE_VALUE,
            art: u32::from(casts::SPRINTERS_AURA),
            level: 0,
        };
        let aura = world
            .spawn((
                SprintersAura {
                    mage,
                    left: 10.0,
                    cooldown: 0.0,
                    given: vec![(given, 5.0)],
                },
                Transform::default(),
            ))
            .id();
        for _ in 0..5 {
            app.update();
        }
        let world = app.world();
        assert!(world.get::<crate::effects::Effects>(sprinter).is_none());
        assert!(world.get::<SprintersAura>(aura).unwrap().left < 10.0);
        // Its mage on the timer again, it gives its copy at once.
        app.world_mut()
            .entity_mut(mage)
            .remove::<crate::sectors::OffTimer>();
        app.update();
        let effects = app.world().get::<crate::effects::Effects>(sprinter);
        assert!(effects.is_some_and(|effects| effects.holds_any(&[casts::SPRINTERS_AURA])));
    }

    #[test]
    fn a_homing_fire_keeps_its_headings_rise_and_flies_down_at_its_target() {
        // docs/re/effects.md, "The homing fires" (#4715).
        use opensacred_data::world::{Cell, SIDE, Sector};
        use std::time::Duration;
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(33),
            ))
            .insert_resource(heights)
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::homing_fires::Bursts>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::PlayAt>()
            .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
            .add_systems(Update, home);
        let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, 10.5) + Vec3::Y * y;
        let caster = app.world_mut().spawn_empty().id();
        let target = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at(16.0, 0.0)))
            .id();
        let fire = app
            .world_mut()
            .spawn((
                HomingFire {
                    caster,
                    target,
                    charge: 0.0,
                    left: casts::HOMING_FLIGHT,
                    direction: (at(16.0, 0.0) - at(4.0, 0.0)).xz().normalize(),
                    rise: 0.0,
                    size: 30.0,
                    damages: [1.0, 0.0, 0.0, 0.0],
                    level: None,
                },
                Transform::from_translation(at(4.0, 120.0)),
            ))
            .id();
        for _ in 0..12 {
            app.update();
        }
        let world = app.world();
        let (fire, place) = (
            world.get::<HomingFire>(fire).unwrap(),
            world.get::<Transform>(fire).unwrap().translation,
        );
        // Turned down across its moves, its heading points at its target, and it has come down.
        let toward = (at(16.0, 0.0) - place).normalize();
        assert!(fire.rise < -0.05, "{}", fire.rise);
        assert!(fire.heading().angle_between(toward) < 0.05, "{place}");
        assert!(place.y < 100.0, "{place}");
    }

    #[test]
    fn a_homing_fire_flies_over_water_and_bursts_at_rock() {
        // docs/re/effects.md, "The homing fires": its flight ends at a cell that `0x636D20`
        // refuses, one neither walked on nor flown over by an arrow.
        use std::time::Duration;
        for (ground, flies) in [(0x42, true), (0x40, true), (0x41, false)] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    Duration::from_millis(33),
                ))
                .insert_resource(Heights::row(&[0x40, ground, ground, 0x40]))
                .add_message::<crate::fight::Hit>()
                .add_message::<crate::homing_fires::Bursts>()
                .add_message::<crate::sfx::Play>()
                .add_message::<crate::sfx::PlayAt>()
                .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
                .add_systems(Update, home);
            let at = |x: f32, y: f32| crate::iso::ground(x, 0.5) + Vec3::Y * y;
            let caster = app.world_mut().spawn_empty().id();
            let target = app
                .world_mut()
                .spawn(GlobalTransform::from_translation(at(16.0, 0.0)))
                .id();
            // In the middle of the two cells of `ground`, flying along them for two frames.
            let fire = app
                .world_mut()
                .spawn((
                    HomingFire {
                        caster,
                        target,
                        charge: 0.0,
                        left: casts::HOMING_FLIGHT,
                        direction: Vec2::X,
                        rise: 0.0,
                        size: 30.0,
                        damages: [1.0, 0.0, 0.0, 0.0],
                        level: None,
                    },
                    Transform::from_translation(at(1.6, 120.0)),
                ))
                .id();
            app.update();
            app.update();
            assert_eq!(
                app.world().get_entity(fire).is_ok(),
                flies,
                "the ground {ground:#x}"
            );
        }
    }

    /// A creature of the side `side` at `at`, alive, of the level 1, walking where `walks`.
    fn creature_at(world: &mut World, side: u8, at: Vec3, walks: bool) -> Entity {
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [10.0, 20.0], (76, 2));
        mind.side = side;
        let bundle = (
            GlobalTransform::from_translation(at),
            InTheWay {
                stands: opensacred_rules::ways::InTheWay {
                    stops: true,
                    hostile: side != 3,
                    creature: true,
                },
                level: None,
            },
            mind,
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        );
        let creature = world.spawn(bundle).id();
        if walks {
            world
                .entity_mut(creature)
                .insert(crate::npcs::Walk::to(Vec3::X, None, 100.0));
        }
        creature
    }

    #[test]
    fn the_rings_and_the_fans_flames_strike_their_casters_foes_the_rings_only_those_that_walk() {
        // docs/re/arts.md, "The creatures' own spells": the hits of 69 (`0x5B1947`) and 71
        // (`0x5B1AF0`) strike each creature hostile to the caster within the sizes' sum, the
        // rings' only one that walks or fights, a follower of the hero as the hero.
        use bevy::ecs::system::RunSystemOnce;
        let struck = |moving_only: bool| {
            let mut world = World::new();
            world.init_resource::<Time>();
            world.init_resource::<Messages<crate::fight::Hit>>();
            let caster = creature_at(&mut world, 2, Vec3::new(500.0, 0.0, 0.0), false);
            let walking = creature_at(&mut world, 3, Vec3::ZERO, true);
            let idle = creature_at(&mut world, 3, Vec3::new(10.0, 0.0, 0.0), false);
            let fellow = creature_at(&mut world, 2, Vec3::new(0.0, 0.0, 10.0), true);
            let far = creature_at(&mut world, 3, Vec3::new(300.0, 0.0, 0.0), true);
            world.spawn((
                Flame {
                    caster,
                    wait: 0.0,
                    left: 2.0,
                    cooldown: 0.0,
                    damages: [1.0; 4],
                    level: None,
                    size: 70.0,
                    moving_only,
                },
                Transform::default(),
                Visibility::Hidden,
            ));
            world.run_system_once(burn).expect("the flames burn");
            let mut struck: Vec<&str> = world
                .resource::<Messages<crate::fight::Hit>>()
                .iter_current_update_messages()
                .map(|hit| {
                    [
                        (walking, "walking"),
                        (idle, "idle"),
                        (fellow, "fellow"),
                        (far, "far"),
                    ]
                    .into_iter()
                    .find(|&(one, _)| one == hit.target)
                    .map_or("?", |(_, name)| name)
                })
                .collect();
            struck.sort_unstable();
            struck
        };
        assert_eq!(struck(true), ["walking"]);
        assert_eq!(struck(false), ["idle", "walking"]);
    }

    #[test]
    fn a_homing_fire_whose_target_died_turns_to_its_casters_nearest_foe_else_to_its_caster() {
        // docs/re/arts.md, "The creatures' own spells", the homing flight: toward its target while
        // that lives, else the nearest creature the caster may fight within a squared 100,000
        // (`0x600570`), else toward its caster jittered.
        use std::time::Duration;
        let run = |foe: bool, frames: usize| {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    Duration::from_millis(33),
                ))
                .insert_resource(Heights::row(&[0x40; 12]))
                .add_message::<crate::fight::Hit>()
                .add_message::<crate::homing_fires::Bursts>()
                .add_message::<crate::sfx::Play>()
                .add_message::<crate::sfx::PlayAt>()
                .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
                .add_systems(Update, home);
            let at = |x: f32| crate::iso::ground(x, 0.5);
            let world = app.world_mut();
            let caster = creature_at(world, 2, at(0.5), false);
            let dead = creature_at(world, 3, at(11.0), false);
            world.entity_mut(dead).insert(Dies::default());
            let next = foe.then(|| creature_at(world, 3, at(8.0), false));
            let fire = world
                .spawn((
                    HomingFire {
                        caster,
                        target: dead,
                        charge: 0.0,
                        left: casts::HOMING_FLIGHT,
                        direction: -Vec2::X,
                        rise: 0.0,
                        size: 10.0,
                        damages: [1.0, 0.0, 0.0, 0.0],
                        level: None,
                    },
                    Transform::from_translation(at(10.0) + Vec3::Y * 120.0),
                ))
                .id();
            for _ in 0..frames {
                app.update();
            }
            let world = app.world();
            let fire = world.get::<HomingFire>(fire).cloned();
            (fire, next, dead)
        };
        let (fire, next, _) = run(true, 1);
        assert_eq!(fire.map(|fire| fire.target), next);
        // None about it: its target stays the dead behind it, and it keeps on toward its caster,
        // where toward its dead target it would turn back by 3 radians a second.
        let (fire, _, dead) = run(false, 6);
        let fire = fire.expect("it flies on");
        assert_eq!(fire.target, dead);
        assert!(fire.direction.x < -0.95, "{:?}", fire.direction);
    }

    #[test]
    fn a_homing_fire_whose_target_is_taken_out_of_the_world_ends_with_no_burst_after_its_charge() {
        // docs/re/effects.md, "Shaddar's slaves": a homing flight of the flag `0x10000` ends its
        // system at once at its target's stamp that differs, which the charge's flags do not
        // test.
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(33),
            ))
            .insert_resource(Heights::row(&[0x40, 0x40, 0x40, 0x40]))
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::homing_fires::Bursts>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::PlayAt>()
            .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
            .add_systems(Update, home);
        let at = |x: f32, y: f32| crate::iso::ground(x, 0.5) + Vec3::Y * y;
        let caster = app.world_mut().spawn_empty().id();
        let [gone, stays] = [0; 2].map(|_| {
            app.world_mut()
                .spawn(GlobalTransform::from_translation(at(3.5, 0.0)))
                .id()
        });
        let mut fire = |target, charge| {
            app.world_mut()
                .spawn((
                    HomingFire {
                        caster,
                        target,
                        charge,
                        left: casts::HOMING_FLIGHT,
                        direction: Vec2::X,
                        rise: 0.0,
                        size: 30.0,
                        damages: [1.0, 0.0, 0.0, 0.0],
                        level: None,
                    },
                    Transform::from_translation(at(0.5, 120.0)),
                ))
                .id()
        };
        let (ends, charges, flies) = (fire(gone, 0.0), fire(gone, 0.2), fire(stays, 0.0));
        app.update();
        app.world_mut().despawn(gone);
        let mut bursts = 0;
        let mut run = |app: &mut App| {
            app.update();
            bursts += app
                .world()
                .resource::<Messages<crate::homing_fires::Bursts>>()
                .iter_current_update_messages()
                .count();
        };
        run(&mut app);
        let lives = |app: &App, fire| app.world().get_entity(fire).is_ok();
        assert!(!lives(&app, ends), "a fire in flight ends in that frame");
        assert!(lives(&app, charges), "a charging fire tests no target");
        assert!(lives(&app, flies));
        for _ in 0..8 {
            run(&mut app);
        }
        assert!(!lives(&app, charges), "it ends as its flight begins");
        assert!(lives(&app, flies));
        assert_eq!(bursts, 0);
    }

    #[test]
    fn a_guards_fire_sounds_as_it_leaves_and_as_it_bursts_and_a_big_demons_not() {
        // docs/re/effects.md, "The homing fires": 1164 plays 2091 at its charge's end and 2001 at
        // its burst; 910 plays neither.
        use std::time::Duration;
        for (kind, sounds) in [
            (opensacred_rules::particles::HomingKind::Guard, true),
            (opensacred_rules::particles::HomingKind::Demon, false),
        ] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    Duration::from_millis(33),
                ))
                .insert_resource(Heights::row(&[0x40, 0x40, 0x41, 0x40]))
                .add_message::<crate::fight::Hit>()
                .add_message::<crate::homing_fires::Bursts>()
                .add_message::<crate::sfx::Play>()
                .add_message::<crate::sfx::PlayAt>()
                .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
                .add_systems(Update, home);
            let at = |x: f32, y: f32| crate::iso::ground(x, 0.5) + Vec3::Y * y;
            let caster = app.world_mut().spawn_empty().id();
            let target = app
                .world_mut()
                .spawn(GlobalTransform::from_translation(at(16.0, 0.0)))
                .id();
            // Its charge ends at the second frame, and it flies along the row into the rock.
            app.world_mut().spawn((
                HomingFire {
                    caster,
                    target,
                    charge: 0.05,
                    left: casts::HOMING_FLIGHT,
                    direction: Vec2::X,
                    rise: 0.0,
                    size: 30.0,
                    damages: [1.0, 0.0, 0.0, 0.0],
                    level: None,
                },
                Transform::from_translation(at(1.6, 120.0)),
                crate::homing_fires::Flames(kind),
            ));
            let (mut left, mut burst) = (Vec::new(), Vec::new());
            for _ in 0..40 {
                app.update();
                let world = app.world();
                left.extend(
                    world
                        .resource::<Messages<crate::sfx::Play>>()
                        .iter_current_update_messages()
                        .map(|play| matches!(play.sound, crate::sfx::Of::Id(GUARDS_FIRE_LEAVES))),
                );
                burst.extend(
                    world
                        .resource::<Messages<crate::sfx::PlayAt>>()
                        .iter_current_update_messages()
                        .map(|play| matches!(play.sound, crate::sfx::Of::Id(GUARDS_FIRE_BURSTS))),
                );
            }
            let bursts = app
                .world_mut()
                .query::<&HomingFire>()
                .iter(app.world())
                .count();
            assert_eq!(bursts, 0, "{kind:?}: it burst at the rock");
            let expected = if sounds { vec![true] } else { vec![] };
            assert_eq!((left, burst), (expected.clone(), expected), "{kind:?}");
        }
    }

    #[test]
    fn a_rings_summoned_gods_child_is_common_with_its_wand() {
        let summoning = |creature, hired| Summoning {
            caster: Entity::PLACEHOLDER,
            creature,
            level: 20,
            side: 2,
            floor: None,
            left: SUMMONS,
            hired,
        };
        let (child, wand) = summoned(&summoning(145, true), (5, 7), 0);
        assert_eq!(child.rank, crate::fight::Rank::Common);
        assert_eq!(
            (child.creature, child.level, child.cells),
            (145, Some(20), vec![(5, 7)])
        );
        assert_eq!(wand, Some(1850));
        // Not hired, no wand; another type, none either.
        assert_eq!(summoned(&summoning(145, false), (5, 7), 0).1, None);
        assert_eq!(summoned(&summoning(76, true), (5, 7), 0).1, None);
    }

    #[test]
    fn a_flowers_leap_plays_its_clip_at_the_panthers_rate_by_its_reach() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::fight::Rules::default())
            .add_message::<crate::cast_sights::CreatureCast>()
            .add_systems(Update, begin);
        // An eiterblume's reach is 400 + 50·L at its level of the art, ⌊level/5⌋ + 1: 450 below
        // the level 5, 500 from 5, 550 from 10, beyond the rate's 500.
        let flowers: Vec<(Entity, f32)> = [(1, 1.4545), (5, 0.95), (10, 1.0)]
            .into_iter()
            .map(|(level, rate)| {
                let mut mind = Mind::new(
                    Vec3::ZERO,
                    0x1,
                    (true, false),
                    None,
                    [10.0, 20.0],
                    (186, 10),
                );
                mind.thinks.level = level;
                let cast = Casting::new(casts::FLOWER_LEAP, 0, Entity::PLACEHOLDER, Vec3::ZERO);
                (app.world_mut().spawn((cast, mind)).id(), rate)
            })
            .collect();
        app.update();
        for (flower, rate) in flowers {
            let clip = app.world().get::<ScriptClip>(flower);
            let played = clip.and_then(ScriptClip::rate).unwrap_or_default();
            assert!((played - rate).abs() < 1e-3, "{played} for {rate}");
        }
    }

    #[test]
    fn a_hired_creature_is_dismissed_as_its_master_dies_its_home_moved_from_afar() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Update, dismiss);
        let mind = || {
            Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (76, 10),
            )
        };
        let master = app.world_mut().spawn_empty().id();
        // One 700 from its home, one 300 from it.
        let [far, near] = [700.0, 300.0].map(|x| {
            app.world_mut()
                .spawn((
                    Summoned(master),
                    Hired,
                    mind(),
                    Transform::from_xyz(x, 0.0, 0.0),
                ))
                .id()
        });
        // While its master lives, nothing.
        app.update();
        assert!(app.world().get::<Hired>(far).is_some());
        app.world_mut().entity_mut(master).despawn();
        app.update();
        for (creature, home) in [(far, 700.0), (near, 0.0)] {
            let world = app.world();
            assert!(world.get::<Hired>(creature).is_none());
            assert!(world.get::<Summoned>(creature).is_none());
            let mind = world.get::<Mind>(creature).unwrap();
            assert_eq!((mind.home.x, mind.home.y), (home, 0.0));
        }
    }

    #[derive(Resource, Default)]
    struct Struck(Vec<Entity>);

    fn collect(mut hits: MessageReader<crate::fight::Hit>, mut struck: ResMut<Struck>) {
        struck.0.extend(hits.read().map(|hit| hit.target));
    }

    #[test]
    fn a_goblin_mages_ball_strikes_the_hero_and_her_follower_not_its_friends() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Struck>()
            .add_message::<crate::fight::Hit>()
            .add_systems(Update, (throw, collect).chain());
        let health = crate::fight::Health {
            current: 50,
            most: 50,
            level: 1,
        };
        let mind = |creature, side| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (creature, 10),
            );
            mind.side = side;
            mind
        };
        let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
        // A goblin mage of the monsters' side, the hero, a follower of hers of the townsfolk's and
        // a goblin by her, all where its ball lands, and another follower beyond its size.
        let caster = app
            .world_mut()
            .spawn((at(300.0), mind(127, 2), health))
            .id();
        let hero = app
            .world_mut()
            .spawn((at(0.0), crate::hero::Body::standing(), health))
            .id();
        let follower = app.world_mut().spawn((at(10.0), mind(679, 3), health)).id();
        app.world_mut().spawn((at(-10.0), mind(76, 2), health));
        app.world_mut().spawn((at(100.0), mind(679, 3), health));
        app.world_mut().spawn((
            Ball {
                caster,
                from: Vec3::new(300.0, 0.0, 0.0),
                to: Vec3::ZERO,
                flown: 1.0,
                damages: [1.0; 4],
                level: None,
                heal: None,
            },
            Transform::default(),
        ));
        app.update();
        assert_eq!(app.world().resource::<Struck>().0, vec![hero, follower]);
    }

    #[test]
    fn a_peaceful_goblin_mages_ball_heals_the_hero_by_it() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Struck>()
            .add_message::<crate::fight::Hit>()
            .add_systems(Update, (throw, collect).chain());
        let health = |current| crate::fight::Health {
            current,
            most: 50,
            level: 1,
        };
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (127, 10),
        );
        // A goblin mage of the townsfolk's side, peaceful to the hero.
        mind.side = 3;
        assert!(!mind.hostile());
        let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
        let caster = app.world_mut().spawn((at(300.0), mind, health(50))).id();
        let hero = app
            .world_mut()
            .spawn((at(0.0), crate::hero::Body::standing(), health(10)))
            .id();
        let heal = opensacred_data::tables::Spell {
            id: spells::HEALING,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            launch: 1,
            regeneration: [0, 0],
            effects: [[0, 0]; 13],
            values: [[20, 0], [0, 0], [0, 0]],
            caps: [0; 3],
            element: 0,
            classes: 0,
            flags: 0,
        };

        app.world_mut().spawn((
            Ball {
                caster,
                from: Vec3::new(300.0, 0.0, 0.0),
                to: Vec3::ZERO,
                flown: 1.0,
                damages: [1.0; 4],
                level: None,
                heal: Some(heal),
            },
            Transform::default(),
        ));
        app.update();
        assert!(app.world().resource::<Struck>().0.is_empty());
        let healed = app.world().get::<crate::fight::Health>(hero).unwrap();
        assert_eq!(healed.current, 30);
    }

    #[test]
    fn a_casts_object_saved_goes_on_by_its_casters_name_in_its_look() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut saved = App::new();
        saved.add_plugins(NamesPlugin);
        let guard = saved.world_mut().spawn(Named(Id::Placed(3))).id();
        let hero = saved.world_mut().spawn(Named(Id::Hero)).id();
        let gone = saved.world_mut().spawn_empty().id();
        let fire = HomingFire {
            caster: guard,
            target: hero,
            charge: 0.2,
            left: 3.0,
            direction: Vec2::X,
            rise: 0.0,
            size: 30.0,
            damages: [1.0, 2.0, 0.0, 0.0],
            level: None,
        };
        let at = Vec3::new(1.0, 2.0, 3.0);
        saved.world_mut().spawn((
            fire.clone(),
            Transform::from_translation(at),
            crate::homing_fires::Flames(opensacred_rules::particles::HomingKind::Guard),
        ));
        // One of a caster that no save names, which the load leaves out.
        saved.world_mut().spawn((
            Flame {
                caster: gone,
                wait: 0.5,
                left: 2.0,
                cooldown: 0.0,
                damages: [0.0; 4],
                level: None,
                size: 40.0,
                moving_only: false,
            },
            Transform::default(),
            Visibility::Hidden,
        ));
        let mut refs = Refs::default();
        let objects = saved_objects(saved.world_mut());
        let objects = mapped(
            objects,
            &mut Saving {
                world: saved.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &objects)).unwrap();
        let (refs, objects): (Refs, Vec<SavedCastObject>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..5).map(|_| ()));
        let guard = loaded.world_mut().spawn(Named(Id::Placed(3))).id();
        let hero = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let objects = mapped(
            objects,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        objects_again(loaded.world_mut(), objects);
        let world = loaded.world_mut();
        let mut fires = world.query::<(&HomingFire, &Transform, &crate::homing_fires::Flames)>();
        let made: Vec<_> = fires
            .iter(world)
            .map(|(fire, place, flames)| (fire.clone(), place.translation, flames.0))
            .collect();
        assert_eq!(
            made,
            [(
                HomingFire {
                    caster: guard,
                    target: hero,
                    ..fire
                },
                at,
                opensacred_rules::particles::HomingKind::Guard
            )]
        );
        assert_eq!(world.query::<&Flame>().iter(world).count(), 0);
    }
}
