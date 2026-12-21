//! The hero: a converted model (`opensacred-convert models`) that stands on the ground and runs or
//! walks where the left mouse button points, as in the original, playing its idle, walk and run
//! clips. It walks while Shift is held and runs otherwise, as the original's does ([`pace`]). At
//! health 0 it falls, lies and rises again ([`fall`]), and the camera follows it ([`follow`]).

use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use bevy::animation::RepeatAnimation;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::frame::{Control, Step, Unpaused};
use crate::game::AppState;
use crate::npcs::Dies;
use crate::sectors::Streamer;
use crate::terrain::{Floored, Heights, LANDING_REACH, Landing, Level};
use crate::{iso, models, paths, shadows};

/// How close to its target the hero stops.
pub(crate) const ARRIVED: f32 = 4.0;
/// The blend between the idle and the run clips (docs/decisions/motions.md, "Gaits' and
/// stances' clips blended over 0.15 s").
const BLEND: Duration = Duration::from_millis(150);

/// How the hero moves when it moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Gait {
    Walk,
    #[default]
    Run,
}

/// The balance variable `GameSpeed` (`Balance.bin`, 1.25, docs/02 §6.3): the original scales
/// every creature's speed and every clip's rate by it (`0x4F75F0`, `0x413610`, #72), so that
/// the clips play a quarter faster than they were made and the steps still match the ground.
#[derive(Resource, Clone, Copy)]
pub struct GameSpeed(pub f32);

impl Default for GameSpeed {
    fn default() -> Self {
        Self(1.0)
    }
}

impl GameSpeed {
    /// Reads `GameSpeed` from `tables/balance.ron`.
    pub fn read(tables: &crate::tables::Tables) -> anyhow::Result<Self> {
        let path = tables.path(opensacred_data::tables::BALANCE);
        let speed = tables
            .balance()?
            .f32("GameSpeed")
            .ok_or_else(|| anyhow::anyhow!("no GameSpeed in {}", path.display()))?;
        anyhow::ensure!(
            speed.is_finite() && speed > 0.0,
            "GameSpeed {speed} in {}",
            path.display()
        );
        Ok(Self(speed))
    }
}

/// The clip of an art's action by its name (`making`, #509): its style, the model's clip of the
/// slot that the class's executor plays for what the hero holds, none for one of its attacks'
/// clips; the hit points of the clip and its rate as a factor of the attack's clip speed.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtClipName {
    pub style: opensacred_rules::arts::Style,
    pub clip: Option<String>,
    pub points: Vec<f32>,
    pub rate: f32,
    /// Whether it plays at its rate itself, not times the attack's clip speed (the kicks').
    pub fixed: bool,
    /// Whether it plays at its rate times the casts' rate (`opensacred_rules::arts::cast_rate`;
    /// the spells' and the Dwarf's guns').
    pub cast: bool,
    /// Whether its strikes' factors are halved, the hero holding two weapons (`0x4EA3F0`).
    pub halved: bool,
    /// The blend its executor gives the player (`opensacred_rules::arts::ArtAction`).
    pub blend: f32,
}

/// An art's action's clip in the hero's graph: its node and clip, none for one of its attacks'.
#[derive(Clone, Debug)]
pub struct ArtNode {
    pub style: opensacred_rules::arts::Style,
    pub node: Option<AnimationNodeIndex>,
    pub clip: Option<Handle<AnimationClip>>,
    pub points: Vec<f32>,
    pub rate: f32,
    pub fixed: bool,
    pub cast: bool,
    pub halved: bool,
    pub blend: f32,
}

/// A strike's clip in the hero's graph: its node, its clip and the fractions at which it hits.
pub type Strike = (AnimationNodeIndex, Handle<AnimationClip>, [f32; 2]);

/// Which model and clips to show, relative to the asset directory.
#[derive(Resource)]
pub struct Hero {
    /// World units a second when walking and when running: the creature's speed pair in
    /// `Creature.pak` (70 and 180 for the heroes but two) times its pace's factor ([`Self::pace`])
    /// times [`GameSpeed`] (`0x4F75F0`, #72, #599; **hypothesis**: the unit of a second).
    pub speeds: [f32; 2],
    /// The factor of its walk and run speeds and of their clips' rate, its pace's
    /// (`opensacred_rules::fight::Combat::pace_factor`): 1.32 for the Seraphim with her blade.
    pub pace: f32,
    pub model: String,
    pub idle: String,
    pub walk: String,
    pub run: String,
    /// The model's fight stance for what it holds, if it has one (`motions::Slots::stance`).
    pub stance: Option<String>,
    /// The model's attack clips for what it holds (`motions::Slots::attacks`) and the fractions
    /// of each at which it hits (`attack`).
    pub attacks: Vec<(String, [f32; 2])>,
    /// The model's shots of the bolts, the railgun's and the BFG's, and their hits' fractions
    /// (`forms::Clips::bolts`, #1371).
    pub bolts: [Option<(String, [f32; 2])>; 2],
    /// The clips of its arts' actions for what it holds (`making`, #509).
    pub arts: Vec<ArtClipName>,
    /// The items in its hands, its template's (`npcs::Npcs::hero_gear`, #488), and their
    /// equipment once loading.
    pub held: Vec<crate::npcs::Held>,
    /// The items it wears in the equipment window's slots (#1307), which take off those of
    /// [`Self::held`] worn in the same slots: the classes' defaults (`0x556A30`).
    wears: Vec<crate::npcs::Held>,
    /// Whether its form shows none of its items (`forms::Form::armed`).
    bare: bool,
    equipment: Option<crate::npcs::Equipment>,
    /// Its attack, defence, damage and resistances, by its type's record (`fight::combat`).
    pub combat: Option<crate::fight::Combat>,
    /// Its health, full, and its regeneration, by its type's record (`fight::hero_health_held`).
    pub vitals: Option<(
        crate::fight::Health,
        crate::fight::Regenerates,
        crate::fight::Base,
        crate::fight::Holding,
    )>,
    /// The model's dying clips by their slots (`npcs::dying_names`).
    pub dying: Vec<(u16, String)>,
    /// The model's pick-up, the slot 172, if it has one (`pickup`, #1219).
    pub pickup: Option<String>,
    /// The model's mount, ride and dismount (`forms::Clips::riding`, #2299).
    pub riding: [Option<String>; 3],
    /// The rider's strike from the saddle (`forms::Clips::riding_attack`, #2302).
    pub riding_attack: Option<(String, [f32; 2])>,
    /// The knocked-down hero's fall (`forms::Clips::knocked`, #2311).
    pub knocked: Option<String>,
    /// Its defending clip under Shift (`forms::Clips::defend`, #3392).
    pub defend: Option<String>,
    /// Its hit clip, the slot 175, laid over the clip in play as a blow strikes it
    /// (`forms::Clips::hit`, `hit_clips`, #3637).
    pub hit: Option<String>,
    /// The Daemon's clips in the form of 1094 (`forms::Clips::soaring`, #3887).
    pub soaring: Option<crate::forms::Soaring>,
    pub position: Vec3,
    /// The floor it starts on at [`Self::position`], where the start script's `StartPosition`
    /// names one (45, `0x491B30`: the Vampiress's 2, #1017), and on which it rises before the
    /// scripts give it a home; else it lands as on any cell.
    pub floor: Option<u8>,
    /// Where to go first, if anywhere.
    pub target: Option<Vec3>,
    pub gait: Gait,
    /// Whether it walks as though Shift were held ([`pace`]): the console's `gait walk` and
    /// `--walking`.
    pub walking: bool,
    /// Its size by its type and what it holds, of which and a creature's their reach is the
    /// mean (`opensacred_rules::minds::size`, `0x4DBC60`, #642).
    pub size: u32,
    /// Its type, the class's (`game::Class::creature`): whose voice it speaks with (`voices`).
    pub creature: u32,
    /// What it holds, for its weapons' sounds (`sfx`).
    pub armed: crate::sfx::Armed,
    /// The item in its hand that its hurled blades strike with (`making::Blade`).
    pub blade: Option<crate::making::Blade>,
    gltf: Option<Handle<Gltf>>,
    spawned: bool,
    /// Whether [`spawn`] gives the body that stands its new model rather than a body of its own
    /// (`forms`).
    worn: bool,
    /// Whether the form it puts on keeps its model, its clips and its items alone changing
    /// (`arsenal`): the body keeps its scene, which spawns no anew.
    kept: bool,
}

impl Hero {
    pub fn new(model: String, [idle, walk, run]: [String; 3], position: Vec3) -> Self {
        Self {
            speeds: [70.0, 180.0],
            pace: 1.0,
            model,
            idle,
            walk,
            run,
            stance: None,
            attacks: Vec::new(),
            bolts: [None, None],
            arts: Vec::new(),
            held: Vec::new(),
            wears: Vec::new(),
            bare: false,
            equipment: None,
            combat: None,
            vitals: None,
            dying: Vec::new(),
            pickup: None,
            riding: [None, None, None],
            riding_attack: None,
            knocked: None,
            defend: None,
            hit: None,
            soaring: None,
            position,
            floor: None,
            target: None,
            gait: Gait::Run,
            walking: false,
            size: opensacred_rules::minds::SIZE,
            creature: 1,
            armed: crate::sfx::Armed::default(),
            blade: None,
            gltf: None,
            spawned: false,
            worn: false,
            kept: false,
        }
    }

    /// Puts on `form` (`forms`): its type, size, model and clips, which [`spawn`] gives the
    /// hero's body in place of its own, and what it holds again on the new model where the form
    /// shows it.
    pub fn wear(&mut self, form: &crate::forms::Form, assets: &AssetServer) {
        self.kept = self.model == form.model;
        self.creature = form.creature;
        self.size = form.size;
        self.model.clone_from(&form.model);
        [self.idle, self.walk, self.run] = form.clips.moving.clone();
        self.stance.clone_from(&form.clips.stance);
        self.attacks.clone_from(&form.clips.attacks);
        self.bolts.clone_from(&form.clips.bolts);
        self.arts.clone_from(&form.clips.arts);
        self.dying.clone_from(&form.clips.dying);
        self.pickup.clone_from(&form.clips.pickup);
        self.riding.clone_from(&form.clips.riding);
        self.riding_attack.clone_from(&form.clips.riding_attack);
        self.knocked.clone_from(&form.clips.knocked);
        self.defend.clone_from(&form.clips.defend);
        self.hit.clone_from(&form.clips.hit);
        self.soaring.clone_from(&form.clips.soaring);
        self.gltf = Some(assets.load(self.model.clone()));
        self.bare = !form.armed;
        self.equipment = self.equip(assets);
        self.spawned = false;
        self.worn = true;
    }

    /// Puts on `wears`, the items worn in the equipment window's slots, in its own form, its
    /// model and its clips kept (#1307): their models on it, those of its template's items in
    /// their slots taken off, and given back as the slots empty (`0x556A30`).
    pub fn dress(&mut self, wears: Vec<crate::npcs::Held>, assets: &AssetServer) {
        self.wears = wears;
        self.equipment = self.equip(assets);
        // A body standing takes its items anew ([`spawn`]); one still to come takes them as it
        // comes.
        if self.spawned {
            self.kept = true;
            self.spawned = false;
            self.worn = true;
        }
    }

    /// What it shows: the items of [`Self::held`] but those worn in a slot that one of
    /// [`Self::wears`] takes, and those; none where its form shows none.
    fn shown(&self) -> Vec<crate::npcs::Held> {
        if self.bare {
            return Vec::new();
        }
        let taken = |slot: Option<u8>| {
            slot.is_some_and(|slot| self.wears.iter().any(|worn| worn.slot() == Some(slot)))
        };
        self.held
            .iter()
            .filter(|held| !taken(held.slot()))
            .chain(&self.wears)
            .cloned()
            .collect()
    }

    /// The equipment of what it shows ([`Self::shown`]), to attach once its body is ready.
    fn equip(&self, assets: &AssetServer) -> Option<crate::npcs::Equipment> {
        let shown = self.shown();
        (!shown.is_empty()).then(|| crate::npcs::equipment(assets, &shown))
    }

    fn speed(&self) -> f32 {
        match self.gait {
            Gait::Walk => self.speeds[0],
            Gait::Run => self.speeds[1],
        }
    }
}

/// Whether the hero is in place and animating, or in place where its model has no clips to play
/// ([`still`]): the screenshot waits for it.
#[derive(Resource, Default)]
pub struct Ready(pub bool);

/// The hero's size (`opensacred_rules::minds::size`), of which and a creature's their reach is
/// the mean (#642).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size(pub u32);

/// The loops of the stance that a stop plays (`0x54E6D0`): the largest float's in the original,
/// whose end lies so far on that an art's streak laid on it lasts 0 ms and shows nothing
/// (docs/re/effects.md, "The arts' streaks"); the largest count here, which no play reaches,
/// telling it from the queued stance and the gaits of 10,000 loops, played for ever.
pub const STOP_LOOPS: u32 = u32::MAX;

