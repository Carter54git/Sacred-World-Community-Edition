//! The fight as the game plays it (docs/re/fight.md): the creatures' values, health and
//! regeneration as components, the hero's experience and the balance's values as resources, the
//! systems that resolve the hits and the strikes from nobody, regenerate the creatures and raise
//! the hero's level, the terror of the hero's items, which fells the creatures its look takes
//! (#1125), the Dwarf's frenzy and the Vampiress's bloodlust, the command `kill`, and the
//! damages' numbers over the targets. The formulas are the rules' (`opensacred_rules::fight`).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use opensacred_data::tables::{Balance, Creature};
use opensacred_rules::fight::rare::Rare;
pub use opensacred_rules::fight::{
    BOSS_TAG, HERO_LEVEL, Holds, ItemValues, Kind, Landing, Played, Raise, Rank, Templates, Word,
    caster_here, combat, creature_earns, experience_with, fill_level, filled_level, foe,
    hero_health_held, hero_skills, level_start, most_health, most_health_held, object_strikes,
    regeneration, scripted_level, skills, tagged_level, takes_on,
};
use opensacred_rules::fight::{
    HurledAt, Side, against_class, armour_comment, art_landed, poisons, range_factor,
    strike_landed, sure_landed, weapon_comment, weapons_factor, weighed,
};
use opensacred_rules::kills::{self, Bonus, Earner, Gains, Killer};
use opensacred_rules::potions;

use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::hero::Body;
use crate::npcs::Dies;
use crate::spawning::Rng;

/// A hit of a strike (`0x4EA3F0`, which the strike `0x4EA1F0` calls as it lands, the event 5):
/// its attacker, its target and its share of the strike, 0.5 for each hit of two (docs/re/fight.md,
/// "Melee: the AI's state 4", "A strike's resolution"), whether it is a hit at range, an
/// arrow's (`arrows`), with the bow in its attacker's hand (`0x5BB010`), and for a strike of a
/// combat art of the second table its level in play, its factor the share (`making`, #509); its
/// record's fixed damages, kind and second word, which the resolution asks ([`Hit::marks`],
/// [`Hit::ticks`]; docs/re/fight.md, "The strikes' kinds").
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub attacker: Entity,
    pub target: Entity,
    pub share: f32,
    pub ranged: bool,
    pub art: Option<u32>,
    /// The record's fixed damages of the four kinds (`+0x0C` to `+0x12`) in place of the
    /// attacker's (the event 5's, as the Vampiress's claw jump and the Seraphim's bolts send
    /// them), which land without the hit chance's roll; four that come to 0 leave the attacker's
    /// own strike ([`Hit::fixed_damages`]).
    pub fixed: Option<[f32; 4]>,
    /// The record's kind (`+0x14`).
    pub kind: Kind,
    /// The record's second word (`+0x18`).
    pub word: Word,
    /// Whether it is the strike of a spell's object that asks its target's magic defence first
    /// (`0x561860`, the sets' M17, #2277; `opensacred_rules::spells::warded`), which may turn it
    /// aside whole.
    pub ward: bool,
    /// Whether it is the strike of an effect's object, a spell's or another FX object's
    /// (`0x5ABD80` at `0x5ABE3F`–`0x5ABE5D`), whose record names the object for its weapon, of the
    /// category 12: it plays no sound at its target and calls no line of the struck one
    /// (`0x5320D2`, `0x532745`; docs/re/sound.md, "The weapons", #3471).
    pub object: bool,
    /// The weapon item type (`items.pak` slot) carried by a hurled weapon or an arrow from throw
    /// or shot to impact (`0x56B32F`, `0x5BD2D0`), none for strikes using the striker's current
    /// weapon in hand.
    pub weapon: Option<u32>,
}

impl Hit {
    /// Its fixed damages where their four come to more than 0 (`opensacred_rules::fight::fixed_damages`).
    pub fn fixed_damages(&self) -> Option<[f32; 4]> {
        opensacred_rules::fight::fixed_damages(self.fixed)
    }

    /// The thrown item's own damages of a record of the kind 3 ([`Kind::Hurled`]).
    pub fn hurled(&self) -> Option<[f32; 4]> {
        self.kind.hurled()
    }

    /// Whether a death by it marks the struck one ([`Kind::marks`], [`KnockMarks::SECOND`]).
    pub fn marks(&self) -> bool {
        self.kind.marks()
    }

    /// Whether it is an effect's tick ([`Word::ticks`]).
    pub fn ticks(&self) -> bool {
        self.word.ticks()
    }

    /// Whether its second word skips DoT triggers ([`Word::skips_dot_triggers`]).
    pub fn skips_dot_triggers(&self) -> bool {
        self.word.skips_dot_triggers()
    }

    /// Whether its record carries a weapon for stun weighing (`opensacred_rules::fight::carries_weapon`).
    pub fn carries_weapon(&self, wields: bool) -> bool {
        opensacred_rules::fight::carries_weapon(
            self.kind,
            self.word,
            self.fixed,
            self.object,
            wields,
        )
    }

    /// How its roll is asked (`opensacred_rules::fight::landing`).
    pub(crate) fn landing(&self) -> Landing {
        opensacred_rules::fight::landing(self.kind, self.fixed, self.art)
    }
}

/// A strike from nobody, an attacker's id of 0: a fire smoke's or a bursting geyser's (`fx`,
/// #2518), a ghost's of the scripts' field (`pill_fields`), a fence's of lightning
/// (`laser_fences`, #2916), a slave's of Shaddar's (`shaddar_slaves`, #2919) or a glance of the
/// Gladiator's 1016 (`glance`), of fixed damages, sure ([`burn`]).
#[derive(Message, Clone, Copy, Debug)]
pub struct Burn {
    pub target: Entity,
    pub damages: [f32; 4],
}

/// A creature slain outright, its health set to 0 and its AI's state to 9, dead, with no strike:
/// the zhadum's kill (`zhadums`, `0x5B2285`; [`slay`]).
#[derive(Message, Clone, Copy, Debug)]
pub struct Slay {
    pub target: Entity,
}

/// A creature's sudden death at `killer`'s hands, or at nobody's, of no strike: the event 9
/// that the pentagram sends a creature of a level at or below its value 1 from its caster
/// (`0x5AC80A`; `spells`), and that the end of the Vampiress's night form and the hero's return
/// home after its death send its raised dead from nobody (`0x530C6C`, `0x54134E`;
/// `followers::RaisedEnd`, #4047); [`die_suddenly`].
#[derive(Message, Clone, Copy, Debug)]
pub struct SuddenDeath {
    pub killer: Option<Entity>,
    pub target: Entity,
}

/// A creature dead suddenly that leaves no body ([`die_suddenly`]): hidden at once, and destroyed
/// once [`VANISHES_AFTER`] frames of the play have run, by which every reader of the deaths has
/// seen it (`undead::Destroyed`).
#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct Vanishes(u8);

/// The frames of the play after which a creature dead suddenly is destroyed ([`Vanishes`]).
const VANISHES_AFTER: u8 = 3;

/// The dice of the strikes.
#[derive(Resource)]
pub(crate) struct Dice(Rng);

#[cfg(test)]
impl Dice {
    /// The dice of the fixed seed 0, for the tests of other modules.
    pub(crate) fn fixed() -> Self {
        Self(Rng::of(0, 0, 0))
    }
}

/// The Dwarf's creature type (docs/02 §6.2).
const DWARF: u32 = 8;
/// The sound of the hero's level-up (`LEVELUP01`).
const LEVEL_UP_SOUND: u32 = 7002;
/// The sound of a life leech, at the struck one (`SPELL_LASER`, `0x570BC3`).
const LEECH_SOUND: u32 = 2074;
/// The magic lore (`MK…`), the skill by which a caster's level weighs against a magic defence.
const MAGIC_LORE: u8 = 14;

/// The hero's experience, its level and the points its levels gave
/// (`opensacred_rules::fight::Experience`).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq, Deref, DerefMut)]
pub struct Experience(pub opensacred_rules::fight::Experience);

/// The balance's values that the fight takes (`opensacred_rules::fight::Rules`).
#[derive(Resource, Clone, Debug, Default, PartialEq, Deref)]
pub struct Rules(pub opensacred_rules::fight::Rules);

impl Rules {
    /// The rules of the balance `balance` on `difficulty` (#1086), the original's values where it
    /// lacks them, under the hero's table `hero` (`tables::Tables::hero`).
    pub fn at(
        balance: Option<&Balance>,
        hero: &opensacred_rules::hero::Hero,
        difficulty: opensacred_rules::drops::Difficulty,
    ) -> Self {
        Self(opensacred_rules::fight::Rules::at(balance, difficulty).with_hero(hero))
    }
}

/// A creature type's values of `Creature.pak` that its fight takes
/// (`opensacred_rules::fight::Base`), a component of the hero's, which its level-up takes.
#[derive(
    Component,
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Deref,
    serde::Serialize,
    serde::Deserialize,
)]
// Named apart from another saved type of its name, which the saves' layout test traces by
// name (#2306); RON writes no struct names.
#[serde(rename = "CreatureBase")]
pub struct Base(pub opensacred_rules::fight::Base);

impl Base {
    pub fn of(creature: &Creature) -> Self {
        Self(opensacred_rules::fight::Base::of(creature))
    }

    /// A new hero's of `creature` under the hero's table's `skills`
    /// (`opensacred_rules::fight::Base::hero`).
    pub fn hero(creature: &Creature, skills: &opensacred_rules::hero::Skills) -> Self {
        Self(opensacred_rules::fight::Base::hero(creature, skills))
    }
}

/// What the hero holds and wears, a component of the hero's, which its level-up takes: its
/// template's items as it is made (`npcs::Npcs::hero_holds`), then the items in its hands and in
/// its equipment's slots as they change (`arsenal`, `equipment::refit`).
#[derive(Component, Clone, Debug, Default, PartialEq, Deref)]
pub struct Holding(pub Holds);

/// A creature's attack, defence, damage and resistances and its attack speed
/// (`opensacred_rules::fight::Combat`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Deref)]
pub struct Combat(pub opensacred_rules::fight::Combat);

/// The hero's attack speed (`0x584FE0`), quickened by the Dwarf's frenzy and scaled by
/// `Kampfdaemonbremse` on the Daemon while an effect keyed by 1097 holds.
pub(crate) fn attack_speed(
    combat: Option<&Combat>,
    frenzy: Option<&Frenzy>,
    (kind, effects, rules): (u32, Option<&crate::effects::Effects>, Option<&Rules>),
) -> f32 {
    let holds =
        effects.is_some_and(|effects| effects.holds_any(&[opensacred_rules::arts::BATTLE_FORM]));
    let brake = opensacred_rules::arts::daemon_brake(
        kind,
        holds,
        rules.map_or(1.0, |rules| rules.daemon_brake()),
    );
    combat.map_or(100.0, |combat| {
        opensacred_rules::arts::quickened(
            combat.speed,
            frenzy.map_or(0.0, |frenzy| frenzy.0),
            brake,
        )
    })
}

/// The Dwarf's frenzy (the creature's float `+0x584`): with the effect of his 1082 his strikes
/// raise it and it falls by the frame, and it quickens his attack (`opensacred_rules::arts::
/// quickened`); 0 without the effect.
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize,
)]
pub struct Frenzy(pub f32);

impl bevy::ecs::entity::MapEntities for Frenzy {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The Dwarf's frenzy, which a save keeps (#3767).
impl crate::doings::Saves for Frenzy {
    type Saved = Frenzy;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// The Vampiress's bloodlust (the creature's float `+0x584`, as the Dwarf's [`Frenzy`]): her
/// strikes in her night form raise it and draw more health by it (`opensacred_rules::arts::
/// bloodlust_damage`), by day they set it to 0, and it falls by the frame.
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize,
)]
pub struct Bloodlust(pub f32);

impl bevy::ecs::entity::MapEntities for Bloodlust {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The Vampiress's bloodlust, which a save keeps (#3767).
impl crate::doings::Saves for Bloodlust {
    type Saved = Bloodlust;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A creature's rank, a fill's boss or champion (`opensacred_rules::fight::Rank`).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ranked(pub Rank);

/// A boss, a champion or a creature of a champion's levelling not hostile to the hero, whose
/// levelling waits for its first strike or hit (`0x56B130`, `0x550E50`, #630): the hero's look
/// levels the hostile ones by the hero's level (`0x547377`), which the game does as it makes them
/// (docs/decisions/fight.md, "Bosses and champions levelled when made"), but not the others, which
/// stay at the marker level 1 until they take their first opponent's, or the hero's at a boss's or
/// champion's decision at range ([`DecidesAtRange`]); and whether its type is big
/// (`Creature.pak` flag `0x02`), which its sector's highest level does not hold
/// (`npcs::first_fight`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unfought {
    pub big: bool,
}

impl bevy::ecs::entity::MapEntities for Unfought {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A levelling that waits for its first fight, which a save keeps, so that a creature that
/// has fought before the save is not levelled again after its load (#3767).
impl crate::doings::Saves for Unfought {
    type Saved = Unfought;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A decision at range of a boss or a champion, its AI's state 8's sub-state 0 (`ai::pursue`,
/// `opensacred_rules::minds::Mind::decided_at_range`), by which one still [`Unfought`] takes the
/// local hero's level whatever its target (`0x4DC48F`, `0x4DC4AC`; `npcs::first_fight`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecidesAtRange {
    /// The creature that decided.
    pub creature: Entity,
    /// The hero by whose level it is levelled.
    pub hero: Entity,
}

/// What a creature is worth: `Creature.pak`'s experience `a + E·b` (`+0x08`, `+0x0A`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Worth(pub [u16; 2]);

/// The experience of a creature that is no hero (its stats' `+0x0C`), which its kills raise
/// (`npcs::earn`, #690): the start of its level when the level's setter last set it
/// (`opensacred_rules::fight::level_start`), so that it is kept only once the creature kills.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Points(pub u64);

/// A strike resolved at its target (`0x56B130`, the creature events' handler `0x52E590`'s event
/// 5): its target, the damage it did, 1 or more for a hit and 0 for a miss, a strike paid in
/// gold, a hold or Shaddar's ward, and the target's
/// most health, which the blows' sights take (`blow_sights`: the bleed and the parade); and its
/// shooter where it is a shot of a ranged weapon, an arrow's or a gun's, whose record carries the
/// weapon (`0x427ED0`'s kinds 7, 12, 13 and 14), by which a walking creature struck from afar
/// stops (`hit_clips`, #3708).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Struck {
    pub target: Entity,
    /// Its attacker, none for nobody's strike (an effect's).
    pub attacker: Option<Entity>,
    pub damage: u32,
    /// The target's health after it.
    pub health: u32,
    pub most: u32,
    pub shooter: Option<Entity>,
    /// What of each kind of damage came through the target's resistances, before the sum's
    /// factors that make `damage` (`opensacred_rules::fight::Landed::through`), none for a miss.
    pub through: Option<[f32; 4]>,
}

/// The Daemon's creature type (`0x4D22B0`), the only type whose weapon magic multiplier
/// scales set 64's bolts (`0x535560`).
const DAEMON_CREATURE: u32 = 9;

/// A hit of the hero's of any kind that its struck one lives through, a miss, an arrow, an art's
/// strike, an effect's object's and an effect's tick among them, after the open wound's rolls,
/// where the hero holds a set's flag that acts on such hits (the event 5's handler, from
/// `0x53533D`; docs/re/sets.md, "The blows' fireball and bolts"): the hero, the struck one, its
/// level, its spells' damage multipliers, its `0x4D22B0` magic multiplier for set 64's bolts, and
/// whether it is the strike of an effect's object ([`Hit::object`]).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct SetBlow {
    pub attacker: Entity,
    pub target: Entity,
    pub level: u32,
    pub multipliers: [f32; 4],
    /// The struck creature's `0x4D22B0` weapon magic multiplier (`combat.0.multipliers[2]` when
    /// the struck creature is a type-9 Daemon, else `1.0`).
    pub daemon_magic: f32,
    pub object: bool,
}

/// The [`SetBlow`] of `strike`, which its struck one lives through: none where the hero holds no
/// set's flag that acts on blows, or where the struck one holds `+0x200` bit `0x10`, whose handler
/// returns before (`0x534FB2`).
fn set_blow(strike: &Strike, around: &Around) -> Option<SetBlow> {
    use opensacred_rules::set_bonuses::{BOLTS, FIREBALLS};
    let sets = &strike.striker.holding?.0.sets;
    if sets.flags & (FIREBALLS | BOLTS) == 0 || spared(strike, around) {
        return None;
    }
    let struck_creature = if strike.struck.hero {
        around.hero_arts.as_deref().map_or(0, |arts| arts.kind)
    } else {
        strike.struck.mind.map_or(0, |mind| mind.creature)
    };
    let daemon_magic = if struck_creature == DAEMON_CREATURE {
        strike.struck.combat.0.multipliers[2]
    } else {
        1.0
    };
    Some(SetBlow {
        attacker: strike.hit.attacker,
        target: strike.hit.target,
        level: strike.struck.level,
        multipliers: strike.struck.combat.0.spells,
        daemon_magic,
        object: strike.hit.object,
    })
}

/// The shooter of a hit where it is a shot of a ranged weapon ([`Struck::shooter`]): an arrow's or a
/// gun's, of no fixed damages, where a spit's carries its own.
fn shooter(hit: &Hit) -> Option<Entity> {
    (hit.ranged && hit.fixed_damages().is_none()).then_some(hit.attacker)
}

/// A creature killed by another that is no hero (#690), the hero's follower too, whose kill a
/// raised dead's raising chains (`followers`, #4354), or a player's hero killed by a creature: the
/// killer, the victim, what the victim was worth, its level and its rank, whether the killer earns
/// its experience (the event `0x10D`, `0x5311F5`), and the amount of a hero's kill.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kill {
    pub killer: Entity,
    pub victim: Entity,
    pub worth: Worth,
    pub level: u32,
    pub rank: Rank,
    /// Whether the killer earns the victim's experience: not the hero's follower by a strike,
    /// whose kill's experience goes to the hero (docs/re/fight.md, "Who is sent the
    /// experience"), nor one of a victim of no worth.
    pub earns: bool,
    /// What a player's hero killed is worth to its killer as it is, in place of a creature's
    /// reckoning (`opensacred_rules::fight::hero_killers_experience`).
    pub fixed: Option<u32>,
}

/// A player's hero knocked down by a heavy blow (`0x56E366`–`0x56E8CC`, #2311): the seconds it
/// still lies, where its attacker struck from, and how far its fall has thrown it
/// (`knock_down`). It lies held (`+0x200` bit `0x40000`) as [`crate::knock_down::KnockHeld`]
/// holds it: every blow's damage is 0 and its foes stand off from it (#4373).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Downed {
    pub left: f32,
    pub from: Vec3,
    pub thrown: f32,
}

/// A player's hero knocked back by a whirlwind's strike or a dash (the event of the kind 3,
/// `0x531AF7`): its sender (`+0x259`), from whose place of each step it slides, and how far it
/// still slides (`+0x24D`), which each new knock sets anew (`knock_down::slide`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pushed {
    /// Its sender, from whose place it slides (`+0x259`).
    #[serde(default = "placeholder_entity", with = "crate::names::required")]
    pub by: Entity,
    /// How far it has still to slide, in world units (`+0x24D`).
    pub left: f32,
}

