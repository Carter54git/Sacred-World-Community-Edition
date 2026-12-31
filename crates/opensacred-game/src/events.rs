//! The channel of the game's events for the tools (docs/10 §8, #5321): a ring of records beside
//! the log's ([`Events`]), each numbered, at the game's time, of a [`Kind`] and a name with its
//! fields, which remote control's `opensacred/events` reads and the command `events` turns on.
//! Each kind's system reads what the game already sends or holds, and runs only while its kind is
//! on: the fight's messages and deaths, named as the original's driver's traces of its group
//! `fight` name theirs (docs/03 §3.8); the quests' flags and the quest book; the animation
//! players' clips; the sectors spawned; the arts made ([`Made`]), the effects' lists and the
//! hero's items (#5758); the interface's windows and the scripts' functions run (#5759); the sounds
//! played, which each play notes in [`Played`] (#5820). The commands run are pushed where they run
//! (`command::record`).

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Mutex;

use bevy::animation::ActiveAnimation;
use bevy::animation::graph::{
    AnimationGraphHandle, AnimationGraphNode, AnimationNodeIndex, AnimationNodeType,
};
use bevy::ecs::system::SystemParam;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy_kira_audio::{AudioControl, PlayAudioCommand};
use clap::ValueEnum;
use opensacred_rules::quests;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::ai::Mind;
use crate::arts::HeroArts;
use crate::effects::Effects;
use crate::fight::{Experience, Hit, Struck};
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::Dies;
use crate::pickup::{Pack, Spent, Taken};
use crate::sectors::Streamer;
use crate::ui_tree::UiName;

/// The records the ring keeps.
const CAPACITY: usize = 10_000;

/// The kinds of damage, as the fields name them (`debug`'s lines name them so too).
const KINDS: [&str; 4] = ["physical", "fire", "magic", "poison"];

/// What an event tells of.
#[derive(ValueEnum, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A strike sent and resolved, a death, the hero's experience.
    Fight,
    /// A quest set up, triggered, won, lost or finished.
    Quest,
    /// An entity's clip begun and ended.
    Clip,
    /// A sector spawned or dropped.
    Streaming,
    /// A command that a script or remote control ran, and what it gave or why it failed.
    Command,
    /// An art or a spell made.
    Art,
    /// An effect given to a creature.
    Effect,
    /// An item that the hero picked up, wore or used.
    Item,
    /// A window of the interface shown or hidden.
    Window,
    /// A function of the scripts run.
    Script,
    /// A sound played.
    Sound,
    /// A hero skill held or raised.
    Skill,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Kind; 12] = [
        Kind::Fight,
        Kind::Quest,
        Kind::Clip,
        Kind::Streaming,
        Kind::Command,
        Kind::Art,
        Kind::Effect,
        Kind::Item,
        Kind::Window,
        Kind::Script,
        Kind::Sound,
        Kind::Skill,
    ];

    /// Those that remote control turns on as it starts: the clips' many records and the commands
    /// only on asking.
    pub const REMOTE: [Kind; 3] = [Kind::Fight, Kind::Quest, Kind::Streaming];

    /// Its name, as the records and the command give it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Fight => "fight",
            Kind::Quest => "quest",
            Kind::Clip => "clip",
            Kind::Streaming => "streaming",
            Kind::Command => "command",
            Kind::Art => "art",
            Kind::Effect => "effect",
            Kind::Item => "item",
            Kind::Window => "window",
            Kind::Script => "script",
            Kind::Sound => "sound",
            Kind::Skill => "skill",
        }
    }
}

/// One record of the channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Its number since the start, from 1, which goes on past the ring's capacity.
    pub seq: u64,
    /// The game's time, in seconds (`Time<Virtual>`).
    pub time: f64,
    pub kind: Kind,
    /// What happened, within its kind.
    pub name: &'static str,
    /// Its fields, beside those above.
    pub fields: Map<String, Value>,
}

impl Event {
    /// The record as remote control gives it: `seq`, `time`, `kind` and `name`, then its fields.
    pub fn json(&self) -> Value {
        let mut object = Map::new();
        object.insert("seq".into(), json!(self.seq));
        object.insert("time".into(), json!(self.time));
        object.insert("kind".into(), json!(self.kind.name()));
        object.insert("name".into(), json!(self.name));
        object.extend(self.fields.clone());
        Value::Object(object)
    }
}

