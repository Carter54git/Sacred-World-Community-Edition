//! Tests of NPC levelling, combat rewards, and kill accounting.

use super::*;

#[test]
fn a_morph_acts_at_once_its_level_reset_or_stated_or_in_its_turn_its_level_kept() {
    let op = |tag, value| Operand { tag, value };
    let morph = |name: &str, creature: i32| Record {
        kind: MORPH,
        body: Body::Operands(vec![
            op(0x01, Value::Str(name.into())),
            op(0x02, Value::I32(creature)),
        ]),
    };
    let mode = |kind| Record {
        kind,
        body: Body::Operands(Vec::new()),
    };
    let stated = Record {
        kind: SET_NPC_STATE,
        body: Body::Operands(vec![
            op(0x01, Value::Str("res:17127".into())),
            op(LEVEL, Value::I32(1000)),
        ]),
    };
    // Quest 1112's `postchange1112`: a `SetNPCState` of a level after it; `fettes`' drake none;
    // the hero and no type nothing; under the mode its turn ([`played`]).
    let records = [
        morph("res:17127", 307),
        stated,
        morph("res:17482", 52),
        morph("HERO", 33),
        morph("res:17482", 0),
        mode(SET_ANIM_MODE),
        morph("res:22008", 309),
        mode(SET_PLAY_MODE),
    ];
    assert_eq!(
        morphs(&records),
        [
            Morph {
                name: "res:17127".into(),
                creature: 307,
                level: Morphed::Stated,
                stated: vec![vec![
                    op(0x01, Value::Str("res:17127".into())),
                    op(LEVEL, Value::I32(1000)),
                ]],
            },
            Morph {
                name: "res:17482".into(),
                creature: 52,
                level: Morphed::Reset,
                stated: Vec::new(),
            },
        ]
    );
    let Body::Operands(ops) = &records[6].body else {
        unreachable!()
    };
    let turn = played(MORPH, ops, true, 0.0).unwrap();
    assert_eq!(
        (turn.name.as_str(), turn.act),
        ("res:22008", Act::Morph(309))
    );
    assert!(played(MORPH, ops, false, 0.0).is_none());
    // At its turn, handed back with its mark: its level kept.
    let mut turned = ops.clone();
    turned.push(op(QUEUED_MORPH, Value::Marker));
    let back = [
        mode(SET_ANIM_MODE),
        Record {
            kind: MORPH,
            body: Body::Operands(turned),
        },
    ];
    assert_eq!(morphs(&back)[0].level, Morphed::Kept);
}

#[test]
fn a_door_placed_with_its_trigger_open_stands_open_at_once() {
    let mut app = App::new();
    app.add_message::<sfx::Play>()
        .add_systems(Update, stand_open);
    let door = |clips, player| Door {
        kind: 5700,
        gltf: Handle::default(),
        clips,
        player,
        open: false,
        trigger: Some("tor".into()),
        along: Vec2::X,
    };
    // Its model not yet in: open, its swing done, no sound.
    let waiting = app
        .world_mut()
        .spawn((door(None, None), Swing::placed_open()))
        .id();
    // Its clips given: the opening's played at once to its end.
    let opening = AnimationNodeIndex::new(1);
    let player = app
        .world_mut()
        .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
        .id();
    let given = app
        .world_mut()
        .spawn((
            door(Some((opening, AnimationNodeIndex::new(2))), Some(player)),
            Swing::placed_open(),
        ))
        .id();
    // Any other swing is `swing`'s.
    let scripted = app
        .world_mut()
        .spawn((door(None, None), Swing::by_script(true)))
        .id();
    app.update();
    for placed in [waiting, given] {
        assert!(app.world().get::<Door>(placed).unwrap().open);
        assert!(app.world().get::<Swing>(placed).is_none());
    }
    let played = app.world().get::<AnimationPlayer>(player).unwrap();
    assert_eq!(played.animation(opening).map(|a| a.speed()), Some(AT_ONCE));
    assert!(!app.world().get::<Door>(scripted).unwrap().open);
    assert!(app.world().get::<Swing>(scripted).is_some());
    assert!(
        app.world()
            .resource::<bevy::ecs::message::Messages<sfx::Play>>()
            .is_empty()
    );
}

#[test]
fn an_act_obj_opens_or_closes_its_objects_door_at_once_or_in_its_turn() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    // Quest 1602's killer opens the door in its turn, under the mode; opening is the default.
    let door = [name("res:17201"), name("R16NQ02_Tür_1")];
    let opens = played(ACT_OBJ, &door, true, 0.0).unwrap();
    assert_eq!(
        (opens.name.as_str(), opens.act, opens.queued),
        (
            "res:17201",
            Act::Obj {
                object: "r16nq02_tür_1".into(),
                open: true
            },
            true
        )
    );
    // Outside the mode at once; the last of its tags counts.
    let closes = played(
        ACT_OBJ,
        &[
            name("HERO"),
            name("tor"),
            op(0x0F, Value::Marker),
            op(0x27, Value::Marker),
        ],
        false,
        0.0,
    )
    .unwrap();
    assert_eq!(
        (closes.name.as_str(), closes.act, closes.queued),
        (
            HERO,
            Act::Obj {
                object: "tor".into(),
                open: false
            },
            false
        )
    );
    // Both names needed.
    assert!(played(ACT_OBJ, &[name("res:17201")], true, 0.0).is_none());
    assert!(played(ACT_OBJ, &[name("res:17201"), name("")], true, 0.0).is_none());
    // Opening unbars its trigger; closing leaves the bar.
    assert_eq!(act_on("tor", true).barred, Some(false));
    assert_eq!(act_on("tor", false).barred, None);
}

#[test]
fn a_queued_object_is_made_and_a_queued_sound_plays_each_at_its_turn() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<crate::scripts::ObjStates>()
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let object = Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![Operand {
            tag: 0x01,
            value: Value::Str("Res:18301".into()),
        }]),
    };
    let steps = [
        Queued::Make(Box::new(object.clone())),
        Queued::Sound(7),
        Queued::Obj {
            object: "tor".into(),
            open: true,
        },
    ];
    let smith = app
        .world_mut()
        .spawn((Transform::default(), ScriptQueue(steps.into())))
        .id();
    let sounds = |app: &App| {
        app.world()
            .resource::<bevy::ecs::message::Messages<sfx::Play>>()
            .iter_current_update_messages()
            .filter(|play| matches!(play.sound, sfx::Of::Id(7)) && play.at.is_none())
            .count()
    };
    // One step a tick: the object handed to the world's records, made as they are.
    app.update();
    assert_eq!(
        app.world().resource::<crate::scripts::WorldRecords>().0,
        [object]
    );
    assert_eq!(sounds(&app), 0);
    // Then the sound, in the middle.
    app.update();
    assert_eq!(sounds(&app), 1);
    assert!(
        app.world()
            .resource::<crate::scripts::ObjStates>()
            .0
            .is_empty()
    );
    // Then the door, its trigger's state handed on as a `SetObjState`'s, and the queue goes.
    app.update();
    assert_eq!(
        app.world().resource::<crate::scripts::ObjStates>().0,
        [act_on("tor", true)]
    );
    app.update();
    assert!(app.world().get::<ScriptQueue>(smith).is_none());
}

#[test]
fn a_queued_entry_done_with_more_waiting_ends_its_creatures_fight() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    assert!(mind.sent_at());
    let steps = [Queued::Sound(7), Queued::Sound(8), Queued::Sound(9)];
    let guard = app
        .world_mut()
        .spawn((Transform::default(), mind, ScriptQueue(steps.into())))
        .id();
    let fights = |app: &App| app.world().get::<ai::Mind>(guard).unwrap().fighting();
    // A sound waits for no fight; done with two more waiting, the fight ends.
    app.update();
    assert!(!fights(&app));
    // The last entry done leaves the state as it is.
    app.update();
    app.world_mut()
        .get_mut::<ai::Mind>(guard)
        .unwrap()
        .sent_at();
    app.update();
    assert!(fights(&app));
    assert!(app.world().get::<ScriptQueue>(guard).is_none());
}

#[test]
fn a_creature_off_the_timer_takes_no_step_of_its_queue_until_it_runs_again() {
    // docs/re/movement.md, "The active sectors": the update that takes its queue's steps stands.
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let steps = [Queued::Sound(7), Queued::Sound(8)];
    let creature = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(steps.into()),
            crate::sectors::OffTimer,
        ))
        .id();
    let left = |app: &App| {
        app.world()
            .get::<ScriptQueue>(creature)
            .map(|queue| queue.0.len())
    };
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(left(&app), Some(2));
    app.world_mut()
        .entity_mut(creature)
        .remove::<crate::sectors::OffTimer>();
    app.update();
    assert_eq!(left(&app), Some(1));
}

/// A creature waiting on a `Wait` while another lives (#3253): it leaves its fight, and is deaf
/// to its foes from its next tick until the wait ends.
#[test]
fn a_creature_waiting_in_its_queue_is_deaf_until_its_wait_ends() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps)
        .add_observer(hear_again);
    let mind = || {
        ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 140.0],
            (76, 2),
        )
    };
    let mona = app
        .world_mut()
        .spawn((Transform::default(), ScriptName("mona".into()), mind()))
        .id();
    let mut fighter = mind();
    assert!(fighter.send_at_hero());
    let wait = Queued::Wait {
        other: Some("mona".into()),
        until: Until::Lives,
    };
    let waiter = app
        .world_mut()
        .spawn((Transform::default(), fighter, ScriptQueue([wait].into())))
        .id();
    app.update();
    let thinks = |app: &App| app.world().get::<ai::Mind>(waiter).unwrap().thinks.clone();
    // Its first tick stops its fight, the stop leaving it to hear; the next finds it idle.
    assert!(!thinks(&app).deaf() && !thinks(&app).fighting());
    app.update();
    assert!(thinks(&app).deaf() && !thinks(&app).fighting());
    // Mona gone, the wait ends, and it hears its foes again.
    app.world_mut().despawn(mona);
    app.update();
    assert!(!thinks(&app).deaf());
    assert!(app.world().get::<ScriptQueue>(waiter).is_none());
}

#[test]
fn a_clip_outside_the_mode_moves_shaddar_alone() {
    assert!(clip_outside_the_mode(SHADDAR));
    assert!(!clip_outside_the_mode(76));
    assert!(!clip_outside_the_mode(183));
}