/// Default sender for [`Pushed`] when loading a save of version 141 or earlier, whose fixed
/// position carried no sender entity.
fn placeholder_entity() -> Entity {
    Entity::PLACEHOLDER
}
impl bevy::ecs::entity::MapEntities for Downed {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Downed {
    type Saved = Downed;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl bevy::ecs::entity::MapEntities for Pushed {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.by = mapper.get_mapped(self.by);
    }
}

impl crate::doings::Saves for Pushed {
    type Saved = Pushed;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A creature's marks of the creature's `+0x2B7` bits `0x80` and `0x100` ([`Self::FIRST`],
/// [`Self::SECOND`]): a player's hero's first and second knock-downs, after which it falls no more
/// (`0x56E366`–`0x56E8CC`), cleared where its health is whole in a settlement (`0x54808A`); the
/// second, the bit 1 of `+0x2B8`, a death by a strike whose record's kind is not 0 sets too, on
/// any creature ([`Hit::marks`], `0x532AF5`), so that its dying roll of the blood fountain takes
/// 30 rather than 10 (`0x53F38F`; docs/re/effects.md, "The bit 1 of `+0x2B8`").
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KnockMarks(pub u8);

impl KnockMarks {
    /// The first knock-down's mark, the bit `0x80`.
    pub const FIRST: u8 = 1;
    /// The second knock-down's mark, the bit `0x100`, a marked death's too.
    pub const SECOND: u8 = 2;

    /// How many of the two it holds: a third knock-down falls no more
    /// (`opensacred_rules::fight::knocks_down`).
    pub fn count(self) -> u8 {
        u8::from(self.0 & Self::FIRST != 0) + u8::from(self.0 & Self::SECOND != 0)
    }

    /// The marks after a knock-down: the first where it is not held, else the second.
    #[must_use]
    pub fn knocked(self) -> Self {
        if self.0 & Self::FIRST == 0 {
            Self(self.0 | Self::FIRST)
        } else {
            Self(self.0 | Self::SECOND)
        }
    }

    /// The marks with the second, a marked death's.
    #[must_use]
    pub fn marked(self) -> Self {
        Self(self.0 | Self::SECOND)
    }

    /// Whether it holds the second, the bit 1 of `+0x2B8`, which the blood fountain's roll at a
    /// death reads.
    pub fn second(self) -> bool {
        self.0 & Self::SECOND != 0
    }
}

/// A creature that takes no damage, for a test (the commands `spawn --immortal` and `god`,
/// #521): a hit lands and shows its damage, but the health stays.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Immortal;

/// The script name, lower case, of the one weapon whose strikes a creature takes: the effect 54
/// that `CreateNPC`'s tag `0x9D` gives it (`0x485A03`–`0x485A1A`), the others dropped as a miss
/// is (`opensacred_rules::fight::takes_strike`), and the sudden death passing it by (`0x52F3C3`;
/// docs/re/fight.md, "A strike's resolution").
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct QuestWeapon(pub String);

/// The scripts' mark to rise again on a struck creature (`+0x2B7` bit 8, `npcs::RisesAgain`;
/// docs/re/ai.md, "The scripts' hired followers"): whether it bears the mark, a hero's strike or
/// another's (`hero`), on Sharifa or another (`sharifa`), of a hero for its master, of a dialogue,
/// and of a function of the scripts but an item's and a sight's: the mark it bears after the
/// strike, and whether the strike leaves its health. A hero's strike clears the mark from one of
/// no dialogue, no such function and no hero for its master (`0x56B296`–`0x56B306`); Sharifa
/// takes it at every strike (`0x56B316`); and with it and no hero for its master the health's fall
/// is skipped (`0x56F859`).
fn marked_after(
    marked: bool,
    (hero, sharifa): (bool, bool),
    (mastered, talks, functions): (bool, bool, bool),
) -> (bool, bool) {
    let cleared = marked && hero && !talks && !functions && !mastered;
    let marked = (marked && !cleared) || sharifa;
    (marked, marked && !mastered)
}

/// What the resolution reads of a hit's attacker.
type StrikerData = (
    &'static Combat,
    Has<Body>,
    Option<&'static crate::ai::Mind>,
    &'static GlobalTransform,
    (
        Option<&'static Ranked>,
        Option<&'static crate::followers::Follower>,
        Option<&'static Holding>,
        Option<&'static crate::npcs::Arms>,
        Option<&'static crate::riding::Seat>,
    ),
    (
        Option<&'static crate::making::Making>,
        Option<&'static crate::creature_arts::Makes>,
    ),
);

/// What the resolution reads and writes of a hit's target.
type TargetData = (
    &'static mut Health,
    &'static Combat,
    &'static GlobalTransform,
    Option<&'static Worth>,
    Has<Body>,
    Option<&'static Ranked>,
    (
        Has<Immortal>,
        Option<&'static crate::ai::Mind>,
        Option<&'static crate::crowd::InTheWay>,
        Option<&'static Holding>,
        Option<&'static crate::npcs::Arms>,
        Option<&'static crate::riding::Seat>,
        (
            Option<&'static Downed>,
            Option<&'static KnockMarks>,
            Option<&'static crate::npcs::ScriptClip>,
            Option<&'static crate::hero_defence::Defending>,
            Has<crate::knock_down::KnockHeld>,
        ),
        (
            Has<crate::followers::Follower>,
            Has<crate::npcs::RisesAgain>,
            Has<crate::npcs::Talk>,
            Option<&'static crate::npcs::OnDeath>,
            Has<crate::undead::Marked>,
            Option<&'static crate::npcs::ScriptName>,
            Option<&'static crate::npcs::Called>,
        ),
    ),
);

/// The open wound's rolls of a strike ([`wound`]): the struck one's own items' effect 857 and
/// whether the hero strikes, the attacker's sets' blocks and factor, and whether it bleeds
/// already.
type WoundRolls = ((f32, bool), ([Option<f32>; 2], f32), bool);

/// What the resolution of a hit reads of the world beside its two.
#[derive(SystemParam)]
pub(crate) struct Around<'w, 's> {
    /// The balance's values.
    rules: Res<'w, Rules>,
    /// The hero's arts and skills.
    hero_arts: Option<Res<'w, crate::arts::HeroArts>>,
    /// The effects that each holds.
    effects: Query<'w, 's, &'static crate::effects::Effects>,
    /// The time of day, for the bloodlust.
    clock: Option<Res<'w, crate::daynight::Clock>>,
    /// The dungeons' sectors, where the bloodlust rises as by night.
    dungeons: Option<Res<'w, crate::daynight::Dungeons>>,
    /// The survival's counter, for its bonus.
    played: Option<Res<'w, crate::drops::Survival>>,
    /// The game's difficulty.
    difficulty: Option<Res<'w, crate::game::Difficulty>>,
    /// The arts under way, some of which spare their maker what follows a strike while they
    /// hold its bit `0x10` (`making::Playing::holds_bit`).
    spared: Query<
        'w,
        's,
        (
            &'static crate::making::Making,
            &'static crate::making::Playing,
        ),
    >,
    /// The creatures making a weapon art, some of which hold `+0x200` bit `0x10`
    /// (`creature_arts::Makes::bars_walks`).
    makes: Query<'w, 's, &'static crate::creature_arts::Makes>,
    /// The heroes that talk, and what each talks with.
    talking: Query<'w, 's, (Entity, &'static crate::talk::Talking)>,
    /// Every ridden horse (`Ridden`), whether ridden by a hero or an NPC.
    ridden: Query<'w, 's, &'static crate::riding::Ridden>,
    /// The cells that may be walked on, where a split's new creature may stand.
    heights: Option<Res<'w, crate::terrain::Heights>>,
    /// The creatures that stand in the cells.
    crowd: Option<Res<'w, crate::crowd::Crowd>>,
    /// The heroes, for telling whether a ridden horse carries one.
    heroes: Query<'w, 's, (), With<Body>>,
    /// Creature base records attached as components (heroes), for `Creature.pak` opponent-class
    /// bonuses (`0x568D70`).
    bases: Query<'w, 's, &'static Base>,
    /// The items' tables, for `0x427E80` weapon-kind checks on struck weapons (`0x56B6D1`).
    tables: Option<Res<'w, crate::drops::Tables>>,
}

impl Around<'_, '_> {
    /// Whether `entity` talks, the original's AI state 10: a hero from its talk's start, the
    /// creature it talks with in its talk's first tick alone
    /// ([`crate::talk::Talking::first_listener`]).
    fn talks(&self, entity: Entity) -> bool {
        self.talking
            .iter()
            .any(|(hero, talking)| hero == entity || talking.first_listener() == Some(entity))
    }

    /// Whether `entity` is a horse ridden by a hero (`0x423580`: a ridden horse stands on its
    /// rider's side).
    fn hero_ridden(&self, entity: Entity) -> bool {
        self.ridden
            .get(entity)
            .is_ok_and(|ridden| self.heroes.contains(ridden.rider))
    }

    /// The game's difficulty, bronze where none is set.
    fn difficulty(&self) -> opensacred_rules::drops::Difficulty {
        self.difficulty
            .as_deref()
            .map_or_else(Default::default, |difficulty| difficulty.0)
    }

    /// The timed effect `id`'s value that `entity` holds.
    fn timed(&self, entity: Entity, id: u32) -> Option<f32> {
        self.effects.get(entity).ok().and_then(|held| {
            held.timed()
                .iter()
                .find(|timed| timed.effect.id == id)
                .map(|timed| timed.effect.value)
        })
    }

    /// The effect `id` that `entity` holds, of its list.
    fn listed(&self, entity: Entity, id: u32) -> Option<opensacred_rules::fight::Effect> {
        self.effects
            .get(entity)
            .ok()?
            .list()
            .into_iter()
            .find(|effect| effect.id == id)
    }
}

/// What the resolution of a hit writes as its signs.
#[derive(SystemParam)]
pub(crate) struct Signs<'w> {
    /// The striker's weapon's hit or parry at the target.
    blows: MessageWriter<'w, crate::sfx::Blow>,
    /// The hero's comments.
    remarks: MessageWriter<'w, crate::remarks::Remark>,
    /// The struck ones' bars.
    struck: MessageWriter<'w, Struck>,
    /// The struck ones' lines.
    lines: MessageWriter<'w, crate::voices::Speak>,
    /// The sounds.
    sounds: MessageWriter<'w, crate::sfx::Play>,
    /// The gold piles that the hits make fall.
    piles: MessageWriter<'w, crate::drops::PileFromHit>,
    /// The blows that the sets' flags act on.
    set_blows: MessageWriter<'w, SetBlow>,
}

/// The player's statistics that the hero's and its followers' kills make.
#[derive(SystemParam)]
pub(crate) struct Statistics<'w> {
    /// The kills' counter.
    tally: Option<ResMut<'w, crate::statistics::Tally>>,
    /// The kills' records.
    records: Option<ResMut<'w, crate::statistics::Kills>>,
}

/// A hit's attacker as the resolution reads it.
#[derive(Clone, Copy)]
struct Striker<'a> {
    /// Its values before the strike's records.
    combat: &'a Combat,
    /// Whether it is a player's hero.
    hero: bool,
    /// Its mind, a creature's.
    mind: Option<&'a crate::ai::Mind>,
    /// Where it stands.
    from: Vec3,
    /// Its rank, a boss's or a champion's.
    ranked: Option<&'a Ranked>,
    /// Whom it follows.
    follower: Option<&'a crate::followers::Follower>,
    /// What it holds, the hero's.
    holding: Option<&'a Holding>,
    /// Its arms, a creature's.
    arms: Option<&'a crate::npcs::Arms>,
    /// Its seat on a horse.
    saddle: Option<&'a crate::riding::Seat>,
    /// Its level: its mind's, else the hero's.
    level: u32,
    /// Whether it lives as its hit comes: not dying, its health above 0.
    alive: bool,
    /// The art it makes: the hero's order's, a creature's of its fight's specials.
    art: Option<u16>,
}

/// A hit's target as the resolution reads it, but its health, which the resolution takes down.
#[derive(Clone, Copy)]
struct StruckOne<'a> {
    /// Its own values, which the kill's record takes through the getters.
    combat: &'a Combat,
    /// Where it stands.
    at: Vec3,
    /// Where it faces, a direction on the ground.
    facing: Vec3,
    /// The level it stands on, the ground's where it has none.
    on: crate::terrain::Level,
    /// The experience it is worth.
    worth: Option<&'a Worth>,
    /// Whether it is a player's hero.
    hero: bool,
    /// Its rank, a boss's or a champion's.
    rank: Option<&'a Ranked>,
    /// Whether it takes no damage, for a test.
    immortal: bool,
    /// Its mind, a creature's.
    mind: Option<&'a crate::ai::Mind>,
    /// What it holds, the hero's.
    holding: Option<&'a Holding>,
    /// Its arms, a creature's.
    arms: Option<&'a crate::npcs::Arms>,
    /// Its seat on a horse.
    seat: Option<&'a crate::riding::Seat>,
    /// Whether it lies knocked down.
    downed: bool,
    /// Its knock-downs' marks.
    knock_marks: KnockMarks,
    /// Its script's clip.
    clip: Option<&'a crate::npcs::ScriptClip>,
    /// Whether the hero's defending slot under Shift is the one in play (`hero_defence`).
    defends: bool,
    /// Whether it is held, which a knock-down spares.
    knock_held: bool,
    /// Whether it follows a master.
    followed: bool,
    /// Whether it bears the scripts' mark to rise again.
    rises: bool,
    /// Whether it has a dialogue.
    talks: bool,
    /// Whether it has a function of the scripts but an item's and a sight's.
    functions: bool,
    /// Whether it bears the mark of a bonus against the undead.
    undead_marked: bool,
    /// Its custom `sdk_REFKEY` text hash (`0x44A1C0`), or `0` to fall back to creature type.
    name: u32,
    /// Its level.
    level: u32,
}

/// A hit as the resolution reads it: the hit, its two, and the hero's side in it.
struct Strike<'a> {
    /// The hit.
    hit: &'a Hit,
    /// Its attacker.
    striker: Striker<'a>,
    /// Its target.
    struck: StruckOne<'a>,
    /// The hero's side, where one of the two is the hero and the other not.
    side: Option<Side>,
    /// Whether the struck one drops it, landed or not, as a miss ([`refuses`]).
    refused: bool,
}

impl Strike<'_> {
    /// Whether the hero strikes.
    fn by_hero(&self) -> bool {
        self.striker.hero
    }

    /// Whether the hero is struck.
    fn at_hero(&self) -> bool {
        self.struck.hero
    }
}

/// Resolves each hit (`0x56B130`) by its steps in order: whether its event takes it ([`enters`])
/// and it reaches its target ([`reaches`]), the scripts' mark ([`mark_to_rise`]), the two's records ([`records`]), the blow
/// weighed ([`weigh`]), the undead's marks ([`mark_undead`]), its landing ([`land`]), what it
/// carries ([`carry`]), its damage ([`damage_of`]) and its rare effects ([`rare_effects`]), the
/// health it takes ([`take_health`]), its signs ([`show`]) and the death ([`death`]). A target
/// without a health, or dying, ignores it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn resolve(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    (mut kills, mut signs, mut statistics): (MessageWriter<Kill>, Signs, Statistics),
    around: Around,
    (mut dice, mut experience, mut pack, sets, followers): (
        ResMut<Dice>,
        ResMut<Experience>,
        Option<ResMut<crate::pickup::Pack>>,
        Option<Res<crate::sets::WeaponSets>>,
        Option<Res<crate::followers::List>>,
    ),
    (mut lusts, guarding, quest_weapons): (
        Query<&mut Bloodlust>,
        Query<(Entity, &crate::followers::Follower, &crate::ai::Mind)>,
        Query<&QuestWeapon>,
    ),
    (attackers, mut targets): (Query<StrikerData>, Query<TargetData, Without<Dies>>),
) {
    for hit in hits.read() {
        apply_hit(
            &mut commands,
            hit,
            (&mut kills, &mut signs, &mut statistics),
            &around,
            (
                &mut dice,
                &mut experience,
                pack.as_deref_mut(),
                sets.as_deref(),
                followers.as_deref(),
            ),
            (&mut lusts, &guarding, &quest_weapons),
            (&attackers, &mut targets),
        );
    }
}

/// Resolves a single [`Hit`] synchronously through the same pipeline as [`resolve`] and returns
/// the post-resistance health taken (0 when ignored, refused, or missed): used by
/// `trample::pass` (`0x4EA3F0`, `0x597B0C`) so each trample strike deducts its actual damage
/// inline before the next target in the pass.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(crate) fn resolve_one(
    In(hit): In<Hit>,
    mut commands: Commands,
    (mut kills, mut signs, mut statistics): (MessageWriter<Kill>, Signs, Statistics),
    around: Around,
    (mut dice, mut experience, mut pack, sets, followers): (
        ResMut<Dice>,
        ResMut<Experience>,
        Option<ResMut<crate::pickup::Pack>>,
        Option<Res<crate::sets::WeaponSets>>,
        Option<Res<crate::followers::List>>,
    ),
    (mut lusts, guarding, quest_weapons): (
        Query<&mut Bloodlust>,
        Query<(Entity, &crate::followers::Follower, &crate::ai::Mind)>,
        Query<&QuestWeapon>,
    ),
    (attackers, mut targets): (Query<StrikerData>, Query<TargetData, Without<Dies>>),
) -> u32 {
    apply_hit(
        &mut commands,
        &hit,
        (&mut kills, &mut signs, &mut statistics),
        &around,
        (
            &mut dice,
            &mut experience,
            pack.as_deref_mut(),
            sets.as_deref(),
            followers.as_deref(),
        ),
        (&mut lusts, &guarding, &quest_weapons),
        (&attackers, &mut targets),
    )
}

/// Resolves `hit` against the world's queries and returns the health taken (`take_health`), or `0`
/// if ignored, refused, or missed.
#[expect(
    clippy::type_complexity,
    reason = "shared body of resolve and resolve_one carrying their queries"
)]
fn apply_hit(
    commands: &mut Commands,
    hit: &Hit,
    (kills, signs, statistics): (&mut MessageWriter<Kill>, &mut Signs, &mut Statistics),
    around: &Around,
    (dice, experience, pack, sets, followers): (
        &mut Dice,
        &mut Experience,
        Option<&mut crate::pickup::Pack>,
        Option<&crate::sets::WeaponSets>,
        Option<&crate::followers::List>,
    ),
    (lusts, guarding, quest_weapons): (
        &mut Query<&mut Bloodlust>,
        &Query<(Entity, &crate::followers::Follower, &crate::ai::Mind)>,
        &Query<&QuestWeapon>,
    ),
    (attackers, targets): (&Query<StrikerData>, &mut Query<TargetData, Without<Dies>>),
) -> u32 {
    let (attacker_health, guards) = before_hit(hit, targets, guarding, followers);
    let (
        Ok((combat, hero, mind, from, (ranked, follower, holding, arms, saddle), (making, makes))),
        Ok((
            mut health,
            defender,
            at,
            worth,
            hero_hit,
            rank,
            (
                immortal,
                victim,
                struck_way,
                guarded,
                struck_arms,
                seat,
                (downed, knock_marks, clip, hero_defends, knock_held),
                (followed, rises, talks, on_death, undead_marked, script_name, called),
            ),
        )),
    ) = (attackers.get(hit.attacker), targets.get_mut(hit.target))
    else {
        debug!(
            "fight: {} hits {} ({:.1}), which takes no damage yet",
            hit.attacker, hit.target, hit.share
        );
        return 0;
    };
    if health.current == 0 {
        return 0;
    }
    let strike = Strike {
        hit,
        striker: Striker {
            combat,
            hero,
            mind,
            from: from.translation(),
            ranked,
            follower,
            holding,
            arms,
            saddle,
            level: mind.map_or(experience.level, |mind| mind.level),
            alive: attacker_health.is_some_and(|(current, _)| current > 0),
            art: making
                .map(|making| making.art)
                .or(makes.map(crate::creature_arts::Makes::art)),
        },
        struck: StruckOne {
            combat: defender,
            at: at.translation(),
            facing: at.rotation() * Vec3::X,
            on: struck_way.and_then(|way| way.level),
            worth,
            hero: hero_hit,
            rank,
            immortal,
            mind: victim,
            holding: guarded,
            arms: struck_arms,
            seat,
            downed: downed.is_some(),
            knock_marks: knock_marks.copied().unwrap_or_default(),
            clip,
            defends: hero_defends.is_some_and(|defends| defends.on),
            knock_held,
            followed,
            rises,
            talks,
            functions: on_death.is_some_and(|on_death| on_death.0.holds()),
            undead_marked,
            name: crate::statistics::foe_refkey(script_name, called),
            level: health.level,
        },
        side: match (hero, hero_hit) {
            (true, false) => Some(Side::Attacker),
            (false, true) => Some(Side::Defender),
            _ => None,
        },
        refused: refuses(
            hit,
            hero.then_some(holding).flatten(),
            quest_weapons.get(hit.target).ok(),
            sets,
        ),
    };
    if !enters(&strike, around) || !reaches(commands, &strike, around, dice) {
        return 0;
    }
    let unharmed = mark_to_rise(commands, &strike);
    let (striking, defending) = records(&strike, around);
    // The striker's stored attributes, by which its items' rare effects grow (`0x568C40`).
    let striker_attributes = striking.attributes;
    let (attacker, defender, blow) = weigh(&strike, (striking, defending), around, pack.as_deref());
    let undead_marked = mark_undead(commands, &strike, around.hero_arts.as_deref());
    let landed = land(&strike, (&attacker, &defender, blow), &mut dice.0);
    let rolls = wound_rolls(&strike, around);
    let Some(landed) = landed else {
        if !hit.object {
            signs.blows.write(crate::sfx::Blow::Target {
                striker: hit.attacker,
                target: hit.target,
                weapon: hit.weapon,
                landed: false,
                physical: false,
            });
        }
        debug!("fight: {} misses {}", hit.attacker, hit.target);
        signs.struck.write(Struck {
            target: hit.target,
            attacker: Some(hit.attacker),
            damage: 0,
            health: health.current,
            most: health.most,
            shooter: shooter(hit),
            through: None,
        });
        wound(commands, (hit.target, hit.attacker), 0, rolls, &mut dice.0);
        if let Some(blow) = set_blow(&strike, around) {
            signs.set_blows.write(blow);
        }
        return 0;
    };
    carry(
        commands,
        &strike,
        &landed,
        (pack, &mut signs.sounds),
        &mut dice.0,
    );
    let damage = damage_of(
        commands,
        &strike,
        (&landed, health.most),
        (around, lusts),
        &mut signs.remarks,
    );
    let health_before = health.current;
    let rare = rare_of(&strike, striker_attributes, around);
    let (damage, thrown_off) = rare_effects(
        commands,
        &strike,
        (damage, &rare, attacker_health),
        &mut health,
        (around, &mut dice.0),
        (&mut signs.piles, &mut signs.sounds),
    );
    // The weapon hit or parry sound at the target (`0x5320B2`) reflects the final damage after
    // Shaddar's ward (`damage_of`) and knock-down immunity (`0x56E38D`, `rare_effects`);
    // `0x56DF95` truncates the physical part via `floor(c_0)` before `0x5320E0` tests `> 0`.
    if !hit.object {
        signs.blows.write(crate::sfx::Blow::Target {
            striker: hit.attacker,
            target: hit.target,
            weapon: hit.weapon,
            landed: damage > 0,
            physical: landed.through[0] >= 1.0,
        });
    }
    let damage = take_health(
        commands,
        &strike,
        (damage, unharmed, thrown_off, &rare),
        (&mut health, &guards),
        (around, &mut dice.0),
        &mut signs.sounds,
    );
    show(
        commands,
        &strike,
        (&landed, damage, rolls),
        (&health, health_before),
        (around, &mut dice.0),
        signs,
    );
    if health.current == 0 {
        death(
            commands,
            &strike,
            (&landed, damage, undead_marked),
            (&health, striker_attributes),
            (around, attackers),
            (dice, experience),
            (kills, statistics),
        );
    }
    // Effect 49's second event 5 in 0x4EA3F0 is omitted (docs/decisions/fight.md, "Unreachable
    // effect 49 double-strike branch omitted").
    // Melee disarming by skill 23 (Disarming) against target skill 2 (Weapon Lore)
    // (`0x4EA702`–`0x4EA855`; docs/re/objects.md, "Making creatures, kills and drops").
    maybe_melee_disarm(commands, &strike, health.current > 0, around, dice);
    damage
}