/// The root of the hero's model and where it goes.
#[derive(Component)]
pub struct Body {
    /// The order it takes at the next tick of the world, where to go, on what level and whether
    /// backwards (`0x60F130`, #640).
    order: Option<(Vec3, Option<Level>, bool)>,
    target: Option<Vec3>,
    /// The level the target lies on, when a click chose one (`0x617030`, docs/re/movement.md,
    /// "The cursor's point"): the way ends on it.
    onto: Option<Level>,
    /// Where it walks: the ground or a building's inside layer.
    level: Level,
    /// Whether it came onto the stairs it stands on by climbing: it climbs again only from a
    /// stair it stepped onto from off the stairs (the client's flag `0x100`, `0x5FCCB0`).
    climbed: bool,
    /// The clip playing: standing, walking or running.
    moving: Option<Gait>,
    /// The gait of its last step, kept as it stands, `None` before its first: the gait its
    /// followers take (`crate::followers`; `+0x1F8`, which Shift sets as a walk starts and at
    /// each search again, `0x4F5193`, `0x4F6155`).
    gait: Option<Gait>,
    /// Arrived where it went, the ticks of the world it still runs in place, its moving action
    /// left only at the second tick after (#640).
    stopping: Option<u8>,
    /// Put somewhere whose ground had not come in: it stands on its level once it has.
    unplaced: bool,
    /// The cell a command put it on, where it lands once the sectors about it are in, and how
    /// ([`land`]).
    landing: Option<((i32, i32), Arrival)>,
    /// The cell a command stood it on at a floor it named: it keeps that level while it stays
    /// on the cell, whatever the cell's mass, entrance or exit would make of it ([`run`]).
    pinned: Option<(i32, i32)>,
    /// Its leg toward its target and its course there, found as it took its order and at the
    /// leg's end short of its target, and again as it moves (`paths::Planned`, `0x4F7710`,
    /// `0x4FABE0`, `0x4F4770`).
    course: Option<paths::Planned<Floored>>,
    /// Whether it walks backwards where it goes, facing away from its way and its gait's clip
    /// played backwards: an art's step back from a target too near (`+0x200` bit `0x800`,
    /// `0x5958DE`–`0x5958F4`, `0x59579D`–`0x5958DC`; docs/re/movement.md, "The walk backwards").
    backwards: bool,
    /// Whether its gait's clip plays backwards.
    reversed: bool,
    /// Whether a stop ([`Self::halt`]) waits for its stance to play as the stop's, of
    /// [`STOP_LOOPS`] ([`run`]).
    halted: bool,
    /// Whether it was put where it stands rather than stepping there, by the engine's teleport
    /// ([`Self::put`]) or into another building, layer or floor, its next step then tested
    /// ([`run`]; the walker's flag `+0x14` `0x40000000`, docs/re/movement.md, "The first step
    /// after a placement").
    just_placed: bool,
    /// How many times it was put somewhere rather than walked there ([`Self::teleport`]), which
    /// tells a step from a placement.
    placed: u32,
    /// How many times the engine's teleport put it (`sdk_ENGINE_TP`, `0x54D9D0`): a command's, a
    /// script's `Teleport` or its rise ([`Self::put`]), each of which carries its followers
    /// (`followers::keep`).
    engine_puts: u32,
}

/// A hero that flies, for a test (the command `fly`, #526): it goes straight where it is sent,
/// through walls and buildings and over water, on the ground's level, and goes nowhere else on its
/// own, through no door and up no stair ([`run`]).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flies;

/// How a hero that a command put on a cell lands there ([`land`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Arrival {
    /// Where it can stand and walk on (`sector`, #458): on the cell, on the ground or in a room
    /// of a building's floor, else on the cell of the ground nearest it.
    Nearest,
    /// On the cell itself (`cell`, #522): on the ground, where the original's rule for a hero
    /// on a building's mass then takes it onto floor 1 (`Heights::level_of`), or on the floor
    /// it names, 0 the ground even within a building's walls.
    On(Option<u8>),
}

impl Body {
    /// A body standing on the ground with no order, for the tests.
    #[cfg(test)]
    pub(crate) fn standing() -> Self {
        Body {
            order: None,
            target: None,
            onto: None,
            level: None,
            climbed: false,
            moving: None,
            gait: None,
            stopping: None,
            unplaced: false,
            landing: None,
            pinned: None,
            course: None,
            backwards: false,
            reversed: false,
            halted: false,
            just_placed: false,
            placed: 0,
            engine_puts: 0,
        }
    }

    /// A body standing on `level` with no order, for the tests.
    #[cfg(test)]
    pub(crate) fn standing_on(level: Level) -> Self {
        Body {
            level,
            ..Self::standing()
        }
    }

    /// A body standing where its last step at `gait` took it, for the tests.
    #[cfg(test)]
    pub(crate) fn stood_after(gait: Gait) -> Self {
        Body {
            gait: Some(gait),
            ..Self::standing()
        }
    }

    /// A body arrived where it walked, its walk's clip playing on through its stopping ticks, for
    /// the tests.
    #[cfg(test)]
    pub(crate) fn arrived() -> Self {
        Body {
            moving: Some(Gait::Walk),
            stopping: Some(STOPS),
            ..Self::standing()
        }
    }

    pub fn moving(&self) -> Option<Gait> {
        self.moving
    }

    /// The gait of its last step, kept as it stands, `None` before its first.
    pub fn gait(&self) -> Option<Gait> {
        self.gait
    }

    pub fn level(&self) -> Level {
        self.level
    }

    /// How many times it was put somewhere rather than walked there ([`Self::teleport`]).
    pub fn placed(&self) -> u32 {
        self.placed
    }

    /// How many times the engine's teleport put it, which carries its followers.
    pub fn engine_puts(&self) -> u32 {
        self.engine_puts
    }

    /// Lands it at once where a command put it, for a test.
    #[cfg(test)]
    pub(crate) fn landed(&mut self) {
        self.landing = None;
    }

    /// Where it goes, if anywhere.
    pub fn target(&self) -> Option<Vec3> {
        self.target
    }

    /// Whether it has an order still to take at the next tick of the world.
    pub fn ordered(&self) -> bool {
        self.order.is_some()
    }

    /// The level of where it goes, when a click chose one.
    pub fn onto(&self) -> Option<Level> {
        self.onto
    }

    /// Orders it to `target`, on whatever level the way reaches it, from the next tick of the
    /// world on ([`take_orders`]).
    pub fn send(&mut self, target: Vec3) {
        self.order = Some((target, None, false));
    }

    /// Orders it to `target` on `level`, from the next tick of the world on.
    pub fn send_onto(&mut self, target: Vec3, level: Level) {
        self.order = Some((target, Some(level), false));
    }

    /// Orders it to `target`, on `level` where one is given ([`Body::send_onto`]), else on
    /// whatever level the way reaches it ([`Body::send`]).
    pub fn send_to(&mut self, target: Vec3, level: Option<Level>) {
        self.order = Some((target, level, false));
    }

    /// Orders it to `target` as [`Body::send_to`], walking backwards ([`Body::backwards`]).
    pub fn send_back_to(&mut self, target: Vec3, level: Option<Level>) {
        self.order = Some((target, level, true));
    }

    /// Whether it walks backwards where it goes.
    pub fn backwards(&self) -> bool {
        self.backwards
    }

    /// Its course found again from where it stands at its next step, where it heads for a leg
    /// short of its target: a queue's walk sets its target again at each tick of the world while
    /// it moves, which its moving action takes for a new one and searches again (`0x59A885`,
    /// `0x4F5EFF`; docs/re/movement.md, "Searching again"), so that the leg moves on with it.
    pub fn steer(&mut self) {
        if self
            .course
            .as_ref()
            .is_some_and(|planned| Some(planned.leg) != self.target)
        {
            self.course = None;
        }
    }

    /// Stops it where it stands, with any order it has yet to take.
    pub fn stop(&mut self) {
        self.order = None;
        self.target = None;
        self.onto = None;
        self.stopping = None;
        self.course = None;
        self.backwards = false;
    }

    /// Stops it where it stands as the original's stop does (`0x54E6D0`), with any order it has
    /// yet to take, its stance then played as the stop's ([`STOP_LOOPS`]) until it next moves or
    /// plays another clip.
    pub fn halt(&mut self) {
        self.stop();
        self.halted = true;
    }

    /// It has arrived, or can go no farther: its clip goes on to the second tick after (#640).
    fn arrives(&mut self) {
        self.target = None;
        self.course = None;
        if self.moving.is_some() {
            self.stopping = Some(STOPS);
        }
    }

    /// Puts it at `position` on the ground, going nowhere, as the object manager's put
    /// (`0x5FCCB0`): it stands on the ground there as soon as the ground's sector is in, and its
    /// next step is tested only where that takes it into another building, layer or floor
    /// ([`run`]).
    pub fn teleport(&mut self, transform: &mut Transform, position: Vec3) {
        transform.translation = position;
        self.order = None;
        self.target = None;
        self.onto = None;
        self.stopping = None;
        self.course = None;
        self.level = None;
        self.climbed = false;
        self.unplaced = true;
        self.landing = None;
        self.pinned = None;
        self.backwards = false;
        self.placed = self.placed.wrapping_add(1);
    }

    /// Puts it at `position` by a command (`cell`, `sector`), a script's `Teleport` or its rise at
    /// its home, going nowhere: it lands on the cell there as `arrival` says once the sectors
    /// about it are in ([`land`]), and its next step is tested, as after the engine's teleport
    /// (`sdk_ENGINE_TP`, `0x54D9D0`).
    pub fn put(&mut self, transform: &mut Transform, position: Vec3, arrival: Arrival) {
        self.teleport(transform, position);
        self.engine_puts = self.engine_puts.wrapping_add(1);
        self.landing = Some((paths::cell_of(position.x, position.z), arrival));
        self.just_placed = true;
    }

    /// Whether its next step is tested as a placement's first ([`run`]), which a save keeps.
    pub(crate) fn just_placed(&self) -> bool {
        self.just_placed
    }

    /// Gives back whether its next step is tested as a placement's first, as a load does.
    pub(crate) fn set_just_placed(&mut self, placed: bool) {
        self.just_placed = placed;
    }

    /// Whether a command put it somewhere where it has not landed yet.
    pub fn landing(&self) -> bool {
        self.landing.is_some()
    }

    /// Whether it arrives somewhere rather than walks there: a teleport, a command or its rise
    /// put it where it does not stand yet, and the sectors in view about it come in at once, the
    /// whole 3 × 3 under the fixed step (`sectors::stream`, #1650).
    pub fn arriving(&self) -> bool {
        self.unplaced || self.landing.is_some()
    }
}

/// The animation graph of the hero's clips, given to the model's player once it exists.
#[derive(Resource)]
pub struct Clips {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    /// The fight stance, where the model has one.
    stance: Option<AnimationNodeIndex>,
    /// The walk and the run clips and their nodes.
    moving: [(Handle<AnimationClip>, AnimationNodeIndex); 2],
    /// The attack clips' nodes, the clips and the fractions at which they hit.
    pub attacks: Vec<Strike>,
    /// The bolts' shots' nodes, clips and fractions, the railgun's and the BFG's (#1371).
    pub bolts: [Option<Strike>; 2],
    /// The arts' actions' clips (`making`, #509).
    pub arts: Vec<ArtNode>,
    /// The dying clips' nodes by their slots.
    dying: Vec<(u16, AnimationNodeIndex)>,
    /// The pick-up's node and clip, where the model has one (`pickup`, #1219).
    pub pickup: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The rider's mount's, ride's and dismount's nodes and clips, where the model has them
    /// (`riding`, #2299).
    pub riding: [Option<(AnimationNodeIndex, Handle<AnimationClip>)>; 3],
    /// The rider's strike from the saddle's node, clip and fractions (#2302).
    pub riding_attack: Option<Strike>,
    /// The knocked-down hero's fall's node and clip (#2311).
    pub knocked: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The defending clip's node and clip under Shift, where the model has one (#3392).
    pub defend: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The hit clip's nodes and clip, laid over the clip in play (`hit_clips`, #3637).
    pub(crate) hit: Option<crate::hit_clips::HitNodes>,
    /// The Daemon's clips in the form of 1094, where the model has them (#3887).
    pub soaring: Option<Soaring>,
    /// The clip that an art played as the clips were made anew for the same model, where they
    /// lack it, so that the art plays it on to its end (1013's throw takes the weapon out of the
    /// hands, #4203).
    carried: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The entity of the model's animation player.
    pub player: Option<Entity>,
}

impl Clips {
    /// Clips of no graph and no clip, their idle, walk and run at the nodes 0 to 2, played by
    /// `player`, for the tests, which give them the clips they play.
    #[cfg(test)]
    pub(crate) fn played_by(player: Entity) -> Self {
        let node = AnimationNodeIndex::new;
        Self {
            graph: Handle::default(),
            idle: node(0),
            stance: None,
            moving: [(Handle::default(), node(1)), (Handle::default(), node(2))],
            attacks: Vec::new(),
            bolts: [None, None],
            arts: Vec::new(),
            dying: Vec::new(),
            pickup: None,
            riding: [None, None, None],
            riding_attack: None,
            knocked: None,
            defend: None,
            hit: None,
            soaring: None,
            carried: None,
            player: Some(player),
        }
    }

