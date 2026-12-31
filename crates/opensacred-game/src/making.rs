//! The hero makes its combat arts (#509; docs/re/arts.md, "An art in a strike", "The arts'
//! clips"): a right click on a hostile creature makes the selected art on it, as the original's
//! does ([`aiming`]), and the console's `arts make` on the nearest; the order and the art in play
//! ([`Making`], [`Playing`]), carried out by its style ([`styles`]: the order [`order`], and the
//! styles' functions by their kinds, [`magic`], [`vampiress`], [`kicks`], [`strikes`], [`guns`],
//! [`leaps`], [`boons`]), what the hero may make and with which clips ([`choosing`]), the hurled
//! blades ([`blade_strikes`]), the jumps' flights and the knockbacks ([`flights`]), and the point
//! of a model's bone ([`bones`]), which the effects' modules read; [`MakingPlugin`] orders their
//! systems.

use std::collections::HashMap;
use std::time::Duration;

use bevy::prelude::*;
use opensacred_data::tables::WeaponArt;
use opensacred_rules::arts::{
    self, ArtClip, Candidate, Creature, Reach, SaddleRate, Style, attacke_target, hardhit_point,
    made_from, rundum_radius, rundum_target,
};
use opensacred_rules::particles::DarkSightKind;
use opensacred_rules::{minds, spells};

use crate::ai::Mind;
use crate::arts::HeroArts;
use crate::fight::{self, Combat, Experience, Health};
use crate::frame::{Control, Step, Unpaused, WorldTick};
use crate::hero::{self, ArtClipName, Body, Clips, GameSpeed};
use crate::hit_sparks::Spark;
use crate::motions::Slots;
use crate::npcs::Dies;
use crate::spawning::Rng;

mod aiming;
mod blade_strikes;
mod bones;
mod boons;
mod choosing;
mod flights;
mod guns;
mod kicks;
mod leaps;
mod magic;
mod order;
mod strikes;
mod styles;
mod vampiress;

pub(crate) use aiming::*;
pub use blade_strikes::*;
pub(crate) use bones::*;
pub use choosing::*;
pub use flights::*;
pub(crate) use kicks::kicked;
pub(crate) use strikes::attacke_next;
pub(crate) use styles::*;

/// The blend that the Daemon's 1094 gives her form's stance over its clip (its second run's
/// `0x593320` at the rate 1.0; seen, #3907).
const FORM_BLEND: f32 = 0.5;
/// The bones a `Rundum` strikes about: a weapon's effects' bone, else the right hand
/// (`0x44CA30`).
const WEAPON_BONES: [&str; 2] = ["weapon_fx01", "Weapon_fx01"];
const HAND_BONE: &str = "Bip01 R Hand";
/// The domination's object's loop (857, `cParticleSystem` at `0x79DBF0`'s start):
/// `VAMP_BEHERRSCHUNG_LOOP`.
const DOMINATION_LOOP: u32 = 2075;
/// The soulcatcher's object's loop (869 `FX_SOULCATCHER`, `0x76AA40`).
pub(crate) const SOULCATCHER_LOOP: u32 = 2068;
/// The Dark Elf's testosterone and adrenaline, whose two objects 864 (`dark_sm_hit`) loop
/// `DELF_ADRENALIN_LOOP` from their starts (`0x79503D`).
const ADRENALINE: [u16; 2] = [1047, 1048];
const ADRENALINE_LOOP: u32 = 2053;
/// The Dwarf's frenzy, whose object 1019 (`kriegsrausch`) loops `SERA_LICHTSCHILD_LOOP` from its
/// start (`0x7B65F1`), with its effect 47, fading in over a second, holding for the effect's time
/// and fading out over a second (`0x7B5F30`).
const FRENZY: u16 = 1082;
const FRENZY_EFFECT: u32 = 47;
const FRENZY_LOOP: u32 = 2040;

/// The art that the right button makes: the original's right button's slot, at a new game the
/// hero's first art whose action is read.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selected(pub Option<u16>);

