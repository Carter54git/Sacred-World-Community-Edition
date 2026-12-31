//! The creatures' queues under the scripts' anim mode (docs/re/netscript.md, "The anim mode and the
//! creatures' queues"): each creature's steps ([`ScriptQueue`], [`Queued`], [`Until`]) taken in
//! turn ([`take_steps`], [`take_hero_steps`]), the clips that the scripts play ([`ScriptClip`]),
//! their `Attack`s' casts and teleports ([`cast_by`], [`phased`]), their `ActObj`s, `PlaySound`s
//! and `Partikel`s ([`act_on`], [`queued_sound`], [`partikel_turn`]) and the cinema's hold
//! ([`cinema_holds`]).

use super::*;

/// The steps that the play's records give a creature under the scripts' anim mode (#1220;
/// docs/re/netscript.md, "The anim mode and the creatures' queues"; docs/decisions/netscript.md,
/// "ScriptQueue has no 500-entry cap and tests movement within one unit"): its queue (`+0x588`),
/// whose first step it takes at each tick of the world ([`take_steps`], `0x59A840`), its own idle
/// behaviours left meanwhile (`ai`).
#[derive(Component, Default, Debug, Clone)]
pub struct ScriptQueue(pub(super) std::collections::VecDeque<Queued>);

impl ScriptQueue {
    /// Whether no step waits.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A non-empty script queue for unit tests.
    #[cfg(test)]
    pub(crate) fn non_empty() -> Self {
        Self(std::collections::VecDeque::from([Queued::Other(0)]))
    }

    /// Its steps as a save keeps them ([`SavedQueue`]), the real clock at `now` seconds.
    pub fn saved(&self, now: f64) -> SavedQueue {
        SavedQueue(self.0.iter().map(|step| step.saved(now)).collect())
    }
}

/// A creature's [`ScriptQueue`] as a save keeps it (#2890; the original saves each creature's
/// queue with it, `0x54B3D0`, docs/re/netscript.md; docs/decisions/saves.md, "Queued script waits
/// rebased and begun steps restarted at a load"): its steps, one begun taken again from its start
/// (a teleport's or a cast's, a cast at a creature made at the place it was ordered at), a
/// `Partikel`'s caster, of the run that saved, left out, and a `Wait`'s deadline of the real
/// clock kept as the seconds left.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedQueue(pub(super) Vec<Queued>);

impl SavedQueue {
    /// Whether it holds no step.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The queue that a load gives back, the real clock at `now` seconds.
    pub(super) fn loaded(self, now: f64) -> ScriptQueue {
        ScriptQueue(
            self.0
                .into_iter()
                .map(|step| match step {
                    Queued::Wait {
                        other,
                        until: Until::Time(left),
                    } => Queued::Wait {
                        other,
                        until: Until::Time(now + left),
                    },
                    step => step,
                })
                .collect(),
        )
    }

    /// Gives `entity` this queue as the world's real clock stands then, where it holds a step.
    pub fn give(self, commands: &mut Commands, entity: Entity) {
        if self.is_empty() {
            return;
        }
        commands.queue(move |world: &mut bevy::prelude::World| self.give_now(world, entity));
    }

    /// [`Self::give`] in the world at once.
    pub fn give_now(self, world: &mut bevy::prelude::World, entity: Entity) {
        if self.is_empty() {
            return;
        }
        let now = world
            .get_resource::<Time<bevy::time::Real>>()
            .map_or(0.0, Time::<bevy::time::Real>::elapsed_secs_f64);
        let steps = self.0.len();
        if let Ok(mut creature) = world.get_entity_mut(entity) {
            creature.insert(self.loaded(now));
            bevy::log::info!("npcs: {entity} takes its saved queue of {steps} steps again");
        }
    }
}

/// A step of a creature's [`ScriptQueue`].
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Queued {
    /// A walk to `to` (`NPC_Goto`, the kind 1) onto the level `onto`, the creature's own as it
    /// sets out where the record names no floor, where the original takes the creature's layer as
    /// the record runs (`0x49E210`), so that its walk after a teleport down never counts as
    /// arrived and is dropped standing at its target (docs/decisions/netscript.md, "Queue's walk
    /// onto the level it sets out on"); how many times it was ordered, where the creature stood as
    /// the count began, and whether tag `0x66` (`strolls`, #1892) keeps it at a walk across every
    /// order. Each order is a run when `!strolls && orders == 0`, else a walk (`+0x1F8`,
    /// `0x59A8D9`).
    Walk {
        to: Vec3,
        onto: Option<Level>,
        orders: u8,
        noted: Vec3,
        #[serde(default)]
        strolls: bool,
    },
    /// A teleport to `to` on the level `level`, facing `heading` if given (`Teleport`, the kind
    /// 9, `0x491D40`, `0x59EF1A`).
    Put {
        to: Vec3,
        level: Level,
        #[serde(default)]
        heading: Option<u16>,
    },
    /// The hero's teleport to `to`, landing there as `arrival` says and facing `heading` if given,
    /// as the scripts' `Teleport` puts a player (the kind 9 of the local hero's queue, #1280).
    Land {
        to: Vec3,
        arrival: hero::Arrival,
        #[serde(default)]
        heading: Option<u16>,
    },
    /// A clip of the slot `slot` (`PlayAnim`, the kind 3): waits while a one-off clip of the
    /// creature plays, then starts and is done (#1277).
    Clip { slot: u16 },
    /// Another record's turn, of its kind, done at once (#1277): an `Attack` that neither
    /// teleports nor casts ([`QUEUED_OTHERS`], #1830).
    Other(u16),
    /// A `PlaySound`'s sound of the id, played once in the middle at its sample's rate and the
    /// volume 1 (the step `0x59ED41`, `playSFX` `0x693510`), done at once (#1826).
    Sound(u32),
    /// A `Partikel`'s effect at the creature of its first name, `caster` as the record ran (the
    /// entry's `+0x14`), done at once (the step `0x59CE78`, #1890).
    Partikel {
        at: String,
        #[serde(skip)]
        caster: Option<Entity>,
        numbers: Vec<i32>,
    },
    /// A `CreateObj`'s record, made at its turn (the step `0x59A9EF`), done at once (#1826).
    Make(Box<Record>),
    /// An `ActObj`'s door of the object of the name opened or closed (the step `0x59E9D5`), done
    /// at once (#1827).
    Obj { object: String, open: bool },
    /// A `Morph` of the creature of the name into the type `creature`, its level and health kept
    /// (the step `0x59F266`), done at once (#1829).
    Morph { name: String, creature: u32 },
    /// An `Attack`'s teleport (the step `0x59E3D6` sending `0x105`): its cast begun at its turn,
    /// waited for while it lasts (`script_attacks::Phase`, #1831).
    Phase {
        phase: crate::script_attacks::Phase,
        begun: bool,
    },
    /// An `Attack`'s cast of a spell at its target (the step `0x59E3D6` sending `0x105`): ordered
    /// at its turn, waited for while it lasts (`creature_casts::ScriptCast`, #1871).
    Cast {
        cast: crate::creature_casts::ScriptCast,
        begun: bool,
    },
    /// A `CallFunktion`'s function, run at its turn and done the same tick (the step `0x59CE5B`,
    /// #1278).
    Call(String),
    /// A `Wait` (the kind 2): holds the queue while its condition `until` holds of the other
    /// creature (`Some("hero")` the hero, `None` none given, #1279).
    Wait { other: Option<String>, until: Until },
    /// A `PlayAnim` of the slot 255: the creature of the name `other` taken up into the
    /// creature's right hand, or put down where it carries it already, done at once, waiting for
    /// no clip (`0x59E151`, `carried`, #3959).
    Carry { other: String },
}

