//! The creatures' casts (docs/re/ai.md, "The creatures' spells"; #1852): a caster's decision in
//! its melee (`opensacred_rules::minds::Mind::cast`) orders a cast ([`Casting`]), whose clip of
//! its spell and type plays at the creature's speed ([`begin`]), whose spell acts at its share of
//! the clip ([`act`]) at a creature's level of it (`fight::Rules::creature_spell_level`), and
//! whose clip's end gives the creature its melee again from its start ([`end`]).
//!
//! Each kind of spell acts in a module of its own: the hero's spells ([`hero_spells`]), the
//! summons and raisings ([`summons`]), the creatures' own homing fires ([`homing`]), eye lasers
//! ([`lasers`]), flames ([`flames`]), aura ([`auras`]), fire bolt and ball ([`balls`]), and the
//! pseudo-spells of what a creature makes of its own ([`pseudo`]); the scripts' casts in
//! [`scripts`] (#1871), the saves' objects in [`saves`] (#3769).

use bevy::ecs::system::SystemParam;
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

mod auras;
mod balls;
mod flames;
mod hero_spells;
mod homing;
mod lasers;
mod pseudo;
mod saves;
mod scripts;
mod summons;

pub(crate) use auras::*;
pub(crate) use balls::*;
pub(crate) use flames::*;
pub(crate) use hero_spells::*;
pub(crate) use homing::*;
use lasers::*;
pub(crate) use pseudo::*;
pub(crate) use saves::*;
pub(crate) use scripts::*;
pub(crate) use summons::*;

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

    #[cfg(test)]
    pub(crate) fn spell(&self) -> u16 {
        self.spell
    }

    #[cfg(test)]
    pub(crate) fn target(&self) -> Entity {
        self.target
    }
}

