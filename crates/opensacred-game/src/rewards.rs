//! The scripts' rewards (#1162; docs/re/netscript.md, "The rewards"): the records `AddExp` (17),
//! `AddGold` (18) and `Gewinn` (125) that the scripts ran, which `scripts` hands to [`Owed`]
//! apart from the world's records, carried out on the hero. `AddExp` adds its points to the hero's experience (`0x48D480`), `AddGold`
//! its amount to the hero's gold, less than 0 too, with a line of the amount and the game's word
//! for gold over the hero, light yellow, or red for a loss (`0x48DA40`); `Gewinn` gives a quest's
//! gold and experience by its flags and an item at most, laid beside the hero (`0x4AC940`,
//! `opensacred_rules::rewards`, #1386). `scripts` keeps them out of the functions of finished
//! quests and reads their variables. A side quest won may give the hero a rune of its class
//! (`0x45FC60`, #1386), and every experience that the hero gains shows a line of the points and
//! the game's word for experience over it (`0x57E160`).
//!
//! Each `Gewinn` counts the hero's quests and, by a second count, now and then has the hero drop
//! a piece of an item set before the rest (`0x4AC940`, `0x559BF0`, [`QuestCounts`], #2886).
//!
//! The item is made at a level of the sector's lowest and of the hero's
//! (`opensacred_rules::fight::Rules::reward_level`) and lies at rest 40 before the hero, as a
//! side quest's rune does (#2872).
//!
//! No reward of the release goes to another creature than the hero (docs/re/netscript.md, "The
//! rewards: `AddExp`, `AddGold` and `Gewinn`").

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use opensacred_data::netscript::{Body as RecordBody, Record, Value};
use opensacred_rules::rewards::{Prize, class_rune};

use crate::fight::{Experience, Rules};
use crate::game::{AppState, Difficulty};
use crate::hero::Body;
use crate::lines::{Says, Texts};
use crate::npcs::Npcs;
use crate::pickup::Pack;
use crate::terrain::Level;

/// The records' kinds: `AddExp`, `AddGold` and `Gewinn`.
const ADD_EXP: u16 = 17;
const ADD_GOLD: u16 = 18;
const PRIZE: u16 = 125;
/// The operands' tags: a creature's name, a number, and `Gewinn`'s other numbers' tag.
const NAME: u8 = 0x01;
const NUMBER: u8 = 0x0B;
const NUMBER_TOO: u8 = 0x9F;
/// The colours of a line of gold for a gain and a loss (`0xFFFFFF80`, `0xFFFF4040`).
const GAIN: Color = Color::srgb(1.0, 1.0, 0.5);
const LOSS: Color = Color::srgb(1.0, 0.25, 0.25);
/// The game's word for experience (the text 1071) and its line's colour (`0xFFFFFF20`,
/// `0x57E160`).
const EXPERIENCE_WORD: &str = "1071";
const EXPERIENCE_GAIN: Color = Color::srgb(1.0, 1.0, 32.0 / 255.0);
/// How far before the hero a reward's item is made, in world units (`0x45FD07`).
const LAID_BEFORE: f32 = 40.0;
/// The most of the count of a class's runes given (`0x424690`).
const MOST_GIVEN: u32 = 0xFFFE;

/// A side quest that an `ExitQuest` won (`scripts::Effects::won`), which may give the hero a
/// rune of its class (`0x46D362`, `0x45FC60`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestWon(pub u32);

/// The runes of its class that the quests gave the hero (the player's statistics' `+0x5710`,
/// `0x424690`), which weigh against the next
/// ([`opensacred_rules::drops::Rules::quest_rune_range`]); a save keeps it with the character, as
/// the original's keeps its player's statistics (`saves::Character`, #2799), and a new game starts
/// it at 0 ([`start`]).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RunesGiven(pub(crate) u32);

/// The rewards' records that the scripts ran and [`reward`] has not carried out yet, in order:
/// `scripts` hands them here, apart from the world's records that `npcs` takes, from its own
/// systems and from a function run outside them alike ([`owed`]), so that none is lost to the
/// frame's order (#5839).
#[derive(Resource, Default)]
pub struct Owed(pub Vec<Record>);

/// Whether `record` is a reward's, `AddExp`, `AddGold` or `Gewinn`, which goes to [`Owed`].
pub(crate) fn owed(record: &Record) -> bool {
    [ADD_EXP, ADD_GOLD, PRIZE].contains(&record.kind)
}