/// Anducar dead, his queue of `QIS_OnEnter56` (#2477, #6022): the dead one's walk goes nowhere
/// and clears its stashed mind's fighting state (`0x59F2AA`), its `PlayAnim` plays its clip while
/// keeping it dead (`Dies`/`Stashed` kept until `SetHP` lifts it), and its queue runs on.
#[test]
fn a_dead_creatures_queued_clip_plays_while_staying_dead_and_its_queue_runs_on() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    assert!(mind.sent_at());
    assert!(mind.fighting());
    let stashed = Stashed {
        mind,
        way: crowd::InTheWay::of(0, 0, None),
        lain: 0.0,
    };
    let walk = Queued::Walk {
        to: Vec3::new(2000.0, 0.0, 0.0),
        onto: None,
        orders: 0,
        noted: Vec3::ZERO,
        strolls: false,
    };
    let steps = [walk, Queued::Clip { slot: 144 }, Queued::Sound(7)];
    let anducar = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(steps.into()),
            Dies::default(),
            stashed,
        ))
        .id();
    // Its walk counts `QUEUED_ORDERS` (5) ticks without moving and drops on the sixth order
    // (`0x59A885`), where `0x59F2AA` clears its stashed mind's fighting state while keeping
    // `Dies`.
    for _ in 0..6 {
        app.update();
        assert!(app.world().get::<Walk>(anducar).is_none());
        assert!(app.world().get::<Dies>(anducar).is_some());
    }
    assert!(!app.world().get::<Stashed>(anducar).unwrap().mind.fighting());
    // Its clip plays while keeping it dead (no `lift` into living `Without<Dies>` systems).
    app.update();
    assert!(app.world().get::<Dies>(anducar).is_some());
    assert!(app.world().get::<Stashed>(anducar).is_some());
    assert!(app.world().get::<ai::Mind>(anducar).is_none());
    assert!(app.world().get::<crowd::InTheWay>(anducar).is_none());
    assert!(app.world().get::<ScriptClip>(anducar).is_some());
    // The rest runs on while the clip plays.
    app.update();
    assert!(app.world().get::<ScriptQueue>(anducar).is_none());
}

#[test]
fn a_queued_walk_is_dropped_at_its_sixth_order_standing_where_its_count_began() {
    // docs/re/netscript.md, "The anim mode and the creatures' queues": the sixth order is given,
    // then the walk is dropped where the walker stands on the place noted, else counted anew.
    let (noted, there) = (Vec3::new(100.0, 0.0, 50.0), Vec3::new(160.0, 0.0, 50.0));
    let mut orders = 0;
    let given: Vec<bool> = (0..6)
        .map(|_| counted(&mut orders, noted, noted + Vec3::X * 0.5))
        .collect();
    assert_eq!(given, [false, false, false, false, false, true]);
    assert_eq!(orders, 0);
    // Moved off the place noted, its sixth order counts anew.
    let given: Vec<bool> = (0..6).map(|_| counted(&mut orders, noted, there)).collect();
    assert_eq!(given, [false; 6]);
    assert_eq!(orders, 0);
    // `NPC_Goto`'s of the tag `0x66`, counted from 1, is dropped at its fifth (#1892).
    let mut orders = 1;
    let given: Vec<bool> = (0..5).map(|_| counted(&mut orders, noted, noted)).collect();
    assert_eq!(given, [false, false, false, false, true]);
}

#[test]
fn a_queued_walk_runs_at_its_first_order_and_one_of_the_tag_0x66_walks() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let walker = |app: &mut App, orders, strolls| {
        let mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
        let walk = Queued::Walk {
            to: Vec3::new(2000.0, 0.0, 0.0),
            onto: None,
            orders,
            noted: Vec3::ZERO,
            strolls,
        };
        app.world_mut()
            .spawn((Transform::default(), mind, ScriptQueue([walk].into())))
            .id()
    };
    let runs = walker(&mut app, 0, false);
    // `NPC_Goto`'s of the tag `0x66` walks on every order (#1892, #6026).
    let strolls = walker(&mut app, 0, true);
    app.update();
    let walk = |entity| app.world().get::<Walk>(entity).unwrap();
    assert!(walk(runs).runs());
    assert!(!walk(strolls).runs());
}

#[test]
fn the_cinema_stops_the_hero_at_each_tick_while_its_queue_is_empty() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(crate::scripts::Mode {
            anim: true,
            cinema: true,
        })
        .add_systems(Update, cinema_holds);
    let sent = || {
        let mut body = hero::Body::standing();
        body.send(Vec3::new(500.0, 0.0, 0.0));
        body
    };
    let hero = app
        .world_mut()
        .spawn((sent(), crate::attack::Attack::ordered(Entity::PLACEHOLDER)))
        .id();
    // One that takes its queue's steps keeps them.
    let queued = app
        .world_mut()
        .spawn((sent(), ScriptQueue([Queued::Sound(7)].into())))
        .id();
    app.update();
    assert!(!app.world().get::<hero::Body>(hero).unwrap().ordered());
    assert!(app.world().get::<crate::attack::Attack>(hero).is_none());
    assert!(app.world().get::<hero::Body>(queued).unwrap().ordered());
    // Outside the cinema it goes where it is sent.
    app.world_mut()
        .resource_mut::<crate::scripts::Mode>()
        .cinema = false;
    *app.world_mut().get_mut::<hero::Body>(hero).unwrap() = sent();
    app.update();
    assert!(app.world().get::<hero::Body>(hero).unwrap().ordered());
}

#[test]
fn an_npc_goto_walks_its_last_name_and_a_teleport_of_none_puts_the_hero_in_its_turn() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    let cell = op(0x04, Value::I32x3([3986, 1813, 0]));
    // `btn_Deamonstart`'s walk names the hero and then Anducar: Anducar's, of no cell.
    let start = [name("HERO"), name("res:Anducar01"), op(0x66, Value::Marker)];
    assert_eq!(
        mover(NPC_GOTO, &start, true).as_deref(),
        Some("res:anducar01")
    );
    // `annehmen2003`'s: the hero's, under the mode or not; none without a name.
    assert_eq!(
        mover(NPC_GOTO, &[name("HERO"), cell.clone()], true).as_deref(),
        Some(HERO)
    );
    assert_eq!(
        mover(NPC_GOTO, &[name("HERO"), cell.clone()], false).as_deref(),
        Some(HERO)
    );
    assert_eq!(mover(NPC_GOTO, std::slice::from_ref(&cell), true), None);
    // A teleport of no creature or of the hero is the hero's in its queue, the scripts'
    // outside the mode; another creature's either way.
    assert_eq!(
        mover(TELEPORT, std::slice::from_ref(&cell), true).as_deref(),
        Some(HERO)
    );
    assert_eq!(mover(TELEPORT, std::slice::from_ref(&cell), false), None);
    assert_eq!(mover(TELEPORT, &[name("hero"), cell.clone()], false), None);
    assert_eq!(
        mover(TELEPORT, &[name("res:18103"), cell], false).as_deref(),
        Some("res:18103")
    );
    assert_eq!(mover(PLAY_ANIM, &[name("HERO")], true), None);
}

#[test]
fn a_wait_holds_while_its_condition_holds() {
    // Until the other stands idle: while it walks or fights, and done where it is gone.
    assert!(Until::Busy.holds(Some((false, false)), 0.0));
    assert!(!Until::Busy.holds(Some((false, true)), 0.0));
    assert!(!Until::Busy.holds(None, 0.0));
    assert!(Until::Fights.holds(Some((true, false)), 0.0));
    assert!(Until::Lives.holds(Some((false, true)), 0.0));
    assert!(!Until::Lives.holds(None, 0.0));
    // A time (`0x4A222D`, `0x59CE42`/`0x59CDEF`, #6075): ends strictly past
    // `floor(start) + n` (`floor(start) + n + 1`), and hundredths where negative.
    let zero = Until::of(0x5F, 0, 10.3).unwrap();
    assert!(zero.holds(None, 10.99) && !zero.holds(None, 11.0));
    let time = Until::of(0x5F, 2, 10.3).unwrap();
    assert!(time.holds(None, 12.99) && !time.holds(None, 13.0));
    let hundredths = Until::of(0x5F, -50, 10.304).unwrap();
    assert!(hundredths.holds(None, 10.809) && !hundredths.holds(None, 10.81));
    // The mode, which no span keeps past its run, and the variables' bits hold nothing.
    assert!(!Until::Mode.holds(None, 0.0));
    assert!(!Until::Bit.holds(None, 0.0));
    assert!(Until::Busy.stops() && !time.stops());
}

#[test]
fn a_disarmed_creature_throws_down_its_right_hands_weapon_first() {
    let held = |item, hand| {
        (
            InHand {
                item,
                category: WEAPON,
                kind: Some(1),
                hand,
            },
            None,
        )
    };
    let arms = || Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: vec![held(3001, Hand::Left), held(3002, Hand::Right)],
        worn: Vec::new(),
        mounted: false,
    };
    let mut world = bevy::prelude::World::new();
    let living = world.spawn((arms(), GlobalTransform::default())).id();
    let dying = world
        .spawn((arms(), GlobalTransform::default(), Dies::default()))
        .id();
    let follower = world.spawn((arms(), GlobalTransform::default())).id();
    crate::followers::rehire(&mut world, follower, living, (false, true));
    // One that the scripts keep to rise again keeps its arms (`+0x2B7` bit 8, #3088).
    let rises = world
        .spawn((arms(), GlobalTransform::default(), RisesAgain))
        .id();
    // The drops' tables are not read here: the weapons are not thrown, the hands empty all
    // the same.
    disarm(&mut world, living);
    disarm(&mut world, dying);
    disarm(&mut world, follower);
    disarm(&mut world, rises);
    assert!(world.get::<Rearms>(rises).is_none());
    assert_eq!(world.get::<Arms>(rises).unwrap().holding.len(), 2);
    let rearms = world.get::<Rearms>(living).unwrap();
    assert!(rearms.disarmed && rearms.away == [Hand::Right] && rearms.takes.is_empty());
    let kept: Vec<u32> = world
        .get::<Arms>(dying)
        .unwrap()
        .holding
        .iter()
        .map(|(held, _)| held.item)
        .collect();
    assert_eq!(kept, [3001]);
    assert!(world.get::<Rearms>(dying).is_none() && world.get::<Rearms>(follower).is_none());
}

