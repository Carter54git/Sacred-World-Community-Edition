//! The coverage of the content run (#5476, #5756): the ids of each [`Category`] that have run
//! since `coverage on`, read from the events' channel (`events`), beside every id of it that the
//! assets' tables name, less those excluded with their reasons ([`EXCLUSIONS`]); the command
//! `coverage` reports them ([`Report`]). Off by default: nothing counts before `coverage on`, or
//! `--coverage FILE`, which keeps the counts across runs in its file ([`Kept`], #5757).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::events::{Events, Kind};
use crate::game::Data;

/// The content that cannot be reached, a [`Excluded`] each, which the report counts apart.
const EXCLUSIONS: &str = include_str!("../coverage-exclusions.ron");

/// The kinds of the events' channel that the categories read.
const READ: [Kind; 11] = [
    Kind::Fight,
    Kind::Streaming,
    Kind::Art,
    Kind::Effect,
    Kind::Item,
    Kind::Window,
    Kind::Script,
    Kind::Clip,
    Kind::Quest,
    Kind::Sound,
    Kind::Skill,
];

/// The types of the items' table whose records' categories are the items' kinds (docs/02 §6.1):
/// the equipment's and the creatures' `.GRN`, and the `.grn` upgrades'.
const ITEM_TYPES: [u8; 2] = [2, 34];

/// A kind of content that the coverage counts.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    /// The creature types killed, by the type of `tables/creatures.ron` (`fight`'s `death`).
    Creatures,
    /// The sectors spawned, `X,Y` (`streaming`'s `spawned`).
    Sectors,
    /// The arts and the spells made, by their ids (`art`'s `made`).
    Arts,
    /// The effects given to the creatures, by their ids (`effect`'s `given`).
    Effects,
    /// The items' kinds that the hero picked up, wore or used, by their categories (`item`'s
    /// `category`).
    Kinds,
    /// The equipment's slots that the hero wore an item in (`item`'s `worn`).
    Slots,
    /// The interface's windows shown, by their names (`window`'s `shown`).
    Windows,
    /// The scripts' functions run, by their names (`script`'s `ran`).
    Functions,
    /// The clips that the creatures began, `TYPE,CLIP` (`clip`'s `begun`).
    Clips,
    /// The quests' stages reached, `QUEST,STAGE` (`quest`'s records, [`crate::events::stage`]).
    Quests,
    /// The sounds played, by their files under the assets (`sound`'s `played`).
    Sounds,
    /// The hero skills held or raised, by their skill ids (`skill`'s `held`).
    Skills,
    /// The item sets activated with at least two worn pieces, by their set slots (`item`'s `set`).
    Sets,
    /// The specific item types picked up, worn or used (`item`'s `picked`, `worn`, `used`).
    Items,
}

impl Category {
    /// Every category, in the report's order.
    pub const ALL: [Category; 14] = [
        Category::Creatures,
        Category::Sectors,
        Category::Arts,
        Category::Effects,
        Category::Kinds,
        Category::Slots,
        Category::Windows,
        Category::Functions,
        Category::Clips,
        Category::Quests,
        Category::Sounds,
        Category::Skills,
        Category::Sets,
        Category::Items,
    ];