/// The channel: the last records, the number of the last, and the kinds it takes.
///
/// A kind's records tell of what changed after it was turned on: its systems take what they
/// see then as their start, silently.
#[derive(Resource, Debug, Default)]
pub struct Events {
    ring: VecDeque<Event>,
    last: u64,
    /// The kinds taken, each with the number of the turning on that took it.
    on: BTreeMap<Kind, u64>,
    /// The kinds turned on so far, one by one.
    turns: u64,
}

impl Events {
    /// Takes `kinds`, every kind where none is named, or stops taking them.
    pub fn turn(&mut self, kinds: &[Kind], on: bool) {
        let kinds = if kinds.is_empty() { &Kind::ALL } else { kinds };
        for &kind in kinds {
            if !on {
                self.on.remove(&kind);
            } else if !self.on.contains_key(&kind) {
                self.turns += 1;
                self.on.insert(kind, self.turns);
            }
        }
    }

    /// The kinds it takes.
    pub fn taken(&self) -> impl Iterator<Item = Kind> + '_ {
        self.on.keys().copied()
    }

    /// Whether it takes `kind`.
    pub fn takes(&self, kind: Kind) -> bool {
        self.on.contains_key(&kind)
    }

    /// The number of the turning on that took `kind`, 0 while it is off: a system that tells of
    /// changes starts again from what it sees where this differs from the last it saw.
    fn turned_on(&self, kind: Kind) -> u64 {
        self.on.get(&kind).copied().unwrap_or(0)
    }

    /// Records the event `name` of `kind` at the game's `time` with `fields`, an object's, if it
    /// takes the kind; the oldest record goes past [`CAPACITY`].
    pub fn push(&mut self, kind: Kind, name: &'static str, time: f64, fields: Value) {
        if !self.takes(kind) {
            return;
        }
        let Value::Object(fields) = fields else {
            return;
        };
        self.last += 1;
        self.ring.push_back(Event {
            seq: self.last,
            time,
            kind,
            name,
            fields,
        });
        if self.ring.len() > CAPACITY {
            self.ring.pop_front();
        }
    }

    /// The number of the last record, 0 before the first.
    pub fn last(&self) -> u64 {
        self.last
    }

    /// The records numbered `from` and later of `kinds`, of every kind where none is named, the
    /// oldest first, as the log's `Journal::since` gives its own.
    pub fn since(&self, from: u64, kinds: &[Kind]) -> impl Iterator<Item = &Event> {
        self.ring
            .iter()
            .filter(move |event| event.seq >= from)
            .filter(move |event| kinds.is_empty() || kinds.contains(&event.kind))
    }
}

/// The condition of the systems of `kind`: the channel takes it.
fn takes(kind: Kind) -> impl Fn(Option<Res<Events>>) -> bool + Clone {
    move |events: Option<Res<Events>>| events.is_some_and(|events| events.takes(kind))
}

/// Whether a game is on.
fn in_game(state: Option<&State<AppState>>) -> bool {
    state.is_some_and(|state| *state.get() == AppState::InGame)
}

/// The game's time, in seconds.
fn now(time: &Time<Virtual>) -> f64 {
    time.elapsed_secs_f64()
}

/// What a system of a kind last saw, with the number of the turning on it saw it under
/// ([`Events::turned_on`]).
type Seen<T> = Option<(u64, T)>;

/// The strikes sent (`hit`) and resolved (`strike`, as the trace `strike` tells of one: its
/// attacker, its defender, the damage and the health after it, and here whether it missed and
/// what of each kind of damage came through).
fn strikes(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    mut hits: MessageReader<Hit>,
    mut struck: MessageReader<Struck>,
) {
    let time = now(&time);
    for hit in hits.read() {
        events.push(
            Kind::Fight,
            "hit",
            time,
            json!({
                "attacker": hit.attacker.to_string(),
                "target": hit.target.to_string(),
                "share": hit.share,
                "ranged": hit.ranged,
                "art": hit.art,
            }),
        );
    }
    for strike in struck.read() {
        let through = strike.through.map(|through| {
            KINDS
                .iter()
                .zip(through)
                .map(|(kind, value)| ((*kind).to_owned(), json!(value)))
                .collect::<Map<_, _>>()
        });
        events.push(
            Kind::Fight,
            "strike",
            time,
            json!({
                "attacker": strike.attacker.map(|attacker| attacker.to_string()),
                "defender": strike.target.to_string(),
                "damage": strike.damage,
                "health": strike.health,
                "most": strike.most,
                "missed": strike.through.is_none(),
                "through": through,
            }),
        );
    }
}