#[test]
fn a_skeleton_warrior_lets_its_lost_arms_item_go_and_keeps_the_others() {
    let held = |item, hand| {
        (
            InHand {
                item,
                category: WEAPON,
                kind: Some(1),
                hand,
            },
            None,
        )
    };
    let mut world = bevy::prelude::World::new();
    let warrior = world
        .spawn((
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: vec![held(3001, Hand::Left), held(3002, Hand::Right)],
                worn: Vec::new(),
                mounted: false,
            },
            GlobalTransform::default(),
            Dies::default(),
        ))
        .id();
    // Its right arm lost: the right hand's item goes, the left's stays (the drops' tables
    // are not read here, nothing is thrown).
    throw_hand(&mut world, warrior, 13);
    let kept = KeptItems::of(&mut world, warrior);
    assert_eq!(
        kept.held.iter().map(|&(item, ..)| item).collect::<Vec<_>>(),
        [3001]
    );
    // A hand of no slot of a hand throws nothing.
    throw_hand(&mut world, warrior, 1);
    assert_eq!(world.get::<Arms>(warrior).unwrap().holding.len(), 1);
    // The creature made in its place takes what it kept into its hands.
    let made = world.spawn_empty().id();
    kept.give(&mut world, made);
    let rearms = world.get::<Rearms>(made).unwrap();
    assert_eq!(rearms.takes, [(3001, Hand::Left, None)]);
    assert_eq!(rearms.away, [Hand::Left, Hand::Right]);
    // Kept nothing, the one made holds and wears nothing of its type's.
    KeptItems::default().give(&mut world, warrior);
    let rearms = world.get::<Rearms>(warrior).unwrap();
    assert!(rearms.takes.is_empty() && rearms.wears.is_empty());
    assert!(world.get::<Arms>(warrior).unwrap().holding.is_empty());
}

#[test]
fn an_undead_made_again_wears_what_it_wore_and_none_of_its_types() {
    let piece = |item| Piece {
        item,
        model: format!("models/{item}.glb"),
        texture: None,
        hand: Hand::Right,
        mount: Mount::Worn,
    };
    let values = fight::ItemValues::default();
    let arms = |worn: Vec<(u32, u8, Option<fight::ItemValues>)>| Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn,
        mounted: false,
    };
    let mut world = bevy::prelude::World::new();
    let old = world
        .spawn(arms(vec![(5001, 1, Some(values)), (5002, 0, None)]))
        .id();
    let model = world.spawn((WornBy(old), piece(5001))).id();
    // A worn model of another's and one of a hand's are not its.
    let other = world.spawn_empty().id();
    world.spawn((WornBy(other), piece(5002)));
    world.spawn((
        WornBy(old),
        Piece {
            mount: Mount::held(5002, 0, WEAPON),
            ..piece(5002)
        },
    ));
    let kept = KeptItems::of(&mut world, old);
    assert_eq!(
        kept.worn,
        [
            (5001, 1, Some(Held::of_piece(&piece(5001))), Some(values)),
            (5002, 0, None, None)
        ]
    );
    assert!(kept.held.is_empty());
    // The one made in its place wore its type's own helmet, whose model goes.
    let made = world.spawn(arms(vec![(6001, 0, None)])).id();
    let its_own = world.spawn((WornBy(made), piece(6001))).id();
    kept.give(&mut world, made);
    assert!(world.get_entity(its_own).is_err());
    assert!(world.get_entity(model).is_ok());
    assert!(world.get::<Arms>(made).unwrap().worn.is_empty());
    let rearms = world.get::<Rearms>(made).unwrap();
    assert_eq!(rearms.wears, kept.worn);
}

#[test]
fn a_walk_shows_its_clip_once_it_has_stepped() {
    let node = AnimationNodeIndex::new;
    let clips = Clips {
        graph: Handle::default(),
        idle: node(0),
        walk: Some(node(1)),
        run: Some(node(2)),
        fly: Some(node(3)),
        stance: Some(node(4)),
        idle_again: node(5),
        stance_again: Some(node(6)),
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    // A shot's end starts a standing clip anew in its other node, the same clip.
    assert_eq!(clips.again(node(0)), Some(node(5)));
    assert_eq!(clips.again(node(5)), Some(node(0)));
    assert_eq!(clips.again(node(4)), Some(node(6)));
    assert_eq!(clips.again(node(6)), Some(node(4)));
    assert_eq!(clips.again(node(1)), None);
    assert!(clips.same(node(6), node(4)) && clips.same(node(4), node(4)));
    assert!(!clips.same(node(1), node(4)) && !clips.same(node(5), node(4)));
    let mut walk = Walk::to(Vec3::ZERO, None, 70.0);
    // Not yet stepped, as a walk whose first step is blocked: it stands in its idle.
    assert_eq!(clips.moving(&walk), None);
    walk.moved = true;
    assert_eq!(clips.moving(&walk), Some(node(1)));
    let mut run = Walk::run(Vec3::ZERO, None, 140.0);
    run.moved = true;
    assert_eq!(clips.moving(&run), Some(node(2)));
    // A flyer aloft plays its flight's clip, the slot 179 (#2250).
    let mut flight = Walk::fly(Vec3::ZERO, None, 200.0);
    flight.moved = true;
    assert_eq!(clips.moving(&flight), Some(node(3)));
}

#[test]
fn an_npc_picks_its_clips_by_what_it_holds() {
    // A soldier's sword (1) and kite shield; a crossbow (12); a thief's dagger (5); a dark
    // elf's two blades; a weapon without a `Weapon.pak` record; a ring alone.
    assert_eq!(
        held_class(&[(1729, WEAPON, Some(1)), (1200, SHIELD, Some(0))]),
        1
    );
    assert_eq!(held_class(&[(1736, WEAPON, Some(CROSSBOW))]), 12);
    assert_eq!(held_class(&[(1750, WEAPON, Some(5))]), 5);
    assert_eq!(
        held_class(&[(1862, WEAPON, Some(9)), (1863, WEAPON, Some(9))]),
        8
    );
    assert_eq!(held_class(&[(1725, WEAPON, None)]), 0);
    assert_eq!(held_class(&[(900, 8, None)]), 0);
}

#[test]
fn an_archer_that_rearms_holds_its_new_weapon_in_the_other_hand() {
    // A bow and a sword, a ring between: the bow in the left hand, the sword in the right.
    let holding = InHand::of([
        (1733, WEAPON, Some(BOW)),
        (900, 8, None),
        (1753, WEAPON, Some(1)),
    ]);
    let hands: Vec<(u32, Hand)> = holding.iter().map(|h| (h.item, h.hand)).collect();
    assert_eq!(hands, [(1733, Hand::Left), (1753, Hand::Right)]);
    assert_eq!(
        class_of(&holding),
        held_class(&[(1733, WEAPON, Some(BOW)), (1753, WEAPON, Some(1))])
    );
    assert!(ranged_of(&holding));
    // The switch to melee puts away the left hand's bow for the right's new weapon; the
    // bow-taking the right hand's weapon for the left's bow.
    let to_melee = Rearms::to_melee(Some(1753));
    assert_eq!(to_melee.away, [Hand::Left, Hand::Right]);
    assert_eq!(to_melee.takes, [(1753, Hand::Right, None)]);
    let bow = Rearms::bow(1732);
    assert_eq!(bow.away, [Hand::Right, Hand::Left]);
    assert_eq!(bow.takes, [(1732, Hand::Left, None)]);
    // A hireling's sword for its bow: the bow off the left hand, the sword into the right.
    let values = fight::ItemValues::default();
    let handing = Rearms::handing(&[12], &[(1753, 13, Some(values))]);
    assert_eq!(handing.away, [Hand::Left, Hand::Right]);
    assert_eq!(handing.takes, [(1753, Hand::Right, Some(values))]);
    // A put-back of the own sword and shield.
    let back = Rearms::handing(&[13], &[(1711, 13, None), (4000, 12, None)]);
    assert_eq!(back.away, [Hand::Right, Hand::Left]);
    let sword = InHand::of([(1753, WEAPON, Some(1))]);
    assert_eq!(class_of(&sword), 1);
    assert!(!ranged_of(&sword));
}

#[test]
fn a_search_sets_the_standing_clip_in_play_to_its_pace_once_its_blend_is_over() {
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )))
    .insert_resource(hero::GameSpeed(1.25))
    .add_systems(Update, paced);
    let mut stance_clip = AnimationClip::default();
    stance_clip.set_duration(0.82);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(stance_clip);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let [idle, stance, idle_again, stance_again] =
        [(); 4].map(|()| graph.add_clip(clip.clone(), 1.0, root));
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    // The shot's end starts the stance anew at the rate 1.0.
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut player, stance, Duration::ZERO)
        .repeat()
        .set_speed(1.25);
    let player = app
        .world_mut()
        .spawn((player, transitions, AnimationGraphHandle(graph.clone())))
        .id();
    let clips = Clips {
        graph,
        idle,
        walk: None,
        run: None,
        fly: None,
        stance: Some(stance),
        idle_again,
        stance_again: Some(stance_again),
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let npc = app
        .world_mut()
        .spawn(Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(clips),
            player: Some(player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.3,
            time: 1.0,
            stilled: None,
        })
        .id();
    let speed = |app: &App| {
        app.world()
            .get::<AnimationPlayer>(player)
            .and_then(|player| player.animation(stance))
            .map(|active| (active.speed(), active.seek_time()))
    };
    // A search 0.1 s after its start, in its blend: the stance plays on at 1.0.
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().entity_mut(npc).insert(SearchesWay);
    app.update();
    assert_eq!(speed(&app).map(|(speed, _)| speed), Some(1.25));
    assert!(app.world().get::<SearchesWay>(npc).is_none());
    // One 0.3 s after it: the pace's rate from its place on.
    for _ in 0..2 {
        app.update();
    }
    let before = speed(&app).map_or(0.0, |(_, place)| place);
    app.world_mut().entity_mut(npc).insert(SearchesWay);
    app.update();
    let (paced, place) = speed(&app).unwrap_or_default();
    assert!((paced - 1.625).abs() < 1e-5, "{paced}");
    assert!(place > before && place - before < 0.1, "{before} {place}");
}

#[test]
fn a_creature_stilled_by_a_pace_of_0_walks_again_as_its_pace_comes_back() {
    let mut mind = ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
    mind.fly = 90.0;
    let mut npc = Npc {
        gltf: Handle::default(),
        model: String::new(),
        names: ClipNames::default(),
        graph: None,
        player: None,
        hands_empty: true,
        instrument: None,
        hits: Hits {
            class: 0,
            share: 1.0,
        },
        pace: 1.0,
        time: 1.0,
        stilled: None,
    };
    let near = |mind: &ai::Mind, want: [f32; 3]| {
        [mind.speed, mind.run, mind.fly]
            .iter()
            .zip(want)
            .all(|(speed, want)| (speed - want).abs() < 1e-3)
    };
    repace(&mut mind, &mut npc, 1.3, 1.0);
    assert!(near(&mind, [91.0, 234.0, 117.0]));
    // The effect 58's pace of 0, given again at each refit while it lasts (#4113).
    repace(&mut mind, &mut npc, 0.0, 1.0);
    repace(&mut mind, &mut npc, 0.0, 1.0);
    assert!(near(&mind, [0.0; 3]));
    repace(&mut mind, &mut npc, 1.3, 1.0);
    assert!(near(&mind, [91.0, 234.0, 117.0]));
    repace(&mut mind, &mut npc, 1.0, 1.0);
    assert!(near(&mind, [70.0, 180.0, 90.0]));
}