    /// The entity of the model's animation player, its animation graph, and the hit clip's nodes
    /// laid over the clip in play (`hit_clips`); none where the model lacks the clip or has no
    /// player yet.
    pub(crate) fn hit_layer(
        &mut self,
    ) -> Option<(
        Entity,
        Handle<AnimationGraph>,
        &mut crate::hit_clips::HitNodes,
    )> {
        Some((self.player?, self.graph.clone(), self.hit.as_mut()?))
    }

    /// The idle clip's node.
    pub fn idle(&self) -> AnimationNodeIndex {
        self.idle
    }

    /// Its graph, which a new model or new clips make anew ([`spawn`]).
    pub fn graph_id(&self) -> AssetId<AnimationGraph> {
        self.graph.id()
    }

    /// The node of `clip` among the clips that an art plays ([`Self::played`]), none where it
    /// has no such clip.
    pub fn node_of(&self, clip: &Handle<AnimationClip>) -> Option<AnimationNodeIndex> {
        self.played()
            .find(|(_, of)| *of == clip)
            .map(|(node, _)| node)
    }

    /// The clip at `node` among the clips that an art plays ([`Self::played`]).
    pub fn clip_at(&self, node: AnimationNodeIndex) -> Option<&Handle<AnimationClip>> {
        self.played()
            .find(|&(at, _)| at == node)
            .map(|(_, clip)| clip)
    }

    /// The clips that an art plays (`making`) and their nodes: the arts', the attacks', the walk's
    /// and the run's, the rider's, the Daemon's form's and the one carried over from the clips
    /// before.
    fn played(&self) -> impl Iterator<Item = (AnimationNodeIndex, &Handle<AnimationClip>)> {
        let arts = self
            .arts
            .iter()
            .filter_map(|art| Some((art.node?, art.clip.as_ref()?)));
        let attacks = self
            .attacks
            .iter()
            .chain(&self.riding_attack)
            .chain(self.soaring.as_ref().map(|form| &form.strike))
            .map(|(node, clip, _)| (*node, clip));
        let others = self
            .moving
            .iter()
            .map(|(clip, node)| (*node, clip))
            .chain(
                self.riding
                    .iter()
                    .flatten()
                    .map(|(node, clip)| (*node, clip)),
            )
            .chain(
                self.soaring
                    .as_ref()
                    .map(|form| (form.moving.0, &form.moving.1)),
            )
            .chain(self.carried.iter().map(|(node, clip)| (*node, clip)));
        arts.chain(attacks).chain(others)
    }

    pub fn of(&self, gait: Gait) -> &(Handle<AnimationClip>, AnimationNodeIndex) {
        match gait {
            Gait::Walk => &self.moving[0],
            Gait::Run => &self.moving[1],
        }
    }

    /// The clip of the hero moving at a gait, or standing: in its stance while `fight`, where
    /// its model has one, else idle; riding, its ride whatever its horse does; `soaring`, in the
    /// Daemon's form of 1094, her form's clips, the same in a fight or not (`0x5467A0`, #3887).
    fn node(
        &self,
        moving: Option<Gait>,
        fight: bool,
        (riding, soaring): (bool, bool),
    ) -> AnimationNodeIndex {
        if riding && let Some((node, _)) = &self.riding[1] {
            return *node;
        }
        if let Some(form) = self.soaring.as_ref().filter(|_| soaring) {
            return if moving.is_some() {
                form.moving.0
            } else {
                form.stand
            };
        }
        match (moving, self.stance) {
            (Some(gait), _) => self.of(gait).1,
            (None, Some(stance)) if fight => stance,
            (None, _) => self.idle,
        }
    }

    /// The clip the hero stands in, as [`run`] plays it: its stance while the last look found a
    /// hostile near ([`in_fight`]), else idle; riding, its ride; in the Daemon's form, her form's
    /// standing clip.
    pub(crate) fn standing(
        &self,
        nearest: &crate::crowd::Nearest,
        holding: Option<&crate::fight::Holding>,
        (riding, effects): (bool, Option<&crate::effects::Effects>),
    ) -> AnimationNodeIndex {
        self.node(None, in_fight(nearest, holding), (riding, soaring(effects)))
    }

    /// The Daemon's form's standing clip's node, where the model has her form's clips (#3887).
    pub fn soaring_stand(&self) -> Option<AnimationNodeIndex> {
        self.soaring.as_ref().map(|form| form.stand)
    }

    /// The moving clip at `gait` and its node as [`Clips::node`] plays them on foot: the
    /// Daemon's form's while `soaring`, where the model has her form's clips, with its name, by
    /// which her steps take its motion's moments (`sound::step`, #3928); else the walk's or the
    /// run's, whose names the footsteps hold.
    pub fn moving(
        &self,
        gait: Gait,
        soaring: bool,
    ) -> (&Handle<AnimationClip>, AnimationNodeIndex, Option<&str>) {
        match self.soaring.as_ref().filter(|_| soaring) {
            Some(form) => (&form.moving.1, form.moving.0, Some(&form.moving_name)),
            None => {
                let (clip, node) = self.of(gait);
                (clip, *node, None)
            }
        }
    }

    /// The hero's running clip, its form's moving clip while `soaring`, which the Daemon's
    /// charge 1091 plays (`0x5467A0(2)` at `0x51B68A`, #3887).
    pub fn running(&self, soaring: bool) -> (AnimationNodeIndex, Handle<AnimationClip>) {
        match self.soaring.as_ref().filter(|_| soaring) {
            Some(form) => (form.moving.0, form.moving.1.clone()),
            None => (self.moving[1].1, self.moving[1].0.clone()),
        }
    }
}

/// The Daemon's clips' nodes in the form of 1094 (`forms::Soaring`, #3887): standing, moving with
/// its clip and its name, and her strike.
pub struct Soaring {
    stand: AnimationNodeIndex,
    moving: (AnimationNodeIndex, Handle<AnimationClip>),
    moving_name: String,
    pub strike: Strike,
}

/// Whether the hero plays the Daemon's form's clips: an effect 50 lies in its list, whatever its
/// key and its seconds (`0x5469F2`).
pub fn soaring(effects: Option<&crate::effects::Effects>) -> bool {
    effects.is_some_and(|effects| effects.holds(opensacred_rules::arts::FORMED))
}

/// Whether the hero stands in its stance: the last look found a hostile within 350 units, 1,000
/// with a ranged weapon in hand (the client's bit `0x8000`, `0x547070`, #2914).
pub(crate) fn in_fight(
    nearest: &crate::crowd::Nearest,
    holding: Option<&crate::fight::Holding>,
) -> bool {
    let ranged = holding.is_some_and(|holding| holding.0.ranged);
    nearest.found && nearest.distance < opensacred_rules::fight::in_fight_within(ranged)
}

/// Whether the hero's stance's bit is set: by its look ([`in_fight`]), or by a shoo until its next
/// look, `shooed` (`0x4F2C8C`, `ai::Shoos`; docs/re/ai.md, "Children and jugglers").
pub(crate) fn in_stance(
    nearest: &crate::crowd::Nearest,
    holding: Option<&crate::fight::Holding>,
    shooed: bool,
) -> bool {
    shooed || in_fight(nearest, holding)
}

pub fn load(mut hero: ResMut<Hero>, assets: Res<AssetServer>) {
    hero.gltf = Some(assets.load(hero.model.clone()));
    hero.equipment = hero.equip(&assets);
}

/// Spawns the model once its glTF is loaded, or gives the body that stands a form's new model
/// (`Hero::wear`).
pub fn spawn(
    mut commands: Commands,
    mut hero: ResMut<Hero>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    bodies: Query<(Entity, Option<&crate::making::Playing>), With<Body>>,
    wielded: Query<
        (
            Entity,
            &crate::models::OrderedWith,
            Option<&crate::npcs::Piece>,
        ),
        crate::npcs::Carried,
    >,
    old: Option<Res<Clips>>,
) {
    if hero.spawned {
        return;
    }
    // A form's model goes on a frame after what the old one held is gone: the spawner would
    // put an item's instance back under a holder that the old model took away with it.
    if hero.worn && !hero.kept {
        let mut stripped = false;
        for (item, holder, _) in &wielded {
            if bodies.contains(holder.0) {
                commands.entity(item).despawn();
                stripped = true;
            }
        }
        if stripped {
            return;
        }
    }
    let Some(gltf) = hero.gltf.as_ref().and_then(|h| gltfs.get(h)) else {
        return;
    };
    hero.spawned = true;
    let Some(scene) = gltf.scenes.first().cloned() else {
        error!("{}: no scene", hero.model);
        return;
    };
    let clip = |name: &str| {
        let clip = gltf.named_animations.get(name).cloned();
        if clip.is_none() {
            error!("{}: no clip {name}", hero.model);
        }
        clip
    };
    if let (Some(idle), Some(walk), Some(run)) =
        (clip(&hero.idle), clip(&hero.walk), clip(&hero.run))
    {
        let stance = hero.stance.as_ref().and_then(|name| clip(name));
        let attacks: Vec<_> = hero
            .attacks
            .iter()
            .filter_map(|(name, fractions)| Some((clip(name)?, *fractions)))
            .collect();
        let (dying_slots, dying): (Vec<u16>, Vec<_>) = hero
            .dying
            .iter()
            .filter_map(|(slot, name)| Some((*slot, clip(name)?)))
            .unzip();
        let bolts = hero
            .bolts
            .clone()
            .map(|bolt| bolt.and_then(|(name, fractions)| Some((clip(&name)?, fractions))));
        let arts: Vec<_> = hero
            .arts
            .iter()
            .filter_map(|art| {
                let clip = match &art.clip {
                    Some(name) => Some(clip(name)?),
                    None => None,
                };
                Some((art, clip))
            })
            .collect();
        let mut clips = vec![idle, walk.clone(), run.clone()];
        let stances = usize::from(stance.is_some());
        clips.extend(stance);
        clips.extend(attacks.iter().map(|(clip, _)| clip.clone()));
        let strikes = attacks.len();
        clips.extend(dying);
        let dyings = clips.len() - 3 - stances - strikes;
        clips.extend(arts.iter().filter_map(|(_, clip)| clip.clone()));
        // The bolts' shots, then the pick-up.
        let first_bolt = clips.len();
        clips.extend(bolts.iter().flatten().map(|(clip, _)| clip.clone()));
        let pickup = hero.pickup.as_ref().and_then(|name| clip(name));
        let pickup_at = clips.len();
        clips.extend(pickup.clone());
        // The rider's mount, ride and dismount, after it (`riding`, #2299).
        let riding = hero
            .riding
            .clone()
            .map(|name| name.and_then(|name| clip(&name)));
        let mut riding_at = clips.len();
        clips.extend(riding.iter().flatten().cloned());
        // The rider's strike from the saddle, after them (#2302).
        let riding_attack = hero
            .riding_attack
            .clone()
            .and_then(|(name, fractions)| Some((clip(&name)?, fractions)));
        let riding_attack_at = clips.len();
        clips.extend(riding_attack.iter().map(|(clip, _)| clip.clone()));
        // The knocked-down fall, after it (#2311).
        let knocked = hero.knocked.clone().and_then(|name| clip(&name));
        let knocked_at = clips.len();
        clips.extend(knocked.iter().cloned());
        // The defending clip, after it (#3392).
        let defend = hero.defend.clone().and_then(|name| clip(&name));
        let defend_at = clips.len();
        clips.extend(defend.iter().cloned());
        // The hit clip, after it (#3637).
        let hit = hero.hit.clone().and_then(|name| clip(&name));
        let hit_at = clips.len();
        clips.extend(hit.iter().cloned());
        // The Daemon's form's clips, after it (#3887).
        let soaring = hero.soaring.clone().and_then(|form| {
            Some((
                clip(&form.stand)?,
                (clip(&form.moving)?, form.moving),
                clip(&form.strike.0)?,
                form.strike.1,
            ))
        });
        let soaring_at = clips.len();
        if let Some((stand, (moving, _), strike, _)) = &soaring {
            clips.extend([stand.clone(), moving.clone(), strike.clone()]);
        }
        // The clip an art plays, which the same model's new clips lack, after them (#4203).
        let carried = bodies
            .iter()
            .find_map(|(_, playing)| playing?.clip())
            .filter(|clip| hero.kept && hero.worn && !clips.contains(clip))
            .cloned();
        let carried_at = clips.len();
        clips.extend(carried.iter().cloned());
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        let riding = riding.map(|clip| {
            let clip = clip?;
            let node = *nodes.get(riding_at)?;
            riding_at += 1;
            Some((node, clip))
        });
        let riding_attack = riding_attack
            .and_then(|(clip, fractions)| Some((*nodes.get(riding_attack_at)?, clip, fractions)));
        let knocked = knocked.and_then(|clip| Some((*nodes.get(knocked_at)?, clip)));
        let defend = defend.and_then(|clip| Some((*nodes.get(defend_at)?, clip)));
        let hit =
            hit.and_then(|clip| Some(crate::hit_clips::HitNodes::new(*nodes.get(hit_at)?, clip)));
        let soaring = soaring.and_then(|(_, (moving, moving_name), strike, fractions)| {
            Some(Soaring {
                stand: *nodes.get(soaring_at)?,
                moving: (*nodes.get(soaring_at + 1)?, moving),
                moving_name,
                strike: (*nodes.get(soaring_at + 2)?, strike, fractions),
            })
        });
        let mut bolt_nodes = nodes[first_bolt..].iter();
        let bolts = bolts.map(|bolt| {
            let (clip, fractions) = bolt?;
            Some((*bolt_nodes.next()?, clip, fractions))
        });
        let pickup = pickup
            .zip(nodes.get(pickup_at).copied())
            .map(|(clip, node)| (node, clip));
        let mut art_nodes = nodes[3 + stances + strikes + dyings..].iter();
        let art_nodes = arts
            .into_iter()
            .map(|(art, clip)| ArtNode {
                style: art.style,
                node: clip.as_ref().and_then(|_| art_nodes.next().copied()),
                clip,
                points: art.points.clone(),
                rate: art.rate,
                fixed: art.fixed,
                cast: art.cast,
                halved: art.halved,
                blend: art.blend,
            })
            .collect();
        commands.insert_resource(Clips {
            graph: graphs.add(graph),
            idle: nodes[0],
            stance: (stances > 0).then(|| nodes[3]),
            moving: [(walk, nodes[1]), (run, nodes[2])],
            attacks: attacks
                .into_iter()
                .zip(&nodes[3 + stances..])
                .map(|((clip, fractions), &node)| (node, clip, fractions))
                .collect(),
            dying: dying_slots
                .into_iter()
                .zip(
                    nodes[3 + stances + strikes..3 + stances + strikes + dyings]
                        .iter()
                        .copied(),
                )
                .collect(),
            arts: art_nodes,
            bolts,
            pickup,
            riding,
            riding_attack,
            knocked,
            defend,
            hit,
            soaring,
            carried: carried.and_then(|clip| Some((*nodes.get(carried_at)?, clip))),
            player: None,
        });
    }
    if hero.worn {
        hero.worn = false;
        // The same model keeps its scene: no instance is made anew to be ready, nor an animation
        // player, which [`animate`] takes again with the new clips as it comes back.
        let kept = hero.kept;
        if kept && let Some(player) = old.as_ref().and_then(|old| old.player) {
            commands
                .entity(player)
                .remove::<AnimationPlayer>()
                .insert(AnimationPlayer::default());
        }
        // And the pieces it carries that it still shows: only those it shows no more go, and
        // only the new come, so that its armour stays on it as its hands' items change (#1600),
        // as the original's set's choice puts on the slots 12 and 13 alone (`0x6E1690`).
        if kept {
            let mut equipment = hero.equipment.take();
            for (item, holder, piece) in &wielded {
                if !bodies.contains(holder.0) {
                    continue;
                }
                let still = piece.is_some_and(|piece| {
                    equipment
                        .as_mut()
                        .is_some_and(|equipment| equipment.take(piece))
                });
                if !still {
                    commands.entity(item).despawn();
                }
            }
            hero.equipment = equipment;
        }
        for (body, _) in &bodies {
            let mut body = commands.entity(body);
            body.insert(Size(hero.size));
            if !kept {
                body.insert(WorldAssetRoot(scene.clone()));
            }
            if let Some(equipment) = hero.equipment.take() {
                body.insert(if kept { equipment.ready() } else { equipment });
            }
        }
        return;
    }
    let mut body = commands.spawn((
        WorldAssetRoot(scene),
        Transform::from_translation(hero.position)
            .with_rotation(facing(Vec3::new(1.0, 0.0, 1.0)))
            .with_scale(Vec3::splat(iso::MODEL_SCALE)),
        // The single player's hero, of id 1: it stops the others' steps (#157).
        crate::crowd::InTheWay::of(0, 0, None),
        Body {
            order: None,
            target: hero.target,
            onto: None,
            level: None,
            climbed: false,
            moving: None,
            gait: None,
            stopping: None,
            unplaced: false,
            landing: hero.floor.map(|floor| {
                (
                    paths::cell_of(hero.position.x, hero.position.z),
                    Arrival::On(Some(floor)),
                )
            }),
            pinned: None,
            course: None,
            backwards: false,
            reversed: false,
            halted: false,
            just_placed: false,
            placed: 0,
            engine_puts: 0,
        },
        models::Ordered::default(),
        shadows::Casts,
        Size(hero.size),
    ));
    // Its name in a save's references (#3755).
    body.insert(crate::names::Named(crate::names::Id::Hero));
    if let Some(combat) = hero.combat {
        body.insert(combat);
    }
    if let Some(vitals) = hero.vitals.clone() {
        body.insert(vitals);
    }
    if let Some(equipment) = hero.equipment.take() {
        body.insert(equipment);
    }
    if let Some(blade) = hero.blade {
        body.insert(blade);
    }
}