    /// Its name, as the report, the exclusions and a file of [`Kept`] give it.
    pub fn name(self) -> &'static str {
        match self {
            Category::Creatures => "creatures",
            Category::Sectors => "sectors",
            Category::Arts => "arts",
            Category::Effects => "effects",
            Category::Kinds => "kinds",
            Category::Slots => "slots",
            Category::Windows => "windows",
            Category::Functions => "functions",
            Category::Clips => "clips",
            Category::Quests => "quests",
            Category::Sounds => "sounds",
            Category::Skills => "skills",
            Category::Sets => "sets",
            Category::Items => "items",
        }
    }

    /// The ids that `event` tells have run, of this category: the load's functions all, else
    /// one or none ([`Self::one`]).
    fn of(self, event: &crate::events::Event) -> Vec<String> {
        match (self, event.kind, event.name) {
            (Category::Functions, Kind::Script, "loaded") => event
                .fields
                .get("functions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|function| function.as_str().map(str::to_owned))
                .collect(),
            _ => self.one(event).into_iter().collect(),
        }
    }

    /// The id that `event` tells has run, if it is of this category and tells one.
    fn one(self, event: &crate::events::Event) -> Option<String> {
        match (self, event.kind, event.name) {
            (Category::Creatures, Kind::Fight, "death") => {
                event.fields.get("type").map(Value::to_string)
            }
            (Category::Sectors, Kind::Streaming, "spawned") => {
                let sector = event.fields.get("sector")?.as_array()?;
                Some(format!("{},{}", sector.first()?, sector.get(1)?))
            }
            (Category::Arts, Kind::Art, "made") => event.fields.get("art").map(Value::to_string),
            (Category::Effects, Kind::Effect, "given") => {
                event.fields.get("effect").map(Value::to_string)
            }
            (Category::Kinds, Kind::Item, "picked" | "worn" | "used") => event
                .fields
                .get("category")
                .filter(|category| !category.is_null())
                .map(Value::to_string),
            (Category::Slots, Kind::Item, "worn") => event.fields.get("slot").map(Value::to_string),
            (Category::Windows, Kind::Window, "shown") => {
                event.fields.get("window")?.as_str().map(str::to_owned)
            }
            (Category::Quests, Kind::Quest, stage) => {
                Some(format!("{},{stage}", event.fields.get("quest")?.as_u64()?))
            }
            (Category::Clips, Kind::Clip, "begun") => {
                let creature = event.fields.get("type")?.as_u64()?;
                let clip = event.fields.get("clip")?.as_str()?;
                Some(format!("{creature},{clip}"))
            }
            (Category::Functions, Kind::Script, "ran") => {
                event.fields.get("function")?.as_str().map(str::to_owned)
            }
            (Category::Sounds, Kind::Sound, "played") => {
                event.fields.get("file")?.as_str().map(str::to_owned)
            }
            (Category::Skills, Kind::Skill, "held") => {
                event.fields.get("skill").map(Value::to_string)
            }
            (Category::Sets, Kind::Item, "set") => event.fields.get("set").map(Value::to_string),
            (Category::Items, Kind::Item, "picked" | "worn" | "used") => {
                event.fields.get("item").map(Value::to_string)
            }
            _ => None,
        }
    }
}

/// A content excluded from the coverage, with the reason it cannot be reached.
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Excluded {
    /// Its category.
    pub category: Category,
    /// Its id, as the report names it.
    pub id: String,
    /// Why it cannot be reached.
    pub reason: String,
}

/// The clips of the creature types that have a model, `TYPE,CLIP`, as `stage list TYPE` lists
/// them (`stage::types`, [`crate::motions::clips`]), read once, at the first report.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
struct Clips(BTreeSet<String>);

impl Clips {
    /// The clips of the types' models of `data`, each model read once.
    fn of(data: &Data) -> Result<Self, String> {
        let mut models: HashMap<String, Vec<crate::motions::Clip>> = HashMap::new();
        let mut clips = Clips::default();
        for (creature, model) in crate::stage::types(&data.0)? {
            let listed = match models.entry(model) {
                std::collections::hash_map::Entry::Occupied(read) => read.into_mut(),
                std::collections::hash_map::Entry::Vacant(unread) => {
                    let read = crate::motions::clips(&data.0.assets.join(unread.key()))
                        .map_err(|e| format!("{e:#}"))?;
                    unread.insert(read)
                }
            };
            clips.add(creature, listed);
        }
        Ok(clips)
    }

    /// The clips `listed` of the type `creature`.
    fn add(&mut self, creature: u32, listed: &[crate::motions::Clip]) {
        self.0.extend(
            listed
                .iter()
                .map(|clip| format!("{creature},{}", clip.name)),
        );
    }
}

/// The exclusions of [`EXCLUSIONS`].
fn exclusions() -> Result<Vec<Excluded>, String> {
    ron::from_str(EXCLUSIONS).map_err(|e| format!("coverage-exclusions.ron: {e}"))
}