/// Rolls melee disarming at the end of `0x4EA3F0` melee strike handling (`0x4EA702`–`0x4EA855`;
/// docs/re/objects.md, "Making creatures, kills and drops", docs/re/fight.md, "The disarming",
/// docs/re/ai.md, "The writers of bit 0"): throws a random occupied hand slot (`12` or `13`,
/// falling back to the other) via `npcs::throw_hand` (refusing heroes, followers, and `RisesAgain`
/// without `-1` stat penalties) and queues 2 s delayed `0x214` weapon recovery when a living
/// creature drops an item.
fn maybe_melee_disarm(
    commands: &mut Commands,
    strike: &Strike,
    target_alive: bool,
    around: &Around,
    dice: &mut Dice,
) {
    let hit = strike.hit;
    let is_melee = opensacred_rules::fight::is_melee_disarm_strike(
        hit.kind, hit.word, hit.fixed, hit.ranged, hit.object,
    );
    if !is_melee || strike.struck.hero || strike.struck.followed || strike.struck.rises {
        return;
    }
    let Some(target_arms) = strike.struck.arms else {
        return;
    };
    let attacker_disarming = if strike.striker.hero {
        around
            .bases
            .get(hit.attacker)
            .ok()
            .map(|base| {
                let held = strike
                    .striker
                    .holding
                    .map(|h| &h.0)
                    .cloned()
                    .unwrap_or_default();
                hero_skills(&base.0, strike.striker.level, &held)
                    .into_iter()
                    .find(|&(skill, _)| skill == opensacred_rules::fight::DISARMING_SKILL)
                    .map_or(0, |(_, level)| u8::try_from(level).unwrap_or(u8::MAX))
            })
            .unwrap_or(0)
    } else {
        strike.striker.arms.map_or(0, |arms| {
            u8::try_from(arms.skill_level(
                strike.striker.level,
                opensacred_rules::fight::DISARMING_SKILL,
            ))
            .unwrap_or(u8::MAX)
        })
    };
    let target_weapon_lore = u8::try_from(target_arms.skill_level(
        strike.struck.level,
        opensacred_rules::fight::WEAPON_LORE_SKILL,
    ))
    .unwrap_or(u8::MAX);
    let chance =
        opensacred_rules::fight::melee_disarm_chance(attacker_disarming, target_weapon_lore);
    if chance == 0 {
        return;
    }
    let roll = dice.0.below(opensacred_rules::fight::DISARM_ROLL_FACES);
    if !opensacred_rules::fight::melee_disarms(attacker_disarming, target_weapon_lore, roll) {
        return;
    }
    let first = if dice.0.below(2) != 0 {
        opensacred_rules::equipment::RIGHT_HAND
    } else {
        opensacred_rules::equipment::LEFT_HAND
    };
    let second = if first == opensacred_rules::equipment::RIGHT_HAND {
        opensacred_rules::equipment::LEFT_HAND
    } else {
        opensacred_rules::equipment::RIGHT_HAND
    };
    let slot = if target_arms.in_hand(first).is_some() {
        first
    } else if target_arms.in_hand(second).is_some() {
        second
    } else {
        return;
    };
    let target = hit.target;
    commands.queue(move |world: &mut World| {
        if let Some(thrown) = crate::npcs::throw_hand(world, target, slot)
            && target_alive
            && world.get::<Dies>(target).is_none()
            && world
                .get::<Health>(target)
                .is_none_or(|health| health.current > 0)
            && let Ok(mut entity) = world.get_entity_mut(target)
        {
            entity.insert(crate::ai::DisarmRecovery::pending(thrown));
        }
    });
}

/// What a hit reads of its target's query before it takes the target's health: the attacker's
/// own health, which its wounds' damage takes (`0x549460`); and the struck one's guarding bats
/// and their healths, in her list's order (`0x54E350`, #4103; **hypothesis** for the order: the entities' order is the hires').
#[expect(
    clippy::type_complexity,
    reason = "the guarding bats' query with its components"
)]
fn before_hit(
    hit: &Hit,
    targets: &Query<TargetData, Without<Dies>>,
    guarding: &Query<(Entity, &crate::followers::Follower, &crate::ai::Mind)>,
    followers: Option<&crate::followers::List>,
) -> (Option<(u32, u32)>, Vec<(Entity, u32)>) {
    let attacker_health = targets
        .get(hit.attacker)
        .ok()
        .map(|(health, ..)| (health.current, health.most));
    let mut guards: Vec<(Entity, u32)> = guarding
        .iter()
        .filter(|(_, follower, mind)| {
            follower.master == hit.target
                && mind.flags & opensacred_rules::minds::FOLLOWS != 0
                && mind.mark() & opensacred_rules::arts::BAT_GUARDS != 0
        })
        .filter_map(|(bat, ..)| Some((bat, targets.get(bat).ok()?.0.current)))
        .collect();
    guards.sort_unstable_by_key(|&(bat, _)| crate::followers::order(followers, bat));
    (attacker_health, guards)
}

/// The farthest in the plane that a hit's attacker stands from its target for the hit to be taken
/// (`0x531E1C`, the distance of `0x5370B0`).
const SENT_WITHIN: f32 = 1_500.0;

/// Whether the hit of `strike` passes the tests at its event's entry (`0x531DC8`; docs/re/fight.md,
/// "A strike's resolution"): not where its target talks (the AI's state 10, `0x531DE0`–`0x531E10`;
/// [`Around::talks`]), nor where its attacker stands farther off than [`SENT_WITHIN`], nor where
/// its attacker, a creature other than the target, does not take the target for a foe
/// (`0x548F60` at `0x531E62`, [`foe`]). Its health of 0 and its death the resolution tests apart.
fn enters(strike: &Strike, around: &Around) -> bool {
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    if around.talks(hit.target) {
        debug!("fight: {} hits {}, which talks", hit.attacker, hit.target);
        return false;
    }
    let distance = (struck.at - striker.from).xz().length();
    if distance > SENT_WITHIN {
        debug!(
            "fight: {} hits {} from {distance:.0} off",
            hit.attacker, hit.target
        );
        return false;
    }
    let striking = (
        striker.hero || around.hero_ridden(hit.attacker),
        striker.mind.map(std::ops::Deref::deref),
    );
    let struck_one = (
        struck.hero || around.hero_ridden(hit.target),
        struck.mind.map(std::ops::Deref::deref),
    );
    if hit.attacker != hit.target && !foe(striking, struck_one) {
        debug!(
            "fight: {} hits {}, which it takes for no foe",
            hit.attacker, hit.target
        );
        return false;
    }
    true
}

/// The targets on the level `on` that an object of `caster` strikes ([`object_strikes`]), alive:
/// the `heroes` first, then the `creatures` other than the caster, each with its place on the
/// ground and its size (`arrows::Size`, an arrow's for none).
pub(crate) fn object_foes<'a>(
    (caster, hero, mind): (Entity, bool, Option<&crate::ai::Mind>),
    heroes: impl IntoIterator<Item = (Entity, Vec3, &'a Body, &'a Health)>,
    creatures: impl IntoIterator<
        Item = (
            Entity,
            Vec3,
            &'a crate::crowd::InTheWay,
            &'a crate::ai::Mind,
            &'a Health,
            Option<&'a crate::arrows::Size>,
        ),
    >,
    on: crate::terrain::Level,
) -> Vec<(Entity, Vec2, f32)> {
    let by = (hero, mind.map(|mind| &mind.thinks));
    let none = opensacred_rules::arrows::size(0);
    let heroes = heroes
        .into_iter()
        .filter(|(_, _, body, health)| {
            body.level() == on && health.current > 0 && object_strikes(by, (true, None))
        })
        .map(|(target, at, ..)| (target, at.xz(), none));
    let creatures = creatures
        .into_iter()
        .filter(|&(target, _, way, mind, health, _)| {
            target != caster
                && way.creature
                && way.level == on
                && health.current > 0
                && object_strikes(by, (false, Some(&mind.thinks)))
        })
        .map(|(target, at, .., size)| (target, at.xz(), size.map_or(none, |size| size.0)));
    heroes.chain(creatures).collect()
}

/// Whether the hit of `strike` reaches its target: not where the target's magic defence turns a
/// spell object's strike aside (`0x561860`, the sets' M17, #2277): the target's items' 858, the
/// hero's grown by its sets' terms, against the caster's level raised by its magic lore. The ward
/// then flashes its object (`0x562254`, #3172); the spellproof's shares the spell among the
/// creatures hostile to its bearer too. A target that holds `+0x200` bit `0x10` is struck as any
/// other (`0x56B130`; docs/re/fight.md, "A strike at a holder of the bit `0x10`").
fn reaches(commands: &mut Commands, strike: &Strike, around: &Around, dice: &mut Dice) -> bool {
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    if !hit.ward {
        return true;
    }
    let ward = magic_defence(
        struck.hero,
        holder_of(
            struck.hero,
            struck.arms,
            struck.mind,
            around.hero_arts.as_deref(),
        ),
        (struck.holding, struck.arms),
        struck.combat.0.attributes,
    );
    let lore = caster_lore(
        (striker.hero, striker.arms, striker.level),
        around.hero_arts.as_deref(),
        &around.rules,
    );
    let held = around.effects.get(hit.target).ok();
    let Some(turned) = turned_aside(
        dice,
        (ward, striker.level, lore),
        held,
        (hit.target, hit.attacker),
    ) else {
        return true;
    };
    turned_by(commands, hit.target, turned, hit.fixed_damages());
    false
}

/// What a spell of the damages `damages` that `bearer` turned aside by `turned` does beside
/// (`0x561860`): turned by an effect `0x1A`, the spellproof's shares the damages among the
/// creatures hostile to its bearer (`0x561ED1`–`0x5621E3`), and the effect's object flashes
/// (`0x562254`, `0x5622D6`, #3172); turned by the magic defence, nothing.
pub(crate) fn turned_by(
    commands: &mut Commands,
    bearer: Entity,
    turned: Turned,
    damages: Option<[f32; 4]>,
) {
    let Turned::Effect { art, value } = turned else {
        return;
    };
    let damages = damages.filter(|damages| damages.iter().any(|damage| damage.trunc() != 0.0));
    commands.queue(move |world: &mut World| {
        if art == opensacred_rules::spells::SPELLPROOF
            && let Some(damages) = damages
        {
            crate::spells::share_turned(world, bearer, damages, value);
        }
        world.write_message(crate::shields::Flash(bearer, art));
    });
}

/// The scripts' mark to rise again after the strike, which a hero's strike may clear and Sharifa
/// takes ([`marked_after`], #3294), put on or taken off the struck one: whether the strike leaves
/// its health, as the mark spares it while no hero is its master.
fn mark_to_rise(commands: &mut Commands, strike: &Strike) -> bool {
    let (hit, struck) = (strike.hit, &strike.struck);
    let sharifa = struck
        .mind
        .is_some_and(|victim| victim.creature == opensacred_rules::casts::SHARIFA);
    let (marked, unharmed) = marked_after(
        struck.rises,
        (strike.by_hero(), sharifa),
        (struck.followed, struck.talks, struck.functions),
    );
    if marked != struck.rises {
        debug!(
            "fight: {} strikes {}, marked {marked}",
            hit.attacker, hit.target
        );
        if marked {
            commands.entity(hit.target).insert(crate::npcs::RisesAgain);
        } else {
            commands
                .entity(hit.target)
                .remove::<crate::npcs::RisesAgain>();
        }
    }
    unharmed
}

/// The two's values against each other, the striking's and the defending's: their records
/// (`0x568D70`, #3417), the attacker's slots against the struck one's class raising its ends and
/// `A` for a blow of no fixed damages (a hurl's `A` alone), the struck one's against the
/// attacker's its resistances and `D`, but at a poison's own strike, whose record of the struck
/// one is none; the purple potions that either bears raising their bearer against an undead and
/// lowering an undead against their bearer in both (`0x569A29`–`0x569D72`, #3483). After them
/// (`0x56B6CC`, `0x56B965`), a defender in its defending clip, a parry's or a script's (the
/// slots 53 to 65) or the hero's own under Shift in play (`hero_defence`); then a boss's
/// or a champion's attack and defence times its rank's factors (`Rank::fight`), which its own
/// values leave to the strike.
fn records(
    strike: &Strike,
    around: &Around,
) -> (
    opensacred_rules::fight::Combat,
    opensacred_rules::fight::Combat,
) {
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    let mut defending = struck.combat.0;
    let hero_type = around.hero_arts.as_deref().map_or(0, |arts| arts.kind);
    let attacker_type = if striker.hero {
        hero_type
    } else {
        striker.mind.map_or(0, |mind| mind.creature)
    };
    let target_type = if struck.hero {
        hero_type
    } else {
        struck.mind.map_or(0, |victim| victim.creature)
    };
    let potions_of = |entity: Entity| {
        around
            .effects
            .get(entity)
            .map(|held| potions::banishing(&held.list()))
            .unwrap_or_default()
    };
    let (striker_potions, struck_potions) = (potions_of(hit.attacker), potions_of(hit.target));
    let is_undead = |mind: Option<&crate::ai::Mind>| {
        mind.is_some_and(|mind| mind.class == opensacred_rules::undead::CLASS)
    };
    let (striker_undead, struck_undead) = (is_undead(striker.mind), is_undead(struck.mind));
    let creature_class = |is_hero: bool, mind: Option<&crate::ai::Mind>| {
        if is_hero {
            opensacred_rules::minds::HEROES
        } else {
            mind.map_or(0, |mind| mind.class)
        }
    };
    let (striker_class, struck_class) = (
        creature_class(striker.hero, striker.mind),
        creature_class(struck.hero, struck.mind),
    );
    let base_of = |entity: Entity, arms: Option<&crate::npcs::Arms>| {
        arms.map(crate::npcs::Arms::base)
            .copied()
            .or_else(|| around.bases.get(entity).ok().map(|base| base.0))
    };
    let ranged_of = |holding: Option<&Holding>, arms: Option<&crate::npcs::Arms>| {
        holding.is_some_and(|holding| holding.0.ranged)
            || arms.is_some_and(crate::npcs::Arms::ranged)
    };
    let mut striking = striker.combat.0;
    if hit.fixed_damages().is_none() {
        let against = HurledAt {
            thrower: attacker_type,
            ..opponent(
                (struck.hero, around.ridden.contains(hit.target)),
                struck.mind,
                (struck.holding, struck.arms, struck.seat),
            )
        };
        let mut add = against_class(
            &items_of(striker.holding, striker.arms),
            striking.attributes,
            against,
        );
        if let Some(base) = base_of(hit.attacker, striker.arms) {
            add = add.with_creature_bonuses(
                &base,
                (
                    striking.attributes,
                    striker.level,
                    ranged_of(striker.holding, striker.arms),
                ),
                struck_class,
            );
        }
        let add = add.with_potions(
            &striker_potions,
            struck_undead,
            &struck_potions,
            striker_undead,
        );
        let raised = striking.striking_with(&add);
        striking = if hit.hurled().is_some() {
            opensacred_rules::fight::Combat {
                attack: raised.attack,
                ..striking
            }
        } else {
            raised
        };
    }
    if !hit.ticks() {
        let against = HurledAt {
            thrower: target_type,
            ..opponent(
                (striker.hero, around.ridden.contains(hit.attacker)),
                striker.mind,
                (striker.holding, striker.arms, striker.saddle),
            )
        };
        let mut add = against_class(
            &items_of(struck.holding, struck.arms),
            defending.attributes,
            against,
        );
        if let Some(base) = base_of(hit.target, struck.arms) {
            add = add.with_creature_bonuses(
                &base,
                (
                    defending.attributes,
                    struck.level,
                    ranged_of(struck.holding, struck.arms),
                ),
                striker_class,
            );
        }
        let add = add.with_potions(
            &struck_potions,
            striker_undead,
            &striker_potions,
            struck_undead,
        );
        defending = defending.struck_with(&add);
    }
    if struck.clip.is_some_and(crate::npcs::ScriptClip::defends) || struck.defends {
        defending = defending.defending(struck.hero);
        debug!("fight: {} defends against {}", hit.target, hit.attacker);
    }
    let rank_of = |rank: Option<&Ranked>| rank.map_or(Rank::Common, |rank| rank.0);
    striking.attack *= rank_of(striker.ranked).fight(&around.rules)[0];
    defending.defence *= rank_of(struck.rank).fight(&around.rules)[1];
    (striking, defending)
}

