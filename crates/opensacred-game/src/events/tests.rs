use opensacred_rules::quests::{self, Standing};
use serde_json::json;

use super::*;
use crate::fight::Struck;

fn taking(kinds: &[Kind]) -> Events {
    let mut events = Events::default();
    events.turn(kinds, true);
    events
}

#[test]
fn the_ring_keeps_its_last_records_numbered_on() {
    let mut events = taking(&[Kind::Fight]);
    for at in 0..CAPACITY + 5 {
        events.push(
            Kind::Fight,
            "hit",
            f64::from(u32::try_from(at).unwrap()),
            json!({}),
        );
    }
    assert_eq!(events.last(), u64::try_from(CAPACITY + 5).unwrap());
    let kept: Vec<u64> = events.since(0, &[]).map(|event| event.seq).collect();
    assert_eq!(kept.len(), CAPACITY);
    assert_eq!(kept[0], 6);
    assert_eq!(kept.last(), Some(&events.last()));
}

#[test]
fn a_kind_not_taken_and_fields_not_an_object_are_not_recorded() {
    let mut events = taking(&[Kind::Quest]);
    events.push(Kind::Fight, "hit", 0.0, json!({}));
    events.push(Kind::Quest, "won", 0.0, json!(1));
    assert_eq!(events.last(), 0);
    events.push(Kind::Quest, "won", 0.5, json!({ "quest": 7 }));
    let event = events.since(0, &[]).next().unwrap();
    assert_eq!(
        event.json(),
        json!({ "seq": 1, "time": 0.5, "kind": "quest", "name": "won", "quest": 7 })
    );
}

#[test]
fn since_gives_the_records_from_a_number_on_of_the_kinds_asked() {
    let mut events = taking(&[]);
    events.push(Kind::Fight, "hit", 0.0, json!({}));
    events.push(Kind::Streaming, "spawned", 0.0, json!({}));
    events.push(Kind::Fight, "strike", 0.0, json!({}));
    let names = |after, kinds: &[Kind]| -> Vec<&str> {
        events.since(after, kinds).map(|event| event.name).collect()
    };
    assert_eq!(names(0, &[]), ["hit", "spawned", "strike"]);
    assert_eq!(names(1, &[]), ["hit", "spawned", "strike"]);
    assert_eq!(names(2, &[]), ["spawned", "strike"]);
    assert_eq!(names(0, &[Kind::Fight]), ["hit", "strike"]);
    assert_eq!(names(2, &[Kind::Fight, Kind::Clip]), ["strike"]);
    assert!(names(4, &[]).is_empty());
}

#[test]
fn turning_takes_the_kinds_named_or_all_and_numbers_each_turning_on() {
    let mut events = Events::default();
    events.turn(&[Kind::Fight, Kind::Clip], true);
    assert_eq!(
        events.taken().collect::<Vec<_>>(),
        [Kind::Fight, Kind::Clip]
    );
    let fight = events.turned_on(Kind::Fight);
    events.turn(&[], true);
    assert_eq!(events.taken().collect::<Vec<_>>(), Kind::ALL);
    assert_eq!(
        events.turned_on(Kind::Fight),
        fight,
        "a kind on stays as it was"
    );
    events.turn(&[Kind::Fight], false);
    assert!(!events.takes(Kind::Fight));
    assert_eq!(events.turned_on(Kind::Fight), 0);
    events.turn(&[Kind::Fight], true);
    assert_ne!(events.turned_on(Kind::Fight), fight);
    events.turn(&[], false);
    assert_eq!(events.taken().count(), 0);
}

fn seen(flags: &[(u32, u32)], standing: &[(u32, Standing)]) -> QuestsSeen {
    QuestsSeen {
        flags: flags.iter().copied().collect(),
        standing: standing.iter().copied().collect(),
    }
}

#[test]
fn the_quests_changes_are_named_by_the_flags_raised_and_the_book() {
    let before = seen(
        &[(1, quests::SET_UP), (2, quests::SET_UP | quests::ENTERED)],
        &[(2, Standing::Entered)],
    );
    let now = seen(
        &[
            (1, quests::SET_UP | quests::ENTERED),
            (2, quests::SET_UP | quests::ENTERED | quests::FINISHED),
            (3, quests::SET_UP | quests::ENTERED | quests::FINISHED),
            (4, quests::SET_UP | quests::FINISHED),
        ],
        &[
            (1, Standing::Entered),
            (2, Standing::Won),
            (3, Standing::Lost),
        ],
    );
    assert_eq!(
        before.changes(&now),
        [
            ("triggered", 1),
            ("won", 2),
            ("set-up", 3),
            ("triggered", 3),
            ("lost", 3),
            ("set-up", 4),
            ("finished", 4),
        ]
    );
    assert!(now.changes(&now).is_empty());
}