#[test]
fn a_graph_made_anew_starts_without_the_old_ones_clips() {
    // A thief's graph with its bow loops its stance at the node 4; with a sword it has no
    // stance, and the node 4 is its dying clip (#1538).
    let (idle, node_4) = (AnimationNodeIndex::new(1), AnimationNodeIndex::new(4));
    let mut player = AnimationPlayer::default();
    player.start(idle).repeat();
    player.start(node_4).repeat();
    let mut transitions = first_clip(&mut player, idle, 1.0);
    assert!(player.animation(node_4).is_none());
    let main = player.animation(idle).map(ActiveAnimation::repeat_mode);
    assert_eq!(main, Some(RepeatAnimation::Forever));
    // Its death plays the dying clip once.
    let dying = transitions.play(&mut player, node_4, BLEND);
    assert_eq!(dying.repeat_mode(), RepeatAnimation::Never);
}

#[test]
fn the_start_places_the_npcs_of_the_quests_sections_it_ran() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // The start as the scripts ran it (`scripts::run`): quest 15004's giver of its `OnSetUp`
    // after its set-up, quest 1's novice of its `OnEnter`, sent to the chapel's benches.
    let start = vec![
        record(
            DEF_POS,
            vec![
                op(0x01, Value::Str("POS_AUFTRAG_15004".into())),
                op(0x0B, Value::I32(3370)),
                op(0x0B, Value::I32(2524)),
            ],
        ),
        record(21, vec![op(0x0B, Value::I32(15004))]),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:AUFTRAGGEBER_15004".into())),
                op(0x02, Value::I32(288)),
                op(0x04, Value::Name("POS_AUFTRAG_15004".into())),
                op(0x0E, Value::Marker),
            ],
        ),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:17095".into())),
                op(0x02, Value::I32(679)),
                op(0x04, Value::Name("novizin1".into())),
            ],
        ),
        record(
            NPC_GOTO,
            vec![
                op(0x01, Value::Str("Res:17095".into())),
                op(0x04, Value::I32x3([3237, 2514, 0])),
            ],
        ),
    ];
    let sector = Function {
        name: "Sector5039Enter".into(),
        quest: -1,
        region: 0,
        records: vec![record(SPAWN_VALUES, vec![op(0x0B, Value::I32(50))])],
    };
    let tree = Tree {
        start,
        quest: Vec::new(),
        functions: vec![sector],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let records = start_records(&tree);
    let kinds: Vec<u16> = records.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [DEF_POS, 21, CREATE_NPC, CREATE_NPC, NPC_GOTO, SPAWN_VALUES]
    );
    // The giver where its `DefPos` puts it; the novice where the quest sends her, whatever
    // the case of her name.
    let Body::Operands(ops) = &records[2].body else {
        panic!("the giver has operands");
    };
    let named = positions(records.iter().copied());
    assert_eq!(position(ops, &named), Some(((3370, 2524, 0), 0)));
    let targets = goto_targets(&records);
    assert_eq!(targets["res:17095"], ((3237, 2514, 0), false));
    // A record of two names sends the creature of its last (`0x49E210`, #3240).
    let twice = Record {
        kind: NPC_GOTO,
        body: Body::Operands(vec![
            Operand {
                tag: 0x01,
                value: Value::Str("HERO".into()),
            },
            Operand {
                tag: 0x01,
                value: Value::Str("Anducar".into()),
            },
            Operand {
                tag: 0x04,
                value: Value::I32x3([10, 20, 0]),
            },
        ]),
    };
    let targets = goto_targets(&[&twice]);
    assert_eq!(
        (targets.get("anducar"), targets.get("hero")),
        (Some(&((10, 20, 0), false)), None)
    );
}

#[test]
fn a_createnpc_and_its_setnpcstates_give_the_creature_its_deaths_functions() {
    let op = |tag, value| Operand { tag, value };
    let text = |tag, name: &str| op(tag, Value::Str(name.into()));
    // `CreateNPC`'s `0x05` and `0x60`, each added in its order.
    let mut functions = death_functions(&[
        text(0x01, "res:17260"),
        text(ON_DEATH, "tot2203"),
        text(ON_SIGHT, "schmuggler1402"),
    ]);
    let mut copy = functions.clone();
    assert_eq!(copy.take().as_deref(), Some("tot2203"));
    // A `SetNPCState`'s `0x05` replaces them, its `0x60` adds one after.
    let state = State::of(
        &[
            text(0x01, "res:17260"),
            text(ON_DEATH, "lose670"),
            text(ON_SIGHT, "od_5002"),
        ],
        &[],
    );
    state.restate(&mut functions);
    assert_eq!(functions.take().as_deref(), Some("lose670"));
    assert!(functions.is_empty());
}

#[test]
fn the_start_position_gives_its_cell_and_its_floor_where_it_names_one() {
    let op = |tag, value| Operand { tag, value };
    let tree = |ops: Vec<Operand>| Tree {
        start: vec![Record {
            kind: START_POSITION,
            body: Body::Operands(ops),
        }],
        quest: Vec::new(),
        functions: Vec::new(),
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let cell = |v| op(0x0B, Value::I32(v));
    // The Vampiress's, on floor 2; the Gladiator's, of no floor.
    let vampiress = tree(vec![cell(3500), cell(2477), cell(2)]);
    assert_eq!(start_position(&vampiress), Some(((3500, 2477), Some(2))));
    let gladiator = tree(vec![cell(3790), cell(349)]);
    assert_eq!(start_position(&gladiator), Some(((3790, 349), None)));
}

#[test]
fn a_set_cv_sets_its_creatures_base_attribute() {
    // The Mage's test's troll (#3873): its `b3` to 50 and its `b0` to 5, one of an index
    // past 5 that writes nothing and one of a value past 100 held to it.
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let set = |name: &str, attribute, value| {
        record(
            SET_CV,
            vec![
                op(0x01, Value::Str(name.into())),
                op(0x0B, Value::I32(attribute)),
                op(0x0B, Value::I32(value)),
            ],
        )
    };
    let records = [
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:17310".into())),
                op(0x02, Value::I32(50)),
            ],
        ),
        set("res:17310", 3, 50),
        set("res:17310", 0, 5),
        set("res:17310", 6, 7),
        set("res:17310", 2, 1000),
        set("other", 1, 9),
    ];
    let made = HashMap::from([(std::ptr::from_ref(&records[0]), 0)]);
    let records: Vec<&Record> = records.iter().collect();
    let mut placements = vec![Placement::default(), Placement::default()];
    placements[0].base.0.attributes = [33, 34, 24, 43, 0, 50];
    set_states(&records, &made, &mut placements, &[]);
    assert_eq!(placements[0].base.0.attributes, [5, 34, 100, 50, 0, 50]);
    assert_eq!(placements[1].base.0.attributes, [0; 6]);
    // Short of its value, it sets nothing.
    assert_eq!(set_value(&[op(0x0B, Value::I32(3))]), None);
}

#[test]
fn a_set_cv_of_the_play_sets_the_placements_made_before() {
    // #3873: a later run's `SetCV` on a creature that an earlier one made, which a load's
    // records give again.
    let op = |tag, value| Operand { tag, value };
    let records = [Record {
        kind: SET_CV,
        body: Body::Operands(vec![
            op(0x01, Value::Str("Res:18204".into())),
            op(0x0B, Value::I32(3)),
            op(0x0B, Value::I32(50)),
        ]),
    }];
    let mut placement = Placement {
        name: Some("res:18204".into()),
        ..Placement::default()
    };
    placement.base.0.attributes = [10, 10, 10, 10, 10, 10];
    let mut placements = vec![placement, Placement::default()];
    let values = revalued(&records, &[], &mut placements);
    assert_eq!(values, [("res:18204".to_owned(), 3, 50)]);
    assert_eq!(placements[0].base.0.attributes, [10, 10, 10, 50, 10, 10]);
    assert_eq!(placements[1].base.0.attributes, [0; 6]);
}

#[test]
fn a_set_cv_keeps_the_health_s_share_in_whole_per_cent() {
    // `⌊m'·⌊100·h/m⌋/100⌋` (docs/re/netscript.md, "`SetCV`"): the troll's 190 of 190 to its
    // new 219, and a creature at 2 of 3 (66 %) of a new 100.
    assert_eq!(kept_share(190, 190, 219), 219);
    assert_eq!(kept_share(2, 3, 100), 66);
    assert_eq!(kept_share(0, 50, 80), 0);
    assert_eq!(kept_share(5, 0, 80), 80);
}

#[test]
fn a_set_hp_gives_its_creature_a_share_of_its_most_health() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // Quest 201's horse in `Region2Init` (#1001), and a share past 100 held to it.
    let records = [
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("Res:18007".into())),
                op(0x02, Value::I32(551)),
            ],
        ),
        record(
            SET_HP,
            vec![
                op(0x01, Value::Str("res:18007".into())),
                op(0x0B, Value::I32(50)),
            ],
        ),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("strong".into())),
                op(0x02, Value::I32(551)),
            ],
        ),
        record(
            SET_HP,
            vec![
                op(0x01, Value::Str("strong".into())),
                op(0x0B, Value::I32(250)),
            ],
        ),
    ];
    let made = HashMap::from([
        (std::ptr::from_ref(&records[0]), 0),
        (std::ptr::from_ref(&records[2]), 1),
    ]);
    let records: Vec<&Record> = records.iter().collect();
    let mut placements = vec![Placement::default(), Placement::default()];
    set_states(&records, &made, &mut placements, &[]);
    assert_eq!(placements[0].health_share, Some(50));
    assert_eq!(placements[1].health_share, Some(100));
}