impl Queued {
    /// The step as a save keeps it ([`SavedQueue`]), the real clock at `now` seconds.
    pub(super) fn saved(&self, now: f64) -> Self {
        match self {
            Self::Phase { phase, .. } => Self::Phase {
                phase: phase.again(),
                begun: false,
            },
            Self::Cast { cast, .. } => Self::Cast {
                cast: *cast,
                begun: false,
            },
            Self::Partikel { at, numbers, .. } => Self::Partikel {
                at: at.clone(),
                caster: None,
                numbers: numbers.clone(),
            },
            Self::Wait {
                other,
                until: Until::Time(deadline),
            } => Self::Wait {
                other: other.clone(),
                until: Until::Time((deadline - now).max(0.0)),
            },
            step => step.clone(),
        }
    }
}

/// A `Wait`'s condition (the step `0x59CAA5`, the table `0x59F538`), which holds the queue while
/// it holds.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Until {
    /// `0x58`: while the anim mode is on; no span of the Sacred campaign keeps it past its run,
    /// and while some Underworld spans do, no Underworld `Wait` carries `0x58`
    /// (docs/decisions/netscript.md, "Wait conditions 0x58, 0x5D and 0x5E end at once").
    Mode,
    /// `0x59`: while the other fights.
    Fights,
    /// `0x5A`: while it lives.
    Lives,
    /// `0x5B`: while it stands idle.
    Idle,
    /// `0x5C`: until it stands idle, while it is busy.
    Busy,
    /// `0x5D`, `0x5E`: a variable's bit, done at once: no tree's `Wait` carries either.
    Bit,
    /// `0x5F`: a number of seconds of the real clock, of hundredths where negative, counted from
    /// the record's whole second or hundredth; the deadline in seconds once the record ran.
    Time(f64),
}

impl Until {
    /// The condition of a `Wait`'s tag `tag` and its number `n`, the real clock at `now`
    /// seconds.
    pub(super) fn of(tag: u8, n: i32, now: f64) -> Option<Self> {
        Some(match tag {
            0x58 => Self::Mode,
            0x59 => Self::Fights,
            0x5A => Self::Lives,
            0x5B => Self::Idle,
            0x5C => Self::Busy,
            0x5D | 0x5E => Self::Bit,
            0x5F if n >= 0 => Self::Time(now.floor() + f64::from(n) + 1.0),
            0x5F => Self::Time(((now * 100.0).floor() + f64::from(n.unsigned_abs()) + 1.0) / 100.0),
            _ => return None,
        })
    }

    /// Whether the queue waits on: the other's state `other`, whether it fights and whether it
    /// stands idle, none where it is gone; the real clock at `now` (docs/decisions/netscript.md,
    /// "Wait conditions 0x58, 0x5D and 0x5E end at once").
    pub(super) fn holds(self, other: Option<(bool, bool)>, now: f64) -> bool {
        match (self, other) {
            (Self::Mode | Self::Bit, _)
            | (Self::Fights | Self::Lives | Self::Idle | Self::Busy, None) => false,
            (Self::Fights, Some((fights, _))) => fights,
            (Self::Lives, Some(_)) => true,
            (Self::Idle, Some((_, idle))) => idle,
            (Self::Busy, Some((_, idle))) => !idle,
            (Self::Time(deadline), _) => now < deadline,
        }
    }

    /// Whether the waiting creature is held and stopped meanwhile (`+0x200` bit `0x10`,
    /// `0x54E6D0`): for the conditions on the mode and on another creature.
    pub(super) fn stops(self) -> bool {
        !matches!(self, Self::Bit | Self::Time(_))
    }
}

/// A clip that the scripts play on a creature (`PlayAnim`; the standing action's sub-states
/// `0x65` and `0x66`, `0x544B6A`): its slot, how many times it plays, and its node once it plays.
/// The creature's idle behaviours leave it be meanwhile (`ai`), and its stance waits (`stance`).
/// A scripts' clip as a save keeps it (#3759): all but its node, its clip played again from its
/// start as a load's.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedScriptClip {
    pub(super) slot: u16,
    pub(super) loops: u32,
    pub(super) acts_at: Option<f32>,
    pub(super) rate: Option<f32>,
    pub(super) parry: bool,
    pub(super) hits: Option<Vec<f32>>,
    pub(super) half: bool,
    #[serde(with = "crate::saves::fixed::index")]
    pub(super) passed: usize,
    #[serde(default)]
    pub(super) fidget: bool,
    #[serde(default)]
    pub(super) ticks: bool,
}

impl MapEntities for SavedScriptClip {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for ScriptClip {
    type Saved = SavedScriptClip;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedScriptClip> {
        Some(SavedScriptClip {
            slot: self.slot,
            loops: self.loops,
            acts_at: self.acts_at,
            rate: self.rate,
            parry: self.parry,
            hits: self.hits.clone(),
            half: self.half,
            passed: self.passed,
            fidget: self.fidget,
            ticks: self.ticks,
        })
    }

    fn again(saved: SavedScriptClip, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            slot: saved.slot,
            loops: saved.loops,
            playing: None,
            acts_at: saved.acts_at,
            rate: saved.rate,
            parry: saved.parry,
            hits: saved.hits,
            half: saved.half,
            passed: saved.passed,
            fidget: saved.fidget,
            ticks: saved.ticks,
            held_shift: 0.0,
            unblended: false,
            blend: CLIP_IN.as_secs_f32(),
            blended_in: 0.0,
            played_rate: 1.0,
        })
    }
}

#[derive(Component, Debug)]
pub struct ScriptClip {
    pub(super) slot: u16,
    pub(super) loops: u32,
    pub(super) playing: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The share of a creature's cast's clip played at which its spell acts (`0x521D60`; #1852),
    /// which [`ClipActs`] marks once it passes; none for another clip.
    pub(super) acts_at: Option<f32>,
    /// The rate it plays at where not its attack speed's (a trampled creature's fall, 1.0).
    pub(super) rate: Option<f32>,
    /// Whether it is a parry ([`ScriptClip::parry`]).
    pub(super) parry: bool,
    /// An art's clip's hit points, shares of the clip, found as it starts to play, and whether
    /// it hits at its half where it has none ([`ScriptClip::art`]); and how many it has passed.
    pub(super) hits: Option<Vec<f32>>,
    pub(super) half: bool,
    pub(super) passed: usize,
    /// Whether it is a fidget's ([`ScriptClip::fidget`]), in which a wake is lost.
    pub(super) fidget: bool,
    /// Whether it starts and ends at the world's ticks alone, a clip of the standing action
    /// ([`ScriptClip::turns`]).
    pub(super) ticks: bool,
    /// Offset added to the active animation's cumulative clip time when Shaddar's held slot 163
    /// leaps to half its multi-loop span (`0x544C58`–`0x544DC3`).
    pub(super) held_shift: f32,
    /// Whether the clip cuts in without a blend (`Duration::ZERO`; `0x5930B0` for carried slot
    /// 175).
    pub(super) unblended: bool,
    /// Wanted blend passed to `opensacred_rules::arts::clip_blend` (`0x593320`): `0.25` by
    /// default (`CLIP_IN`), `0.2` (`RIDER_BLEND`) for creature spells `1..=72` and teleports
    /// (`0x521C14`).
    pub(super) blend: f32,
    /// Actual blend duration in seconds computed when this clip started playing (`0.0` when
    /// unblended), used to gate [`ClipActs`] and [`ArtHit`] until blend-in finishes (`0x51D472`).
    pub(super) blended_in: f32,
    /// The clip speed factor (before `GameSpeed`) applied when this clip started playing, used to
    /// convert defending cutoff and remaining-time caps between clip seconds and game seconds
    /// (`0x544C58`).
    pub(super) played_rate: f32,
}

/// A hit point of a creature's art's clip that its clip passed, the `n`-th from 0
/// (`creature_arts`, #2564).
#[derive(bevy::ecs::message::Message, Clone, Copy, Debug)]
pub struct ArtHit {
    pub creature: Entity,
    pub n: usize,
}

impl ScriptClip {
    /// Whether it plays a dying clip's slot (`opensacred_rules::undead::dying`): a swoop's fall,
    /// a backbreaker's throw or a knock-down's fall, in which a death is asked no dying clip
    /// (`0x53EF2A`, #4397).
    pub(crate) fn dying(&self) -> bool {
        self.playing.is_some() && opensacred_rules::undead::dying(self.slot)
    }