/// A creature that starts to die (`death`, as the trace `death` tells of it: the creature and its
/// level, and here its type and whether anyone killed it).
fn death(
    add: On<Add<Dies>>,
    creatures: Query<(&crate::ai::Mind, Option<&crate::fight::Health>, &Dies)>,
    events: Option<ResMut<Events>>,
    time: Res<Time<Virtual>>,
) {
    let (Some(mut events), Ok((mind, health, dies))) = (events, creatures.get(add.entity)) else {
        return;
    };
    events.push(
        Kind::Fight,
        "death",
        now(&time),
        json!({
            "creature": add.entity.to_string(),
            "type": mind.creature,
            "level": health.map_or(mind.level, |health| health.level),
            "killed": dies.killed,
        }),
    );
}

/// The hero's experience as it grows (`experience`, as the trace `experience` gives the
/// experience a kill earned): what it earned, its points and level after; from a game's start or
/// load on.
fn experience(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    (state, hero): (Option<Res<State<AppState>>>, Option<Res<Experience>>),
    mut seen: Local<Seen<u64>>,
) {
    let Some(hero) = hero.filter(|_| in_game(state.as_deref())) else {
        *seen = None;
        return;
    };
    let (turn, points) = (events.turned_on(Kind::Fight), hero.points);
    if let Some((was, before)) = seen.replace((turn, points))
        && was == turn
        && points > before
    {
        events.push(
            Kind::Fight,
            "experience",
            now(&time),
            json!({ "earned": points - before, "points": points, "level": hero.level }),
        );
    }
}

/// The quests' stages, as the kind `quest` names its records ([`QuestsSeen::changes`]).
pub mod stage {
    /// A quest set up (its flag 1).
    pub const SET_UP: &str = "set-up";
    /// A quest entered in the book (its flag 4).
    pub const TRIGGERED: &str = "triggered";
    /// A quest whose book entry ended won.
    pub const WON: &str = "won";
    /// A quest whose book entry ended lost.
    pub const LOST: &str = "lost";
    /// A quest finished (its flag 2) with no book entry that ended.
    pub const FINISHED: &str = "finished";
}

/// What the channel last saw of the quests: each quest's flags, and how its book entry stands.
#[derive(Default)]
struct QuestsSeen {
    flags: BTreeMap<u32, u32>,
    standing: BTreeMap<u32, quests::Standing>,
}

impl QuestsSeen {
    fn of(quests: &quests::Quests) -> Self {
        Self {
            flags: quests.all_flags().collect(),
            standing: quests
                .book()
                .iter()
                .map(|entry| (entry.quest, entry.standing))
                .collect(),
        }
    }

    /// What changed from `self` to `now`, a name and a quest each: `set-up` (its flag 1),
    /// `triggered` (its flag 4, entered in the book), `won` or `lost` (its book entry so ended),
    /// `finished` (its flag 2 with no book entry that ended).
    fn changes(&self, now: &Self) -> Vec<(&'static str, u32)> {
        let mut changes = Vec::new();
        for (&quest, &flags) in &now.flags {
            let before = self.flags.get(&quest).copied().unwrap_or(0);
            let raised = flags & !before;
            if raised & quests::SET_UP != 0 {
                changes.push((stage::SET_UP, quest));
            }
            if raised & quests::ENTERED != 0 {
                changes.push((stage::TRIGGERED, quest));
            }
            if raised & quests::FINISHED != 0 {
                let ended = now.standing.get(&quest) != self.standing.get(&quest);
                changes.push(match now.standing.get(&quest) {
                    Some(quests::Standing::Won) if ended => (stage::WON, quest),
                    Some(quests::Standing::Lost) if ended => (stage::LOST, quest),
                    _ => (stage::FINISHED, quest),
                });
            }
        }
        changes
    }
}

