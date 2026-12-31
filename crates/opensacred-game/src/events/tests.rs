use opensacred_rules::quests::{self, Standing};
use serde_json::json;

use super::*;
use crate::fight::Struck;
use crate::fixed_step::LoadTracked as _;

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
    // A creature's player, its type told.
    let root = app.world_mut().spawn(mind(567)).id();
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
        [json!({ "name": "begun", "type": 567, "length": 1.25 })]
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
    // A creature that dies, its mind taken off and its corpse laid, tells its corpse's type.
    app.world_mut()
        .entity_mut(root)
        .remove::<crate::ai::Mind>()
        .insert(crate::npcs::Corpse {
            creature: 76,
            class: 2,
            dialogue: false,
            level: None,
            hostile: true,
            flags: 1,
            spell: 0,
        });
    assert_eq!(
        step(&mut app, &|player| {
            player.play(node);
        }),
        [json!({ "name": "begun", "type": 76, "length": 1.25 })]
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

/// The records from `after` on, without their times.
fn records_after(app: &App, after: u64) -> Vec<Value> {
    app.world()
        .resource::<Events>()
        .since(after, &[])
        .map(|event| {
            let mut record = event.json();
            record.as_object_mut().unwrap().remove("time");
            record.as_object_mut().unwrap().remove("seq");
            record
        })
        .collect()
}

/// A creature's mind of the type `creature`.
fn mind(creature: u32) -> crate::ai::Mind {
    crate::ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (creature, 2),
    )
}

#[test]
fn an_art_made_is_told_with_its_maker_its_type_and_its_level() {
    let mut app = app();
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Art], true);
    let wolf = app.world_mut().spawn(mind(567)).id();
    let nobody = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(Made {
        maker: wolf,
        art: 1032,
        level: 4,
    });
    app.world_mut().write_message(Made {
        maker: nobody,
        art: 12,
        level: 1,
    });
    app.update();
    assert_eq!(
        records_after(&app, 0),
        [
            json!({
                "kind": "art", "name": "made",
                "maker": wolf.to_string(), "type": 567, "art": 1032, "level": 4,
            }),
            json!({
                "kind": "art", "name": "made",
                "maker": nobody.to_string(), "type": null, "art": 12, "level": 1,
            }),
        ]
    );
}

#[test]
fn an_effect_is_told_as_a_creatures_list_holds_more_of_its_id_from_the_frame_before() {
    use opensacred_rules::fight::Effect;

    let mut app = app();
    app.insert_resource(State::new(AppState::InGame));
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Effect], true);
    let mut held = crate::effects::Effects::default();
    held.add(Effect::new(3, 1.0), 10.0);
    let wolf = app.world_mut().spawn((mind(567), held)).id();
    app.update();
    assert!(
        records_after(&app, 0).is_empty(),
        "what a list holds as the kind turns on is not given"
    );
    let add = |app: &mut App, id| {
        app.world_mut()
            .get_mut::<crate::effects::Effects>(wolf)
            .unwrap()
            .add(Effect::new(id, 1.0), 10.0);
        app.update();
    };
    add(&mut app, 7);
    add(&mut app, 3);
    app.update();
    assert_eq!(
        records_after(&app, 0),
        [
            json!({
                "kind": "effect", "name": "given",
                "creature": wolf.to_string(), "type": 567, "effect": 7,
            }),
            json!({
                "kind": "effect", "name": "given",
                "creature": wolf.to_string(), "type": 567, "effect": 3,
            }),
        ]
    );
}

#[test]
fn the_heros_items_are_told_as_it_picks_up_uses_and_wears_them() {
    let mut app = app();
    app.insert_resource(State::new(AppState::InGame))
        .init_resource::<Pack>();
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Item], true);
    app.update();
    app.world_mut().write_message(Taken(500));
    app.world_mut().write_message(Spent(501));
    let worn = opensacred_rules::drops::Dropped {
        kind: opensacred_rules::drops::Kind::Weapon,
        item: 7919,
        level: 1,
        key: 0,
        quality: 0,
        amount: 1,
        values: None,
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    };
    app.world_mut().resource_mut::<Pack>().worn[3] = Some((1, worn));
    app.update();
    app.update();
    assert_eq!(
        records_after(&app, 0),
        [
            json!({ "kind": "item", "name": "picked", "item": 500, "category": null }),
            json!({ "kind": "item", "name": "used", "item": 501, "category": null }),
            json!({ "kind": "item", "name": "worn", "item": 7919, "category": null, "slot": 3 }),
        ]
    );
}