#[test]
fn the_cells_patched_under_a_closed_trigger_are_closed() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let name = |name: &str| op(0x01, Value::Str(name.into()));
    let create = |trigger: &str, tags: &[u8]| {
        let mut ops = vec![name(trigger), op(0x28, Value::I32(0))];
        ops.extend(tags.iter().map(|&tag| op(tag, Value::Marker)));
        record(CREATE_TRIGGER, ops)
    };
    let patch = |trigger: &str, cells: &[[i32; 3]]| {
        let mut ops = vec![name(trigger)];
        ops.extend(cells.iter().map(|&cell| op(0x2A, Value::I32x3(cell))));
        record(TRIGGER_PATCH, ops)
    };
    let records = [
        // The chests' trigger, closed; a door's, closed then opened; one of neither, which the
        // client does not make; a locked door's, closed (#1006); an unlocked one's, open.
        create("chestTrigger", &[CLOSED]),
        create("door", &[CLOSED, OPEN]),
        create("plain", &[]),
        create("R24NQ11_Tuer", &[LOCKED]),
        create("unlocked", &[OPEN, LOCKED, UNLOCKED, OPEN]),
        // A wide chest's three cells on floor 1, and a patch of each other trigger.
        patch(
            "chestTrigger",
            &[[3341, 2512, 1], [3342, 2512, 1], [3343, 2512, 1]],
        ),
        patch("door", &[[3300, 2500, 0]]),
        patch("plain", &[[3301, 2500, 0]]),
        patch("CHESTTRIGGER", &[[3200, 2490, 0]]),
        patch("R24NQ11_Tuer", &[[2400, 3000, 0]]),
        patch("unlocked", &[[2401, 3000, 0]]),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let chest = |x, y, floor| ("chesttrigger".to_owned(), (x, y, floor));
    let states = trigger_states(&records);
    let closed: Vec<(String, Spot)> = trigger_cells(&records)
        .into_iter()
        .filter(|(name, _)| !states[name].0)
        .collect();
    assert_eq!(
        closed,
        [
            chest(3341, 2512, 1),
            chest(3342, 2512, 1),
            chest(3343, 2512, 1),
            chest(3200, 2490, 0),
            ("r24nq11_tuer".to_owned(), (2400, 3000, 0)),
        ]
    );
    assert_eq!(states["r24nq11_tuer"], (false, true));
    assert_eq!(states["unlocked"], (true, false));
    assert_eq!(states["door"], (true, false));
    assert!(!states.contains_key("plain"));
}

#[test]
fn a_createnpc_level_rolls_by_its_cell_and_the_games_seed() {
    // #3875: the hero's level or one more, `rand() % 2`, over many cells.
    let coins = |game: crate::seed::Game| {
        (0..64)
            .map(|i| level_dice((3289 + i, 2490), game).below(2))
            .collect::<Vec<_>>()
    };
    // A game without a seed rolls by the cell alone.
    let alone = (0..64)
        .map(|i| spawning::Rng::of(3289 + i, 2490, LEVEL_ROLL).below(2))
        .collect::<Vec<_>>();
    assert_eq!(coins(crate::seed::Game(0)), alone);
    // One game rolls the same each time, another otherwise.
    let game = crate::seed::Game(0x5EED);
    assert_eq!(coins(game), coins(game));
    assert_ne!(coins(game), alone);
    assert_ne!(coins(crate::seed::Game(0x5EEE)), coins(game));
}

#[test]
fn a_trigger_that_a_run_makes_closes_its_cells_and_a_later_run_patches_it() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let name = |name: &str| op(0x01, Value::Str(name.into()));
    let patch = |trigger: &str, cell: [i32; 3]| {
        record(
            TRIGGER_PATCH,
            vec![name(trigger), op(0x2A, Value::I32x3(cell))],
        )
    };
    // The Mage's test's cage, made closed and patched by one run (#3867).
    let first = [
        record(
            CREATE_TRIGGER,
            vec![name("trigger2_10"), op(CLOSED, Value::Marker)],
        ),
        patch("trigger2_10", [3288, 2491, 0]),
        patch("trigger2_10", [3288, 2490, 0]),
        patch("unknown", [1, 1, 0]),
    ];
    let (mut triggers, mut closed, mut locked) = (HashMap::new(), HashMap::new(), HashSet::new());
    let loaded = HashMap::new();
    let mut take = |records: &[Record]| {
        let records: Vec<&Record> = records.iter().collect();
        take_triggers(
            &records,
            64,
            &loaded,
            (&mut triggers, &mut closed, &mut locked),
        )
    };
    assert_eq!(take(&first), [("trigger2_10".to_owned(), false)]);
    // A later run's patch of it counts, a cell patched twice once; a barred one is barred.
    let later = [
        patch("trigger2_10", [3289, 2489, 0]),
        patch("trigger2_10", [3288, 2490, 0]),
        record(
            CREATE_TRIGGER,
            vec![name("gate"), op(LOCKED, Value::Marker)],
        ),
    ];
    assert_eq!(take(&later), [("gate".to_owned(), false)]);
    assert_eq!(
        triggers["trigger2_10"],
        [(3288, 2491, 0), (3288, 2490, 0), (3289, 2489, 0)]
    );
    assert!(!triggers.contains_key("unknown"));
    assert_eq!(closed[&(51, 38)].len(), 3);
    assert!(locked.contains("gate"));
}

#[test]
fn a_script_name_of_the_prefix_res_alone_is_a_text_name() {
    let of = |key| TextName::of(key).map(|name| name.0);
    assert_eq!(
        of("res:zielobjekt_15001").as_deref(),
        Some("zielobjekt_15001")
    );
    assert_eq!(of("RES:17640").as_deref(), Some("17640"));
    assert_eq!(of("non_unique"), None);
    assert_eq!(of("gitter1_107"), None);
    assert_eq!(of("rés"), None);
}

#[test]
fn the_sectors_functions_are_named_by_their_sectors() {
    assert_eq!(sector_function("Sector50039Init"), Some((50, 39)));
    assert_eq!(sector_function("Sector51039Enter"), Some((51, 39)));
    assert_eq!(sector_function("Sector0028Enter"), Some((0, 28)));
    assert_eq!(sector_function("Sector5001Init"), Some((5, 1)));
    // Not the engine's names: two digits only, another ending, another function.
    assert_eq!(sector_function("Sector28Enter"), None);
    assert_eq!(sector_function("Sector50039Exit"), None);
    assert_eq!(sector_function("QIS_OnEnter1"), None);
    // The regions' `Init` functions run with the sectors' (#585).
    assert!(of_sectors("Sector50039Enter") && of_sectors("Region2Init"));
    assert!(of_sectors("Region111Init"));
    assert!(!of_sectors("Region2Enter") && !of_sectors("RegionInit"));
    assert!(!of_sectors("QIS_OnEnter1"));
}

#[test]
fn every_sector_keeps_its_values_with_fills_or_without() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let spawn_values = |lowest| {
        let numbers = [50, lowest, lowest + 3];
        record(
            SPAWN_VALUES,
            numbers.map(|n| op(0x0B, Value::I32(n))).to_vec(),
        )
    };
    let fill = record(
        FILL_SECTOR,
        vec![
            op(0x35, Value::I32x3([4, 4, 4096])),
            op(0x19, Value::I32x3([568, 25, 1])),
        ],
    );
    let function = |name: &str, records| Function {
        name: name.into(),
        quest: -1,
        region: 0,
        records,
    };
    // The wolves' sector by the blacksmith's, whose plateau has no fill (#530).
    let tree = Tree {
        start: Vec::new(),
        quest: Vec::new(),
        functions: vec![
            function("Sector49044Init", vec![spawn_values(4)]),
            function("Sector49044Enter", vec![spawn_values(4), fill]),
            function("Sector50044Init", vec![spawn_values(4)]),
            function("Sector50044Enter", vec![spawn_values(4)]),
            function("Sector52044Enter", vec![spawn_values(1)]),
        ],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let Sectors { values, fills } = sectors(&tree);
    let levels = |at| values.get(&at).map(|v| (v.lowest, v.highest));
    assert_eq!(levels((49, 44)), Some((4, 7)));
    assert_eq!(levels((50, 44)), Some((4, 7)));
    assert_eq!(levels((52, 44)), Some((1, 4)));
    assert_eq!(levels((51, 44)), None);
    assert_eq!(fills.keys().collect::<Vec<_>>(), [&(49, 44)]);
}