/// What the quests' changes of a frame are told from: what was seen at the frame before, `seen`,
/// where the kind's turning on `turn` is the same; none seen, a new game's start from no quest,
/// where the kind saw it begin, `begun`, and it is no loaded save's, `resumed`; else none, the
/// frame's quests being the start.
fn quests_before(
    seen: Seen<QuestsSeen>,
    turn: u64,
    (begun, resumed): (bool, bool),
) -> Option<QuestsSeen> {
    match seen {
        Some((was, before)) => (was == turn).then_some(before),
        None => (begun && !resumed).then(QuestsSeen::default),
    }
}

/// The quests' transitions, by their flags and book entries as they change; from a game's start
/// or load on. A new game that the kind saw begin tells from no quest on, so that the quests that
/// its load set up are told as it starts; a loaded save's, or a game that the kind turned on in,
/// starts from what it holds.
fn quest_steps(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    (state, live): (
        Option<Res<State<AppState>>>,
        Option<Res<crate::scripts::ScriptState>>,
    ),
    (mut seen, mut begun): (Local<Seen<QuestsSeen>>, Local<bool>),
) {
    let Some(live) = live.filter(|_| in_game(state.as_deref())) else {
        *seen = None;
        *begun = true;
        return;
    };
    let (turn, now_seen) = (events.turned_on(Kind::Quest), QuestsSeen::of(live.quests()));
    let before = quests_before(seen.take(), turn, (*begun, live.resumed()));
    *begun = false;
    if let Some(before) = before {
        let time = now(&time);
        for (name, quest) in before.changes(&now_seen) {
            events.push(Kind::Quest, name, time, json!({ "quest": quest }));
        }
    }
    *seen = Some((turn, now_seen));
}

/// A clip as the channel saw it playing: whether it had ended, and the seconds it had run since
/// its start, which a replay starts again.
type Playing = BTreeMap<AnimationNodeIndex, (bool, f32)>;

/// What the channel sees of a clip playing.
fn played(active: &ActiveAnimation) -> (bool, f32) {
    (active.is_finished(), active.elapsed())
}

/// The clips that the animation players begin (`begun`: the entity, the top of the player's
/// hierarchy, the type of the creature above the player, its mind's or, dying, its corpse's, none
/// for the hero and the objects, the clip's name in its model, its length in seconds), a replay
/// again, and end (`ended`: finished, at the time it had played, or taken off its player).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries and resources one by one"
)]
fn clips(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    players: Query<(Entity, &AnimationPlayer, &AnimationGraphHandle)>,
    (parents, minds, corpses): (Query<&ChildOf>, Query<&Mind>, Query<&crate::npcs::Corpse>),
    (graphs, animations, gltfs): (
        Res<Assets<AnimationGraph>>,
        Res<Assets<AnimationClip>>,
        Res<Assets<Gltf>>,
    ),
    (mut seen, mut names): (
        Local<(u64, HashMap<Entity, Playing>)>,
        Local<HashMap<AssetId<AnimationClip>, Option<String>>>,
    ),
) {
    let time = now(&time);
    let turn = events.turned_on(Kind::Clip);
    let quiet = seen.0 != turn;
    let mut kept = HashMap::new();
    for (player, animations_of, graph) in &players {
        let top = parents.iter_ancestors(player).last().unwrap_or(player);
        let before = seen.1.remove(&player);
        if quiet {
            let playing = animations_of.playing_animations();
            kept.insert(
                player,
                playing
                    .map(|(&node, active)| (node, played(active)))
                    .collect(),
            );
            continue;
        }
        let before = before.unwrap_or_default();
        let graph = graphs.get(graph);
        let clip_of = |node: AnimationNodeIndex| match graph.and_then(|graph| graph.get(node)) {
            Some(AnimationGraphNode {
                node_type: AnimationNodeType::Clip(clip),
                ..
            }) => Some(clip.id()),
            _ => None,
        };
        // The dying clip begins as the death takes the mind off and lays the corpse.
        let creature = parents.iter_ancestors(player).find_map(|above| {
            minds
                .get(above)
                .map(|mind| mind.creature)
                .or_else(|_| corpses.get(above).map(|corpse| corpse.creature))
                .ok()
        });
        let mut playing = Playing::new();
        for (&node, active) in animations_of.playing_animations() {
            let (ended, elapsed) = played(active);
            playing.insert(node, (ended, elapsed));
            let Some(clip) = clip_of(node) else {
                continue;
            };
            // Seen before, and not replayed since: its ending already told, if it had ended.
            let went_on = before
                .get(&node)
                .filter(|&&(_, was)| elapsed >= was)
                .map(|&(was_ended, _)| was_ended);
            let name = names
                .entry(clip)
                .or_insert_with(|| clip_name(&gltfs, clip))
                .clone();
            if went_on.is_none() {
                events.push(
                    Kind::Clip,
                    "begun",
                    time,
                    json!({
                        "entity": top.to_string(),
                        "type": creature,
                        "clip": name,
                        "length": animations.get(clip).map(AnimationClip::duration),
                    }),
                );
            }
            if ended && went_on != Some(true) {
                events.push(
                    Kind::Clip,
                    "ended",
                    time,
                    json!({ "entity": top.to_string(), "clip": name, "played": active.seek_time() }),
                );
            }
        }
        for (&node, &(ended, _)) in &before {
            if ended || playing.contains_key(&node) {
                continue;
            }
            let name = clip_of(node).and_then(|clip| names.get(&clip).cloned().flatten());
            events.push(
                Kind::Clip,
                "ended",
                time,
                json!({ "entity": top.to_string(), "clip": name, "played": null }),
            );
        }
        kept.insert(player, playing);
    }
    *seen = (turn, kept);
}