    /// The clip of an idle creature's fidget, once, where it stands (`0x54EA30`, #1364): the
    /// standing action's sub-state `0x65`.
    pub(crate) fn fidget(slot: u16) -> Self {
        Self {
            fidget: true,
            ticks: true,
            ..Self::new(slot, 1)
        }
    }

    /// The fall of a creature that a horse tramples, once at the rate 1.0 (`0x5941A0` at
    /// `0x5975C9`; `trample`, #2302).
    pub(crate) fn fall(slot: u16) -> Self {
        Self {
            rate: Some(1.0),
            ..Self::new(slot, 1)
        }
    }

    /// The clip of a creature that another carries, looping unblended at the rate 1.0 as long as
    /// it is carried (`0x5930B0` with the loops `FLT_MAX`; `carried`, #3959).
    pub(crate) fn carried(slot: u16) -> Self {
        Self {
            rate: Some(1.0),
            unblended: true,
            ..Self::new(slot, u32::MAX)
        }
    }

    pub(super) fn new(slot: u16, loops: u32) -> Self {
        Self {
            slot,
            loops,
            playing: None,
            acts_at: None,
            rate: None,
            parry: false,
            hits: None,
            half: false,
            passed: 0,
            fidget: false,
            ticks: false,
            held_shift: 0.0,
            unblended: false,
            blend: CLIP_IN.as_secs_f32(),
            blended_in: 0.0,
            played_rate: 1.0,
        }
    }

    /// An NPC rider's dismount as a door gets it off its horse, once at its own rate
    /// ([`opensacred_rules::horses::DISMOUNT`], `0x551E40`, #4405).
    pub(crate) fn dismount() -> Self {
        Self {
            rate: Some(1.0),
            ..Self::new(opensacred_rules::horses::DISMOUNT, 1)
        }
    }

    /// A creature's weapon art's clip of the slot `slot`, once at `rate` (none: its attack
    /// speed's), an [`ArtHit`] at each of its hit points, or at its half where `half` and it has
    /// none (`creature_arts`, #2564).
    pub(crate) fn art(slot: u16, half: bool, rate: Option<f32>) -> Self {
        Self {
            hits: Some(Vec::new()),
            half,
            rate,
            ..Self::new(slot, 1)
        }
    }

    /// A creature's boon art's clip of the slot `slot`, once at `rate` (none: its attack speed's),
    /// marked as it passes the share `share`, where the art gives the creature its effects
    /// (`creature_arts`, #2899).
    pub(crate) fn boon(slot: u16, rate: Option<f32>, share: f32) -> Self {
        Self {
            acts_at: Some(share),
            rate,
            ..Self::new(slot, 1)
        }
    }

    /// A creature's kick's clip of the slot `slot`, once at `rate` (none: its attack speed's),
    /// marked as it passes the share `share`, where the kick strikes (`creature_arts`, #4600).
    pub(crate) fn kick(slot: u16, rate: Option<f32>, share: f32) -> Self {
        Self::boon(slot, rate, share)
    }

    /// A creature's parry, its defending clip of the slot `slot` once in place of a strike, as
    /// a script's `PlayAnim` plays one (`0x4E4F50`–`0x4E4F85`, #2487).
    pub(crate) fn parry(slot: u16) -> Self {
        Self {
            parry: true,
            ticks: true,
            ..Self::new(slot, 1)
        }
    }

    /// The clip of the slot `slot` that a script's `PlayAnim` plays `loops` times in the
    /// standing action's sub-states `0x65` and `0x66` (`0x544B6A`), started and ended at the
    /// world's ticks ([`Self::turns`]).
    pub(crate) fn played(slot: u16, loops: u32) -> Self {
        Self {
            ticks: true,
            ..Self::new(slot, loops)
        }
    }

    /// Whether it is a parry, during which its creature neither decides nor strikes.
    pub(crate) fn parries(&self) -> bool {
        self.parry
    }

    /// Whether it is a defending clip, the slots 53 to 65, a parry's or a script's, by which its
    /// creature's defence doubles against a strike (`0x56B96A`–`0x56B9A5`, #2487).
    pub(crate) fn defends(&self) -> bool {
        DEFENDING.contains(&self.slot)
    }

    /// Whether it is a clip of the standing action (`+0x152 >= 100`: a fidget, a parry or a
    /// script's `PlayAnim`), which starts and ends at the world's ticks (`0x4EF4BD`, `0x544B6A`).
    pub(crate) fn is_standing(&self) -> bool {
        self.ticks
    }

    /// The slot it plays.
    pub(crate) fn slot(&self) -> u16 {
        self.slot
    }

    /// The rate it plays at where not its attack speed's.
    #[cfg(test)]
    pub(crate) fn rate(&self) -> Option<f32> {
        self.rate
    }

    /// The length of its clip in seconds, once it plays, at its own rate.
    pub(crate) fn length(&self, clips: &Assets<AnimationClip>) -> Option<f32> {
        let (_, clip) = self.playing.as_ref()?;
        clips.get(clip).map(AnimationClip::duration)
    }

    /// The clip that a `CreateNPC`'s [`EMERGES`] plays once, at the rate 1.0 (`0x544B6A`),
    /// started and ended at the world's ticks ([`Self::turns`]).
    pub(super) fn emerging() -> Self {
        Self {
            rate: Some(1.0),
            ticks: true,
            ..Self::new(EMERGING, 1)
        }
    }

    /// Whether it may start or end in a frame of the world's tick `tick`: a clip of the standing
    /// action ([`Self::played`], [`Self::parry`], [`Self::fidget`], [`Self::emerging`]) only at a
    /// tick, as the standing action, which runs once an update (`0x539931`), starts it at the
    /// world's first tick after its order (`0x544B6A`) and ends it at the first that finds
    /// Granny's clock at or past its end, or within [`DEFENDING_BACK`] of it for a defending
    /// slot (`0x544E36`–`0x544E43`, `0x545204`–`0x545230`; docs/re/fight.md, "Sides"); another
    /// in any frame.
    pub(super) fn turns(&self, tick: &WorldTick) -> bool {
        !self.ticks || tick.seconds.is_some()
    }

    /// A dryad's leap's clip of the slot `slot`, once at `rate`, its flight starting at the share
    /// `flies` ([`ClipActs`], `creature_arts::Leaps`, #2566).
    pub(crate) fn leap(slot: u16, rate: f32, flies: f32) -> Self {
        Self {
            acts_at: Some(flies),
            rate: Some(rate),
            ..Self::new(slot, 1)
        }
    }

    /// A creature's throw of a trap, its clip of the slot `slot` once at the rate 1.0, the ball
    /// thrown at the share `share` (`creature_casts`, #2731).
    pub(crate) fn thrown(slot: u16, share: f32) -> Self {
        Self {
            acts_at: Some(share),
            rate: Some(1.0),
            ..Self::new(slot, 1)
        }
    }