/// The counting: whether it is on, the ids run by category, and the number of the next event it
/// reads.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Coverage {
    /// Whether it counts.
    pub on: bool,
    /// The ids run, by category.
    pub run: BTreeMap<Category, BTreeSet<String>>,
    /// The number of the next event of the channel to read.
    next: u64,
}

impl Coverage {
    /// Starts counting, the channel taking the kinds the categories read, from its next event;
    /// or stops, keeping the counts.
    pub fn turn(&mut self, on: bool, events: &mut Events) {
        if on && !self.on {
            events.turn(&READ, true);
            self.next = events.last() + 1;
        }
        self.on = on;
    }

    /// Counts the ids that the channel's events since the last read tell have run.
    pub fn read(&mut self, events: &Events) {
        for event in events.since(self.next, &READ) {
            for category in Category::ALL {
                let ids = category.of(event);
                if !ids.is_empty() {
                    self.run.entry(category).or_default().extend(ids);
                }
            }
        }
        self.next = events.last() + 1;
    }
}

/// The ids run, by the name of their category, as a file of [`Kept`] holds them.
pub type Counts = BTreeMap<String, BTreeSet<String>>;

/// The counts kept across runs in a file, as `--coverage FILE` asks (#5757): what it held as the
/// game started, which the command `coverage` reports with the run's, and into which the run's
/// counts are merged as the game ends ([`keep`]). The file is RON of [`Counts`], UTF-8 with LF
/// line ends; a category that this game does not know is kept as it is.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Kept {
    /// The file.
    pub path: PathBuf,
    /// What it held as the game started, none where there was no file.
    pub held: Counts,
    /// Whether the run's counts have been merged into it.
    merged: bool,
}

impl Kept {
    /// The counts kept in the file at `path`, none where there is no file; an error where it does
    /// not read.
    pub fn read(path: PathBuf) -> Result<Self, String> {
        Ok(Self {
            held: held(&path)?,
            path,
            merged: false,
        })
    }
}

/// What the file at `path` holds, none where there is no file.
fn held(path: &Path) -> Result<Counts, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Counts::new()),
        Err(e) => return Err(format!("reading {}: {e}", path.display())),
    };
    ron::from_str(&text).map_err(|e| format!("reading {}: {e}", path.display()))
}

/// The ids of each category that `held` holds and `run` has run, a union by category; the
/// categories of `held` alone kept as they are.
pub fn merged(held: &Counts, run: &BTreeMap<Category, BTreeSet<String>>) -> Counts {
    let mut merged = held.clone();
    for (category, ids) in run {
        merged
            .entry(category.name().to_owned())
            .or_default()
            .extend(ids.iter().cloned());
    }
    merged
}

/// Merges the ids that `run` has run into the file at `path` as it holds them now, and writes it
/// as RON with LF line ends: the counts written.
pub fn merge_into(
    path: &Path,
    run: &BTreeMap<Category, BTreeSet<String>>,
) -> Result<Counts, String> {
    let counts = merged(&held(path)?, run);
    let pretty = ron::ser::PrettyConfig::default().new_line("\n");
    let text = ron::ser::to_string_pretty(&counts, pretty)
        .map_err(|e| format!("writing {}: {e}", path.display()))?;
    std::fs::write(path, text + "\n").map_err(|e| format!("writing {}: {e}", path.display()))?;
    Ok(counts)
}

/// Merges the run's counts into the file of [`Kept`], once, as the game ends: the channel's last
/// events read first. The log tells what it wrote, or why it could not.
pub fn keep(world: &mut World) {
    let Some(kept) = world.get_resource::<Kept>() else {
        return;
    };
    if kept.merged {
        return;
    }
    let path = kept.path.clone();
    world.resource_scope(|world, mut coverage: Mut<Coverage>| {
        if coverage.on
            && let Some(events) = world.get_resource::<Events>()
        {
            coverage.read(events);
        }
        match merge_into(&path, &coverage.run) {
            Ok(counts) => info!(
                "coverage: {} ids kept in {}",
                counts.values().map(BTreeSet::len).sum::<usize>(),
                path.display()
            ),
            Err(e) => error!("coverage: {e}"),
        }
    });
    world.resource_mut::<Kept>().merged = true;
}