/// The hero's order to make an art on a creature, or at a point on the ground (`0x4FD0F0`).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Making {
    pub art: u16,
    pub target: Entity,
    /// The order's point, the walkable cell under the cursor (docs/re/arts.md, "The right
    /// button"): where an art of the launch type 3, a trap, a breath, a summoning, the panther and
    /// the dash go, and an art or a spell of no other target, whatever its target, a cast that
    /// turns to its point, faces; none where the launch test makes the hero his own target.
    pub point: Option<Vec3>,
    /// The level of a combo's step, which its executor takes instead of the art's own
    /// (`0x56ABE0`, `combos`).
    pub level: Option<u32>,
}

/// An art's action under way: its style, its clip's node and length, its hit points and how many
/// strikes it has sent, its target, the creature a `Rundum` struck last, and its strikes' level
/// and factor.
#[derive(Component, Debug, Clone)]
pub struct Playing {
    style: Style,
    node: AnimationNodeIndex,
    length: f32,
    /// How long its clip plays, in seconds, at its speed.
    seconds: f32,
    /// Its target's place as it started, a jump's point where its target is gone.
    point: Vec3,
    points: Vec<f32>,
    struck: usize,
    /// How many of its hit points a `Rundum` of a gun has fired at (#1963).
    fired: usize,
    /// The creatures that the Dwarf's `Rundum` with a gun gathered before its clip, which its
    /// second to fourth shots take in turn (`arts::gun_rundum_gathers`, #3122).
    gathered: Vec<Entity>,
    /// Whether the Dwarf's `Rundum` has started its regeneration (#3011).
    regenerated: bool,
    target: Entity,
    last: Option<Entity>,
    level: u32,
    factor: f32,
    /// Whether its clip is to play again from its start, a loaded save's art's (#3764), as the
    /// original's load plays the slot in play anew: its hits, shots and regeneration counted on,
    /// so that none acts twice.
    resume: bool,
    /// Its clip, none for a loaded save's art until its clip plays again.
    clip: Option<Handle<AnimationClip>>,
    /// The hero's graph its node lies in ([`Clips::graph_id`]).
    graph: AssetId<AnimationGraph>,
    /// How far its clip had played, in the clip's seconds, at the last frame.
    played: f32,
    /// The points of the Vampiress's dash at which her figures in red sparks stand, laid along its
    /// line as it was ordered (`arts::dash`); none for a loaded save's art.
    figures: Vec<[f32; 2]>,
    /// The world's ticks since its last act, by which an attack ordered meanwhile is taken
    /// ([`Playing::lets_go`]); none before it, for an art whose act is not marked, and for a
    /// loaded save's art.
    acted: Option<u8>,
    /// The world's ticks since the stance queued after its clip started, by which it ends
    /// (`arts::ends_after_stance`); none before.
    stance: Option<u8>,
    /// Whether it ends without the combos' runner, its target gone from the world
    /// (`arts::TargetGone::Ends`): it gives a running combo no next step, and its end takes it
    /// as a walk or an attack would ([`Cut`]), so that the combo ends.
    lost: bool,
    /// How long its first clip blends in, in seconds, until which it does not act
    /// ([`Playing::blended`]); none once that has run and for a loaded save's art, whose clip
    /// plays again with no blend.
    blend: f32,
}

#[cfg(test)]
impl Playing {
    /// Minimal playing marker for tests checking whether `Playing` is present.
    pub(crate) fn for_test() -> Self {
        Self {
            style: Style::Kick,
            node: AnimationNodeIndex::new(0),
            length: 1.0,
            seconds: 1.0,
            point: Vec3::ZERO,
            points: Vec::new(),
            struck: 0,
            fired: 0,
            gathered: Vec::new(),
            regenerated: false,
            target: Entity::PLACEHOLDER,
            last: None,
            level: 1,
            factor: 1.0,
            resume: false,
            clip: None,
            graph: AssetId::default(),
            played: 0.0,
            figures: Vec::new(),
            acted: None,
            stance: None,
            lost: false,
            blend: 0.0,
        }
    }
}

/// The hero walks to the distance of the art it was ordered to make, or steps back to it from a
/// target too near, its order's state 1 (`0x4FD0F0`): at each tick of the world it makes the art
/// within 35 short of the distance to 30 beyond it, and where its walk ends (docs/re/arts.md, "The
/// order's distance", #3943). A new order takes it away ([`ordered`]).
#[derive(Component)]
struct OnTheWay;