    /// A creature's cast's clip of the slot `slot`, once at its cast speed `rate` and wanted
    /// blend `0.2`, its spell acting by its own timer: a script's teleport's (`script_attacks`,
    /// `0x521C14`).
    pub(crate) fn cast(slot: u16, rate: f32) -> Self {
        Self {
            rate: Some(rate),
            blend: opensacred_rules::arts::RIDER_BLEND,
            ..Self::new(slot, 1)
        }
    }

    /// A creature's spell cast clip (`1..=72`) of the slot `slot`, once at its cast speed `rate`
    /// (`+0x3E / 100`) and wanted blend `0.2` (`0x51E110`, `0x521C14`), its spell acting once the
    /// share `played` of the clip has played (`creature_casts`).
    pub(crate) fn casting(slot: u16, played: f32, rate: f32) -> Self {
        Self {
            acts_at: Some(played),
            rate: Some(rate),
            blend: opensacred_rules::arts::RIDER_BLEND,
            ..Self::new(slot, 1)
        }
    }

    /// A creature's state-9 coming-on pseudo-spell clip (`SPIDER_SHOT`, `DRAGON_FIRE`,
    /// `GHOUL_FIREBALL`, `SPIT`) of the slot `slot`, once at rate `1.0` and wanted blend `0.25`
    /// (`0x4E3464`), acting once the share `played` of the clip has played (`creature_casts`).
    pub(crate) fn special_cast(slot: u16, played: f32) -> Self {
        Self {
            acts_at: Some(played),
            rate: Some(1.0),
            ..Self::new(slot, 1)
        }
    }
}

/// A creature whose cast's clip has passed the share at which its spell acts, or that has no
/// clip of its cast's slot and so acts at once (`0x51D150`; `creature_casts`, #1852).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClipActs;

impl MapEntities for ClipActs {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for ClipActs {
    type Saved = ClipActs;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// How near its target, along each axis, a creature stands for its queue's walk to end
/// (`0x59A885`): less than a cell.
pub(super) const QUEUED_ARRIVES: f32 = 40.0;
/// How many times a queue's walk is ordered standing before the order that tests whether it is
/// dropped where its creature has not moved (`0x59A885`), and how far it counts as having moved.
pub(super) const QUEUED_ORDERS: u8 = 5;
pub(super) const QUEUED_MOVED: f32 = 1.0;

/// Counts an order of a queue's walk given standing at `here`, the place noted at its count's
/// start `noted` (`0x59A9A3`–`0x59A9EA`; docs/decisions/netscript.md, "ScriptQueue has no
/// 500-entry cap and tests movement within one unit"): the order that takes the count past
/// [`QUEUED_ORDERS`] is given all the same, and then answers whether the walk is dropped, its
/// creature within [`QUEUED_MOVED`] of the place noted, else counts anew.
pub(super) fn counted(orders: &mut u8, noted: Vec3, here: Vec3) -> bool {
    *orders = orders.saturating_add(1);
    let past = *orders > QUEUED_ORDERS;
    if past {
        *orders = 0;
    }
    past && (here - noted).xz().length() < QUEUED_MOVED
}

/// Living creatures inspected by `Wait` conditions (`0x59CAA5`) and queued `Attack` casts.
type WaitOthers<'w, 's> = Query<
    'w,
    's,
    (
        &'static ScriptName,
        Option<&'static ai::Mind>,
        Option<&'static fight::Health>,
        (Has<Walk>, Has<ScriptClip>, Has<Plays>),
        (
            Has<Strikes>,
            Has<crate::creature_casts::ScriptCast>,
            Has<crate::creature_casts::Casting>,
            Has<crate::creature_arts::Makes>,
        ),
    ),
    (Without<Dies>, Without<hero::Body>),
>;

/// Resolves the `(fights, idle)` state of a `Wait` step's second creature (`other`, `0x59CAA5`):
/// `None` when absent or dead, `hero_state` for `HERO`, or the first living creature of the name.
fn wait_state(
    other: Option<&str>,
    hero_state: Option<(bool, bool)>,
    others: &WaitOthers,
) -> Option<(bool, bool)> {
    match other {
        None => None,
        Some(HERO) => hero_state,
        Some(name) => others
            .iter()
            .find(|(named, _, health, ..)| {
                named.0 == name && health.is_none_or(|health| health.current > 0)
            })
            .map(
                |(
                    _,
                    other_mind,
                    _,
                    (walks, other_clip, other_plays),
                    (strikes, other_ordered, other_casting, other_makes),
                )| {
                    let fights = other_mind.is_some_and(|mind| mind.fighting())
                        || strikes
                        || other_ordered
                        || other_casting
                        || other_makes;
                    let idle = !fights
                        && other_mind.is_none_or(|mind| mind.idle())
                        && !walks
                        && !other_clip
                        && !other_plays;
                    (fights, idle)
                },
            ),
    }
}

/// Moves every living follower of `master` near `(at, level)` (`0x51CE60`, `0x51CEB0` ->
/// `0x4EBF20` at `0x59F11B`–`0x59F16C`), skipping horses into dungeons (`0x63D180`).
fn move_followers(
    world: &mut bevy::prelude::World,
    master: Entity,
    at: Vec3,
    rotation: Quat,
    level: Level,
) {
    let followers: Vec<(Entity, bool, u32)> = {
        let mut query = world.query_filtered::<(
            Entity,
            &crate::followers::Follower,
            Has<crate::riding::Horse>,
            Option<&ai::Mind>,
        ), Without<Dies>>();
        query
            .iter(world)
            .filter(|(_, follower, ..)| follower.master == master)
            .map(|(entity, _, horse, mind)| {
                (entity, horse, mind.map_or(minds::SIZE, |mind| mind.size()))
            })
            .collect()
    };
    if followers.is_empty() {
        return;
    }
    let in_dungeon = world
        .get_resource::<daynight::Dungeons>()
        .is_some_and(|dungeons| dungeons.holds(at.x, at.z));
    let master_heading = crate::followers::heading(&Transform::from_rotation(rotation));
    for (follower, is_horse, size) in followers {
        if is_horse && in_dungeon {
            continue;
        }
        let (dest, dest_level, layered) = match world.get_resource::<Heights>() {
            Some(heights) => {
                let floor = heights.floor_number(level);
                let radius = minds::put_radius(1.0, Some(size));
                let (mut dest, dest_level) = crate::followers::near_master(
                    at,
                    master_heading,
                    (floor, floor),
                    radius,
                    heights,
                )
                .unwrap_or((at, level));
                if let Some(y) = heights.standing(dest.x, dest.z, dest_level) {
                    dest.y = y;
                }
                let layered = buildings::Layered::at(heights, dest.x, dest.z, dest_level);
                (dest, dest_level, Some(layered))
            }
            None => (at, level, None),
        };
        if let Ok(mut entity) = world.get_entity_mut(follower) {
            if let Some(mut transform) = entity.get_mut::<Transform>() {
                transform.translation = dest;
            }
            if let Some(mut way) = entity.get_mut::<crowd::InTheWay>() {
                way.level = dest_level;
            }
            if let (Some(layered), Some(mut current)) =
                (layered, entity.get_mut::<buildings::Layered>())
            {
                *current = layered;
            }
            if let Some(mut mind) = entity.get_mut::<ai::Mind>() {
                mind.home = minds::Spot::new(at.x, at.z);
            }
            entity.remove::<Walk>().insert(JustPlaced);
        }
    }
}

/// Syncs a teleported NPC's followers, its slot-18 mount, and the mount's own followers after
/// queued `Teleport` kind 9 (`0x59F11B`–`0x59F264`, `0x51CE60`, `0x556F50(0x12)`, `0x4B4ED0`),
/// `GroupGoto` teleport (`0x7B`, `0x54D9D0`), or an off-timer `Attack` `ECS_TELEPORT`
/// (`0x4A3E75`, `0x54D9D0`).
pub(crate) fn sync_teleported_party(
    world: &mut bevy::prelude::World,
    leader: Entity,
    at: Vec3,
    rotation: Quat,
    level: Level,
) {
    move_followers(world, leader, at, rotation, level);
    let Some(horse) = world
        .get::<crate::riding::Seat>(leader)
        .and_then(crate::riding::Seat::ridden)
    else {
        return;
    };
    let layered = world
        .get_resource::<Heights>()
        .map(|heights| buildings::Layered::at(heights, at.x, at.z, level));
    if let Ok(mut entity) = world.get_entity_mut(horse) {
        if let Some(mut transform) = entity.get_mut::<Transform>() {
            transform.translation = at;
            transform.rotation = rotation;
        }
        if let Some(mut way) = entity.get_mut::<crowd::InTheWay>() {
            way.level = level;
        }
        if let (Some(layered), Some(mut current)) =
            (layered, entity.get_mut::<buildings::Layered>())
        {
            *current = layered;
        }
        entity.remove::<Walk>().insert(JustPlaced);
    }
    move_followers(world, horse, at, rotation, level);
}

/// Takes the first step of each creature's [`ScriptQueue`] at each tick of the world
/// (`0x5375C0` calling `0x59A840`): a walk runs to its target, waiting while the creature fights,
/// strikes or moves, and ends once it stands within [`QUEUED_ARRIVES`] of the target along each
/// axis on the walk's level, or at its sixth order standing where the first of them found it
/// ([`counted`]); a teleport puts the creature there at once and moves its followers and mount
/// with it; the other steps as [`Queued`] tells each. An entry done with more waiting leaves the
/// creature's fight, unless it casts (`0x59F34A`, the AI's state 0 but in the states 6 and 11;
/// #1874). The queue goes once empty.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn take_steps(
    mut commands: Commands,
    tick: Res<WorldTick>,
    (heights, real, dungeons): (
        Res<Heights>,
        Res<Time<bevy::time::Real>>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
    (mut due, mut sounds, mut made, mut states, mut particles): (
        Option<ResMut<crate::scripts::Due>>,
        MessageWriter<sfx::Play>,
        Option<ResMut<crate::scripts::WorldRecords>>,
        Option<ResMut<crate::scripts::ObjStates>>,
        Particles,
    ),
    others: WaitOthers,
    (named, heroes): (
        Query<(Entity, &ScriptName)>,
        Query<(
            Entity,
            &hero::Body,
            Option<&fight::Health>,
            (Has<Dies>, Has<hero::Fallen>),
            (
                Has<crate::attack::Attack>,
                Has<crate::attack::Striking>,
                Has<crate::making::Making>,
                Has<crate::making::Playing>,
            ),
        )>,
    ),
    mut creatures: Query<
        (
            Entity,
            &mut ScriptQueue,
            &mut Transform,
            Option<&ai::Mind>,
            Option<&mut crowd::InTheWay>,
            Option<&mut buildings::Layered>,
            Option<&mut Walk>,
            (
                Has<ScriptClip>,
                Has<Plays>,
                Has<Strikes>,
                Has<crate::script_attacks::Phase>,
                (
                    Has<crate::creature_casts::ScriptCast>,
                    Has<crate::creature_casts::Casting>,
                    Has<crate::creature_arts::Makes>,
                ),
            ),
            (
                Option<&mut Stashed>,
                Has<Dies>,
                Has<crate::riding::OwnHorse>,
                Option<&crate::riding::Ridden>,
            ),
        ),
        (Without<hero::Body>, Without<crate::sectors::OffTimer>),
    >,
) {
    if tick.seconds.is_none() {
        return;
    }
    let hero_info = heroes.iter().next().map(
        |(entity, body, health, (dies, fallen), (attacks, strikes, makes, plays))| {
            let alive = !dies && !fallen && health.is_none_or(|health| health.current > 0);
            let fights = attacks || strikes || makes || plays;
            let idle = !fights && body.target().is_none() && !body.ordered();
            (entity, alive, fights, idle)
        },
    );
    for (
        entity,
        mut queue,
        mut transform,
        mind,
        way,
        layered,
        mut walk,
        (clip, plays, striking, phasing, (ordered, casting, makes)),
        (mut stashed, dead, own_horse, ridden),
    ) in &mut creatures
    {
        let walking = walk.is_some();
        let deaf = mind.is_some_and(|mind| mind.thinks.deaf());
        let here = transform.translation;
        let level = way
            .as_ref()
            .and_then(|way| way.level)
            .or_else(|| stashed.as_ref().and_then(|stashed| stashed.way.level));
        let done = match queue.0.front_mut() {
            None => true,
            Some(Queued::Walk {
                to,
                onto,
                orders,
                noted,
                strolls,
            }) => {
                if walking || striking || mind.is_some_and(|mind| mind.fighting()) {
                    // Steered while it goes ([`Walk::steer`]); once the first re-search runs
                    // after the first order (`orders > 0`), the moving creature's gait drops to
                    // walk (`+0x1F8 = 1`, `0x59A885`, `0x4F5EFF`, docs/re/netscript.md, "The anim
                    // mode and the creatures' queues").
                    if let Some(walk) = walk.as_deref_mut() {
                        walk.steer();
                        if *orders > 0 && walk.take_searched() {
                            walk.set_gait(false, mind.map_or(0.0, |mind| mind.speed));
                        }
                    }
                    false
                } else {
                    let onto = *onto.get_or_insert(level);
                    let arrived = (to.x - here.x).abs() < QUEUED_ARRIVES
                        && (to.z - here.z).abs() < QUEUED_ARRIVES
                        && onto == level;
                    arrived || {
                        if *orders == 0 {
                            *noted = here;
                        }
                        // A dead creature in AI state 9 ignores walk orders and counts out
                        // `QUEUED_ORDERS` ticks before dropping (`0x5375C0`, `0x59A885`).
                        if !dead {
                            // At a run where its count is 0 and `0x66` is absent, else at a walk
                            // (`+0x1F8`, `0x59A8D9`).
                            let walk = if !*strolls && *orders == 0 {
                                Walk::run(*to, level, mind.map_or(0.0, |mind| mind.run))
                            } else {
                                Walk::to(*to, level, mind.map_or(0.0, |mind| mind.speed))
                            };
                            commands.entity(entity).insert(walk.onto(onto).idle());
                        }
                        counted(orders, *noted, here)
                    }
                }
            }
            // Lands directly on the cell (docs/decisions/netscript.md, "Creatures' script
            // teleports land on their cell") and syncs followers and slot-18 mount
            // (`0x59EF1A`–`0x59F264`, `0x51CE60`, `0x556F50(0x12)`).
            Some(&mut Queued::Put {
                to,
                level,
                heading: turn,
            }) => {
                // `0x4921BE`–`0x49225B` (docs/re/horses.md, "Saves, loads and teleports"):
                // script `Teleport` refuses dungeon cells for a player-owned or hero-ridden horse.
                let player_horse =
                    own_horse || ridden.is_some_and(|ridden| heroes.contains(ridden.rider));
                if player_horse
                    && dungeons
                        .as_deref()
                        .is_some_and(|dungeons| dungeons.holds(to.x, to.z))
                {
                    bevy::log::info!(
                        "npcs: queued Teleport of {entity} refused: dungeon cell for player horse"
                    );
                    true
                } else {
                    let mut at = to;
                    if let Some(y) = heights.standing(at.x, at.z, level) {
                        at.y = y;
                    }
                    transform.translation = at;
                    if let Some(degrees) = turn {
                        transform.rotation = hero::facing(heading(f32::from(degrees)));
                    }
                    if let Some(mut way) = way {
                        way.level = level;
                    } else if let Some(stashed) = stashed.as_deref_mut() {
                        stashed.way.level = level;
                    }
                    if let Some(mut layered) = layered {
                        *layered = buildings::Layered::at(&heights, at.x, at.z, level);
                    }
                    let facing = transform.rotation;
                    commands.queue(move |world: &mut bevy::prelude::World| {
                        sync_teleported_party(world, entity, at, facing, level);
                    });
                    // Its next step tested (`0x492267`).
                    commands.entity(entity).remove::<Walk>().insert(JustPlaced);
                    true
                }
            }
            // A one-off clip ordered or playing, the scripts' or an instrument's, makes it wait
            // (`0x59E151`); a walk does not, its walk overwritten. A dead creature plays the clip
            // while staying dead (`Dies` kept, body end stopped) until a `SetHP` lifts it.
            Some(&mut Queued::Clip { slot }) => {
                if clip || plays {
                    false
                } else {
                    let mut target = commands.entity(entity);
                    if dead {
                        crate::bodies::stands_again(&mut target);
                    }
                    target.remove::<Walk>().insert(ScriptClip::played(slot, 1));
                    true
                }
            }
            // A queued artless `Attack` orders weapon art 65535 (`0x59E568`), which AI state 11
            // refuses above 5000 and stops the creature (`0x4FE81B`, `0x54E6D0(1, 0)`) unless
            // deaf (`0x52FDFE`) or dead.
            Some(Queued::Other(kind)) => {
                if *kind == ATTACK && !deaf && !dead {
                    commands.entity(entity).remove::<(Walk, Strikes)>();
                    if mind.is_some() {
                        commands.entity(entity).queue(
                            |mut creature: bevy::ecs::world::EntityWorldMut| {
                                if let Some(mut mind) = creature.get_mut::<ai::Mind>() {
                                    mind.stop();
                                }
                            },
                        );
                    }
                }
                true
            }
            Some(Queued::Land { .. }) => true,
            Some(&mut Queued::Sound(id)) => {
                sounds.write(queued_sound(id));
                true
            }
            Some(Queued::Partikel {
                at,
                caster,
                numbers,
            }) => {
                partikel_turn((at, *caster, numbers), &mut particles);
                true
            }
            // Made as the scripts' records of the world are, at once now that it is alone.
            Some(Queued::Make(record)) => {
                if let Some(made) = made.as_deref_mut() {
                    made.0.push((**record).clone());
                }
                true
            }
            Some(Queued::Obj { object, open }) => {
                if let Some(states) = states.as_deref_mut() {
                    states.0.push(act_on(object, *open));
                }
                true
            }
            // Ordered at its turn, and done once its cast ends (#1871); a creature target must be
            // alive and one-way hostile (`0x59E4CE`, `0x549000`), else the step is dropped at once;
            // a deaf or dead one drops the order, the event `0x105`, and its step ends at the next
            // tick with nothing done (`0x52FDFE`, `0x59E573`–`0x59F2AA`).
            Some(Queued::Cast { cast, begun }) => {
                if *begun {
                    !ordered && !casting
                } else if cast.target != Entity::PLACEHOLDER {
                    let attacker_mind = mind.or_else(|| stashed.as_deref().map(|s| &s.mind));
                    let hostile = attacker_mind.is_some_and(|attacker| {
                        if hero_info.is_some_and(|(hero, ..)| hero == cast.target) {
                            hero_info.is_some_and(|(_, alive, ..)| alive) && attacker.hostile()
                        } else {
                            others.get(cast.target).ok().is_some_and(
                                |(_, target_mind, target_health, ..)| {
                                    target_health.is_none_or(|health| health.current > 0)
                                        && target_mind
                                            .is_some_and(|target_mind| attacker.hates(target_mind))
                                },
                            )
                        }
                    });
                    if !hostile {
                        true
                    } else {
                        if !deaf && !dead {
                            commands.entity(entity).insert(*cast);
                        }
                        *begun = true;
                        false
                    }
                } else {
                    if !deaf && !dead {
                        commands.entity(entity).insert(*cast);
                    }
                    *begun = true;
                    false
                }
            }
            // Begun at its turn, and done once the creature stands at its end; a deaf or dead
            // one's as a cast's.
            Some(Queued::Phase { phase, begun }) => {
                if *begun {
                    !phasing
                } else {
                    if !deaf && !dead {
                        commands.entity(entity).insert(*phase);
                    }
                    *begun = true;
                    false
                }
            }
            // Turned as the scripts' `Morph`s are, its level and health kept ([`morphs`]).
            Some(Queued::Morph { name, creature }) => {
                if let Some(made) = made.as_deref_mut() {
                    made.0.push(Record {
                        kind: MORPH,
                        body: Body::Operands(vec![
                            opensacred_data::netscript::Operand {
                                tag: 0x01,
                                value: Value::Str(name.clone()),
                            },
                            opensacred_data::netscript::Operand {
                                tag: 0x02,
                                value: Value::I32(i32::try_from(*creature).unwrap_or(0)),
                            },
                            opensacred_data::netscript::Operand {
                                tag: QUEUED_MORPH,
                                value: Value::Marker,
                            },
                        ]),
                    });
                }
                true
            }
            Some(Queued::Call(function)) => {
                if let Some(due) = due.as_deref_mut() {
                    due.0.push(std::mem::take(function));
                }
                true
            }
            // The creature of the name, dead or alive, taken up or put down at once; none of the
            // name, nothing (`0x59E151`, #3959).
            Some(Queued::Carry { other }) => {
                if let Some((carried, _)) = named
                    .iter()
                    .find(|&(carried, name)| carried != entity && name.0 == *other)
                {
                    crate::carried::carry(&mut commands, entity, carried);
                }
                true
            }
            // The other's state: whether it fights and whether it stands idle (the action 0 and
            // the AI state 0, a script's clip or an instrument's waited for too), none where none
            // was named or the target is gone; `HERO` checks the hero's combat and idle state.
            Some(Queued::Wait { other, until }) => {
                let hero_state = hero_info
                    .filter(|&(_, alive, ..)| alive)
                    .map(|(_, _, fights, idle)| (fights, idle));
                let state = wait_state(other.as_deref(), hero_state, &others);
                let holds = until.holds(state, real.elapsed_secs_f64());
                // While waiting (`0x58`–`0x5C`), it takes `+0x200` bit `0x10` and stops any
                // non-zero AI state or walk (`0x54E6D0`, #3253); `0x5D`–`0x5F` touch neither while
                // waiting. Ending any condition except `0x58` clears bit `0x10` (`0x59CB56`–
                // `0x59CE48`), while `0x58` leaves it as it stands (`0x59CABB`–`0x59CAC2`).
                if holds {
                    if until.stops() {
                        commands.entity(entity).remove::<Walk>();
                        if mind.is_some_and(|mind| !mind.thinks.deaf() || !mind.idle() || walking) {
                            commands.entity(entity).queue(
                                move |mut creature: bevy::ecs::world::EntityWorldMut| {
                                    if let Some(mut mind) = creature.get_mut::<ai::Mind>() {
                                        mind.waits(true, walking);
                                    }
                                },
                            );
                        }
                    }
                } else if !matches!(until, Until::Mode)
                    && mind.is_some_and(|mind| mind.thinks.deaf())
                {
                    commands.entity(entity).queue(
                        move |mut creature: bevy::ecs::world::EntityWorldMut| {
                            if let Some(mut mind) = creature.get_mut::<ai::Mind>() {
                                mind.waits(false, false);
                            }
                        },
                    );
                }
                !holds
            }
        };
        if done {
            queue.0.pop_front();
            if !queue.0.is_empty() && !ordered && !casting && !makes {
                if mind.is_some() {
                    commands.entity(entity).queue(
                        |mut creature: bevy::ecs::world::EntityWorldMut| {
                            if let Some(mut mind) = creature.get_mut::<ai::Mind>() {
                                mind.queue_goes_on();
                            }
                        },
                    );
                } else if dead && let Some(stashed) = stashed.as_deref_mut() {
                    // `0x59F2AA`: clears the dead creature's AI state 9/fighting when more
                    // queued steps remain while keeping `health == 0` / `Dies`.
                    stashed.mind.queue_goes_on();
                }
            }
        }
        if queue.0.is_empty() {
            commands.entity(entity).remove::<ScriptQueue>();
        }
    }
}

/// The creature that an `Attack` of the operands `ops` teleports, its first name, and where to,
/// its `0x04`'s cell, `DefPos` or creature's place (`0x4A2B40`, `ECS_TELEPORT`; #1831); none for
/// another art or none, for the hero, or without a place.
pub(super) fn phased(
    ops: &[opensacred_data::netscript::Operand],
    places: &Places,
) -> Option<(String, Whither)> {
    let teleports = ops.iter().any(|o| {
        o.tag == ART && matches!(&o.value, Value::Str(art) if art.eq_ignore_ascii_case(TELEPORTS))
    });
    if !teleports {
        return None;
    }
    let name =
        name_of(ops).filter(|name| !name.is_empty() && name != HERO && attack_finds(name))?;
    Some((
        name,
        whither(ops, 0x04, places).or_else(|| world_whither(ops))?,
    ))
}

/// Whether an `Attack` finds the creature of its attacker's name `name` (`0x4A2B40`, #1871): it
/// takes the name's key (`+0xA880`), the number of a `res:<digits>` or the [`sacred_key`] of the
/// text after `res:`, as `CreateNPC` keeps the creature by it, only where it is positive as a
/// signed number; else it looks the name up among the scripts' own names (`0x465070`), which hold
/// no creature, and the record does nothing (seen: quest 10252's boss, key `0xCF0288D9`). Of the
/// 20 trees' records, only 133 of `ECS_METEOR`'s 161 name such an attacker (`ENDGEGNER1` of `bum`,
/// `ENDGEGNER_10252_A`). A name of another form is taken as found.
///
/// [`sacred_key`]: opensacred_data::text::sacred_key
pub(super) fn attack_finds(name: &str) -> bool {
    let Some(text) = name.strip_prefix("res:") else {
        return true;
    };
    let key = if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        text.parse::<u32>().unwrap_or(u32::MAX)
    } else {
        opensacred_data::text::sacred_key(text.as_bytes())
    };
    key.cast_signed() > 0
}

/// Whom or where a script's cast is at (#1871): the hero, a creature of the name, a member of the
/// group, or a place.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum CastAt {
    Hero,
    Named(String),
    Group(u32),
    Place(Whither),
}

/// The creature that an `Attack` of the operands `ops` orders to cast (`0x4A2B40`, the event
/// `0x105` -> `0x53027B`; #1871): its first name, any non-teleport spell parsed by tag `0x67`
/// (`script_spell`, `0x473257`), and its target: the next name (the hero for `HERO`), else a
/// group (`0x11`), else a place (`0x04`: a cell, a `DefPos` of `places` or a creature's place),
/// else the hero; none for `ECS_TELEPORT` ([`phased`]), `ECS_NOSPELL`, an unknown art name, or
/// the hero as the caster.
pub(super) fn cast_by(
    ops: &[opensacred_data::netscript::Operand],
    places: &Places,
) -> Option<(String, u16, CastAt)> {
    let spell = ops.iter().find_map(|o| match (o.tag, &o.value) {
        (ART, Value::Str(art)) => {
            let id = script_spell(art);
            (id > 1 && id < i32::from(UNKNOWN_SPELL))
                .then(|| u16::try_from(id).ok())
                .flatten()
        }
        _ => None,
    })?;
    let mut names = ops.iter().filter_map(|o| match (o.tag, &o.value) {
        (0x01, Value::Str(name)) => Some(name.to_ascii_lowercase()),
        _ => None,
    });
    let caster = names
        .next()
        .filter(|name| !name.is_empty() && name != HERO && attack_finds(name))?;
    let group = ops.iter().find_map(|o| match (o.tag, &o.value) {
        (0x11, Value::I32(group)) => u32::try_from(*group).ok(),
        _ => None,
    });
    let at = match (
        names.next_back(),
        group,
        whither(ops, 0x04, places).or_else(|| world_whither(ops)),
    ) {
        (Some(name), ..) if name == HERO => CastAt::Hero,
        (Some(name), ..) if !attack_finds(&name) => return None,
        (Some(name), ..) => CastAt::Named(name),
        (None, Some(group), _) => CastAt::Group(group),
        (None, None, Some(place)) => CastAt::Place(place),
        (None, None, None) => CastAt::Hero,
    };
    Some((caster, spell, at))
}

/// What an `ActObj` does to the trigger of the object `object`'s door, as a `SetObjState` would
/// (`0x4A4310`, the step `0x59E9D5`; docs/decisions/netscript.md, "Queued ActObj skips clip on a
/// door already in state, and mounts are omitted"): opening, the trigger's bar (`0x8000`) cleared
/// and its open bit set, the door swinging open (the object's slot 170); closing, the open bit
/// cleared, the door swinging shut (171).
pub(super) fn act_on(object: &str, open: bool) -> crate::scripts::ObjState {
    crate::scripts::ObjState {
        name: object.to_owned(),
        barred: open.then_some(false),
        open: Some(open),
        signal: false,
        trigger: false,
    }
}

/// A queued `PlaySound`'s sound of the id (the step `0x59ED41`): `playSFX` (`0x693510`) in the
/// middle (the creature −1, `sfx::IN_THE_MIDDLE`), at the rate's factor 0.5, its sample's own
/// rate, not the line by name (#1826).
pub(super) fn queued_sound(id: u32) -> sfx::Play {
    sfx::Play {
        sound: sfx::Of::Id(id),
        at: None,
        rate: (0.5, sfx::Roll::None),
    }
}

/// Stops the hero at each tick of the world while the scripts' cinema holds and its queue is
/// empty (`0x539613`, `0x54E6D0(1, 0)`, of a hero whose AI state is neither 0 nor 10; #1892): its
/// walk and its attack end, so that it stands through a cinema that a function leaves on, which
/// takes none of the player's clicks on the world either (`scripts::no_cinema`).
pub(super) fn cinema_holds(
    mut commands: Commands,
    (tick, mode): (Res<WorldTick>, Option<Res<crate::scripts::Mode>>),
    mut heroes: Query<(Entity, &mut hero::Body, Has<crate::attack::Attack>), Without<ScriptQueue>>,
) {
    if tick.seconds.is_none() || !mode.is_some_and(|mode| mode.cinema) {
        return;
    }
    for (entity, mut body, attacks) in &mut heroes {
        if body.moving().is_some() || body.target().is_some() || body.ordered() {
            body.halt();
        }
        if attacks {
            commands.entity(entity).remove::<crate::attack::Attack>();
        }
    }
}

/// Where a queued `Partikel`'s effect goes: the scripts' generic systems and the casts' sights,
/// none where their messages are not kept (the tests of the queues alone).
pub(super) type Particles<'w> = (
    Option<ResMut<'w, bevy::ecs::message::Messages<crate::scripts::Partikel>>>,
    Option<ResMut<'w, bevy::ecs::message::Messages<crate::cast_sights::ScriptSights>>>,
);