/// The name of `clip` in the model that holds it, none where no loaded model names it.
fn clip_name(gltfs: &Assets<Gltf>, clip: AssetId<AnimationClip>) -> Option<String> {
    gltfs.iter().find_map(|(_, gltf)| {
        gltf.named_animations
            .iter()
            .find(|(_, handle)| handle.id() == clip)
            .map(|(name, _)| name.to_string())
    })
}

/// The sectors spawned (`spawned`) and dropped (`dropped`), each by its place on the grid.
fn sectors(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    streamer: Option<Res<Streamer>>,
    mut seen: Local<Seen<BTreeSet<(u32, u32)>>>,
) {
    let turn = events.turned_on(Kind::Streaming);
    let now_seen: BTreeSet<(u32, u32)> = streamer
        .as_deref()
        .map(|streamer| streamer.sectors().collect())
        .unwrap_or_default();
    if let Some((was, before)) = seen.as_ref()
        && *was == turn
    {
        let time = now(&time);
        for &(x, y) in now_seen.difference(before) {
            events.push(
                Kind::Streaming,
                "spawned",
                time,
                json!({ "sector": [x, y] }),
            );
        }
        for &(x, y) in before.difference(&now_seen) {
            events.push(
                Kind::Streaming,
                "dropped",
                time,
                json!({ "sector": [x, y] }),
            );
        }
    }
    *seen = Some((turn, now_seen));
}

/// An art or a spell made, as its clip begins: its maker, its id and the level it is made at
/// (`making`, `creature_arts`, `creature_casts`), which the kind `art` tells (#5758).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    /// The creature that makes it, the hero or another.
    pub maker: Entity,
    /// The art's or the spell's id.
    pub art: u16,
    /// The level that it is made at.
    pub level: u32,
}

/// The creatures' types, which the arts' and the effects' records name.
#[derive(SystemParam)]
struct Types<'w, 's> {
    /// The creatures' minds, whose types they hold.
    minds: Query<'w, 's, &'static Mind>,
    /// The hero.
    heroes: Query<'w, 's, (), With<Body>>,
    /// The hero's arts, whose kind is its class's type.
    hero: Option<Res<'w, HeroArts>>,
}

impl Types<'_, '_> {
    /// The type of the creature `entity`: its mind's ([`Mind`]), the hero's its class's
    /// ([`HeroArts::kind`]); none for another.
    fn of(&self, entity: Entity) -> Option<u32> {
        self.minds
            .get(entity)
            .map(|mind| mind.creature)
            .ok()
            .or_else(|| {
                self.heroes
                    .contains(entity)
                    .then(|| self.hero.as_ref().map(|hero| hero.kind))
                    .flatten()
            })
    }
}