/// The hero's order to make an art as a save keeps it (#3764): its target by its name.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedMaking {
    art: u16,
    #[serde(with = "crate::names::required")]
    target: Entity,
    point: Option<Vec3>,
    level: Option<u32>,
}

impl bevy::ecs::entity::MapEntities for SavedMaking {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

impl crate::doings::Saves for Making {
    type Saved = SavedMaking;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedMaking> {
        Some(SavedMaking {
            art: self.art,
            target: self.target,
            point: self.point,
            level: self.level,
        })
    }

    fn again(saved: SavedMaking, _: &crate::doings::Moment) -> Option<Self> {
        // One at a point needs no creature: its target the hero's own entity's stand-in.
        let target =
            crate::names::found(Some(saved.target)).or(saved.point.map(|_| saved.target))?;
        Some(Self {
            art: saved.art,
            target,
            point: saved.point,
            level: saved.level,
        })
    }
}

/// An art playing as a save keeps it (#3764): its clip by its node in the hero's graph and its
/// time, what it has struck, shot, gathered and regenerated, its targets by their names.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedPlaying {
    style: Style,
    node: u32,
    length: f32,
    seconds: f32,
    point: Vec3,
    points: Vec<f32>,
    #[serde(with = "crate::saves::fixed::index")]
    struck: usize,
    #[serde(with = "crate::saves::fixed::index")]
    fired: usize,
    #[serde(with = "crate::names::many")]
    gathered: Vec<Entity>,
    regenerated: bool,
    #[serde(with = "crate::names::required")]
    target: Entity,
    #[serde(with = "crate::names::optional")]
    last: Option<Entity>,
    level: u32,
    factor: f32,
}

impl bevy::ecs::entity::MapEntities for SavedPlaying {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
        self.last = self.last.map(|last| mapper.get_mapped(last));
        for gathered in &mut self.gathered {
            *gathered = mapper.get_mapped(*gathered);
        }
    }
}

impl crate::doings::Saves for Playing {
    type Saved = SavedPlaying;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedPlaying> {
        Some(SavedPlaying {
            style: self.style,
            node: u32::try_from(self.node.index()).ok()?,
            length: self.length,
            seconds: self.seconds,
            point: self.point,
            points: self.points.clone(),
            struck: self.struck,
            fired: self.fired,
            gathered: self.gathered.clone(),
            regenerated: self.regenerated,
            target: self.target,
            last: self.last,
            level: self.level,
            factor: self.factor,
        })
    }

    fn again(saved: SavedPlaying, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            style: saved.style,
            node: AnimationNodeIndex::new(usize::try_from(saved.node).ok()?),
            length: saved.length,
            seconds: saved.seconds,
            point: saved.point,
            points: saved.points,
            struck: saved.struck,
            fired: saved.fired,
            gathered: saved
                .gathered
                .into_iter()
                .filter(|&entity| entity != Entity::PLACEHOLDER)
                .collect(),
            regenerated: saved.regenerated,
            target: saved.target,
            last: crate::names::found(saved.last),
            level: saved.level,
            factor: saved.factor,
            resume: true,
            clip: None,
            graph: AssetId::default(),
            played: 0.0,
            figures: Vec::new(),
            acted: None,
            stance: None,
            lost: false,
            blend: 0.0,
        })
    }
}