/// A queued `Partikel`'s effect at its turn (the step `0x59CE78`, #1890): of `n0` −2 the casts'
/// sights of its `n1` at `caster` (`opensacred_rules::particles::ritual_sights`, two objects 791),
/// else its generic system at the creature of its first name `at`, as the record makes one at
/// once (`scripts::Partikel::of`).
pub(super) fn partikel_turn(
    (at, caster, numbers): (&str, Option<Entity>, &[i32]),
    (particles, sights): &mut Particles,
) {
    if numbers.first() == Some(&-2) {
        if let (Some(caster), Some(sights)) = (caster, sights.as_deref_mut()) {
            sights.write(crate::cast_sights::ScriptSights {
                caster,
                code: numbers.get(1).copied().unwrap_or(-1),
            });
        }
        return;
    }
    if let (Some(partikel), Some(particles)) = (
        crate::scripts::Partikel::of(&[at], numbers),
        particles.as_deref_mut(),
    ) {
        particles.write(partikel);
    }
}

/// Takes the first step of the hero's [`ScriptQueue`] at each tick of the world, as the hero's
/// update steps its queue as a creature's (`0x5375C0` calling `0x59A840` for the local hero, seen
/// in `annehmen2003`'s run, #1280): a walk orders the hero to its target at a run, the player's
/// gait set to it (`+0x1F8` 2, seen kept after), waits while moving, attacking or casting
/// (`0x59A885`), steers while moving ([`hero::Body::steer`]), and ends once it stands within
/// [`QUEUED_ARRIVES`] of the target along each axis on the walk's level, or at its sixth order
/// standing where the first of them found it ([`counted`]); a teleport puts it there and waits
/// unpopped while arriving on floor `> 0` inside a building whose interior is not loaded yet
/// (`0x59F094`, `0x59F0B4`); `PlayAnim` (`0x4A2550`), `Wait` (`0x4A1F20`), `CallFunktion`,
/// `PlaySound`, `Partikel` and `ActObj` run at their turns as a creature's ([`take_steps`]). The
/// queue goes once empty.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn take_hero_steps(
    mut commands: Commands,
    (tick, heights, real, streamer): (
        Res<WorldTick>,
        Res<Heights>,
        Res<Time<bevy::time::Real>>,
        Option<Res<Streamer>>,
    ),
    (mut plays, mut states, mut due): (
        MessageWriter<sfx::Play>,
        Option<ResMut<crate::scripts::ObjStates>>,
        Option<ResMut<crate::scripts::Due>>,
    ),
    hero: Option<ResMut<hero::Hero>>,
    others: WaitOthers,
    mut heroes: Query<(
        Entity,
        &mut ScriptQueue,
        &mut hero::Body,
        &mut Transform,
        Option<&fight::Health>,
        (Has<Dies>, Has<hero::Fallen>),
        (
            Has<crate::attack::Attack>,
            Has<crate::attack::Striking>,
            Has<crate::making::Making>,
            Has<crate::making::Playing>,
        ),
        (Has<ScriptClip>, Has<crate::pickup::Picking>),
    )>,
    mut particles: Particles,
) {
    if tick.seconds.is_none() {
        return;
    }
    let Ok((
        entity,
        mut queue,
        mut body,
        mut transform,
        health,
        (dies, fallen),
        (attacks, striking, making, playing),
        (clip, picking),
    )) = heroes.single_mut()
    else {
        return;
    };
    let here = transform.translation;
    let level = body.level();
    let done = match queue.0.front_mut() {
        None => true,
        Some(Queued::Walk {
            to,
            onto,
            orders,
            noted,
            strolls,
        }) => {
            if body.target().is_some() || body.ordered() || attacks || striking || making || playing
            {
                if body.target().is_some() || body.ordered() {
                    body.steer();
                }
                false
            } else {
                let onto = *onto.get_or_insert(level);
                let arrived = (to.x - here.x).abs() < QUEUED_ARRIVES
                    && (to.z - here.z).abs() < QUEUED_ARRIVES
                    && onto == level;
                arrived || {
                    if *orders == 0 {
                        *noted = here;
                    }
                    if let Some(mut hero) = hero {
                        hero.gait = if *strolls {
                            hero::Gait::Walk
                        } else {
                            hero::Gait::Run
                        };
                    }
                    body.send_onto(*to, onto);
                    counted(orders, *noted, here)
                }
            }
        }
        Some(&mut Queued::Land {
            to,
            arrival,
            heading: turn,
        }) => {
            body.put(&mut transform, to, arrival);
            if let Some(degrees) = turn {
                transform.rotation = hero::facing(heading(f32::from(degrees)));
            }
            // Wait unpopped on floor > 0 while a building cell's interior or sector is not loaded
            // yet (`0x59F094`, `0x59F0B4`; docs/re/netscript.md, "The other kinds, the waits and
            // the cinema").
            let waiting = matches!(arrival, hero::Arrival::On(Some(floor)) if floor > 0 && {
                let cell = paths::cell_of(to.x, to.z);
                let unloaded_sector = !heights.holds(cell)
                    && u32::try_from(cell.0)
                        .ok()
                        .zip(u32::try_from(cell.1).ok())
                        .is_some_and(|(x, y)| {
                            let side = u32::try_from(SIDE).unwrap_or(64);
                            streamer
                                .as_deref()
                                .is_some_and(|s| s.area((x / side, y / side)).is_some())
                        });
                let missing_building = heights.is_building_cell(cell)
                    && heights.on_floor(cell, usize::from(floor)).is_none();
                unloaded_sector || missing_building
            });
            !waiting
        }
        Some(&mut Queued::Clip { slot }) => {
            if clip || picking {
                false
            } else {
                body.stop();
                commands.entity(entity).insert(ScriptClip::played(slot, 1));
                true
            }
        }
        Some(Queued::Call(function)) => {
            if let Some(due) = due.as_deref_mut() {
                due.0.push(std::mem::take(function));
            }
            true
        }
        Some(Queued::Wait { other, until }) => {
            let alive = !dies && !fallen && health.is_none_or(|health| health.current > 0);
            let fights = attacks || striking || making || playing;
            let idle = !fights && body.target().is_none() && !body.ordered() && !clip && !picking;
            let hero_state = alive.then_some((fights, idle));
            let state = wait_state(other.as_deref(), hero_state, &others);
            let holds = until.holds(state, real.elapsed_secs_f64());
            if holds && until.stops() {
                body.halt();
                if attacks {
                    commands.entity(entity).remove::<crate::attack::Attack>();
                }
            }
            !holds
        }
        Some(&mut Queued::Sound(id)) => {
            plays.write(queued_sound(id));
            true
        }
        Some(Queued::Partikel {
            at,
            caster,
            numbers,
        }) => {
            partikel_turn((at, *caster, numbers), &mut particles);
            true
        }
        Some(Queued::Obj { object, open }) => {
            if let Some(states) = states.as_deref_mut() {
                states.0.push(act_on(object, *open));
            }
            true
        }
        Some(_) => true,
    };
    if done {
        queue.0.pop_front();
        if !queue.0.is_empty() && !making && !playing && attacks {
            commands.entity(entity).remove::<crate::attack::Attack>();
        }
    }
    if queue.0.is_empty() {
        commands.entity(entity).remove::<ScriptQueue>();
    }
}