/// Begins each cast's clip: its slot by spell and type, its spell acting at the spell's share
/// (`0x521D60`); a flower's leap's at the panther's rate by its reach (`0x50A02D`); a trap's
/// its model's (`casts::trap_clip`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn begin(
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
    (mut sights, mut made, mut sounds, mut speak): (
        MessageWriter<crate::cast_sights::CreatureCast>,
        MessageWriter<crate::events::Made>,
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::voices::Speak>,
    ),
) {
    for (entity, mut cast, mind, combat, rank, npc) in &mut casting {
        if cast.begun {
            continue;
        }
        cast.begun = true;
        made.write(crate::events::Made {
            maker: entity,
            art: cast.spell,
            level: rules.creature_spell_level(
                mind.level,
                rank.map_or(crate::fight::Rank::Common, |rank| rank.0),
            ),
        });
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
        // The caster's fixed cast line, if its type has one (`0x51D438`, `0x6852B0` special 1).
        speak.write(crate::voices::Speak {
            speaker: entity,
            group: crate::voices::CAST,
        });
        // The spell's cast sound (`0x51E110`; docs/re/sound.md, "Spells and arts"), placed at
        // the target for healing and at the caster for every other spell.
        let cast_at = if cast.spell == casts::HEAL {
            cast.target
        } else {
            entity
        };
        for &id in crate::art_sounds::cast(cast.spell) {
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(id),
                at: Some(cast_at),
                rate: (0.5, crate::sfx::Roll::None),
            });
        }
        // Its cast's sights in its hands (`0x51E110`; `cast_sights`), on its clip's rate.
        let cast_rate = opensacred_rules::arts::cast_rate(
            combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast),
        );
        sights.write(crate::cast_sights::CreatureCast {
            caster: entity,
            spell: cast.spell,
            rate: cast_rate,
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
        } else if matches!(
            cast.spell,
            casts::SPIDER_SHOT | casts::DRAGON_FIRE | casts::GHOUL_FIREBALL | casts::SPIT
        ) {
            // State-9 coming-on pseudo-spells play at rate 1.0 and blend 0.25 (`0x4E3464`).
            ScriptClip::special_cast(slot, played)
        } else {
            // Spells 1..=72 play at cast speed (`+0x3E / 100`) and blend 0.2 (`0x51E110`,
            // `0x521C14`).
            ScriptClip::casting(slot, played, cast_rate)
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
/// other spell that the game follows as its own function tells. The act clears the caster's
/// `+0x200` bit `0x10` (`opensacred_rules::minds::Mind::cast_acts`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its components"
)]
fn act(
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
        (With<ClipActs>, Without<Dies>),
    >,
    arts: Option<Res<crate::arts::HeroArts>>,
    mut acts: Acts,
) {
    for (entity, cast, at, (mut mind, way), rank, (combat, arms), clip) in &mut acting {
        acts.commands.entity(entity).remove::<ClipActs>();
        mind.thinks.cast_acts();
        let caster = Caster {
            entity,
            cast,
            at,
            mind: &mind,
            way,
            rank,
            combat,
            arms,
            clip,
            arts: arts.as_deref(),
        };
        if cast.spell == casts::FLOWER_LEAP {
            leap(&mut acts, &caster);
        } else if casts::throws_trap(cast.spell) {
            trap(&mut acts, &caster);
        } else if cast.spell == casts::SPIT {
            spit(&mut acts, &caster);
        } else if cast.spell == casts::SPIDER_SHOT {
            spider_shot(&mut acts, &caster);
        } else if cast.spell == casts::DRAGON_FIRE {
            dragon_fire(&mut acts, &caster);
        } else if let Some(spelled) = spell_of(&acts, &caster) {
            // The spell's act sound (`0x522480`; docs/re/sound.md, "Spells and arts");
            // `FAN_OF_FLAMES` (71) and `DEMON_FIRE` (50) play theirs inside their own handlers.
            if !matches!(spelled.spell, casts::FAN_OF_FLAMES | casts::DEMON_FIRE) {
                for &id in crate::art_sounds::act(spelled.spell) {
                    acts.sounds.write(crate::sfx::Play {
                        sound: crate::sfx::Of::Id(id),
                        at: Some(entity),
                        rate: (0.5, crate::sfx::Roll::None),
                    });
                }
            }
            match spelled.spell {
                spells::FIREBALL => fireball(&mut acts, &caster, &spelled),
                spells::WHIRLWIND | spells::SPLINTERS => fan(&mut acts, &caster, &spelled),
                spells::LIGHTNING => lightning(&mut acts, &caster, &spelled),
                spells::STONE | casts::CAGE => hold(&mut acts, &caster, &spelled),
                casts::HEAL => heal(&mut acts, &caster, &spelled),
                casts::FIRE_SKIN | casts::STONE_SKIN => skin(&mut acts, &caster, &spelled),
                spells::TELEPORT => teleport(&mut acts, &caster, &spelled),
                spells::SPIRAL => spiral(&mut acts, &caster, &spelled),
                spells::PURGATORY => purgatory(&mut acts, &caster, &spelled),
                spells::THORNS => thorns(&mut acts, &caster, &spelled),
                spells::BUBBLE => bubble(&mut acts, &caster, &spelled),
                casts::HOLY_LIGHT | casts::BLADES => strikes_about(&mut acts, &caster, &spelled),
                casts::HOLY_SHIELD => holy_shield(&mut acts, &caster, &spelled),
                casts::CHAIN => chain(&mut acts, &caster, &spelled),
                casts::GUARDS_FIRE => guards_fire(&mut acts, &caster, &spelled),
                casts::FAN_OF_FLAMES => fan_of_flames(&mut acts, &caster, &spelled),
                casts::SUMMON => call(&mut acts, &caster, &spelled),
                casts::RAISING => raise_nearest(&mut acts, &caster, &spelled),
                casts::RINGS => rings(&mut acts, &caster, &spelled),
                casts::SPRINTERS_AURA => aura(&mut acts, &caster, &spelled),
                FIRE_BOLT => fire_bolt(&mut acts, &caster, &spelled),
                BALL => ball(&mut acts, &caster, &spelled),
                casts::EYE_LASERS => eye_lasers(&mut acts, &caster, &spelled),
                casts::DEMON_FIRE => demon_fire(&mut acts, &caster, &spelled),
                spells::METEORS => meteors(&mut acts, &caster, &spelled),
                _ => {}
            }
        }
    }
}

/// What a creature's cast reaches as it acts ([`act`]): the places, the effects and the bones it
/// reads, the ground, the weather, the clips, the rules and the dice, and what it makes and sends.
#[derive(SystemParam)]
struct Acts<'w, 's> {
    /// The commands that make the casts' objects.
    commands: Commands<'w, 's>,
    /// The places of the casts' targets.
    places: Query<'w, 's, &'static GlobalTransform>,
    /// The effects that each target bears.
    held: Query<'w, 's, Option<&'static crate::effects::Effects>>,
    /// Other creatures' minds, for big-type checks when a turned stone acts (`0x52494F`).
    target_minds: Query<'w, 's, &'static crate::ai::Mind, Without<ClipActs>>,
    /// The creatures' children, among which their bones are found.
    children: Query<'w, 's, &'static Children>,
    /// The bones' names and places.
    bones: Query<'w, 's, (&'static Name, &'static GlobalTransform)>,
    /// The items worn, which the bones' search passes over.
    worn: crate::making::Worn<'w, 's>,
    /// The ground's heights and the cells that may be walked on.
    heights: Res<'w, Heights>,
    /// The weather, which a big demon's fire jolts.
    weather: Option<ResMut<'w, crate::weather::Weather>>,
    /// The sounds at their makers.
    sounds: MessageWriter<'w, crate::sfx::Play>,
    /// The clips, by whose length a flower's leap is timed.
    animations: Res<'w, Assets<AnimationClip>>,
    /// The fight's rules: the creatures' spells' levels and damages.
    rules: Res<'w, crate::fight::Rules>,
    /// The spells' rolls.
    dice: ResMut<'w, crate::spells::Dice>,
    /// The bolts launched.
    launches: MessageWriter<'w, crate::bolts::Launch>,
    /// The strikes landed at once.
    hits: MessageWriter<'w, crate::fight::Hit>,
    /// The creatures' health, which a heal raises.
    healths: Query<'w, 's, &'static mut crate::fight::Health>,
    /// The sounds at points.
    points: MessageWriter<'w, crate::sfx::PlayAt>,
    /// The spits sent.
    spat: MessageWriter<'w, crate::spits::Spat>,
    /// The small fires made.
    small_fires: MessageWriter<'w, crate::fx::SmallFire>,
}