#[test]
fn a_weapon_sets_halves_hold_their_items_in_their_hands() {
    let gear = |category, kind| Gear {
        category,
        kind: Some(kind),
        parent: 0,
        model: Some("item.glb".to_owned()),
        texture: None,
        counts: true,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    // The Dwarf's heavy hammer of the kind 3, a sword of the kind 1 and a shield.
    let gear: HashMap<u32, Gear> = [
        (1848, gear(WEAPON, 3)),
        (1729, gear(WEAPON, 1)),
        (3096, gear(SHIELD, 0)),
    ]
    .into_iter()
    .collect();
    let worn = |item, half| Worn {
        id: 0,
        item,
        words: Vec::new(),
        socketed: Vec::new(),
        name: 0,
        half,
    };
    let hands = |worn: &[Worn]| {
        in_halves(worn, &gear)
            .iter()
            .map(|held| (held.item, held.hand))
            .collect::<Vec<_>>()
    };
    // The hammer alone in the half 0 goes in the left hand, where an NPC holds it in the right.
    assert_eq!(hands(&[worn(1848, Some(0))]), [(1848, Hand::Left)]);
    assert_eq!(
        InHand::of([(1848, WEAPON, Some(3))])
            .iter()
            .map(|held| held.hand)
            .collect::<Vec<_>>(),
        [Hand::Right]
    );
    // Two swords: the half 0's in the left, the half 1's in the right, whatever their order.
    assert_eq!(
        hands(&[worn(1729, Some(1)), worn(1729, Some(0))]),
        [(1729, Hand::Right), (1729, Hand::Left)]
    );
    assert_eq!(
        hands(&[worn(3096, Some(0)), worn(1729, Some(1))]),
        [(3096, Hand::Left), (1729, Hand::Right)]
    );
    // A template's item names no half, and goes by its kind; an item of no gear goes nowhere.
    assert!(hands(&[worn(1848, None)]).is_empty());
    assert!(hands(&[worn(9999, Some(1))]).is_empty());
}

#[test]
fn a_hero_wears_what_it_neither_holds_nor_carries_on_a_bone() {
    let gear = |category, model: &str| Gear {
        category,
        kind: None,
        parent: 0,
        model: Some(model.to_owned()),
        texture: None,
        counts: false,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    // A sword in the hand, a hood, an amulet, a ring and wings for the back.
    let gear: HashMap<u32, Gear> = [
        (7904, gear(WEAPON, "staff.glb")),
        (3219, gear(17, "cowl.glb")),
        (4776, gear(20, "brooch.glb")),
        (1001, gear(8, "ring.glb")),
        (4006, gear(25, "wings.glb")),
    ]
    .into_iter()
    .collect();
    let worn: Vec<Worn> = [7904, 3219, 4776, 1001, 4006]
        .into_iter()
        .map(|item| Worn {
            id: 0,
            item,
            words: Vec::new(),
            socketed: Vec::new(),
            name: 0,
            half: None,
        })
        .collect();
    let holding = InHand::of([(7904, WEAPON, None)]);
    let wears = worn_gear(&gear, &worn, &holding);
    assert_eq!(
        wears
            .iter()
            .map(|held| (held.model.as_str(), held.mount, held.slot))
            .collect::<Vec<_>>(),
        [
            ("cowl.glb", Mount::Worn, Some(0)),
            ("brooch.glb", Mount::Worn, Some(6)),
            ("wings.glb", Mount::Back, Some(17)),
        ]
    );
}

#[test]
fn a_figure_shows_its_items_by_their_slots() {
    let gear = |category, kind, model: &str| Gear {
        category,
        kind,
        parent: 0,
        model: Some(model.to_owned()),
        texture: None,
        counts: false,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    let gear: HashMap<u32, Gear> = [
        (1242, gear(WEAPON, Some(1), "sword.glb")),
        (1246, gear(SHIELD, None, "shield.glb")),
        (1220, gear(17, None, "armour.glb")),
        (4006, gear(25, None, "wings.glb")),
        (1001, gear(8, None, "ring.glb")),
    ]
    .into_iter()
    .collect();
    // The sword in the right hand, the shield on the left forearm, the armour worn, the wings
    // on the back; a ring's slot 9 is none of the figure's, and 4054 has no gear.
    let (class, held) = showcase(
        &gear,
        &[
            (13, 1242),
            (12, 1246),
            (1, 1220),
            (17, 4006),
            (9, 1001),
            (2, 4054),
        ],
    );
    let shown: Vec<(&str, Hand, Mount)> = held
        .iter()
        .map(|held| (held.model.as_str(), held.hand, held.mount))
        .collect();
    assert_eq!(
        shown,
        [
            ("sword.glb", Hand::Right, Mount::Hand),
            ("shield.glb", Hand::Left, Mount::Forearm),
            ("armour.glb", Hand::Right, Mount::Worn),
            ("wings.glb", Hand::Right, Mount::Back),
        ]
    );
    assert_eq!(class, motions::class(Some((true, 0)), Some(1)));
}

#[test]
fn a_filled_magician_takes_one_of_its_rules_spells() {
    let rule = |types: Vec<u32>, spells: Vec<i32>| Rule {
        types,
        items: [(-1, 0), (0, 0), (-1, 0)],
        spells,
        name: None,
    };
    let rules = [rule(vec![258, 262], vec![5, 43]), rule(vec![258], vec![34])];
    let mut rng = spawning::Rng::of(48, 39, 0);
    // `FillSector` (`0x47EFE7`–`0x47F0E2`) walks all matching rules: for 258 the last rule with
    // `spells[0] != 0` wins (34), while 262 still draws from its multi-spell rule `{5, 43}`.
    assert_eq!(spell_of(&rules, 258, &mut rng), (Some(34), false));
    let taken_262: HashSet<u8> = (0..50)
        .filter_map(|_| spell_of(&rules, 262, &mut rng).0)
        .collect();
    assert_eq!(taken_262, HashSet::from([5, 43]));
    // First matching rule without spells does not block a later rule with spells.
    assert_eq!(
        spell_of(
            &[rule(vec![258], Vec::new()), rule(vec![258], vec![34])],
            258,
            &mut rng
        ),
        (Some(34), false)
    );
    // Later matching rule without spells or with `spells[0] == 0` leaves an earlier spell intact.
    assert_eq!(
        spell_of(
            &[rule(vec![258], vec![34]), rule(vec![258], Vec::new())],
            258,
            &mut rng
        ),
        (Some(34), false)
    );
    assert_eq!(
        spell_of(
            &[rule(vec![258], vec![34]), rule(vec![258], vec![0, 5])],
            258,
            &mut rng
        ),
        (Some(34), false)
    );
    // A later rule drawing `0xFF` sets `unmarked` without erasing an earlier rule's spell.
    assert_eq!(
        spell_of(
            &[rule(vec![258], vec![5]), rule(vec![258], vec![255])],
            258,
            &mut rng
        ),
        (Some(5), true)
    );
    assert_eq!(spell_of(&rules, 999, &mut rng), (None, false));
    assert_eq!(
        spell_of(&[rule(vec![311], Vec::new())], 311, &mut rng),
        (None, false)
    );
    // A rule's name not known, as 265's `ECS_SHIELDED`, clears its mark; its `ECS_NOSPELL`, as
    // 311's, leaves the chooser's 255.
    let unknown = rule(vec![265], vec![script_spell("ECS_SHIELDED")]);
    assert_eq!(spell_of(&[unknown], 265, &mut rng), (None, true));
    let none = rule(vec![311], vec![script_spell("ECS_NOSPELL")]);
    assert_eq!(spell_of(&[none], 311, &mut rng), (Some(255), false));
}

#[test]
fn the_spawned_creatures_take_their_items_by_the_first_rule_that_names_them() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // Pool 125 of two bows, the second twice; pool 134 of one sword; a shield's pool 50.
    let pool = |pool, item| {
        record(
            WEAPON_POOL,
            vec![op(0x0B, Value::I32(pool)), op(0x02, Value::I32(item))],
        )
    };
    let records = [
        pool(125, 1811),
        pool(125, 1812),
        pool(125, 1812),
        pool(134, 1729),
        pool(50, 1203),
        pool(124, 1731),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let pools = pools(&records);
    assert_eq!(pools[&125], [1811, 1812, 1812]);
    // Thieves: always a bow from 125, a shield never after a bow; a sword's wielder 304
    // takes the shield by its chance; 307 a crossbow from 124.
    let rule = |types: Vec<u32>, items| Rule {
        types,
        items,
        spells: Vec::new(),
        name: None,
    };
    let rules = [
        rule(vec![306, 313], [(125, 100), (50, 100), (-1, 0)]),
        rule(vec![304], [(134, 100), (50, 100), (-1, 0)]),
        rule(vec![306], [(134, 100), (0, 0), (-1, 0)]),
        rule(vec![307], [(124, 100), (50, 100), (-1, 0)]),
    ];
    let gear = |category, kind| Gear {
        category,
        kind,
        parent: 0,
        model: Some("m.glb".into()),
        texture: None,
        counts: true,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    let gear: HashMap<u32, Gear> = [
        (1811, gear(WEAPON, Some(BOW))),
        (1812, gear(WEAPON, Some(BOW))),
        (1729, gear(WEAPON, Some(1))),
        (1203, gear(SHIELD, None)),
        (1731, gear(WEAPON, Some(CROSSBOW))),
    ]
    .into();
    let mut rng = spawning::Rng::of(48, 39, 0);
    let kinds = |items: Vec<(u32, &Gear)>| {
        items
            .iter()
            .map(|&(item, g)| (item, g.category, g.kind))
            .collect::<Vec<_>>()
    };
    let shots = |crossbow, bow| spawning::Shots { crossbow, bow };
    // The weapons' choice: the bow 1812 or the sword 1729 by the kind asked.
    let chosen = |kind, _: &mut spawning::Rng| match kind {
        spawning::BOW => Some(1812),
        _ => Some(1729),
    };
    let mut items = |creature, shots, weapon: fn(u8, &mut spawning::Rng) -> Option<u32>| {
        kinds(gear_of(
            &rules,
            creature,
            (&pools, &gear),
            (shots, weapon),
            &mut rng,
        ))
    };
    // The first rule that names 306 wins: a bow alone, of the pool's at random.
    assert_eq!(
        items(306, shots(true, true), chosen),
        [(1812, WEAPON, Some(BOW))]
    );
    assert_eq!(
        items(304, shots(true, true), chosen),
        [(1729, WEAPON, Some(1)), (1203, SHIELD, None)]
    );
    // A type no rule names takes nothing.
    assert!(items(516, shots(true, true), chosen).is_empty());
    // A crossbow (#1217): kept by a model that shoots it; a thief's model, which shoots a bow
    // alone, takes a bow and so no shield; a model that shoots neither takes a sword, and the
    // shield after it; none chosen, nothing.
    assert_eq!(
        items(307, shots(true, true), chosen),
        [(1731, WEAPON, Some(CROSSBOW))]
    );
    assert_eq!(
        items(307, shots(false, true), chosen),
        [(1812, WEAPON, Some(BOW))]
    );
    assert_eq!(
        items(307, shots(false, false), chosen),
        [(1729, WEAPON, Some(1)), (1203, SHIELD, None)]
    );
    assert!(items(307, shots(false, true), |_, _| None).is_empty());
}

#[test]
fn a_created_creature_takes_weapons_its_model_shoots() {
    // The crossbow 1731, the bow 1812, the sword 1729 and a shield 1203 of no kind.
    let kinds: HashMap<u32, u8> = [(1731, CROSSBOW), (1812, BOW), (1729, 1)].into();
    let shots = |crossbow, bow| spawning::Shots { crossbow, bow };
    let chosen = |kind| Some(if kind == spawning::BOW { 1812 } else { 1729 });
    // A thief of 54,39 (`create_npc { _02 = { 260, 1730 } }`): its crossbow becomes a bow.
    assert_eq!(
        shootable(&[1731, 1203], &kinds, shots(false, true), chosen),
        [1812, 1203]
    );
    // A model that shoots neither: the crossbow a bow, the bow a sword; a bow alone too.
    assert_eq!(
        shootable(&[1731], &kinds, shots(false, false), chosen),
        [1729]
    );
    assert_eq!(
        shootable(&[1812], &kinds, shots(false, false), chosen),
        [1729]
    );
    // A soldier's model shoots both: kept.
    assert_eq!(
        shootable(&[1731, 1812], &kinds, shots(true, true), chosen),
        [1731, 1812]
    );
    // None chosen: the item is left out.
    assert_eq!(
        shootable(&[1731, 1203], &kinds, shots(false, true), |_| None),
        [1203]
    );
}

#[test]
fn a_save_keeps_the_doings_of_the_creatures_that_the_loads_sectors_bring_back() {
    use crate::names::{Id, Named, Refs};
    let mind = || crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
    // A sector's side in world units; the hero stands in the sector 0,0.
    let side = crate::iso::CELL * 64.0;
    let near = Transform::from_xyz(500.0, 0.0, 500.0);
    let beyond = Transform::from_xyz(2.5 * side, 0.0, 500.0);
    let mut world = bevy::prelude::World::new();
    world.spawn((
        Named(Id::Hero),
        crate::hero::Body::standing(),
        crate::fight::Frenzy(10.0),
        Transform::default(),
    ));
    let filled = |at| Placed {
        at,
        source: Source::Filled(Box::default()),
    };
    // A fill's creature come near from a sector beyond the load's, which comes back with the
    // sector it stands in, and an `Enter`'s, which its own sector brings back as it comes in.
    world.spawn((Named(Id::Born(1)), mind(), filled((5, 5)), near));
    let entered = Placement {
        cell: (5 * 64 + 3, 7),
        ..Placement::default()
    };
    world.spawn((
        Named(Id::Placed(2)),
        mind(),
        Remakes(Box::new(entered)),
        near,
    ));
    // A kept one, which comes back where it stood, and a fill's of the hero's sector that walked
    // beyond the load's sectors, which comes back with the sector it stands in there.
    world.spawn((
        Named(Id::Placed(3)),
        mind(),
        Placed {
            at: (5, 5),
            source: Source::Kept(3),
        },
        near,
    ));
    world.spawn((Named(Id::Born(4)), mind(), filled((0, 0)), beyond));
    world.spawn((Named(Id::Born(5)), mind(), beyond));
    let doings = crate::doings::gather(&mut world, &mut Refs::default());
    assert_eq!(
        doings.owners().collect::<Vec<_>>(),
        [Id::Hero, Id::Placed(3), Id::Born(1)]
    );
}

#[test]
fn an_art_on_the_dead_is_refused_at_a_corpse_on_another_level() {
    let floor: Level = Some((1, 2, 3));
    let corpse = Corpse {
        creature: 1,
        class: 0,
        dialogue: false,
        level: floor,
        hostile: true,
        flags: 0,
        spell: 0,
    };
    // Its place in the way gone at its death, a corpse lies on the level it fell on.
    let lies_on = level_of(None, None, Some(&corpse));
    assert_eq!(lies_on, Some(floor));
    assert!(opensacred_rules::arts::launch_refused(4, None, lies_on));
    assert!(!opensacred_rules::arts::launch_refused(4, floor, lies_on));
}

#[test]
fn a_champion_unfought_takes_its_first_opponents_level_and_its_whole_health_at_its_first_hit() {
    // docs/re/fight.md, "Bosses and champions": at its first strike or hit, its opponent's level
    // plus `LevelUpChamp` (2), held within its sector's levels plus the same unless big, its
    // health refilled.
    let mut app = first_fights(11, None);
    let world = app.world_mut();
    let hero = world
        .spawn((
            hero::Body::standing(),
            fight::Holding(fight::Holds::default()),
        ))
        .id();
    let champion = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(hit(hero, champion));
    app.update();
    let (level, (current, most)) = level_and_health(&app, champion);
    assert_eq!(level, 13);
    assert!(most > 0 && current == most, "{current} of {most}");
    let world = app.world();
    assert_eq!(world.get::<ai::Mind>(champion).unwrap().level, 13);
    assert!(world.get::<fight::Unfought>(champion).is_none());
    assert!(world.get::<fight::Points>(champion).is_none());
    assert!(world.get::<fight::Regenerates>(champion).is_some());
    // Levelled once: a later hit by a stronger opponent leaves it.
    let bear = app
        .world_mut()
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 25,
        })
        .id();
    app.world_mut().write_message(hit(bear, champion));
    app.update();
    assert_eq!(level_and_health(&app, champion).0, 13);
}

#[test]
fn an_unfought_one_is_levelled_by_the_creature_it_strikes_and_by_the_first_of_two_hits() {
    let mut app = first_fights(30, None);
    let world = app.world_mut();
    let bear = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 11,
        })
        .id();
    let wolf = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 20,
        })
        .id();
    // Its first strike levels it as its first hit does, by its opponent's level.
    let striking = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(hit(striking, bear));
    // Two hits in one frame: the first's opponent.
    let struck = ranked(world, fight::Rank::Levelled, Some(false));
    world.write_message(hit(bear, struck));
    world.write_message(hit(wolf, struck));
    // A common creature, or one levelled before: as they are.
    let common = ranked(world, fight::Rank::Common, None);
    let fought = ranked(world, fight::Rank::Champion, None);
    world.write_message(hit(wolf, common));
    world.write_message(hit(wolf, fought));
    app.update();
    assert_eq!(level_and_health(&app, striking).0, 13);
    assert_eq!(level_and_health(&app, struck).0, 13);
    for creature in [common, fought] {
        assert_eq!(level_and_health(&app, creature), (1, (3, 10)));
    }
}