/// The rotation that turns a model facing +X in its bind pose, as `SERAPHIM.GRN` does (docs/02
/// §4.5), toward `direction` on the ground.
pub fn facing(direction: Vec3) -> Quat {
    if direction.xz().length_squared() < f32::EPSILON {
        return Quat::from_rotation_y(-FRAC_PI_4);
    }
    Quat::from_rotation_y((-direction.z).atan2(direction.x))
}

/// Starts the idle clip on the model's animation player when the scene creates it; the players
/// of other models (the NPCs') are not the hero's.
pub fn animate(
    mut commands: Commands,
    clips: Option<ResMut<Clips>>,
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    parents: Query<&ChildOf>,
    bodies: Query<(), With<Body>>,
    mut ready: ResMut<Ready>,
    speed: Res<GameSpeed>,
) {
    let Some(mut clips) = clips else {
        return;
    };
    for (entity, mut player) in &mut players {
        if !parents
            .iter_ancestors(entity)
            .any(|ancestor| bodies.contains(ancestor))
        {
            continue;
        }
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, clips.idle, Duration::ZERO)
            .repeat()
            .set_speed(speed.0);
        commands
            .entity(entity)
            .insert((AnimationGraphHandle(clips.graph.clone()), transitions));
        clips.player = Some(entity);
        ready.0 = true;
    }
}

/// Makes the hero ready once its scene has spawned where [`animate`] has nothing to play: its
/// model has no animation player, as a glTF without animations has none (`--hero`, #538), or not
/// the hero's clips.
fn still(
    spawned: On<WorldInstanceReady>,
    clips: Option<Res<Clips>>,
    bodies: Query<(), With<Body>>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    mut ready: ResMut<Ready>,
) {
    if !bodies.contains(spawned.entity) {
        return;
    }
    let animated = clips.is_some()
        && children
            .iter_descendants(spawned.entity)
            .any(|entity| players.contains(entity));
    if !animated {
        ready.0 = true;
    }
}

/// The hero walks while Shift is held and runs once it is let go, as the original's moving action
/// turns a hero's gait at every step of its move (`0x4F4770`, at `0x4F5193` and `0x4F6155`): the
/// original has no key that toggles them. [`Hero::walking`] holds the walk as Shift would.
pub fn pace(keys: crate::controls::Keys, mut hero: ResMut<Hero>) {
    let walk = hero.walking || keys.pressed(crate::controls::Action::Walk);
    let gait = if walk { Gait::Walk } else { Gait::Run };
    if hero.gait != gait {
        hero.gait = gait;
    }
}

/// Where a click on the point `picked` sends the hero, and on what level (`0x617030`): the centre
/// of the cell that `bin/treppe.bin` gives for the picked cell of its floor, a stair's or a
/// teleport's cell beside it (`tables::Tables::stair_to`, #2508), on that floor; else the point
/// picked.
pub(crate) fn clicked(
    picked: &crate::pick::Picked,
    heights: &Heights,
    tables: Option<&crate::tables::Tables>,
) -> (Vec3, Level) {
    let cell = paths::cell_of(picked.point.x, picked.point.z);
    let floor = heights.floor_number(picked.level);
    let Some(to) = tables.and_then(|tables| tables.stair_to(cell, floor)) else {
        return (picked.point, picked.level);
    };
    let level = heights.on_floor(to, floor);
    let centre = paths::centre(to);
    let y = heights
        .standing(centre.x, centre.y, level)
        .unwrap_or(picked.point.y);
    (Vec3::new(centre.x, y, centre.y), level)
}

/// The hero holds `+0x200` bit `0x10`: while it makes an art that holds it
/// (`making::Playing::holds_bit`), or plays its mount's or its dismount's clip (`0x53D1FE`,
/// `0x53AD4D`; `riding::Seat::busy`). The original drops a left click's order then, an attack,
/// a talk, a pick-up, a mount or an object's (the event 7, `0x52FB88`–`0x52FB9A`), and a
/// click's walk (the event 4, `0x52EE6B`), which are lost, not kept for the bit's end
/// (docs/re/ai.md, "The bit `0x10` of `+0x200`"). A held hero (`hero_held::HeroHeld`) loses them
/// so too, as the original's drops the orders given under the hold (docs/re/arts.md, "The spells'
/// lock and their objects' tables").
#[derive(Component, Debug)]
pub struct Deaf;

/// Marks the hero that holds `+0x200` bit `0x10` or is held ([`Deaf`]), and unmarks it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its components"
)]
fn deafen(
    mut commands: Commands,
    heroes: Query<
        (
            Entity,
            Option<&crate::making::Making>,
            Option<&crate::making::Playing>,
            Option<&crate::riding::Seat>,
            Has<crate::hero_held::HeroHeld>,
            Has<Deaf>,
        ),
        With<Body>,
    >,
) {
    for (hero, making, playing, seat, held, was) in &heroes {
        let deaf = making
            .zip(playing)
            .is_some_and(|(making, playing)| playing.holds_bit(making.art))
            || seat.is_some_and(crate::riding::Seat::busy)
            || held;
        if deaf && !was {
            commands.entity(hero).insert(Deaf);
        } else if !deaf && was {
            commands.entity(hero).remove::<Deaf>();
        }
    }
}

/// Points the hero where the left mouse button is pressed: the cell under the cursor, on its
/// level, as the client picks it (`pick`), or the stair's or the teleport's cell that it stands
/// for ([`clicked`]); where it picks none, the point of the cursor's line of sight at the hero's
/// height. A press orders it once; held, it orders it again at every tick once it has been held
/// longer than 0.4 s (`0x60F130`, #640). A [`Deaf`] hero takes none.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub fn steer(
    time: Res<Time>,
    mut held: Local<f32>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<crate::hud::Pointer>,
    camera: Single<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
    (heights, buildings, data): (
        Res<Heights>,
        Res<crate::buildings::Buildings>,
        Option<Res<crate::game::Data>>,
    ),
    aim: Res<crate::attack::Aim>,
    mut bodies: Query<(&Transform, &mut Body), (Without<Dies>, Without<Deaf>)>,
) {
    // A press that went to an attack does not steer (`attack::aim`).
    if !buttons.pressed(MouseButton::Left) || aim.0 {
        *held = 0.0;
        return;
    }
    let pressed = buttons.just_pressed(MouseButton::Left);
    *held = if pressed {
        0.0
    } else {
        *held + time.delta_secs()
    };
    if !pressed && *held <= HELD {
        return;
    }
    let Some(cursor) = pointer.0 else {
        return;
    };
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    for (transform, mut body) in &mut bodies {
        let height = transform.translation.y;
        match crate::pick::pick(ray, &heights, &buildings, (height, body.level)) {
            Some(picked) => {
                let tables = data.as_deref().map(|data| &data.0.tables);
                let (point, level) = clicked(&picked, &heights, tables);
                body.send_onto(point, level);
            }
            None => {
                let along = (height - ray.origin.y) / ray.direction.y;
                body.send(ray.origin + ray.direction.as_vec3() * along);
            }
        }
    }
}

/// How long the left mouse button is held before the hero follows the cursor at every tick
/// (`0x60F130`).
const HELD: f32 = 0.4;

/// How many ticks of the world the hero's moving action outlasts its arrival: the original's
/// left it at the second tick after the last step, its run clip playing in place until then
/// (#640).
const STOPS: u8 = 2;

/// Gives the hero the order it has yet to take, at a tick of the world (`0x60F130`, which takes
/// the mouse's orders, and the creatures' update, which takes the events of walking somewhere,
/// on the tick alone; #640): a click's, a held button's, a command's, an attack's approach; and
/// ends its moving action at the second tick after it arrived.
pub fn take_orders(mut bodies: Query<&mut Body>) {
    for mut body in &mut bodies {
        if let Some((target, onto, backwards)) = body.order.take() {
            body.target = Some(target);
            body.onto = onto;
            body.backwards = backwards;
            body.stopping = None;
            // The way of the order is found as it is taken (`0x4F7710`), at the next frame.
            body.course = None;
        } else if let Some(left) = body.stopping {
            body.stopping = left.checked_sub(1).filter(|&left| left > 0);
        }
    }
}