/// The ids run of each category: the run's, with those that the file of `kept` held as the game
/// started.
fn counted(coverage: &Coverage, kept: Option<&Kept>) -> BTreeMap<Category, BTreeSet<String>> {
    let mut counted = coverage.run.clone();
    if let Some(kept) = kept {
        for category in Category::ALL {
            if let Some(ids) = kept.held.get(category.name()) {
                counted
                    .entry(category)
                    .or_default()
                    .extend(ids.iter().cloned());
            }
        }
    }
    counted
}

/// Every id of each category that the assets' tables name: the denominators. The arts are those
/// of `tables/arts.ron`'s two tables, the effects those that the content gives
/// ([`opensacred_rules::fight::effects::GIVEN`]), the kinds the categories of the items' table's records of
/// [`ITEM_TYPES`], the slots the equipment's ([`opensacred_rules::equipment::SLOTS`]), the
/// windows those the interface names ([`crate::ui_tree::WINDOWS`]), and the functions those of the
/// tree played, `functions` ([`crate::scripts::ScriptState::functions`]), none out of a game, the clips
/// `clips` ([`Clips`]), the quests' stages `quests` ([`quest_stages`]) and the sounds' files
/// `sounds` ([`sounds`]).
fn every(
    data: &Data,
    functions: BTreeSet<String>,
    (clips, quests, sounds): (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>),
) -> Result<BTreeMap<Category, BTreeSet<String>>, String> {
    let creatures_table = data.0.tables.creatures().map_err(|e| format!("{e:#}"))?;
    let creatures = creatures_table
        .iter()
        .map(|creature| creature.id.to_string())
        .collect();
    let skills = creatures_table
        .iter()
        .filter(|creature| creature.class == 1)
        .flat_map(|creature| {
            creature
                .skills
                .iter()
                .chain(creature.skills_extra.iter())
                .copied()
        })
        .filter(|&skill| skill != 0)
        .map(|skill| skill.to_string())
        .collect();
    let sets = data
        .0
        .tables
        .item_sets()
        .map_err(|e| format!("{e:#}"))?
        .iter()
        .map(|set| set.slot.to_string())
        .collect();
    let items = data
        .0
        .tables
        .weapons()
        .map_err(|e| format!("{e:#}"))?
        .iter()
        .map(|weapon| weapon.id)
        .chain(
            data.0
                .tables
                .runes()
                .map_err(|e| format!("{e:#}"))?
                .iter()
                .copied(),
        )
        .map(|id| id.to_string())
        .collect();
    let sectors = data
        .0
        .world
        .sectors
        .iter()
        .map(|sector| format!("{},{}", sector.x, sector.y))
        .collect();
    let tables = data.0.tables.arts().map_err(|e| format!("{e:#}"))?;
    let arts = tables
        .spells
        .iter()
        .map(|spell| spell.id)
        .chain(tables.weapon_arts.iter().map(|art| art.id))
        .map(|id| id.to_string())
        .collect();
    let kinds = data
        .0
        .tables
        .items()
        .map_err(|e| format!("{e:#}"))?
        .iter()
        .filter(|item| ITEM_TYPES.contains(&item.kind))
        .map(|item| item.category().to_string())
        .collect();
    let slots = (0..opensacred_rules::equipment::SLOTS)
        .map(|slot| slot.to_string())
        .collect();
    Ok(BTreeMap::from([
        (Category::Creatures, creatures),
        (Category::Sectors, sectors),
        (Category::Arts, arts),
        (
            Category::Effects,
            opensacred_rules::fight::effects::GIVEN
                .iter()
                .map(u32::to_string)
                .collect(),
        ),
        (Category::Kinds, kinds),
        (Category::Slots, slots),
        (
            Category::Windows,
            crate::ui_tree::WINDOWS.map(str::to_owned).into(),
        ),
        (Category::Functions, functions),
        (Category::Clips, clips),
        (Category::Quests, quests),
        (Category::Sounds, sounds),
        (Category::Skills, skills),
        (Category::Sets, sets),
        (Category::Items, items),
    ]))
}