/// A game left leaves no reward owed or unearned marker to the next.
fn forget(mut owed: ResMut<Owed>, mut unearned: ResMut<Unearned>) {
    owed.0.clear();
    unearned.0 = false;
}

/// A new game's counts of the runes given (#2799) and of the quests (#2886), from nothing.
fn start(mut given: ResMut<RunesGiven>, mut counts: ResMut<QuestCounts>) {
    *given = RunesGiven::default();
    *counts = QuestCounts::default();
}

impl RunesGiven {
    /// Increments the player's runes-given counter (`+0x5710`, `0x424690`), saturating at
    /// [`MOST_GIVEN`].
    pub(crate) fn one_more(&mut self) {
        self.0 = (self.0 + 1).min(MOST_GIVEN);
    }
}

/// The hero's counts of its quests' rewards and of those since the last that had it drop a set's
/// piece (`opensacred_rules::rewards::QuestCounts`, its object's `+0x2CF` and `+0x2CD`), which a
/// save keeps with the character as the original's file keeps its object (`saves::Character`,
/// #2886), and a new game starts at 0 ([`start`]).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct QuestCounts(pub(crate) opensacred_rules::rewards::QuestCounts);

/// What laying a reward's item takes: the drops' tables and rolls, the assets, the hero's arts,
/// the town chest, the runes of its class given and the difficulty.
#[derive(SystemParam)]
struct Laying<'w> {
    tables: Option<Res<'w, crate::drops::Tables>>,
    dice: ResMut<'w, crate::drops::Dice>,
    assets: Res<'w, AssetServer>,
    arts: Option<Res<'w, crate::arts::HeroArts>>,
    chest: Option<Res<'w, crate::town_stash::Chest>>,
    sets: Option<Res<'w, crate::sets::WeaponSets>>,
    given: ResMut<'w, RunesGiven>,
    difficulty: Option<Res<'w, crate::game::Difficulty>>,
}

impl Laying<'_> {
    /// Lays `item` before the hero at `at`, turned `turned`, on `level`, made at the level
    /// `made_at` of the item maker's key `quality`.
    fn lay(
        &mut self,
        commands: &mut Commands,
        (at, turned, level): (Vec3, Quat, Level),
        (item, made_at, quality): (u32, u32, i64),
    ) {
        let Some(tables) = self.tables.as_deref() else {
            return;
        };
        let before = at + turned * Vec3::X * LAID_BEFORE;
        let laid = crate::drops::lay_reward(
            commands,
            (
                &self.assets,
                tables,
                &mut self.dice,
                self.difficulty.as_deref().map(|d| d.0).unwrap_or_default(),
            ),
            (before, level),
            (item, made_at, quality),
        );
        if let Some(laid) = laid {
            info!("rewards: laid {laid}");
        }
    }

    /// Has the hero of `base` at `level`, carrying `pack`, standing at `at` on `floor`, drop a
    /// set's piece of a quest's reward (`0x4AC940`): one of a least level up to its own
    /// (`opensacred_rules::drops::Catalogue::reward_set_piece`), thrown from it as a creature's
    /// drop is (`drops::hero_forced`); none where none is.
    fn drop_piece(
        &mut self,
        commands: &mut Commands,
        (at, floor): (Vec3, Level),
        (base, level, holding, pack): (
            &crate::fight::Base,
            u32,
            Option<&crate::fight::Holding>,
            &Pack,
        ),
    ) {
        let Some(tables) = self.tables.as_deref() else {
            return;
        };
        let Some(piece) = tables.catalogue().reward_set_piece(level, &mut self.dice.0) else {
            debug!("rewards: no set's piece of a least level up to {level}");
            return;
        };
        let mut hero = crate::drops::hero(base, level, holding);
        crate::drops::carrying(
            &mut hero,
            (pack, self.chest.as_deref(), self.sets.as_deref()),
            self.arts.as_deref(),
            tables,
        );
        let difficulty = self.difficulty.as_deref().map(|d| d.0).unwrap_or_default();
        let made = crate::drops::hero_forced(
            commands,
            (&self.assets, tables, &mut self.dice, difficulty),
            (&hero, at, floor),
            piece,
        );
        info!("rewards: the hero drops the set's piece {piece} ({made:?})");
    }
}