/// Lands a hero that a command or the start put on a cell, as its [`Arrival`] says: on the cell
/// itself, at the floor it names (#522), as soon as that floor's cell is in (#1218), or where it
/// can stand and walk (#458, [`Heights::landing`]), once the sectors about it are in: on the
/// cell, on the ground or in a room of a building's floor, else on the cell of the ground nearest
/// it, which the log tells.
pub fn land(
    heights: Res<Heights>,
    streamer: Option<Res<Streamer>>,
    mut bodies: Query<(&mut Transform, &mut Body)>,
) {
    for (mut transform, mut body) in &mut bodies {
        let Some((cell, arrival)) = body.landing else {
            continue;
        };
        let settled = streamer
            .as_ref()
            .is_none_or(|streamer| streamer.settled(transform.translation));
        let floor = match arrival {
            Arrival::Nearest => None,
            Arrival::On(floor) => Some(floor),
        };
        if let Some(floor) = floor {
            let level = match floor {
                None | Some(0) => None,
                Some(floor) => heights
                    .building_on_floor(cell, usize::from(floor))
                    .and_then(|building| heights.floor_level(building, usize::from(floor))),
            };
            // Its floor's cell in, it lands at once rather than once every sector about it is:
            // the start's hero stands inside its building from the game's first frames, the
            // building cut away about it (#1218).
            let position = transform.translation;
            let found = match floor {
                None | Some(0) => heights.standing(position.x, position.z, None).is_some(),
                Some(_) => level.is_some(),
            };
            if !found && !settled {
                continue;
            }
            body.landing = None;
            if let (None, Some(floor @ 1..)) = (level, floor) {
                warn!(
                    "hero: no building's floor {floor} holds cell {},{}; the hero stands on the \
                     ground",
                    cell.0, cell.1
                );
            }
            body.level = level;
            body.pinned = floor.is_some().then_some(cell);
            // As though it had climbed onto a stair it stands on, so that it stays on its floor.
            body.climbed = body.pinned.is_some();
            if let Some(y) = heights.standing(position.x, position.z, level) {
                transform.translation.y = y;
                body.unplaced = false;
            }
            continue;
        }
        if !settled {
            continue;
        }
        body.landing = None;
        let (mut position, level) = match heights.landing(cell) {
            Some(Landing::On(level)) => (transform.translation, level),
            Some(Landing::Near(near)) => {
                let (x, y) = near;
                match heights.building(transform.translation.x, transform.translation.z) {
                    Some(((ax, ay), _)) => info!(
                        "hero: cell {},{} lies in the building at {ax},{ay}, outside its rooms; \
                         the hero stands at {x},{y} on the ground",
                        cell.0, cell.1
                    ),
                    None => info!(
                        "hero: the hero cannot walk on from cell {},{}; it stands at {x},{y} on \
                         the ground",
                        cell.0, cell.1
                    ),
                }
                (iso::ground(x as f32 + 0.5, y as f32 + 0.5), None)
            }
            None => {
                warn!(
                    "hero: no cell within {LANDING_REACH} of {},{} may be walked on; the hero \
                     stays there",
                    cell.0, cell.1
                );
                continue;
            }
        };
        if let Some(y) = heights.standing(position.x, position.z, level) {
            position.y = y;
            body.unplaced = false;
        }
        transform.translation = position;
        body.level = level;
        body.target = None;
        body.onto = None;
    }
}