/// The strike weighed by the difficulty between the hero and a creature ([`weighed`]), the
/// attacker's and the defender's values and the blow: a strike of fixed damages takes the fixed
/// branch, which none of the difficulty's factors reach (`0x56B93B`, #4435); a poison's own
/// strike meets no resistance; the Dwarf's steel pierces the physical one; the struck hero's
/// sets raise its defence against a shot; a hit at range takes the range's factor of the distance
/// between the two ([`range_factor`], `0x56B449`), on its attack and on a dragon's or a flyer's
/// damage share (`opensacred_rules::fight::share_at_range`); the survival's bonus, the weapons'
/// factor of a creature's strike at the hero but a boss's or a champion's ([`weapons_factor`],
/// `0x56A890`), the guns' fall-off of a shot or an art's strike with a gun
/// (`opensacred_rules::fight::falls_off`), the hero's sets', the struck hero's gold for its
/// health and the stun's roll of the hero's weapon.
fn weigh(
    strike: &Strike,
    (striking, defending): (
        opensacred_rules::fight::Combat,
        opensacred_rules::fight::Combat,
    ),
    around: &Around,
    pack: Option<&crate::pickup::Pack>,
) -> (
    opensacred_rules::fight::Combat,
    opensacred_rules::fight::Combat,
    opensacred_rules::fight::Blow,
) {
    let (hit, striker, struck, side) = (strike.hit, &strike.striker, &strike.struck, strike.side);
    let rules = &around.rules;
    let fixed = hit.fixed_damages();
    let (striker_attributes, struck_attributes) = (striking.attributes, defending.attributes);
    let (mut attacker, mut defender, mut blow) = weighed(
        striking,
        defending,
        (side, fixed.is_some()),
        (striker.level, struck.level),
        rules,
    );
    opensacred_rules::fight::adjust_defender_resistances(
        &mut defender.resistance,
        hit.ticks(),
        around.timed(hit.attacker, opensacred_rules::spells::PIERCES),
    );
    // The struck hero's sets against a ranged weapon (`0x56B6AA`, `0x56B6D1`; docs/re/sets.md §4,
    // M11): skipped for ticks (`second_word == 17`), otherwise holds when the attacker wields a
    // ranged weapon (`0x54A2A0`) or the strike's resolved weapon is a crossbow or musket
    // (`0x427E80`, kinds 12 or 14).
    if !hit.ticks()
        && side == Some(Side::Defender)
        && let Some(guarded) = struck.holding
    {
        let holds_ranged = striker.holding.is_some_and(|holding| holding.0.ranged)
            || striker.arms.map_or_else(
                || striker.mind.is_some_and(|mind| mind.ranged),
                crate::npcs::Arms::ranged,
            );
        let hit_bolt_gun = hit.weapon.is_some_and(|item| {
            around.tables.as_deref().is_some_and(|tables| {
                [
                    opensacred_rules::equipment::CROSSBOW,
                    opensacred_rules::equipment::GUNS[1],
                ]
                .contains(&tables.weapon_kind(item))
            })
        });
        if holds_ranged || hit_bolt_gun {
            defender.defence *= guarded.0.sets.ranged_defence();
        }
    }
    let mut share = hit.share;
    if hit.ranged {
        let distance = (striker.from - struck.at).xz().length();
        let mut factor = range_factor(distance, rules);
        // From a horse, divided by the skills 7 and 22 that the original reads off the struck
        // one, not the shooter (`0x56B48E`, a quirk; #2815): the hero's with their items'
        // bonuses, a creature's of its type at its level.
        if striker
            .saddle
            .and_then(crate::riding::Seat::ridden)
            .is_some()
        {
            let skill = |skill: u8| {
                let level = if struck.hero {
                    around.hero_arts.as_deref().map_or(0, |arts| {
                        arts.skills
                            .iter()
                            .find(|&&(had, _)| had == skill)
                            .map_or(0, |&(_, level)| level)
                    })
                } else {
                    struck
                        .arms
                        .map_or(0, |arms| arms.skill_level(struck.level, skill))
                };
                u8::try_from(level).unwrap_or(u8::MAX)
            };
            factor /= opensacred_rules::fight::mounted_range_divisor(skill(7), skill(22));
        }
        attacker.attack *= factor;
        share = opensacred_rules::fight::share_at_range(
            share,
            factor,
            striker.mind.map_or(0, |mind| mind.class),
        );
        debug!(
            "fight: {} at range {distance:.0} of {}, its attack times {factor:.2}, its share {share:.3}",
            hit.attacker, hit.target
        );
    }
    if let Some(fixed) = fixed.or(hit.hurled()) {
        attacker.damage = fixed.map(|damage| [damage; 2]);
    }
    // A hurled item's damages are put in after the difficulty's factors, so that a
    // creature's hurl at the hero takes no `ProzDmg` (`0x56BBB8`, `0x56BC81`).
    if hit.hurled().is_some() {
        blow.rolled = 1.0;
    }
    // The survival bonus of its counter: the hero's four damages, or its strike's fixed
    // ones, raised by half its curve and set 28's part (`0x56A50F`, `0x56C156`; #1761); not a
    // hurled item's, which take the place of the record's raised ones (#3382).
    if side == Some(Side::Attacker) && hit.hurled().is_none() {
        let set = striker
            .holding
            .map_or(0.0, |holding| holding.0.sets.survival);
        let minutes = around
            .played
            .as_deref()
            .map_or(0, crate::drops::Survival::minutes);
        let raise = opensacred_rules::fight::survival_raise(minutes, set, rules.longevity_combat());
        attacker.damage = attacker.damage.map(|ends| {
            ends.map(|end| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "a damage, stored as the attack record's float"
                )]
                let raised = (f64::from(end) * raise) as f32;
                raised
            })
        });
    }
    let ranked = striker.ranked.map_or(Rank::Common, |ranked| ranked.0);
    let factor = weapons_factor(side, striker.level, ranked, rules);
    blow.share = share;
    // The multi-shot lowers every strike of its bearer with a ranged weapon in a hand, its
    // arrows' and its spells' (`0x56D11E`).
    let ranged = striker.holding.is_some_and(|holding| holding.0.ranged)
        || striker.mind.is_some_and(|mind| mind.ranged);
    if ranged && let Some(multi) = around.listed(hit.attacker, opensacred_rules::arrows::MULTI_SHOT)
    {
        blow.share = rules.multi_shot_share(share, multi.whole);
    }
    blow.weapons = factor;
    // An Underworld hunter's strike at its hunted one, among the attacker's own factors.
    if let (Some(hunter), Some(hunted)) = (striker.mind, struck.mind)
        && opensacred_rules::minds::hunts(hunter.creature, hunted.creature)
    {
        blow.weapons *= opensacred_rules::minds::HUNTERS_STRIKE;
    }
    // The Daemon's call of death multiplies the sum held at 1 (`Blow::doom`).
    if let Some(doom) = around.timed(hit.attacker, opensacred_rules::spells::DOOMED) {
        blow.doom = doom;
    }
    // The guns' fall-off of a shot, or of a `Rundum`, a `Hardhit` or an `Attacke`, by the
    // weapons in the attacker's hands (`Blow::falloff`).
    if opensacred_rules::fight::falls_off(striker.art, hit.ranged)
        && let Some(hands) = striker
            .holding
            .map(|holding| holding.0.hands)
            .or_else(|| striker.arms.map(crate::npcs::Arms::hands))
    {
        let distance = (striker.from - struck.at).xz().length();
        blow.falloff = rules.gun_falloff(&hands, distance);
        if blow.falloff != [1.0; 2] {
            debug!(
                "fight: {} at {distance:.0} of {}, its sum times {:?} by its guns",
                hit.attacker, hit.target, blow.falloff
            );
        }
    }
    // The second big demon strikes with half its words (`0x56C386`).
    blow.words =
        opensacred_rules::fight::words_factor(striker.mind.map_or(0, |mind| mind.creature));
    // While the attacker's effect 31 lasts, its words take a per cent by the struck one's
    // (`Blow::knockout`).
    let knockout = opensacred_rules::fight::effects::KNOCKOUT;
    if around.listed(hit.attacker, knockout).is_some() {
        blow.knockout = Some(opensacred_rules::fight::knockout_value(
            around.listed(hit.target, knockout).as_ref(),
        ));
    }
    // The six sets' last bonuses: the strike's whole damage times the difficulty's factor
    // (`0x56D0C9`, `set_bonuses::WHOLE_DAMAGE`; #1727).
    if let Some(times) = striker
        .holding
        .and_then(|holding| holding.0.sets.whole_damage)
    {
        blow.weapons *= f64::from(times);
    }
    // Set 62's flag: the defender's physical resistance cut (`0x56C825`).
    if let Some(holding) = striker.holding {
        blow.physical_cut = holding.0.sets.physical_cut();
    }
    // The hero's sets against the undead, the dragons and the demons: each kind's damage
    // through the resistances (`0x56CA85`…, #1727).
    if side == Some(Side::Attacker)
        && let (Some(holding), Some(victim)) = (striker.holding, struck.mind)
    {
        blow.kinds = holding.0.sets.against(victim.class);
    }
    if side == Some(Side::Defender) {
        debug!(
            "fight: {} of level {} strikes {}, its damage times {factor:.4}",
            hit.attacker, striker.level, hit.target
        );
    }
    // The struck hero's gold for its health: its items' effect 866 and its sets' part, held
    // at the difficulty's most (`0x56D805`, #1779); the creatures carry no gold.
    if side == Some(Side::Defender)
        && let Some(guarded) = struck.holding
        && let Some(pack) = pack
    {
        let value = opensacred_rules::fight::item_effect(
            &guarded.0.items,
            holder_of(
                struck.hero,
                struck.arms,
                struck.mind,
                around.hero_arts.as_deref(),
            ),
            opensacred_rules::fight::GOLD_FOR_HEALTH,
            struck_attributes,
            None,
        );
        let value = guarded.0.sets.gold_for_health(value).min(
            opensacred_rules::fight::gold_for_health_cap(around.difficulty()),
        );
        if value > 0.0 {
            blow.gold = Some((value, pack.gold));
        }
    }
    // The stun's roll of the hero's strike whose record carries a weapon ([`Hit::carries_weapon`],
    // #1727's M18): its items' effect 862 and its sets' term. The creatures roll none, wearing
    // no item of it (**hypothesis**; the original weighs their items' 862 too, #4375).
    if striker.hero
        && let Some(holding) = striker.holding
        && hit.carries_weapon(holding.0.weapon)
    {
        let value = opensacred_rules::fight::item_effect(
            &holding.0.items,
            holder_of(
                striker.hero,
                striker.arms,
                striker.mind,
                around.hero_arts.as_deref(),
            ),
            opensacred_rules::fight::STUN,
            striker_attributes,
            None,
        );
        blow.stun = Some((
            holding.0.sets.stun(value),
            rules.rare(opensacred_rules::fight::STUN),
        ));
    }
    (attacker, defender, blow)
}

/// The marks of a bonus against the undead (`+0x2B7` bit `0x80`, #3385): the attacker's record
/// made against an undead that its strike of no fixed damages strikes, a hurl's among them,
/// before the hit's roll (`0x56B965`; the hurled item's own mark is `hurled`'s), marks the struck
/// one, and the struck one's against an undead that strikes it marks the attacker (`0x56B6CC`),
/// but at the poison's own strike. Whether the struck one bears the mark after the strike.
fn mark_undead(
    commands: &mut Commands,
    strike: &Strike,
    hero_arts: Option<&crate::arts::HeroArts>,
) -> bool {
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    let hero_kind = hero_arts.map_or(0, |arts| arts.kind);
    let marks = |holding: Option<&Holding>, arms: Option<&crate::npcs::Arms>, kind: u32| match (
        holding, arms,
    ) {
        (Some(holding), _) => opensacred_rules::fight::marks_undead(&holding.0.items, hero_kind),
        (None, Some(arms)) => opensacred_rules::fight::marks_undead(&arms.item_values(), kind),
        (None, None) => false,
    };
    // Of the undead's side (`+0x1F0`, `0x568D70` at `0x569095`, #4512).
    let undead = |mind: Option<&crate::ai::Mind>| {
        mind.is_some_and(|mind| mind.side == opensacred_rules::undead::CLASS)
    };
    let undead_marked = struck.undead_marked
        || (hit.fixed_damages().is_none()
            && undead(struck.mind)
            && marks(
                striker.holding,
                striker.arms,
                striker.mind.map_or(0, |mind| mind.creature),
            ));
    if undead_marked {
        commands.entity(hit.target).insert(crate::undead::Marked);
    }
    if !hit.ticks()
        && undead(striker.mind)
        && marks(
            struck.holding,
            struck.arms,
            struck.mind.map_or(0, |victim| victim.creature),
        )
    {
        commands.entity(hit.attacker).insert(crate::undead::Marked);
    }
    undead_marked
}

/// Whether and how the strike lands, by its kind of landing ([`Hit::landing`]): and at the
/// target, the striker's weapon's hit or parry (`0x5320B2`, #712), none for an object's strike
/// (#3471).
fn land(
    strike: &Strike,
    (attacker, defender, blow): (
        &opensacred_rules::fight::Combat,
        &opensacred_rules::fight::Combat,
        opensacred_rules::fight::Blow,
    ),
    dice: &mut Rng,
) -> Option<opensacred_rules::fight::Landed> {
    let hit = strike.hit;
    match hit.landing() {
        Landing::Sure => Some(sure_landed(attacker, defender, blow, dice)),
        Landing::Art(art) => art_landed(attacker, defender, blow, art, dice),
        Landing::Plain => strike_landed(attacker, defender, blow, dice),
    }
    // After its hit's roll, the struck one of a quest's weapon drops another's strike, the answer
    // 0 (`0x56C30A`–`0x56C4AE`).
    .filter(|_| !strike.refused)
}

/// Whether the struck one of the [`QuestWeapon`] `only` drops a strike of `hit`
/// (`opensacred_rules::fight::takes_strike`): it takes only the hero's, `holding` its hands,
/// whose record carries a weapon ([`Hit::carries_weapon`]) of its script name in a hand of the
/// hero's selected set, `sets` (either hand: which of two the record names is not read).
fn refuses(
    hit: &Hit,
    holding: Option<&Holding>,
    only: Option<&QuestWeapon>,
    sets: Option<&crate::sets::WeaponSets>,
) -> bool {
    let Some(only) = only else {
        return false;
    };
    let wields = holding.is_some_and(|holding| hit.carries_weapon(holding.0.weapon));
    let weapons = sets
        .filter(|_| wields)
        .and_then(|sets| sets.halves.get(sets.selected))
        .into_iter()
        .flatten()
        .filter_map(|half| half.as_ref()?.script.as_deref());
    !opensacred_rules::fight::takes_strike(Some(&only.0), weapons)
}

/// The open wound's rolls of a strike that the struck one lives through, a miss's too (#1727,
/// M15): the struck one's own items' raw effect 857 sum (`0x534FAB`–`0x53514A`;
/// `opensacred_rules::fight::open_wounds`; docs/re/items.md, "Defects the community reports") for
/// the hero's strike, the attacker's sets' blocks, whether it bleeds already. None where the
/// struck one holds `+0x200` bit `0x10`, by an art that sets it or as a mind deaf to its foes
/// (`0x534FB2`; docs/re/fight.md, "A strike at a holder of the bit `0x10`").
fn wound_rolls(strike: &Strike, around: &Around) -> WoundRolls {
    let (striker, struck) = (&strike.striker, &strike.struck);
    if spared(strike, around) {
        return ((0.0, false), ([None; 2], 1.0), false);
    }
    (
        (
            struck.arms.map_or(0.0, |arms| {
                opensacred_rules::fight::open_wounds(&arms.item_values())
            }),
            strike.side == Some(Side::Attacker),
        ),
        striker.holding.map_or(([None; 2], 1.0), |holding| {
            (holding.0.sets.open_wounds(), holding.0.sets.factor)
        }),
        around
            .effects
            .get(strike.hit.target)
            .is_ok_and(crate::effects::Effects::bleeds),
    )
}

/// Whether the struck one of `strike` holds `+0x200` bit `0x10`, by an art that sets it (a hero's
/// or a creature's) or as a mind deaf to its foes, by which the event 5's handler returns before
/// its extras (`0x534FB2`).
fn spared(strike: &Strike, around: &Around) -> bool {
    around
        .spared
        .get(strike.hit.target)
        .is_ok_and(|(making, playing)| playing.holds_bit(making.art))
        || around
            .makes
            .get(strike.hit.target)
            .is_ok_and(crate::creature_arts::Makes::bars_walks)
        || strike.struck.mind.is_some_and(|mind| mind.thinks.deaf())
}

/// What a landed strike carries besides its damage: the gold that paid it, through the gold
/// adder, which sounds it, and the strike's block sounds it once more (`0x57FD80`,
/// `0x56D9E8`); its poison, where it passes the target's resistance (`0x56DFB3`, #1354); and
/// the mark that the breath's fires spare, of a wearer of sets 27 or 31, where its fire passes
/// the target's resistance (`0x56E0A4`, #3438); neither of the poison's own strikes, of the kind
/// 17.
fn carry(
    commands: &mut Commands,
    strike: &Strike,
    landed: &opensacred_rules::fight::Landed,
    (pack, sounds): (
        Option<&mut crate::pickup::Pack>,
        &mut MessageWriter<crate::sfx::Play>,
    ),
    dice: &mut Rng,
) {
    let hit = strike.hit;
    if landed.paid > 0
        && let Some(pack) = pack
    {
        pack.add_gold(-i64::from(landed.paid));
        debug!(
            "fight: {} pays {} gold of {} for its health",
            hit.target, landed.paid, hit.attacker
        );
        sounds.write(crate::pickup::gold_sound());
    }
    if !hit.skips_dot_triggers()
        && let Some(poison) = poisons(landed, dice)
        && !refuses_poison(strike.struck.holding, &poison, hit.target)
    {
        let source = hit.attacker;
        debug!(
            "fight: {source} poisons {}: slowed by {}, {:.2} for {:.2} s",
            hit.target, poison.whole, poison.value, poison.seconds
        );
        commands
            .entity(hit.target)
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| {
                effects.poison(poison, source);
            });
    }
    if !hit.skips_dot_triggers()
        && strike
            .striker
            .holding
            .is_some_and(|holding| holding.0.sets.marks_for_fire())
        && let Some(spare) = opensacred_rules::fight::spared_by_fire(landed)
    {
        let source = hit.attacker;
        let target = hit.target;
        debug!(
            "fight: {source} marks {target} for the fires: {:.2} for {:.2} s",
            spare.value, spare.seconds
        );
        commands.queue(move |world: &mut World| {
            let Ok(mut entity) = world.get_entity_mut(target) else {
                return;
            };
            let added = if let Some(mut effects) = entity.get_mut::<crate::effects::Effects>() {
                effects.spare(spare, source)
            } else {
                let mut effects = crate::effects::Effects::default();
                let added = effects.spare(spare, source);
                entity.insert(effects);
                added
            };
            if added {
                crate::burning_bones::blaze_all_in(world, target, spare.seconds);
            }
        });
    }
}

/// The landed strike's damage as its attacker's effects make it, of the struck one of `most`
/// health: Shaddar's ward, no damage from an attacker that holds no slave's mark
/// (`0x56DAD2`, #2919), its poison still passing; the Vampiress's strike in her night form,
/// which raises her bloodlust, by day sets it to 0 but in a dungeon's sector, where it rises as by
/// night (`0x63D180`), and draws more health by it (`0x56DB08`). Then the hero's comment on a
/// strike that its armour did not resist or that its weapon's kind did not drive through
/// (`0x56DE0C`, `0x56DF73`, #1673), by the strike's whole damage.
fn damage_of(
    commands: &mut Commands,
    strike: &Strike,
    (landed, most): (&opensacred_rules::fight::Landed, u32),
    (around, lusts): (&Around, &mut Query<&mut Bloodlust>),
    remarks: &mut MessageWriter<crate::remarks::Remark>,
) -> u32 {
    let hit = strike.hit;
    let damage = landed.damage;
    let damage = if strike.struck.mind.is_some_and(|victim| {
        opensacred_rules::shaddar::wards(
            victim.creature,
            around
                .effects
                .get(hit.attacker)
                .is_ok_and(|held| held.holds(opensacred_rules::shaddar::MARK)),
        )
    }) {
        debug!(
            "fight: Shaddar's ward takes {damage} of {}'s strike",
            hit.attacker
        );
        0
    } else {
        damage
    };
    let damage = if strike.by_hero()
        && around
            .hero_arts
            .as_ref()
            .is_some_and(|arts| arts.kind == opensacred_rules::arts::VAMPIRESS_BY_NIGHT)
    {
        let was = lusts.get(hit.attacker).map_or(0.0, |lust| lust.0);
        let by_day = around
            .clock
            .as_deref()
            .is_some_and(crate::daynight::Clock::is_day);
        let place = strike.striker.from;
        let dungeon = around
            .dungeons
            .as_ref()
            .is_some_and(|dungeons| dungeons.holds(place.x, place.z));
        let lust = if by_day && !dungeon {
            0.0
        } else {
            opensacred_rules::arts::bloodlust_rises(was)
        };
        match lusts.get_mut(hit.attacker) {
            Ok(mut kept) => kept.0 = lust,
            Err(_) => {
                commands.entity(hit.attacker).insert(Bloodlust(lust));
            }
        }
        let drawn = opensacred_rules::arts::bloodlust_damage(damage, lust);
        debug!("fight: the bloodlust {lust:.2} takes the strike from {damage} to {drawn}");
        drawn
    } else {
        damage
    };
    let comment = match strike.side {
        Some(Side::Defender) => {
            armour_comment(landed, damage).map(|kind| crate::remarks::Remark::Armour { kind })
        }
        Some(Side::Attacker) => {
            weapon_comment(landed, damage, most).map(|kind| crate::remarks::Remark::Weapon { kind })
        }
        None => None,
    };
    if let Some(comment) = comment {
        debug!("fight: the strike makes the hero comment {comment:?}");
        remarks.write(comment);
    }
    damage
}

/// The values of the attacker's rare effects (#1779) of its items, the hero's worn or a
/// creature's held and worn (#4375), and the hero's sets ([`Rare::of`]), by its stored attributes
/// `striker_attributes` and with its berserk's per cent (the effect 47's list word,
/// `opensacred_rules::arts::berserk`), the struck one its opponent in them (`0x570ED0`, #3484).
fn rare_of(strike: &Strike, striker_attributes: [f32; 6], around: &Around) -> Rare {
    let (striker, struck) = (&strike.striker, &strike.struck);
    let items = items_of(striker.holding, striker.arms);
    let berserk = around
        .listed(strike.hit.attacker, opensacred_rules::arts::FRENZY)
        .map_or(0.0, |effect| f32::from(effect.level));
    Rare::of(
        &items,
        holder_of(
            striker.hero,
            striker.arms,
            striker.mind,
            around.hero_arts.as_deref(),
        ),
        striker_attributes,
        striker.holding.map(|holding| &holding.0.sets),
        berserk,
        opponent(
            (struck.hero, around.ridden.contains(strike.hit.target)),
            struck.mind,
            (struck.holding, struck.arms, struck.seat),
        ),
    )
}