/// The arts and the spells made (`made`): the maker, its type, the art's id and its level.
fn arts_made(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    mut made: MessageReader<Made>,
    types: Types,
) {
    let time = now(&time);
    for made in made.read() {
        events.push(
            Kind::Art,
            "made",
            time,
            json!({
                "maker": made.maker.to_string(),
                "type": types.of(made.maker),
                "art": made.art,
                "level": made.level,
            }),
        );
    }
}

/// The entries of each effect's id that a creature's list `effects` holds.
fn entries(effects: &Effects) -> BTreeMap<u32, usize> {
    let mut held = BTreeMap::new();
    for timed in effects.timed() {
        *held.entry(timed.effect.id).or_insert(0) += 1;
    }
    held
}

/// The effects given (`given`): an effect's id of which a creature's list holds more entries
/// than at the frame before, the creature, its type and the id; from a game's start or load on.
fn effects_given(
    mut events: ResMut<Events>,
    (time, state): (Res<Time<Virtual>>, Option<Res<State<AppState>>>),
    (lists, mut gone): (Query<(Entity, Ref<Effects>)>, RemovedComponents<Effects>),
    types: Types,
    mut seen: Local<Seen<HashMap<Entity, BTreeMap<u32, usize>>>>,
) {
    let turn = events.turned_on(Kind::Effect);
    let fresh = !in_game(state.as_deref()) || !seen.as_ref().is_some_and(|(was, _)| *was == turn);
    if fresh {
        gone.clear();
        *seen = in_game(state.as_deref()).then(|| {
            let held = lists.iter().map(|(entity, list)| (entity, entries(&list)));
            (turn, held.collect())
        });
        return;
    }
    let Some((_, before)) = seen.as_mut() else {
        return;
    };
    for entity in gone.read() {
        before.remove(&entity);
    }
    let time = now(&time);
    for (entity, list) in &lists {
        if !list.is_changed() {
            continue;
        }
        let holds = entries(&list);
        let had = before.get(&entity);
        for (&effect, &count) in &holds {
            if count > had.and_then(|had| had.get(&effect)).copied().unwrap_or(0) {
                events.push(
                    Kind::Effect,
                    "given",
                    time,
                    json!({
                        "creature": entity.to_string(),
                        "type": types.of(entity),
                        "effect": effect,
                    }),
                );
            }
        }
        before.insert(entity, holds);
    }
}

/// The hero's items picked up into its pack (`picked`), used (`used`), worn (`worn`: an item in
/// a slot of the equipment's that held another or none at the frame before), and activated item
/// sets (`set`: a set whose worn piece count reached at least 2): each item its type, its kind
/// (`category`: its category, `items.pak +0x2E`, none before the drops' tables are read) and,
/// worn, its slot; the worn and active sets from a game's start or load on.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources, queries and locals as arguments"
)]
fn items(
    mut events: ResMut<Events>,
    (time, state): (Res<Time<Virtual>>, Option<Res<State<AppState>>>),
    (mut taken, mut spent): (MessageReader<Taken>, MessageReader<Spent>),
    (pack, tables, holding): (
        Option<Res<Pack>>,
        Option<Res<crate::drops::Tables>>,
        Query<&crate::fight::Holding, With<Body>>,
    ),
    (mut seen, mut seen_sets): (Local<Seen<Vec<Option<u32>>>>, Local<Seen<BTreeMap<u8, u8>>>),
) {
    let time = now(&time);
    let category = |item: u32| tables.as_deref().map(|tables| tables.category(item));
    for &Taken(item) in taken.read() {
        events.push(
            Kind::Item,
            "picked",
            time,
            json!({ "item": item, "category": category(item) }),
        );
    }
    for &Spent(item) in spent.read() {
        events.push(
            Kind::Item,
            "used",
            time,
            json!({ "item": item, "category": category(item) }),
        );
    }
    let Some(pack) = pack.filter(|_| in_game(state.as_deref())) else {
        *seen = None;
        *seen_sets = None;
        return;
    };
    let turn = events.turned_on(Kind::Item);
    let worn: Vec<Option<u32>> = pack
        .worn
        .iter()
        .map(|worn| worn.as_ref().map(|(_, dropped)| dropped.item))
        .collect();
    if let Some((was, before)) = seen.as_ref()
        && *was == turn
    {
        for (slot, (&wears, &had)) in worn.iter().zip(before).enumerate() {
            if let Some(item) = wears
                && wears != had
            {
                events.push(
                    Kind::Item,
                    "worn",
                    time,
                    json!({ "item": item, "category": category(item), "slot": slot }),
                );
            }
        }
    }
    *seen = Some((turn, worn));
    let active_sets: BTreeMap<u8, u8> = holding
        .iter()
        .next()
        .map(|holding| {
            holding
                .0
                .sets
                .worn
                .sets()
                .filter(|&(_, pieces)| pieces >= 2)
                .collect()
        })
        .unwrap_or_default();
    if let Some((was, before)) = seen_sets.as_ref()
        && *was == turn
    {
        for (&set, &pieces) in &active_sets {
            if before.get(&set).copied().unwrap_or(0) < pieces {
                events.push(
                    Kind::Item,
                    "set",
                    time,
                    json!({ "set": set, "pieces": pieces }),
                );
            }
        }
    }
    *seen_sets = Some((turn, active_sets));
}

