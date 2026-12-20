//! The channel of the game's events for the tools (docs/10 §8, #5321): a ring of records beside
//! the log's ([`Events`]), each numbered, at the game's time, of a [`Kind`] and a name with its
//! fields, which remote control's `opensacred/events` reads and the command `events` turns on.
//! Each kind's system reads what the game already sends or holds, and runs only while its kind is
//! on: the fight's messages and deaths, named as the original's driver's traces of its group
//! `fight` name theirs (docs/03 §3.8); the quests' flags and the quest book; the animation
//! players' clips; the sectors spawned.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use bevy::animation::ActiveAnimation;
use bevy::animation::graph::{
    AnimationGraphHandle, AnimationGraphNode, AnimationNodeIndex, AnimationNodeType,
};
use bevy::gltf::Gltf;
use bevy::prelude::*;
use clap::ValueEnum;
use opensacred_rules::quests;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::fight::{Experience, Hit, Struck};
use crate::game::AppState;
use crate::npcs::Dies;
use crate::sectors::Streamer;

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
}

impl Kind {
    /// Every kind.
    pub const ALL: [Kind; 4] = [Kind::Fight, Kind::Quest, Kind::Clip, Kind::Streaming];

    /// Those that remote control turns on as it starts: the clips' many records only on asking.
    pub const REMOTE: [Kind; 3] = [Kind::Fight, Kind::Quest, Kind::Streaming];

    /// Its name, as the records and the command give it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Fight => "fight",
            Kind::Quest => "quest",
            Kind::Clip => "clip",
            Kind::Streaming => "streaming",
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
                changes.push(("set-up", quest));
            }
            if raised & quests::ENTERED != 0 {
                changes.push(("triggered", quest));
            }
            if raised & quests::FINISHED != 0 {
                let ended = now.standing.get(&quest) != self.standing.get(&quest);
                changes.push(match now.standing.get(&quest) {
                    Some(quests::Standing::Won) if ended => ("won", quest),
                    Some(quests::Standing::Lost) if ended => ("lost", quest),
                    _ => ("finished", quest),
                });
            }
        }
        changes
    }
}

/// The quests' transitions, by their flags and book entries as they change; from a game's start
/// or load on.
fn quest_steps(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    (state, live): (
        Option<Res<State<AppState>>>,
        Option<NonSend<crate::scripts::Live>>,
    ),
    mut seen: Local<Seen<QuestsSeen>>,
) {
    let Some(live) = live.filter(|_| in_game(state.as_deref())) else {
        *seen = None;
        return;
    };
    let (turn, now_seen) = (events.turned_on(Kind::Quest), QuestsSeen::of(live.quests()));
    if let Some((was, before)) = seen.as_ref()
        && *was == turn
    {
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
/// hierarchy, the clip's name in its model, its length in seconds), a replay again, and end
/// (`ended`: finished, at the time it had played, or taken off its player).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries and resources one by one"
)]
fn clips(
    mut events: ResMut<Events>,
    time: Res<Time<Virtual>>,
    players: Query<(Entity, &AnimationPlayer, &AnimationGraphHandle)>,
    parents: Query<&ChildOf>,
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

/// The channel and the systems of its kinds.
pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Events>()
            .add_observer(death)
            .add_systems(
                Last,
                (
                    (strikes, experience).run_if(takes(Kind::Fight)),
                    quest_steps.run_if(takes(Kind::Quest)),
                    clips.run_if(takes(Kind::Clip)),
                    sectors.run_if(takes(Kind::Streaming)),
                ),
            );
    }
}

#[cfg(test)]
mod tests;