/// The attacker's rare effects on the whole damage `damage` (#1779), in turn, the damage after
/// them: its wounds', of its own health `own` (`0x549460`); the hero's knock-down; its critical
/// hit's with its red flash; its split of the struck creature ([`split`]); and its gold pile.
fn rare_effects(
    commands: &mut Commands,
    strike: &Strike,
    (damage, rare, own): (u32, &Rare, Option<(u32, u32)>),
    health: &mut Health,
    (around, dice): (&Around, &mut Rng),
    (piles, sounds): (
        &mut MessageWriter<crate::drops::PileFromHit>,
        &mut MessageWriter<crate::sfx::Play>,
    ),
) -> (u32, bool) {
    // The rare effect's kind 8, its drain (`0x56FB20`), no strike of a game of one player reaches
    // (docs/re/fight.md, "The rare effects").
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    let rules = &around.rules;
    let damage = match own {
        Some(own) => opensacred_rules::fight::wounded(damage, rare.wounds, own, rules),
        None => damage,
    };
    // A heavy blow knocks a player's hero down (`0x56E366`–`0x56E8CC`, #2311), outside the
    // god mode: one held, down or knocked back, takes none (`0x56E38D`, #4147); one struck by
    // an attacker more than 4 and a roll levels above it, for at least its health, twice at most
    // until its marks are cleared, falls (`knock_down`), thrown off its horse first, keeping a
    // ninth of its health.
    let mut thrown_off = false;
    let damage = if struck.hero && !struck.immortal {
        let marks = struck.knock_marks;
        if struck.downed || struck.knock_held {
            0
        } else if opensacred_rules::fight::knocks_down(
            (striker.level, health.level),
            dice.below(2),
            (damage, health.current),
            marks.count(),
        ) {
            info!(
                "fight: {} knocks {} down, its {} marks",
                hit.attacker,
                hit.target,
                marks.count() + 1
            );
            commands.entity(hit.target).insert((
                Downed {
                    left: opensacred_rules::fight::KNOCKED_DOWN_SECONDS,
                    from: striker.from,
                    thrown: 0.0,
                },
                marks.knocked(),
            ));
            // Its butterflies, white for 6 s (the object 874, `0x56E7D2`; #3023).
            crate::knockouts::knocked_down(commands, hit.target);
            if struck.seat.and_then(crate::riding::Seat::ridden).is_some() {
                thrown_off = true;
                let me = hit.target;
                commands.queue(move |world: &mut World| crate::riding::throw_off(world, me));
            }
            opensacred_rules::fight::knocked_damage(health.current)
        } else {
            damage
        }
    } else {
        damage
    };
    // A defender both a boss and of a champion's mark takes the wider roll; the game's
    // ranks are one or the other (**hypothesis**: never both in the original either).
    let parameters = (rules.rare(opensacred_rules::fight::CRITICAL), false);
    let damage = match opensacred_rules::fight::critical(damage, rare.critical, parameters, dice) {
        Some(critical) => {
            debug!(
                "fight: {} strikes {} critically: {damage} to {critical}",
                hit.attacker, hit.target
            );
            // Its red flash at the defender, at every critical hit (`0x56EF58`, #3081;
            // docs/decisions/drawing.md, "A critical hit flashes every time").
            let target = hit.target;
            commands.queue(move |world: &mut World| {
                crate::group_looks::flash(
                    world,
                    target,
                    opensacred_rules::particles::CRITICAL_FLASH,
                );
            });
            critical
        }
        None => damage,
    };
    let before = health.current;
    split(commands, strike, rare.split, (health, around), dice);
    // A gold pile that the hit makes the struck one drop: the attacker's items' effect 856 and
    // its sets' part, held at the damage and at the health before the hit (`0x56F679`, #1779).
    if let Some((item, most)) =
        opensacred_rules::fight::gold_pile(rare.gold_pile, damage, before, dice)
    {
        piles.write(crate::drops::PileFromHit {
            creature: hit.target,
            item,
            most,
        });
        sounds.write(crate::pickup::gold_sound());
    }
    (damage, thrown_off)
}

/// The place for a split's new creature around `struck` (`0x56F0B7`–`0x56F164`;
/// docs/decisions/fight.md, "The split places its new creature beside the struck one"): the first
/// point outside the struck creature's own cell whose cell is walkable on `level` and free of
/// blocking creatures, among the 360 angles tried from `struck`'s place and heading at its own
/// reach (`opensacred_rules::minds::reach_f32(size, size)`).
fn split_place(
    struck: Entity,
    (at, facing, size, level): (Vec3, Vec3, u32, crate::terrain::Level),
    (heights, crowd): (&crate::terrain::Heights, &crate::crowd::Crowd),
) -> Option<Vec3> {
    use opensacred_rules::{fight::split, minds::Spot};
    let reach = opensacred_rules::minds::reach_f32(size, size);
    let heading = split::screen_heading(Spot::new(facing.x, facing.z));
    let from = Spot::new(at.x, at.z);
    let own = crate::paths::cell_of(from.x, from.y);
    split::places(from, heading, reach)
        .find(|place| {
            let cell = crate::paths::cell_of(place.x, place.y);
            cell != own
                && heights.walkable_on(cell, level)
                && !crowd.stops(cell, level, struck, false)
        })
        .map(|place| Vec3::new(place.x, at.y, place.y))
}

/// The split of a creature that the hero strikes, of its items' bonus 846 `value`
/// (`0x56F011`–`0x56F679`, [`opensacred_rules::fight::split`]; docs/decisions/fight.md, "The
/// split places its new creature beside the struck one"): where the struck one may be split and
/// the roll holds, a new creature of its type stands on the first cell other than the struck
/// one's own that it may stand on of the points tried from the struck creature's place and
/// heading at its own reach, on the struck creature's level ([`split_place`]); the struck one's
/// `health` is halved, and the new one made with it ([`crate::splits::make`]).
fn split(
    commands: &mut Commands,
    strike: &Strike,
    value: f32,
    (health, around): (&mut Health, &Around),
    dice: &mut Rng,
) {
    use opensacred_rules::fight::split;
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    let Some(mind) = struck.mind else {
        return;
    };
    let boss = struck.rank.is_some_and(|rank| rank.0 == Rank::Boss);
    let marks = (mind.split(), boss, mind.fled());
    if !split::may_split(striker.hero, !struck.hero, marks, mind.size())
        || !split::splits(value, dice)
    {
        return;
    }
    let (Some(heights), Some(crowd)) = (around.heights.as_deref(), around.crowd.as_deref()) else {
        return;
    };
    let level = struck.on;
    let Some(at) = split_place(
        hit.target,
        (struck.at, struck.facing, mind.size(), level),
        (heights, crowd),
    ) else {
        debug!(
            "fight: {} splits {}, which has no room",
            hit.attacker, hit.target
        );
        return;
    };
    let half = split::halved(health.current);
    info!(
        "fight: {} splits {}, each of health {half}",
        hit.attacker, hit.target
    );
    health.current = half;
    let made = crate::splits::Split {
        struck: hit.target,
        at,
        level,
        health: half,
    };
    commands.queue(move |world: &mut World| crate::splits::make(world, made));
}

/// The health that the strike of `damage` takes, the damage that the resolution answers: the
/// struck one's health falls by it (`0x56F8B9`–`0x56F9AA`) but where the scripts' mark leaves it
/// `unharmed`, what it held before kept for the leech (`0x56F855`); a lethal blow on a rider
/// leaves it 1 health and fells its horse instead, whose death throws it off (`0x56F8DB`, #2299);
/// the Vampiress's blood bat feeds its master; the attacker's effect 842 and its life leech of its
/// rare effects `rare`; and her guarding bats `guards` take the damage on themselves.
fn take_health(
    commands: &mut Commands,
    strike: &Strike,
    (damage, unharmed, thrown_off, rare): (u32, bool, bool, &Rare),
    (health, guards): (&mut Health, &[(Entity, u32)]),
    (around, dice): (&Around, &mut Rng),
    sounds: &mut MessageWriter<crate::sfx::Play>,
) -> u32 {
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    let rules = &around.rules;
    let before = health.current;
    if !struck.immortal && !unharmed {
        health.current = health.current.saturating_sub(damage);
    }
    // `crate::riding::throw_off` dismounts a knocked-down rider synchronously before `0x56F8DB`, so
    // a knock-down hit whose critical proc exceeds remaining health never fells the horse.
    if health.current == 0
        && !thrown_off
        && let Some(horse) = struck.seat.and_then(crate::riding::Seat::ridden)
    {
        health.current = 1;
        commands.queue(move |world: &mut World| crate::riding::fell(world, horse));
    }
    // An attacker of the flags' bit `0x100` and the mark's bit `0x100` that has a master, the
    // Vampiress's blood bat, feeds its master half of its strike, at most what it lacks
    // (`0x56F9B0`–`0x56FB0B`, #4103).
    if let (Some(mind), Some(follower)) = (striker.mind, striker.follower)
        && mind.flags & opensacred_rules::minds::FOLLOWS != 0
        && mind.mark() & opensacred_rules::arts::BAT_FEEDS != 0
    {
        let fed = opensacred_rules::arts::feed(damage);
        if fed > 0 {
            commands
                .entity(follower.master)
                .entry::<Health>()
                .and_modify(move |mut fed_one| {
                    if fed_one.current > 0 {
                        fed_one.current = (fed_one.current + fed).min(fed_one.most);
                    }
                });
        }
    }
    // The attacker's effect 842 then raises the damage that the resolution returns by what it
    // pays of its own health, keeping 1 (`0x5706F8`–`0x5707F1`, #1366): the struck one's
    // health has fallen already, so the raise takes none of it, while the wound and the
    // number shown take it, and it flashes red at the attacker where it pays (856,
    // `0x570803`, #3081). The hero's sets add their part to its items' value (M21,
    // `0x570721`).
    let cost = opensacred_rules::fight::painkiller(damage, rare.painkiller, rules);
    if cost > 0 {
        let attacker = hit.attacker;
        commands.queue(move |world: &mut World| {
            crate::group_looks::flash(
                world,
                attacker,
                opensacred_rules::particles::PAINKILLER_FLASH,
            );
        });
    }
    let damage = damage + cost;
    // Its life leech takes back a share of the raised damage, held at what the struck one's
    // health held before, by their distance, but from a poison's strike
    // (`0x5708D3`–`0x570A80`); its beam (the variant 2) goes from its spine to a bone of the
    // struck one's at random, with `SPELL_LASER` at the struck one.
    let life = if hit.ticks() {
        0.0
    } else {
        opensacred_rules::fight::leech(
            (damage, before),
            (rare.leech, around.difficulty().leech()),
            (striker.from - struck.at).xz().length().round(),
            rules,
        )
    };
    if cost > 0 || life > 0.0 {
        debug!(
            "fight: {} pays {cost} for its strike and leeches {life:.2}",
            hit.attacker
        );
        commands
            .entity(hit.attacker)
            .entry::<Health>()
            .and_modify(move |mut own| {
                if own.current == 0 {
                    return;
                }
                if cost > 0 {
                    own.current = opensacred_rules::fight::painkiller_paid(own.current, cost);
                }
                if life > 0.0 {
                    own.current = opensacred_rules::fight::leeched((own.current, own.most), life);
                }
            });
    }
    if life > 0.0 {
        let bone = usize::try_from(dice.below(50)).unwrap_or(0);
        crate::beams::lay(
            commands,
            (
                crate::beams::End::spine(hit.attacker),
                crate::beams::End::bone(hit.target, bone),
            ),
            opensacred_rules::particles::DRAIN_BEAM,
        );
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(LEECH_SOUND),
            at: Some(hit.target),
            rate: (0.5, crate::sfx::Roll::None),
        });
    }
    // Her guarding bats take the damage that the resolution answered on themselves, in her
    // list's order, and her health rises by what they took, at most to its most, before her
    // death is asked, under god mode too (`0x54E350` at `0x532727`; docs/re/arts.md, "The
    // Vampiress's", #4103).
    if damage > 0 && !guards.is_empty() && !unharmed {
        let mut healths: Vec<u32> = guards.iter().map(|&(_, health)| health).collect();
        let (passed, taken) = opensacred_rules::arts::guard(damage, &mut healths);
        for (&(bat, _), left) in guards.iter().zip(healths).take(passed) {
            commands
                .entity(bat)
                .entry::<Health>()
                .and_modify(move |mut health| health.current = left);
            // The hits' plain burst at each bat that the guard passes through
            // (`0x54E350`, #4130).
            commands.write_message(crate::hit_sparks::Guarded(bat));
        }
        health.current = (health.current + taken).min(health.most);
        if taken > 0 {
            commands.trigger(crate::blood_stains::Wash(hit.target));
        }
        debug!(
            "fight: {}'s guarding bats take {taken} of {damage}",
            hit.target
        );
    }
    damage
}

/// The hit's signs, of the strike's `damage` and the struck one's `health` after it: the open
/// wound of one that lives through it ([`wound`]); the stun of a creature that lives through it,
/// which leaves its swing or its walk and stands, held for half a second (`0x56D70A`–`0x56D750`),
/// the burning light's sparks at its neck the while (816, `0x56D739`; #3081); the Dwarf's frenzy,
/// which his landed strike raises while his 1082's effect holds (`0x56DC09`); the struck one's
/// bar; its line, where the hit did damage (even on a killing blow, using pre-hit health for
/// `CRITICALHIT`, `0x532161`, #711), unless the hit is an object's (`0x5320D2`, #3471); and the
/// damage's number over it.
fn show(
    commands: &mut Commands,
    strike: &Strike,
    (landed, damage, rolls): (&opensacred_rules::fight::Landed, u32, WoundRolls),
    (health, health_before): (&Health, u32),
    (around, dice): (&Around, &mut Rng),
    signs: &mut Signs,
) {
    let hit = strike.hit;
    if health.current > 0 {
        wound(commands, (hit.target, hit.attacker), damage, rolls, dice);
        if let Some(blow) = set_blow(strike, around) {
            signs.set_blows.write(blow);
        }
    }
    if landed.stunned && health.current > 0 && strike.struck.mind.is_some() {
        debug!("fight: {} stuns {}", hit.attacker, hit.target);
        crate::holding_sights::burn(
            commands,
            hit.target,
            opensacred_rules::particles::STUN_LIGHT,
        );
        let mut stunned = commands.entity(hit.target);
        stunned.remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
        stunned
            .entry::<crate::ai::Mind>()
            .and_modify(|mut mind| mind.shocked());
    }
    if strike.by_hero()
        && around
            .hero_arts
            .as_ref()
            .is_some_and(|arts| arts.kind == DWARF)
        && let Some(whole) = around
            .listed(hit.attacker, opensacred_rules::arts::FRENZY)
            .map(|effect| effect.whole)
    {
        commands
            .entity(hit.attacker)
            .entry::<Frenzy>()
            .or_default()
            .and_modify(move |mut frenzy| {
                frenzy.0 = opensacred_rules::arts::frenzy_rises(frenzy.0, whole);
                debug!("fight: the frenzy rises to {:.2}", frenzy.0);
            });
    }
    debug!(
        "fight: {} hits {} for {damage}, health {}/{}",
        hit.attacker, hit.target, health.current, health.most
    );
    signs.struck.write(Struck {
        target: hit.target,
        attacker: Some(hit.attacker),
        damage,
        health: health.current,
        most: health.most,
        shooter: shooter(hit),
        through: Some(landed.through),
    });
    if damage > 0 && !hit.object {
        signs.lines.write(crate::voices::Speak::hit(
            hit.target,
            health_before,
            health.most,
        ));
    }
    let at = number_start(strike.struck.at);
    let number = |text: u32, color| {
        (
            Number {
                at,
                left: NUMBER_SHOWS,
                text: text.to_string(),
                color,
                label: None,
            },
            DespawnOnExit(AppState::InGame),
        )
    };
    // An attacker of an element set's flag splits a damage of 10 or more into two numbers, the
    // first yellow whoever is struck and the second in the flag's colour, and lights the struck
    // one with the flag's overlay where it wears no other (`0x5321AD`–`0x532571`).
    let flags = strike
        .striker
        .holding
        .map_or(0, |holding| holding.0.sets.flags);
    match opensacred_rules::set_bonuses::split_number(flags, damage) {
        Some(([most, tenth], bit)) => {
            commands.spawn(number(most, NUMBER_COLOR));
            let color = SPLIT_COLORS.get(bit).copied().unwrap_or(NUMBER_COLOR);
            commands.spawn(number(tenth, color));
            if let Some(&texture) = opensacred_rules::set_bonuses::SPLIT_SKINS.get(bit)
                && let Ok(mut struck) = commands.get_entity(hit.target)
            {
                // An ask of this frame's, a spell's, stands.
                struck
                    .entry::<crate::skins::Asked>()
                    .or_insert(crate::skins::Asked(
                        crate::skins::Overlay::Split(texture),
                        opensacred_rules::set_bonuses::SPLIT_SKIN_SECONDS,
                    ));
            }
        }
        None => {
            commands.spawn(number(
                damage,
                number_color(strike.at_hero(), strike.struck.followed),
            ));
        }
    }
}