#[test]
fn a_window_is_told_by_its_name_as_it_shows_and_hides_and_its_controls_are_not() {
    let mut app = app();
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Window], true);
    let sized = || ComputedNode {
        size: Vec2::splat(10.0),
        ..default()
    };
    let shown = InheritedVisibility::VISIBLE;
    // What shows as the kind turns on is its start.
    app.world_mut()
        .spawn((UiName::new(crate::ui_tree::TASKBAR), shown, sized()));
    app.update();
    let inventory = app
        .world_mut()
        .spawn((UiName::new(crate::ui_tree::INVENTORY), shown, sized()))
        .id();
    app.world_mut().spawn((
        UiName::new("UI_TABSHEET_INVENTORY"),
        shown,
        sized(),
        ChildOf(inventory),
    ));
    // A window laid out to no size shows not.
    app.world_mut().spawn((
        UiName::new(crate::ui_tree::EQUIPMENT),
        shown,
        ComputedNode::default(),
    ));
    app.update();
    *app.world_mut()
        .get_mut::<InheritedVisibility>(inventory)
        .unwrap() = InheritedVisibility::HIDDEN;
    app.update();
    assert_eq!(
        records_after(&app, 0),
        [
            json!({ "kind": "window", "name": "shown", "window": "UI_WND_INVENTORY" }),
            json!({ "kind": "window", "name": "hidden", "window": "UI_WND_INVENTORY" }),
        ]
    );
}

#[test]
fn a_sound_is_told_by_its_file_as_a_channel_plays_it_and_none_before_the_kind_is_on() {
    use bevy_kira_audio::{AudioChannel, AudioSource, MainTrack};
    let mut app = app();
    app.add_plugins(AssetPlugin::default())
        .init_asset::<AudioSource>();
    let load = |app: &App, file: &str| {
        app.world()
            .resource::<AssetServer>()
            .load_tracked::<AudioSource>(file.to_owned())
    };
    let (step, music) = (
        load(&app, "sound/samples/00100.opus"),
        load(&app, "sound/music/MUSIC_WOOD01.opus"),
    );
    let channel = AudioChannel::<MainTrack>::default();
    // A play before the kind turns on is taken, and not told.
    channel.play_noted(step.clone(), app.world().resource::<Played>());
    app.update();
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Sound], true);
    channel.play_noted(music, app.world().resource::<Played>());
    channel.play_noted(step, app.world().resource::<Played>());
    app.update();
    assert_eq!(
        records_after(&app, 0),
        [
            json!({ "kind": "sound", "name": "played", "file": "sound/music/MUSIC_WOOD01.opus" }),
            json!({ "kind": "sound", "name": "played", "file": "sound/samples/00100.opus" }),
        ]
    );
}

#[test]
fn a_new_games_quests_are_told_from_none_and_a_loaded_ones_from_what_it_holds() {
    let set_up = seen(&[(12, quests::SET_UP)], &[]);
    let from = |seen: Seen<QuestsSeen>, turn, begun| {
        quests_before(seen, turn, begun).map(|before| before.changes(&set_up))
    };
    // A new game that the kind saw begin: its load's quest set up.
    assert_eq!(from(None, 1, (true, false)), Some(vec![("set-up", 12)]));
    // A loaded save's, or a game the kind was turned on in, starts from what it holds.
    assert_eq!(from(None, 1, (true, true)), None);
    assert_eq!(from(None, 1, (false, false)), None);
    // The frame before's, of the same turning on; of another, the frame's are the start.
    assert_eq!(
        from(Some((1, seen(&[], &[]))), 1, (false, false)),
        Some(vec![("set-up", 12)])
    );
    assert_eq!(from(Some((1, seen(&[], &[]))), 2, (false, false)), None);
}

#[test]
fn skills_held_and_active_sets_emit_events_for_coverage() {
    let mut app = app();
    app.insert_resource(State::new(AppState::InGame))
        .insert_resource(Pack::default())
        .insert_resource(HeroArts {
            arts: opensacred_rules::arts::Arts::default(),
            kind: 1,
            tables: std::sync::Arc::new(opensacred_data::tables::Arts::default()),
            skills: vec![(2, 1)],
            shortening: opensacred_rules::arts::Shortening::default(),
            combo_uses: None,
            speeds: opensacred_rules::arts::Speeds::default(),
        });
    let hero = app
        .world_mut()
        .spawn((Body::standing(), crate::fight::Holding::default()))
        .id();
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Skill, Kind::Item], true);
    app.update();
    // Learning a new skill and activating a 2-piece set emit `skill/held` and `item/set`.
    app.world_mut()
        .resource_mut::<HeroArts>()
        .skills
        .push((7, 3));
    app.world_mut()
        .get_mut::<crate::fight::Holding>(hero)
        .unwrap()
        .0
        .sets
        .worn = opensacred_rules::set_bonuses::Worn::of([(100, 4), (101, 4)]);
    app.update();
    let records = records_after(&app, 0);
    assert!(records.contains(&json!({ "kind": "skill", "name": "held", "skill": 7, "level": 3 })));
    assert!(records.contains(&json!({ "kind": "item", "name": "set", "set": 4, "pieces": 2 })));
}