impl Playing {
    /// An art's action of no clip at `target`, for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn stand_in(target: Entity) -> Self {
        Self {
            style: Style::Attacke,
            node: AnimationNodeIndex::new(0),
            length: 1.0,
            seconds: 1.0,
            point: Vec3::ZERO,
            points: Vec::new(),
            struck: 0,
            fired: 0,
            gathered: Vec::new(),
            regenerated: false,
            target,
            last: None,
            level: 1,
            factor: 1.0,
            resume: false,
            clip: None,
            graph: AssetId::default(),
            played: 0.0,
            figures: Vec::new(),
            acted: None,
            stance: None,
            lost: false,
            blend: 0.0,
        }
    }

    /// Its target.
    pub fn target(&self) -> Entity {
        self.target
    }

    /// Whether this action is a spell's cast (action 4) rather than a weapon art.
    pub(crate) fn is_cast(&self) -> bool {
        matches!(self.style, Style::Cast(_))
    }

    /// Sets the art's style, for other modules' tests.
    #[cfg(test)]
    pub(crate) fn set_style(&mut self, style: Style) {
        self.style = style;
    }

    /// Whether an attack ordered while it plays is taken at this tick: at the second tick after
    /// its last act (`arts::click_taken`; docs/re/arts.md, "The click after the act", #4203).
    pub(crate) fn lets_go(&self) -> bool {
        arts::click_taken(self.acted)
    }

    /// Whether its maker, making `art`, holds `+0x200` bit `0x10` now: an art's by
    /// [`arts::holds_bit`], a spell's from its cast's start to its act (`0x51D3CD`–`0x51D3E9`;
    /// docs/re/arts.md, "A click during the cast"; **estimate**: the original's clears it within a
    /// tick or two of the act, at a place not read).
    pub(crate) fn holds_bit(&self, art: u16) -> bool {
        match self.style {
            Style::Cast(_) => self.struck == 0,
            _ => arts::holds_bit(art, self.struck),
        }
    }

    /// Its clip, none for a loaded save's art until its clip plays again.
    pub(crate) fn clip(&self) -> Option<&Handle<AnimationClip>> {
        self.clip.as_ref()
    }

    /// Its last act made: the ticks after it counted from here on.
    fn act(&mut self) {
        self.acted.get_or_insert(0);
    }

    /// A spell's one act (`0x522480`): its hit counted, and the ticks after it counted from here
    /// on, so that an attack ordered meanwhile is taken at the second ([`Playing::lets_go`]), as
    /// the cast's `+0x200` bit `0x10` clears within a tick or two of the act (docs/re/arts.md, "A
    /// click during the cast", #5393).
    fn spell_acts(&mut self) {
        self.struck = 1;
        self.act();
    }

    /// Whether its first clip has blended in, `done` of its clip played: until then each later
    /// run of a weapon art's executor returns at once, so that its act comes at the first run
    /// after the blend however early its point lies (its maker's `+0x241`, the slot blending in,
    /// which the animation step clears at the blend's end; the eight executors' tests from
    /// `0x4FF2D2` to `0x5194EF`; docs/re/arts.md, "The wait for the clip's blend", #4259).
    /// Once blended it waits no more, a later clip of it included
    /// (docs/decisions/arts.md, "A later clip's blend not waited for").
    fn blended(&mut self, done: f32) -> bool {
        if done * self.seconds >= self.blend {
            self.blend = 0.0;
        }
        self.blend <= 0.0
    }

    /// The rate its clip plays at, its length over its seconds (the original's `+0x3E6` over 100).
    fn rate(&self) -> f32 {
        self.length / self.seconds.max(f32::EPSILON)
    }

    /// An art's action of no clip at `target` that has acted, for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn acted_at(target: Entity) -> Self {
        Self {
            acted: Some(0),
            ..Self::stand_in(target)
        }
    }

    /// An art's action of no clip at `target` that acted two ticks ago, a click after it taken
    /// ([`Playing::lets_go`]), for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn letting_go_at(target: Entity) -> Self {
        Self {
            acted: Some(2),
            ..Self::stand_in(target)
        }
    }

    /// An `Attacke` of no clip at `target` that found its target gone ([`Playing::lost`]), for the
    /// other modules' tests.
    #[cfg(test)]
    pub(crate) fn lost_at(target: Entity) -> Self {
        Self {
            stance: Some(1),
            lost: true,
            ..Self::acted_at(target)
        }
    }

    /// Whether a running combo's next step comes at this frame, its art `art`, its clip on
    /// `player` (`opensacred_rules::combos::next_step_due`): after its act (a cast's once it
    /// acted), where little of its clip is left or its stance plays; a clip gone has none left.
    /// An `Attacke` that lost its target gives none ([`Playing::lost`]).
    pub(crate) fn next_step_due(&self, art: u16, player: Option<&AnimationPlayer>) -> bool {
        if self.lost {
            return false;
        }
        let left = player
            .and_then(|player| self.done(player))
            .map_or(0.0, |done| (1.0 - done).max(0.0));
        let cast = matches!(self.style, Style::Cast(_));
        let acted = self.acted.is_some() || (cast && self.struck > 0);
        opensacred_rules::combos::next_step_due(
            acted,
            left,
            art,
            self.stance.is_some(),
            cast.then_some(left * self.seconds),
        )
    }

    /// The share of its clip played on `player`, none where the clip is gone.
    pub fn done(&self, player: &AnimationPlayer) -> Option<f32> {
        player
            .animation(self.node)
            .map(|active| active.seek_time() / self.length.max(f32::EPSILON))
    }
}