/// The struck one's death of the strike of `damage`, its health 0 (the AI's state 9,
/// `0x53E7C0`), its dying clip `npcs::die`'s roll: a strike whose record's kind is not 0 marks
/// it, a hero or not, before its dying roll of the blood fountain (`0x532AEE`–`0x532AF5`); a
/// magic skeleton or an undead goblin may rise again, a skeleton draining a lower killer
/// (`0x532BD6`, #1199); and the kill's gains (`0x534763`–`0x534D71`, `0x57D860`; docs/re/fight.md,
/// "Who is sent the experience"): a hero that killed it earns its experience, the hero's
/// follower's kill too, a creature that killed it through a [`Kill`], and the hero's or its
/// follower's kill makes the player's statistics' record. `striker_attributes` holds the
/// attacker's stored attributes.
fn death(
    commands: &mut Commands,
    strike: &Strike,
    (landed, damage, undead_marked): (&opensacred_rules::fight::Landed, u32, bool),
    (health, striker_attributes): (&Health, [f32; 6]),
    (around, attackers): (&Around, &Query<StrikerData>),
    (dice, experience): (&mut Dice, &mut Experience),
    (kills, statistics): (&mut MessageWriter<Kill>, &mut Statistics),
) {
    let (hit, striker, struck) = (strike.hit, &strike.striker, &strike.struck);
    let rules = &around.rules;
    if hit.marks() {
        commands
            .entity(hit.target)
            .insert(struck.knock_marks.marked());
    }
    let by_creature = !striker.hero && !struck.hero;
    // The killer's master where it is the hero's follower, hired or summoned (the hero's
    // list `+0x39C`, `0x4FC900`), whose kill drops (#2804) and makes the statistics'
    // record (below).
    let heros_follower = striker
        .follower
        .and_then(|follower| attackers.get(follower.master).ok())
        .filter(|&(_, master_hero, ..)| master_hero && !struck.hero);
    let rank_of = struck.rank.map_or(Rank::Common, |rank| rank.0);
    // The chance is cut where the record's kind is not 0, whatever the strike is (`0x532BD6`).
    let plain = !hit.marks();
    // The killer's potions' effects: the purple's banishes the undead, the blue's adds
    // to the experience (#1353).
    let killer = around
        .effects
        .get(hit.attacker)
        .map(|effects| effects.list())
        .unwrap_or_default();
    let banished = potions::banishes(&killer);
    // The hero's sets cut the rising chance where it kills (`0x532C6F`, #1727), and its
    // exorcism may lay the undead to rest (`0x532D9F`, M20).
    let sets = striker
        .holding
        .filter(|_| striker.hero)
        .map(|holding| &holding.0.sets);
    let exorcism = (
        exorcist(
            holder_of(
                striker.hero,
                striker.arms,
                striker.mind,
                around.hero_arts.as_deref(),
            ),
            striker.holding,
            striker.arms,
            striker_attributes,
        ),
        rules.rare(opensacred_rules::undead::EXORCISM),
    );
    // The killing blow's whole damage and its fire's part as it came through, which
    // halves the chance by its roll (`0x532BFC`, #3385).
    let fire = whole(landed.through[1]);
    let fate = struck.mind.map_or(crate::undead::Fate::Dies, |victim| {
        let fate = crate::undead::rolls(
            &mut dice.0,
            victim,
            rank_of,
            (plain, banished, undead_marked),
            (damage, fire),
            (sets, exorcism),
        );
        if let crate::undead::Fate::Rises(_) = fate {
            crate::undead::drain(
                commands,
                (hit.attacker, hit.target),
                (victim.creature, rules.on_bronze(health.level)),
                striker.level,
            );
        }
        // Under the tentacles a rise rolled is a last death, after the magic skeleton's drain,
        // which comes all the same (`0x532E8D`).
        fate.last_under_tentacles(striker.hero && tentacled(&killer))
    });
    // An Underworld hunter's hunted one bursts as it dies (`0x5337FF`).
    let hunted = striker
        .mind
        .zip(struck.mind)
        .is_some_and(|(killer, victim)| {
            opensacred_rules::minds::hunts(killer.creature, victim.creature)
        });
    if let crate::undead::Fate::Bursts = fate {
        commands.entity(hit.target).insert(crate::undead::Bursts);
    } else if hunted && fate.rises().is_none() {
        commands.entity(hit.target).insert(crate::undead::Bursts);
    }
    let rises = fate.rises();
    // A creature that a raising stood up gives no experience (`0x534857`, #1856).
    let raised = struck
        .mind
        .is_some_and(|victim| victim.flags & opensacred_rules::casts::RAISED != 0);
    // Who the kill's gains go to (docs/re/fight.md, "Who is sent the experience"): none
    // of the hero's own death.
    let gains = if struck.hero {
        Gains::default()
    } else {
        let killed_by = if striker.hero {
            Killer::Hero
        } else if heros_follower.is_some() {
            Killer::Follower
        } else {
            Killer::Creature
        };
        kills::gains(killed_by, raised, rises.is_some())
    };
    // A creature's kill, the hero's follower's too, whose raising may chain on it
    // (`0x534D71`–`0x534E9B`); none where the victim rises again. A raised victim's is told and
    // earns its killer nothing, its event's amount 0 (`0x534857`).
    if !striker.hero && gains.earner.is_some() {
        kills.write(Kill {
            killer: hit.attacker,
            victim: hit.target,
            worth: struck
                .worth
                .copied()
                .filter(|_| gains.worth)
                .unwrap_or(Worth([0, 0])),
            level: health.level,
            rank: rank_of,
            earns: gains.earner == Some(Earner::Killer) && gains.worth && struck.worth.is_some(),
            fixed: None,
        });
    }
    // A player's hero killed pays a creature of the class 10 alone, its fixed amount, which the
    // killer takes as a kill's (`0x533547`–`0x5335D8`; docs/re/fight.md, "The hero's levels").
    if let Some(mind) = striker.mind.filter(|_| struck.hero && !striker.hero) {
        let earned = opensacred_rules::fight::hero_killers_experience(
            (mind.class, striker.level, mind.flags),
            (striker.follower.is_some(), striker.alive && mind.hostile()),
            rules.difficulty(),
        );
        if earned > 0 {
            kills.write(Kill {
                killer: hit.attacker,
                victim: hit.target,
                worth: Worth([0, 0]),
                level: health.level,
                rank: Rank::Common,
                earns: true,
                fixed: Some(earned),
            });
        }
    }
    // The foe the hero or its follower kills, which the statistics window's last foe and
    // hit chance and the statistics tab show (the player's statistics' record;
    // **seen**: kept at the kill, with its most health, #1525).
    let recorder = if !gains.records {
        None
    } else if striker.hero {
        // `0x424250` always computes hit-chance snapshots from unweighed getters (`0x56AA10`,
        // `0x56AA90`), never strike-weighed values.
        Some(striker.combat.0)
    } else {
        heros_follower.map(|(combat, ..)| combat.0)
    };
    if let Some(hero_combat) = recorder {
        // The kills' records, which also supply the last foe, with the hero's chances of the
        // kill's moment (`0x424250`; creature 0 is an unpopulated-slot sentinel in `0x6DDCC0`).
        let creature = struck.mind.map_or(0, |mind| mind.creature);
        if creature != 0
            && let Some(records) = statistics.records.as_deref_mut()
        {
            let foe = crate::statistics::foe_of(
                creature,
                struck.name,
                health,
                &struck.combat.0,
                rules.getters(rank_of),
                rules,
            );
            let chances = (
                opensacred_rules::statistics::chance(hero_combat.attack, foe.defence),
                opensacred_rules::statistics::chance(foe.attack, hero_combat.defence),
            );
            records.record(foe, chances);
        }
        // The kills' counter of the same record (`+0x56F0`, #1611).
        if let Some(tally) = statistics.tally.as_deref_mut() {
            tally.killed();
        }
    }
    // The items' effect 843 by the attributes of their bearer, the blue potions' share of
    // the killer's, and the hero's sets' (#1727, #2805, #3394, #3586).
    let (holding_of, attributes_of, sets) = match gains.bonus {
        Bonus::Hero => (
            striker.holding,
            striker_attributes,
            striker
                .holding
                .map_or(0.0, |holding| holding.0.sets.experience()),
        ),
        Bonus::Master => (
            heros_follower.and_then(|(_, _, _, _, (_, _, holding, ..), _)| holding),
            heros_follower.map_or([0.0; 6], |(combat, ..)| combat.0.attributes),
            0.0,
        ),
        Bonus::None => (None, [0.0; 6], 0.0),
    };
    let bonus = if gains.bonus == Bonus::None {
        0.0
    } else {
        killers_bonus(
            gains.bonus,
            around.hero_arts.as_deref().map_or(0, |arts| arts.kind),
            holding_of,
            attributes_of,
            &killer,
        )
    };
    let worth = struck
        .worth
        .filter(|_| gains.earner == Some(Earner::Hero) && gains.worth)
        .map(|worth| (*worth, struck.rank.copied(), (bonus, sets)));
    let drop_as_hero = !striker.hero
        && !struck.hero
        && striker.mind.is_some_and(|mind| {
            opensacred_rules::drops::counts_as_hero_killer(mind.creature, mind.side, mind.turned)
        });
    let killed_by = (!striker.hero && !struck.hero && !drop_as_hero)
        .then(|| striker.mind.map(|mind| (mind.creature, striker.level)))
        .flatten();
    fell(
        commands,
        (experience, rules),
        (
            hit.target,
            (
                by_creature,
                heros_follower.is_some(),
                drop_as_hero,
                killed_by,
            ),
            rises,
        ),
        health,
        worth,
    );
}

/// A creature as a strike's opponent, against whose class the other's items' slots count
/// (`opensacred_rules::fight::HurledAt`, #3417): the hero's side the heroes', a creature's its
/// mind's; with a ranged weapon in a hand or of the type's mark 8; riding or a ridden horse
/// (`0x568D70`, `+0x1EC`).
fn opponent(
    (is_hero, ridden): (bool, bool),
    mind: Option<&crate::ai::Mind>,
    (holds, arms, seat): (
        Option<&Holding>,
        Option<&crate::npcs::Arms>,
        Option<&crate::riding::Seat>,
    ),
) -> HurledAt {
    HurledAt {
        thrower: 0,
        side: if is_hero {
            opensacred_rules::minds::HEROES
        } else {
            mind.map_or(0, |mind| mind.side)
        },
        ranged: holds.is_some_and(|holds| holds.0.ranged)
            || arms.is_some_and(crate::npcs::Arms::ranged)
            || mind.is_some_and(|mind| mind.mark() & 0xFFF == MAGICIANS_MARK),
        mounted: ridden
            || seat.and_then(crate::riding::Seat::ridden).is_some()
            || mind.is_some_and(|mind| mind.rides),
    }
}

/// The mark of the type's magicians (`+0x25F`'s low 12 bits), against whom the slots of the class
/// `0x80` count with those that hold a ranged weapon.
const MAGICIANS_MARK: u16 = 8;

/// The items whose slots a creature's record reads: the hero's worn, a creature's held and worn.
fn items_of(holds: Option<&Holding>, arms: Option<&crate::npcs::Arms>) -> Vec<ItemValues> {
    match (holds, arms) {
        (Some(holds), _) => holds.0.items.clone(),
        (None, Some(arms)) => arms.item_values(),
        (None, None) => Vec::new(),
    }
}

/// Kills each creature slain outright ([`Slay`]): its health 0, it dies at nobody's hands, no kill
/// and no experience (`npcs::Dies::unkilled`), with no strike, number or line; an immortal one
/// lives.
fn slay(
    mut commands: Commands,
    mut slays: MessageReader<Slay>,
    mut targets: Query<(&mut Health, Has<Immortal>), Without<Dies>>,
) {
    for slay in slays.read() {
        let Ok((mut health, immortal)) = targets.get_mut(slay.target) else {
            continue;
        };
        if immortal || health.current == 0 {
            continue;
        }
        health.current = 0;
        info!("fight: {} is slain outright", slay.target);
        commands.entity(slay.target).insert(Dies::unkilled());
    }
}

/// Kills each creature that dies suddenly ([`SuddenDeath`], the event 9's case `0x52F3C3`;
/// docs/re/fight.md, "The sudden death (the event 9)"): its health 0, with no strike, so with no
/// number, line, blood or drop and no record in the statistics or the regions (`npcs::Dies`'
/// `sudden`); the hero that killed it earns its experience as a strike's kill gives it, raised or
/// not, and its mount the same (`0x52F471`), another killer through its [`Kill`]; the scripts
/// count it as a kill and run its death's function. Of no killer it gives no one experience and
/// is no kill, its death's function still run (`0x52F6CC`). Its death takes it off its mount or its
/// rider (`0x551E40`), as any death's does (`npcs::carry_riders`, `riding::carry`). One with a
/// dialogue dies in its dying clip and lies (`0x52F72A`); any other is gone at once, hidden and
/// destroyed ([`Vanishes`]). An immortal one lives.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(crate) fn die_suddenly(
    mut commands: Commands,
    mut deaths: MessageReader<SuddenDeath>,
    (mut experience, rules): (ResMut<Experience>, Res<Rules>),
    mut targets: Query<
        (
            &mut Health,
            Option<&Worth>,
            Option<&Ranked>,
            Has<Immortal>,
            Has<crate::npcs::Talk>,
            Has<QuestWeapon>,
        ),
        (Without<Dies>, Without<Body>),
    >,
    heroes: Query<
        (
            Option<&Base>,
            Option<&crate::effects::Effects>,
            Option<&Holding>,
            Option<&Combat>,
        ),
        With<Body>,
    >,
    mut kills: MessageWriter<Kill>,
) {
    for death in deaths.read() {
        let Ok((mut health, worth, rank, immortal, talks, spared)) = targets.get_mut(death.target)
        else {
            continue;
        };
        // The effect 54's bit spares it (`0x52F3C3`).
        if immortal || spared || health.current == 0 {
            continue;
        }
        health.current = 0;
        let mut dies = Dies::default();
        dies.sudden = true;
        dies.vanishes = !talks;
        match death.killer {
            // Of no killer: no one's experience and no kill (`0x52F6CC`).
            None => {
                dies.by_creature = true;
                dies.killed = false;
            }
            Some(killer) => suddenly_killed(
                &mut commands,
                (&mut experience, &rules, &mut kills),
                (killer, heroes.get(killer).ok()),
                (death.target, &health, worth, rank),
                &mut dies,
            ),
        }
        info!(
            "fight: {} dies suddenly at {}'s hands",
            death.target,
            death
                .killer
                .map_or_else(|| "nobody".to_owned(), |killer| killer.to_string())
        );
        commands.entity(death.target).insert(dies);
        if !talks {
            commands
                .entity(death.target)
                .insert((Vanishes::default(), Visibility::Hidden));
        }
    }
}

/// What the killer `killer` of a creature that dies suddenly takes ([`die_suddenly`]): the hero,
/// of its `hero` state, its experience as a strike's kill gives it, raised or not, and its mount
/// the same (`0x52F471`); another its [`Kill`].
#[expect(
    clippy::type_complexity,
    reason = "the hero's state as its query gives it"
)]
fn suddenly_killed(
    commands: &mut Commands,
    (experience, rules, kills): (&mut Experience, &Rules, &mut MessageWriter<Kill>),
    (killer, hero): (
        Entity,
        Option<(
            Option<&Base>,
            Option<&crate::effects::Effects>,
            Option<&Holding>,
            Option<&Combat>,
        )>,
    ),
    (target, health, worth, rank): (Entity, &Health, Option<&Worth>, Option<&Ranked>),
    dies: &mut Dies,
) {
    if let Some((base, effects, holding, combat)) = hero {
        let effects = effects.map(|effects| effects.list()).unwrap_or_default();
        let bonus = Slayer::of(base.map_or(0, |base| base.id), &effects, holding, combat).bonus;
        let worth = worth.map(|worth| (*worth, rank.copied(), bonus));
        let earned = earn(experience, rules, target, health, worth);
        // Its mount takes the same, whole, where it rides (the event `0x10D`, #3393).
        if earned > 0 {
            commands.queue(move |world: &mut World| crate::npcs::mount_earns(world, earned));
        }
    } else {
        dies.by_creature = true;
        kills.write(Kill {
            killer,
            victim: target,
            worth: worth.copied().unwrap_or(Worth([0, 0])),
            level: health.level,
            rank: rank.map_or(Rank::Common, |rank| rank.0),
            earns: worth.is_some(),
            fixed: None,
        });
    }
}

/// Destroys each creature dead suddenly once [`VANISHES_AFTER`] frames of the play have run
/// since its death ([`Vanishes`], `sdk_DESTROY` at `0x52FA42`), as a hidden body's end destroys
/// it (`undead::Destroyed`); one that its death's function gave health back stands again, seen
/// (`0x53E460`, `scripts`).
fn vanish(mut commands: Commands, mut vanishing: Query<(Entity, &mut Vanishes, Has<Dies>)>) {
    for (entity, mut vanishes, dead) in &mut vanishing {
        if !dead {
            commands
                .entity(entity)
                .remove::<Vanishes>()
                .insert(Visibility::Inherited);
            continue;
        }
        vanishes.0 += 1;
        if vanishes.0 >= VANISHES_AFTER {
            commands
                .entity(entity)
                .remove::<Vanishes>()
                .insert(crate::undead::Destroyed(0.0));
        }
    }
}

/// Whether the sets that `holding` wears refuse `poison` to `target`, which then takes none
/// (`opensacred_rules::set_bonuses::Stats::refuses_poison`, set 56's).
fn refuses_poison(
    holding: Option<&Holding>,
    poison: &opensacred_rules::fight::Poison,
    target: Entity,
) -> bool {
    let refuses = holding.is_some_and(|holding| holding.0.sets.refuses_poison(poison));
    if refuses {
        debug!("fight: {target}'s sets refuse its poison");
    }
    refuses
}

/// Takes each strike from nobody ([`Burn`], `0x56B130` for the attacker's id 0;
/// `opensacred_rules::fight::nobodys_strike`): its damage, through the target's resistances, takes
/// its health down and shows over it, its poison poisons it, and at 0 it dies at nobody's hands,
/// no kill and no experience (`npcs::Dies::unkilled`); it makes no foe of anyone.
/// An immortal target takes none, and a player's hero held, by a knock-back or lying knocked down,
/// takes 0 (`0x56E38D`, #4373).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn burn(
    mut commands: Commands,
    mut burns: MessageReader<Burn>,
    mut dice: ResMut<Dice>,
    rules: Res<Rules>,
    mut targets: Query<
        (
            &mut Health,
            &Combat,
            &GlobalTransform,
            Has<Body>,
            Has<Immortal>,
            Option<&crate::ai::Mind>,
            (
                Has<Downed>,
                Has<crate::knock_down::KnockHeld>,
                Has<crate::followers::Follower>,
                Option<&Holding>,
            ),
        ),
        Without<Dies>,
    >,
    mut struck: MessageWriter<Struck>,
) {
    for burn in burns.read() {
        let Ok((
            mut health,
            defender,
            at,
            hero_hit,
            immortal,
            mind,
            (downed, knock_held, follows, holding),
        )) = targets.get_mut(burn.target)
        else {
            continue;
        };
        if health.current == 0 {
            continue;
        }
        let landed =
            opensacred_rules::fight::nobodys_strike(defender.0, burn.damages, &rules, &mut dice.0);
        // Shaddar's ward takes nobody's damage whole (`0x56DAD2`, #2919), and the hold of a
        // player's hero (`0x56E38D`), which leaves the strike's poison as it is.
        let held = hero_hit && (downed || knock_held);
        let damage = if held
            || mind.is_some_and(|mind| opensacred_rules::shaddar::wards(mind.creature, false))
        {
            0
        } else {
            landed.damage
        };
        if !immortal {
            health.current = health.current.saturating_sub(damage);
        }
        debug!(
            "fight: nobody strikes {} for {damage}, health {}/{}",
            burn.target, health.current, health.most
        );
        // Its poison, as any strike's (`0x56DFB3`): nobody's, by which the poisons it gives add
        // up as one source's, and whose strikes the poisoned one takes from itself.
        if let Some(poison) = poisons(&landed, &mut dice.0)
            && !refuses_poison(holding, &poison, burn.target)
        {
            debug!(
                "fight: nobody poisons {}: {:.2} for {:.2} s",
                burn.target, poison.value, poison.seconds
            );
            commands
                .entity(burn.target)
                .entry::<crate::effects::Effects>()
                .or_default()
                .and_modify(move |mut effects| {
                    effects.poison(poison, Entity::PLACEHOLDER);
                });
        }
        struck.write(Struck {
            target: burn.target,
            attacker: None,
            damage,
            health: health.current,
            most: health.most,
            shooter: None,
            through: Some(landed.through),
        });
        // A strike from nobody is an FX object's, of the category 12: no line of the struck one
        // (`0x5320D2`, #3471).
        commands.spawn((
            Number {
                at: number_start(at.translation()),
                left: NUMBER_SHOWS,
                text: damage.to_string(),
                color: number_color(hero_hit, follows),
                label: None,
            },
            DespawnOnExit(AppState::InGame),
        ));
        if health.current == 0 {
            info!("fight: nobody's strike kills {}", burn.target);
            commands.entity(burn.target).insert(Dies::unkilled());
        }
    }
}

/// Gives `target`, which lives through a strike of `attacker` of the whole damage `damage`, the
/// open wound that the rolls of `items`, `sets` and `wounded` give
/// (`opensacred_rules::fight::open_wound`; #1727, M15): the effect 23 of the value `⌊damage/10⌋`
/// from the attacker, unless it bleeds by then; and the blood fountains of the part 100 that its
/// rolls call (`blood_fountains::spurt_at_hit`, #3159).
fn wound(
    commands: &mut Commands,
    (target, attacker): (Entity, Entity),
    damage: u32,
    (items, sets, wounded): WoundRolls,
    dice: &mut Rng,
) {
    let wounding = opensacred_rules::fight::open_wound(items, sets, wounded, dice);
    if wounding.fountains > 0 {
        crate::blood_fountains::spurt_at_hit(commands, target, wounding.fountains);
    }
    let Some(seconds) = wounding.seconds else {
        return;
    };
    let value = opensacred_rules::fight::wound_value(damage);
    debug!("fight: {attacker} wounds {target}: {value} for {seconds:.1} s");
    commands
        .entity(target)
        .entry::<crate::effects::Effects>()
        .or_default()
        .and_modify(move |mut effects| {
            effects.wound(value, seconds, attacker);
        });
}

/// The `Creature.pak` type id of a strike participant, used for `Bonus::holds(holder)` when
/// testing whether its worn items set the `+0x2B7` bit `0x40` mark (`0x57A5AC`).
fn holder_of(
    hero: bool,
    arms: Option<&crate::npcs::Arms>,
    mind: Option<&crate::ai::Mind>,
    hero_arts: Option<&crate::arts::HeroArts>,
) -> u32 {
    if hero {
        hero_arts.map_or(0, |arts| arts.kind)
    } else {
        arms.map_or_else(
            || mind.map_or(0, |mind| mind.creature),
            |arms| arms.creature_id(),
        )
    }
}

/// The exorcism of a killer of type `holder`, the hero that holds `holding` or a creature of the
/// `arms`, of the stored attributes `attributes` (`0x532D39`): its items' effect 863 with a null
/// opponent (`0x570ED0(863, 0)`, so opponent-classed slots count too, #4375), grown by the hero's
/// sets (`set_bonuses::Stats::exorcist`, #1727's M20).
fn exorcist(
    holder: u32,
    holding: Option<&Holding>,
    arms: Option<&crate::npcs::Arms>,
    attributes: [f32; 6],
) -> f32 {
    let value = opensacred_rules::fight::item_effect(
        &items_of(holding, arms),
        holder,
        opensacred_rules::undead::EXORCISM,
        attributes,
        None,
    );
    holding.map_or(value, |holding| holding.0.sets.exorcist(value))
}

/// A kind's damage as it came through, truncated (`__ftol`), none below 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a strike's damage, not negative, far below the integers' range"
)]
fn whole(damage: f32) -> u32 {
    damage.max(0.0) as u32
}

/// Who killed a fallen creature for drops and boss credit ([`fell`]): whether another creature
/// killed it, whether that creature is the hero's follower, whether it counts as the local hero
/// (`0x533BA8`), and the non-player killer's `(creature_type, level)` when distinct from the hero.
type KillCredit = (bool, bool, bool, Option<(u32, u32)>);