#[test]
fn a_first_fight_makes_the_worn_items_again_at_the_new_level() {
    // docs/re/fight.md, "Bosses and champions": its worn items made again at the new level. A
    // template of the scale 100 whose physical resistance is always its `p`, `⌊100·f/100 +
    // 0.5⌋` of the level's `f = 25 + 2.5·L`: 28 at 1, 58 at 13.
    const ARMOUR: u32 = 900;
    let mut words = vec![0; 53];
    words[0] = ARMOUR;
    words[5] = 1;
    words[6] = 100;
    words[20] = 100;
    let modifiers = [opensacred_data::tables::WeaponModifier {
        id: 0,
        words,
        entries: Vec::new(),
    }];
    let mut app = first_fights(11, None);
    app.world_mut().resource_mut::<Npcs>().items = fight::Templates::new(&modifiers, &[]);
    let world = app.world_mut();
    let hero = world
        .spawn((
            hero::Body::standing(),
            fight::Holding(fight::Holds::default()),
        ))
        .id();
    let champion = ranked(world, fight::Rank::Champion, Some(false));
    let made = fight::Templates::new(&modifiers, &[]).make(
        ARMOUR,
        1,
        (fight::Rules::default().difficulty(), 0),
        &mut spawning::Rng::of(0, 0, 0),
    );
    assert_eq!(made.map(|values| values.resistance[0]), Some(28.0));
    world.get_mut::<Arms>(champion).unwrap().worn = vec![(ARMOUR, 0, made)];
    world.write_message(hit(hero, champion));
    app.update();
    let world = app.world();
    assert_eq!(level_and_health(&app, champion).0, 13);
    let worn = &world.get::<Arms>(champion).unwrap().worn;
    assert_eq!(worn[0].2.map(|values| values.resistance[0]), Some(58.0));
}

#[test]
fn an_archers_decision_at_range_levels_it_by_the_hero_before_its_shot_at_a_creature() {
    // docs/re/fight.md, "Bosses and champions": the state 8 levels a boss or a champion at its
    // decision by the local hero whatever its target; its shot's hit levels it then no more.
    let mut app = first_fights(11, None);
    let world = app.world_mut();
    let hero = world
        .spawn((
            hero::Body::standing(),
            fight::Holding(fight::Holds::default()),
        ))
        .id();
    let wolf = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 25,
        })
        .id();
    let archer = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(fight::DecidesAtRange {
        creature: archer,
        hero,
    });
    app.update();
    assert_eq!(level_and_health(&app, archer).0, 13);
    app.world_mut().write_message(hit(archer, wolf));
    app.update();
    assert_eq!(level_and_health(&app, archer).0, 13);
}

#[test]
fn a_boss_is_held_within_its_sectors_highest_level_unless_big() {
    // docs/re/fight.md, "Bosses and champions": at most `LevelKap` (0) plus the sector's highest
    // (30) plus `LevelUpBoss` (2), unless its type is big.
    let mut app = first_fights(40, None);
    let world = app.world_mut();
    let hero = world.spawn(hero::Body::standing()).id();
    let held = ranked(world, fight::Rank::Boss, Some(false));
    let big = ranked(world, fight::Rank::Boss, Some(true));
    world.write_message(hit(hero, held));
    world.write_message(hit(big, hero));
    app.update();
    assert_eq!(level_and_health(&app, held).0, 32);
    assert_eq!(level_and_health(&app, big).0, 42);
}

#[test]
fn the_survival_counter_raises_the_level_of_a_first_fight_against_the_hero_alone() {
    // docs/re/fight.md, "Bosses and champions": the difficulty's scaling of the levels with the
    // survival counter where the opponent is a player, else none.
    let survived = 3.0 * 3_600.0;
    let mut app = first_fights(11, Some(survived));
    let world = app.world_mut();
    let hero = world.spawn(hero::Body::standing()).id();
    let bear = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 11,
        })
        .id();
    let by_hero = ranked(world, fight::Rank::Champion, Some(false));
    let by_bear = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(hit(hero, by_hero));
    world.write_message(hit(bear, by_bear));
    app.update();
    let values = spawning::SpawnValues {
        density: 0,
        lowest: 1,
        highest: 30,
    };
    let raised = fight::Rank::Champion.level(
        1,
        (11, drops::Survival::of(survived).time(None)),
        &values,
        false,
        &fight::Rules::default(),
    );
    assert!(raised > 13, "{raised}");
    assert_eq!(level_and_health(&app, by_hero).0, raised);
    assert_eq!(level_and_health(&app, by_bear).0, 13);
}

#[test]
fn a_ridden_horses_kill_goes_to_the_horse_at_its_level_and_to_its_rider_the_same() {
    let mut app = earning();
    let world = app.world_mut();
    let hero = world.spawn(hero::Body::standing()).id();
    let horse = horse_of_30(world);
    world
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(hero, None));
    world.write_message(kill_by(horse));
    app.update();
    let earned = u64::from(fight::experience_with(
        [100, 10],
        1,
        30,
        &bare_npcs().fight,
        (0.0, 0.0),
        fight::Rank::Common,
    ));
    let world = app.world();
    assert_eq!(
        world.get::<fight::Points>(horse).unwrap().0,
        fight::level_start(30) + earned
    );
    assert_eq!(world.resource::<fight::Experience>().points, earned);
}

#[test]
fn a_heros_kill_gives_its_killer_its_fixed_amount_as_it_is() {
    let mut app = earning();
    let world = app.world_mut();
    let killer = horse_of_30(world);
    world.write_message(fight::Kill {
        fixed: Some(1_466),
        ..kill_by(killer)
    });
    app.update();
    assert_eq!(
        app.world().get::<fight::Points>(killer).unwrap().0,
        fight::level_start(30) + 1_466
    );
}