/// The sounds' files that the sound index `index` names and the assets hold (`held`), under the
/// assets: each sample's ([`crate::sound::sample_file`]) and each music's
/// ([`crate::sound::music_file`]); `build` leaves the dead ones out of the assets (#2649).
fn sounds(index: &opensacred_data::sound::Sound, held: impl Fn(&str) -> bool) -> BTreeSet<String> {
    let samples = index
        .samples
        .iter()
        .map(|&id| crate::sound::sample_file(id));
    samples
        .chain(index.music.iter().map(crate::sound::music_file))
        .filter(|file| held(file))
        .collect()
}

/// The stages that the quests `held` can reach, `QUEST,STAGE`, each quest by whether it has its
/// `OnLose` ([`crate::scripts::ScriptState::quests_held`]): set up, triggered and won, and lost where it
/// has one. A quest's `finished` (its flag 2 with no book entry that ended) is none's: every
/// quest's entry comes as it is entered, before it can end.
fn quest_stages(held: &BTreeMap<u32, bool>) -> BTreeSet<String> {
    use crate::events::stage;
    held.iter()
        .flat_map(|(&quest, &losable)| {
            [stage::SET_UP, stage::TRIGGERED, stage::WON]
                .into_iter()
                .chain(losable.then_some(stage::LOST))
                .map(move |stage| format!("{quest},{stage}"))
        })
        .collect()
}

/// A category's lines of the report: what of it has run, of how many, and what has not.
#[derive(Clone, Debug, PartialEq)]
pub struct Counted {
    /// The category.
    pub category: Category,
    /// The ids run, of those it names.
    pub run: BTreeSet<String>,
    /// Every id it names, less those excluded.
    pub all: BTreeSet<String>,
    /// Those excluded, with their reasons.
    pub excluded: Vec<Excluded>,
}

impl Counted {
    /// The ids not run, in their numbers' order ([`ordered`]).
    pub fn not_run(&self) -> Vec<&String> {
        ordered(self.all.difference(&self.run))
    }
}

/// `ids` in their numbers' order: each split at its commas, its parts compared as numbers where
/// they are, so that `9` comes before `10` and `2,9` before `2,10`.
fn ordered<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<&'a String> {
    let mut ids: Vec<&String> = ids.collect();
    ids.sort_by_cached_key(|id| {
        id.split(',')
            .map(|part| part.parse::<u64>().map_err(|_| part.to_owned()))
            .collect::<Vec<_>>()
    });
    ids
}

/// The command `coverage`'s report, a [`Counted`] a category.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// Whether it counts.
    pub on: bool,
    /// Each category's counts.
    pub categories: Vec<Counted>,
}

impl Report {
    /// The report of the ids `run` of each category, the counting `on` or not, against `every`
    /// id of each category, less `excluded`.
    pub fn of(
        on: bool,
        run: &BTreeMap<Category, BTreeSet<String>>,
        every: &BTreeMap<Category, BTreeSet<String>>,
        excluded: &[Excluded],
    ) -> Self {
        let categories = Category::ALL
            .into_iter()
            .map(|category| {
                let excluded: Vec<Excluded> = excluded
                    .iter()
                    .filter(|excluded| excluded.category == category)
                    .cloned()
                    .collect();
                let all: BTreeSet<String> = every
                    .get(&category)
                    .into_iter()
                    .flatten()
                    .filter(|id| !excluded.iter().any(|excluded| &excluded.id == *id))
                    .cloned()
                    .collect();
                let run = run
                    .get(&category)
                    .into_iter()
                    .flatten()
                    .filter(|id| all.contains(*id))
                    .cloned()
                    .collect();
                Counted {
                    category,
                    run,
                    all,
                    excluded,
                }
            })
            .collect();
        Self { on, categories }
    }