/// The hero's making of its arts, which the combos' steps follow (`combos`).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Made;

/// Ends the art that `hero` makes: its order and its action taken away, the stance or the clip
/// that plays left as it is.
pub(crate) fn end_art(commands: &mut Commands, hero: Entity) {
    commands
        .entity(hero)
        .remove::<(Making, Playing, OnTheWay)>();
}

/// The hero's art or its order taken by a walk or an attack, the original's AI state fallen back
/// to 0, at which a running combo ends (`combos`, `0x542C6A`; docs/re/arts.md, "A combo's run"); a
/// combo's next step takes it away.
#[derive(Component)]
pub(crate) struct Cut;

/// The hero's order to make an art that its launch test refused at its first run (`0x51D840`), at
/// which a running combo gives its next step (`combos`, `0x4FD488`–`0x4FD4AB`, `0x51D6C9`;
/// docs/re/arts.md, "A step's ends"); a combo's next step takes it away.
#[derive(Component)]
pub(crate) struct Refused;

/// Ends the order that `hero` was given as [`end_art`] does, refused by its launch test
/// ([`Refused`]).
pub(crate) fn refuse_art(commands: &mut Commands, hero: Entity) {
    commands
        .entity(hero)
        .remove::<(Making, Playing, OnTheWay)>()
        .insert(Refused);
}

/// The hero's order that ended with the combos' runner's call, at which a running combo gives
/// its next step (`combos`; docs/re/arts.md, "A step's ends"): at once for the multi-shot and a
/// special arrow with no bow or crossbow in hand (`0x50C773`, `0x50C7AF`), at the end of the shot
/// it handed over for a shot (`attack`, `0x4FDAC8`); a combo's next step takes it away.
#[derive(Component)]
pub(crate) struct Called;

/// Ends the order that `hero` was given as [`end_art`] does, with the combos' runner's call
/// ([`Called`]).
pub(crate) fn call_runner(commands: &mut Commands, hero: Entity) {
    commands
        .entity(hero)
        .remove::<(Making, Playing, OnTheWay)>()
        .insert(Called);
}

/// Ends the art that `hero` makes as [`end_art`] does, taken by a walk or an attack ([`Cut`]).
pub(crate) fn cut_art(commands: &mut Commands, hero: Entity) {
    commands
        .entity(hero)
        .remove::<(Making, Playing, OnTheWay)>()
        .insert(Cut);
}

/// The dice of the hero's arts (the `Hardhit` of an attack's clip at random).
#[derive(Resource)]
struct Dice(Rng);

/// A new order to make an art is taken anew from where the hero stands ([`OnTheWay`]).
fn ordered(made: On<Insert<Making>>, mut commands: Commands) {
    commands.entity(made.entity).remove::<OnTheWay>();
}

/// The hero's making of its arts.
pub struct MakingPlugin;

impl Plugin for MakingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selected>()
            .add_message::<crate::events::Made>()
            .insert_resource(Dice(crate::seed::dice(2)))
            .add_systems(
                Update,
                (
                    aim.in_set(Control)
                        .in_set(crate::frame::OnWorld)
                        .before(hero::steer),
                    make.in_set(Made)
                        .after(hero::steer)
                        .before(hero::take_orders),
                    blades.after(make),
                    leap.after(make),
                    spin.after(make),
                )
                    .in_set(Unpaused)
                    .in_set(Step::HeroMove),
            )
            .add_systems(Update, knock.in_set(Unpaused).in_set(Step::HeroMove))
            .add_observer(held)
            .add_observer(ordered);
    }
}

#[cfg(test)]
mod tests;