#[test]
fn a_riders_kill_goes_to_its_mount_the_same() {
    let mut app = earning();
    let world = app.world_mut();
    let horse = horse_of_30(world);
    let rider = ranked(world, fight::Rank::Common, None);
    world.entity_mut(rider).insert(crate::riding::Seat::Riding {
        horse,
        speeds: [1.0; 2],
        offset: Vec3::ZERO,
    });
    world.write_message(kill_by(rider));
    app.update();
    let earned = u64::from(fight::experience_with(
        [100, 10],
        1,
        1,
        &bare_npcs().fight,
        (0.0, 0.0),
        fight::Rank::Common,
    ));
    let world = app.world();
    assert_eq!(world.get::<fight::Points>(rider).unwrap().0, 5 + earned);
    assert_eq!(
        world.get::<fight::Points>(horse).unwrap().0,
        fight::level_start(30) + earned
    );
    // No hero rides: the hero takes nothing.
    assert_eq!(world.resource::<fight::Experience>().points, 0);
}

#[test]
fn a_shot_of_bolts_plays_at_its_bolts_rate_by_its_chained_attack_speed() {
    use opensacred_rules::arts::Bolt;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
    // The BFG's 1.5 times the attack speed 1.4 times the chain: 2.73 at 1.3, 2.1 at 1.0.
    assert!(near(clip_rate(1.4, 1.3, 1.0, Some(Bolt::Bfg)), 2.73));
    assert!(near(clip_rate(1.4, 1.0, 1.0, Some(Bolt::Bfg)), 2.1));
    // The railgun's at 1.0 whatever its chain; an arrow's at the attack speed, chain and share.
    assert!(near(clip_rate(1.4, 1.3, 1.0, Some(Bolt::Railgun)), 1.0));
    assert!(near(clip_rate(1.4, 1.3, 0.5, None), 0.91));
}

#[test]
fn a_right_hand_holds_a_weapon_by_its_own_socket_but_the_ogres_and_the_guards_by_theirs() {
    // A weapon by its holder's own socket, an ogres' weapon by the hand, as a Fetzer holds them.
    assert_eq!(
        right_bone(1824, Some(WEAPON), false, Some(202)),
        Some(RightBone::Own)
    );
    assert_eq!(
        right_bone(1800, Some(WEAPON), true, Some(202)),
        Some(RightBone::Hand)
    );
    // The princes' guards' weapons by its own socket whatever it has, but on the creature 207.
    assert_eq!(
        right_bone(3651, Some(WEAPON), false, Some(187)),
        Some(RightBone::Forced)
    );
    assert_eq!(
        right_bone(3657, Some(WEAPON), false, None),
        Some(RightBone::Forced)
    );
    assert_eq!(
        right_bone(3655, Some(WEAPON), false, Some(GUARDS_BY_HAND)),
        Some(RightBone::Own)
    );
    // An instrument by the hand; an item of another category not at all.
    assert_eq!(right_bone(0, None, false, Some(82)), Some(RightBone::Hand));
    assert_eq!(
        right_bone(5110, Some(HELD), false, None),
        Some(RightBone::Hand)
    );
    assert_eq!(right_bone(42, Some(8), false, None), None);
    // The bones of each.
    let right = |bone| bones(Hand::Right, Mount::Hand, bone, None);
    assert_eq!(
        right(Some(RightBone::Hand)),
        Some(("Bone_weapon_01", None, "Bip01 R Hand"))
    );
    assert_eq!(
        right(Some(RightBone::Own)),
        Some(("Bone_weapon_01", Some("Bone_weapon_01"), "Bip01 R Hand"))
    );
    assert_eq!(
        right(Some(RightBone::Forced)),
        Some(("Bone_weapon_01", Some("Bone_weapon_01"), ROOT_BONE))
    );
    assert_eq!(right(None), None);
    // The forearm, the left hand and the back know no such rule.
    assert_eq!(
        bones(Hand::Right, Mount::Forearm, None, None),
        Some(("Bone_weapon_01", None, "Bip01 R Forearm"))
    );
    assert!(bones(Hand::Left, Mount::Hand, None, None).is_some());
    assert!(bones(Hand::Left, Mount::Back, None, None).is_some());
}

#[test]
fn a_standing_actions_clip_starts_and_ends_at_the_worlds_ticks_alone() {
    // The emerging clip, a script's `PlayAnim`, a parry and a fidget, in the standing action's
    // sub-states `0x65` and `0x66`; a creature's art's clip in any frame.
    let mut tick = WorldTick::default();
    let emerging = ScriptClip::emerging();
    let standing = [
        ScriptClip::emerging(),
        ScriptClip::played(150, 2),
        ScriptClip::parry(53),
        ScriptClip::fidget(80),
    ];
    let art = ScriptClip::art(84, false, None);
    assert!(standing.iter().all(|clip| !clip.turns(&tick)) && art.turns(&tick));
    tick.seconds = Some(0.1);
    assert!(standing.iter().all(|clip| clip.turns(&tick)) && art.turns(&tick));
    // A save keeps it to the ticks; an older save's clip has none.
    let moment = crate::doings::Moment::default();
    let saved = crate::doings::Saves::saved(&emerging, &moment).expect("its saved form");
    let again = <ScriptClip as crate::doings::Saves>::again(saved, &moment);
    assert!(again.is_some_and(|clip| clip.ticks));
    let older: SavedScriptClip = ron::from_str(
        "(slot: 154, loops: 1, acts_at: None, rate: Some(1.0), parry: false, hits: None, \
         half: false, passed: 0)",
    )
    .expect("an older save's clip");
    assert!(!older.ticks);
}

/// A risen undead's lying pose, held at its dying clip's end, fades into its standing clip over
/// [`RISE_FADE`] through its transitions, and then stops (`0x541E8D`, #4411).
#[test]
fn a_risen_undeads_lying_pose_fades_into_its_stance_over_a_fifth_of_a_second() {
    use bevy::animation::transition::{advance_transitions, expire_completed_transitions};
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;
    let (stance, lying) = (AnimationNodeIndex::new(1), AnimationNodeIndex::new(2));
    let mut world = World::new();
    world.insert_resource(Time::<()>::default());
    let mut player = AnimationPlayer::default();
    let transitions = rise_from(&mut player, (lying, 1.5), stance, 1.25);
    assert_eq!(transitions.get_main_animation(), Some(stance));
    let held = player.animation(lying);
    assert_eq!(
        held.map(|held| (held.seek_time(), held.is_paused(), held.is_finished())),
        Some((1.5, false, false)),
        "at its end, to play on past it"
    );
    assert_eq!(
        player.animation(stance).map(ActiveAnimation::speed),
        Some(1.25)
    );
    let player = world.spawn((player, transitions)).id();
    let weights = |world: &World| {
        let player = world.get::<AnimationPlayer>(player);
        let weight = |node| {
            player
                .and_then(|player| player.animation(node))
                .map(ActiveAnimation::weight)
        };
        (weight(lying), weight(stance))
    };
    let step = |world: &mut World, ms| {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(ms));
        world.run_system_once(advance_transitions).ok();
        world.run_system_once(expire_completed_transitions).ok();
    };
    step(&mut world, 50);
    let (Some(lay), Some(stand)) = weights(&world) else {
        panic!("both clips play");
    };
    assert!(
        (lay - 0.75).abs() < 1e-4 && (stand - 0.25).abs() < 1e-4,
        "{lay} {stand}"
    );
    step(&mut world, 100);
    step(&mut world, 60);
    assert_eq!(weights(&world), (None, Some(1.0)));
}

/// A rider that a door gets off its horse stands at its dismount's point by the horse, turned
/// across it, and plays its dismount once at its own rate (`0x59A3E0`, `0x551E40`, #4405).
#[test]
fn a_rider_that_a_door_gets_off_stands_at_its_dismounts_point_and_plays_it() {
    let horse = Transform::from_xyz(100.0, 3.0, 200.0);
    let spot = dismount_spot(&horse, 256, "models/6651-blackrider.glb");
    assert!((spot.translation - Vec3::new(95.0, 3.0, 200.0)).length() < 1e-4);
    assert!((spot.rotation * Vec3::X - hero::facing(Vec3::Z) * Vec3::X).length() < 1e-4);
    // Turned by the horse's heading, the point turns with it.
    let turned = Transform::from_xyz(0.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let spot = dismount_spot(&turned, 256, "models/6651-blackrider.glb");
    let facing = turned.rotation * Vec3::X;
    assert!((spot.translation - facing * -5.0).length() < 1e-4);
    let clip = ScriptClip::dismount();
    assert_eq!(clip.slot, opensacred_rules::horses::DISMOUNT);
    assert_eq!((clip.loops, clip.rate), (1, Some(1.0)));
}

#[test]
fn spawn_on_overlapped_or_non_building_cell_stays_on_ground_and_shown() {
    // docs/re/drawing.md, "Buildings: masks and layers" (`0x5FBA40`, `0x5FCCB0`, `0x634EC0`):
    // a placement with `layer = 1` on a non-building cell overlapped by a building's floor-1 grid
    // (`(7, 5)` in `Heights::built_house()`), or outside every building (`(1, 1)`), resolves to
    // ground (`level = None`) and `Layered { building: None, layer: 0, open: false }` with
    // `shown == true`.
    use bevy::asset::AssetApp;
    use bevy::ecs::system::SystemState;
    let mut app = App::new();
    app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<bevy::world_serialization::WorldAsset>()
        .init_asset::<bevy::gltf::Gltf>();
    let heights = Heights::built_house();
    let buildings = buildings::Buildings::default();
    let rules = fight::Rules::default();
    let templates = fight::Templates::new(&[], &[]);
    let world = app.world_mut();

    for cell in [(7_u32, 5_u32), (1, 1)] {
        let placement = Placement {
            cell,
            layer: 1,
            model: "models/dummy.glb".to_owned(),
            ..Placement::default()
        };
        assert_eq!(placement_level(&placement, &heights), None, "cell {cell:?}");
        let mut state = SystemState::<(Commands, Res<AssetServer>)>::new(world);
        let (mut commands, assets) = state.get_mut(world).expect("spawn state");
        let made = spawn(
            &mut commands,
            &placement,
            &heights,
            &buildings,
            &assets,
            (
                1,
                &rules,
                (&templates, &opensacred_rules::drops::Sockets::default()),
                &[],
            ),
        );
        state.apply(world);
        let layered = world
            .get::<buildings::Layered>(made)
            .copied()
            .expect("spawned NPC carries Layered");
        assert_eq!(
            layered,
            buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            "cell {cell:?}"
        );
        assert!(layered.shown(&buildings), "cell {cell:?}");
    }
}