/// Moves the hero toward its target over the ground, turning to face it, and switches between
/// the idle, the walk and the run clips.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources one by one, its queries with their filters"
)]
pub fn run(
    time: Res<Time>,
    tick: Res<crate::frame::WorldTick>,
    hero: Res<Hero>,
    heights: Res<Heights>,
    clips: Option<Res<Clips>>,
    crowd: Res<crate::crowd::Crowd>,
    nearest: Res<crate::crowd::Nearest>,
    mut bodies: Query<(
        Entity,
        &mut Transform,
        &mut Body,
        (
            Has<crate::attack::Striking>,
            Option<&crate::hero_defence::Defending>,
            Has<crate::ai::Shoos>,
        ),
        (
            Has<crate::making::Playing>,
            Has<crate::pickup::Picking>,
            Option<&crate::pickup::Collects>,
            (
                Has<crate::hero_held::HeroHeld>,
                Option<&crate::riding::Seat>,
                (
                    Has<crate::fight::Downed>,
                    Has<crate::fight::Pushed>,
                    Has<crate::knock_down::KnockHeld>,
                    Has<crate::making::Leap>,
                ),
            ),
        ),
        Has<Dies>,
        Has<Flies>,
        (
            Option<&crate::effects::Effects>,
            Option<&crate::fight::Holding>,
            Option<&crate::spells::Unseen>,
            Option<&crate::attack::Attack>,
        ),
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    speed: Res<GameSpeed>,
    tramplers: Query<(), With<crate::trample::Trampling>>,
    (mut commands, doors, live): (
        Commands,
        Res<crate::doors::ClosedDoors>,
        Option<NonSend<crate::scripts::Live>>,
    ),
) {
    for (
        me,
        mut transform,
        mut body,
        (striking, defending, shooed),
        (making, picking, collects, (held, seat, (downed, pushed, knock_held, leaping))),
        dying,
        flies,
        (effects, holding, unseen, attack),
    ) in &mut bodies
    {
        // Held, it takes no step, its clips still once its action under way ends (`hero_held`);
        // mounting a horse or getting off, its clip plays (`riding`, #2299).
        // Knocked down, it lies where its fall throws it (`knock_down`, #2311); knocked back, it
        // slides (#2901) and takes no step for its hold, a walk ordered meanwhile waiting for its
        // end (`0x4F479E`, #4147). Flying a leap or a jump (`making::Leap`), it takes no step,
        // a walk ordered meanwhile going on from its landing (docs/re/arts.md, "The click after
        // the act").
        if held
            || downed
            || pushed
            || knock_held
            || leaping
            || seat.is_some_and(crate::riding::Seat::busy)
        {
            continue;
        }
        // Riding, it goes at its horse's speeds, by no stair, teleport or entrance, and every
        // creature stops it (`0x4F75F0`, `0x4F7E10`, `0x5FCCB0`).
        let mount = seat.and_then(crate::riding::Seat::speeds);
        let riding = mount.is_some();
        // Its horse trampling, no living creature stops its steps (`+0x2B7` bit `0x10`,
        // `trample`).
        let charging = seat
            .and_then(crate::riding::Seat::ridden)
            .is_some_and(|horse| tramplers.contains(horse));
        // Unseen, in the water form or the Dark Elf in his set, and attacking nothing, it steps
        // through the creatures, its ways through their cells too (`0x4F7E10` asking
        // `0x54A6D0`, #3084).
        let attacking =
            striking || making || attack.and_then(crate::attack::Attack::target).is_some();
        let through =
            charging || crate::ai::unseen_hero(Some(hero.creature), (unseen, holding), attacking);
        let pace = mount.map_or_else(
            || hero.speed(),
            |[walk, run]| match hero.gait {
                Gait::Walk => walk,
                Gait::Run => run,
            },
        );
        let picking = picking || collects.is_some_and(crate::pickup::Collects::picks_up);
        // The Daemon in her form of 1094 wades where the ground is low (`0x4EBCA0` at
        // `0x4EBD62`, an effect keyed by 1094).
        let wades =
            effects.is_some_and(|effects| effects.holds_any(&[opensacred_rules::arts::FORM]));
        let mut moving = None;
        if body.unplaced
            && let Some(y) =
                heights.standing(transform.translation.x, transform.translation.z, body.level)
        {
            transform.translation.y = y;
            body.unplaced = false;
        }
        let here = transform.translation;
        let cell = paths::cell_of(here.x, here.z);
        if body.pinned.is_some_and(|pinned| pinned != cell) {
            body.pinned = None;
        }
        // A hero on a building's mass is inside it, on its layer; one on an entrance goes in, one
        // on an exit out; one on a stair it stepped onto from off the stairs to the stair's
        // floor, at the cell the stair gives (`0x5FCCB0`). One that a command put there lands
        // as [`land`] says, and one it stood on a floor it named stays there.
        if flies {
            // Straight on, on the ground's level, at the ground's height where it is in.
            body.level = None;
            body.pinned = None;
            body.climbed = true;
            if let Some(target) = body.target {
                let to = (target - here).with_y(0.0);
                let left = to.length();
                if left <= ARRIVED {
                    body.arrives();
                } else {
                    let step = (pace * time.delta_secs()).min(left);
                    let mut position = here + to / left * step;
                    if let Some(y) = heights.standing(position.x, position.z, None) {
                        position.y = y;
                    }
                    transform.translation = position;
                    transform.rotation = facing(if body.backwards { -to } else { to });
                    moving = Some(hero.gait);
                }
            }
        } else {
            if body.pinned.is_none() {
                if body.level.is_none() && !heights.walkable(cell) && body.landing.is_none() {
                    body.level = heights.lifted_onto(cell);
                }
                // Taken in or out by an entrance or an exit, it was put there (`0x5FCCB0`).
                let lifted = body.level;
                body.level = heights.transition(cell, body.level);
                body.just_placed |= body.level != lifted;
            }
            if !heights.on_stairs(cell, body.level) {
                body.climbed = false;
            }
            let mut here = here;
            if !body.climbed
                && let Some((to, level)) = heights.climb(cell, body.level)
            {
                let shift = iso::ground((to.0 - cell.0) as f32, (to.1 - cell.1) as f32);
                here += shift.with_y(0.0);
                if let Some(y) = heights.standing(here.x, here.z, level) {
                    here.y = y;
                }
                transform.translation = here;
                body.level = level;
                body.climbed = true;
                body.just_placed = true;
                if sent_to_stair(body.target, cell) {
                    body.target = None;
                }
                // A landing it may not walk on, a bad stair's (#978): it steps out at once onto
                // the first neighbour it may walk on, as the original's hero did.
                if !heights.walkable_on(to, level)
                    && let Some(out) = step_out(
                        to,
                        |cell| heights.walkable_on(cell, level),
                        |cell| heights.on_stairs(cell, level),
                    )
                {
                    let point = paths::centre(out);
                    body.target = Some(Vec3::new(point.x, here.y, point.y));
                    body.onto = None;
                    body.course = None;
                    // Its step out is the landing's own, which no first step's test refuses.
                    body.just_placed = false;
                }
            }
            let level = body.level;
            if let Some(target) = body.target {
                // A cell it may step into: walkable, or one the Daemon wades over in her form, or
                // on foot a closed door's that it opens as it comes (`doors::ClosedDoors`, #3832),
                // no object and no hostile creature in it.
                let open = |cell, at| {
                    (heights.walkable_on(cell, at)
                        || (wades && heights.wadable_on(cell, at))
                        || (!riding && doors.at(cell, at).is_some()))
                        && !(riding && heights.barred_to_riders(cell, at))
                };
                let free =
                    |cell, at| open(cell, at) && !(!through && crowd.stops(cell, at, me, true));
                let walkable = |cell| free(cell, level);
                // Round what blocks the way and through the doors, on the course found as it took
                // its order, found anew off it (a stair's landing); straight on toward a target
                // that cannot be reached, up to what blocks it.
                // From where it stands it climbs no more: the stair it stands on, if any, it has
                // climbed already or arrived on.
                // The level it walks onto, as it will stand on it: through the target cell's
                // entrance or exit, as the creatures' (`npcs::walk`, #1438).
                let onto = body
                    .onto
                    .map(|onto| heights.transition(paths::cell_of(target.x, target.z), onto));
                // A target beyond 25 cells along an axis it heads for a leg at a time, brought
                // nearer along the line to the farthest cell within 25 that it may stand on, on
                // the target's floor of the building there, else on the ground (`0x4FABE0`'s test
                // `0x4EBCA0` of `0x6354D0`'s floor, #1344): from a building's floor its way so
                // leaves the building rather than ending at its wall.
                let floor = heights.floor_number(onto.unwrap_or(level));
                let level_at = |cell| heights.on_floor(cell, floor);
                // Its place on its way, at its level and its floor number.
                let start = (level, heights.floor_number(level), false);
                // Its way searched from where it stands for a leg brought nearer, or, searched
                // again, for the point that `old` was searched for, `old` kept where the search
                // finds one alike (`paths::Planned::again`, #2175).
                let plan = |here: Vec3, old: Option<paths::Planned<Floored>>| {
                    let leg = old.as_ref().map_or_else(
                        || {
                            paths::leg(here, target, |cell| {
                                heights.walkable_on(cell, level_at(cell))
                            })
                        },
                        |old| old.sought,
                    );
                    let line = old.as_ref().is_none_or(|old| !old.searched());
                    let end = paths::cell_of(leg.x, leg.z);
                    // The level it heads for at the leg's end, and the floor number that level
                    // is, the goal's floor of the search over floor numbers: a target's cell on
                    // the ground at the floor number, where no building has that floor, is on
                    // the ground's (#2013).
                    let at = if leg == target {
                        onto.unwrap_or(level)
                    } else {
                        level_at(end)
                    };
                    let goal = heights.floor_number(at);
                    let neighbours = |place| {
                        let mut next = heights.floored_neighbours(place, (start.1, goal), open);
                        next.retain(|&(cell, (at, ..))| {
                            !(!through && crowd.stops(cell, at, me, true))
                        });
                        next
                    };
                    // A cell it may not step into, a container's or a hostile creature's, it
                    // goes round what is between them to the first cell beside it that its way
                    // reaches (`0x4F8560`, `0x4F8AF0`, #1877); beside it already, it searches
                    // none, and goes straight on.
                    let found = match paths::goal(paths::cell_of(here.x, here.z), end, |cell| {
                        free(cell, at)
                    }) {
                        paths::Goal::Cell(_) => paths::course(
                            here,
                            start,
                            leg,
                            Some(goal),
                            line,
                            |cell, (at, ..)| free(cell, at),
                            neighbours,
                            |(_, floor, _)| floor,
                        )
                        .map(|course| paths::Planned::new(leg, leg, course, here)),
                        paths::Goal::Around(_) => paths::course_beside(
                            here,
                            start,
                            leg,
                            Some(goal),
                            neighbours,
                            |(_, floor, _)| floor,
                        )
                        .map(|(beside, course)| paths::Planned::new(leg, beside, course, here)),
                        paths::Goal::Beside => return None,
                    };
                    match old {
                        Some(old) => old.again(
                            found,
                            here,
                            start,
                            |cell, (at, ..)| free(cell, at),
                            neighbours,
                            |(_, floor, _)| floor,
                        ),
                        None => found,
                    }
                };
                let follow = |planned: &mut Option<paths::Planned<Floored>>| {
                    planned.as_mut().and_then(|planned| {
                        paths::follow(
                            &mut planned.course,
                            here,
                            start,
                            planned.leg,
                            |cell, (at, ..)| free(cell, at),
                            |(_, floor, _)| floor,
                        )
                    })
                };
                let at_leg = |planned: &Option<paths::Planned<Floored>>| {
                    planned.as_ref().is_some_and(|planned| {
                        planned.leg != target
                            && (planned.leg - here).with_y(0.0).length() <= ARRIVED
                    })
                };
                // Searched as it takes its order and at a leg's end short of its target, and
                // again at the world's ticks as it moves (`0x4F4770`, #2175).
                let mut searched = true;
                if body.course.is_none() || at_leg(&body.course) {
                    body.course = plan(here, None);
                } else if let (Some(seconds), Some(planned)) = (tick.seconds, body.course.as_mut())
                    && planned.due(
                        paths::cell_of(here.x, here.z),
                        seconds,
                        paths::PLAYERS_AGAIN,
                    )
                {
                    body.course = plan(here, body.course.take());
                } else {
                    searched = false;
                }
                let mut step = follow(&mut body.course);
                if step.is_none() && body.course.is_some() {
                    body.course = plan(here, None);
                    searched = true;
                    step = follow(&mut body.course);
                }
                // Its way's next step no longer clear: searched again at once, where it was not
                // in this frame, as a step it may not take is (below). The original's hero in its
                // straight mode steps round a closed cell onto one beside its line (`0x4FB7E0`);
                // how its walk meets one on a way searched is not read.
                if matches!(step, Some(paths::Step::Blocked)) && !searched {
                    body.course = plan(here, body.course.take());
                    searched = true;
                    step = follow(&mut body.course);
                }
                let ((from, toward), reachable) = match step {
                    Some(paths::Step::Through((next, ..))) => {
                        body.just_placed |= next != body.level;
                        body.level = next;
                        ((here.xz(), here), true)
                    }
                    Some(paths::Step::Toward(from, point)) => ((from, point), true),
                    // Its way's next step no longer clear as it was just searched: it stops,
                    // running in place a while.
                    Some(paths::Step::Blocked) => {
                        body.arrives();
                        ((here.xz(), here), true)
                    }
                    None => ((here.xz(), target), false),
                };
                let to = (toward - here).with_y(0.0);
                let distance = to.length();
                let left = (target - here).with_y(0.0).length();
                // There on the target's level, or as near as it gets to one it cannot reach.
                let on_level = !reachable || onto.is_none_or(|onto| onto == body.level);
                if left <= ARRIVED && on_level {
                    body.arrives();
                } else if distance <= f32::EPSILON {
                    // Through a door: on, the next frame.
                    moving = body.moving;
                } else {
                    let mut position = paths::advance(from, toward, here, pace * time.delta_secs());
                    // A step into a cell it may not walk on, out of one it may, is not taken: it
                    // stands this frame as its way is searched again, and stops where it was
                    // searched in this frame already.
                    let (from, into) = (
                        paths::cell_of(here.x, here.z),
                        paths::cell_of(position.x, position.z),
                    );
                    let door = (into != from)
                        .then(|| doors.at(into, body.level))
                        .flatten()
                        .filter(|_| !riding);
                    if let Some(door) = door {
                        // A closed door on its way: it stands this frame and opens it as a hero,
                        // and goes on once its cells are free (#3832).
                        commands
                            .entity(door)
                            .insert(crate::npcs::Swing::by_hero(true));
                        moving = body.moving;
                    } else if into != from && !walkable(into) && walkable(from) {
                        if searched {
                            body.arrives();
                        } else {
                            body.course = plan(here, body.course.take());
                            moving = body.moving;
                        }
                    } else if std::mem::take(&mut body.just_placed)
                        && first_step_refused(&heights, live.as_deref(), into, body.level)
                    {
                        // Its first step after a placement onto such a cell is refused, and it
                        // stops (`0x593CE0`, `0x54E6D0(1, 0)`).
                        body.halt();
                    } else {
                        // On its level's heights: a bridge's deck, a building's floor.
                        if let Some(y) = heights.standing(position.x, position.z, body.level) {
                            position.y = y;
                        }
                        transform.translation = position;
                        // Backwards, it faces away from its way (`0x5958DE`–`0x5958F4`).
                        transform.rotation = facing(if body.backwards { -to } else { to });
                        moving = Some(hero.gait);
                    }
                }
            }
        }
        body.gait = moving.or(body.gait);
        // The state changes only with the clip: before the model's player exists, the next
        // frame tries again. A strike plays its own clip (`attack`), an art its own (`making`), a
        // pick-up its own (`pickup`), a fall its own ([`fall`]), and a defence under Shift its
        // own while it stands (`hero_defence`).
        let Some(clips) = clips.as_ref() else {
            continue;
        };
        // Its gait's clip gone, so that the standing clip an art leaves playing plays on after it
        // (`making`, #4203).
        let defending = defending.is_some_and(crate::hero_defence::Defending::plays);
        if striking || making || picking || dying || (defending && moving.is_none()) {
            body.moving = None;
            body.stopping = None;
            body.reversed = false;
            body.halted = false;
            continue;
        }
        // Arrived, it runs in place until its moving action ends (#640).
        if moving.is_none() && body.stopping.is_some() {
            moving = body.moving;
        }
        let node = clips.node(
            moving,
            in_stance(&nearest, holding, shooed),
            (riding, soaring(effects)),
        );
        let Some((mut player, mut transitions)) =
            clips.player.and_then(|e| players.get_mut(e).ok())
        else {
            continue;
        };
        // Backwards, its gait's clip plays backwards (`0x59579D`–`0x5958DC`).
        let reversed = body.backwards && moving.is_some();
        let playing = moving == body.moving
            && reversed == body.reversed
            && transitions.get_main_animation() == Some(node);
        // A walk's and a run's clip play at its pace too (`0x413610`, #599).
        let rate = if moving.is_some() && !riding {
            hero.pace
        } else {
            1.0
        };
        let rate = if reversed { -rate } else { rate };
        let halted = std::mem::take(&mut body.halted) && moving.is_none();
        play_looped(
            (&mut player, &mut transitions),
            node,
            (playing, halted),
            speed.0 * rate,
        );
        body.moving = moving;
        body.reversed = reversed;
    }
}

/// Whether the hero's first step after a placement onto `cell` on `level` is refused
/// (`0x593CE0`; docs/re/movement.md, "The first step after a placement"): onto a cell of a
/// building's mass or a wall, a teleport or the stairs ([`Heights::refuses_placed`]), or one of a
/// base trigger with functions ([`crate::scripts::Live::keyed`]), which then runs nothing.
fn first_step_refused(
    heights: &Heights,
    live: Option<&crate::scripts::Live>,
    cell: (i32, i32),
    level: Level,
) -> bool {
    let layer = heights.floor(level).map_or(0, |(_, floor)| floor);
    heights.refuses_placed(cell, level) || live.is_some_and(|live| live.keyed(cell, layer))
}

/// Plays the hero's looping clip `node` at `speed`, unless it plays already (`playing`): for
/// ever, as the original's stances and gaits of 10,000 loops, or as a stop's stance (`halted`) of
/// [`STOP_LOOPS`], which a stance playing already takes where it is.
fn play_looped(
    (player, transitions): (&mut AnimationPlayer, &mut AnimationTransitions),
    node: AnimationNodeIndex,
    (playing, halted): (bool, bool),
    speed: f32,
) {
    let loops = if halted {
        RepeatAnimation::Count(STOP_LOOPS)
    } else {
        RepeatAnimation::Forever
    };
    if !playing {
        transitions
            .play(player, node, BLEND)
            .set_repeat(loops)
            .set_speed(speed);
    } else if halted && let Some(stance) = player.animation_mut(node) {
        stance.set_repeat(loops);
    }
}

/// Whether a stair the hero climbs at `cell` is where it was sent, `target`: it has arrived, and
/// stands where the stair put it, rather than walking back onto the stair, which would take it
/// away again, round and round (#373).
fn sent_to_stair(target: Option<Vec3>, cell: (i32, i32)) -> bool {
    target.is_some_and(|t| paths::cell_of(t.x, t.z) == cell)
}

/// Where a hero that a stair landed on `cell`, a cell it may not walk on, steps out to: the
/// first neighbour it may walk on (`walkable`) and that is no stair (`stair`), in the order of the
/// way's steps, the sides first (`opensacred_rules::ways::STEPS`), at once
/// (docs/decisions/movement.md, "Stairs that land in a wall stepped out of at once").
fn step_out(
    cell: (i32, i32),
    walkable: impl Fn((i32, i32)) -> bool,
    stair: impl Fn((i32, i32)) -> bool,
) -> Option<(i32, i32)> {
    opensacred_rules::ways::STEPS
        .iter()
        .map(|&(dx, dy)| (cell.0 + dx, cell.1 + dy))
        .find(|&next| walkable(next) && !stair(next))
}

/// How long the hero lies dead before it rises again, in seconds: its body's vanishing time
/// (`0x54101B`–`0x541082`; docs/re/fight.md, "The hero's death").
const LIES: f32 = 5.0;

/// How long the fallen hero has lain, whether it lays its blood puddle as its dying clip ends
/// (#3082), and whether it plays no dying clip, dead in its knock-down's fall (#3465).
#[derive(Component)]
pub struct Fallen {
    lain: f32,
    puddle: bool,
    no_clip: bool,
}

impl Fallen {
    /// A hero fallen this frame, for the tests.
    #[cfg(test)]
    pub(crate) fn now() -> Self {
        Self {
            lain: 0.0,
            puddle: false,
            no_clip: false,
        }
    }
}

/// The hero at health 0 (`fight`, the AI's state 9): it stops, its attack ends, it plays one of
/// its dying clips once and lies there; with the violence on, a hero of a gib set that bleeds
/// lays its blood puddle as that clip ends, as any body lays its own at the first tick of lying
/// after its clip's end (`0x53FC5C`, `bodies::Puddles`, #3082), none where it rises first; after
/// five seconds it rises with its health full, paying
/// a share of its gold by the difficulty, the game's (`0x53E4A8`, #976, #1086), at its home
/// where the scripts gave it one, on its floor (`sdk_ENGINE_TP` at `0x5413ED`, #974), else at
/// the game's start, its raised dead gone (`followers::RaisedEnd`, #4047).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub fn fall(
    mut commands: Commands,
    time: Res<Time>,
    (hero, clips): (Res<Hero>, Option<Res<Clips>>),
    (speed, mut pack, home, difficulty, mut tally): (
        Res<GameSpeed>,
        Option<ResMut<crate::pickup::Pack>>,
        Option<Res<crate::scripts::HeroHome>>,
        Option<Res<crate::game::Difficulty>>,
        Option<ResMut<crate::statistics::Tally>>,
    ),
    (settings, gibs, mut dice): (
        Option<Res<crate::settings::Settings>>,
        Option<Res<crate::blood_fountains::Gibs>>,
        Option<ResMut<crate::npcs::DyingDice>>,
    ),
    mut bodies: Query<(
        Entity,
        &mut Transform,
        &mut Body,
        &mut Dies,
        Option<&mut Fallen>,
        (
            Option<&mut crate::fight::Health>,
            Has<crate::fight::Downed>,
            Option<&crate::riding::Seat>,
        ),
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let Some(clips) = clips else {
        return;
    };
    for (entity, mut transform, mut body, mut dies, fallen, (health, downed, seat)) in &mut bodies {
        let player = clips.player.and_then(|player| players.get_mut(player).ok());
        let Some(mut fallen) = fallen else {
            body.stop();
            commands
                .entity(entity)
                .remove::<(
                    crate::attack::Attack,
                    crate::attack::Striking,
                    crate::making::Making,
                    crate::making::Playing,
                    crate::pickup::Picking,
                )>()
                .insert(Fallen {
                    lain: 0.0,
                    puddle: settings
                        .as_deref()
                        .is_some_and(|settings| settings.gameplay.violence)
                        && opensacred_rules::undead::puddles(
                            hero.creature,
                            gibs.as_deref().map_or(0, |gibs| gibs.of(hero.creature)),
                        ),
                    no_clip: downed,
                });
            // Dead as its knock-down's fall plays, it is asked no clip: it lies as it fell
            // (`0x53EF2A`, #3465).
            if downed {
                info!("hero: the hero falls in its knock-down");
                continue;
            }
            // Its dying clip rolled as a creature's (`0x53EF90`–`0x53F31D`, #3400), a rider's
            // its death on horseback, which `riding::carry` throws off after it.
            if let Some(dice) = dice.as_deref_mut() {
                let slots: Vec<u16> = clips.dying.iter().map(|&(slot, _)| slot).collect();
                let rides = seat.is_some_and(|seat| seat.ridden().is_some());
                dies.choice = crate::npcs::dying_choice(hero.creature, &slots, rides, &mut dice.0)
                    .unwrap_or(0);
            }
            let index = usize::try_from(dies.choice).unwrap_or(0) % clips.dying.len().max(1);
            if let (Some((mut player, mut transitions)), Some(&(slot, node))) =
                (player, clips.dying.get(index))
            {
                info!("hero: the hero dies by its slot {slot}");
                transitions
                    .play(&mut player, node, BLEND)
                    .set_speed(speed.0);
            }
            info!("hero: the hero falls");
            continue;
        };
        fallen.lain += time.delta_secs();
        // Its puddle at the first tick of lying past its dying clip's end, at once where it
        // plays none (`0x53FC5C`).
        if fallen.puddle && fallen.lain >= opensacred_rules::undead::FIRST_LYING_TICK {
            let index = usize::try_from(dies.choice).unwrap_or(0) % clips.dying.len().max(1);
            let ended = fallen.no_clip
                || match (player.as_ref(), clips.dying.get(index)) {
                    (Some((player, _)), Some(&(_, node))) => player
                        .animation(node)
                        .is_none_or(bevy::animation::ActiveAnimation::is_finished),
                    _ => true,
                };
            if ended {
                fallen.puddle = false;
                commands
                    .entity(entity)
                    .insert(crate::bodies::Puddles(hero.creature));
            }
        }
        if fallen.lain < LIES {
            continue;
        }
        match home.as_ref().and_then(|home| home.0) {
            Some(crate::scripts::Teleport {
                cell: (x, y),
                layer,
                ..
            }) => {
                info!("hero: the hero rises at its home, {x},{y} on floor {layer}");
                body.put(
                    &mut transform,
                    crate::iso::ground(x as f32 + 0.5, y as f32 + 0.5),
                    Arrival::On(Some(layer)),
                );
            }
            None => match hero.floor {
                Some(floor) => body.put(&mut transform, hero.position, Arrival::On(Some(floor))),
                None => {
                    body.teleport(&mut transform, hero.position);
                    // The rise is the engine's teleport (`0x5413ED`), its next step tested.
                    body.just_placed = true;
                    body.engine_puts = body.engine_puts.wrapping_add(1);
                }
            },
        }
        if let Some(mut health) = health {
            health.current = health.most;
        }
        if let Some(pack) = pack.as_deref_mut() {
            let difficulty = difficulty.as_deref().copied().unwrap_or_default();
            // Through the gold's handler where it pays any (`0x53E52C`).
            let toll = difficulty.0.death_toll(pack.gold);
            if toll > 0 {
                pack.add_gold(-i64::from(toll));
                info!("hero: the hero pays {toll} gold as it rises");
            }
        }
        commands.entity(entity).remove::<(Dies, Fallen)>();
        // Its raised dead go as it is brought home (`0x541150`–`0x54137A`, #4047), the hardcore
        // byte `0x182EE50` clear, as a new game of one player clears it and the game makes no
        // hardcore hero.
        commands.trigger(crate::followers::RaisedEnd(entity));
        if let Some((mut player, mut transitions)) = player {
            transitions
                .play(&mut player, clips.idle, BLEND)
                .repeat()
                .set_speed(speed.0);
        }
        body.moving = None;
        // The statistics' resurrections (`0x4246D0`, #1611).
        if let Some(tally) = tally.as_deref_mut() {
            tally.rose();
        }
        info!("hero: the hero rises again");
    }
}

/// Keeps the camera on the hero's point ([`seen_at`]).
pub fn follow(
    bodies: Query<(&Transform, &Body, Has<crate::making::Leap>), Without<Camera>>,
    mut cameras: Query<&mut Transform, crate::iso::Eye<With<Camera>>>,
    heights: Res<Heights>,
) {
    let Some((hero, body, leaping)) = bodies.iter().next() else {
        return;
    };
    let at = seen_at(hero.translation, leaping, body.level(), &heights);
    for mut camera in &mut cameras {
        *camera = iso::view_of(at);
    }
}

/// The hero's point that the view takes, of its place `at` on `level` (`0x44D820`, `0x449950`;
/// docs/re/drawing.md, "A leap's rise"): its place, but on the ground or the floor under it while
/// it flies a leap or a jump (`making::Leap`), whose arc lifts its model alone.
pub(crate) fn seen_at(at: Vec3, leaping: bool, level: Level, heights: &Heights) -> Vec3 {
    if leaping {
        at.with_y(heights.standing(at.x, at.z, level).unwrap_or(at.y))
    } else {
        at
    }
}

/// Despawns the hero of the game left, with its model; its clips go, and the next hero is not
/// ready until its model animates, or has spawned where it has nothing to play.
pub fn leave(mut commands: Commands, bodies: Query<Entity, With<Body>>, mut ready: ResMut<Ready>) {
    for body in &bodies {
        commands.entity(body).despawn();
    }
    commands.remove_resource::<Clips>();
    ready.0 = false;
}

/// The hero: its model and clips, its gait and its run, and the camera following it.
pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ready>()
            .add_observer(still)
            .add_systems(OnEnter(AppState::InGame), load)
            .add_systems(OnExit(AppState::InGame), leave)
            .add_systems(Update, (spawn, animate).chain().in_set(Step::HeroSpawn))
            .add_systems(
                Update,
                (
                    (pace, deafen, steer.in_set(crate::frame::OnWorld))
                        .in_set(Unpaused)
                        .in_set(Control),
                    take_orders.run_if(crate::frame::ticked),
                    land,
                    run,
                    fall,
                )
                    .chain()
                    .in_set(Step::HeroMove),
            )
            // A hero that arrived in this frame lands before the camera looks at it, the sectors
            // of its place in by then (#1650).
            .add_systems(Update, (land, follow).chain().in_set(Step::Follow));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hero_who_dies_on_horseback_plays_the_death_on_horseback() {
        // docs/re/horses.md, "Getting off and being thrown off": the rider's death plays 168,
        // where the model has it, else 173; one on foot falls by 173 or 174.
        use bevy::ecs::system::RunSystemOnce;
        let node = AnimationNodeIndex::new;
        for riding in [true, false] {
            let mut world = World::new();
            world.init_resource::<Time>();
            world.init_resource::<GameSpeed>();
            world.init_resource::<crate::npcs::DyingDice>();
            world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
            let player = world
                .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
                .id();
            let mut clips = Clips::played_by(player);
            clips.dying = vec![
                (opensacred_rules::undead::DYING_A, node(5)),
                (opensacred_rules::horses::DEATH, node(6)),
            ];
            world.insert_resource(clips);
            let horse = world.spawn_empty().id();
            let hero = world
                .spawn((Transform::default(), Body::standing(), Dies::unkilled()))
                .id();
            if riding {
                world.entity_mut(hero).insert(crate::riding::Seat::Riding {
                    horse,
                    speeds: [0.0; 2],
                    offset: Vec3::ZERO,
                });
            }
            world.run_system_once(fall).unwrap();
            let playing = world.get::<AnimationPlayer>(player).unwrap();
            let (played, not) = if riding { (6, 5) } else { (5, 6) };
            assert!(playing.animation(node(played)).is_some(), "{riding}");
            assert!(playing.animation(node(not)).is_none(), "{riding}");
        }
    }

    #[test]
    fn a_hero_is_deaf_in_an_art_that_holds_the_bit_in_its_mounts_clip_and_held() {
        // docs/re/ai.md, "The bit `0x10` of `+0x200`", what sets it and what clears it.
        let mut app = App::new();
        app.add_systems(Update, deafen);
        let world = app.world_mut();
        let foe = world.spawn_empty().id();
        let making = |art| crate::making::Making {
            art,
            target: foe,
            point: None,
            level: None,
        };
        let playing = crate::making::Playing::stand_in(foe);
        let backbreaker = world
            .spawn((Body::standing(), making(1010), playing.clone()))
            .id();
        let thrown = world
            .spawn((Body::standing(), making(1013), playing.clone()))
            .id();
        let ordered = world.spawn((Body::standing(), making(1010))).id();
        let mounting = world
            .spawn((
                Body::standing(),
                crate::riding::Seat::Mounting {
                    horse: foe,
                    left: 1.0,
                },
            ))
            .id();
        let getting_off = world
            .spawn((
                Body::standing(),
                crate::riding::Seat::Dismounting { left: 1.0 },
            ))
            .id();
        // Held by the stone or the cage, it loses the orders given under the hold (#5453).
        let held = world
            .spawn((Body::standing(), crate::hero_held::HeroHeld))
            .id();
        app.update();
        let deaf = |app: &App, hero| app.world().get::<Deaf>(hero).is_some();
        assert!(deaf(&app, backbreaker) && deaf(&app, mounting) && deaf(&app, getting_off));
        assert!(deaf(&app, held));
        // The Gladiator's throw sets no bit, nor an art not yet run.
        assert!(!deaf(&app, thrown) && !deaf(&app, ordered));
        // Its end hears again.
        app.world_mut()
            .entity_mut(backbreaker)
            .remove::<crate::making::Playing>();
        app.update();
        assert!(!deaf(&app, backbreaker));
    }

    #[test]
    fn the_view_stays_on_the_ground_under_a_leap() {
        use opensacred_data::world::{Cell, SIDE, Sector};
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
        let ground = heights.standing(100.0, 100.0, None).expect("the ground");
        // In a leap the hero's model rises on its arc, the view's point not (#4219).
        let flying = Vec3::new(100.0, ground + 40.0, 100.0);
        assert_eq!(
            seen_at(flying, true, None, &heights),
            Vec3::new(100.0, ground, 100.0)
        );
        // Out of one, its place itself, a floor's height or a walk's between two heights.
        assert_eq!(seen_at(flying, false, None, &heights), flying);
    }

    #[test]
    fn a_queue_steers_a_body_short_of_its_target_only() {
        let (far, leg) = (Vec3::new(5000.0, 0.0, 0.0), Vec3::new(1400.0, 0.0, 0.0));
        let mut body = Body::standing();
        body.target = Some(far);
        let planned =
            |to: Vec3| paths::Planned::new(to, to, paths::Course::Straight(Vec2::ZERO), Vec3::ZERO);
        body.course = Some(planned(leg));
        body.steer();
        assert!(body.course.is_none());
        // Its leg its target: its course kept.
        body.course = Some(planned(far));
        body.steer();
        assert!(body.course.is_some());
    }

    #[test]
    fn an_item_worn_takes_off_the_default_of_its_slot() {
        let worn = |slot, model: &str| crate::npcs::Held::worn(slot, 0, model.to_owned(), None);
        let models = |hero: &Hero| -> Vec<String> {
            hero.shown().into_iter().map(|held| held.model).collect()
        };
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        // The Seraphim's hair in the slot 0, her default.
        hero.held = vec![worn(0, "hair")];
        assert_eq!(models(&hero), ["hair"]);
        // A helmet takes it off, an armour leaves it on; both off, it comes back.
        hero.wears = vec![worn(0, "helmet"), worn(1, "armour")];
        assert_eq!(models(&hero), ["helmet", "armour"]);
        hero.wears = vec![worn(1, "armour")];
        assert_eq!(models(&hero), ["hair", "armour"]);
        hero.wears.clear();
        assert_eq!(models(&hero), ["hair"]);
        // A form that shows no items.
        hero.bare = true;
        assert!(models(&hero).is_empty());
    }

    #[test]
    fn game_speed_is_the_balance_variable_of_its_name() {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-speed-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("tables")).unwrap();
        let variable = |name: &str, value: f32| opensacred_data::tables::BalanceVariable {
            name: name.to_owned(),
            offset: 0,
            value: opensacred_data::tables::BalanceValue::F32(value),
        };
        let balance = opensacred_data::tables::Balance {
            variables: vec![variable("GameSpeed", 1.25)],
            ..Default::default()
        };
        std::fs::write(
            dir.join("tables").join(opensacred_data::tables::BALANCE),
            ron::to_string(&balance).unwrap(),
        )
        .unwrap();
        let speed = GameSpeed::read(&crate::tables::Tables::new(&dir)).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(speed.0, 1.25);
    }

    #[test]
    fn a_stair_it_was_sent_to_ends_its_way() {
        let stair = (1105, 991);
        let centre = |(x, y): (i32, i32)| {
            let ground = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
            Vec3::new(ground.x, 0.0, ground.z)
        };
        assert_eq!(paths::cell_of(centre(stair).x, centre(stair).z), stair);
        assert!(sent_to_stair(Some(centre(stair)), stair));
        assert!(!sent_to_stair(Some(centre((1110, 999))), stair));
        assert!(!sent_to_stair(None, stair));
    }

    #[test]
    fn a_hero_landed_in_a_wall_steps_out_to_its_first_walkable_neighbour() {
        // Floor 3 of 17,11's tower about the landing (1135, 747), as the original's `cell-info`
        // read it: the stair down at (1134, 747), the row above closed, the row below open.
        let open = [
            (1136, 747),
            (1137, 747),
            (1134, 748),
            (1135, 748),
            (1136, 748),
        ];
        let walkable = |cell| open.contains(&cell) || cell == (1134, 747);
        let stair = |cell| cell == (1134, 747);
        // The original's hero stood at (1136, 747) 0.16 s later.
        assert_eq!(step_out((1135, 747), walkable, stair), Some((1136, 747)));
        // Never onto a stair, which would take it away again.
        assert_eq!(
            step_out((1135, 747), |cell| cell == (1134, 747), stair),
            None
        );
    }

    #[test]
    fn a_hero_keeps_its_last_steps_gait_as_it_stands() {
        // `+0x1F8`, which its followers take (docs/re/ai.md, "Followers", "Moving").
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        world.init_resource::<Heights>();
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let hero = world
            .spawn((Transform::default(), Body::standing(), Flies))
            .id();
        let mut step = |target: Option<Vec3>, gait: Gait| {
            world.resource_mut::<Hero>().gait = gait;
            world.get_mut::<Body>(hero).unwrap().target = target;
            world.run_system_once(run).unwrap();
            world.get::<Body>(hero).unwrap().gait()
        };
        let far = Some(Vec3::new(1_000.0, 0.0, 0.0));
        assert_eq!(step(None, Gait::Walk), None);
        assert_eq!(step(far, Gait::Run), Some(Gait::Run));
        // Standing, it keeps it whatever Shift says now.
        assert_eq!(step(None, Gait::Walk), Some(Gait::Run));
        assert_eq!(step(far, Gait::Walk), Some(Gait::Walk));
        assert_eq!(step(None, Gait::Run), Some(Gait::Walk));
    }

    /// Whether a hero whose model's scene holds an animation player (`player`), where the hero has
    /// its clips (`clips`), is ready once the scene has spawned, before [`animate`] plays a clip.
    fn ready_once_spawned(player: bool, clips: bool) -> bool {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .register_type::<ChildOf>()
        .register_type::<Children>()
        .register_type::<AnimationPlayer>()
        .init_resource::<Ready>()
        .add_observer(still);
        if clips {
            app.insert_resource(Clips {
                graph: Handle::default(),
                idle: AnimationNodeIndex::new(0),
                stance: None,
                moving: [
                    (Handle::default(), AnimationNodeIndex::new(1)),
                    (Handle::default(), AnimationNodeIndex::new(2)),
                ],
                attacks: Vec::new(),
                bolts: [None, None],
                arts: Vec::new(),
                dying: Vec::new(),
                pickup: None,
                riding: [None, None, None],
                riding_attack: None,
                knocked: None,
                defend: None,
                hit: None,
                soaring: None,
                carried: None,
                player: None,
            });
        }
        app.update();
        let mut scene = World::new();
        let root = scene.spawn_empty().id();
        let mut armature = scene.spawn(ChildOf(root));
        if player {
            armature.insert(AnimationPlayer::default());
        }
        let scene = app
            .world_mut()
            .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
            .add(bevy::world_serialization::WorldAsset::new(scene));
        app.world_mut()
            .spawn((WorldAssetRoot(scene), Body::standing()));
        app.update();
        app.world().resource::<Ready>().0
    }

    #[test]
    fn a_hero_with_nothing_to_play_is_ready_once_its_scene_spawns() {
        // A model without animations (#538), or without the hero's clips.
        assert!(ready_once_spawned(false, false));
        assert!(ready_once_spawned(true, false));
        assert!(ready_once_spawned(false, true));
        // One that animates waits for its player to play the idle clip.
        assert!(!ready_once_spawned(true, true));
    }

    #[test]
    fn a_first_step_after_a_placement_is_refused_onto_a_wall_or_a_triggers_cell() {
        // docs/re/movement.md, "The first step after a placement": onto a cell of the tests'
        // house's mass it is refused, onto the grass not; with no scripts, no trigger refuses it.
        let heights = Heights::house();
        assert!(first_step_refused(&heights, None, (5, 5), None));
        assert!(!first_step_refused(&heights, None, (2, 2), None));
        assert!(!first_step_refused(&heights, None, (5, 5), Some((0, 0, 1))));
        // The object manager's put (the teleport spell's arrival, the Daemon's form ending, the
        // Vampiress's dash) marks nothing; the engine's teleport (a command's, a script's
        // `Teleport`, the rise) marks it, its first step then tested.
        let mut body = Body::standing();
        body.teleport(&mut Transform::default(), Vec3::ZERO);
        assert!(!body.just_placed);
        body.put(&mut Transform::default(), Vec3::ZERO, Arrival::Nearest);
        assert!(body.just_placed);
        // Nor does a later put of the object manager's clear it.
        body.teleport(&mut Transform::default(), Vec3::ZERO);
        assert!(body.just_placed);
    }

    #[test]
    fn a_stop_plays_the_stance_of_its_own_loops_until_another_clip() {
        // docs/re/effects.md, "The arts' streaks": the stop (`0x54E6D0`) plays its stance of the
        // largest float's loops, the queued stance, the walk and the run 10,000 (#5218).
        let node = AnimationNodeIndex::new;
        let (stance, walk) = (node(1), node(2));
        let loops = |player: &AnimationPlayer, node| {
            player
                .animation(node)
                .map(bevy::animation::ActiveAnimation::repeat_mode)
        };
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        let mut play = |player: &mut AnimationPlayer, node, playing, halted| {
            play_looped((player, &mut transitions), node, (playing, halted), 1.0);
        };
        play(&mut player, stance, false, false);
        assert_eq!(loops(&player, stance), Some(RepeatAnimation::Forever));
        // Stopped standing in it, the stance takes the stop's loops where it is.
        if let Some(stance) = player.animation_mut(stance) {
            stance.seek_to(0.5);
        }
        play(&mut player, stance, true, true);
        assert_eq!(
            loops(&player, stance),
            Some(RepeatAnimation::Count(STOP_LOOPS))
        );
        assert_eq!(
            player
                .animation(stance)
                .map(bevy::animation::ActiveAnimation::seek_time),
            Some(0.5)
        );
        // Played on, nothing changes; a walk, then the stance again, for ever.
        play(&mut player, stance, true, false);
        assert_eq!(
            loops(&player, stance),
            Some(RepeatAnimation::Count(STOP_LOOPS))
        );
        play(&mut player, walk, false, false);
        play(&mut player, stance, false, false);
        assert_eq!(loops(&player, stance), Some(RepeatAnimation::Forever));
        // Stopped walking, the stance plays as the stop's.
        play(&mut player, walk, false, false);
        play(&mut player, stance, false, true);
        assert_eq!(
            loops(&player, stance),
            Some(RepeatAnimation::Count(STOP_LOOPS))
        );
        // A stop's body waits for its stance until the system plays it.
        let mut body = Body::standing();
        body.halt();
        assert!(body.halted);
    }

    #[test]
    fn the_hero_stands_in_its_stance_only_when_near_a_hostile() {
        let node = AnimationNodeIndex::new;
        let clips = |stance| Clips {
            graph: Handle::default(),
            idle: node(1),
            stance,
            moving: [(Handle::default(), node(2)), (Handle::default(), node(3))],
            attacks: Vec::new(),
            bolts: [None, None],
            arts: Vec::new(),
            dying: Vec::new(),
            pickup: None,
            riding: [None, None, None],
            riding_attack: None,
            knocked: None,
            defend: None,
            hit: None,
            soaring: None,
            carried: None,
            player: None,
        };
        let with = clips(Some(node(4)));
        assert_eq!(with.node(None, true, (false, false)), node(4));
        assert_eq!(with.node(None, false, (false, false)), node(1));
        // Moving, its gait's clip; a model without a stance, its idle.
        assert_eq!(with.node(Some(Gait::Run), true, (false, false)), node(3));
        assert_eq!(clips(None).node(None, true, (false, false)), node(1));
        // Soaring without the form's clips, its own.
        assert_eq!(with.node(None, true, (false, true)), node(4));
    }

    #[test]
    fn the_hero_takes_its_stance_by_its_look_or_by_a_shoo_until_its_next_look() {
        // docs/re/ai.md, "Children and jugglers": a shoo sets the stance's bit with no hostile
        // near, which the look sets within 350 of the nearest.
        let mut nearest = crate::crowd::Nearest::default();
        assert!(in_stance(&nearest, None, true));
        assert!(!in_stance(&nearest, None, false));
        nearest.found = true;
        nearest.distance = 200.0;
        assert!(in_stance(&nearest, None, false));
        nearest.distance = 350.0;
        assert!(!in_stance(&nearest, None, false));
        assert!(in_stance(&nearest, None, true));
    }

    #[test]
    fn the_daemon_soars_in_his_forms_clips_but_riding() {
        let node = AnimationNodeIndex::new;
        let mut clips = Clips {
            graph: Handle::default(),
            idle: node(1),
            stance: Some(node(4)),
            moving: [(Handle::default(), node(2)), (Handle::default(), node(3))],
            attacks: Vec::new(),
            bolts: [None, None],
            arts: Vec::new(),
            dying: Vec::new(),
            pickup: None,
            riding: [None, Some((node(9), Handle::default())), None],
            riding_attack: None,
            knocked: None,
            defend: None,
            hit: None,
            soaring: Some(Soaring {
                stand: node(5),
                moving: (node(6), Handle::default()),
                moving_name: "DAEM_ATTACK_SPECIAL05".to_owned(),
                strike: (node(7), Handle::default(), [0.27, 0.0]),
            }),
            carried: None,
            player: None,
        };
        // Standing, in a fight or not, his form's stance; moving at either gait, its move.
        for fight in [false, true] {
            assert_eq!(clips.node(None, fight, (false, true)), node(5));
        }
        for gait in [Gait::Walk, Gait::Run] {
            assert_eq!(clips.node(Some(gait), false, (false, true)), node(6));
        }
        // Riding, the ride first; out of the form, his own.
        assert_eq!(clips.node(None, false, (true, true)), node(9));
        assert_eq!(clips.node(Some(Gait::Walk), false, (false, false)), node(2));
        // The steps time the moving clip in play: the form's, by its name, while it holds
        // (#3928), else the walk's or the run's, whose names the footsteps hold.
        for gait in [Gait::Walk, Gait::Run] {
            let (_, played, name) = clips.moving(gait, true);
            assert_eq!((played, name), (node(6), Some("DAEM_ATTACK_SPECIAL05")));
        }
        assert_eq!(clips.moving(Gait::Walk, false).1, node(2));
        assert_eq!(clips.moving(Gait::Run, false).1, node(3));
        assert_eq!(clips.moving(Gait::Run, false).2, None);
        // His charge runs by his running clip: his form's while it holds.
        assert_eq!(clips.running(true).0, node(6));
        assert_eq!(clips.running(false).0, node(3));
        clips.soaring = None;
        assert_eq!(clips.running(true).0, node(3));
        // A model without the form's clips steps by its own walk.
        assert_eq!(clips.moving(Gait::Walk, true).1, node(2));
    }

    #[test]
    fn an_effect_50_makes_the_daemon_soar_whatever_its_key() {
        use opensacred_rules::fight::Effect;
        assert!(!soaring(None));
        let mut effects = crate::effects::Effects::default();
        assert!(!soaring(Some(&effects)));
        let mut formed = Effect::new(opensacred_rules::arts::FORMED, 0.0);
        formed.art = opensacred_rules::arts::DAEMON_FORM;
        effects.add(formed, 10.0);
        assert!(soaring(Some(&effects)));
    }
}