    /// Its lines: whether it counts, then each category's `run / all` and its excluded, and the
    /// ids not run.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![if self.on {
            "coverage on".to_owned()
        } else {
            "coverage off".to_owned()
        }];
        for counted in &self.categories {
            lines.push(format!(
                "{}: {} / {} run, {} excluded",
                counted.category.name(),
                counted.run.len(),
                counted.all.len(),
                counted.excluded.len()
            ));
            let not_run: Vec<&str> = counted.not_run().into_iter().map(String::as_str).collect();
            if !not_run.is_empty() {
                lines.push(format!("  not run: {}", not_run.join(" ")));
            }
        }
        lines
    }

    /// Its JSON, of the values of its lines ([`Self::lines`]).
    pub fn json(&self) -> Value {
        let categories: Vec<Value> = self
            .categories
            .iter()
            .map(|counted| {
                json!({
                    "category": counted.category.name(),
                    "run": ordered(counted.run.iter()),
                    "all": counted.all.len(),
                    "not_run": counted.not_run(),
                    "excluded": counted.excluded.iter().map(|excluded| json!({
                        "id": excluded.id,
                        "reason": excluded.reason,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        json!({ "on": self.on, "categories": categories })
    }
}

/// The command `coverage`: turns the counting on or off where `on` is given, then reports it,
/// with the counts of the file of [`Kept`] where there is one.
pub fn command(world: &mut World, on: Option<bool>) -> Result<Report, String> {
    if let Some(on) = on {
        world.resource_scope(|world, mut coverage: Mut<Coverage>| {
            let mut events = world
                .get_resource_mut::<Events>()
                .ok_or("no channel of events")?;
            coverage.turn(on, &mut events);
            Ok::<_, String>(())
        })?;
    }
    if !world.contains_resource::<Clips>() {
        let data = world
            .get_resource::<Data>()
            .ok_or("the assets are not read yet")?;
        let clips = Clips::of(data)?;
        world.insert_resource(clips);
    }
    let data = world
        .get_resource::<Data>()
        .ok_or("the assets are not read yet")?;
    let clips = world.resource::<Clips>();
    let live = world.get_resource::<crate::scripts::ScriptState>();
    let functions = live
        .map(|live| live.functions().map(str::to_owned).collect())
        .unwrap_or_default();
    let quests = live
        .map(|live| quest_stages(&live.quests_held()))
        .unwrap_or_default();
    let held = |file: &str| crate::files::exists(data.0.assets.join(file));
    let sounds = world
        .get_resource::<crate::sound::Index>()
        .map(|index| sounds(&index.0, held))
        .unwrap_or_default();
    let every = every(data, functions, (clips.0.clone(), quests, sounds))?;
    let coverage = world.resource::<Coverage>();
    let run = counted(coverage, world.get_resource::<Kept>());
    Ok(Report::of(coverage.on, &run, &every, &exclusions()?))
}

/// Turns the counting on as the game starts, for a file of [`Kept`].
fn start(mut coverage: ResMut<Coverage>, events: Option<ResMut<Events>>) {
    if let Some(mut events) = events {
        coverage.turn(true, &mut events);
    }
}

/// Merges the run's counts into the file of [`Kept`] once the game is to end ([`keep`]): at the
/// frame whose systems asked it to. The command `quit` merges them itself, as remote control runs
/// it after this.
fn ending(world: &mut World) {
    if world
        .get_resource::<Messages<AppExit>>()
        .is_some_and(|exits| !exits.is_empty())
    {
        keep(world);
    }
}

/// Counts what the channel's events of the frame tell has run, while the counting is on.
fn count(mut coverage: ResMut<Coverage>, events: Option<Res<Events>>) {
    if let Some(events) = events {
        coverage.read(&events);
    }
}

/// The coverage's counting.
pub struct CoveragePlugin;

impl Plugin for CoveragePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Coverage>()
            .add_systems(Startup, start.run_if(resource_exists::<Kept>))
            .add_systems(
                Last,
                (
                    count
                        .after(crate::events::Recorded)
                        .run_if(|coverage: Res<Coverage>| coverage.on),
                    ending.after(count).run_if(resource_exists::<Kept>),
                ),
            );
    }
}

#[cfg(test)]
mod tests;