/// What a kill is worth to its earner: the victim's worth, its rank, and the earner's bonus and
/// its sets' share ([`fell`]).
type KillWorth = (Worth, Option<Ranked>, (f32, f32));

/// Fells `target`, at `health`: it dies, its dying clip `npcs::die`'s roll, and where the hero
/// killed it, of `worth`, its rank and the hero's bonuses (`potions::mentored`, its sets'), the
/// hero earns its experience (`0x534763`–`0x534D71`, `0x57D860`), twice for a boss and 1.5 times
/// for a champion; the experience earned. A creature killed by another (`by_creature`, #630) drops
/// nothing unless its killer is the hero's follower (`by_follower`, #2804), and its killer earns
/// its experience through the [`Kill`] that [`resolve`] sends (`npcs::earn`, #690). An undead that
/// `rises` gives nothing (`undead`, #1199), and a skeleton warrior that rises falls as the body of
/// the type it changes into (`undead::change`, #1260).
fn fell(
    commands: &mut Commands,
    (experience, rules): (&mut Experience, &Rules),
    (target, (by_creature, by_follower, drop_as_hero, killed_by), rises): (
        Entity,
        KillCredit,
        Option<crate::undead::Rises>,
    ),
    health: &Health,
    worth: Option<KillWorth>,
) -> u32 {
    let mut dies = if by_creature {
        Dies::by_creature()
    } else {
        Dies::default()
    };
    dies.by_follower = by_follower;
    dies.drop_as_hero = drop_as_hero;
    dies.killed_by = killed_by;
    dies.rises = rises.is_some();
    commands.entity(target).insert(dies);
    let Some(rises) = rises else {
        let earned = earn(experience, rules, target, health, worth);
        // Its mount takes the same, whole, where it rides (`0x5319B1`–`0x531A37`, #3393).
        if earned > 0 {
            commands.queue(move |world: &mut World| crate::npcs::mount_earns(world, earned));
        }
        return earned;
    };
    info!("fight: {target} falls and will rise");
    if rises.changes_into().is_some() {
        commands.queue(move |world: &mut World| {
            crate::undead::change(world, target, rises, by_creature);
        });
    } else {
        commands.entity(target).insert(rises);
    }
    0
}

/// The experience the hero earns of `target`, at `health`, of `worth`, its rank and the hero's
/// bonus ([`fell`]): of the victim's level and the hero's.
fn earn(
    experience: &mut Experience,
    rules: &Rules,
    target: Entity,
    health: &Health,
    worth: Option<KillWorth>,
) -> u32 {
    let Some((worth, rank, bonus)) = worth else {
        return 0;
    };
    let rank = rank.unwrap_or_default().0;
    let earned = experience_with(worth.0, health.level, experience.level, rules, bonus, rank);
    let grew = experience.add(u64::from(earned), rules);
    info!(
        "fight: the hero kills {target} and earns {earned} experience, {} in all",
        experience.points
    );
    if grew {
        info!("fight: the hero reaches level {}", experience.level);
    }
    earned
}

/// Fells the hostile creatures within `radius` cells of the hero along each axis as if the hero
/// killed them (the command `kill`, #524): they die, drop and give the hero their experience, and
/// count among its kills (#1611); a line for each.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub fn kill(
    In(radius): In<u32>,
    mut commands: Commands,
    mut dice: ResMut<Dice>,
    mut experience: ResMut<Experience>,
    (rules, mut tally, mut records): (
        Res<Rules>,
        Option<ResMut<crate::statistics::Tally>>,
        Option<ResMut<crate::statistics::Kills>>,
    ),
    hero: Query<
        (
            &Transform,
            Option<&Base>,
            Option<&crate::effects::Effects>,
            Option<&Combat>,
            Option<&Holding>,
        ),
        With<Body>,
    >,
    mut creatures: Query<
        (
            Entity,
            &Transform,
            &mut Health,
            &crate::ai::Mind,
            Option<&Worth>,
            (
                Option<&Ranked>,
                &Combat,
                Has<crate::undead::Marked>,
                Option<&crate::npcs::ScriptName>,
                Option<&crate::npcs::Called>,
            ),
        ),
        (Without<Dies>, Without<Body>),
    >,
) -> Result<Vec<String>, String> {
    let (at, base, effects, hero_combat, holding) = hero
        .iter()
        .next()
        .ok_or("the hero is not in the world yet")?;
    let at = at.translation;
    let effects = effects.map(|effects| effects.list()).unwrap_or_default();
    let slayer = Slayer::of(
        base.map_or(0, |base| base.id),
        &effects,
        holding,
        hero_combat,
    );
    let home = crate::paths::cell_of(at.x, at.z);
    let radius = i32::try_from(radius).unwrap_or(i32::MAX);
    let mut lines = Vec::new();
    for (entity, transform, mut health, mind, worth, (rank, combat, marked, script_name, called)) in
        &mut creatures
    {
        let here = transform.translation;
        let cell = crate::paths::cell_of(here.x, here.z);
        if !mind.hostile() || (cell.0 - home.0).abs() > radius || (cell.1 - home.1).abs() > radius {
            continue;
        }
        let name = crate::statistics::foe_refkey(script_name, called);
        let earned = slayer.slay(
            &mut commands,
            (&mut dice, &mut experience, &rules),
            (tally.as_deref_mut(), records.as_deref_mut()),
            (entity, &mut health, mind, marked, name),
            (worth, rank, combat),
        );
        lines.push(format!(
            "{entity} type {} level {} falls, {earned} experience",
            mind.creature, health.level
        ));
    }
    lines.sort();
    lines.insert(
        0,
        format!(
            "{} hostile creatures fall; the hero has {} experience, level {}",
            lines.len(),
            experience.points,
            experience.level
        ),
    );
    Ok(lines)
}

/// The shares of a kill's base experience that its killer earns more
/// (`opensacred_rules::kills::killers_bonus`).
fn killers_bonus(
    kind: Bonus,
    holder: u32,
    holding: Option<&Holding>,
    attributes: [f32; 6],
    effects: &[opensacred_rules::fight::Effect],
) -> f32 {
    opensacred_rules::kills::killers_bonus(
        kind,
        holder,
        holding.map(|holding| &holding.0),
        attributes,
        effects,
    )
}

/// The hero's state that a creature's fall to it reads ([`kill`], [`terrify`]): whether its
/// effects banish the undead, its items' and mentoring's and its sets' shares of the experience,
/// its sets and its items' exorcism, and its fight values for the statistics; and whether the
/// fall is a last death.
struct Slayer<'a> {
    holder: u32,
    banished: bool,
    /// Whether it holds the tentacles' effect, under which a fall is a last death
    /// ([`crate::undead::Fate::last_under_tentacles`]).
    tentacled: bool,
    /// Whether the creatures it fells die their last death, rolling no rise: the terror's, which
    /// sets their most health 0 (`+0x4D4`; docs/re/fight.md, "The terror (852)").
    last: bool,
    bonus: (f32, f32),
    sets: Option<&'a opensacred_rules::set_bonuses::Stats>,
    holding: Option<&'a Holding>,
    combat: Option<&'a Combat>,
}

/// Whether the `effects` of a killer hold the Daemon's tentacles' effect 41
/// (`opensacred_rules::spells::TENTACLED`), which bursts its kills (`spells::kills`).
fn tentacled(effects: &[opensacred_rules::fight::Effect]) -> bool {
    effects
        .iter()
        .any(|effect| effect.id == opensacred_rules::spells::TENTACLED)
}

/// The stored attributes of a creature's `combat`, none without it.
fn attributes_of(combat: Option<&Combat>) -> [f32; 6] {
    combat.map_or([0.0; 6], |combat| combat.0.attributes)
}

impl<'a> Slayer<'a> {
    fn of(
        holder: u32,
        effects: &[opensacred_rules::fight::Effect],
        holding: Option<&'a Holding>,
        combat: Option<&'a Combat>,
    ) -> Self {
        let sets = holding.map(|holding| &holding.0.sets);
        Self {
            holder,
            banished: potions::banishes(effects),
            tentacled: tentacled(effects),
            last: false,
            bonus: (
                killers_bonus(Bonus::Hero, holder, holding, attributes_of(combat), effects),
                sets.map_or(0.0, |sets| sets.experience()),
            ),
            sets,
            holding,
            combat,
        }
    }

    /// Fells `entity` as the hero's kill: its health 0, its rising rolled (`undead::rolls`) but
    /// in a last death ([`Self::last`]), and the kill's gains as the hero's ([`kills::gains`]): its experience earned but a raised
    /// one's (#1856), counted among the hero's kills (#1611) and in its statistics, none of them
    /// where it rises again; the experience earned.
    fn slay(
        &self,
        commands: &mut Commands,
        (dice, experience, rules): (&mut Dice, &mut Experience, &Rules),
        (tally, records): (
            Option<&mut crate::statistics::Tally>,
            Option<&mut crate::statistics::Kills>,
        ),
        (entity, health, mind, marked, name): (Entity, &mut Health, &crate::ai::Mind, bool, u32),
        (worth, rank, combat): (Option<&Worth>, Option<&Ranked>, &Combat),
    ) -> u32 {
        health.current = 0;
        let fate = if self.last {
            crate::undead::Fate::Dies
        } else {
            crate::undead::rolls(
                &mut dice.0,
                mind,
                rank.map_or(Rank::Common, |rank| rank.0),
                (true, self.banished, marked),
                (0, 0),
                (
                    self.sets,
                    (
                        exorcist(self.holder, self.holding, None, attributes_of(self.combat)),
                        rules.rare(opensacred_rules::undead::EXORCISM),
                    ),
                ),
            )
            .last_under_tentacles(self.tentacled)
        };
        if let crate::undead::Fate::Bursts = fate {
            commands.entity(entity).insert(crate::undead::Bursts);
        }
        let rises = fate.rises();
        let gains = kills::gains(
            Killer::Hero,
            mind.flags & opensacred_rules::casts::RAISED != 0,
            rises.is_some(),
        );
        let worth = worth
            .filter(|_| gains.earner == Some(Earner::Hero) && gains.worth)
            .map(|worth| (*worth, rank.copied(), self.bonus));
        let earned = fell(
            commands,
            (experience, rules),
            (entity, (false, false, false, None), rises),
            health,
            worth,
        );
        if !gains.records {
            return earned;
        }
        if let Some(tally) = tally {
            tally.killed();
        }
        if mind.creature != 0
            && let (Some(records), Some(hero)) = (records, self.combat)
        {
            let foe = crate::statistics::foe_of(
                mind.creature,
                name,
                health,
                combat,
                rules.getters(rank.map_or(Rank::Common, |rank| rank.0)),
                rules,
            );
            let chances = (
                opensacred_rules::statistics::chance(hero.attack, foe.defence),
                opensacred_rules::statistics::chance(foe.attack, hero.defence),
            );
            records.record(foe, chances);
        }
        earned
    }
}

/// The terror of the hero's items (the effect 852, `opensacred_rules::fight::TERROR`): at each of
/// the hero's looks (`crowd::Nearest`, `0x547070`, every 0.3 s of the world's ticks), each
/// hostile creature that it lists and that its look terrifies
/// (`opensacred_rules::fight::terrifies`: none while the hero lies `Downed`, within 800, 400
/// while the hero walks, its level on bronze's scale at most the threshold that the effect's
/// value and the hero's level make, of no big type, no boss nor champion by the mark, and no
/// script holds it) falls at once as the hero's kill (#1125), its last death, from which no undead
/// rises ([`Slayer::last`], #4395), its weapon thrown down where `R(0, 100)` falls below the
/// levels' difference (`opensacred_rules::fight::terror_disarms`, `npcs::disarm`, #2298).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub fn terrify(
    mut commands: Commands,
    nearest: Res<crate::crowd::Nearest>,
    mut dice: ResMut<Dice>,
    mut experience: ResMut<Experience>,
    (rules, mut tally, mut records): (
        Res<Rules>,
        Option<ResMut<crate::statistics::Tally>>,
        Option<ResMut<crate::statistics::Kills>>,
    ),
    hero: Query<
        (
            &Transform,
            Option<&Base>,
            Option<&crate::effects::Effects>,
            Option<&Combat>,
            Option<&Holding>,
            Has<Downed>,
            Has<crate::knock_down::KnockHeld>,
        ),
        (With<Body>, Without<crate::ai::Mind>),
    >,
    mut creatures: Query<
        (
            &Transform,
            &mut Health,
            &crate::ai::Mind,
            Option<&Worth>,
            (
                Option<&Ranked>,
                &Combat,
                Has<crate::undead::Marked>,
                Option<&crate::npcs::ScriptName>,
                Option<&crate::npcs::Called>,
            ),
            Has<crate::npcs::ScriptQueue>,
        ),
        (Without<Dies>, Without<Body>),
    >,
) {
    if !nearest.looked || nearest.hostiles.is_empty() {
        return;
    }
    let Some((at, base, effects, hero_combat, holding, downed, knock_held)) = hero.iter().next()
    else {
        return;
    };
    let holder = base.map_or(0, |base| base.id);
    // Held, down or knocked back, its terror fells none (`0x5474AB`, #4147), nor at the first
    // look at its hold's end, which finds it held still.
    let downed = downed || knock_held || nearest.looked_held;
    let value = holding.map_or(0.0, |holding| {
        opensacred_rules::fight::item_effect(
            &holding.0.items,
            holder,
            opensacred_rules::fight::TERROR,
            attributes_of(hero_combat),
            None,
        )
    });
    let threshold = rules.terror_threshold(value, experience.level);
    if threshold == 0 {
        return;
    }
    let effects = effects.map(|effects| effects.list()).unwrap_or_default();
    // Its falls are last deaths: no undead rises from them (#4395).
    let slayer = Slayer {
        last: true,
        ..Slayer::of(holder, &effects, holding, hero_combat)
    };
    let walks = nearest.hero_moves;
    for &entity in &nearest.hostiles {
        let Ok((
            transform,
            mut health,
            mind,
            worth,
            (rank, combat, marked, script_name, called),
            queued,
        )) = creatures.get_mut(entity)
        else {
            continue;
        };
        let distance = (transform.translation - at.translation).xz().length();
        if mind.flags & opensacred_rules::ways::HOSTILE == 0
            || !opensacred_rules::fight::terrifies(
                threshold,
                rules.on_bronze(health.level),
                (distance, walks, downed),
                (mind.big, rank.map_or(Rank::Common, |rank| rank.0), queued),
            )
        {
            continue;
        }
        info!(
            "fight: the hero's terror fells {entity}, a {} of level {}",
            mind.creature, health.level
        );
        let disarms = opensacred_rules::fight::terror_disarms(
            experience.level,
            health.level,
            dice.0.below(101),
        );
        let name = crate::statistics::foe_refkey(script_name, called);
        slayer.slay(
            &mut commands,
            (&mut dice, &mut experience, &rules),
            (tally.as_deref_mut(), records.as_deref_mut()),
            (entity, &mut health, mind, marked, name),
            (worth, rank, combat),
        );
        if disarms {
            commands.queue(move |world: &mut World| crate::npcs::disarm(world, entity));
        }
    }
}

/// A creature's regeneration (`opensacred_rules::fight::Regenerates`): its value and what it has
/// gathered toward its next health.
#[derive(Component, Clone, Copy, Debug, PartialEq, Deref, DerefMut)]
pub struct Regenerates(pub opensacred_rules::fight::Regenerates);

impl Regenerates {
    pub fn new(value: f32) -> Self {
        Self(opensacred_rules::fight::Regenerates::new(value))
    }
}

/// The regeneration (`0x562730`), on the world's tick as the creatures' updates run it
/// (`frame::WorldTick`, #616): each creature's value times its rate
/// (`Rules::regeneration_rate`), an NPC's `RegInFight`, the hero's `RegInFight` in the fight (a
/// hostile within 350, or 1,000 with a ranged weapon, its stance, #2914), `RegEnemyNear` with a
/// hostile within 1,000, else `RegNoEnemy`, times the tick's seconds, up to its most health; none
/// while it dies.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn regenerate(
    mut commands: Commands,
    tick: Res<crate::frame::WorldTick>,
    rules: Res<Rules>,
    nearest: Res<crate::crowd::Nearest>,
    mut living: Query<
        (
            Entity,
            &mut Health,
            &mut Regenerates,
            Has<Body>,
            Option<&Holding>,
        ),
        (Without<Dies>, Without<crate::sectors::OffTimer>),
    >,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    let hostile = nearest.found.then_some(nearest.distance);
    for (entity, mut health, mut regenerates, hero, holding) in &mut living {
        let ranged = holding.is_some_and(|holding| holding.0.ranged);
        let rate = rules.regeneration_rate(hero, hostile, ranged);
        let was_wounded = health.current > 0 && health.current < health.most;
        let full = health.current == 0 || health.current >= health.most;
        let gained = regenerates.gather(rate, seconds, full);
        if gained > 0 {
            health.current = (health.current + gained).min(health.most);
            // `cCreature::update` washes vertex blood off when regen reaches full (`0x53959C`).
            if was_wounded && health.current >= health.most {
                commands.trigger(crate::blood_stains::Wash(entity));
            }
        }
    }
}

/// The hero's level-up (`0x564D60` from `0x57E160`): records the hero's pre-level-up values into
/// [`crate::statistics::History`] for each level passed (`0x424CA0`, `0x57F150`–`0x57F3AF`), then
/// recomputes its attack, defence, damage, resistances, most health and regeneration by its new
/// level, with what it holds and wears and its effects, its pace and its arts' skills with them,
/// as every other recomputation makes them (`0x5796A0`, `statistics::refit`, #2821), its health
/// refilled; a rise sounds `LEVELUP01` in the middle (`0x57E160` at `0x57EE84`, the event
/// `(9, 0x10)`; #1167) and bursts the hero into its gold sparks (`0x57F4FF`, `level_sparks`,
/// #2762).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(crate) fn level_up(
    mut commands: Commands,
    experience: Res<Experience>,
    rules: Res<Rules>,
    mut heroes: Query<
        (
            Entity,
            &Base,
            Option<&Holding>,
            &mut Combat,
            &mut Health,
            &mut Regenerates,
            (
                Option<&crate::riding::Saddle>,
                Option<&crate::effects::Effects>,
            ),
        ),
        (With<Body>, Without<Dies>),
    >,
    mut sounds: Option<MessageWriter<crate::sfx::Play>>,
    (mut pace, mut arts, mut history, pack): (
        Option<ResMut<crate::hero::Hero>>,
        Option<ResMut<crate::arts::HeroArts>>,
        Option<ResMut<crate::statistics::History>>,
        Option<Res<crate::pickup::Pack>>,
    ),
) {
    for (hero, base, holding, mut values, mut health, mut regenerates, (saddle, effects)) in
        &mut heroes
    {
        let level = experience.level;
        if health.level == level {
            continue;
        }
        if level > health.level {
            if let Some(sounds) = sounds.as_mut() {
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(LEVEL_UP_SOUND),
                    at: None,
                    rate: (0.5, crate::sfx::Roll::None),
                });
            }
            if let Some(history) = history.as_deref_mut() {
                let gold = pack.as_deref().map_or(0, |pack| pack.gold);
                let share = holding.map_or(1.0, |holding| holding.0.share());
                history.rise(
                    health.level,
                    level,
                    crate::statistics::LevelRecord::of(
                        values.damage,
                        values.resistance,
                        gold,
                        share,
                    ),
                );
            }
            commands.entity(hero).insert(crate::level_sparks::Rises);
            // The followers it keeps rise with it (`0x564D60` at its end, #2896).
            commands.queue(move |world: &mut World| {
                crate::followers::rise_with(world, hero, level);
            });
        }
        let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
        let skills = hero_skills(base, level, &holds);
        let list = effects
            .map(crate::effects::Effects::list)
            .unwrap_or_default();
        *values = Combat(opensacred_rules::fight::combat_with(
            base,
            level,
            holds.clone(),
            &skills,
            &list,
            &rules,
        ));
        let most = crate::riding::Saddle::raise(
            saddle,
            hero_health_held(base, level, &holds, &skills, &rules),
            level,
        );
        *health = Health {
            current: most,
            most,
            level,
        };
        regenerates.value =
            opensacred_rules::fight::regeneration_with(base, level, &skills, &list, &rules);
        if let Some(pace) = pace.as_deref_mut() {
            pace.set_pace(values.pace_factor_for(base.id, &list, &rules));
        }
        if let Some(arts) = arts.as_deref_mut() {
            arts.refit(base, level, &holds, &list, &rules);
        }
    }
}