/// A record's numbers of its tags `0x0B` and `0x9F`, in their order in the record, the first
/// three. The scripts' calls hold each tag's numbers together, the `0x0B`s before the `0x9F`s;
/// of the orders that the trees' `Gewinn`s take (`0B 0B 0B`, `0B 9F 9F`, `9F 9F 9F`, `0B 9F 0B`),
/// only the last differs, a variable's value between two numbers, which is put back there.
fn numbers(record: &Record) -> Vec<i32> {
    let RecordBody::Operands(ops) = &record.body else {
        return Vec::new();
    };
    let of = |tag: u8| -> Vec<i32> {
        ops.iter()
            .filter(|op| op.tag == tag)
            .filter_map(|op| match op.value {
                Value::I32(n) => Some(n),
                Value::U16(n) => Some(i32::from(n)),
                Value::U8(n) => Some(i32::from(n)),
                _ => None,
            })
            .collect()
    };
    let (numbers, too) = (of(NUMBER), of(NUMBER_TOO));
    match (numbers.as_slice(), too.as_slice()) {
        (&[first, last], &[between]) => vec![first, between, last],
        _ => numbers.into_iter().chain(too).take(3).collect(),
    }
}

/// Whether a record names the hero: by `HERO`, case aside, or by no name (nameless `AddGold`
/// defaults to `"hero"`, `0x94E118`; every reachable `AddExp` names `HERO`).
fn for_hero(record: &Record) -> bool {
    let RecordBody::Operands(ops) = &record.body else {
        return true;
    };
    ops.iter()
        .filter(|op| op.tag == NAME)
        .all(|op| match &op.value {
            Value::Str(name) | Value::Name(name) => name.eq_ignore_ascii_case("hero"),
            _ => true,
        })
}

/// What the rewards change of the hero: its pack, its experience by the fight's rules, on the
/// game's difficulty, and its counts of its quests.
type Gains<'w> = (
    ResMut<'w, Pack>,
    ResMut<'w, Experience>,
    Res<'w, Rules>,
    Option<Res<'w, Difficulty>>,
    ResMut<'w, QuestCounts>,
);

/// Gives the hero the rewards that the scripts ran ([`Owed`]), once it is in the world.
fn reward(
    mut commands: Commands,
    mut owed: ResMut<Owed>,
    (mut pack, mut experience, rules, difficulty, mut counts): Gains,
    npcs: Option<Res<Npcs>>,
    texts: Option<Res<Texts>>,
    mut laying: Laying,
    heroes: Query<(
        Entity,
        &Transform,
        &crate::fight::Base,
        Option<&crate::fight::Holding>,
        &Body,
    )>,
) {
    if owed.0.is_empty() {
        return;
    }
    let Some((hero, at, base, holding, body)) = heroes.iter().next() else {
        return;
    };
    let records = std::mem::take(&mut owed.0);
    let gold = |commands: &mut Commands, pack: &mut Pack, amount: i64| {
        pack.add_gold(amount);
        let colour = if amount < 1 { LOSS } else { GAIN };
        Says::add(commands, hero, Says::gold(amount, texts.as_deref(), colour));
    };
    for record in &records {
        if !for_hero(record) {
            debug!("rewards: a reward to another creature than the hero is not followed");
            continue;
        }
        let numbers = numbers(record);
        let level = experience.0.level;
        match record.kind {
            ADD_EXP => {
                let points = numbers.last().copied().unwrap_or(0);
                if let Ok(points) = u64::try_from(points)
                    && points > 0
                {
                    info!("rewards: the hero gains {points} experience");
                    experience.0.add(points, &rules.0);
                }
            }
            ADD_GOLD => {
                let amount = i64::from(numbers.last().copied().unwrap_or(0));
                if amount != 0 {
                    info!("rewards: the hero's gold changes by {amount}");
                    gold(&mut commands, &mut pack, amount);
                }
            }
            _ => {
                // The hero's quests counted, and now and then a set's piece that it drops, before
                // the rest (`0x4AC940`, #2886).
                if counts.0.count(&mut laying.dice.0) {
                    laying.drop_piece(
                        &mut commands,
                        (at.translation, body.level()),
                        (base, level, holding, &pack),
                    );
                }
                let prize = Prize::of(&numbers);
                if let Some(amount) = prize.gold(level) {
                    info!("rewards: a quest's reward of {amount} gold ({prize:?})");
                    gold(&mut commands, &mut pack, amount);
                }
                let (x, z) = (at.translation.x, at.translation.z);
                let middle = npcs.as_deref().and_then(|npcs| {
                    let (cx, cy) = crate::paths::cell_of(x, z);
                    npcs.middle((u32::try_from(cx).ok()?, u32::try_from(cy).ok()?))
                });
                let difficulty = difficulty.as_deref().map(|d| d.0).unwrap_or_default();
                if let Some(points) =
                    prize.experience(i64::from(middle.unwrap_or(0)), level, difficulty)
                {
                    info!("rewards: a quest's reward of {points} experience ({prize:?})");
                    experience.0.add(points, &rules.0);
                }
                // Its item, one at most, made beside the hero (#1386).
                let Some(tables) = laying.tables.as_deref() else {
                    continue;
                };
                let mut drops_hero = crate::drops::hero(base, level, holding);
                crate::drops::carrying(
                    &mut drops_hero,
                    (&pack, laying.chest.as_deref(), laying.sets.as_deref()),
                    laying.arts.as_deref(),
                    tables,
                );
                let quality = prize.quality(difficulty, tables.rules(), &mut laying.dice.0);
                let Some(item) =
                    prize.item(tables.catalogue(), &drops_hero, quality, &mut laying.dice.0)
                else {
                    continue;
                };
                info!(
                    "rewards: a quest's reward of the item {} ({prize:?})",
                    item.item
                );
                if item.class_rune {
                    laying.given.one_more();
                }
                // At a level of the sector's lowest and of the hero's (`0x4AD8CB`, #2872).
                let made_at = npcs.as_deref().map_or(level, |npcs| {
                    npcs.reward_level(level, at.translation, &mut laying.dice.0)
                });
                laying.lay(
                    &mut commands,
                    (at.translation, at.rotation, body.level()),
                    (item.item, made_at, quality),
                );
            }
        }
    }
}