/// The hero's skills held or raised (`held`): each non-zero skill in [`HeroArts::skills`] when it
/// first appears or grows in level (and from empty on a fresh non-resumed game start when the kind
/// was already on, matching [`quest_steps`]; #7215).
fn skills_held(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    state: Option<Res<State<AppState>>>,
    arts: Option<Res<HeroArts>>,
    live: Option<Res<crate::scripts::ScriptState>>,
    (mut seen, mut begun): (Local<Seen<BTreeMap<u8, u32>>>, Local<bool>),
) {
    let Some(arts) = arts.filter(|_| in_game(state.as_deref())) else {
        *seen = None;
        *begun = true;
        return;
    };
    let turn = events.turned_on(Kind::Skill);
    let now_skills: BTreeMap<u8, u32> = arts
        .skills
        .iter()
        .filter(|&&(skill, level)| skill != 0 && level > 0)
        .copied()
        .collect();
    let resumed = live
        .as_deref()
        .is_some_and(crate::scripts::ScriptState::resumed);
    let before = match seen.take() {
        Some((was, before)) if was == turn => Some(before),
        None if *begun && !resumed => Some(BTreeMap::new()),
        _ => None,
    };
    *begun = false;
    if let Some(before) = before {
        let time = now(&time);
        for (&skill, &level) in &now_skills {
            if before.get(&skill).copied().unwrap_or(0) < level {
                events.push(
                    Kind::Skill,
                    "held",
                    time,
                    json!({ "skill": skill, "level": level }),
                );
            }
        }
    }
    *seen = Some((turn, now_skills));
}

/// The windows shown (`shown`) and hidden (`hidden`), each by its name ([`UiName`]): a named
/// node shown, its size not empty, with no named node above it, as `ui` lists a window (`ui_tree`);
/// from the kind's turning on. It looks at each frame's start (`First`), at the interface as the
/// frame before laid it out, so that a kind turned on as the game starts takes the first frame's
/// windows (the main menu) as shown.
fn windows(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    named: Query<(Entity, &UiName, &InheritedVisibility, &ComputedNode)>,
    parents: Query<&ChildOf>,
    names: Query<(), With<UiName>>,
    mut seen: Local<Seen<BTreeSet<&'static str>>>,
) {
    let shown: BTreeSet<&'static str> = named
        .iter()
        .filter(|&(entity, _, visible, computed)| {
            visible.get()
                && computed.size.x > 0.0
                && computed.size.y > 0.0
                && !parents
                    .iter_ancestors(entity)
                    .any(|above| names.contains(above))
        })
        .map(|(_, name, ..)| name.name)
        .collect();
    let turn = events.turned_on(Kind::Window);
    if let Some((was, before)) = seen.as_ref()
        && *was == turn
    {
        let time = now(&time);
        for &window in shown.difference(before) {
            if !crate::ui_tree::WINDOWS.contains(&window) {
                warn_once!("events: the window {window} is not among ui_tree::WINDOWS");
            }
            events.push(Kind::Window, "shown", time, json!({ "window": window }));
        }
        for &window in before.difference(&shown) {
            events.push(Kind::Window, "hidden", time, json!({ "window": window }));
        }
    }
    *seen = Some((turn, shown));
}