/// A creature whose cast acts, as [`act`] reads it.
#[derive(Clone, Copy)]
struct Caster<'a> {
    /// The caster.
    entity: Entity,
    /// Its cast.
    cast: &'a Casting,
    /// Its place and its turn.
    at: &'a Transform,
    /// Its mind: its type, its level and its side.
    mind: &'a Mind,
    /// Its place in the others' way, with its level.
    way: &'a InTheWay,
    /// Its rank, a common's where it has none.
    rank: Option<&'a crate::fight::Ranked>,
    /// Its fight's values: its spells' multipliers, its cast's speed and its attributes.
    combat: Option<&'a crate::fight::Combat>,
    /// Its arms, by which its skills are found.
    arms: Option<&'a crate::npcs::Arms>,
    /// The clip of its cast.
    clip: Option<&'a ScriptClip>,
    /// The hero's arts, whose tables hold the spells' records.
    arts: Option<&'a crate::arts::HeroArts>,
}

/// A cast's spell as it acts ([`spell_of`]).
struct Spelled<'a> {
    /// The spell that acts, the fire ghoul's fireball's the fireball.
    spell: u16,
    /// Its record.
    record: &'a opensacred_data::tables::Spell,
    /// The creature's level of it.
    level: u32,
    /// Its damages by kind.
    damages: [f32; 4],
    /// The caster's place.
    here: Vec3,
    /// The target's place, where it has one.
    target: Option<Vec3>,
    /// The target's place, else the order's point.
    toward: Vec3,
    /// The line from the caster to there, on the ground.
    line: Vec2,
    /// That line's direction, else the caster's facing.
    direction: Vec2,
}

/// The spell that a caster's cast makes act, at the creature's level of it and its damages,
/// along the line to its target's place; none where the tables lack the spell or the fire
/// ghoul's level makes none.
fn spell_of<'a>(acts: &Acts, caster: &Caster<'a>) -> Option<Spelled<'a>> {
    let Caster {
        entity,
        cast,
        at,
        mind,
        rank,
        combat,
        arts,
        ..
    } = *caster;
    // The fire ghoul's fireball strikes as the spell's (`0x5ABD80`'s hit `0x5AC015`).
    let spell = if cast.spell == casts::GHOUL_FIREBALL {
        spells::FIREBALL
    } else {
        cast.spell
    };
    let record = arts?.tables.spells.iter().find(|s| s.id == spell)?;
    let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
    // The fire ghoul's fireball at a fifth of its level, none below 5 (`0x4E3A84`, #3262).
    let level = if cast.spell == casts::GHOUL_FIREBALL {
        casts::ghoul_fireball_level(mind.level)?
    } else {
        acts.rules.0.creature_spell_level(mind.level, rank)
    };
    let factor = acts.rules.0.creature_spell_damage(level);
    let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
    let damages = bolt_damages_by(
        record,
        i32::try_from(level).unwrap_or(1),
        multipliers,
        factor,
    );
    let here = at.translation;
    let target = acts
        .places
        .get(cast.target)
        .map(GlobalTransform::translation)
        .ok();
    let toward = target.unwrap_or(cast.point);
    let line = (toward - here).xz();
    let direction = line
        .try_normalize()
        .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
    info!(
        "creature_casts: {entity} casts {} at {toward} with {damages:?}",
        cast.spell
    );
    Some(Spelled {
        spell,
        record,
        level,
        damages,
        here,
        target,
        toward,
        line,
        direction,
    })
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

/// The creatures' casts.
pub struct CreatureCastsPlugin;

impl Plugin for CreatureCastsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingCasts>()
            .add_message::<crate::events::Made>()
            .add_systems(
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
                    .after(crate::frame::Step::Models)
                    .in_set(Playing)
                    .in_set(crate::frame::Unpaused),
            );
    }
}

#[cfg(test)]
mod tests;