/// A side quest won gives the hero a rune of its class by the chance of its arts and runes over
/// its level (`0x46D362`, `0x45FC60`; `opensacred_rules::drops::Rules::quest_rune_range`), laid
/// before it.
fn quest_runes(
    mut commands: Commands,
    mut won: MessageReader<QuestWon>,
    experience: Res<Experience>,
    pack: Res<Pack>,
    mut laying: Laying,
    heroes: Query<(
        &Transform,
        &crate::fight::Base,
        Option<&crate::fight::Holding>,
        &Body,
    )>,
) {
    for &QuestWon(quest) in won.read() {
        let (Some(tables), Some((at, base, holding, body))) =
            (laying.tables.as_deref(), heroes.iter().next())
        else {
            continue;
        };
        let mut hero = crate::drops::hero(base, experience.0.level, holding);
        crate::drops::carrying(
            &mut hero,
            (&pack, laying.chest.as_deref(), laying.sets.as_deref()),
            laying.arts.as_deref(),
            tables,
        );
        let range = tables.rules().quest_rune_range(&hero, &mut laying.given.0);
        if !tables.rules().rune_given(range, &mut laying.dice.0) {
            debug!("rewards: quest {quest} won, no rune (of 0 to {range})");
            continue;
        }
        let Some(rune) = class_rune(hero.creature, tables.catalogue(), &mut laying.dice.0) else {
            continue;
        };
        info!("rewards: quest {quest} won, the rune {rune} (of 0 to {range})");
        laying.given.one_more();
        laying.lay(
            &mut commands,
            (at.translation, at.rotation, body.level()),
            (rune, experience.0.level, 0),
        );
    }
}

/// Whether the hero's experience was put back or carried since [`experience_line`] last looked
/// (`saves`), not gained: no line shows of it.
#[derive(Resource, Default)]
pub struct Unearned(pub bool);

/// Shows a line of the experience the hero gained over it (`0x57E160`: the engine's event 6 of
/// the points and the game's word for experience, at each gain of a player's): the gains of a
/// frame together (docs/decisions/netscript.md, "Experience gains of a frame shown in one line");
/// none of an experience put back or carried ([`Unearned`]).
fn experience_line(
    mut commands: Commands,
    (experience, mut unearned): (Res<Experience>, ResMut<Unearned>),
    mut last: Local<Option<u64>>,
    texts: Option<Res<Texts>>,
    heroes: Query<Entity, With<Body>>,
) {
    let points = experience.0.points;
    let Some(before) = last.replace(points) else {
        return;
    };
    if std::mem::take(&mut unearned.0) {
        return;
    }
    let (Some(hero), Some(gained)) = (heroes.iter().next(), points.checked_sub(before)) else {
        return;
    };
    if gained == 0 {
        return;
    }
    let word = texts
        .as_deref()
        .and_then(|texts| texts.named(EXPERIENCE_WORD))
        .unwrap_or_default();
    Says::add(
        &mut commands,
        hero,
        Says::own(
            format!("{gained} {word}").trim_end().to_owned(),
            EXPERIENCE_GAIN,
        ),
    );
}

