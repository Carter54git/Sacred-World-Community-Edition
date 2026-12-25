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

use crate::fixed_step::LoadTracked as _;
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
    /// times [`GameSpeed`] (`0x4F75F0`, docs/re/movement.md, "The speed"; kept as floats,
    /// docs/decisions/movement.md, "Walk and run speeds kept as floats").
    pub speeds: [f32; 2],
    /// The form's base walk and run speeds from `Creature.pak` (`+0x26`, `+0x28`), kept so
    /// [`Self::set_pace`] recomputes [`Self::speeds`] whenever [`Self::pace`] changes (#6119).
    base_speeds: [u16; 2],
    /// `Balance.bin`'s `GameSpeed` factor applied alongside [`Self::pace`] in [`Self::speeds`].
    game_speed: f32,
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
    /// Its talk clip, the slot 177 (`*_TALK_A`, `0x52AB70`), played on foot while talking
    /// (`forms::Clips::talk`).
    pub talk: Option<String>,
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
            base_speeds: [70, 180],
            game_speed: 1.0,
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
            talk: None,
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
        self.talk.clone_from(&form.clips.talk);
        self.soaring.clone_from(&form.clips.soaring);
        self.gltf = Some(assets.load_tracked(self.model.clone()));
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

    /// Sets the hero's base walk/run speeds, `GameSpeed`, and `pace`, updating [`Self::speeds`]
    /// (`0x4F75F0`; docs/decisions/movement.md, "Walk and run speeds kept as floats").
    pub(crate) fn set_speeds(&mut self, base_speeds: [u16; 2], game_speed: f32, pace: f32) {
        self.base_speeds = base_speeds;
        self.game_speed = game_speed;
        self.pace = pace;
        self.speeds = base_speeds.map(|s| f32::from(s) * pace * game_speed);
    }

    /// Updates [`Self::pace`] and recomputes [`Self::speeds`] from the stored base speeds and
    /// `GameSpeed` (`0x4F75F0`, #6119, #6118).
    pub(crate) fn set_pace(&mut self, pace: f32) {
        self.pace = pace;
        self.speeds = self
            .base_speeds
            .map(|s| f32::from(s) * pace * self.game_speed);
    }

    /// The handle of the hero's glTF asset once loading, for on-demand script clips.
    pub(crate) fn gltf(&self) -> Option<&Handle<Gltf>> {
        self.gltf.as_ref()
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
/// Blend duration in seconds when entering the hero's slot 177 (`*_TALK_A`) clip (`0x52AB70`).
const TALK_BLEND: f32 = 0.25;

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
    /// Whether [`Self::steer`] cleared a searched course (`>= 3` cells) so the next leg search
    /// forces window search (`0x4FABE0` last argument 1) instead of retrying a straight line.
    steered_searched: bool,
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
            steered_searched: false,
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

    /// A body moving at `gait`, for the tests.
    #[cfg(test)]
    pub(crate) fn moving_with(gait: Gait) -> Self {
        Body {
            moving: Some(gait),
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

    /// Where its order still to take sends it, and whether it was stopped as the original's stop
    /// does ([`Body::halt`]), for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn order_and_halt(&self) -> (Option<Vec3>, bool) {
        (self.order.map(|(target, ..)| target), self.halted)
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
    /// Preserves [`paths::Planned::searched`] so a 3+-cell course keeps forcing window search
    /// (`0x4FABE0` last argument 1).
    pub fn steer(&mut self) {
        if let Some(planned) = self.course.as_ref()
            && Some(planned.leg) != self.target
        {
            self.steered_searched |= planned.searched();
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
        self.steered_searched = false;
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
        self.steered_searched = false;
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
        self.steered_searched = false;
        self.level = None;
        self.climbed = false;
        self.unplaced = true;
        self.landing = None;
        self.pinned = None;
        self.backwards = false;
        self.placed = self.placed.wrapping_add(1);
    }

    /// Puts it at `position` with requested `level` resolved through `0x5FCCB0`
    /// ([`Heights::put_at`]; docs/re/movement.md, "Changing layers", "The first step after a
    /// placement"): preserves or switches building floors, applies entrance/exit/stair
    /// transitions, sets `just_placed` on nibbles 3 or 5 to 10 (without clearing an existing
    /// mark), and updates vertical height when `position`'s sector is loaded.
    pub fn teleport_at(
        &mut self,
        transform: &mut Transform,
        position: Vec3,
        level: Level,
        heights: &Heights,
    ) {
        self.teleport(transform, position);
        let cell = paths::cell_of(position.x, position.z);
        let put = heights.put_at(cell, level, false);
        if put.cell != cell {
            let shift = iso::ground((put.cell.0 - cell.0) as f32, (put.cell.1 - cell.1) as f32);
            transform.translation += shift.with_y(0.0);
        }
        if let Some(y) =
            heights.standing(transform.translation.x, transform.translation.z, put.level)
        {
            transform.translation.y = y;
            self.unplaced = false;
        }
        self.level = put.level;
        self.climbed = put.climbed;
        self.just_placed |= put.just_placed;
    }

    /// Runs an intermediate `0x5FCCB0` put at world `[x, z]` from `level` (as the Vampiress's
    /// dash does at every 30th step, `0x50F7ED`; docs/re/movement.md, "The first step after a
    /// placement"), preserving any `just_placed` flag set on nibbles 3 or 5 to 10.
    pub fn step_put(&mut self, heights: &Heights, point: [f32; 2], level: Level) {
        let cell = paths::cell_of(point[0], point[1]);
        let put = heights.put_at(cell, level, false);
        self.just_placed |= put.just_placed;
    }

    /// Puts it at `position` by a command (`cell`, `sector`), a script's `Teleport` or its rise at
    /// its home, going nowhere: it lands on the cell there as `arrival` says once the sectors
    /// about it are in ([`land`]), and its next step is tested, as after the engine's teleport
    /// (`sdk_ENGINE_TP`, `0x54D9D0`; docs/decisions/netscript.md, "Hero's script teleports land on
    /// their cell").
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
    /// The fight stance's node and clip, where the model has one.
    stance: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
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
    /// The talk clip's node and clip (`*_TALK_A`, slot 177, `0x52AB70`).
    pub talk: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The Daemon's clips in the form of 1094, where the model has them (#3887).
    pub soaring: Option<Soaring>,
    /// The clip that an art played as the clips were made anew for the same model, where they
    /// lack it, so that the art plays it on to its end (1013's throw takes the weapon out of the
    /// hands, #4203).
    carried: Option<(AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The clips of slots that the scripts' `PlayAnim`s played on the hero, added to its graph as
    /// they come (`0x4A2550`, `0x544B6A`).
    scripted: std::collections::HashMap<u16, (AnimationNodeIndex, Handle<AnimationClip>)>,
    /// The entity of the model's animation player.
    pub player: Option<Entity>,
}

impl Clips {
    /// The node and clip of the motion slot `slot` on the hero's model in its graph, added on
    /// first use (`0x4A2550`, `0x544B6A`); none where the model lacks the slot.
    pub(crate) fn script_clip(
        &mut self,
        slot: u16,
        model: &str,
        gltf: &Handle<Gltf>,
        data: &crate::npcs::Npcs,
        (gltfs, graphs): (&Assets<Gltf>, &mut Assets<AnimationGraph>),
    ) -> Option<(AnimationNodeIndex, Handle<AnimationClip>)> {
        if let Some(scripted) = self.scripted.get(&slot) {
            return Some(scripted.clone());
        }
        let name = data.slot_name(model, slot)?;
        let handle = gltfs.get(gltf)?.named_animations.get(name)?.clone();
        let mut graph_asset = graphs.get_mut(&self.graph)?;
        let root = graph_asset.root;
        let added = (graph_asset.add_clip(handle.clone(), 1.0, root), handle);
        self.scripted.insert(slot, added.clone());
        Some(added)
    }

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
            talk: None,
            soaring: None,
            carried: None,
            scripted: std::collections::HashMap::new(),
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

    /// Attaches a fight stance node and clip, for tests of arts that land into it.
    #[cfg(test)]
    pub(crate) fn with_stance(
        mut self,
        node: AnimationNodeIndex,
        clip: Handle<AnimationClip>,
    ) -> Self {
        self.stance = Some((node, clip));
        self
    }

    /// The hero's fight stance node and clip (`motions::Slots::stance`), where the model has one.
    pub(crate) fn fight_stance(&self) -> Option<(AnimationNodeIndex, Handle<AnimationClip>)> {
        self.stance.clone()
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
            .chain(self.stance.iter().map(|(node, clip)| (*node, clip)))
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
        match (moving, &self.stance) {
            (Some(gait), _) => self.of(gait).1,
            (None, Some((stance, _))) if fight => *stance,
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
    hero.gltf = Some(assets.load_tracked(hero.model.clone()));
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
        clips.extend(stance.clone());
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
        // The talk clip, slot 177 (`*_TALK_A`, `0x52AB70`), after it.
        let talk = hero.talk.clone().and_then(|name| clip(&name));
        let talk_at = clips.len();
        clips.extend(talk.iter().cloned());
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
        let talk = talk.and_then(|clip| Some((*nodes.get(talk_at)?, clip)));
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
            stance: stance.map(|clip| (nodes[3], clip)),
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
            talk,
            soaring,
            carried: carried.and_then(|clip| Some((*nodes.get(carried_at)?, clip))),
            scripted: std::collections::HashMap::new(),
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
            steered_searched: false,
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

/// Resolves a screen ray into a world order point and floor level (`0x617030`,
/// docs/re/movement.md, "The cursor's point"): picks the walkable cell under `ray` (`pick::pick`)
/// and applies `bin/treppe.bin` stair/teleport remapping ([`clicked`]), or falls back to height
/// `0.0` on the ground floor (`None`) when nothing walkable is picked.
pub(crate) fn order_target(
    ray: Ray3d,
    heights: &Heights,
    buildings: &crate::buildings::Buildings,
    tables: Option<&crate::tables::Tables>,
    (y, level): (f32, Level),
) -> (Vec3, Level) {
    match crate::pick::pick(ray, heights, buildings, (y, level)) {
        Some(picked) => clicked(&picked, heights, tables),
        None => (crate::pick::at_height(ray, 0.0), None),
    }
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
/// for ([`clicked`]); where it picks none, the point of the cursor's line of sight at ground
/// height 0 ([`order_target`]). A press orders it once; held past 0.4 s, [`steer_held`] orders it
/// again at every tick while moving (`0x60F130`, #640). A [`Deaf`] hero takes none.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub fn steer(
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
    if !buttons.just_pressed(MouseButton::Left) || aim.0 {
        return;
    }
    let Some(cursor) = pointer.0 else {
        return;
    };
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    let tables = data.as_deref().map(|data| &data.0.tables);
    for (transform, mut body) in &mut bodies {
        let height = transform.translation.y;
        let (point, level) = order_target(ray, &heights, &buildings, tables, (height, body.level));
        body.send_onto(point, level);
    }
}

/// Posts walk orders to the cursor's point while the left mouse button is held past [`HELD`]
/// (0.4 s), gated on world ticks (`WorldTick`), after [`take_orders`] and [`run`] so the order
/// stands for the next tick's `crowd::look`, and only while the hero is moving (`body.moving` is
/// `Some`, action 1 in `0x547060`, `0x60F130`; docs/re/movement.md, "The hero's orders and its
/// stop").
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub fn steer_held(
    time: Res<Time>,
    tick: Res<crate::frame::WorldTick>,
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
    if !buttons.pressed(MouseButton::Left) || aim.0 || buttons.just_pressed(MouseButton::Left) {
        *held = 0.0;
        return;
    }
    *held += time.delta_secs();
    if *held <= HELD || tick.seconds.is_none() {
        return;
    }
    let Some(cursor) = pointer.0 else {
        return;
    };
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    let tables = data.as_deref().map(|data| &data.0.tables);
    for (transform, mut body) in &mut bodies {
        if body.moving.is_none() {
            continue;
        }
        let height = transform.translation.y;
        let (point, level) = order_target(ray, &heights, &buildings, tables, (height, body.level));
        body.send_onto(point, level);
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
            body.steered_searched = false;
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

/// How the hero tests step passability (`0x4F7E10`, `0x4EBCA0`, `0x54A6D0`): whether mounted,
/// trampling, unseen, able to wade in Daemon form 1094, and holding a stamped `Popup` dialogue
/// (`+0x245 > 0`, `0x5498F0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HeroPass {
    pub entity: Entity,
    pub riding: bool,
    pub charging: bool,
    pub unseen: bool,
    pub wades: bool,
    pub popup_stamped: bool,
}

impl HeroPass {
    /// Default unmounted hero passability (not riding, not trampling, not unseen, not wading, no
    /// stamped `Popup` dialogue).
    pub(crate) fn on_foot(entity: Entity) -> Self {
        Self {
            entity,
            riding: false,
            charging: false,
            unseen: false,
            wades: false,
            popup_stamped: false,
        }
    }

    /// Builds [`HeroPass`] from the hero's components and whether its ridden horse tramples.
    pub(crate) fn of(
        entity: Entity,
        kind: Option<u32>,
        (seat, charging, effects): (
            Option<&crate::riding::Seat>,
            bool,
            Option<&crate::effects::Effects>,
        ),
        (unseen, holding, activity, popup_stamped): (
            Option<&crate::spells::Unseen>,
            Option<&crate::fight::Holding>,
            opensacred_rules::ways::UnseenActivity,
            bool,
        ),
    ) -> Self {
        let riding = seat.is_some_and(|seat| seat.ridden().is_some());
        let unseen = !riding && crate::ai::unseen_hero(kind, (unseen, holding), activity);
        // The Daemon in her form of 1094 wades on foot only (`0x4EBCA0` at `0x4EBD62`; a ridden
        // horse never wades).
        let wades = !riding
            && effects.is_some_and(|effects| effects.holds_any(&[opensacred_rules::arts::FORM]));
        Self {
            entity,
            riding,
            charging,
            unseen,
            wades,
            popup_stamped,
        }
    }

    /// Reads [`HeroPass`] for `entity` directly from `world`.
    pub(crate) fn from_world(world: &World, entity: Entity) -> Self {
        let kind = world.get_resource::<Hero>().map(|hero| hero.creature);
        let Ok(hero) = world.get_entity(entity) else {
            return Self::on_foot(entity);
        };
        let seat = hero.get::<crate::riding::Seat>();
        let charging = seat
            .and_then(crate::riding::Seat::ridden)
            .is_some_and(|horse| world.get::<crate::trample::Trampling>(horse).is_some());
        let talking = hero.get::<crate::talk::Talking>();
        let activity = crate::ai::hero_activity(
            hero.contains::<crate::attack::Striking>(),
            hero.get::<crate::attack::Attack>(),
            hero.get::<crate::making::Making>(),
            hero.contains::<crate::making::Playing>(),
            talking,
        );
        let popup_stamped = talking.is_some_and(|talk| talk.is_hero_popup(entity));
        Self::of(
            entity,
            kind,
            (seat, charging, hero.get::<crate::effects::Effects>()),
            (
                hero.get::<crate::spells::Unseen>(),
                hero.get::<crate::fight::Holding>(),
                activity,
                popup_stamped,
            ),
        )
    }

    /// Whether living creatures do not stop this hero's steps (trampling, or unseen on foot).
    pub(crate) fn through(self) -> bool {
        self.charging || (!self.riding && self.unseen)
    }

    /// Whether terrain and triggers at `(cell, level)` allow this hero to stand/step
    /// (`0x4EBCA0`, `0x4F7E10` rider bar).
    pub(crate) fn open(self, heights: &Heights, cell: paths::Cell, level: Level) -> bool {
        (heights.walkable_on(cell, level) || (self.wades && heights.wadable_on(cell, level)))
            && !(self.riding && heights.barred_to_riders(cell, level))
    }

    /// Whether this hero may step through `(cell, level)` across both terrain and `crowd`.
    pub(crate) fn passes(
        self,
        heights: &Heights,
        crowd: Option<&crate::crowd::Crowd>,
        cell: paths::Cell,
        level: Level,
    ) -> bool {
        self.open(heights, cell, level)
            && (self.through()
                || crowd.is_none_or(|crowd| {
                    !crowd.stops_hero_stamped(
                        cell,
                        level,
                        self.entity,
                        (self.riding, self.popup_stamped),
                    )
                }))
    }

    /// [`Self::passes`] sparing `goal` (`0x4FCC80` with target id at `+0x259`).
    pub(crate) fn passes_but(
        self,
        heights: &Heights,
        crowd: Option<&crate::crowd::Crowd>,
        cell: paths::Cell,
        level: Level,
        goal: Entity,
    ) -> bool {
        self.open(heights, cell, level)
            && (self.through()
                || crowd.is_none_or(|crowd| {
                    !crowd.stops_hero_but_stamped(
                        cell,
                        level,
                        (self.entity, self.riding, self.popup_stamped),
                        goal,
                    )
                }))
    }
}

/// System parameter reading [`HeroPass`] for any hero entity without conflicting with systems
/// that mutate `Body`, `Transform`, or interaction markers.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct HeroPasses<'w, 's> {
    hero: Option<Res<'w, Hero>>,
    #[expect(
        clippy::type_complexity,
        reason = "a Bevy query reading the hero's passability components"
    )]
    states: Query<
        'w,
        's,
        (
            Option<&'static crate::riding::Seat>,
            Option<&'static crate::effects::Effects>,
            Option<&'static crate::spells::Unseen>,
            Option<&'static crate::fight::Holding>,
            (
                Has<crate::attack::Striking>,
                Option<&'static crate::attack::Attack>,
                Option<&'static crate::making::Making>,
                Has<crate::making::Playing>,
                Option<&'static crate::talk::Talking>,
            ),
        ),
        With<Body>,
    >,
    tramplers: Query<'w, 's, (), With<crate::trample::Trampling>>,
}

impl HeroPasses<'_, '_> {
    /// Returns [`HeroPass`] for hero `entity`.
    pub(crate) fn of(&self, entity: Entity) -> HeroPass {
        let kind = self.hero.as_deref().map(|hero| hero.creature);
        let Ok((seat, effects, unseen, holding, (striking, attack, making, playing, talking))) =
            self.states.get(entity)
        else {
            return HeroPass::on_foot(entity);
        };
        let charging = seat
            .and_then(crate::riding::Seat::ridden)
            .is_some_and(|horse| self.tramplers.contains(horse));
        let activity = crate::ai::hero_activity(striking, attack, making, playing, talking);
        let popup_stamped = talking.is_some_and(|talk| talk.is_hero_popup(entity));
        HeroPass::of(
            entity,
            kind,
            (seat, charging, effects),
            (unseen, holding, activity, popup_stamped),
        )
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
            Option<&crate::talk::Talking>,
            Has<crate::npcs::ScriptClip>,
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
                    Has<crate::doors::Opens>,
                    Has<crate::containers::Opens>,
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
            Option<&crate::making::Making>,
        ),
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    speed: Res<GameSpeed>,
    tramplers: Query<(), With<crate::trample::Trampling>>,
    (mut commands, doors, live, mut retry_rng, graphs, factors): (
        Commands,
        Res<crate::doors::ClosedDoors>,
        Option<NonSend<crate::scripts::Live>>,
        Local<Option<opensacred_rules::spawning::Rng>>,
        Option<Res<Assets<AnimationGraph>>>,
        Option<Res<crate::motions::Factors>>,
    ),
) {
    let retry_rng = retry_rng.get_or_insert_with(|| crate::seed::dice(0x6162));
    for (
        me,
        mut transform,
        mut body,
        (striking, defending, shooed, talking, script_clip),
        (
            making,
            picking,
            collects,
            (held, seat, (downed, pushed, knock_held, leaping, opens_door, opens_container)),
        ),
        dying,
        flies,
        (effects, holding, unseen, attack, ordering),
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
        // creature stops it (`0x4F75F0`, `0x4F7E10`, `0x5FCCB0`; docs/decisions/movement.md,
        // "Riding hero steers its horse").
        let mount = seat.and_then(crate::riding::Seat::speeds);
        let riding = mount.is_some();
        // Its horse trampling, no living creature stops its steps (`+0x2B7` bit `0x10`,
        // `trample`).
        let charging = seat
            .and_then(crate::riding::Seat::ridden)
            .is_some_and(|horse| tramplers.contains(horse));
        let activity = crate::ai::hero_activity(striking, attack, ordering, making, talking);
        let popup_stamped = talking.is_some_and(|talk| talk.is_hero_popup(me));
        let pass = HeroPass::of(
            me,
            Some(hero.creature),
            (seat, charging, effects),
            (unseen, holding, activity, popup_stamped),
        );
        let through = pass.through();
        let pace = mount.map_or_else(
            || hero.speed(),
            |[walk, run]| match hero.gait {
                Gait::Walk => walk,
                Gait::Run => run,
            },
        );
        let picking = picking || collects.is_some_and(crate::pickup::Collects::picks_up);
        let wades = pass.wades;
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
            if !riding && body.pinned.is_none() {
                if heights.loaded(cell) && (body.level.is_some() || body.landing.is_none()) {
                    body.level = heights.flown_level(cell, body.level);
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
            if !riding
                && !body.climbed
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
                // A landing it may not walk on, a bad stair's: it steps out at once onto the first
                // neighbour it may walk on (docs/decisions/movement.md, "Stairs that land in a wall
                // stepped out of at once").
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
                    body.steered_searched = false;
                    // Its step out is the landing's own, which no first step's test refuses.
                    body.just_placed = false;
                }
            }
            let level = body.level;
            if let Some(mut target) = body.target {
                // A cell it may step into: walkable, or one the Daemon wades over in her form, or
                // on foot a closed door's that it opens as it comes (`doors::ClosedDoors`;
                // docs/decisions/movement.md, "Hero opens the doors on its way"), no object and no
                // hostile creature in it.
                let open = |cell, at| {
                    (heights.walkable_on(cell, at)
                        || (wades && heights.wadable_on(cell, at))
                        || (!riding && doors.at(cell, at).is_some()))
                        && !(riding && heights.barred_to_riders(cell, at))
                };
                let free = |cell, at| {
                    open(cell, at)
                        && !(!through
                            && crowd.stops_hero_stamped(cell, at, me, (riding, pass.popup_stamped)))
                };
                // Round what blocks the way and through the doors, on the course found as it took
                // its order, found anew off it (a stair's landing); straight on toward a target
                // that cannot be reached, up to what blocks it.
                // From where it stands it climbs no more: the stair it stands on, if any, it has
                // climbed already or arrived on.
                // The level it walks onto, as it will stand on it: through the target cell's
                // entrance or exit on foot, as the creatures' (`npcs::walk`, #1438); a horse never
                // transitions across entrances or exits (`0x5FCCB0`).
                let target_cell = paths::cell_of(target.x, target.z);
                let onto = body.onto.map(|onto| {
                    if riding {
                        return onto;
                    }
                    let at = heights.transition(target_cell, onto);
                    if heights.floor(at).is_some() {
                        heights.on_floor(target_cell, heights.floor_number(at))
                    } else {
                        at
                    }
                });
                // A target beyond 25 cells along an axis it heads for a leg at a time, brought
                // nearer along the line to the farthest cell within 26 (`k` from 27 down to 2)
                // that it may stand on, on the target's floor of the building there, else on the
                // ground (`0x4FABE0`'s test `0x4EBCA0` of `0x6354D0`'s floor; chaining legs past
                // 25 cells, docs/decisions/movement.md, "Walks beyond 25 cells chain their legs"):
                // from a building's floor its way so leaves the building rather than ending at its
                // wall.
                let floor = heights.floor_number(onto.unwrap_or(level));
                let level_at = |cell| heights.on_floor(cell, floor);
                // Its place on its way, at its level and its floor number.
                let start = (level, heights.floor_number(level), false);
                // Its way searched from where it stands for a leg brought nearer, or, searched
                // again, for the point that `old` was searched for, `old` kept where the search
                // finds one alike (`paths::Planned::again`; docs/decisions/movement.md, "Walking
                // the way by straight lines").
                let plan = |here: Vec3,
                            target: Vec3,
                            old: Option<paths::Planned<Floored>>,
                            force_window: bool| {
                    let here_cell = paths::cell_of(here.x, here.z);
                    let to_cell = paths::cell_of(target.x, target.z);
                    if !opensacred_rules::ways::in_world(here_cell)
                        || !opensacred_rules::ways::in_world(to_cell)
                    {
                        return None;
                    }
                    let leg = old.as_ref().map_or_else(
                        || paths::leg(here, target, |cell| open(cell, level_at(cell))),
                        |old| old.sought,
                    );
                    let line = !force_window && old.as_ref().is_none_or(|old| !old.searched());
                    let end = paths::cell_of(leg.x, leg.z);
                    // The level it heads for at the leg's end, and the floor number that level
                    // is, the goal's floor of the search over floor numbers: a target's cell on
                    // the ground at the floor number, where no building has that floor, is on
                    // the ground's (docs/decisions/movement.md, "The search's goal on the ground").
                    let at = level_at(end);
                    let goal = heights.floor_number(at);
                    let neighbours = |place| {
                        let mut next = heights.floored_neighbours(place, (start.1, goal), open);
                        next.retain(|&(cell, (at, ..))| {
                            !(!through
                                && crowd.stops_hero_stamped(
                                    cell,
                                    at,
                                    me,
                                    (riding, pass.popup_stamped),
                                ))
                        });
                        next
                    };
                    // A cell it may not step into, a container's or a hostile creature's, it
                    // goes round what is between them to the first cell beside it that its way
                    // reaches (`0x4F8560`, `0x4F8AF0`, #1877); beside it already on the target's
                    // floor, it stops where it stands (`0x4F8560`, `0x4FB3B0`).
                    let found =
                        match paths::goal(here_cell, end, start.1 == goal, |cell| free(cell, at)) {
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
                            paths::Goal::Beside => Some(paths::Planned::new(
                                leg,
                                here,
                                paths::Course::Way(vec![(here_cell, start)], None),
                                here,
                            )),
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
                let at_leg = |planned: &Option<paths::Planned<Floored>>, target: Vec3| {
                    planned.as_ref().is_some_and(|planned| {
                        !planned.fallback
                            && planned.sought != target
                            && (planned.leg - here).with_y(0.0).length() <= ARRIVED
                    })
                };
                // Searched as it takes its order and at a leg's end short of its target, and
                // again at the world's ticks as it moves (`0x4F4770`, #2175).
                let mut searched = true;
                let leg_end = at_leg(&body.course, target);
                if body.course.is_none() || leg_end {
                    let force_window = std::mem::take(&mut body.steered_searched);
                    let mut found = plan(here, target, None, force_window);
                    // `0x4F562E`: on initial order search failure in AI states 2 and 4 (ground
                    // click / queued walk or melee attack, excluding state 1/8/10/12), retry once
                    // with the target moved by `rand() % 101 - 50` along each axis.
                    let ranged_attack = attack.is_some_and(|a| a.target().is_some())
                        && holding.is_some_and(|h| h.0.ranged);
                    let retry_eligible = !leg_end
                        && !opens_door
                        && !opens_container
                        && talking.is_none()
                        && collects.is_none()
                        && !ranged_attack;
                    if found.is_none() && retry_eligible {
                        let (dx, dz) = opensacred_rules::ways::order_retry_offset(
                            retry_rng.below(101),
                            retry_rng.below(101),
                        );
                        let jittered = Vec3::new(target.x + dx, target.y, target.z + dz);
                        if let Some(retried) = plan(here, jittered, None, force_window) {
                            target = jittered;
                            body.target = Some(jittered);
                            found = Some(retried);
                        }
                    }
                    body.course =
                        Some(found.unwrap_or_else(|| paths::Planned::unreachable(target, here)));
                } else if let (Some(seconds), Some(planned)) = (tick.seconds, body.course.as_mut())
                    && planned.due(
                        paths::cell_of(here.x, here.z),
                        seconds,
                        paths::PLAYERS_AGAIN,
                    )
                {
                    body.course = Some(
                        plan(here, target, body.course.take(), false)
                            .unwrap_or_else(|| paths::Planned::unreachable(target, here)),
                    );
                } else {
                    searched = false;
                }
                let mut step = follow(&mut body.course);
                if step.is_none()
                    && body
                        .course
                        .as_ref()
                        .is_some_and(|planned| !planned.is_unreachable())
                {
                    body.course = Some(
                        plan(here, target, None, false)
                            .unwrap_or_else(|| paths::Planned::unreachable(target, here)),
                    );
                    searched = true;
                    step = follow(&mut body.course);
                }
                // Its way's next step no longer clear: searched again at once, where it was not
                // in this frame, as a step it may not take is (below; docs/decisions/movement.md,
                // "Walking the way by straight lines").
                if matches!(step, Some(paths::Step::Blocked)) && !searched {
                    body.course = Some(
                        plan(here, target, body.course.take(), false)
                            .unwrap_or_else(|| paths::Planned::unreachable(target, here)),
                    );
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
                let stop_at = body
                    .course
                    .as_ref()
                    .filter(|planned| !planned.fallback && planned.sought == target)
                    .map_or(target, |planned| planned.leg);
                let left = (stop_at - here).with_y(0.0).length();
                // There on the target's level, or as near as it gets to one it cannot reach.
                let on_level = !reachable || onto.is_none_or(|onto| onto == body.level);
                if left <= ARRIVED && on_level {
                    body.arrives();
                } else if distance <= f32::EPSILON {
                    // Through a door: on, the next frame.
                    moving = body.moving;
                } else {
                    // Frame delta is capped globally at 0.25 s by Bevy's virtual clock
                    // (docs/decisions/movement.md, "Frame delta capped globally at 0.25 s").
                    let mut position = paths::advance(from, toward, here, pace * time.delta_secs());
                    // A step along one axis tests the destination cell alone (`0x593CE0`); a
                    // diagonal or >1-cell step walks every cell along its line (`0x5961F5`,
                    // `0x4F7DD0`), stopping at the centre of any teleport or floor-change cell
                    // (`0x596340`) and never stepping across closed cells or doors (`0x596394`).
                    let (from, mut into) = (
                        paths::cell_of(here.x, here.z),
                        paths::cell_of(position.x, position.z),
                    );
                    let cell_level = |c| {
                        heights
                            .floor(body.level)
                            .map_or(Some(body.level), |(_, f)| {
                                heights.line_level(c, usize::from(f))
                            })
                    };
                    let step_check = opensacred_rules::ways::step_cells(
                        from,
                        into,
                        |c| {
                            cell_level(c).is_some_and(|at| {
                                free(c, at) && (riding || doors.at(c, at).is_none())
                            })
                        },
                        |c| {
                            cell_level(c)
                                .and_then(|at| heights.nibble(c, at))
                                .is_some_and(|n| matches!(n, 3 | 5..=10))
                        },
                    );
                    if let opensacred_rules::ways::StepCheck::StopAt(stop) = step_check {
                        let p = paths::centre(stop);
                        position = Vec3::new(p.x, here.y, p.y);
                        into = stop;
                    }
                    let blocked_at = match step_check {
                        opensacred_rules::ways::StepCheck::Blocked(hit) => Some(hit),
                        _ => None,
                    };
                    let door = blocked_at
                        .filter(|_| !riding)
                        .and_then(|hit| cell_level(hit).and_then(|at| doors.at(hit, at)));
                    if let Some(door) = door {
                        // A closed door on its way: it stands this frame and opens it as a hero,
                        // and goes on once its cells are free (docs/decisions/movement.md, "Hero
                        // opens the doors on its way").
                        commands
                            .entity(door)
                            .insert(crate::npcs::Swing::by_hero(true));
                        moving = body.moving;
                    } else if blocked_at.is_some() {
                        if searched {
                            body.arrives();
                        } else {
                            body.course = plan(here, target, body.course.take(), false);
                            moving = body.moving;
                        }
                    } else if position.xz() != here.xz()
                        && std::mem::take(&mut body.just_placed)
                        && first_step_refused(&heights, live.as_deref(), from, into, body.level)
                    {
                        // Its first step after a placement onto such a cell is refused, and it
                        // stops (`0x593CE0`, `0x54E6D0(1, 0)`), clearing its pending orders.
                        body.halt();
                        commands.entity(me).remove::<(
                            crate::attack::Attack,
                            crate::making::Making,
                            crate::containers::Opens,
                            crate::doors::Opens,
                            crate::pickup::Picks,
                            crate::stashes::Searches,
                        )>();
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
        if striking || making || picking || dying || script_clip || (defending && moving.is_none())
        {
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
        // Hero action 7 plays slot 177 (`*_TALK_A`, blend 0.25 s) on foot while a talk is open
        // (`0x52AB70`), falling back to the standing clip when mounted or lacking slot 177.
        let clip_factor = |node| {
            factors.as_deref().map_or(1.0, |factors| {
                factors.of_node(graphs.as_deref(), &clips.graph, node)
            })
        };
        if moving.is_none()
            && !riding
            && talking.is_some_and(|talk| talk.listener().is_some())
            && let Some((talk_node, _)) = clips.talk
        {
            if let Some((mut player, mut transitions)) =
                clips.player.and_then(|e| players.get_mut(e).ok())
            {
                let talk_speed = speed.0 * clip_factor(talk_node);
                if transitions.get_main_animation() != Some(talk_node) {
                    transitions
                        .play(&mut player, talk_node, Duration::from_secs_f32(TALK_BLEND))
                        .repeat()
                        .set_speed(talk_speed);
                } else if let Some(active) = player.animation_mut(talk_node) {
                    active.set_speed(talk_speed);
                }
            }
            body.moving = None;
            body.reversed = false;
            body.halted = false;
            continue;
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
        // A walk's and a run's clip play at its pace too (`0x413610`, #599), scaled by the
        // motion's own factor in `[0.8, 5)`.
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
            speed.0 * rate * clip_factor(node),
        );
        body.moving = moving;
        body.reversed = reversed;
    }
}

/// Whether the hero's first step after a placement from `from` onto `cell` on `level` is refused
/// (`0x593CE0`; docs/re/movement.md, "The first step after a placement"): onto a cell of a
/// building's mass or a wall, a teleport or the stairs ([`Heights::refuses_placed`]), or one of a
/// base trigger with functions in `from`'s sector ([`crate::scripts::Live::keyed`]), which then
/// runs nothing.
fn first_step_refused(
    heights: &Heights,
    live: Option<&crate::scripts::Live>,
    from: (i32, i32),
    cell: (i32, i32),
    level: Level,
) -> bool {
    let layer = heights.floor(level).map_or(0, |(_, floor)| floor);
    heights.refuses_placed(cell, level) || live.is_some_and(|live| live.keyed(from, cell, layer))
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
                    crate::npcs::ScriptClip,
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
        // Hero respawn clears per-vertex blood stains (`0x53E577`, `0x402470`).
        commands.trigger(crate::blood_stains::Wash(entity));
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

/// Keeps the camera on the hero's point ([`seen_at`]), or on the one it was on last while the view
/// waits for the place that the hero arrives at ([`Streamer::view_waits`]).
pub fn follow(
    bodies: Query<(&Transform, &Body, Has<crate::making::Leap>), Without<Camera>>,
    mut cameras: Query<&mut Transform, crate::iso::Eye<With<Camera>>>,
    heights: Res<Heights>,
    streamer: Option<Res<Streamer>>,
    mut last: Local<Option<Vec3>>,
) {
    let Some((hero, body, leaping)) = bodies.iter().next() else {
        *last = None;
        return;
    };
    let waits = streamer.is_some_and(|streamer| streamer.view_waits());
    let at = last
        .filter(|_| waits)
        .unwrap_or_else(|| seen_at(hero.translation, leaping, body.level(), &heights));
    *last = Some(at);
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
            .add_systems(
                Update,
                (spawn, animate)
                    .chain()
                    .in_set(Step::HeroSpawn)
                    .in_set(crate::fixed_step::Builds),
            )
            .add_systems(
                Update,
                (
                    (pace, deafen, steer.in_set(crate::frame::OnWorld))
                        .in_set(Unpaused)
                        .in_set(Control),
                    take_orders.run_if(crate::frame::ticked),
                    land,
                    run,
                    steer_held
                        .in_set(crate::frame::OnWorld)
                        .in_set(Unpaused)
                        .in_set(Control),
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
                talk: None,
                soaring: None,
                carried: None,
                scripted: std::collections::HashMap::new(),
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
        assert!(first_step_refused(&heights, None, (4, 5), (5, 5), None));
        assert!(!first_step_refused(&heights, None, (1, 2), (2, 2), None));
        assert!(!first_step_refused(
            &heights,
            None,
            (4, 5),
            (5, 5),
            Some((0, 0, 1))
        ));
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
            talk: None,
            soaring: None,
            carried: None,
            scripted: std::collections::HashMap::new(),
            player: None,
        };
        let with = clips(Some((node(4), Handle::default())));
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
            stance: Some((node(4), Handle::default())),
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
            talk: None,
            soaring: Some(Soaring {
                stand: node(5),
                moving: (node(6), Handle::default()),
                moving_name: "DAEM_ATTACK_SPECIAL05".to_owned(),
                strike: (node(7), Handle::default(), [0.27, 0.0]),
            }),
            carried: None,
            scripted: std::collections::HashMap::new(),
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

    #[test]
    fn an_unseen_hero_is_stopped_by_creatures_while_riding_unless_trampling() {
        // docs/re/horses.md, "The cells and the buildings" (`0x4F7E10`, #5921): mounted, the horse
        // itself is tested and not the rider's invisibility, so an unseen mounted hero is blocked
        // by creatures unless the horse is trampling.
        use bevy::ecs::system::RunSystemOnce;
        let step_x = |mounted: bool, trampling: bool| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(100));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 2;
            world.insert_resource(hero);
            world.insert_resource(Heights::row(&[0x40; 8]));
            let mut crowd = crate::crowd::Crowd::default();
            let blocker = world.spawn_empty().id();
            crowd.add((2, 0), blocker, crate::crowd::InTheWay::of(0, 0, None));
            world.insert_resource(crowd);
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let start = iso::ground(1.5, 0.5);
            let dest = iso::ground(3.5, 0.5);
            let mut body = Body::standing();
            body.target = Some(dest);
            body.unplaced = false;
            let entity = world
                .spawn((
                    Transform::from_translation(start),
                    body,
                    crate::spells::Unseen {
                        after: 0.0,
                        left: 10.0,
                    },
                ))
                .id();
            if mounted {
                let mut horse = world.spawn_empty();
                if trampling {
                    horse.insert(crate::trample::Trampling::for_test());
                }
                let horse = horse.id();
                world
                    .entity_mut(entity)
                    .insert(crate::riding::Seat::Riding {
                        horse,
                        speeds: [250.0, 250.0],
                        offset: Vec3::ZERO,
                    });
            }
            for _ in 0..10 {
                world.run_system_once(run).unwrap();
            }
            world.get::<Transform>(entity).unwrap().translation.x
        };
        let blocker_x = iso::ground(2.0, 0.5).x;
        // Unmounted unseen hero passes right through cell (2, 0) to cell 3.
        assert!(step_x(false, false) > blocker_x + iso::CELL * 0.5);
        // Mounted unseen hero (not trampling) is stopped before cell (2, 0).
        assert!(step_x(true, false) < blocker_x);
        // Mounted unseen hero whose horse is trampling passes through cell (2, 0).
        assert!(step_x(true, true) > blocker_x + iso::CELL * 0.5);
    }

    #[test]
    fn hero_on_floor_one_sent_within_25_cells_to_ground_exits_building() {
        // docs/decisions/movement.md, "The search's goal on the ground" (#6122): a hero on floor 1
        // ordered within 25 cells to an outdoor ground cell takes the building's exit with both
        // `onto = None` and `onto = Some(floor1)`.
        use bevy::ecs::system::RunSystemOnce;
        let floor1 = Some((0, 0, 1));
        let start = iso::ground(5.5, 5.5);
        let outside = iso::ground(5.5, 9.5);
        for onto in [None, Some(floor1)] {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(50));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.speeds = [180.0, 260.0];
            world.insert_resource(hero);
            world.insert_resource(Heights::built_house());
            world.init_resource::<crate::crowd::Crowd>();
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let mut body = Body::standing();
            body.level = floor1;
            body.target = Some(outside);
            body.onto = onto;
            body.unplaced = false;
            let entity = world.spawn((Transform::from_translation(start), body)).id();
            for _ in 0..80 {
                world.run_system_once(run).unwrap();
                if world.get::<Body>(entity).unwrap().target.is_none() {
                    break;
                }
            }
            let body = world.get::<Body>(entity).unwrap();
            let at = world.get::<Transform>(entity).unwrap().translation;
            assert_eq!(body.level(), None, "onto={onto:?}");
            assert!(
                (at - outside).xz().length() <= ARRIVED,
                "{at} onto={onto:?}"
            );
        }
    }

    #[test]
    fn hero_unreachable_walk_caches_failure_between_ticks() {
        // #6111: an unreachable walk caches `Course::Unreachable` rather than leaving `course`
        // `None` and repeating a full 64x64 BFS on every frame.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        // Solid wall across row 0..64 at x = 2 isolates cell (1, 0) from (5, 0) on row 0? Use
        // a 3x3 ring of walls around (5, 5).
        let mut sector = opensacred_data::world::Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![
                opensacred_data::world::Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                opensacred_data::world::SIDE * opensacred_data::world::SIDE
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        for y in 4..=6 {
            for x in 4..=6 {
                if (x, y) != (5, 5) {
                    sector.cells[y * opensacred_data::world::SIDE + x].ground = 0x41;
                }
            }
        }
        let mut heights = Heights::default();
        heights.add(&sector);
        world.insert_resource(heights);
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut body = Body::standing();
        body.target = Some(iso::ground(15.5, 5.5));
        body.unplaced = false;
        let entity = world
            .spawn((Transform::from_translation(iso::ground(5.5, 5.5)), body))
            .id();
        world.run_system_once(run).unwrap();
        let planned = world
            .get::<Body>(entity)
            .unwrap()
            .course
            .as_ref()
            .expect("failed search stored as Unreachable");
        assert!(planned.is_unreachable());
    }

    #[test]
    fn mounted_hero_keeps_ground_level_cannot_wade_and_is_blocked_by_own_follower() {
        use bevy::ecs::system::RunSystemOnce;
        // 1. Mounted hero standing on a house entrance `(5, 6)` stays on ground (`None`), never
        // transitions to floor 1.
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        world.insert_resource(Heights::built_house());
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let horse = world.spawn_empty().id();
        let mut body = Body::standing();
        body.unplaced = false;
        let entity = world
            .spawn((
                Transform::from_translation(iso::ground(5.5, 6.5)),
                body,
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [200.0, 300.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world.run_system_once(run).unwrap();
        assert_eq!(world.get::<Body>(entity).unwrap().level(), None);

        // 2. Mounted Daemon in form 1094 cannot wade across low water (`0x92`), whereas on foot
        // she crosses it.
        let wade_x = |mounted: bool| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(100));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 9;
            hero.speeds = [200.0, 250.0];
            world.insert_resource(hero);
            let mut sector = opensacred_data::world::Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0; 2],
                cells: vec![
                    opensacred_data::world::Cell {
                        tile: 0,
                        overlays: Vec::new(),
                        heights: [0; 4],
                        light: [255; 4],
                        heights2: [0; 4],
                        offsets: [0; 2],
                        flags: 0,
                        ground: 0x40,
                    };
                    opensacred_data::world::SIDE * opensacred_data::world::SIDE
                ],
                statics: Vec::new(),
                layers: Vec::new(),
                buildings: Vec::new(),
            };
            // A river of wadable water (`0x92`, corner heights 0 < 2) across columns 2 and 3.
            for y in 0..opensacred_data::world::SIDE {
                for x in [2, 3] {
                    sector.cells[y * opensacred_data::world::SIDE + x].ground = 0x92;
                }
            }
            let mut heights = Heights::default();
            heights.add(&sector);
            world.insert_resource(heights);
            world.init_resource::<crate::crowd::Crowd>();
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let mut effects = crate::effects::Effects::default();
            effects.add(
                opensacred_rules::fight::Effect {
                    art: u32::from(opensacred_rules::arts::FORM),
                    ..opensacred_rules::fight::Effect::new(50, 0.0)
                },
                30.0,
            );
            let mut body = Body::standing();
            body.target = Some(iso::ground(4.5, 0.5));
            body.unplaced = false;
            let entity = world
                .spawn((
                    Transform::from_translation(iso::ground(1.5, 0.5)),
                    body,
                    effects,
                ))
                .id();
            if mounted {
                let horse = world.spawn_empty().id();
                world
                    .entity_mut(entity)
                    .insert(crate::riding::Seat::Riding {
                        horse,
                        speeds: [250.0, 250.0],
                        offset: Vec3::ZERO,
                    });
            }
            for _ in 0..10 {
                world.run_system_once(run).unwrap();
            }
            world.get::<Transform>(entity).unwrap().translation.x
        };
        let water_x = iso::ground(2.0, 0.5).x;
        assert!(wade_x(false) > iso::ground(4.0, 0.5).x);
        assert!(wade_x(true) < water_x);

        // 3. Mounted hero is blocked by its own follower unless trampling.
        let follower_x = |mounted: bool, trampling: bool| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(100));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.speeds = [250.0, 250.0];
            world.insert_resource(hero);
            world.insert_resource(Heights::row(&[0x40; 8]));
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let mut body = Body::standing();
            body.target = Some(iso::ground(3.5, 0.5));
            body.unplaced = false;
            let entity = world
                .spawn((Transform::from_translation(iso::ground(1.5, 0.5)), body))
                .id();
            let follower = world.spawn_empty().id();
            let mut crowd = crate::crowd::Crowd::default();
            crowd.add((1, 0), entity, crate::crowd::InTheWay::of(0, 0, None));
            crowd.spare(
                (2, 0),
                follower,
                crate::crowd::InTheWay::of(0, 0x101, None),
                Some(entity),
            );
            world.insert_resource(crowd);
            if mounted {
                let mut horse = world.spawn_empty();
                if trampling {
                    horse.insert(crate::trample::Trampling::for_test());
                }
                let horse = horse.id();
                world
                    .entity_mut(entity)
                    .insert(crate::riding::Seat::Riding {
                        horse,
                        speeds: [250.0, 250.0],
                        offset: Vec3::ZERO,
                    });
            }
            for _ in 0..10 {
                world.run_system_once(run).unwrap();
            }
            world.get::<Transform>(entity).unwrap().translation.x
        };
        let blocker_x = iso::ground(2.0, 0.5).x;
        assert!(follower_x(false, false) > blocker_x + iso::CELL * 0.5);
        assert!(follower_x(true, false) < blocker_x);
        assert!(follower_x(true, true) > blocker_x + iso::CELL * 0.5);
    }

    #[test]
    fn water_form_hero_stopped_by_hostile_during_cast_and_ctrl_attack_not_weapon_art_order() {
        use bevy::ecs::system::RunSystemOnce;
        #[derive(Clone, Copy)]
        enum Mode {
            SpellCast,
            WeaponArtOrder,
            CtrlAttack,
        }
        let step_x = |mode: Mode| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(100));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 3;
            hero.speeds = [250.0, 250.0];
            world.insert_resource(hero);
            world.insert_resource(Heights::row(&[0x40; 8]));
            let mut crowd = crate::crowd::Crowd::default();
            let hostile = world.spawn_empty().id();
            crowd.add(
                (2, 0),
                hostile,
                crate::crowd::InTheWay::of(0, crate::crowd::flags_word([0x12]), None),
            );
            world.insert_resource(crowd);
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let mut body = Body::standing();
            body.target = Some(iso::ground(3.5, 0.5));
            body.unplaced = false;
            let entity = world
                .spawn((
                    Transform::from_translation(iso::ground(1.5, 0.5)),
                    body,
                    crate::spells::Unseen {
                        after: 0.0,
                        left: 10.0,
                    },
                ))
                .id();
            match mode {
                Mode::SpellCast => {
                    world.entity_mut(entity).insert(crate::making::Making {
                        art: 5,
                        target: hostile,
                        point: None,
                        level: None,
                    });
                }
                Mode::WeaponArtOrder => {
                    world.entity_mut(entity).insert(crate::making::Making {
                        art: 1000,
                        target: hostile,
                        point: None,
                        level: None,
                    });
                }
                Mode::CtrlAttack => {
                    world
                        .entity_mut(entity)
                        .insert(crate::attack::Attack::in_air(Vec3::ZERO));
                }
            }
            for _ in 0..10 {
                world.run_system_once(run).unwrap();
            }
            world.get::<Transform>(entity).unwrap().translation.x
        };
        let blocker_x = iso::ground(2.0, 0.5).x;
        // Water form stays unseen during ordered weapon art (AI state 11), breaks on spell cast
        // (AI state 6) and Ctrl-click attack (target == None).
        assert!(step_x(Mode::WeaponArtOrder) > blocker_x + iso::CELL * 0.5);
        assert!(step_x(Mode::SpellCast) < blocker_x);
        assert!(step_x(Mode::CtrlAttack) < blocker_x);
    }

    #[test]
    fn teleport_at_preserves_floor_two_and_marks_exit_transition() {
        let heights = crate::terrain::tests::two_floors();
        let (floor1, floor2) = (Some((0, 0, 1)), Some((0, 0, 2)));
        let mut transform = Transform::from_translation(iso::ground(4.5, 5.5));
        let mut body = Body::standing_on(floor2);
        // Floor 2 -> another floor-2 cell preserves floor 2 and updates height to floor 2's lift.
        body.teleport_at(&mut transform, iso::ground(6.5, 5.5), floor2, &heights);
        assert_eq!(body.level(), floor2);
        assert!(!body.just_placed());
        assert_eq!(
            transform.translation.y,
            heights
                .standing(transform.translation.x, transform.translation.z, floor2)
                .unwrap()
        );
        // Floor 1 -> exit cell (5, 7) drops to ground and sets just_placed.
        body.level = floor1;
        body.teleport_at(&mut transform, iso::ground(5.5, 7.5), floor1, &heights);
        assert_eq!(body.level(), None);
        assert!(body.just_placed());
    }

    #[test]
    fn hero_run_drops_off_building_switches_buildings_and_lifts_only_mass_nibbles() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
        let cell = |ground, flags, offsets| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets,
            flags,
            ground,
        };
        let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
        // Building A anchored at (4, 4), 2 floors:
        // (4, 4) bit-3 nibble-0 (no lift), (5, 4) bit-2 nibble-1 (lifts), (5, 5) nibble-1.
        cells[4 * SIDE + 4] = cell(0xD0, 0x1 | 0x8, [0, 0]);
        cells[4 * SIDE + 5] = cell(0xD1, 0x1 | 0x4, [-1, 0]);
        cells[5 * SIDE + 5] = cell(0xD1, 0x1, [-1, -1]);
        // Adjacent building B anchored at (6, 4), 1 floor only.
        cells[4 * SIDE + 6] = cell(0xD1, 0x1, [0, 0]);
        cells[5 * SIDE + 6] = cell(0xD1, 0x1, [0, -1]);
        let open = |x, width| Layer {
            x,
            y: 4,
            width,
            height: 2,
            cells: vec![
                LayerCell {
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0xD0,
                };
                usize::try_from(width * 2).unwrap()
            ],
        };
        let make_heights = || {
            let mut h = Heights::default();
            h.add(&Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0; 2],
                cells: cells.clone(),
                statics: Vec::new(),
                layers: vec![open(4, 2), open(4, 2), open(6, 1)],
                buildings: vec![
                    Building {
                        cell: u16::try_from(4 * SIDE + 4).unwrap(),
                        floors: vec![1, 2],
                        heights: vec![0, 112],
                        open: false,
                    },
                    Building {
                        cell: u16::try_from(4 * SIDE + 6).unwrap(),
                        floors: vec![3],
                        heights: vec![0],
                        open: false,
                    },
                ],
            });
            h
        };
        let resolve = |at_cell: (i32, i32), start_level: Level| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(16));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
            world.insert_resource(make_heights());
            world.init_resource::<crate::crowd::Crowd>();
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let mut body = Body::standing_on(start_level);
            body.unplaced = false;
            let pos = iso::ground(at_cell.0 as f32 + 0.5, at_cell.1 as f32 + 0.5);
            let entity = world.spawn((Transform::from_translation(pos), body)).id();
            world.run_system_once(run).unwrap();
            world.get::<Body>(entity).unwrap().level()
        };
        let (a1, a2, b1) = (Some((0, 0, 1)), Some((0, 0, 2)), Some((0, 0, 3)));
        // Bit-3 nibble-0 stays on ground; bit-2 nibble-1 lifts onto A floor 1.
        assert_eq!(resolve((4, 4), None), None);
        assert_eq!(resolve((5, 4), None), a1);
        // Floor 1 over non-building cell (2, 4) drops to ground without an exit.
        assert_eq!(resolve((2, 4), a1), None);
        // A floor 1 over adjacent B switches to B floor 1; A floor 2 drops to ground.
        assert_eq!(resolve((6, 5), a1), b1);
        assert_eq!(resolve((6, 5), a2), None);
    }

    #[test]
    fn order_target_and_steer_fall_back_to_ground_height_zero_and_remap_treppe_stairs() {
        use bevy::ecs::system::RunSystemOnce;
        let heights = Heights::row(&[0x40; 10]);
        let buildings = crate::buildings::Buildings::default();
        let tables = crate::tables::Tables::with_stairs(&[((2, 0, 0), [7, 0])]);
        let sight = |x: f32, y: f32, height: f32| {
            let point = iso::ground(x, y).with_y(height);
            let forward = iso::forward();
            Ray3d::new(point - forward * 5_000.0, Dir3::new(forward).unwrap())
        };
        // (1) Unwalkable / off-sector ray with hero at y = 200.0 on floor 1 falls back to y = 0.0
        // and ground floor `None`.
        let miss_ray = sight(200.5, 200.5, 0.0);
        let (miss_point, miss_level) = order_target(
            miss_ray,
            &heights,
            &buildings,
            Some(&tables),
            (200.0, Some((0, 0, 1))),
        );
        assert_eq!(miss_level, None);
        assert!(miss_point.y.abs() < 1e-3, "{miss_point:?}");
        let expected_miss = crate::pick::at_height(miss_ray, 0.0);
        assert!((miss_point - expected_miss).length() < 1e-3);
        // (2) Picking a `treppe.bin` key cell (2, 0, floor 0) remaps to (7, 0)'s centre.
        let hit_ray = sight(2.5, 0.5, 0.0);
        let (remapped, remapped_level) =
            order_target(hit_ray, &heights, &buildings, Some(&tables), (0.0, None));
        assert_eq!(remapped_level, None);
        assert_eq!(paths::cell_of(remapped.x, remapped.z), (7, 0));
        // (3) `Body::send_onto(miss_point, miss_level)` followed by `take_orders` orders
        // `onto = Some(None)` (explicit ground floor), not `onto = None` (keep floor 1).
        let mut world = World::new();
        let mut body = Body::standing_on(Some((0, 0, 1)));
        body.send_onto(miss_point, miss_level);
        assert_eq!(body.order.map(|(_, onto, _)| onto), Some(Some(None)));
        let entity = world.spawn(body).id();
        world.run_system_once(take_orders).unwrap();
        assert_eq!(world.get::<Body>(entity).unwrap().onto(), Some(None));
    }

    #[test]
    fn hero_on_closed_cell_cannot_step_into_adjacent_wall() {
        // #6133: dropping `walkable(from)` prevents a hero standing on a closed cell from
        // stepping directly into an adjacent wall cell.
        use bevy::ecs::system::RunSystemOnce;

        let heights = Heights::row(&[0x41, 0x41, 0x40]);
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        world.insert_resource(heights);
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let start = paths::centre((0, 0)).lerp(paths::centre((1, 0)), 0.48);
        let start = Vec3::new(start.x, 0.0, start.y);
        let goal = paths::centre((1, 0));
        let mut body = Body::standing();
        body.unplaced = false;
        body.target = Some(Vec3::new(goal.x, 0.0, goal.y));
        let hero = world.spawn((Transform::from_translation(start), body)).id();
        world.run_system_once(run).unwrap();
        let after = world.get::<Transform>(hero).unwrap().translation;
        assert_eq!(paths::cell_of(after.x, after.z), (0, 0));
    }

    #[test]
    fn first_step_guard_survives_zero_delta_and_clears_orders_on_refusal() {
        // #6134: (1) `just_placed` is preserved across `dt == 0.0` frames; (2) refusal
        // (`0x54E6D0(1, 0)`) clears pending `Attack`/`Making`/`Picks` orders and halts the hero.
        use bevy::ecs::system::RunSystemOnce;

        let heights = Heights::row(&[0x40, 0x40, 0x43]);
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<crate::frame::WorldTick>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        world.insert_resource(heights);
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let dummy = world.spawn_empty().id();
        let from = paths::centre((1, 0)).lerp(paths::centre((2, 0)), 0.48);
        let from = Vec3::new(from.x, 0.0, from.y);
        let beyond = paths::centre((2, 0));
        let mut body = Body::standing();
        body.unplaced = false;
        body.just_placed = true;
        body.target = Some(Vec3::new(beyond.x, 0.0, beyond.y));
        let hero = world
            .spawn((
                Transform::from_translation(from),
                body,
                crate::attack::Attack::in_air(Vec3::ZERO),
                crate::making::Making {
                    art: 1,
                    target: dummy,
                    point: None,
                    level: None,
                },
                crate::pickup::Picks::of(dummy),
            ))
            .id();
        // Frame with dt == 0.0 must not consume `just_placed`.
        world.run_system_once(run).unwrap();
        assert!(world.get::<Body>(hero).unwrap().just_placed);
        assert!(world.get::<crate::attack::Attack>(hero).is_some());
        // Next frame steps into teleport cell (2, 0): refused, halting and clearing orders.
        world
            .resource_mut::<Time<()>>()
            .advance_by(std::time::Duration::from_millis(50));
        world.run_system_once(run).unwrap();
        let body = world.get::<Body>(hero).unwrap();
        assert!(!body.just_placed);
        assert!(body.halted);
        assert!(body.target.is_none());
        assert!(world.get::<crate::attack::Attack>(hero).is_none());
        assert!(world.get::<crate::making::Making>(hero).is_none());
        assert!(world.get::<crate::pickup::Picks>(hero).is_none());
    }

    #[test]
    fn daemon_form_1094_leg_selects_wadable_water_beyond_25_cells() {
        // #6129: `hero::run` passes `open` (not `heights.walkable_on`) to `paths::leg`, so a
        // Daemon in form 1094 sent > 25 cells across wadable water (`0x92`) picks a wadable leg
        // cell around `k = 27` instead of collapsing to `k = 2`.
        use bevy::ecs::system::RunSystemOnce;

        let mut sector = opensacred_data::world::Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![
                opensacred_data::world::Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                opensacred_data::world::SIDE * opensacred_data::world::SIDE
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        for y in 0..opensacred_data::world::SIDE {
            for x in 4..=42 {
                sector.cells[y * opensacred_data::world::SIDE + x].ground = 0x92;
            }
        }
        let mut heights = Heights::default();
        heights.add(&sector);
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero_res = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero_res.creature = 9;
        world.insert_resource(hero_res);
        world.insert_resource(heights);
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect {
                art: u32::from(opensacred_rules::arts::FORM),
                ..opensacred_rules::fight::Effect::new(50, 0.0)
            },
            30.0,
        );
        let mut body = Body::standing();
        body.unplaced = false;
        body.target = Some(iso::ground(40.5, 5.5));
        let entity = world
            .spawn((
                Transform::from_translation(iso::ground(2.5, 5.5)),
                body,
                effects,
            ))
            .id();
        world.run_system_once(run).unwrap();
        let course = world
            .get::<Body>(entity)
            .unwrap()
            .course
            .as_ref()
            .expect("planned course");
        let leg_cell = paths::cell_of(course.leg.x, course.leg.z);
        assert!(
            leg_cell.0 >= 25,
            "expected wadable leg >= 25, got {leg_cell:?}"
        );
    }

    #[test]
    fn hero_sent_to_closed_cell_stops_at_beside_centre_not_border() {
        // #6130: sending the hero to a closed cell on the same floor stops at `beside`'s centre
        // without stepping toward the closed cell's border (both approaching from afar and
        // already standing adjacent).
        let mut sector = opensacred_data::world::Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![
                opensacred_data::world::Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                opensacred_data::world::SIDE * opensacred_data::world::SIDE
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        sector.cells[5 * opensacred_data::world::SIDE + 6].ground = 0x41;
        let mut heights = Heights::default();
        heights.add(&sector);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(16),
            ))
            .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
            .insert_resource(heights)
            .init_resource::<crate::crowd::Crowd>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(GameSpeed(1.0))
            .init_resource::<crate::doors::ClosedDoors>()
            .init_resource::<crate::frame::WorldTick>()
            .add_systems(
                Update,
                (
                    |time: Res<Time>, mut tick: ResMut<crate::frame::WorldTick>| {
                        tick.gather(time.delta_secs());
                    },
                    run,
                )
                    .chain(),
            );
        let closed_target = iso::ground(6.5, 5.5);
        let mut body = Body::standing();
        body.unplaced = false;
        body.target = Some(closed_target);
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(iso::ground(2.5, 5.5)), body))
            .id();
        let beside_centre = iso::ground(5.5, 5.5);
        for _ in 0..200 {
            app.update();
            if app.world().get::<Body>(hero).unwrap().target.is_none() {
                break;
            }
        }
        assert!(app.world().get::<Body>(hero).unwrap().target.is_none());
        let final_pos = app.world().get::<Transform>(hero).unwrap().translation;
        assert!(
            (final_pos - beside_centre).xz().length() <= ARRIVED,
            "expected stop at beside centre {beside_centre:?}, got {final_pos:?}"
        );
        // Ordering again from already-beside cell stops without stepping toward the closed cell.
        let before = final_pos;
        app.world_mut().get_mut::<Body>(hero).unwrap().target = Some(closed_target);
        app.world_mut().get_mut::<Body>(hero).unwrap().course = None;
        app.update();
        assert!(app.world().get::<Body>(hero).unwrap().target.is_none());
        assert_eq!(
            app.world().get::<Transform>(hero).unwrap().translation,
            before
        );
    }

    #[test]
    fn steer_held_gates_on_moving_and_ticks_after_take_orders() {
        // #6144: (1) holding Left > 0.4 s while standing (`moving == None`) posts no walk order;
        // (2) holding Left > 0.4 s while moving posts no order on non-tick frames and leaves
        // `body.ordered() == true` after `take_orders` on tick frames.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(250),
            ))
            .insert_resource(Heights::row(&[0x40; 10]))
            .init_resource::<crate::buildings::Buildings>()
            .init_resource::<crate::attack::Aim>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(crate::hud::Pointer(Some(Vec2::new(400.0, 300.0))))
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(
                Update,
                (take_orders.run_if(crate::frame::ticked), steer_held).chain(),
            );
        let projection = Projection::Orthographic(OrthographicProjection::default_3d());
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        app.world_mut().spawn((
            Camera3d::default(),
            camera,
            GlobalTransform::from(
                Transform::from_xyz(100.0, 1_000.0, 100.0)
                    .looking_at(Vec3::new(100.0, 0.0, 100.0), Vec3::Z),
            ),
        ));
        let mut body = Body::standing();
        body.unplaced = false;
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(iso::ground(1.5, 0.5)), body))
            .id();
        // Press Left on frame 1 (clears `just_pressed` afterwards so `pressed` holds without it).
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear_just_pressed(MouseButton::Left);
        // Advance past HELD (0.4 s) on a tick frame while standing (`moving == None`): no order.
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.update();
        app.update();
        assert!(!app.world().get::<Body>(hero).unwrap().ordered());
        // Now mark hero moving (`moving == Some(Gait::Run)`): non-tick frame posts no order.
        app.world_mut().get_mut::<Body>(hero).unwrap().moving = Some(Gait::Run);
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = None;
        app.update();
        assert!(!app.world().get::<Body>(hero).unwrap().ordered());
        // Tick frame: `take_orders` runs first, then `steer_held` posts so `ordered()` stays true.
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.update();
        assert!(app.world().get::<Body>(hero).unwrap().ordered());
    }

    #[test]
    fn fast_multi_cell_step_blocks_at_wall_and_stops_at_transition_centre() {
        // #6154 (`0x5961F5`, `0x596340`): a multi-cell frame step neither jumps over a 1-cell
        // wall nor skips past a teleport/floor-change cell, stopping at the transition's centre.
        use bevy::ecs::system::RunSystemOnce;

        let run_step = |row: &[u8]| {
            let heights = Heights::row(row);
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(250));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            let mut hero_res = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero_res.speeds = [1_000.0, 1_000.0];
            world.insert_resource(hero_res);
            world.insert_resource(heights);
            world.init_resource::<crate::crowd::Crowd>();
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(1.0));
            world.init_resource::<crate::doors::ClosedDoors>();
            let start = iso::ground(0.5, 0.5);
            let goal = iso::ground(4.5, 0.5);
            let mut body = Body::standing();
            body.unplaced = false;
            body.target = Some(goal);
            body.course = Some(paths::Planned::new(
                goal,
                goal,
                paths::Course::Straight(start.xz()),
                start,
            ));
            let hero = world.spawn((Transform::from_translation(start), body)).id();
            world.run_system_once(run).unwrap();
            world.get::<Transform>(hero).unwrap().translation
        };

        // 1-cell wall at (2, 0) blocks a >2-cell step toward (4, 0).
        let blocked = run_step(&[0x40, 0x40, 0x41, 0x40, 0x40]);
        assert_eq!(paths::cell_of(blocked.x, blocked.z), (0, 0));

        // Teleport nibble 3 at (2, 0) stops the step at (2, 0)'s centre instead of jumping past it.
        let stopped = run_step(&[0x40, 0x40, 0x43, 0x40, 0x40]);
        assert_eq!(paths::cell_of(stopped.x, stopped.z), (2, 0));
        let centre = paths::centre((2, 0));
        assert!((stopped.xz() - centre).length() < 0.01, "{stopped:?}");
    }

    #[test]
    fn steer_preserves_searched_window_mode_and_recomputes_leg() {
        // #6148: `Body::steer()` clears `course` so `paths::leg` recomputes toward a far target,
        // while preserving `Planned::searched()` so a 3+-cell course forces window search
        // (`Course::Way`, never `Course::Straight`) even on clear open ground.
        let mut heights = Heights::default();
        heights.add(&opensacred_data::world::Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![
                opensacred_data::world::Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                opensacred_data::world::SIDE * opensacred_data::world::SIDE
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(16),
            ))
            .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
            .insert_resource(heights)
            .init_resource::<crate::crowd::Crowd>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(GameSpeed(1.0))
            .init_resource::<crate::doors::ClosedDoors>()
            .init_resource::<crate::frame::WorldTick>()
            .add_systems(Update, run);
        let start = iso::ground(5.5, 5.5);
        let old_leg = iso::ground(20.5, 5.5);
        let far_target = iso::ground(50.5, 5.5);
        let s = (None, 0, false);
        let searched = paths::Planned::new(
            old_leg,
            old_leg,
            paths::Course::Way(vec![((5, 5), s), ((6, 5), s), ((7, 5), s)], None),
            start,
        );
        assert!(searched.searched());
        let mut body = Body::standing();
        body.unplaced = false;
        body.target = Some(far_target);
        body.course = Some(searched);
        body.steer();
        assert!(body.course.is_none());
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(start), body))
            .id();
        app.update();
        let planned = app
            .world()
            .get::<Body>(hero)
            .unwrap()
            .course
            .as_ref()
            .expect("replanned course");
        assert!(
            matches!(planned.course, paths::Course::Way(..)),
            "expected window search Course::Way after steering a searched course, got {:?}",
            planned.course
        );
        assert!(
            (planned.sought - old_leg).xz().length() > iso::CELL,
            "expected paths::leg to recompute beyond old_leg {old_leg:?}, got {:?}",
            planned.sought
        );
        // Steering a straight course keeps `line = true` and yields `Course::Straight`.
        {
            let mut body = app.world_mut().get_mut::<Body>(hero).unwrap();
            body.course = Some(paths::Planned::new(
                old_leg,
                old_leg,
                paths::Course::Straight(start.xz()),
                start,
            ));
            body.steer();
        }
        app.update();
        let straight = app
            .world()
            .get::<Body>(hero)
            .unwrap()
            .course
            .as_ref()
            .expect("straight course");
        assert!(
            matches!(straight.course, paths::Course::Straight(..)),
            "expected Course::Straight after steering a straight course, got {:?}",
            straight.course
        );
    }

    #[test]
    fn popup_stamped_hero_is_blocked_by_peaceful_creatures_only_and_clip_speed_takes_motion_factor()
    {
        // `0x4F7E10`: hero with open own-dialogue `Talking` (`Popup`, `creature == hero`, `+0x245 > 0`)
        // is blocked by peaceful live non-big non-critter creatures, still not by category-4
        // objects, while a click talk (`creature != hero`) leaves peaceful creatures passable.
        let mut world = World::new();
        let npc = world.spawn_empty().id();
        let guard = world.spawn_empty().id();
        let barrel = world.spawn_empty().id();
        let hero = world.spawn(Body::standing()).id();
        let mut crowd = crate::crowd::Crowd::default();
        crowd.add((1, 1), guard, crate::crowd::InTheWay::of(0, 0, None));
        crowd.add((2, 1), barrel, crate::crowd::InTheWay::object(None));
        let heights = Heights::house();
        let open_cell = (5, 9);
        crowd.add(open_cell, guard, crate::crowd::InTheWay::of(0, 0, None));
        crowd.add((6, 9), barrel, crate::crowd::InTheWay::object(None));

        // Click talk on an NPC does not stamp `+0x245` on the hero.
        world
            .entity_mut(hero)
            .insert(crate::talk::Talking::with(npc, true));
        let click_pass = HeroPass::from_world(&world, hero);
        assert!(!click_pass.popup_stamped);
        assert!(click_pass.passes(&heights, Some(&crowd), open_cell, None));

        // Open hero `Popup` (`creature == hero`) stamps `+0x245` on the hero.
        world
            .entity_mut(hero)
            .insert(crate::talk::Talking::with(hero, true));
        let popup_pass = HeroPass::from_world(&world, hero);
        assert!(popup_pass.popup_stamped);
        assert!(!popup_pass.passes(&heights, Some(&crowd), open_cell, None));
        assert!(popup_pass.passes(&heights, Some(&crowd), (6, 9), None));

        // `0x413610`: `hero::run` multiplies clip speed by `motions::Factors`.
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
        ))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
        .insert_resource(Heights::house())
        .init_resource::<crate::crowd::Crowd>()
        .init_resource::<crate::crowd::Nearest>()
        .insert_resource(GameSpeed(1.25))
        .init_resource::<crate::doors::ClosedDoors>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<crate::motions::Factors>()
        .add_systems(Update, run);
        let mut idle_clip = AnimationClip::default();
        idle_clip.set_duration(1.0);
        let idle_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(idle_clip);
        app.world_mut()
            .resource_mut::<crate::motions::Factors>()
            .insert_for_test(idle_handle.id(), 1.2);
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let idle_node = graph.add_clip(idle_handle.clone(), 1.0, root);
        let graph_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let player = app
            .world_mut()
            .spawn((
                AnimationPlayer::default(),
                AnimationTransitions::new(),
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id();
        let mut clips = Clips::played_by(player);
        clips.graph = graph_handle;
        clips.idle = idle_node;
        app.insert_resource(clips);
        let mut body = Body::standing();
        body.unplaced = false;
        app.world_mut()
            .spawn((Transform::from_translation(iso::ground(5.5, 9.5)), body));
        app.update();
        let played_speed = app
            .world()
            .get::<AnimationPlayer>(player)
            .and_then(|p| p.animation(idle_node))
            .map(bevy::animation::ActiveAnimation::speed)
            .unwrap_or_default();
        assert!(
            (played_speed - 1.5).abs() < 1e-5,
            "expected 1.25 * 1.2 = 1.5, got {played_speed}"
        );
    }
}