/// The scripts' functions run: those of the load in one record as the play starts (`loaded`,
/// `functions` their names, [`crate::scripts::ScriptState::take_loaded`]), as its sectors' thousands
/// would push all else out of the ring, then each of the play's by its name as it begins (`ran`,
/// `function`, [`crate::scripts::ScriptState::take_ran`]); taken from the scripts at every frame, so that
/// none waits, and told while the kind is on.
fn scripts_ran(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    live: Option<ResMut<crate::scripts::ScriptState>>,
) {
    let Some(mut live) = live else {
        return;
    };
    let (loaded, ran) = (live.take_loaded(), live.take_ran());
    if !events.takes(Kind::Script) {
        return;
    }
    let time = now(&time);
    if !loaded.is_empty() {
        events.push(Kind::Script, "loaded", time, json!({ "functions": loaded }));
    }
    for function in ran {
        events.push(Kind::Script, "ran", time, json!({ "function": function }));
    }
}

/// The sounds' samples that the channels played since the channel of events last took them, in
/// their order. Every play of the game's notes its sample here ([`PlayNoted::play_noted`]), as
/// `bevy_kira_audio` keeps a play's sample to itself; behind a lock, so that the systems that play
/// share it.
#[derive(Resource, Default, Debug)]
pub struct Played(Mutex<Vec<AssetId<bevy_kira_audio::AudioSource>>>);

impl Played {
    /// Notes a play of `sample`.
    fn note(&self, sample: &Handle<bevy_kira_audio::AudioSource>) {
        if let Ok(mut played) = self.0.lock() {
            played.push(sample.id());
        }
    }

    /// How many samples have been noted since the last take, for the tests.
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.0.lock().map_or(0, |played| played.len())
    }

    /// The samples noted since the last take, in their order.
    fn take(&self) -> Vec<AssetId<bevy_kira_audio::AudioSource>> {
        self.0
            .lock()
            .map(|mut played| std::mem::take(&mut *played))
            .unwrap_or_default()
    }
}

/// A channel's play that [`Played`] notes.
pub trait PlayNoted: AudioControl {
    /// Plays `sample` as the channel's `play` does, noting it in `played`.
    fn play_noted(
        &self,
        sample: Handle<bevy_kira_audio::AudioSource>,
        played: &Played,
    ) -> PlayAudioCommand<'_> {
        played.note(&sample);
        self.play(sample)
    }
}

impl<T: AudioControl> PlayNoted for T {}

/// The sounds played (`played`): each sample that a channel played, by its file under the assets
/// (`sound/samples/…`, `sound/music/…`). The plays noted are taken every frame, and told while the
/// kind is on.
fn sounds_played(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    (played, assets): (Res<Played>, Option<Res<AssetServer>>),
) {
    let samples = played.take();
    if !events.takes(Kind::Sound) {
        return;
    }
    let time = now(&time);
    for sample in samples {
        let file = assets
            .as_deref()
            .and_then(|assets| assets.get_path(sample))
            .map(|path| path.path().to_string_lossy().replace('\\', "/"));
        events.push(Kind::Sound, "played", time, json!({ "file": file }));
    }
}

/// The systems that record the channel's events in `Last`, after which a reader sees the
/// frame's (`coverage`).
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Recorded;

/// The channel and the systems of its kinds.
pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Events>()
            .init_resource::<Played>()
            .add_message::<Made>()
            .add_message::<Taken>()
            .add_message::<Spent>()
            .add_observer(death)
            .add_systems(
                Last,
                (
                    (strikes, experience).run_if(takes(Kind::Fight)),
                    quest_steps.run_if(takes(Kind::Quest)),
                    clips.run_if(takes(Kind::Clip)),
                    sectors.run_if(takes(Kind::Streaming)),
                    arts_made.run_if(takes(Kind::Art)),
                    effects_given.run_if(takes(Kind::Effect)),
                    items.run_if(takes(Kind::Item)),
                    skills_held.run_if(takes(Kind::Skill)),
                    scripts_ran,
                    sounds_played,
                )
                    .in_set(Recorded),
            )
            .add_systems(First, windows.run_if(takes(Kind::Window)));
    }
}

#[cfg(test)]
mod tests;