/// The hero's most health made anew as what it holds and wears changes (`0x5796A0`, #1365): its
/// items' and sets' bonuses to the attributes `a0` and `a3` and to its skill 10 raise it, and its
/// health stays, held at the most (docs/re/character.md: the stats made anew keep the current
/// health while the most rises).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn keep_health(
    experience: Res<Experience>,
    rules: Res<Rules>,
    mut heroes: Query<
        (&Base, &Holding, &mut Health, Option<&crate::riding::Saddle>),
        (With<Body>, Without<Dies>, Changed<Holding>),
    >,
) {
    for (base, holding, mut health, saddle) in &mut heroes {
        let level = experience.level;
        let skills = hero_skills(base, level, &holding.0);
        let most = crate::riding::Saddle::raise(
            saddle,
            hero_health_held(base, level, &holding.0, &skills, &rules),
            level,
        );
        if most != health.most {
            debug!(
                "fight: the hero's most health {} becomes {most}",
                health.most
            );
            health.most = most;
            health.current = health.current.min(most);
        }
    }
}

/// How long a damage's number shows, in seconds of the real time, a line's (`0x41E4D0`,
/// `0x41E520`; docs/decisions/interface.md, "Lines over the creatures fade by the time"); how high
/// over the target's feet it starts, in the original's pixels at the zoom 1, which the zoom scales
/// with the world (`0x890B50`, [`number_start`]), and how fast it rises, in the interface's pixels
/// a second, whatever the zoom (its velocity (0, −25)); its colour over a creature, over the hero
/// and over a creature that follows the hero, a player (`0x5325BD`, the struck one's `+0x251` 1 to
/// 16).
const NUMBER_SHOWS: f32 = crate::lines::SHOWS;
const NUMBER_ABOVE: f32 = 120.0;
const NUMBER_RISES: f32 = 25.0;
const NUMBER_COLOR: Color = Color::srgb(1.0, 1.0, 0.0);
const HERO_HIT: Color = Color::srgb(1.0, 0.0, 0.0);
const FOLLOWER_HIT: Color = Color::srgb(1.0, 0.0, 1.0);
/// The colours of a split number's second part by its bit of
/// `opensacred_rules::set_bonuses::SPLIT_BITS`: blue, red, pale yellow, green, near white and
/// grey (`0x532237`, `0x5322C1`, `0x53234B`, `0x5323D5`, `0x532460`, `0x5324EB`).
const SPLIT_COLORS: [Color; 6] = [
    Color::srgb_u8(0x30, 0x30, 0xFF),
    Color::srgb_u8(0xFF, 0x30, 0x30),
    Color::srgb_u8(0xF0, 0xF0, 0x80),
    Color::srgb_u8(0x80, 0xFF, 0x80),
    Color::srgb_u8(0xF0, 0xF0, 0xF0),
    Color::srgb_u8(0x80, 0x80, 0x80),
];
/// How far right of its place a number's box is centred, in the interface's pixels at the zoom
/// 1, which the zoom divides (`0x41E7D0`, `0x41E590`).
const NUMBER_RIGHT: f32 = 20.0;
const NUMBER_SIZE: f32 = 16.0;
/// The height of the font's capitals at [`NUMBER_SIZE`], in the interface's pixels: a number's
/// box in the layout is its text's width and this height, 2 pixels larger each way (`0x41E590`).
const NUMBER_CAP: f32 = 11.0;

/// A damage's number over the place of its target, rising and fading until its time is out.
#[derive(Component)]
struct Number {
    at: Vec3,
    left: f32,
    text: String,
    color: Color,
    label: Option<Entity>,
}

/// The colour of a damage's number over its struck one (`0x5325BD`): red over the `hero`, magenta
/// over a creature that `follows` it ([`crate::followers::Follower`]), yellow over any other.
fn number_color(hero: bool, follows: bool) -> Color {
    if hero {
        HERO_HIT
    } else if follows {
        FOLLOWER_HIT
    } else {
        NUMBER_COLOR
    }
}

/// Where a damage's number over one at `at` starts: [`NUMBER_ABOVE`] over it, at its own height
/// (docs/decisions/fight.md, "A damage's number over its struck one's height").
fn number_start(at: Vec3) -> Vec3 {
    at + Vec3::Y * crate::iso::height(NUMBER_ABOVE)
}

/// A number of `value` over `at`, the place of one whose health something other than a strike
/// takes, in a strike's colours ([`number_color`], the `hero`'s red): the sun's burn of the
/// Vampiress's night form (the engine's event 6, `0x560BC4`–`0x560C8A`).
pub(crate) fn number_over(commands: &mut Commands, at: Vec3, value: u32, hero: bool) {
    commands.spawn((
        Number {
            at: number_start(at),
            left: NUMBER_SHOWS,
            text: value.to_string(),
            color: number_color(hero, false),
            label: None,
        },
        DespawnOnExit(AppState::InGame),
    ));
}

/// The upper left corner of a number's box of `size`, its place at `point` in the interface's
/// pixels, risen `risen` at the camera's `zoom`: centred [`NUMBER_RIGHT`] right of the point,
/// divided by the zoom, its rise not.
fn number_corner(point: Vec2, size: Vec2, (risen, zoom): (f32, f32)) -> Vec2 {
    Vec2::new(
        point.x + NUMBER_RIGHT / zoom.max(f32::EPSILON) - size.x / 2.0,
        point.y - risen,
    )
}

/// How far a number has risen, in the interface's pixels, and its strength, 1 to 0, with `left`
/// seconds of its time left: fading from its start (`0x41E520`).
fn shown(left: f32) -> (f32, f32) {
    (
        NUMBER_RISES * (NUMBER_SHOWS - left),
        (left / NUMBER_SHOWS).clamp(0.0, 1.0),
    )
}

/// A number's label: its place, its colour, whether it shows and its measured size.
type NumberLabels<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Node,
        &'static mut TextColor,
        &'static mut Visibility,
        &'static ComputedNode,
    ),
>;

/// Takes each frame's real time from each damage's number, the world paused or not, as the
/// original's render thread steps them by its own frame's time (`0x41E520`, `0x60E611`–`0x60E62F`),
/// and takes away one whose time is out, with its label.
fn age(mut commands: Commands, time: Res<Time<Real>>, mut numbers: Query<(Entity, &mut Number)>) {
    for (entity, mut number) in &mut numbers {
        number.left -= time.delta_secs();
        if number.left <= 0.0 {
            if let Some(label) = number.label {
                commands.entity(label).try_despawn();
            }
            commands.entity(entity).despawn();
        }
    }
}

/// Shows each damage's number over its place, rising and fading ([`age`] takes its time), and
/// gathers its desired box into [`crate::lines::Floating`] so [`crate::lines::lay_out`] lays
/// damage numbers and creature lines out together, older first, by the labels' search (`0x60E8A0`,
/// `cLabelLayout`, #4240, #5838): a label where one before it stands moves to the search's first
/// free place, and one of no free place is not drawn.
fn rise(
    mut commands: Commands,
    assets: Res<AssetServer>,
    cameras: Query<(&Camera, &GlobalTransform, &Projection), crate::iso::Eye>,
    ui_scale: Res<UiScale>,
    mut numbers: Query<&mut Number>,
    mut labels: NumberLabels,
    mut floating: Option<ResMut<crate::lines::Floating>>,
) {
    let Some((camera, view, projection)) = cameras.iter().next() else {
        return;
    };
    let zoom = match projection {
        Projection::Orthographic(ortho) => ortho.scale,
        _ => 1.0,
    };
    // Each measured number's time left, its label and its box wanted: its text's width and the
    // capitals' height, 2 pixels larger each way, centred right of its place and risen.
    let mut wanted: Vec<(f32, Entity, Rect)> = Vec::new();
    for mut number in &mut numbers {
        let (risen, strength) = shown(number.left);
        let color = number.color.with_alpha(strength);
        let Some((label, (_, mut text, mut visibility, computed))) = number
            .label
            .and_then(|label| labels.get_mut(label).ok().map(|found| (label, found)))
        else {
            // Hidden until its text is measured; drawn as the original's `" %d "` (`0x8EB478`).
            let label = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    Text::new(format!(" {} ", number.text)),
                    TextFont {
                        font: assets.load_tracked(FONT).into(),
                        font_size: FontSize::Px(NUMBER_SIZE),
                        ..default()
                    },
                    TextColor(color),
                    Visibility::Hidden,
                    DespawnOnExit(AppState::InGame),
                ))
                .id();
            number.label = Some(label);
            continue;
        };
        text.0 = color;
        let width = computed.size().x * computed.inverse_scale_factor();
        let Ok(point) = camera.world_to_viewport(view, number.at) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        if width <= 0.0 {
            continue;
        }
        // The window's pixels in the interface's, which `UiScale` scales (`hud::scale`).
        let point = point / ui_scale.0;
        let size = Vec2::new(width, NUMBER_CAP) + 2.0;
        let corner = number_corner(point, size, (risen, zoom));
        wanted.push((
            number.left,
            label,
            Rect::from_corners(corner, corner + size),
        ));
    }
    if let Some(floating) = floating.as_deref_mut() {
        for (left, label, rect) in wanted {
            floating.push(left, label, rect);
        }
    } else {
        crate::lines::place_labels(&mut wanted, |label, laid| {
            let Ok((mut node, _, mut visibility, _)) = labels.get_mut(label) else {
                return;
            };
            match laid {
                Some(rect) => {
                    // The text within its box's margin of a pixel.
                    node.left = Val::Px(rect.min.x + 1.0);
                    node.top = Val::Px(rect.min.y);
                    visibility.set_if_neq(Visibility::Inherited);
                }
                None => {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
        });
    }
}

/// What turned a spell object's strike or gift aside ([`turned_aside`]): the target's magic
/// defence, or its effect `0x1A` of the art `art` and the value `value`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Turned {
    Defence,
    Effect { art: u32, value: f32 },
}

/// The magic defence of a target of the stored attributes `attributes` (`0x561860`, the sets'
/// M17, #2277): the hero's items' 858 grown by its sets' terms (`guarded`, where `hero` the target
/// is the hero), else its arms' items'.
fn magic_defence(
    hero: bool,
    holder: u32,
    (guarded, arms): (Option<&Holding>, Option<&crate::npcs::Arms>),
    attributes: [f32; 6],
) -> f32 {
    match (hero, guarded) {
        (true, Some(guarded)) => {
            guarded
                .0
                .sets
                .magic_defence(opensacred_rules::fight::item_effect(
                    &guarded.0.items,
                    holder,
                    opensacred_rules::fight::MAGIC_DEFENCE,
                    attributes,
                    None,
                ))
        }
        _ => arms.map_or(0.0, |arms| {
            opensacred_rules::fight::item_effect(
                &arms.item_values(),
                arms.creature_id(),
                opensacred_rules::fight::MAGIC_DEFENCE,
                attributes,
                None,
            )
        }),
    }
}

/// The magic lore of a spell's caster of the level `level`: the hero's skills' (`hero`), else its
/// arms' skill at its level.
fn caster_lore(
    (hero, arms, level): (bool, Option<&crate::npcs::Arms>, u32),
    hero_arts: Option<&crate::arts::HeroArts>,
    rules: &Rules,
) -> f32 {
    match (hero, arms) {
        (true, _) => hero_arts.map_or(0.0, |arts| {
            opensacred_rules::fight::magic_lore(&arts.skills, rules)
        }),
        (false, Some(arms)) => opensacred_rules::fight::magic_lore(
            &[(MAGIC_LORE, arms.skill_level(level, MAGIC_LORE))],
            rules,
        ),
        (false, None) => 0.0,
    }
}

/// Whether a spell object's strike or gift of a caster of the level `level` and the magic lore
/// `lore` is turned aside before it reaches its target (`0x561860`): the target's magic defence
/// `ward` by its roll (#2277), then its effect `0x1A` of `held` by the arrows' rule, `k` 1, by its
/// own (#2945), each of `dice`; `target` and `caster` for the log. The first effect `0x1A` of
/// the list turns it aside, whatever another's end (docs/decisions/arts.md, "A second 26 turns
/// spells aside").
fn turned_aside(
    dice: &mut Dice,
    (ward, level, lore): (f32, u32, f32),
    held: Option<&crate::effects::Effects>,
    (target, caster): (Entity, Entity),
) -> Option<Turned> {
    if let Some(share) = opensacred_rules::fight::magic_ward(ward, level, lore) {
        let roll = dice.0.below(opensacred_rules::fight::MAGIC_DEFENCE_FACES);
        if opensacred_rules::fight::warded(share, roll) {
            debug!(
                "fight: {target} turns aside the spell of {caster} by its magic defence {ward} ({share:.3})"
            );
            return Some(Turned::Defence);
        }
    }
    let turns = held?
        .list()
        .into_iter()
        .find(|effect| effect.id == opensacred_rules::spells::TURNS_SPELLS)?;
    let chance = opensacred_rules::arrows::deflection_chance(turns.level, turns.art, level);
    let roll = dice.0.unit();
    (roll <= chance).then(|| {
        debug!(
            "fight: {target} turns aside the spell of {caster} by its effect of {} ({:.0} %)",
            turns.art,
            chance * 100.0
        );
        Turned::Effect {
            art: turns.art,
            value: turns.value,
        }
    })
}

/// What the test of a spell object's gift or knock reads, whether its target turns it aside
/// ([`Wards::turned_aside`], `0x561860`): the fight's dice, the caster's level and magic lore,
/// the target's magic defence and effects. Without the fight's dice nothing is turned aside.
#[derive(SystemParam)]
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) struct Wards<'w, 's> {
    /// The fight's dice, which the test's rolls draw.
    dice: Option<ResMut<'w, Dice>>,
    /// The hero's level, a hero caster's; 1 without it.
    experience: Option<Res<'w, Experience>>,
    /// The skills' curves, of the caster's magic lore; no lore without them.
    rules: Option<Res<'w, Rules>>,
    /// The hero's skills, of a hero caster's magic lore.
    hero_arts: Option<Res<'w, crate::arts::HeroArts>>,
    /// The effects held, a target's `0x1A` among them.
    effects: Query<'w, 's, &'static crate::effects::Effects>,
    /// The casters: whether the hero, a creature's mind and arms.
    casters: Query<
        'w,
        's,
        (
            Has<Body>,
            Option<&'static crate::ai::Mind>,
            Option<&'static crate::npcs::Arms>,
        ),
    >,
    /// The targets alive: whether the hero, its base, its holding, a creature's arms, the stored
    /// attributes.
    targets: Query<
        'w,
        's,
        (
            Has<Body>,
            Option<&'static Base>,
            Option<&'static Holding>,
            Option<&'static crate::npcs::Arms>,
            Option<&'static Combat>,
        ),
        Without<Dies>,
    >,
}

impl Wards<'_, '_> {
    /// Whether `target` is alive, which a gift wants.
    pub(crate) fn alive(&self, target: Entity) -> bool {
        self.targets.contains(target)
    }

    /// What turns aside the spell of `caster` from `target`, its rolls drawn ([`turned_aside`]):
    /// the target's magic defence against the caster's level and magic lore, then its effect
    /// `0x1A`; none where the spell reaches it.
    pub(crate) fn turned_aside(&mut self, caster: Entity, target: Entity) -> Option<Turned> {
        let (hero_hit, base, guarded, arms, combat) = self
            .targets
            .get(target)
            .unwrap_or((false, None, None, None, None));
        let (hero, mind, caster_arms) = self.casters.get(caster).unwrap_or((false, None, None));
        let hero_level = self
            .experience
            .as_ref()
            .map_or(1, |experience| experience.level);
        let level = mind.map_or(hero_level, |mind| mind.level);
        let target_holder = if hero_hit {
            base.map_or_else(
                || self.hero_arts.as_deref().map_or(0, |arts| arts.kind),
                |base| base.id,
            )
        } else {
            arms.map_or(0, |arms| arms.creature_id())
        };
        let ward = magic_defence(
            hero_hit,
            target_holder,
            (guarded, arms),
            attributes_of(combat),
        );
        let lore = self.rules.as_deref().map_or(0.0, |rules| {
            caster_lore((hero, caster_arms, level), self.hero_arts.as_deref(), rules)
        });
        let held = self.effects.get(target).ok();
        let dice = self.dice.as_deref_mut()?;
        turned_aside(dice, (ward, level, lore), held, (target, caster))
    }
}

/// Effects that a spell's object gives a target in place of a strike, which the target's magic
/// defence and its effect `0x1A` turn aside as they turn a strike (`0x561860` before
/// `0x5ABD80`'s event; the Daemon's fear 1012; [`gifts`], #3078).
#[derive(Message, Clone, Debug)]
pub struct Gift {
    pub caster: Entity,
    pub target: Entity,
    pub gives: Vec<(opensacred_rules::fight::Effect, f32)>,
}

/// Gives each living target of a [`Gift`] its effects unless the gift is turned aside
/// ([`Wards::turned_aside`]), a shield wall's flashing as for a strike.
fn gifts(mut commands: Commands, mut gifts: MessageReader<Gift>, mut wards: Wards) {
    for gift in gifts.read() {
        if !wards.alive(gift.target) {
            continue;
        }
        match wards.turned_aside(gift.caster, gift.target) {
            // The ward that turned it flashes, a gift sharing no damages.
            Some(turned) => turned_by(&mut commands, gift.target, turned, None),
            None => crate::spells::give(&mut commands, gift.target, gift.gives.clone()),
        }
    }
}

/// The fight's rules.
pub struct FightPlugin;

impl Plugin for FightPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Hit>()
            .add_message::<DecidesAtRange>()
            .add_message::<Gift>()
            .add_message::<Burn>()
            .add_message::<Slay>()
            .add_message::<SuddenDeath>()
            .add_message::<Kill>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .insert_resource(Dice(crate::seed::dice(0)))
            .init_resource::<Experience>()
            .init_resource::<Rules>()
            .add_systems(
                OnEnter(AppState::InGame),
                |rules: Res<Rules>, mut experience: ResMut<Experience>| {
                    *experience = Experience(opensacred_rules::fight::Experience::starting(
                        rules.skills(),
                    ));
                },
            )
            .add_systems(
                Update,
                (
                    resolve,
                    gifts,
                    burn,
                    slay,
                    die_suddenly,
                    level_up,
                    keep_health,
                )
                    .chain()
                    .after(crate::frame::Step::HeroMove)
                    .before(crate::frame::Step::Sectors)
                    .in_set(crate::frame::Playing)
                    .in_set(crate::frame::Unpaused),
            )
            .add_systems(
                Update,
                (age, rise.before(crate::lines::lay_out))
                    .chain()
                    .after(keep_health)
                    .in_set(crate::frame::Playing),
            )
            .add_systems(
                Update,
                vanish
                    .after(crate::frame::Step::HeroMove)
                    .before(crate::frame::Step::Sectors)
                    .in_set(crate::frame::Unpaused),
            )
            .add_systems(Update, calm.in_set(crate::frame::Unpaused))
            .add_systems(
                Update,
                terrify
                    .in_set(crate::frame::Unpaused)
                    .after(crate::frame::Step::HeroMove)
                    .before(resolve),
            )
            .add_systems(
                Update,
                regenerate
                    .in_set(crate::frame::Unpaused)
                    .after(crate::frame::Step::Tick)
                    .run_if(crate::frame::ticked),
            );
    }
}

/// Lowers each frenzy by its effect's value a second, a fifth of it while its creature fights a
/// foe (`0x537E57`), and sets it to 0 without the effect; and each bloodlust by 5 a second, or 1
/// (`0x537DEC`).
fn calm(
    time: Res<Time>,
    mut frenzies: Query<(
        &mut Frenzy,
        Option<&crate::effects::Effects>,
        Option<&crate::attack::Attack>,
    )>,
    mut lusts: Query<(&mut Bloodlust, Option<&crate::attack::Attack>), Without<Frenzy>>,
) {
    let dt = time.delta_secs();
    for (mut lust, attack) in &mut lusts {
        let fighting = attack.is_some_and(|attack| attack.target().is_some());
        let cooler = opensacred_rules::arts::frenzy_falls(
            lust.0,
            opensacred_rules::arts::BLOODLUST_FALLS,
            dt,
            fighting,
        );
        if cooler != lust.0 {
            lust.0 = cooler;
        }
    }
    for (mut frenzy, effects, attack) in &mut frenzies {
        let value = effects.and_then(|effects| {
            effects
                .list()
                .into_iter()
                .find(|effect| effect.id == opensacred_rules::arts::FRENZY)
                .map(|effect| effect.value)
        });
        let fighting = attack.is_some_and(|attack| attack.target().is_some());
        let calmer = value.map_or(0.0, |value| {
            opensacred_rules::arts::frenzy_falls(frenzy.0, value, dt, fighting)
        });
        if calmer != frenzy.0 {
            frenzy.0 = calmer;
        }
    }
}

/// A creature's health, its most, and its level.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Health {
    pub current: u32,
    pub most: u32,
    pub level: u32,
}

#[cfg(test)]
mod tests;