/// The scripts' rewards.
pub struct RewardsPlugin;

impl Plugin for RewardsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunesGiven>()
            .init_resource::<QuestCounts>()
            .init_resource::<Unearned>()
            .init_resource::<Owed>()
            .add_message::<QuestWon>()
            .add_systems(OnEnter(AppState::InGame), start)
            .add_systems(OnExit(AppState::InGame), forget)
            .add_systems(
                Update,
                (reward, quest_runes, experience_line)
                    .chain()
                    .before(crate::npcs::script_records)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use opensacred_data::netscript::Operand;

    use super::*;

    fn record(kind: u16, ops: Vec<(u8, Value)>) -> Record {
        Record {
            kind,
            body: RecordBody::Operands(
                ops.into_iter()
                    .map(|(tag, value)| Operand { tag, value })
                    .collect(),
            ),
        }
    }

    #[test]
    fn a_reward_reads_its_numbers_and_its_creature() {
        let prize = record(
            PRIZE,
            vec![
                (NUMBER, Value::I32(2)),
                (NUMBER, Value::I32(10)),
                (NUMBER, Value::I32(3)),
            ],
        );
        assert_eq!(numbers(&prize), [2, 10, 3]);
        assert!(for_hero(&prize));
        let named = |name: &str| {
            record(
                ADD_GOLD,
                vec![(NAME, Value::Str(name.into())), (NUMBER, Value::I32(-100))],
            )
        };
        // A variable's value between two numbers, as quest 10259's reward holds it.
        let between = record(
            PRIZE,
            vec![
                (NUMBER, Value::I32(1)),
                (NUMBER, Value::I32(3)),
                (NUMBER_TOO, Value::I32(7)),
            ],
        );
        assert_eq!(numbers(&between), [1, 7, 3]);
        assert!(for_hero(&named("HERO")));
        assert!(!for_hero(&named("someone")));
        assert_eq!(numbers(&named("hero")), [-100]);
    }

    /// The rewards that `scripts` handed on are the hero's at the next run, whatever the frame's
    /// order (#5839): an `AddGold` and an `AddExp` owed are given and the queue emptied, and
    /// another creature's gold is not.
    #[test]
    fn the_rewards_owed_are_given_once_and_taken_away() {
        let to = |name: &str, kind: u16, amount: i32| {
            record(
                kind,
                vec![
                    (NAME, Value::Str(name.into())),
                    (NUMBER, Value::I32(amount)),
                ],
            )
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_resource::<Pack>()
            .init_resource::<Experience>()
            .init_resource::<Rules>()
            .init_resource::<QuestCounts>()
            .init_resource::<RunesGiven>()
            .insert_resource(crate::drops::Dice(crate::seed::dice(1)))
            .insert_resource(Owed(vec![
                to("hero", ADD_GOLD, 3000),
                to("hero", ADD_EXP, 1000),
                to("someone", ADD_GOLD, 5),
            ]))
            .add_systems(Update, reward);
        app.world_mut().spawn((
            Transform::default(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Body::standing(),
        ));
        app.update();
        app.update();
        let world = app.world();
        assert_eq!(world.resource::<Pack>().gold, 3000);
        assert_eq!(world.resource::<Experience>().0.points, 1000);
        assert!(world.resource::<Owed>().0.is_empty());
    }

    /// A run's records parted: the rewards' to [`Owed`], the rest to the world's records.
    #[test]
    fn only_the_rewards_records_are_owed() {
        let kinds = [ADD_EXP, 1, ADD_GOLD, 22, PRIZE];
        let owed: Vec<u16> = kinds
            .iter()
            .map(|&kind| record(kind, Vec::new()))
            .filter(owed)
            .map(|record| record.kind)
            .collect();
        assert_eq!(owed, [ADD_EXP, ADD_GOLD, PRIZE]);
    }
}