#[test]
fn a_quest_finished_whose_entry_ended_before_is_only_finished() {
    let before = seen(&[(5, quests::SET_UP)], &[(5, Standing::Won)]);
    let now = seen(
        &[(5, quests::SET_UP | quests::FINISHED)],
        &[(5, Standing::Won)],
    );
    assert_eq!(before.changes(&now), [("finished", 5)]);
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Struck>()
        .add_plugins(EventsPlugin);
    app
}

#[test]
fn a_strike_is_recorded_with_its_attacker_its_damages_and_the_health_after_it() {
    let mut app = app();
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Fight], true);
    let attacker = app.world_mut().spawn_empty().id();
    let target = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(Struck {
        target,
        attacker: Some(attacker),
        damage: 12,
        health: 30,
        most: 42,
        shooter: None,
        through: Some([10.0, 2.0, 0.0, 0.0]),
    });
    app.world_mut().write_message(Struck {
        target,
        attacker: None,
        damage: 0,
        health: 30,
        most: 42,
        shooter: None,
        through: None,
    });
    app.update();
    let events = app.world().resource::<Events>();
    let records: Vec<Value> = events
        .since(0, &[])
        .map(|event| {
            let mut record = event.json();
            record.as_object_mut().unwrap().remove("time");
            record
        })
        .collect();
    assert_eq!(
        records,
        [
            json!({
                "seq": 1, "kind": "fight", "name": "strike",
                "attacker": attacker.to_string(), "defender": target.to_string(),
                "damage": 12, "health": 30, "most": 42, "missed": false,
                "through": { "physical": 10.0, "fire": 2.0, "magic": 0.0, "poison": 0.0 },
            }),
            json!({
                "seq": 2, "kind": "fight", "name": "strike",
                "attacker": null, "defender": target.to_string(),
                "damage": 0, "health": 30, "most": 42, "missed": true, "through": null,
            }),
        ]
    );
}

#[test]
fn the_fights_messages_are_not_recorded_while_it_is_off() {
    let mut app = app();
    let target = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(Struck {
        target,
        attacker: None,
        damage: 3,
        health: 1,
        most: 4,
        shooter: None,
        through: Some([3.0, 0.0, 0.0, 0.0]),
    });
    app.update();
    assert_eq!(app.world().resource::<Events>().last(), 0);
}

#[test]
fn a_players_clips_are_told_as_they_begin_end_and_go_off_it() {
    use bevy::animation::RepeatAnimation;

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Struck>()
        .init_resource::<Assets<AnimationGraph>>()
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<Assets<Gltf>>()
        .add_plugins(EventsPlugin);
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Clip], true);
    let mut clip = AnimationClip::default();
    clip.set_duration(1.25);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip);
    let (graph, node) = AnimationGraph::from_clip(clip);
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let root = app.world_mut().spawn_empty().id();
    let player = app
        .world_mut()
        .spawn((
            AnimationPlayer::default(),
            AnimationGraphHandle(graph),
            ChildOf(root),
        ))
        .id();
    let step = |app: &mut App, change: &dyn Fn(&mut AnimationPlayer)| -> Vec<Value> {
        let from = app.world().resource::<Events>().last() + 1;
        change(&mut app.world_mut().get_mut::<AnimationPlayer>(player).unwrap());
        app.update();
        app.world()
            .resource::<Events>()
            .since(from, &[])
            .map(|event| {
                let mut record = event.json();
                let record_of = record.as_object_mut().unwrap();
                for field in ["seq", "time", "kind", "entity", "clip"] {
                    record_of.remove(field);
                }
                record
            })
            .collect()
    };
    assert!(step(&mut app, &|_| {}).is_empty(), "nothing plays yet");
    assert_eq!(
        step(&mut app, &|player| {
            player.play(node);
        }),
        [json!({ "name": "begun", "length": 1.25 })]
    );
    assert!(step(&mut app, &|_| {}).is_empty());
    assert_eq!(
        step(&mut app, &|player| {
            player
                .animation_mut(node)
                .unwrap()
                .set_repeat(RepeatAnimation::Count(0));
        }),
        [json!({ "name": "ended", "played": 0.0 })]
    );
    assert!(step(&mut app, &|_| {}).is_empty(), "its end told once");
    assert!(
        step(&mut app, &|player| {
            player.stop(node);
        })
        .is_empty(),
        "taken off after its end"
    );
    assert_eq!(
        step(&mut app, &|player| {
            player.play(node);
        }),
        [json!({ "name": "begun", "length": 1.25 })]
    );
    assert_eq!(
        step(&mut app, &|player| {
            player.stop(node);
        }),
        [json!({ "name": "ended", "played": null })]
    );
    let events = app.world().resource::<Events>();
    let last = events.since(0, &[]).last().unwrap().json();
    assert_eq!(
        last["entity"],
        json!(root.to_string()),
        "the top of the hierarchy"
    );
}
