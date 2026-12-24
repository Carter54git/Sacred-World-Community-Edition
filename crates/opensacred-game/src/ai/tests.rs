use super::*;

#[test]
fn a_chain_goes_on_into_a_strike_at_once_and_ends_at_any_other_order() {
    // docs/re/fight.md, "The strike's end and its chain": the chained strike is the attack
    // action's next at once; a come-on, a flight, a give-up or the leash ends it.
    assert!(chain_goes_on(Some(&Pursues::Strikes(Some(2)))));
    assert!(chain_goes_on(Some(&Pursues::Pushes {
        to: Spot::default(),
        choice: Some(0),
    })));
    for ended in [
        None,
        Some(Pursues::Strikes(None)),
        Some(Pursues::Pushes {
            to: Spot::default(),
            choice: None,
        }),
        Some(Pursues::ComesOn {
            runs: true,
            within: 100.0,
        }),
        Some(Pursues::Flees(Spot::default())),
        Some(Pursues::GivesUp),
        Some(Pursues::GoesBack),
    ] {
        assert!(!chain_goes_on(ended.as_ref()), "{ended:?}");
    }
}

#[test]
fn an_alarm_sends_its_idle_members_at_the_raisers_target() {
    // docs/re/fight.md, "The shots' chain": the event `0x100` carries the raiser's target, a
    // creature that any idle member joins, or the hero that a hostile one comes at.
    let member = |side| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(10),
            [70.0, 180.0],
            (567, 2),
        );
        mind.side = side;
        mind
    };
    let mut world = World::new();
    let (wolf, bear) = (world.spawn_empty().id(), world.spawn_empty().id());
    let mut hostile = member(2);
    assert!(sent_by_alarm(
        &mut hostile,
        wolf,
        (10, Some(bear), false),
        (Entry::Sent, true)
    ));
    assert!(hostile.fighting());
    assert_eq!(hostile.foe(), Some(bear));
    // A peaceful one joins against a creature too, but not against the hero.
    let mut peaceful = member(7);
    assert!(!sent_by_alarm(
        &mut peaceful,
        wolf,
        (10, None, false),
        (Entry::Sent, true)
    ));
    assert!(!peaceful.fighting());
    assert!(sent_by_alarm(
        &mut peaceful,
        wolf,
        (10, Some(bear), false),
        (Entry::Sent, true)
    ));
    assert_eq!(peaceful.foe(), Some(bear));
    // Never at itself, nor from another group.
    let mut target = member(2);
    assert!(!sent_by_alarm(
        &mut target,
        bear,
        (10, Some(bear), false),
        (Entry::Sent, true)
    ));
    assert!(!sent_by_alarm(
        &mut target,
        wolf,
        (11, Some(bear), false),
        (Entry::Sent, true)
    ));
    assert!(!target.fighting());
    // At the hero, a hostile one comes with no foe.
    assert!(sent_by_alarm(
        &mut target,
        wolf,
        (10, None, false),
        (Entry::Sent, true)
    ));
    assert!(target.fighting() && target.foe().is_none());
}

#[test]
fn a_cast_at_an_enemy_the_ground_or_the_dead_wants_its_caster_s_level() {
    // On an enemy, at a point, on the dead: tested; on a friend, on itself, of none: not, at
    // the decision.
    let (floor, ground) = (Some((0, 0, 1)), None);
    assert!(
        [1, 3, 4]
            .into_iter()
            .all(|launch| decision_refused(launch, floor, ground))
    );
    assert!(
        ![0, 2, 5]
            .into_iter()
            .any(|launch| decision_refused(launch, floor, ground))
    );
    assert!(!decision_refused(1, floor, floor));
}

#[test]
fn a_swooping_bat_turned_aloft_may_fall_and_a_blow_of_nothing_never_fells_it() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Struck>()
        .add_message::<crate::fight::SetBlow>()
        .init_resource::<Minds>()
        .add_systems(Update, swoop_falls);
    let goblin = app.world_mut().spawn_empty().id();
    let other = app.world_mut().spawn_empty().id();
    // A bat of the Vampiress's, turned aloft on `turned_on` where it is given.
    let bat = |app: &mut App, swooping: bool, turned_on: Option<Entity>| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (595, 0),
        );
        mind.thinks.distracts();
        assert!(mind.thinks.sent_at());
        mind.thinks.flying = swooping;
        let health = crate::fight::Health {
            current: 0,
            most: 100,
            level: 10,
        };
        let mut bat = app.world_mut().spawn((mind, health));
        if let Some(attacker) = turned_on {
            bat.insert(TurnedAloft(attacker));
        }
        bat.id()
    };
    let swooping = bat(&mut app, true, Some(goblin));
    let landed = bat(&mut app, false, Some(goblin));
    let missed = bat(&mut app, true, Some(goblin));
    // Not turned by the blow, or turned on another, it does not fall.
    let unturned = bat(&mut app, true, None);
    let by_another = bat(&mut app, true, Some(other));
    for (target, damage) in [
        (swooping, 1_000),
        (landed, 1_000),
        (missed, 0),
        (unturned, 1_000),
        (by_another, 1_000),
    ] {
        app.world_mut().write_message(crate::fight::Struck {
            target,
            attacker: Some(goblin),
            damage,
            health: 0,
            most: 100,
            shooter: None,
            through: None,
        });
    }
    app.update();
    let clip = |entity| app.world().get::<crate::npcs::ScriptClip>(entity).is_some();
    // Its whole health in one blow: a chance of 100 in 101. Felled, it stops, held.
    assert!(clip(swooping));
    let mind = |entity| app.world().get::<Mind>(entity).unwrap();
    assert!(!mind(swooping).fighting() && mind(swooping).held());
    for stays in [landed, missed, unturned, by_another] {
        assert!(!clip(stays) && mind(stays).fighting());
    }
    // The blow's turn read, a hit or a miss; another's turn waits for its own blow.
    let aloft = |entity| app.world().get::<TurnedAloft>(entity).map(|aloft| aloft.0);
    assert_eq!(aloft(swooping), None);
    assert_eq!(aloft(missed), None);
    assert_eq!(aloft(by_another), Some(other));
    // The felled one hops from where it is.
    let hop = |entity| {
        app.world()
            .get::<crate::backbreaker::Flung>(entity)
            .copied()
    };
    assert_eq!(
        hop(swooping),
        Some(crate::backbreaker::Flung::new(
            opensacred_rules::arts::Flight::new(minds::SWOOP_FALL_HOP, minds::SWOOP_FALL_RISE)
        ))
    );
    assert!(hop(landed).is_none() && hop(missed).is_none());
}

#[test]
fn a_gargoyle_turned_aloft_on_the_hero_may_fall_by_her_blow_and_a_held_one_never() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::fight::Struck>()
        .init_resource::<Minds>()
        .init_resource::<Alarmings>()
        .add_systems(Update, struck_answers());
    let hero = app.world_mut().spawn(Body::standing()).id();
    // A gargoyle swooping at the hero.
    let gargoyle = |app: &mut App, held: bool| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (61, 0),
        );
        assert!(mind.thinks.sent_at());
        mind.thinks.flying = true;
        if held {
            mind.thinks.held_at_least(1.0);
        }
        assert!(mind.hostile() && mind.swooping());
        let health = crate::fight::Health {
            current: 0,
            most: 100,
            level: 10,
        };
        app.world_mut()
            .spawn((mind, health, Transform::default(), InTheWay::of(0, 0, None)))
            .id()
    };
    let free = gargoyle(&mut app, false);
    let held = gargoyle(&mut app, true);
    for target in [free, held] {
        app.world_mut().write_message(crate::fight::Hit {
            attacker: hero,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: None,
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
        app.world_mut().write_message(crate::fight::Struck {
            target,
            attacker: Some(hero),
            damage: 1_000,
            health: 0,
            most: 100,
            shooter: None,
            through: None,
        });
    }
    app.update();
    let clip = |entity| app.world().get::<crate::npcs::ScriptClip>(entity).is_some();
    // Its whole health in one blow: a chance of 100 in 101; held, it is turned on none.
    assert!(clip(free) && !app.world().get::<Mind>(free).unwrap().fighting());
    assert!(!clip(held));
}

#[test]
fn a_pushed_creature_walks_back_moving_or_far_and_turns_standing_near() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Push>()
        .add_systems(Update, take_pushes);
    let way = InTheWay::of(0, 0, None);
    let level = way.level;
    let world = app.world_mut();
    let goblin = |world: &mut World| {
        let mind = Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 180.0], (76, 8));
        world
            .spawn((mind, Transform::from_xyz(100.0, 0.0, 0.0), way))
            .id()
    };
    let moving = goblin(world);
    world
        .entity_mut(moving)
        .insert(Walk::run(Vec3::ZERO, level, 180.0));
    let near = goblin(world);
    let far = goblin(world);
    let far_ran = goblin(world);
    world.entity_mut(far_ran).insert(partners::Ran);
    let deaf = goblin(world);
    world
        .get_mut::<Mind>(deaf)
        .unwrap()
        .thinks
        .waits(true, false);
    let hero = world.spawn(Body::standing()).id();
    for (creature, to) in [
        (moving, Vec3::new(110.0, 0.0, 0.0)),
        (near, Vec3::new(110.0, 0.0, -30.0)),
        (far, Vec3::new(131.0, 0.0, 0.0)),
        (far_ran, Vec3::new(131.0, 0.0, 0.0)),
        (deaf, Vec3::new(131.0, 0.0, 0.0)),
        (hero, Vec3::new(131.0, 0.0, 0.0)),
    ] {
        world.write_message(Push { creature, to });
    }
    app.update();
    let world = app.world();
    // Moving, it walks back to the point at its run, however near.
    let walk = world.get::<Walk>(moving).unwrap();
    assert!(walk.runs() && walk.is_backwards());
    assert!((walk.target() - Vec3::new(110.0, 0.0, 0.0)).length() < 1e-3);
    // Standing within 30 along each axis, it turns to the point; farther, it walks there at the
    // gait its last walk left (`Ran`, #5566).
    assert!(world.get::<Walk>(near).is_none());
    let turned = world.get::<Transform>(near).unwrap().rotation;
    assert!(turned.angle_between(crate::hero::facing(Vec3::new(10.0, 0.0, -30.0))) < 1e-4);
    let walk = world.get::<Walk>(far).unwrap();
    assert!(!walk.runs() && walk.is_backwards());
    let walk = world.get::<Walk>(far_ran).unwrap();
    assert!(walk.runs() && walk.is_backwards());
    // A deaf one, as a waiting one, and the player's hero take none.
    assert!(world.get::<Walk>(deaf).is_none());
    assert_eq!(
        world.get::<Transform>(deaf).unwrap().rotation,
        Quat::IDENTITY
    );
    assert!(world.get::<Walk>(hero).is_none());
}

#[test]
fn a_struck_guard_runs_off_from_the_living_foe_it_fights_and_the_others_stand() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, run_off);
    let health = |current| crate::fight::Health {
        current,
        most: 100,
        level: 1,
    };
    let world = app.world_mut();
    let goblin = world
        .spawn((Transform::from_xyz(100.0, 0.0, 0.0), health(50)))
        .id();
    let dead = world
        .spawn((Transform::from_xyz(100.0, 0.0, 0.0), health(0)))
        .id();
    // A guard of the side 7, a friend of the heroes, fighting `foe` where it is given.
    let guard = |world: &mut World, foe: Option<Entity>, horse: bool| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, true),
            None,
            [70.0, 180.0],
            (689, 14),
        );
        mind.side = 7;
        if let Some(foe) = foe {
            assert!(mind.send_at(foe));
        }
        let mut guard = world.spawn((mind, Transform::default(), InTheWay::of(0, 0, None)));
        if horse {
            guard.insert(crate::riding::Horse { class: 1 });
        }
        guard.id()
    };
    let fights = guard(world, Some(goblin), false);
    let fights_the_dead = guard(world, Some(dead), false);
    let calm = guard(world, None, false);
    let horse = guard(world, Some(goblin), true);
    // One that casts at its foe holds its `+0x200` bit `0x10`.
    let casting = guard(world, Some(goblin), false);
    world
        .entity_mut(casting)
        .insert(crate::creature_casts::Casting::new(
            1,
            0,
            goblin,
            Vec3::ZERO,
        ));
    for target in [fights, fights_the_dead, calm, horse, casting] {
        assert!(!app.world().get::<Mind>(target).unwrap().hostile());
        app.world_mut().write_message(crate::fight::Hit {
            attacker: goblin,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: None,
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
    app.update();
    // It runs 700 beyond its place away from its target, its fight and its target kept.
    let walk = app.world().get::<Walk>(fights).unwrap();
    assert!(walk.runs());
    assert!((walk.target() - Vec3::new(-700.0, 0.0, 0.0)).length() < 1e-3);
    let mind = app.world().get::<Mind>(fights).unwrap();
    assert!(mind.fighting() && mind.foe() == Some(goblin));
    for stands in [fights_the_dead, calm, horse, casting] {
        assert!(app.world().get::<Walk>(stands).is_none());
    }
}

#[test]
fn the_heros_follower_struck_by_a_goblin_turns_on_it_and_not_on_the_hero() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, turn_on_attackers);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let goblin = app
        .world_mut()
        .spawn(Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        ))
        .id();
    // A goblin hired as the hiring makes it: following, of the hired side.
    let follower = |app: &mut App, master: Entity| {
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        mind.flags = minds::FOLLOWS;
        mind.side = crate::followers::HIRED_SIDE;
        app.world_mut()
            .spawn((mind, crate::followers::Follower::of(master)))
            .id()
    };
    let hit = |attacker, target| crate::fight::Hit {
        attacker,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    };
    let struck = follower(&mut app, hero);
    let by_the_hero = follower(&mut app, hero);
    // Another's follower, the hero's not, is no creature the tail admits.
    let stranger = app.world_mut().spawn_empty().id();
    let others = follower(&mut app, stranger);
    for (attacker, target) in [(goblin, struck), (hero, by_the_hero), (goblin, others)] {
        assert!(!app.world().get::<Mind>(target).unwrap().hostile());
        app.world_mut().write_message(hit(attacker, target));
    }
    app.update();
    let mind = |entity| app.world().get::<Mind>(entity).unwrap();
    assert!(mind(struck).fighting() && mind(struck).foe() == Some(goblin));
    // Struck by the hero, it takes the flags' bit 0 alone.
    assert!(!mind(by_the_hero).fighting() && mind(by_the_hero).flags & 0x1 != 0);
    assert!(!mind(others).fighting() && mind(others).flags & 0x1 == 0);
}

#[test]
fn a_struck_goblin_takes_bit_0_unless_it_holds_the_bit_0x10_and_turns_on_a_turned_goblin() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, turn_on_attackers);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let goblin = || {
        Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        )
    };
    let mut turned = goblin();
    turned.turned = true;
    let turned = app.world_mut().spawn(turned).id();
    let kin = app.world_mut().spawn(goblin()).id();
    let by_kin = app.world_mut().spawn(goblin()).id();
    let by_turned = app.world_mut().spawn(goblin()).id();
    // A goblin deaf to its foes, as in a script's wait, and one that casts.
    let mut deaf = goblin();
    deaf.waits(true, false);
    let deaf = app.world_mut().spawn(deaf).id();
    let casting = app
        .world_mut()
        .spawn((
            goblin(),
            crate::creature_casts::Casting::new(1, 0, hero, Vec3::ZERO),
        ))
        .id();
    let hit = |attacker, target| crate::fight::Hit {
        attacker,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    };
    for (attacker, target) in [
        (kin, by_kin),
        (turned, by_turned),
        (hero, deaf),
        (hero, casting),
    ] {
        app.world_mut().write_message(hit(attacker, target));
    }
    app.update();
    let mind = |entity| app.world().get::<Mind>(entity).unwrap();
    // Struck by its kin, it takes the flags' bit 0 alone; by a turned one, it turns on it.
    assert!(!mind(by_kin).fighting() && mind(by_kin).flags & 0x1 != 0);
    assert!(mind(by_turned).fighting() && mind(by_turned).foe() == Some(turned));
    // The holders of the bit `0x10` take neither.
    for spared in [deaf, casting] {
        assert!(!mind(spared).fighting() && mind(spared).flags & 0x1 == 0);
    }
}

#[test]
fn an_archers_shot_struck_by_a_mark_of_the_bit_0x80_turns_at_its_attacker_and_raises_its_chain() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, turn_on_attackers);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let goblin = || {
        Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        )
    };
    let archer = app
        .world_mut()
        .spawn((goblin(), crate::npcs::Strikes::shot(hero, 0, 1.0)))
        .id();
    // The Vampiress's distracting bat, of the hired side, and a goblin of that side, of no mark.
    let hired = |app: &mut App, creature, bat| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0,
            (false, false),
            None,
            [70.0, 180.0],
            (creature, 2),
        );
        mind.side = crate::followers::HIRED_SIDE;
        if bat {
            mind.distracts();
        }
        app.world_mut().spawn(mind).id()
    };
    let (bat, other_bat, plain) = (
        hired(&mut app, 595, true),
        hired(&mut app, 595, true),
        hired(&mut app, 76, false),
    );
    let hit = |attacker| crate::fight::Hit {
        attacker,
        target: archer,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    };
    let state = |app: &App| {
        (
            app.world()
                .get::<crate::npcs::Strikes>(archer)
                .map(crate::npcs::Strikes::target),
            app.world().get::<Mind>(archer).map(|mind| mind.chain()),
        )
    };
    // A strike of no such mark leaves its shot as it is.
    app.world_mut().write_message(hit(plain));
    app.update();
    assert_eq!(state(&app), (Some(hero), Some(1.0)));
    // The bat's turns it, raised once until its next update, the second bat's taking it alone.
    app.world_mut().write_message(hit(bat));
    app.world_mut().write_message(hit(other_bat));
    app.update();
    let (target, chain) = state(&app);
    assert_eq!(target, Some(other_bat));
    assert!(
        chain.is_some_and(|chain| (chain - 1.1).abs() < 1e-6),
        "{chain:?}"
    );
}

#[test]
fn a_dormant_goblin_struck_by_the_hero_turns_on_it() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, turn_on_attackers);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let goblin = app
        .world_mut()
        .spawn(Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        ))
        .id();
    assert!(app.world().get::<Mind>(goblin).unwrap().hostile());
    app.world_mut().write_message(crate::fight::Hit {
        attacker: hero,
        target: goblin,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    let mind = app.world().get::<Mind>(goblin).unwrap();
    assert!(mind.fighting() && mind.foe().is_none());
}

#[test]
fn the_hero_goes_unseen_in_the_water_form_or_the_dark_elfs_set_while_it_attacks_nothing() {
    use opensacred_rules::ways::{DARK_ELF, UnseenActivity};
    let water = |after| crate::spells::Unseen { after, left: 10.0 };
    let idle = UnseenActivity::default();
    let attacking = UnseenActivity {
        attacking: true,
        ..idle
    };
    let casting = UnseenActivity {
        casting: true,
        ..idle
    };
    let ordering_art = UnseenActivity {
        ordering_art: true,
        ..idle
    };
    let playing = UnseenActivity {
        playing: true,
        ..idle
    };
    let talking = UnseenActivity {
        talking: true,
        ..idle
    };
    // The water form once it starts, attacking nothing, whatever the hero's type (#3084).
    assert!(unseen_hero(Some(3), (Some(&water(0.0)), None), idle));
    assert!(!unseen_hero(Some(3), (Some(&water(0.5)), None), idle));
    // Ordered weapon art (AI state 11) keeps water form unseen; spell cast / attack / playing break it.
    assert!(unseen_hero(
        Some(3),
        (Some(&water(0.0)), None),
        ordering_art
    ));
    assert!(!unseen_hero(Some(3), (Some(&water(0.0)), None), attacking));
    assert!(!unseen_hero(Some(3), (Some(&water(0.0)), None), casting));
    assert!(!unseen_hero(Some(3), (Some(&water(0.0)), None), playing));
    // The Dark Elf without his set's seven pieces, and the others, go seen.
    let holding = crate::fight::Holding::default();
    assert!(!unseen_hero(Some(DARK_ELF), (None, Some(&holding)), idle));
    assert!(!unseen_hero(Some(3), (None, Some(&holding)), idle));
    assert!(!unseen_hero(None, (None, None), idle));
    // Dark Elf with set 26 active: idle unseen, but weapon art, playing, and talking all break it.
    let worn = opensacred_rules::set_bonuses::Worn::of((1..=7).map(|item| (item, 26)));
    let mut hidden = crate::fight::Holding::default();
    hidden.0.sets = opensacred_rules::set_bonuses::stats(
        &worn,
        opensacred_rules::drops::Difficulty::Bronze,
        false,
    );
    assert!(unseen_hero(Some(DARK_ELF), (None, Some(&hidden)), idle));
    assert!(!unseen_hero(
        Some(DARK_ELF),
        (None, Some(&hidden)),
        ordering_art
    ));
    assert!(!unseen_hero(Some(DARK_ELF), (None, Some(&hidden)), playing));
    assert!(!unseen_hero(Some(DARK_ELF), (None, Some(&hidden)), talking));
    // Ctrl-click Attack (target == None) marks attacking in hero_activity.
    let ctrl_attack = crate::attack::Attack::in_air(Vec3::ZERO);
    let act = hero_activity(false, Some(&ctrl_attack), None, false, None);
    assert!(act.attacking);
    assert!(!unseen_hero(Some(3), (Some(&water(0.0)), None), act));
    assert!(!unseen_hero(Some(DARK_ELF), (None, Some(&hidden)), act));
    // Approaching a talk keeps invisibility; an open talk (action 7) breaks Dark Elf set 26 only.
    let approach = crate::talk::Talking::with(Entity::PLACEHOLDER, false);
    let open_talk = crate::talk::Talking::with(Entity::PLACEHOLDER, true);
    let act_approach = hero_activity(false, None, None, false, Some(&approach));
    let act_open = hero_activity(false, None, None, false, Some(&open_talk));
    assert!(!act_approach.talking && act_open.talking);
    assert!(unseen_hero(
        Some(DARK_ELF),
        (None, Some(&hidden)),
        act_approach
    ));
    assert!(!unseen_hero(
        Some(DARK_ELF),
        (None, Some(&hidden)),
        act_open
    ));
    assert!(unseen_hero(Some(3), (Some(&water(0.0)), None), act_open));
}

#[test]
fn a_creature_of_a_dialogue_that_stands_turns_to_the_hero_but_a_horse() {
    let mut app = App::new();
    app.add_systems(Update, face);
    app.world_mut().spawn((
        Transform::from_xyz(100.0, 0.0, 0.0),
        crate::hero::Body::standing(),
    ));
    let mind = |class| {
        Mind::new(
            Vec3::ZERO,
            0,
            (false, true),
            None,
            [70.0, 180.0],
            (679, class),
        )
    };
    let talk = || crate::npcs::Talk("novice".to_owned());
    let away = Transform::from_xyz(0.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(2.0));
    let novice = app.world_mut().spawn((away, mind(3), talk())).id();
    let horse = app
        .world_mut()
        .spawn((away, mind(opensacred_rules::horses::CLASS), talk()))
        .id();
    let mute = app.world_mut().spawn((away, mind(3))).id();
    let talking = app.world_mut().spawn((away, mind(3), talk(), Talks)).id();
    app.update();
    let turned = |entity| app.world().get::<Transform>(entity).map(|t| t.rotation);
    assert_eq!(turned(novice), Some(crate::hero::facing(Vec3::X)));
    for unturned in [horse, mute, talking] {
        assert_eq!(turned(unturned), Some(away.rotation));
    }
}

#[test]
fn a_guard_takes_the_nearest_creature_hostile_to_it_of_the_sectors_about_it() {
    // The start's boss, a guard on the side 7, and the bears of the side 14 about it.
    let mut boss = Mind::new(
        Vec3::ZERO,
        0x4000,
        (false, true),
        None,
        [70.0, 180.0],
        (689, 14),
    );
    boss.side = 7;
    let other = |bits, x: f32, side, creature| Other {
        entity: Entity::from_raw_u32(bits).unwrap(),
        at: Vec3::new(x, 0.0, 10.0),
        side,
        creature,
        class: 0,
        level: 11,
        size: 130,
        turned: false,
        fighting: false,
        tagged: false,
    };
    let me = Entity::from_raw_u32(1).unwrap();
    let side = crate::iso::CELL * 64.0;
    let others = [
        other(1, 0.0, 7, 689),
        other(2, 400.0, 14, 537),
        other(3, 300.0, 7, 297),
        other(4, 250.0, 6, 520),
        other(5, 350.0, 14, 538),
        other(6, -2.5 * side, 2, 76),
    ];
    // Not itself, a friend of its side, a farm animal, nor one beyond the 3 × 3 sectors.
    let foe = nearest_foe(me, Vec3::new(10.0, 0.0, 10.0), &boss, &others).unwrap();
    assert_eq!(foe.entity, Entity::from_raw_u32(5).unwrap());
    assert_eq!(
        nearest_foe(me, Vec3::ZERO, &boss, &others[..1]).map(|o| o.entity),
        None
    );
}

#[test]
fn a_struck_member_raises_its_alarm_after_its_turn_in_one_strike_of_three_and_at_its_death() {
    // docs/re/ai.md, "Groups", "The strikes' alarms": the tail's alarm of a member that lives,
    // after its turn (`0x535A72`–`0x535C45`) and by a roll of three (`0x535DA6`–`0x535DD3`), so
    // that an idle member struck by the hero sends its fellows at the hero; and the death's
    // (`0x5337CE`), a dead raiser that struck nothing sending them at the hero.
    let mut app = App::new();
    app.edit_schedule(Update, |schedule| {
        schedule.set_build_settings(bevy::ecs::schedule::ScheduleBuildSettings {
            ambiguity_detection: bevy::ecs::schedule::LogLevel::Error,
            ..default()
        });
    });
    app.add_message::<crate::fight::Hit>()
        .add_message::<crate::fight::Struck>()
        .init_resource::<Minds>()
        .init_resource::<Alarmings>()
        .add_systems(Update, struck_answers());
    let hostile = |group| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(group),
            [70.0, 180.0],
            (567, 2),
        );
        mind.side = 2;
        mind
    };
    let wolf = app.world_mut().spawn(hostile(10)).id();
    let fellow = app.world_mut().spawn(hostile(10)).id();
    let hero = app.world_mut().spawn(Body::standing()).id();
    let hit = move |target| crate::fight::Hit {
        attacker: hero,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    };
    // The strike's event, then its resolution, which comes after it (`fight::resolve`).
    let strike = |app: &mut App, target, health| {
        app.world_mut().write_message(hit(target));
        app.update();
        app.world_mut().write_message(crate::fight::Struck {
            target,
            attacker: Some(hero),
            damage: 1,
            health,
            most: 100,
            shooter: None,
            through: None,
        });
        app.update();
    };
    let mut alarms = 0;
    for _ in 0..60 {
        strike(&mut app, wolf, 50);
        let sent = app.world().get::<Mind>(fellow).unwrap();
        if sent.fighting() {
            assert!(sent.foe().is_none());
            alarms += 1;
            app.world_mut().entity_mut(fellow).insert(hostile(10));
        }
    }
    // The struck wolf turned on the hero; its fellow came at the hero at about a strike in three.
    let struck = app.world().get::<Mind>(wolf).unwrap();
    assert!(struck.fighting() && struck.foe().is_none());
    assert!((10..=30).contains(&alarms), "{alarms}");
    // An idle member that dies sends its fellows at the hero, its fight lost.
    let dying = app.world_mut().spawn(hostile(11)).id();
    let other = app.world_mut().spawn(hostile(11)).id();
    strike(&mut app, dying, 0);
    let sent = app.world().get::<Mind>(other).unwrap();
    assert!(sent.fighting() && sent.foe().is_none());
    // A strike that its target ignores, its resolution never coming, is forgotten.
    app.world_mut().write_message(hit(wolf));
    for _ in 0..=ALARM_WAITS {
        app.update();
    }
    assert!(app.world().resource::<Alarmings>().0.is_empty());
}

#[test]
fn a_member_killed_in_its_strike_sends_its_fellows_at_its_target_else_at_the_hero() {
    // docs/re/ai.md, "Groups", "The strikes' alarms" (`0x5337CE`).
    let mut mind = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, true),
        Some(10),
        [70.0, 180.0],
        (567, 2),
    );
    let foe = Entity::from_raw_u32(7).unwrap();
    assert_eq!(death_alarm_foe(&mind, true), None);
    assert!(mind.send_at(foe));
    assert_eq!(death_alarm_foe(&mind, true), Some(foe));
    assert_eq!(death_alarm_foe(&mind, false), None);
}

/// The group's alarm of each struck creature of a group, raised at once by whom it fights, as
/// the death's and the tail's alarms raise it ([`raise_alarms`]).
fn alarm_at_once(mut hits: MessageReader<crate::fight::Hit>, mut members: Members) {
    let raised: Vec<Alarm> = hits
        .read()
        .filter_map(|hit| {
            let (_, mind) = members.creatures.get(hit.target).ok()?;
            Some(Alarm {
                struck: hit.target,
                group: mind.group?,
                fights: mind.fighting().then(|| mind.foe()),
                entry: hit_entry(hit, false),
            })
        })
        .collect();
    for alarm in raised {
        members.raise(alarm);
    }
}

#[test]
fn a_groups_alarm_leaves_a_follower_its_foe() {
    let mut app = App::new();
    app.add_message::<crate::fight::Hit>()
        .add_systems(Update, alarm_at_once);
    let hostile = |group| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(group),
            [70.0, 180.0],
            (567, 2),
        );
        mind.side = 2;
        mind
    };
    // A wolf of the group 10 that fights the hero, and its idle fellow.
    let mut wolf = hostile(10);
    assert!(wolf.hears_alarm(10, false));
    let wolf = app.world_mut().spawn(wolf).id();
    let fellow = app.world_mut().spawn(hostile(10)).id();
    // The elf archer that follows the hero, sent at another creature (#1638).
    let foe = app.world_mut().spawn_empty().id();
    let mut archer = Mind::new(
        Vec3::ZERO,
        minds::FOLLOWS,
        (false, true),
        None,
        [70.0, 180.0],
        (134, 12),
    );
    archer.side = 3;
    assert!(archer.send_at(foe));
    let archer = app.world_mut().spawn(archer).id();
    let hero = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(crate::fight::Hit {
        attacker: hero,
        target: wolf,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    // The fellow comes at the hero; the archer, of no group, keeps its foe.
    let fellow = app.world().get::<Mind>(fellow).unwrap();
    assert!(fellow.fighting() && fellow.foe().is_none());
    let archer = app.world().get::<Mind>(archer).unwrap();
    assert!(archer.fighting());
    assert_eq!(archer.foe(), Some(foe));
}

#[test]
fn a_ridden_horse_sends_its_groups_alarm_on_to_its_rider() {
    let mut app = App::new();
    app.add_message::<crate::fight::Hit>()
        .add_systems(Update, alarm_at_once);
    let mind = |group, (creature, class)| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            group,
            [70.0, 180.0],
            (creature, class),
        );
        mind.side = 5;
        mind
    };
    // A black horse of the group 10 and its rider, of none; a skeleton of the group that
    // fights a creature.
    let rider = app.world_mut().spawn(mind(None, (256, 5))).id();
    let horse = app
        .world_mut()
        .spawn((
            mind(Some(10), (261, 4)),
            crate::riding::Ridden::by(rider, None),
        ))
        .id();
    let foe = app.world_mut().spawn_empty().id();
    let mut skeleton = mind(Some(10), (32, 5));
    assert!(skeleton.send_at(foe));
    let skeleton = app.world_mut().spawn(skeleton).id();
    app.world_mut().write_message(crate::fight::Hit {
        attacker: foe,
        target: skeleton,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    // The event goes on to the rider, which fights the skeleton's foe; the horse fights not.
    let rider = app.world().get::<Mind>(rider).unwrap();
    assert!(rider.fighting());
    assert_eq!(rider.foe(), Some(foe));
    assert!(!app.world().get::<Mind>(horse).unwrap().fighting());
    // A horse of the group that the hero rides passes it nothing, whatever the hero would make
    // of it (docs/decisions/ai.md, "A ridden horse's alarm passes the player's hero by").
    let hero = app
        .world_mut()
        .spawn((crate::hero::Body::standing(), mind(None, (1, 5))))
        .id();
    app.world_mut()
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(hero, None));
    app.world_mut().write_message(crate::fight::Hit {
        attacker: foe,
        target: skeleton,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    assert!(!app.world().get::<Mind>(hero).unwrap().fighting());
}

/// A hostile archer of the group `group` at the origin, its shot at the hero 400 off along x
/// ordered, which stands after its shot.
fn shot_archer(group: Option<u32>, rng: &mut Rng) -> Mind {
    let mut archer = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, true),
        group,
        [70.0, 180.0],
        (567, 2),
    );
    archer.side = 2;
    archer.ranged = true;
    assert!(archer.send_at_hero());
    let sight = Pursuit {
        here: spot(Vec3::ZERO),
        hero: spot(Vec3::new(400.0, 0.0, 0.0)),
        walk: None,
        striking: false,
        health: Some((72, 72)),
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: 20,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let shot = archer.thinks.pursue(&sight, || true, rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(archer.after_shot());
    archer
}

#[test]
fn an_archer_dormant_after_its_shot_answers_its_groups_alarm() {
    // docs/re/fight.md, "The shots' chain": the alarm reaches each member in the AI's state 0,
    // whatever its action, an archer whose shot ended among them; one that the hero's look woke
    // has taken its target up already, in the state 8.
    let mut app = App::new();
    app.add_message::<crate::fight::Hit>()
        .add_systems(Update, alarm_at_once);
    let mut rng = Rng::of(50, 39, 10);
    let mind = |group| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            group,
            [70.0, 180.0],
            (567, 2),
        );
        mind.side = 2;
        mind
    };
    let mut shooter = |woken| {
        let archer = shot_archer(Some(10), &mut rng);
        let wait = crate::npcs::ShotEnded {
            woken,
            roused: false,
        };
        (archer, wait)
    };
    let dormant = app.world_mut().spawn(shooter(None)).id();
    let woken = app.world_mut().spawn(shooter(Some(0))).id();
    let foe = app.world_mut().spawn_empty().id();
    // A member that fights a creature, struck, and another that fights no one.
    let mut fights = mind(Some(10));
    assert!(fights.send_at(foe));
    let fights = app.world_mut().spawn(fights).id();
    let hit = |target| crate::fight::Hit {
        attacker: foe,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    };
    app.world_mut().write_message(hit(fights));
    app.update();
    // The dormant archer is sent at the foe, its wait over; the woken one keeps the hero.
    let world = app.world();
    let sent = world.get::<Mind>(dormant).unwrap();
    assert_eq!(sent.foe(), Some(foe));
    assert!(!sent.after_shot());
    assert!(world.get::<crate::npcs::ShotEnded>(dormant).is_none());
    assert!(world.get::<crate::npcs::ShotEnded>(woken).is_some());
    let kept = world.get::<Mind>(woken).unwrap();
    assert!(kept.foe().is_none() && kept.after_shot());
    // The alarm of a member that fights no one wakes a dormant archer as the hero's look does.
    let roused = app.world_mut().spawn(shooter(None)).id();
    let idle = app.world_mut().spawn(mind(Some(10))).id();
    app.world_mut().write_message(hit(idle));
    app.update();
    let wait = app.world().get::<crate::npcs::ShotEnded>(roused).unwrap();
    assert!(wait.roused && wait.dormant());
    assert!(app.world().get::<Mind>(roused).unwrap().after_shot());
}

#[test]
fn a_standing_members_alarm_wakes_its_groups_idle_members_alone() {
    // docs/re/ai.md, "The idle action" and "Groups": the alarm of a member that stands while a
    // fellow fights (`0x54EB19`) carries no target, and wakes the group's members in the AI's
    // state 0, an archer dormant after its shot among them.
    use bevy::ecs::system::RunSystemOnce;
    let mut rng = Rng::of(50, 39, 11);
    let mut world = World::new();
    let member = |group| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            group,
            [70.0, 180.0],
            (567, 2),
        );
        mind.side = 2;
        mind
    };
    let idle = world.spawn(member(Some(10))).id();
    let stranger = world.spawn(member(Some(11))).id();
    let mut fighter = member(Some(10));
    assert!(fighter.send_at_hero());
    let fighter = world.spawn(fighter).id();
    let dormant = world
        .spawn((
            shot_archer(Some(10), &mut rng),
            crate::npcs::ShotEnded::default(),
        ))
        .id();
    let taken_up = world
        .spawn((
            shot_archer(Some(10), &mut rng),
            crate::npcs::ShotEnded {
                woken: Some(0),
                roused: false,
            },
        ))
        .id();
    let heard = world
        .run_system_once(
            |mut commands: Commands,
             mut minds: Query<(Entity, &mut Mind)>,
             mut waits: Query<&mut crate::npcs::ShotEnded>| {
                let mut heard = Vec::new();
                for (entity, mut mind) in &mut minds {
                    let wait = waits.get_mut(entity).ok();
                    if woken_by_alarm(&mut commands, entity, &mut mind, wait, (10, false)) {
                        heard.push(entity);
                    }
                }
                heard
            },
        )
        .unwrap();
    let mut expected = vec![idle, dormant];
    expected.sort();
    let mut heard = heard;
    heard.sort();
    assert_eq!(heard, expected);
    // The idle one wakes, its sight to run; the dormant archer is roused as the hero's look
    // rouses it.
    assert!(world.get::<Mind>(idle).unwrap().awake());
    assert!(world.get::<Woken>(idle).is_some());
    let wait = world.get::<crate::npcs::ShotEnded>(dormant).unwrap();
    assert!(wait.roused && wait.dormant());
    // Neither one of another group, nor one that fights, nor one that took its target up again
    // after its shot (awake since its making, by `CreateNPC`).
    for deaf in [stranger, fighter, taken_up] {
        assert!(world.get::<Woken>(deaf).is_none(), "{deaf}");
    }
    for deaf in [stranger, fighter] {
        assert!(!world.get::<Mind>(deaf).unwrap().awake(), "{deaf}");
    }
    assert!(world.get::<Mind>(fighter).unwrap().fighting());
    assert!(
        !world
            .get::<crate::npcs::ShotEnded>(taken_up)
            .unwrap()
            .roused
    );
}

#[test]
fn an_archer_struck_after_its_shot_decides_at_its_next_update() {
    // docs/re/ai.md, "Foes among the creatures": the blow takes it from the AI's state 0 to its
    // fight's decision, whatever the hero's look.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, turn_on_attackers);
    let mut rng = Rng::of(50, 39, 10);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let archer = shot_archer(None, &mut rng);
    let archer = app
        .world_mut()
        .spawn((archer, crate::npcs::ShotEnded::default()))
        .id();
    app.world_mut().write_message(crate::fight::Hit {
        attacker: hero,
        target: archer,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    assert!(app.world().get::<crate::npcs::ShotEnded>(archer).is_none());
    let mind = app.world().get::<Mind>(archer).unwrap();
    assert!(mind.fighting() && !mind.after_shot() && mind.foe().is_none());
}

#[test]
fn an_archer_after_its_shot_takes_its_wake_and_not_the_looks_alone() {
    // docs/re/fight.md, "At range: the AI's state 8": the hero's look wakes it only through its
    // gate (`Mind::think`); a wake that finds the hero held ends its take-up, and one while its
    // shot still plays is lost, as is one while it fidgets (docs/re/ai.md, "Dormant and awake").
    let run = |woken: bool, held: bool, waits: bool, fidgets: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(open_field())
            .add_systems(Update, pursue);
        app.world_mut().resource_mut::<Nearest>().looked = true;
        let mut hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()));
        if held {
            hero.insert(crate::fight::Downed {
                left: 2.0,
                from: Vec3::X,
                thrown: 0.0,
            });
        }
        let mut rng = Rng::of(50, 39, 10);
        let mut archer = shot_archer(None, &mut rng);
        if woken {
            let senses = Senses {
                dt: 0.0,
                seen: true,
                here: spot(Vec3::ZERO),
                hero: spot(Vec3::new(400.0, 0.0, 0.0)),
                hero_moves: false,
                hero_held: false,
                looked_held: false,
                hero_idle: true,
                takes_on: true,
                walking: false,
                striking: false,
                hero_down: false,
                sliding: false,
                flight: false,
                hero_size: 20,
                foes: &[],
                listed: &[],
                own: 0.0,
                ranked: false,
                fellow_fights: false,
                followed: false,
                settled: Settled::default(),
            };
            archer
                .thinks
                .think(&senses, |_| true, || false, |_| true, &mut rng);
        }
        let layered = crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        };
        let mut spawned = app.world_mut().spawn((
            archer,
            Transform::from_translation(Vec3::new(-400.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            layered,
        ));
        if waits {
            spawned.insert(crate::npcs::ShotEnded::default());
        }
        if fidgets {
            spawned.insert(crate::npcs::ScriptClip::fidget(8));
        }
        let archer = spawned.id();
        app.update();
        let wait = app
            .world()
            .get::<crate::npcs::ShotEnded>(archer)
            .map(|wait| wait.woken);
        let mut mind = app.world_mut().get_mut::<Mind>(archer).unwrap();
        (wait, mind.woken_after_shot())
    };
    // The look alone wakes it not; its wake does, the hero free.
    assert_eq!(run(false, false, true, false), (Some(None), false));
    assert_eq!(run(true, false, true, false), (Some(Some(0)), false));
    // The hero held, its wake takes nothing up.
    assert_eq!(run(true, true, true, false), (Some(None), false));
    // A wake while its shot plays is taken and lost; so is one while it fidgets.
    assert!(!run(true, false, false, false).1);
    assert_eq!(run(true, false, true, true), (Some(None), false));
}

#[test]
fn a_townsperson_runs_700_from_a_hostile_within_800() {
    let mut rng = Rng::of(50, 39, 10);
    let here = Vec3::ZERO;
    let goblin = Vec3::new(500.0, 0.0, 0.0);
    let far = Vec3::new(900.0, 0.0, 0.0);
    assert_eq!(danger(here, &[far], &mut rng), None);
    for _ in 0..50 {
        let to = danger(here, &[far, goblin], &mut rng).unwrap();
        assert!((to.x + 700.0).abs() <= 100.0 && to.z.abs() <= 100.0, "{to}");
    }
}

/// Sector (0, 0) walkable but for a wall across it along the cells' row 10, with a door in it
/// at cell (10, 10), closed: its cell taken, as its trigger takes it.
fn walled() -> Heights {
    use opensacred_data::world::{Cell, SIDE, Sector};
    let cell = |ground| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let mut cells = vec![cell(0x40); SIDE * SIDE];
    for x in 0..SIDE {
        cells[10 * SIDE + x] = cell(0x41);
    }
    cells[10 * SIDE + 10] = cell(0x40);
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    heights.occupy((10, 10), None);
    heights
}

/// The centre of cell `(x, y)` on the ground.
fn at_cell(x: f32, y: f32) -> Vec3 {
    crate::iso::ground(x + 0.5, y + 0.5)
}

#[test]
fn a_creature_walks_to_the_side_of_the_door_it_stands_on() {
    let mut heights = walled();
    let door = at_cell(10.0, 10.0);
    // Before the door on either side, the cell beside it on that side, the nearest.
    let cell = |p: Vec3| paths::cell_of(p.x, p.z);
    let near = beside(door, at_cell(10.0, 4.0), None, &heights);
    assert_eq!(cell(near), (10, 9));
    assert_eq!(
        cell(beside(door, at_cell(14.0, 17.0), None, &heights)),
        (11, 11)
    );
    // On a level with no cell beside the door that may be walked on, the door itself.
    let inside = Some((0, 0, 1));
    assert_eq!(beside(door, at_cell(10.0, 4.0), inside, &heights), door);
    // The closed door cuts the way through the wall; open, it leads through it.
    let other_side = spot(at_cell(10.0, 15.0));
    assert!(!way_to(at_cell(10.0, 4.0), None, other_side, &heights));
    assert!(way_to(
        at_cell(30.0, 4.0),
        None,
        spot(at_cell(2.0, 8.0)),
        &heights
    ));
    // A target beyond the window is brought nearer along the line: on this side it is
    // reached, beyond the wall not.
    let far_side = spot(at_cell(10.0, 62.0));
    let far_along = spot(at_cell(60.0, 4.0));
    assert!(way_to(at_cell(1.0, 4.0), None, far_along, &heights));
    assert!(!way_to(at_cell(10.0, 4.0), None, far_side, &heights));
    heights.free((10, 10), None);
    assert!(way_to(at_cell(10.0, 4.0), None, other_side, &heights));
    assert!(way_to(at_cell(10.0, 4.0), None, far_side, &heights));
}

#[test]
fn a_rider_goes_for_a_gate_alone_and_gets_off_before_another_door() {
    // The 19 gates, palisades, fences and cages (#2293).
    let gates = (5600..5800)
        .filter(|&kind| opensacred_rules::minds::rides_through(kind))
        .count();
    assert_eq!(gates, 19);
    let heights = walled();
    let mut world = World::new();
    let way = InTheWay::of(0, 0, None);
    let mind = || Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (256, 5));
    let mut go = |rides: bool, kind: u32| {
        let rider = world.spawn_empty().id();
        let door = world.spawn_empty().id();
        let mut mind = mind();
        let mut commands = world.commands();
        go_for_door(
            &mut commands,
            (rider, at_cell(14.0, 17.0), &way, rides),
            &mut mind,
            (door, at_cell(10.0, 10.0), None, kind),
            &heights,
        );
        world.flush();
        (
            world.get::<crate::npcs::GetsOff>(rider).is_some(),
            world.get::<Walk>(rider).is_some(),
            mind.opening == Some(door),
        )
    };
    // A rider before a house's door gets off its horse and goes for it not yet.
    assert_eq!(go(true, 5650), (true, false, false));
    // Before a palisade's gate it rides on to it, as one on foot before any door.
    assert_eq!(go(true, 5740), (false, true, true));
    assert_eq!(go(false, 5650), (false, true, true));
}

#[test]
fn a_creature_goes_for_the_doors_point_on_its_side() {
    let heights = walled();
    let door = at_cell(10.0, 10.0);
    let cell = |p: Vec3| paths::cell_of(p.x, p.z);
    // The door of the wall along x at y = 10, its floor's side up the grid's −y (a door of
    // 28°), a creature on the floor taking the inner point and one on the ground the outer.
    let points = DoorPoints::of((10, 10), (1.0, 0.0), |cell, on_floor| {
        on_floor == (cell.1 < 10) && cell.1 != 10
    });
    let inside = Some((0, 0, 1));
    let on_floor = door_point(Some(points), door, at_cell(10.0, 4.0), inside, &heights);
    assert_eq!(cell(on_floor), (10, 9));
    let outside = door_point(Some(points), door, at_cell(14.0, 17.0), None, &heights);
    assert_eq!(cell(outside), (10, 11));
    // Without points, the cell beside the door on its side.
    let beside = door_point(None, door, at_cell(14.0, 17.0), None, &heights);
    assert_eq!(cell(beside), (11, 11));
}

#[test]
fn a_townsperson_takes_its_own_sectors_door_within_300_else_the_nearest_unbarred_about_it() {
    let side = crate::iso::CELL * 64.0;
    let at = |x: f32| Vec3::new(x, 0.0, side / 2.0);
    // By the east edge of its sector: a door of its own 280 west, one of the next sector 150
    // east, and one three sectors east, out of the 3 × 3.
    let here = at(side - 100.0);
    let mut world = World::new();
    let [own, next, far] = [(); 3].map(|_| world.spawn_empty().id());
    let taken = |doors: &[(Entity, Vec3, Option<DoorPoints>)], barred: &dyn Fn(Entity) -> bool| {
        nearest_door(here, doors, barred).map(|(door, ..)| door)
    };
    let none = |_| false;
    let doors = [
        (own, at(side - 380.0), None),
        (next, at(side + 50.0), None),
        (far, at(3.0 * side + 10.0), None),
    ];
    assert_eq!(taken(&doors, &none), Some(own));
    // Its own 320 off, the nearest of the 3 × 3; its own barred, the next.
    let farther = [(own, at(side - 420.0), None), doors[1]];
    assert_eq!(taken(&farther, &none), Some(next));
    assert_eq!(taken(&doors, &|door| door == own), Some(next));
    // None within the 3 × 3.
    assert_eq!(taken(&doors[2..], &none), None);
}

#[test]
fn a_townsperson_runs_its_ways_in_danger_before_the_daemon() {
    let mind = minds::Mind::new(
        Spot::default(),
        0x8,
        (true, true),
        None,
        [70.0, 180.0],
        (640, 3),
    );
    assert!(townsfolk_walk(Vec3::X, None, &mind, true).runs());
    assert!(!townsfolk_walk(Vec3::X, None, &mind, false).runs());
}

#[test]
fn a_follower_takes_its_partners_gait_and_steps_off_to_a_point_in_a_straight_line() {
    // docs/re/ai.md, "Partners", "The gait": after a walking partner or the hero at its gait,
    // after a standing creature at a walk, and off a partner at its gait kept standing.
    let mind = Mind::new(Vec3::ZERO, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    let walking = Walk::run(Vec3::X, None, 180.0);
    let runner = Partner::creature(
        (Vec3::ZERO, None),
        &mind,
        Some(&walking),
        (false, false, 0, false, false, false),
        0,
    );
    assert!(runner.runs && runner.run_after());
    let walker = Partner::creature(
        (Vec3::ZERO, None),
        &mind,
        Some(&Walk::to(Vec3::X, None, 70.0)),
        (true, false, 0, false, false, false),
        0,
    );
    assert!(!walker.runs && !walker.run_after());
    let stood = Partner::creature(
        (Vec3::ZERO, None),
        &mind,
        None,
        (true, false, 0, false, false, false),
        0,
    );
    assert!(stood.runs && !stood.run_after());
    assert!(Partner::hero(Vec3::ZERO, None, true, false).run_after());
    assert!(!Partner::hero(Vec3::ZERO, None, false, false).run_after());
    // Its step-off's point in a straight line on the ground, none beyond it.
    let heights = open_field();
    let here = at_cell(30.0, 20.0);
    assert!(reaches(
        here,
        None,
        spot(at_cell(40.0, 20.0)),
        &heights,
        None
    ));
    assert!(!reaches(
        here,
        None,
        spot(at_cell(-40.0, 20.0)),
        &heights,
        None,
    ));
}

#[test]
fn a_walk_after_a_partner_beyond_270_is_re_aimed_at_it_to_stop_within_200_but_a_step_off() {
    use bevy::ecs::system::RunSystemOnce;
    // docs/re/ai.md, "Partners", "The walk", "The gait" (#5659, #5661).
    let mut world = World::new();
    world.init_resource::<Nearest>();
    let mind = || Mind::new(Vec3::ZERO, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    let hero_at = Vec3::new(0.0, 0.0, 900.0);
    let hero = world
        .spawn((Body::standing(), Transform::from_translation(hero_at)))
        .id();
    let upper: Level = Some((0, 0, 1));
    let far = Vec3::new(600.0, 0.0, 0.0);
    let near = Vec3::new(-270.4, 0.0, 0.0);
    let partner = world
        .spawn((
            mind(),
            Transform::from_translation(far),
            InTheWay::of(0, 0, upper),
        ))
        .id();
    let close = world
        .spawn((
            mind(),
            Transform::from_translation(near),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let walk = || Walk::to(Vec3::X * 100.0, None, 70.0);
    let mut follower = |partner: Entity, walk: Walk| {
        let mut mind = mind();
        mind.partner = Some(partner);
        world.spawn((mind, Transform::default(), walk)).id()
    };
    let walking = follower(partner, walk());
    let stepping_off = follower(partner, walk().stepping_off());
    let within = follower(close, walk());
    let after_hero = follower(hero, walk());
    // The hero's nearest hostile below 300 from her.
    let hostile = world.spawn_empty().id();
    let mut nearest = world.resource_mut::<Nearest>();
    nearest.hostiles = vec![hostile];
    nearest.distance = 299.0;
    world.run_system_once(reaim).unwrap();
    let moment = crate::doings::Moment::default();
    let saved = |walk: &Walk| crate::doings::Saves::saved(walk, &moment);
    let walk_of = |world: &World, entity| world.get::<Walk>(entity).and_then(saved);
    let aimed = |at: Vec3, onto: Level| {
        saved(
            &Walk::to(at, None, 70.0)
                .onto(onto)
                .within(minds::FOLLOWER_STOPS),
        )
    };
    assert_eq!(walk_of(&world, walking), aimed(far, upper));
    assert_eq!(walk_of(&world, stepping_off), saved(&walk().stepping_off()));
    // A partner 270 off, rounded, is not re-aimed at; nor the hero while the hostile is near.
    assert_eq!(walk_of(&world, within), saved(&walk()));
    assert_eq!(walk_of(&world, after_hero), saved(&walk()));
    world.resource_mut::<Nearest>().distance = 300.0;
    world.run_system_once(reaim).unwrap();
    assert_eq!(walk_of(&world, after_hero), aimed(hero_at, None));
    // Once `close` starts running, at `within`'s next walk search `within` switches to a run
    // (`0x4F6073`–`0x4F61D9`, #5659).
    world
        .entity_mut(close)
        .insert(Walk::run(Vec3::X * 500.0, None, 180.0));
    world.get_mut::<Walk>(within).unwrap().mark_searched();
    world.run_system_once(reaim).unwrap();
    assert!(world.get::<Walk>(within).unwrap().runs());
}

#[test]
fn a_creature_keeps_the_gait_of_its_last_walk_standing() {
    let mut app = App::new();
    app.add_systems(Update, gaits);
    let mind = || Mind::new(Vec3::ZERO, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    let creature = app
        .world_mut()
        .spawn((mind(), Walk::run(Vec3::X, None, 180.0)))
        .id();
    app.update();
    assert!(app.world().get::<Ran>(creature).is_some());
    app.world_mut().entity_mut(creature).remove::<Walk>();
    app.update();
    assert!(app.world().get::<Ran>(creature).is_some());
    app.world_mut()
        .entity_mut(creature)
        .insert(Walk::to(Vec3::X, None, 70.0));
    app.update();
    assert!(app.world().get::<Ran>(creature).is_none());
}

#[test]
fn a_meeting_turns_back_an_idle_partner_and_ends_at_one_that_trades_or_plays_a_clip_once() {
    // docs/re/ai.md, "Partners", "The meeting".
    let mut world = World::new();
    let (follower, partner) = (world.spawn_empty().id(), world.spawn_empty().id());
    let rng = (0..)
        .map(|seed| Rng::of(3, 4, seed))
        .find(|rng| rng.clone().below(2) == 0)
        .unwrap();
    let standing = Partner::hero(Vec3::X * 150.0, None, false, false);
    let standing = Partner {
        player: false,
        ..standing
    };
    let meet = |creature: u32, dialogue: bool, seen: Partner| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x8,
            (true, true),
            None,
            [70.0, 180.0],
            (creature, 3),
        );
        mind.dialogue = dialogue;
        mind.partner = Some(partner);
        let (mut turns, mut doings, mut stops) = (Vec::new(), Vec::new(), Vec::new());
        let talk = meets(
            (follower, Vec3::ZERO),
            (partner, &seen),
            (&mut mind, false),
            &mut rng.clone(),
            (&mut turns, &mut doings, &mut stops),
        );
        assert!(mind.partner.is_none() && mind.last == Some(partner));
        (talk, turns, doings, stops)
    };
    // An idle partner standing in the AI's state 0 is turned back alone, and listens.
    let (talk, turns, doings, stops) = meet(640, false, standing);
    assert_eq!(talk, Talk::Talks);
    assert_eq!(turns, [(follower, standing.at), (partner, Vec3::ZERO)]);
    assert_eq!(doings, [(partner, activity::LISTENS)]);
    assert!(stops.is_empty());
    // One walking, on its own way in the AI's state 2, or fighting is stopped too (#5659).
    for moving in [
        Partner {
            walks: true,
            ..standing
        },
        Partner {
            active: true,
            ..standing
        },
        Partner {
            fights: true,
            ..standing
        },
    ] {
        assert_eq!(meet(640, false, moving).3, [partner]);
    }
    // A deaf or riding partner is neither turned nor stopped, and listens (#5663).
    for spared in [
        Partner {
            deaf: true,
            walks: true,
            ..standing
        },
        Partner {
            riding: true,
            walks: true,
            ..standing
        },
    ] {
        let (talk, turns, doings, stops) = meet(640, false, spared);
        assert_eq!(talk, Talk::Talks);
        assert_eq!(turns, [(follower, standing.at)]);
        assert!(doings == [(partner, activity::LISTENS)] && stops.is_empty());
    }
    // Horse trader bit `0x4000000` alone does not end a meeting, whereas `0x7000` does (#5663).
    let plain_mind = Mind::new(Vec3::ZERO, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    let horse_trader = Partner::creature(
        (standing.at, None),
        &plain_mind,
        None,
        (
            false,
            false,
            opensacred_rules::quests::TRADER,
            false,
            false,
            false,
        ),
        4,
    );
    assert!(!horse_trader.trades);
    assert_eq!(meet(640, false, horse_trader).0, Talk::Talks);
    let smith = Partner::creature(
        (standing.at, None),
        &plain_mind,
        None,
        (
            false,
            false,
            opensacred_rules::quests::SMITH,
            false,
            false,
            false,
        ),
        0x20,
    );
    assert!(smith.trades);
    assert_eq!(meet(640, false, smith).0, Talk::Silent);
    // A follower with a dialogue of its own passes only a partner whose icon is > 50 unsigned
    // (including negative `-1`; `0x4FC588`–`0x4FC5A6`, #5658).
    for blocked in [0, 4, 13, 50] {
        let (talk, turns, doings, stops) = meet(
            640,
            true,
            Partner {
                talk_icon: blocked,
                ..standing
            },
        );
        assert_eq!(talk, Talk::Silent);
        assert_eq!(turns, [(follower, standing.at)]);
        assert!(doings.is_empty() && stops.is_empty());
    }
    for allowed in [51, 126, 1062, -1] {
        let (talk, turns, ..) = meet(
            640,
            true,
            Partner {
                talk_icon: allowed,
                ..standing
            },
        );
        assert_eq!(talk, Talk::Talks);
        assert_eq!(turns, [(follower, standing.at), (partner, Vec3::ZERO)]);
    }
    // One that trades or plays a clip once ends the meeting at the follower's turn.
    for busy in [
        Partner {
            trades: true,
            ..standing
        },
        Partner {
            once: true,
            walks: true,
            ..standing
        },
    ] {
        let (talk, turns, doings, stops) = meet(640, false, busy);
        assert_eq!(talk, Talk::Silent);
        assert_eq!(turns, [(follower, standing.at)]);
        assert!(doings.is_empty() && stops.is_empty());
    }
    // A child forgets its partner and turns to none.
    let (talk, turns, ..) = meet(229, false, standing);
    assert!(talk == Talk::Silent && turns.is_empty());
}

#[test]
fn a_creature_goes_for_a_marked_closed_door_of_its_own_sector() {
    let mut world = World::new();
    let (ours, theirs, open) = (
        world.spawn_empty().id(),
        world.spawn_empty().id(),
        world.spawn_empty().id(),
    );
    let door = |door, at: Vec3, open| DoorSeen {
        door: (door, at, None, 5650),
        at: spot(at),
        layer: 0,
        open,
        barred: false,
        marked: true,
    };
    let here = at_cell(10.0, 20.0);
    // A nearer door beyond the sector's edge, at 64 cells, is not its own; an open one it
    // passes by.
    let doors = [
        door(ours, at_cell(30.0, 20.0), false),
        door(theirs, at_cell(64.0, 20.0), false),
        door(open, at_cell(12.0, 20.0), true),
    ];
    assert_eq!(
        door_in_way(here, 0, &doors).map(|(door, ..)| door),
        Some(ours)
    );
    assert_eq!(
        door_in_way(at_cell(70.0, 20.0), 0, &doors).map(|(door, ..)| door),
        Some(theirs)
    );
    assert_eq!(door_in_way(here, 0, &doors[1..]), None);
}

#[test]
fn a_saved_mind_keeps_its_foe_and_door_by_their_names_and_its_deadline_by_the_clock() {
    use crate::doings::{Moment, Saves};
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let wolf = saved.world_mut().spawn(Named(Id::Born(3))).id();
    let door = saved.world_mut().spawn(Named(Id::Placed(80))).id();
    let nameless = saved.world_mut().spawn_empty().id();
    let mut mind = Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    mind.foe = Some(wolf);
    mind.entering = Some((door, Vec3::X, Vec3::Y));
    mind.last = Some(nameless);
    mind.chains = true;
    let mut refs = Refs::default();
    let kept = mapped(
        mind.saved(&Moment { now: 50.0 }).unwrap(),
        &mut Saving {
            world: saved.world(),
            refs: &mut refs,
        },
    );
    let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
    let (refs, kept): (Refs, SavedMind) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..6).map(|_| ()));
    let door = loaded.world_mut().spawn(Named(Id::Placed(80))).id();
    let wolf = loaded.world_mut().spawn(Named(Id::Born(3))).id();
    let kept = mapped(
        kept,
        &mut Loading {
            refs: &refs,
            names: loaded.world().resource::<Names>(),
            lost: 0,
        },
    );
    let back = Mind::again(kept, &Moment { now: 5.0 }).unwrap();
    assert_eq!(back.foe, Some(wolf));
    assert_eq!(back.entering, Some((door, Vec3::X, Vec3::Y)));
    assert_eq!(back.last, None);
    assert!(back.chains);
    // Its deadline of the real clock 45 s earlier, the load 45 s before the save's time.
    let mut thinks = mind.thinks.clone();
    thinks.rebase(-45.0);
    assert_eq!(back.thinks, thinks);
}

#[test]
fn a_mind_keeps_its_home_on_the_ground() {
    let home = Vec3::new(1000.0, 50.0, -300.0);
    let mind = Mind::new(home, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    assert_eq!(mind.home, Spot::new(1000.0, -300.0));
    assert_eq!(point(mind.home, home.y), home);
}

#[test]
fn the_leash_holds_a_creature_fighting_the_heros_follower_and_no_archer() {
    // docs/re/fight.md, "The leash": a target that a player controls holds it as a player does;
    // the AI's state 8 asks no leash (#4377).
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue);
    let hero = app
        .world_mut()
        .spawn((Transform::default(), Body::standing()))
        .id();
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let stranger = app.world_mut().spawn_empty().id();
    // A follower 20 cells beyond the creature, the hero's or another's.
    let follower = |app: &mut App, master: Entity| {
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        mind.flags = minds::FOLLOWS;
        mind.side = crate::followers::HIRED_SIDE;
        app.world_mut()
            .spawn((
                mind,
                Transform::from_translation(at_cell(120.0, 5.0)),
                InTheWay::of(0, 0, None),
                layered,
                crate::followers::Follower::of(master),
            ))
            .id()
    };
    // A goblin at its full health 95 cells, some 5,100, from its home in another sector,
    // fighting it.
    let fighter = |app: &mut App, foe: Entity, ranged: bool| {
        let mut mind = Mind::new(
            at_cell(5.0, 5.0),
            0x1,
            (false, true),
            None,
            [70.0, 180.0],
            (76, 2),
        );
        mind.side = 2;
        mind.ranged = ranged;
        assert!(mind.send_at(foe));
        app.world_mut()
            .spawn((
                mind,
                Transform::from_translation(at_cell(100.0, 5.0)),
                InTheWay::of(0, 0, None),
                layered,
                crate::fight::Health {
                    current: 42,
                    most: 42,
                    level: 1,
                },
            ))
            .id()
    };
    let led = follower(&mut app, hero);
    let others = follower(&mut app, stranger);
    let melee = fighter(&mut app, led, false);
    let archer = fighter(&mut app, led, true);
    let elsewhere = fighter(&mut app, others, false);
    for _ in 0..4 {
        app.update();
    }
    let fighting = |entity| app.world().get::<Mind>(entity).unwrap().fighting();
    // Leashed, it walks home.
    assert!(!fighting(melee));
    let walk = app.world().get::<Walk>(melee).unwrap();
    assert!(walk.target().distance(at_cell(5.0, 5.0)) < 1.0);
    assert!(fighting(archer));
    assert!(fighting(elsewhere));
}

#[test]
fn a_creatures_locked_spell_reads_its_targets_effects_as_the_heros() {
    // docs/re/arts.md, "The spells' lock and their objects' tables": the launch test refuses a
    // creature's spell while its target holds an effect keyed by it, its caster for the launch
    // types 0 and 5 or a cast on itself (`0x51DA76`, #5603).
    let keyed = |art| {
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect {
                art,
                ..opensacred_rules::fight::Effect::new(0x22, 1.0)
            },
            10.0,
        );
        effects
    };
    let aura = opensacred_rules::casts::SPRINTERS_AURA;
    let (locked, free, aura_held, unlocked) = (
        keyed(25),
        crate::effects::Effects::default(),
        keyed(u32::from(aura)),
        keyed(13),
    );
    let (caster, aimed) = (
        Entity::from_raw_u32(1).unwrap(),
        Entity::from_raw_u32(2).unwrap(),
    );
    let refused = |spell, launch, own, (at, target)| {
        cast_locked((spell, Some(launch)), (caster, Some(own)), (at, target))
    };
    assert!(refused(25, 1, &free, (aimed, Some(&locked))));
    assert!(!refused(25, 1, &locked, (aimed, Some(&free))));
    assert!(!refused(25, 1, &locked, (aimed, None)));
    assert!(refused(25, 5, &locked, (aimed, Some(&free))));
    assert!(refused(25, 0, &locked, (aimed, Some(&free))));
    assert!(refused(25, 1, &locked, (caster, Some(&locked))));
    assert!(!refused(13, 0, &unlocked, (aimed, None)));
    // The terror sprinter mage's aura, of the launch type 1, by its caster's key alone.
    assert!(refused(aura, 1, &aura_held, (aimed, Some(&free))));
    assert!(!refused(aura, 1, &free, (aimed, Some(&aura_held))));
    // A spell no table names is locked on its caster.
    assert!(cast_locked(
        (25, None),
        (caster, Some(&locked)),
        (aimed, Some(&free))
    ));
}

#[test]
fn a_boss_minimummy_whose_blink_is_refused_strikes_hand_to_hand() {
    // docs/re/ai.md, "The other marks" (`0x20D`): a blink whose point it may not stand on answers
    // as no special does, so that its melee strikes; one that moves it leaves its fight (#5540).
    let blinks = |heights: Heights| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(heights)
            .add_systems(Update, pursue);
        let at = at_cell(10.0, 5.0);
        app.world_mut()
            .spawn((Transform::from_translation(at), Body::standing()));
        // A boss minimummy fighting the hero, within the reach of the two.
        let mut mind = Mind::new(at, 0x1, (false, true), None, [70.0, 180.0], (192, 2));
        mind.side = 2;
        assert!(mind.send_at_hero());
        let reach = minds::reach_f32(mind.thinks.size(), minds::SIZE);
        let here = at + Vec3::new(reach - 1.0, 0.0, 0.0);
        let mummy = app
            .world_mut()
            .spawn((
                mind,
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
                crate::buildings::Layered {
                    building: None,
                    layer: 0,
                    open: false,
                },
                crate::fight::Ranked(crate::fight::Rank::Boss),
                crate::fight::Health {
                    current: 42,
                    most: 42,
                    level: 1,
                },
            ))
            .id();
        app.update();
        let world = app.world();
        let moved = world
            .get::<Transform>(mummy)
            .unwrap()
            .translation
            .distance(here)
            > 1.0;
        let fighting = world.get::<Mind>(mummy).unwrap().fighting();
        (moved, fighting, world.get::<Strikes>(mummy).is_some())
    };
    // On a field it blinks away, out of its fight, striking nothing.
    assert_eq!(blinks(open_field()), (true, false, false));
    // Where no ground is loaded, its blink refused, it strikes in its fight.
    assert_eq!(blinks(Heights::default()), (false, true, true));
}

#[test]
fn a_larva_the_hero_attacks_with_nowhere_to_hide_strikes_hand_to_hand() {
    // docs/re/ai.md, "The hornets and the larvae" (`0x215`): a larva the hero attacks within
    // twice its reach hides, and finding no point out of his straight line on an open field, its
    // melee decides at once, so that it strikes rather than stand (#5583).
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue);
    let at = at_cell(10.0, 5.0);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(at), Body::standing()))
        .id();
    // An insect larva fighting the hero, within the reach of the two.
    let mut mind = Mind::new(at, 0x1, (false, true), None, [70.0, 180.0], (191, 2));
    mind.side = 2;
    assert!(mind.send_at_hero());
    let reach = minds::reach_f32(mind.thinks.size(), minds::SIZE);
    let here = at + Vec3::new(reach - 1.0, 0.0, 0.0);
    let larva = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 30,
                most: 30,
                level: 1,
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::attack::Attack::ordered(larva));
    let strikes = (0..40).any(|_| {
        app.update();
        let world = app.world();
        assert!(world.get::<Walk>(larva).is_none(), "the larva hid");
        world.get::<Strikes>(larva).is_some()
    });
    assert!(strikes, "the larva never struck");
}

/// The sectors (0, 0) and (1, 0), walkable all over.
pub(crate) fn open_field() -> Heights {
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
    for x in 0..2 {
        heights.add(&Sector {
            x,
            y: 0,
            id: x,
            liquids: [0; 2],
            cells: vec![cell.clone(); SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
    }
    heights
}

#[test]
fn a_refused_cast_or_art_stops_its_maker_and_leaves_its_fight() {
    // docs/re/fight.md, "Across a building's levels" (#4381): its walk taken off, out of its fight
    // with its foe.
    let mut world = World::new();
    let foe = world.spawn_empty().id();
    for cast in [true, false] {
        let maker = world.spawn(Walk::to(Vec3::X * 100.0, None, 70.0)).id();
        let mut mind = Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        assert!(mind.send_at(foe));
        let mut queue = bevy::ecs::world::CommandQueue::default();
        refused(
            &mut Commands::new(&mut queue, &world),
            maker,
            &mut mind,
            cast,
        );
        queue.apply(&mut world);
        assert!(world.get::<Walk>(maker).is_none());
        assert!(!mind.fighting() && mind.foe().is_none());
    }
}

#[test]
fn a_dashs_strike_plays_its_targets_hit_clip_before_its_knock_holds_it() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Struck>()
        .add_message::<crate::fight::SetBlow>()
        .add_systems(Update, (crate::hit_clips::ask, dash_knocks).chain())
        .add_observer(crate::making::held);
    let dasher = app.world_mut().spawn_empty().id();
    let dashed = |app: &mut App, class| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        );
        mind.thinks.class = class;
        let knock = crate::making::Knocked {
            by: dasher,
            left: minds::DASH_KNOCKBACK,
            held: 0.0,
            throw: None,
            unheld: false,
        };
        let target = app.world_mut().spawn((mind, DashKnock(knock))).id();
        app.world_mut().write_message(crate::fight::Struck {
            target,
            attacker: None,
            damage: 5,
            health: 0,
            most: 100,
            shooter: None,
            through: None,
        });
        app.update();
        let world = app.world();
        let asked = world.get::<crate::hit_clips::HitClipAsked>(target);
        assert!(world.get::<DashKnock>(target).is_none());
        assert!(world.get::<crate::making::Knocked>(target).is_some());
        assert!(world.get::<Mind>(target).unwrap().held());
        asked.map(|asked| (asked.weight, asked.layers))
    };
    // A goblin warrior plays the strike's clip at 0.25 alone, the knock playing none; one of the
    // heroes' class at 0.1.
    assert_eq!(
        dashed(&mut app, 0),
        Some((opensacred_rules::arts::HIT_CLIP_WEIGHT, 1))
    );
    assert_eq!(
        dashed(&mut app, opensacred_rules::minds::HEROES_CLASS),
        Some((opensacred_rules::arts::HEROES_HIT_CLIP_WEIGHT, 1))
    );
}

#[test]
fn an_enter_groups_step_sends_its_held_member_and_moves_its_confused_ones_home_alone() {
    // docs/re/ai.md, "The idle action": every member is sent the event 4 (`0x54F2AE`–`0x54F725`),
    // which a held one takes for its hold's end, and a confused one is sent nothing, its home
    // moved (`0x54F436`).
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<FightRules>()
        .init_resource::<crate::fight::Experience>()
        .init_resource::<crate::frame::WorldTick>()
        .insert_resource(open_field())
        .add_systems(Update, think);
    app.world_mut().resource_mut::<Nearest>().looked = true;
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    app.world_mut().spawn((
        Transform::from_translation(at_cell(10.5, 10.5)),
        Body::standing(),
    ));
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let mut member = |x: f32, mind: &dyn Fn(&mut Mind)| {
        let at = at_cell(x, 50.5);
        let mut thief = Mind::new(at, 0x1, (true, false), Some(9), [70.0, 180.0], (307, 14));
        mind(&mut thief);
        app.world_mut()
            .spawn((
                thief,
                Transform::from_translation(at),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id()
    };
    let stepper = member(20.5, &|_| {});
    let held = member(22.5, &|mind| mind.knocked(600.0));
    let confused = member(24.5, &|mind| mind.confused = true);
    let home = app.world().get::<Mind>(confused).unwrap().home;
    for _ in 0..200 {
        app.update();
        if app.world().get::<Walk>(stepper).is_some() {
            break;
        }
    }
    let world = app.world();
    assert!(world.get::<Walk>(stepper).is_some(), "no step");
    assert!(world.get::<Walk>(held).is_some());
    assert!(world.get::<Walk>(confused).is_none());
    assert_ne!(world.get::<Mind>(confused).unwrap().home, home);
}

#[test]
fn the_heros_hired_follower_stops_an_idle_goblins_look_among_the_fighters() {
    // docs/re/ai.md, "Foes among the creatures": the scan of the hero's list of followers
    // (`0x543278`–`0x543387`) comes before the look's roll, which it spares.
    let takes_the_fighter = |hired: bool, seed: usize| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .insert_resource(Minds {
                rng: crate::seed::dice(seed),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<FightRules>()
            .init_resource::<crate::fight::Experience>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(open_field())
            .add_systems(Update, think);
        app.world_mut().resource_mut::<Nearest>().looked = true;
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(at_cell(10.5, 10.5)),
                Body::standing(),
            ))
            .id();
        let layered = crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        };
        let mut spawn = |at: Vec3, mind: Mind| {
            app.world_mut()
                .spawn((
                    mind,
                    Transform::from_translation(at),
                    InTheWay::of(0, 0, None),
                    layered,
                ))
                .id()
        };
        // A goblin, and a soldier of the side 7 fighting nearer it than the hero.
        let goblin = Mind::new(
            at_cell(14.5, 10.5),
            0x1,
            (true, false),
            None,
            [70.0, 180.0],
            (76, 2),
        );
        let goblin = spawn(at_cell(14.5, 10.5), goblin);
        let mut soldier = Mind::new(
            at_cell(13.5, 10.5),
            0x4000,
            (false, true),
            None,
            [70.0, 180.0],
            (689, 14),
        );
        soldier.side = 7;
        assert!(soldier.send_at(goblin));
        let soldier = spawn(at_cell(13.5, 10.5), soldier);
        if hired {
            // The hero's hired follower, far off.
            let mut follower = Mind::new(
                at_cell(40.5, 40.5),
                0,
                (false, false),
                None,
                [70.0, 180.0],
                (76, 2),
            );
            follower.flags = minds::FOLLOWS;
            follower.side = crate::followers::HIRED_SIDE;
            let follower = spawn(at_cell(40.5, 40.5), follower);
            app.world_mut()
                .entity_mut(follower)
                .insert(crate::followers::Follower::of(hero));
        }
        for _ in 0..40 {
            app.update();
            let mind = app.world().get::<Mind>(goblin).unwrap();
            if mind.fighting() {
                return mind.foe() == Some(soldier);
            }
        }
        panic!("the goblin took no target");
    };
    assert!((0..20).any(|seed| takes_the_fighter(false, seed)));
    assert!(!(0..20).any(|seed| takes_the_fighter(true, seed)));
}

#[test]
fn a_confused_creature_takes_the_hero_for_its_target_and_strikes_it_not() {
    // docs/re/ai.md, "Foes among the creatures" (#5454): the effect 13's bit leaves its choice as
    // it is, the hero's look taking it into its fight, and its melee stops it at each decision.
    let run = |confused: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<FightRules>()
            .init_resource::<crate::fight::Experience>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(open_field())
            .add_systems(Update, (think, pursue).chain());
        app.world_mut().resource_mut::<Nearest>().looked = true;
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.world_mut().spawn((
            Transform::from_translation(at_cell(10.5, 10.5)),
            Body::standing(),
        ));
        let mut mind = Mind::new(
            at_cell(13.5, 10.5),
            0x1,
            (true, false),
            None,
            [70.0, 180.0],
            (76, 2),
        );
        mind.confused = confused;
        let mut effects = crate::effects::Effects::default();
        if confused {
            effects.add(
                opensacred_rules::fight::Effect::new(opensacred_rules::arts::DOMINATED, 0.0),
                10.0,
            );
        }
        let layered = crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        };
        let goblin = app
            .world_mut()
            .spawn((
                mind,
                effects,
                Transform::from_translation(at_cell(13.5, 10.5)),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id();
        let mut fought = false;
        let mut walked = false;
        for _ in 0..40 {
            app.update();
            let world = app.world();
            fought |= world
                .get::<Mind>(goblin)
                .is_some_and(|mind| mind.fighting());
            walked |= world.get::<Walk>(goblin).is_some();
        }
        (fought, walked)
    };
    // Plain, it comes at the hero; confused, it takes the hero for its target and stands.
    assert_eq!(run(false), (true, true));
    assert_eq!(run(true), (true, false));
}

#[test]
fn a_creature_bears_a_name_of_its_own_by_its_res_name_or_its_key() {
    // docs/re/ai.md, "The idle action", the gate 6: the key of a `CreateNPC`'s `res:` name, of a
    // fill's rule or of a `SetGroupState`, never a plain script name.
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let mind = || {
        Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (279, 14),
        )
    };
    let res = world
        .spawn((mind(), crate::npcs::ScriptName("res:17095".into())))
        .id();
    let called = world.spawn((mind(), crate::npcs::Called(17554))).id();
    let plain = world
        .spawn((mind(), crate::npcs::ScriptName("rede222".into())))
        .id();
    let none = world.spawn(mind()).id();
    world.run_system_once(names).unwrap();
    let named = |world: &World, entity| world.get::<Mind>(entity).unwrap().named;
    assert!(named(&world, res) && named(&world, called));
    assert!(!named(&world, plain) && !named(&world, none));
    world.entity_mut(called).remove::<crate::npcs::Called>();
    world.run_system_once(names).unwrap();
    assert!(!named(&world, called));
}

#[test]
fn a_walking_guard_far_from_the_hero_goes_dormant_its_walk_going_on() {
    // docs/re/ai.md, "A behaviour's far dormancy" (`0x4EF97D`–`0x4EFA26`): nothing stops it.
    let after = |off: f32| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(1),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        let here = at_cell(10.5, 10.5);
        app.world_mut().spawn((
            Transform::from_translation(here + Vec3::X * off),
            Body::standing(),
        ));
        let mut mind = Mind::new(here, 0x4000, (false, true), None, [70.0, 180.0], (32, 7));
        mind.active = true;
        let post = here + Vec3::Z * 50.0;
        let guard = app
            .world_mut()
            .spawn((
                mind,
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
                Walk::to(post, None, 70.0),
            ))
            .id();
        app.update();
        let walks = app.world().get::<Walk>(guard).map(Walk::target);
        (walks, app.world().get::<Mind>(guard).unwrap().active)
    };
    let post = at_cell(10.5, 10.5) + Vec3::Z * 50.0;
    assert_eq!(after(1_600.0), (Some(post), false));
    assert_eq!(after(1_400.0), (Some(post), true));
}

#[test]
fn a_townsperson_of_a_dialogue_keeps_still_beyond_the_range() {
    // docs/re/ai.md, "Range, dialogue and the far ones" (`0x4F0A6A`–`0x4F0A81`): it returns
    // before the range's test and the dusk's put.
    let after = |dialogue: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(1),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        let here = at_cell(10.5, 10.5);
        app.world_mut().spawn((
            Transform::from_translation(here + Vec3::X * 2_000.0),
            Body::standing(),
        ));
        let mut mind = Mind::new(here, 0x8, (false, true), None, [70.0, 180.0], (32, 7));
        mind.active = true;
        mind.dialogue = dialogue;
        let townsperson = app
            .world_mut()
            .spawn((
                mind,
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        let put = app.world().get::<PutAt>(townsperson).is_some();
        (app.world().get::<Mind>(townsperson).unwrap().active, put)
    };
    assert_eq!(after(true), (true, false));
    assert_eq!(after(false), (false, false));
}

#[test]
fn a_held_creature_parts_not_from_its_crowded_cell() {
    // docs/re/ai.md, "A held creature": the hold stops the standing action (`0x5448CA`), whose
    // parting it is (`0x544890`).
    let parted = |held: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(1),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        app.world_mut().spawn((
            Transform::from_translation(at_cell(40.5, 40.5)),
            Body::standing(),
        ));
        let here = at_cell(10.5, 10.5);
        let mut spawn = |held: bool| {
            let mut mind = Mind::new(here, 0x1, (true, false), None, [70.0, 180.0], (76, 2));
            if held {
                mind.knocked(0.0);
            }
            let way = InTheWay::of(0, 0, None);
            let entity = app
                .world_mut()
                .spawn((mind, Transform::from_translation(here), way))
                .id();
            app.world_mut().resource_mut::<Crowd>().add(
                paths::cell_of(here.x, here.z),
                entity,
                way,
            );
            entity
        };
        let goblin = spawn(held);
        spawn(false);
        (0..60).any(|_| {
            app.update();
            app.world().get::<Walk>(goblin).is_some()
        })
    };
    assert!(parted(false));
    assert!(!parted(true));
}

#[test]
fn a_dormant_creature_of_a_behaviour_standing_crowded_is_woken() {
    // docs/re/ai.md, "The crowded wake" (`0x54646C`): a pig crowded by another is woken where it
    // does not part, a goblin of no behaviour's bit not; either is woken where it parts
    // (`0x545CD2`–`0x545D0D`), in the update that gives it its walk.
    let woken = |flags: u32| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(1),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        app.world_mut().spawn((
            Transform::from_translation(at_cell(20.5, 10.5)),
            Body::standing(),
        ));
        let here = at_cell(10.5, 10.5);
        let mut spawn = || {
            let mind = Mind::new(here, flags, (false, false), None, [70.0, 180.0], (76, 2));
            let way = InTheWay::of(0, 0, None);
            let entity = app
                .world_mut()
                .spawn((mind, Transform::from_translation(here), way))
                .id();
            app.world_mut().resource_mut::<Crowd>().add(
                paths::cell_of(here.x, here.z),
                entity,
                way,
            );
            entity
        };
        let one = spawn();
        spawn();
        let mut parted = false;
        let standing = (0..60).any(|_| {
            app.update();
            let world = app.world();
            let awake = world.get::<Mind>(one).unwrap().awake();
            let walks = world.get::<Walk>(one).is_some();
            if walks && !parted {
                assert!(awake, "{flags:#x}");
            }
            parted |= walks;
            awake && !walks
        });
        (standing, parted)
    };
    assert_eq!(woken(0x10), (true, false));
    assert_eq!(woken(0x1), (false, true));
}

#[test]
fn a_magicians_own_heal_or_shield_and_its_aid_each_take_their_friend() {
    // docs/re/ai.md, "The creatures' spells" (`0x4D3580`…`0x4D37F7`): the hero's hostiles in his
    // list's order but the caster, those it is not hostile to, nearer than 700; its type's heal on
    // the least share, its shield on the greatest, itself where none is below or above it; the
    // aid's heal on the first wounded, its shield on the last that fights.
    let id = |bits| Entity::from_raw_u32(bits).unwrap();
    let mut mage = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, true),
        Some(10),
        [70.0, 180.0],
        (266, 2),
    );
    mage.side = 2;
    let friend = |bits, at: Vec3, creature, health, fights| Friend {
        entity: id(bits),
        at,
        side: 2,
        creature,
        health: (health, 100),
        fights,
    };
    let friends = [
        friend(1, Vec3::new(100.0, 0.0, 0.0), 266, 90, true),
        friend(9, Vec3::ZERO, 266, 50, true),
        friend(2, Vec3::new(0.0, 40.0, 699.4), 266, 20, false),
        friend(3, Vec3::new(700.0, 0.0, 0.0), 266, 10, true),
        // The spider 75, hostile to all.
        friend(4, Vec3::new(50.0, 0.0, 0.0), 75, 5, true),
        friend(5, Vec3::new(200.0, 0.0, 0.0), 266, 60, true),
    ];
    let near = friends_of(&friends, (id(9), &mage), Vec3::ZERO);
    let ids: Vec<u32> = near.iter().map(|f| f.entity.index_u32()).collect();
    assert_eq!(ids, [1, 2, 5]);
    let who = |found: Option<(Entity, Vec3)>| found.map(|(entity, _)| entity.index_u32());
    assert_eq!(who(aided(opensacred_rules::casts::HEAL, &near)), Some(2));
    assert_eq!(
        who(aided(opensacred_rules::casts::FIRE_SKIN, &near)),
        Some(5)
    );
    assert_eq!(who(aided(opensacred_rules::casts::HEAL, &near[..1])), None);
    let own = |health| Some((id(9), Vec3::ZERO, health, 100));
    for (spell, health, expected) in [
        (opensacred_rules::casts::HEAL, 50, 2),
        (opensacred_rules::casts::HEAL, 10, 9),
        (opensacred_rules::casts::FIRE_SKIN, 50, 1),
        (opensacred_rules::casts::STONE_SKIN, 95, 9),
    ] {
        assert_eq!(
            who(friend_by_share(spell, own(health), &near)),
            Some(expected),
            "{spell} {health}"
        );
    }
    assert_eq!(
        who(friend_by_share(opensacred_rules::casts::HEAL, own(50), &[])),
        Some(9)
    );
    // Sharifa's heal takes the same friends, the hero's hostiles, so never the hero: a wounded
    // goblin beside her, else herself.
    let mut sharifa = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (opensacred_rules::casts::SHARIFA, 2),
    );
    sharifa.side = 2;
    let goblin = [friend(1, Vec3::new(100.0, 0.0, 0.0), 76, 20, true)];
    let near = friends_of(&goblin, (id(9), &sharifa), Vec3::ZERO);
    let heal = opensacred_rules::casts::HEAL;
    assert_eq!(who(friend_by_share(heal, own(50), &near)), Some(1));
    assert_eq!(who(friend_by_share(heal, own(50), &[])), Some(9));
}

#[test]
fn a_creature_with_a_ranged_weapon_or_of_the_mages_type_is_a_ranged_target() {
    // docs/re/ai.md, "The creatures' spells" (`0x4D5C8F`…`0x4D5CC7`): the mark 4's third case
    // asks its target, any creature, whether it holds a ranged weapon or is the Mage.
    let creature = |creature, ranged| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            None,
            [70.0, 180.0],
            (creature, 2),
        );
        mind.ranged = ranged;
        mind
    };
    assert!(ranged_creature(&creature(279, true)));
    assert!(ranged_creature(&creature(MAGE, false)));
    assert!(!ranged_creature(&creature(279, false)));
}

#[test]
fn a_trap_goes_at_its_throwers_own_target_and_a_mark_8_cast_at_a_near_heros_follower_at_him() {
    // docs/decisions/fight.md, "The dark elves' and 701's arts at their own target" (#5544): a
    // lich's venom and an animated conjurer's bomb at the follower that it fights, not at the
    // hero's place.
    let id = |bits| Entity::from_raw_u32(bits).unwrap();
    let hero = (id(1), Vec3::new(100.0, 0.0, 0.0));
    let follower = (id(2), Vec3::new(300.0, 0.0, 0.0));
    let here = Vec3::ZERO;
    for trapper in [34, 81] {
        assert!(opensacred_rules::casts::throws_trap(
            opensacred_rules::casts::trap_of(trapper)
        ));
        assert_eq!(at_a_foe(trapper, (follower, true), hero, here), follower);
    }
    // A magician of the mark 8 casts at the hero instead, but only at his follower and only
    // within 750 of him (`0x4D6939`).
    let magician = 266;
    assert!(opensacred_rules::casts::mark_8(magician));
    assert_eq!(at_a_foe(magician, (follower, true), hero, here), hero);
    assert_eq!(at_a_foe(magician, (follower, false), hero, here), follower);
    let far = (hero.0, Vec3::new(1000.0, 0.0, 0.0));
    assert_eq!(at_a_foe(magician, (follower, true), far, here), follower);
}

#[test]
fn a_creature_making_an_art_of_the_bit_0x10_is_spared_strike_reactions() {
    // docs/re/fight.md, "A strike at a holder of the bit `0x10`" (#5482): `turn_on_attackers`
    // skips a creature whose `Makes::bars_walks` holds `+0x200` bit `0x10` (1018/1019).
    let turns = |makes: Option<crate::creature_arts::Makes>| {
        let mut app = App::new();
        app.add_message::<crate::fight::Hit>()
            .init_resource::<Minds>()
            .add_systems(Update, turn_on_attackers);
        let hero = app.world_mut().spawn(Body::standing()).id();
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x0,
            (false, false),
            None,
            [70.0, 180.0],
            (141, 10),
        );
        mind.side = 2;
        let mut entity = app.world_mut().spawn(mind);
        if let Some(makes) = makes {
            entity.insert(makes);
        }
        let druid = entity.id();
        app.world_mut().write_message(crate::fight::Hit {
            attacker: hero,
            target: druid,
            fixed: None,
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
            share: 1.0,
            ranged: false,
            art: None,
        });
        app.update();
        app.world().get::<Mind>(druid).unwrap().flags & 0x1 != 0
    };
    assert!(!turns(Some(crate::creature_arts::Makes::for_test(
        1018,
        Entity::PLACEHOLDER,
        true
    ))));
    assert!(turns(Some(crate::creature_arts::Makes::for_test(
        1059,
        Entity::PLACEHOLDER,
        false
    ))));
    assert!(turns(None));
}

#[test]
fn a_dryad_whose_first_leap_point_has_a_blocked_flown_line_does_not_leap() {
    // docs/decisions/ai.md, "The dryads' leap's search" (#5499): the dryad's leap search does not
    // ask the flown line; the order's flown line (`0x4FD0F0` flag 1) tests the chosen point alone
    // and refuses the leap when blocked rather than skipping to a later point.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let cell = |ground| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let here = at_cell(32.5, 32.5);
    let target = here + Vec3::X * 50.0;
    // Probe the first point that `leap_point` tries for this seed (`Rng::of(0, 0, 0)`), and place
    // a 5x2 wall across its ray at half the leap distance: wide enough to block `ways::straight`
    // (which steps around a single closed cell), while leaving a walking path around to `target`.
    let first =
        opensacred_rules::casts::leap_point(spot(here), &mut Rng::of(0, 0, 0), |_| true).unwrap();
    let first_v = Vec2::new(first.x, first.y);
    let dir = (first_v - here.xz()).normalize();
    let perp = Vec2::new(-dir.y, dir.x);
    let wall_centre = here.xz() + dir * (crate::iso::CELL * 4.5);
    let wall_cells: Vec<(i32, i32)> = (-2_i8..=2)
        .flat_map(|s| {
            (-1_i8..=0).map(move |t| {
                let p = wall_centre
                    + perp * (f32::from(s) * crate::iso::CELL)
                    + dir * (f32::from(t) * crate::iso::CELL);
                paths::cell_of(p.x, p.y)
            })
        })
        .collect();
    let build_heights = |with_wall: bool| {
        let cells = (0..SIDE * SIDE)
            .map(|k| {
                let (x, y) = (
                    i32::try_from(k % SIDE).unwrap(),
                    i32::try_from(k / SIDE).unwrap(),
                );
                let ground = if with_wall && wall_cells.contains(&(x, y)) {
                    0x41
                } else {
                    0x40
                };
                cell(ground)
            })
            .collect();
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    };
    let mut world = World::new();
    let dryad = world.spawn_empty().id();
    let aimed = world.spawn_empty().id();
    let blocker = world.spawn_empty().id();
    let mind = Mind::new(here, 0x1, (false, false), None, [70.0, 180.0], (218, 2));
    // A closed ring of creatures 2 cells around `here` blocks the walked line back from every
    // candidate point (including later angles with a clear flown line), while leaving flown lines
    // open; the wall blocks only `first`'s flown line, so the search picks `first` and the order's
    // flown-line test refuses the leap rather than skipping to a later point.
    let (hx, hy) = paths::cell_of(here.x, here.z);
    let mut crowd = Crowd::default();
    for dx in -2_i32..=2 {
        for dy in -2_i32..=2 {
            if dx.abs().max(dy.abs()) == 2 {
                crowd.add((hx + dx, hy + dy), blocker, InTheWay::of(0, 0x1, None));
            }
        }
    }
    let walled = build_heights(true);
    assert!(!paths::straight(here.xz(), first_v, |c| {
        walled.flown_onto(c, None, false)
    }));
    let blocked = pursuit::dryads_leap(
        (dryad, &mind),
        (aimed, here, target, 100),
        (None, &walled, &crowd, false),
        &mut Rng::of(0, 0, 0),
    );
    assert_eq!(blocked, None);
    // Without the wall on `first`'s flown line, `first` succeeds.
    let clear = pursuit::dryads_leap(
        (dryad, &mind),
        (aimed, here, target, 100),
        (None, &build_heights(false), &crowd, false),
        &mut Rng::of(0, 0, 0),
    );
    assert_eq!(clear, Some(first));
}

#[test]
fn dryads_leap_spares_only_target_entity_not_co_located_creature() {
    // #6150: `pursuit::dryads_leap` uses `crowd.stops_but(..., aimed)` so a third creature
    // sharing `target_cell` blocks the walked line back (allowing the leap), while `aimed` alone
    // in `target_cell` is spared (so the line stays open and no leap is taken).
    let heights = open_field();
    let here = at_cell(20.5, 20.5);
    let first = opensacred_rules::casts::leap_point(spot(here), &mut Rng::of(0, 0, 0), |_| true)
        .expect("first leap candidate");
    let first_v = Vec2::new(first.x, first.y);
    let step = (first_v - here.xz()).normalize() * crate::iso::CELL;
    let target_v = here.xz() + step;
    let target = Vec3::new(target_v.x, 0.0, target_v.y);
    let target_cell = paths::cell_of(target.x, target.z);
    // Confirm the straight line from `first` back to `here` crosses `target_cell` cleanly once
    // `target_cell` is blocked (even with 0x4FCC80's 1-cell detour, put wall flanking if needed;
    // test with a 2-cell barrier in `target_cell`? No, check directly whether `target_cell` +
    // flanking blockers or `target_cell` itself blocks).
    let mut world = World::new();
    let dryad = world.spawn_empty().id();
    let aimed = world.spawn_empty().id();
    let bystander = world.spawn_empty().id();
    let flank = world.spawn_empty().id();
    let mind = Mind::new(here, 0x1, (false, false), None, [70.0, 180.0], (218, 2));
    // Place flanking creatures beside `target_cell` (perpendicular to the line) so `0x4FCC80`'s
    // 1-cell detour cannot step around `target_cell`: then the line back is open iff `target_cell`
    // itself is passable.
    let perp = Vec2::new(-step.y, step.x).normalize() * crate::iso::CELL;
    let left_cell = paths::cell_of(target.x + perp.x, target.z + perp.y);
    let right_cell = paths::cell_of(target.x - perp.x, target.z - perp.y);
    let mut crowd = Crowd::default();
    for c in [left_cell, right_cell] {
        if c != target_cell && c != paths::cell_of(here.x, here.z) {
            crowd.add(c, flank, InTheWay::of(0, 0x1, None));
        }
    }
    crowd.add(target_cell, aimed, InTheWay::of(0, 0x1, None));
    assert!(
        paths::straight(first_v, here.xz(), |c| {
            heights.walkable_on(c, None) && !crowd.stops_but(c, None, (dryad, false), aimed)
        }),
        "target alone in target_cell must leave straight way back open"
    );
    // With only `aimed` in `target_cell`, `first` has an open straight line back (and no other
    // candidate hits the small barrier), so `dryads_leap` skips `first`.
    let only_target = pursuit::dryads_leap(
        (dryad, &mind),
        (aimed, here, target, 100),
        (None, &heights, &crowd, false),
        &mut Rng::of(0, 0, 0),
    );
    assert_ne!(only_target, Some(first));
    // Adding a third creature in `target_cell` blocks the line back from `first`, so `dryads_leap`
    // immediately selects `first`.
    crowd.add(target_cell, bystander, InTheWay::of(0, 0x1, None));
    let with_bystander = pursuit::dryads_leap(
        (dryad, &mind),
        (aimed, here, target, 100),
        (None, &heights, &crowd, false),
        &mut Rng::of(0, 0, 0),
    );
    assert_eq!(with_bystander, Some(first));
}

#[test]
fn a_creatures_script_playanim_clip_loses_an_alarms_wake() {
    // docs/re/ai.md, "Dormant and awake" (#5505): a wake reaching a creature in any standing-action
    // sub-state >= 100 (`ScriptClip`, including a script's `PlayAnim`, `0x542CAE`, `0x5445DF`) is
    // lost, whereas a bare `ScriptQueue` (script walk, sub-state < 100) keeps it.
    let run = |clip: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<FightRules>()
            .init_resource::<crate::fight::Experience>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(open_field())
            .add_systems(Update, think);
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.world_mut().spawn((
            Transform::from_translation(at_cell(5.5, 5.5)),
            Body::standing(),
        ));
        let mut mind = Mind::new(
            at_cell(50.5, 50.5),
            0x0,
            (false, false),
            Some(4),
            [70.0, 180.0],
            (76, 2),
        );
        // Woken by an alarm while dormant.
        assert!(mind.wakes(4, false));
        assert!(mind.awake());
        let mut entity = app.world_mut().spawn((
            mind,
            Transform::from_translation(at_cell(50.5, 50.5)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
        ));
        if clip {
            entity.insert(crate::npcs::ScriptClip::played(10, 1));
        } else {
            entity.insert(crate::npcs::ScriptQueue::default());
        }
        let id = entity.id();
        app.update();
        app.world().get::<Mind>(id).unwrap().awake()
    };
    assert!(!run(true));
    assert!(run(false));
}

#[test]
fn a_member_moved_to_another_group_still_answers_its_old_groups_alarm() {
    // docs/re/ai.md, "Groups", "The group's list" (#5511): `SetNPCState` moves `mind.group` to the
    // new group while leaving the creature in its old group's list (`0x4629EF`), so the old
    // group's alarm (`0x46AE70`) still reaches it.
    let mut app = App::new();
    app.add_plugins(crate::groups::GroupsPlugin)
        .init_resource::<crate::frame::WorldTick>()
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, alarm_at_once);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let member = |group| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(group),
            [70.0, 180.0],
            (76, 2),
        );
        mind.side = 2;
        (mind, crate::groups::Listed::default())
    };
    let (mut raiser_mind, raiser_listed) = member(1);
    assert!(raiser_mind.hears_alarm(1, false));
    let raiser = app.world_mut().spawn((raiser_mind, raiser_listed)).id();
    let moved = app.world_mut().spawn(member(1)).id();
    let outsider = app.world_mut().spawn(member(3)).id();
    // `SetNPCState` changes `mind.group` to 2 and joins list 2 without leaving list 1.
    app.world_mut().get_mut::<Mind>(moved).unwrap().group = Some(2);
    app.world_mut().trigger(crate::groups::Joins(moved));
    // Group 1's alarm reaches `moved`, while `outsider` in group 3 stays idle.
    app.world_mut().write_message(crate::fight::Hit {
        attacker: hero,
        target: raiser,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
        share: 1.0,
        ranged: false,
        art: None,
    });
    app.update();
    assert!(app.world().get::<Mind>(moved).unwrap().fighting());
    assert!(!app.world().get::<Mind>(outsider).unwrap().fighting());
}

#[test]
fn a_townsperson_field_roll_does_not_stop() {
    // docs/re/ai.md, "The roll" (`0x4F22F0`, #5509): a flag-8 townsperson taking the field branch
    // (`Decision::Again`) returns without setting `activity::NONE` or walking off a door's point.
    let here = at_cell(10.5, 10.5);
    let farmer_mind = || {
        let mut mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
        mind.active = true;
        mind.activity = minds::activity::WALKS;
        mind
    };
    let find_seed = |want_again: bool| {
        (1usize..500)
            .find(|&seed| {
                let mut rng = crate::seed::dice(seed);
                let decision =
                    minds::townsperson::<Entity>(&farmer_mind().thinks, None, None, None, &mut rng);
                if want_again {
                    decision == minds::Decision::Again
                } else {
                    decision == minds::Decision::Stop
                }
            })
            .expect("seed for townsperson decision")
    };
    let run_with = |seed: usize| {
        let mut nearest = Nearest::default();
        nearest.looked = true;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(seed),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .insert_resource(nearest)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        app.world_mut()
            .spawn((Transform::from_translation(here), Body::standing()));
        let farmer = app
            .world_mut()
            .spawn((
                farmer_mind(),
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        let activity = app.world().get::<Mind>(farmer).unwrap().activity;
        let walks = app.world().get::<Walk>(farmer).is_some();
        (activity, walks)
    };
    assert_eq!(run_with(find_seed(true)), (minds::activity::WALKS, false));
    assert_eq!(run_with(find_seed(false)), (minds::activity::NONE, false));
}

#[test]
fn second_striker_follows_the_groups_list_order() {
    // docs/re/ai.md, "The group's list" (`0x4EB8E0`, #5547): the second other striker is taken in
    // `groups::Lists` joining order, not ECS query order.
    let mut world = World::new();
    world.init_resource::<crate::groups::Lists>();
    world.init_resource::<crate::groups::Sights>();
    let mut app = App::new();
    app.add_plugins(crate::groups::GroupsPlugin)
        .init_resource::<crate::frame::WorldTick>();
    let mut spawn = |creature| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(7),
            [70.0, 180.0],
            (creature, 2),
        );
        mind.side = 2;
        app.world_mut().spawn(mind).id()
    };
    let a = spawn(76);
    let b = spawn(76);
    let c = spawn(76);
    let watcher = spawn(76);
    let lists = app.world().resource::<crate::groups::Lists>();
    assert_eq!(lists.members(7), &[a, b, c, watcher]);
    let mut strikers = std::collections::HashMap::new();
    strikers.insert(c, (7, 30, Spot::new(300.0, 0.0), true));
    strikers.insert(a, (7, 10, Spot::new(100.0, 0.0), true));
    strikers.insert(b, (7, 20, Spot::new(200.0, 0.0), true));
    // Index 1 among [a, b, c] is always `b`, regardless of HashMap insertion order.
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, true),
        Some((Spot::new(200.0, 0.0), 20))
    );
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, false),
        Some((Spot::new(200.0, 0.0), 20))
    );
    // When `b` only makes an art (`strikes = false`), `strikes_only = false` still takes `b`
    // while `strikes_only = true` skips `b` and takes `c`.
    strikers.insert(b, (7, 20, Spot::new(200.0, 0.0), false));
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, false),
        Some((Spot::new(200.0, 0.0), 20))
    );
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, true),
        Some((Spot::new(300.0, 0.0), 30))
    );
    let _ = world;
}

#[test]
fn the_larvas_hiding_line_spares_itself_and_hero_but_stops_at_other_creatures() {
    // #6175 (`0x4D9950`, `0x4D9995`, `0x4F823D`): the hiding line runs from the candidate point
    // to the hero, sparing both the larva itself and the hero while stopping at any other
    // creature.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    // Narrow 1-cell doorway across hero's cell (29, 20), larva's cell (30, 20), and (31, 20).
    for x in 29..=31 {
        cells[19 * SIDE + x] = wall.clone();
        cells[21 * SIDE + x] = wall.clone();
    }
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let mut world = World::new();
    let hero = world.spawn_empty().id();
    let larva = world.spawn_empty().id();
    let bystander = world.spawn_empty().id();
    let hero_at = at_cell(29.0, 20.0);
    let larva_at = at_cell(30.0, 20.0);
    let first = opensacred_rules::minds::hiding_points(spot(larva_at), 0)
        .next()
        .unwrap();
    let is_first = |found: Option<Vec3>| {
        found.is_some_and(|at| (at.xz() - Vec2::new(first.x, first.y)).length() < 1.0)
    };
    // With only the hero and the larva itself in `Crowd`, both are spared so the line from the
    // point at angle 0 to the hero passes cleanly through (30, 20): angle 0 is not taken.
    let mut crowd = Crowd::default();
    crowd.add((29, 20), hero, InTheWay::of(0, 1, None));
    crowd.add((30, 20), larva, InTheWay::of(0, 1, None));
    assert!(!is_first(hiding_place(
        (larva, larva_at, None),
        (hero, hero_at),
        0,
        (&heights, &crowd),
    )));
    // Placing a third creature in the doorway at (31, 20) blocks the line between the point and
    // the hero, so the point at angle 0 is taken.
    crowd.add((31, 20), bystander, InTheWay::of(0, 1, None));
    assert!(is_first(hiding_place(
        (larva, larva_at, None),
        (hero, hero_at),
        0,
        (&heights, &crowd),
    )));
}

#[test]
fn hornet_flanks_on_targets_floor_and_princes_guard_walks_on_first_members_floor() {
    // docs/re/ai.md, "The hornets and the larvae" (`0x4D89F2`) and "The group's list" (`0x4DA8AB`,
    // #5548): hornet 190 flanks on its target's floor, and a prince's guard walks to its place on
    // its group's first member's floor.
    let upper = Some((0, 0, 1));
    let walk_level = |app: &App, entity: Entity| app.world().get::<Walk>(entity).map(Walk::level);

    // 1. Hornet 190 on ground flanking the hero on `upper`.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue);
    let at = at_cell(10.0, 5.0);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(at), Body::standing_on(upper)))
        .id();
    let mut hornet_mind = Mind::new(
        at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (opensacred_rules::casts::HORNET, 2),
    );
    hornet_mind.side = 2;
    assert!(hornet_mind.send_at_hero());
    let hornet = app
        .world_mut()
        .spawn((
            hornet_mind,
            Transform::from_translation(at + Vec3::new(150.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let mut ally_mind = Mind::new(
        at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (opensacred_rules::casts::HORNET, 2),
    );
    ally_mind.side = 2;
    let ally = app
        .world_mut()
        .spawn((
            ally_mind,
            Transform::from_translation(at + Vec3::new(80.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
            Strikes::at(hero, 0),
        ))
        .id();
    app.world_mut().resource_mut::<Nearest>().hostiles = vec![ally, hornet];
    let flanked = (0..10).find_map(|_| {
        app.update();
        walk_level(&app, hornet)
    });
    assert_eq!(flanked, Some(upper));

    // 2. Prince's guard 205 on ground walking to its place beside its group's first member on
    // `upper`.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let mut first_mind = Mind::new(at, 0x1, (false, true), Some(4), [70.0, 180.0], (205, 2));
    first_mind.side = 2;
    let mut guard_mind = Mind::new(at, 0x1, (false, true), Some(4), [70.0, 180.0], (205, 2));
    guard_mind.side = 2;
    assert!(guard_mind.send_at_hero());
    let reach = minds::reach_f32(guard_mind.thinks.size(), minds::SIZE);
    app.world_mut().spawn((
        Transform::from_translation(at + Vec3::new(3.0 * reach, 0.0, 0.0)),
        Body::standing(),
    ));
    app.world_mut().spawn((
        first_mind,
        Transform::from_translation(at),
        InTheWay::of(0, 0, upper),
        crate::buildings::Layered {
            building: None,
            layer: 1,
            open: false,
        },
        crate::fight::Health {
            current: 50,
            most: 50,
            level: 1,
        },
    ));
    let guard = app
        .world_mut()
        .spawn((
            guard_mind,
            Transform::from_translation(at + Vec3::new(0.0, 0.0, 60.0)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 20,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let placed = (0..10).find_map(|_| {
        app.update();
        walk_level(&app, guard)
    });
    assert_eq!(placed, Some(upper));
}

#[test]
fn a_child_running_after_the_hero_joins_a_playmate_and_a_standing_one_keeps_the_hero() {
    // docs/re/ai.md, "Children and jugglers" (`0x4EE820`, #5573, #5569): a child running after
    // the hero within 599 rounded of a playing child switches its partner to the player, while one
    // standing beside the hero keeps the hero, and one at 599.6 is too far.
    let here = at_cell(10.0, 10.0);
    let leader_at = here + Vec3::new(300.0, 0.0, 0.0);
    let child_mind = |flags| {
        let mut mind = Mind::new(
            leader_at,
            flags,
            (true, true),
            None,
            [70.0, 180.0],
            (702, 3),
        );
        mind.active = true;
        mind
    };
    let mut nearest = Nearest::default();
    nearest.looked = true;
    nearest.hostiles.push(Entity::PLACEHOLDER);
    nearest.distance = 100.0;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    // Open field has no settlement bit on the hero's cell, so the leader always plays (`Child::Plays`).
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(here), Body::standing()))
        .id();
    let leader = app
        .world_mut()
        .spawn((
            child_mind(0x8),
            Transform::from_translation(leader_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Running after the hero within 500 of `leader`: switches partner to `leader`.
    let mut running_mind = child_mind(0x8);
    running_mind.partner = Some(hero);
    let running = app
        .world_mut()
        .spawn((
            running_mind,
            Transform::from_translation(leader_at + Vec3::new(500.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            Walk::run(here, None, 180.0),
        ))
        .id();
    // Standing in danger > 500 from the hero (within 250 of `leader`): keeps `hero`.
    let mut standing_mind = child_mind(0x2000);
    standing_mind.partner = Some(hero);
    let standing = app
        .world_mut()
        .spawn((
            standing_mind,
            Transform::from_translation(here + Vec3::new(550.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Idle child at 599.4 from `leader` joins `leader`, idle child at 599.6 does not (rounded <= 599).
    let mut near_mind = child_mind(0x8);
    near_mind.active = false;
    let near = app
        .world_mut()
        .spawn((
            near_mind,
            Transform::from_translation(leader_at + Vec3::new(599.4, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut far_mind = child_mind(0x8);
    far_mind.active = false;
    let far = app
        .world_mut()
        .spawn((
            far_mind,
            Transform::from_translation(leader_at + Vec3::new(599.6, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Mind>(running).unwrap().partner,
        Some(leader)
    );
    assert_eq!(
        app.world().get::<Mind>(standing).unwrap().partner,
        Some(hero)
    );
    assert_eq!(app.world().get::<Mind>(near).unwrap().partner, Some(leader));
    assert_eq!(app.world().get::<Mind>(far).unwrap().partner, None);
}

#[test]
fn a_peaceful_horse_trader_with_a_stabled_horse_stays_when_struck() {
    // docs/re/ai.md, "Foes among the creatures" (#5574): a peaceful creature on foot that owns a
    // stabled horse has a horse link (`+0x570`) and does not run off when struck, while one
    // without a horse does.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, run_off);
    let world = app.world_mut();
    let foe = world
        .spawn((
            Transform::from_xyz(100.0, 0.0, 0.0),
            crate::fight::Health {
                current: 50,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let fighter = |world: &mut World, name: Option<&str>| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, true),
            None,
            [70.0, 180.0],
            (640, 3),
        );
        mind.side = 7;
        assert!(!mind.hostile() && mind.send_at(foe));
        let mut entity = world.spawn((mind, Transform::default(), InTheWay::of(0, 0, None)));
        if let Some(name) = name {
            entity.insert(crate::npcs::ScriptName(name.into()));
        }
        entity.id()
    };
    let trader = fighter(world, Some("StableMaster"));
    let plain = fighter(world, Some("OtherNpc"));
    world.spawn(crate::stables::Stabled {
        trader: "stablemaster".into(),
    });
    for target in [trader, plain] {
        world.write_message(crate::fight::Hit {
            attacker: foe,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: None,
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
    app.update();
    assert!(app.world().get::<Walk>(trader).is_none());
    assert!(app.world().get::<Walk>(plain).is_some());
}

#[test]
fn a_walking_creatures_next_point_comes_from_its_ways_point_1() {
    // docs/re/ai.md (`0x4DAB44`, #5581): `Walk::next_point` returns point 1 of a planned multi-cell
    // way, not the walk's end, and falls back to the leg/target for a straight course.
    let start = at_cell(10.0, 10.0);
    let end = at_cell(16.0, 10.0);
    let way = vec![
        ((10, 10), (None, 0, false)),
        ((12, 10), (None, 0, false)),
        ((16, 10), (None, 0, false)),
    ];
    let planned = paths::Planned::new(end, end, paths::Course::Way(way, None), start);
    let walk = Walk::run(end, None, 180.0).with_course(planned);
    let point_1 = at_cell(12.0, 10.0);
    assert!((walk.next_point() - point_1).xz().length() < 0.01);
    assert!((walk.target() - end).xz().length() < 0.01);
    let straight = paths::Planned::new(end, end, paths::Course::Straight(start.xz()), start);
    let walk = Walk::run(end, None, 180.0).with_course(straight);
    assert!((walk.next_point() - end).xz().length() < 0.01);
}

#[test]
fn a_townsperson_within_350_of_a_closed_door_leaves_it_out_at_its_next_decision() {
    // docs/re/ai.md, "Houses and doors", "The door left out" (`0x4F1056`, `0x4F10B1`, #5652):
    // a townsperson within 350 of a door that stays closed after its open request keeps that door
    // in `+0x124` (`Mind::door`) and leaves it out at its next decision, choosing another door.
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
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
    let layer_cell = LayerCell {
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
        layers: vec![Layer {
            x: 10,
            y: 10,
            width: 31,
            height: 31,
            cells: vec![layer_cell; 31 * 31],
        }],
        buildings: vec![Building {
            cell: 20 * 64 + 20,
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let here = at_cell(20.0, 20.0);
    let mut nearest = Nearest::default();
    nearest.looked = true;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Clock::at(22, 0))
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let latched = app
        .world_mut()
        .spawn((
            Object {
                at: here + Vec3::new(100.0, 0.0, 0.0),
                level: None,
            },
            Door::for_test(false),
        ))
        .id();
    let second = app
        .world_mut()
        .spawn((
            Object {
                at: here + Vec3::new(250.0, 0.0, 0.0),
                level: None,
            },
            Door::for_test(true),
        ))
        .id();
    let mut mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    mind.active = true;
    let folk = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Run until the evening's way rolls to go in: tries the nearest door (`latched`), writes
    // `+0x124`, requests `Swing::to(true)`, and does not walk through the closed door.
    for _ in 0..30 {
        app.update();
        if app.world().get::<Mind>(folk).unwrap().door == Some(latched) {
            break;
        }
        app.world_mut().entity_mut(folk).remove::<Walk>();
    }
    assert_eq!(app.world().get::<Mind>(folk).unwrap().door, Some(latched));
    assert!(
        app.world()
            .get::<Swing>(latched)
            .is_some_and(|swing| swing.open)
    );
    assert!(app.world().get::<Walk>(folk).is_none());
    // `latched` stays closed (`open == false`): next evening go-in leaves `latched` out and picks
    // `second`.
    app.world_mut().entity_mut(latched).remove::<Swing>();
    for _ in 0..30 {
        app.update();
        if app.world().get::<Mind>(folk).unwrap().door == Some(second) {
            break;
        }
        app.world_mut().entity_mut(folk).remove::<Walk>();
    }
    assert_eq!(app.world().get::<Mind>(folk).unwrap().door, Some(second));
    assert!(app.world().get::<Walk>(folk).is_some());
}

#[test]
fn a_child_in_danger_runs_off_and_a_creature_partner_follower_stands() {
    // docs/re/ai.md, "Partners"; docs/decisions/ai.md, "A follower of a creature partner in
    // danger stands" (#5657).
    let here = at_cell(20.0, 20.0);
    let mut nearest = Nearest::default();
    nearest.hostiles.push(Entity::PLACEHOLDER);
    nearest.distance = 100.0;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(here), Body::standing()))
        .id();
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here + Vec3::new(0.0, 0.0, 400.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Child following hero (flags without 0x8 so open_field's non-settlement ground keeps partner)
    // at 220 from hero in danger -> runs 700 beyond itself.
    let mut child_mind = Mind::new(here, 0x2000, (true, true), None, [70.0, 180.0], (702, 3));
    child_mind.partner = Some(hero);
    let child_at = here + Vec3::new(220.0, 0.0, 0.0);
    let child = app
        .world_mut()
        .spawn((
            child_mind,
            Transform::from_translation(child_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Follower of a creature partner at 220 in danger -> stands, partner kept.
    let mut folk_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    folk_mind.partner = Some(partner);
    let folk = app
        .world_mut()
        .spawn((
            folk_mind,
            Transform::from_translation(here + Vec3::new(220.0, 0.0, 400.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    let child_walk = app
        .world()
        .get::<Walk>(child)
        .expect("child runs off from hero in danger");
    assert!(child_walk.runs());
    assert!(
        (child_walk.target() - (child_at + Vec3::new(700.0, 0.0, 0.0)))
            .xz()
            .length()
            < 1.0
    );
    assert_eq!(app.world().get::<Mind>(child).unwrap().partner, Some(hero));
    assert!(app.world().get::<Walk>(folk).is_none());
    assert_eq!(
        app.world().get::<Mind>(folk).unwrap().partner,
        Some(partner)
    );
}

#[test]
fn a_fidgeting_follower_orders_no_walk_and_a_meeting_stops_a_fighting_partner() {
    // docs/re/ai.md, "Partners" (`0x4EF4BD`, `0x54E6D0`, #5659).
    let here = at_cell(20.0, 20.0);
    let rng = (0..)
        .map(|seed| Rng::of(3, 4, seed))
        .find(|rng| rng.clone().below(2) == 0)
        .unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng,
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Fidgeting follower 300 off -> orders no walk, forgets partner.
    let mut fidget_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    fidget_mind.partner = Some(partner);
    let fidgeter = app
        .world_mut()
        .spawn((
            fidget_mind,
            Transform::from_translation(here + Vec3::new(300.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            crate::npcs::ScriptClip::fidget(8),
        ))
        .id();
    // Fighting partner at 170 from a meeting follower -> meeting stops it out of its fight.
    let mut fighter_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    assert!(fighter_mind.send_at_hero());
    let fighter = app
        .world_mut()
        .spawn((
            fighter_mind,
            Transform::from_translation(here + Vec3::new(0.0, 0.0, 200.0)),
            InTheWay::of(0, 0, None),
            Walk::run(here, None, 180.0),
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let mut meeter_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    meeter_mind.partner = Some(fighter);
    let meeter = app
        .world_mut()
        .spawn((
            meeter_mind,
            Transform::from_translation(here + Vec3::new(170.0, 0.0, 200.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(fidgeter).is_none());
    assert_eq!(app.world().get::<Mind>(fidgeter).unwrap().partner, None);
    assert!(app.world().get::<Talks>(meeter).is_some());
    assert!(!app.world().get::<Mind>(fighter).unwrap().fighting());
    assert!(app.world().get::<Walk>(fighter).is_none());
}

#[test]
fn a_follower_walks_onto_its_partners_floor_and_steps_off_to_a_rolled_floor() {
    // docs/re/ai.md, "Partners", "The walk", "The step-off" (`0x4EF6E4`, `0x4EF63C`, #5661).
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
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
    let layer_cell = LayerCell {
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let layer = || Layer {
        x: 5,
        y: 5,
        width: 40,
        height: 40,
        cells: vec![layer_cell; 40 * 40],
    };
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: Vec::new(),
        layers: vec![layer(), layer()],
        buildings: vec![Building {
            cell: 20 * 64 + 20,
            floors: vec![1, 2],
            heights: vec![0, 100],
            open: false,
        }],
    });
    let floor1 = heights.floor_level((20, 20), 1);
    let floor2 = heights.floor_level((20, 20), 2);
    assert!(floor1.is_some() && floor2.is_some());
    let here = at_cell(20.0, 20.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, floor1),
        ))
        .id();
    let mut walker_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    walker_mind.partner = Some(partner);
    let walker = app
        .world_mut()
        .spawn((
            walker_mind,
            Transform::from_translation(here + Vec3::new(300.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut stepper_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    stepper_mind.partner = Some(partner);
    let stepper = app
        .world_mut()
        .spawn((
            stepper_mind,
            Transform::from_translation(here + Vec3::new(40.0, 0.0, 0.0)),
            InTheWay::of(0, 0, floor2),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Walk>(walker).unwrap().onto_level(),
        Some(floor1)
    );
    let mut seen_floors = std::collections::HashSet::new();
    for seed in 1..40 {
        app.world_mut().entity_mut(stepper).remove::<Walk>();
        app.world_mut().resource_mut::<Minds>().rng = crate::seed::dice(seed);
        app.update();
        let onto = app
            .world()
            .get::<Walk>(stepper)
            .expect("steps off on floor 2")
            .onto_level()
            .expect("onto set");
        seen_floors.insert(onto);
    }
    assert!(seen_floors.contains(&None));
    assert!(seen_floors.contains(&floor1));
    assert!(seen_floors.contains(&floor2));
}

#[test]
fn a_follower_within_150_with_no_step_off_point_stands_without_meeting() {
    // docs/re/ai.md, "Partners", "The step-off" (`0x4EF565`, `0x4F00B4`, #5662).
    let here = at_cell(20.0, 20.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(Heights::default())
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    mind.partner = Some(partner);
    let folk = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(here + Vec3::new(120.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Mind>(folk).unwrap().partner,
        Some(partner)
    );
    assert!(app.world().get::<Talks>(folk).is_none());
    assert!(app.world().get::<Walk>(folk).is_none());
}

#[test]
fn a_partner_acting_in_strike_cast_or_art_puts_its_follower_in_danger_and_gone_is_forgotten() {
    // docs/re/ai.md, "Partners", "The danger" (`0x4EF373`–`0x4EF455`, #5664);
    // docs/decisions/ai.md, "A townsperson forgets a gone, dead or off-timer partner" (#5665).
    let here = at_cell(20.0, 20.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    let hero = app
        .world_mut()
        .spawn((
            Transform::from_translation(here),
            Body::standing(),
            crate::attack::Striking::stand_in(),
        ))
        .id();
    // Creature partner casting a spell (AI state 6) with `mind.fighting() == false`.
    let caster = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
            crate::creature_casts::Casting::new(7, 0, hero, here),
        ))
        .id();
    let mut folk_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    folk_mind.partner = Some(caster);
    let folk = app
        .world_mut()
        .spawn((
            folk_mind,
            Transform::from_translation(here + Vec3::new(600.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Child following a striking hero 600 off -> stands in danger too.
    let mut child_mind = Mind::new(here, 0x2000, (true, true), None, [70.0, 180.0], (702, 3));
    child_mind.partner = Some(hero);
    let child = app
        .world_mut()
        .spawn((
            child_mind,
            Transform::from_translation(here + Vec3::new(0.0, 0.0, 600.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(folk).is_none());
    assert_eq!(app.world().get::<Mind>(folk).unwrap().partner, Some(caster));
    assert!(app.world().get::<Walk>(child).is_none());
    assert_eq!(app.world().get::<Mind>(child).unwrap().partner, Some(hero));
    // Once `caster` is despawned, `folk` forgets it at once (#5665).
    app.world_mut().despawn(caster);
    app.update();
    assert_eq!(app.world().get::<Mind>(folk).unwrap().partner, None);
}

#[test]
fn a_child_following_the_hero_takes_her_last_steps_gait_and_dialogue_follower_checks_icon() {
    // docs/re/ai.md, "Partners", "The gait" (#5695) and "The meeting" (`0x4FC588`, #5658).
    let here = at_cell(20.0, 20.0);
    let rng = (0..)
        .map(|seed| Rng::of(3, 4, seed))
        .find(|rng| rng.clone().below(2) == 0)
        .unwrap();
    let run_case = |body: Body, shift_held: bool| -> bool {
        let mut keys = ButtonInput::<KeyCode>::default();
        if shift_held {
            keys.press(KeyCode::ShiftLeft);
        }
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: rng.clone(),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(keys)
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(here), body))
            .id();
        let mut child_mind = Mind::new(here, 0x2000, (true, true), None, [70.0, 180.0], (702, 3));
        child_mind.partner = Some(hero);
        let child = app
            .world_mut()
            .spawn((
                child_mind,
                Transform::from_translation(here + Vec3::new(300.0, 0.0, 0.0)),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        app.world()
            .get::<Walk>(child)
            .expect("child follows")
            .runs()
    };
    // Standing after a run with Shift held now -> runs; no step taken yet -> walks (#5695).
    assert!(run_case(Body::stood_after(crate::hero::Gait::Run), true));
    assert!(!run_case(Body::standing(), false));

    // Dialogue follower meeting a partner with icon 13 (blocked) vs 126 (allowed) (#5658).
    let meets_icon = |talk_name: &str| -> bool {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: rng.clone(),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .insert_resource(Npcs::with_icons(&[("low", 13), ("open_quest", 126)]))
            .add_systems(Update, behave);
        app.world_mut()
            .spawn((Transform::from_translation(here), Body::standing()));
        let partner = app
            .world_mut()
            .spawn((
                Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
                crate::npcs::Talk(talk_name.into()),
            ))
            .id();
        let mut folk_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
        folk_mind.dialogue = true;
        folk_mind.partner = Some(partner);
        let folk = app
            .world_mut()
            .spawn((
                folk_mind,
                Transform::from_translation(here + Vec3::new(170.0, 0.0, 0.0)),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        app.world().get::<Talks>(folk).is_some()
    };
    assert!(!meets_icon("low"));
    assert!(meets_icon("open_quest"));
}

#[test]
fn a_strolling_guard_walks_past_90_until_woken_into_state_2() {
    // docs/re/ai.md, "The guards' mode on a hostile creature" (`0x4EFCFA`, `0x4EFC5D`,
    // `0x544401`–`0x54440F`): a guard's stroll leaves it in the AI's state 0 (`active = false`),
    // so it walks past 90 from its post until woken back into state 2, then turns back.
    let mut app = App::new();
    let mut nearest = Nearest::default();
    nearest.hero_idle = true;
    let mut tick = crate::frame::WorldTick::default();
    tick.seconds = Some(0.1);
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .init_resource::<Heights>()
        .insert_resource(tick)
        .insert_resource(FightRules::default())
        .insert_resource(crate::fight::Experience::default())
        .add_systems(Update, (think, behave).chain());
    let post = Vec3::new(1_000.0, 0.0, 1_000.0);
    app.world_mut().spawn((
        Transform::from_translation(post + Vec3::new(200.0, 0.0, 0.0)),
        Body::standing(),
    ));
    let mut mind = Mind::new(post, 0x4000, (false, false), None, [70.0, 180.0], (76, 7));
    mind.active = false;
    let far_target = post + Vec3::new(180.0, 0.0, 0.0);
    let guard = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(post + Vec3::new(100.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            Layered::of(&Heights::default(), None, 0),
            Walk::to(far_target, None, 70.0),
        ))
        .id();
    // Without a wake (`looked = false`), the strolling guard stays in state 0 and walks past 90.
    app.update();
    assert!(!app.world().get::<Mind>(guard).unwrap().active);
    assert_eq!(app.world().get::<Walk>(guard).unwrap().target(), far_target);
    // Once the hero's look wakes it, `think` restores state 2 (`active = true`), `behave` turns
    // it back to its post, and that walk leaves it in state 0 (`active = false`) again.
    app.world_mut().resource_mut::<Nearest>().looked = true;
    app.update();
    assert_eq!(app.world().get::<Walk>(guard).unwrap().target(), post);
    assert!(!app.world().get::<Mind>(guard).unwrap().active);
}

#[test]
fn townsperson_far_dormancy_remeasures_distance_after_put_in_house() {
    // docs/re/ai.md, "A behaviour's far dormancy" (`0x4F0ADC`, `0x4F0BA0`): a townsperson put
    // into a house at dusk sets its far-dormancy timer from the house's distance to the hero.
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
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
    let layer_cell = LayerCell {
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
        layers: vec![Layer {
            x: 0,
            y: 0,
            width: u32::try_from(SIDE).unwrap(),
            height: u32::try_from(SIDE).unwrap(),
            cells: vec![layer_cell; SIDE * SIDE],
        }],
        buildings: vec![Building {
            cell: 5 * 64 + 47,
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let hero_at = at_cell(5.0, 5.0);
    let folk_at = at_cell(20.0, 5.0); // ~805 from hero (> 600 at zoom 1.0)
    let door_at = at_cell(47.0, 5.0); // ~1,449 from folk (<= 1,500), ~2,254 from hero
    let mut nearest = Nearest::default();
    nearest.looked = true;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Clock::at(22, 0))
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()));
    app.world_mut().spawn((
        Object {
            at: door_at,
            level: None,
        },
        Door::for_test(true),
    ));
    let mut mind = Mind::new(folk_at, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    mind.active = true;
    let folk = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(folk_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    let mut mind = app.world().get::<Mind>(folk).unwrap().clone();
    let put = app.world().get::<PutAt>(folk).expect("put into house");
    assert!(!mind.active && !mind.awake());
    let house_d = (put.at - hero_at).xz().length().round();
    let old_d = (folk_at - hero_at).xz().length().round();
    let whole_house = (house_d / 250.0).floor();
    let whole_old = (old_d / 250.0).floor();
    assert!(
        whole_house >= whole_old + 4.0,
        "{whole_house} vs {whole_old}"
    );
    // Timer fires once `whole_house − r/3` seconds are counted (`r` in 1..=10).
    let mut rng = crate::seed::dice(9);
    let mut counted = 0.0;
    while !mind.awake() && counted < 20.0 {
        mind.run_timer(0.05, (false, false), &mut rng);
        counted += 0.05;
    }
    let low = whole_house - 10.0 * 0.333_333_34;
    let high = whole_house - 0.333_333_34;
    assert!(
        counted >= low - 0.1 && counted <= high + 0.1,
        "fired after {counted:.2} s, expected in [{low:.2}, {high:.2}] (old would be ~{whole_old})"
    );
}

#[test]
fn specials_clock_counts_from_the_runs_first_decision() {
    // docs/re/ai.md, "The casters' deadline" (`0x4D4EC0`–`0x4D4EF1`): the clock starts at 0 at the
    // first specials decision of a run, not from program start.
    let mut minds = Minds::default();
    assert_eq!(minds.specials_elapsed(100.0), 0.0);
    assert_eq!(minds.specials_clock(100.0), 0.0);
    assert_eq!(minds.specials_clock(112.5), 12.5);
    assert_eq!(minds.specials_elapsed(112.5), 12.5);
}

#[test]
fn a_guard_woken_in_mid_strike_switches_foe_or_cuts_its_strike_when_returning_to_post() {
    // docs/re/ai.md, "The guards' mode on a hostile creature" (`0x4EF150`, #5909): a guard woken
    // mid-strike switches to a hostile within 500 and keeps its strike running, or cuts its strike
    // and leaves its fight when strolling / walking home with no hostile within 500.
    let mut app = App::new();
    let mut nearest = Nearest::default();
    nearest.hero_idle = true;
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    let post = at_cell(10.0, 10.0);
    app.world_mut().spawn((
        Transform::from_translation(post + Vec3::X * 200.0),
        Body::standing(),
    ));
    let old_foe = app.world_mut().spawn_empty().id();
    let new_foe_mind = Mind::new(post, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    let new_foe = app
        .world_mut()
        .spawn((
            new_foe_mind,
            Transform::from_translation(post + Vec3::X * 200.0),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Case 1: guard woken mid-strike with a hostile within 500 switches its foe and keeps striking.
    let mut guard_with_foe = Mind::new(post, 0x4000, (false, false), None, [70.0, 180.0], (76, 7));
    assert!(guard_with_foe.send_at(old_foe));
    guard_with_foe.active = true;
    let switching = app
        .world_mut()
        .spawn((
            guard_with_foe,
            Transform::from_translation(post),
            InTheWay::of(0, 0, None),
            Strikes::at(old_foe, 0),
        ))
        .id();
    // Case 2: guard woken mid-strike far from its post with no hostile within 500 walks home,
    // cutting its strike and leaving its fight.
    let far_post = at_cell(24.0, 10.0);
    let mut guard_alone = Mind::new(
        far_post,
        0x4000,
        (false, false),
        None,
        [70.0, 180.0],
        (76, 7),
    );
    assert!(guard_alone.send_at(old_foe));
    guard_alone.active = true;
    let returning = app
        .world_mut()
        .spawn((
            guard_alone,
            Transform::from_translation(far_post + Vec3::X * 200.0),
            InTheWay::of(0, 0, None),
            Strikes::at(old_foe, 0),
        ))
        .id();
    app.update();
    let switched_mind = app.world().get::<Mind>(switching).unwrap();
    assert_eq!(switched_mind.foe(), Some(new_foe));
    assert!(switched_mind.fighting());
    assert!(app.world().get::<Strikes>(switching).is_some());

    let returned_mind = app.world().get::<Mind>(returning).unwrap();
    assert!(!returned_mind.fighting() && returned_mind.foe().is_none());
    assert!(app.world().get::<Strikes>(returning).is_none());
    assert!(app.world().get::<Walk>(returning).is_some());
}

#[test]
fn face_skips_queued_talkers() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_systems(Update, face);
    app.world_mut().spawn((
        Body::standing(),
        Transform::from_translation(Vec3::new(0.0, 0.0, 100.0)),
    ));
    let mind = || Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3));
    let queued = app
        .world_mut()
        .spawn((
            Transform::default(),
            mind(),
            crate::npcs::Talk("dlg".into()),
            crate::npcs::ScriptQueue::default(),
        ))
        .id();
    let free = app
        .world_mut()
        .spawn((
            Transform::default(),
            mind(),
            crate::npcs::Talk("dlg".into()),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Transform>(queued).unwrap().rotation,
        Quat::IDENTITY
    );
    assert_ne!(
        app.world().get::<Transform>(free).unwrap().rotation,
        Quat::IDENTITY
    );
}

#[test]
fn mirrored_step_back_preserves_mode_15_while_step_off_keeps_no_distance_stop() {
    // #6136: `Pursues::StepsBack` preserves the prior walk's mode 15 tracked target and `R` when
    // mirroring a moving creature (`0x4E4677`, `0x598915`), while a standing `step_off` keeps no
    // distance stop (`tracks == None`, default `within == ARRIVED`).
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let origin = at_cell(10.0, 10.0);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(origin), Body::standing()))
        .id();
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let make_mind = || {
        let mut m = Mind::new(origin, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        m.side = 2;
        assert!(m.send_at_hero());
        m
    };
    let reach = minds::reach_f32(make_mind().thinks.size(), minds::SIZE);
    let near = origin + Vec3::X * (reach * 0.3);

    // 1. Standing creature `< lo` -> `step_off`: backwards walk with no tracked target.
    let standing = app
        .world_mut()
        .spawn((
            make_mind(),
            Transform::from_translation(near),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    // 2. Second creature starts standing `< lo`; tick 1 sets `stepped = true` via `step_off`,
    // then inserting a mode 15 `ComesOn` walk (`tracks = Some(hero)`, `within = reach`) and
    // ticking again invokes `mirrored`, which must preserve `tracks = Some(hero)` and
    // `within = reach`.
    let mirrored = app
        .world_mut()
        .spawn((
            make_mind(),
            Transform::from_translation(near),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    app.update();
    let step_off_walk = app.world().get::<Walk>(standing).expect("step_off walk");
    assert!(step_off_walk.is_backwards());
    assert_eq!(step_off_walk.tracks(), None);
    assert!((step_off_walk.within_distance() - crate::hero::ARRIVED).abs() < 1e-3);

    app.world_mut().entity_mut(mirrored).insert(
        Walk::run(origin, None, 180.0)
            .within(reach)
            .coming_on()
            .tracking(hero),
    );
    app.update();
    let mirrored_walk = app.world().get::<Walk>(mirrored).expect("mirrored walk");
    assert!(mirrored_walk.is_backwards());
    assert_eq!(mirrored_walk.tracks(), Some(hero));
    assert!((mirrored_walk.within_distance() - reach).abs() < 1e-3);
}

#[test]
fn way_onto_uses_target_floor_for_long_leg_and_respects_wide_radius() {
    // #6129: (1) `ai::way_onto` tests `ways::nearer` on `heights.on_floor(cell, floor)` so a
    // >25-cell path from floor 1 of `Heights::built_house()` to outside ground `onto = Some(None)`
    // succeeds instead of collapsing to `k = 2` inside floor 1; (2) `way_onto_wide` with
    // `radius > 0` rejects a 1-cell gap in a wall outside the 5×5 marks.
    let house = Heights::built_house();
    let floor1 = Some((0, 0, 1));
    assert!(way_onto(
        at_cell(5.0, 5.0),
        floor1,
        (spot(at_cell(5.0, 35.0)), Some(None)),
        &house,
    ));

    let mut heights = walled();
    heights.free((10, 10), None);
    let from = at_cell(10.0, 4.0);
    let across = spot(at_cell(10.0, 15.0));
    assert!(way_onto_wide(from, None, (across, None), 0, &heights));
    assert!(!way_onto_wide(from, None, (across, None), 1, &heights));
}

#[test]
fn way_onto_succeeds_for_closed_target_with_open_neighbour_and_adjacent() {
    // #6155 (`0x4F8560`): `ai::way_onto` / `way_to` asks `paths::goal`, so a closed cell with a
    // reachable open neighbour (or already adjacent on the same floor) returns `true`, while a
    // closed cell sealed off from every neighbour returns `false`.
    let mut heights = open_field();
    heights.occupy((6, 5), None);
    assert!(way_to(
        at_cell(2.0, 5.0),
        None,
        spot(at_cell(6.0, 5.0)),
        &heights
    ));
    assert!(way_to(
        at_cell(5.0, 5.0),
        None,
        spot(at_cell(6.0, 5.0)),
        &heights
    ));
    let walled = walled();
    assert!(!way_to(
        at_cell(10.0, 4.0),
        None,
        spot(at_cell(10.0, 15.0)),
        &walled
    ));
}

#[test]
fn strike_chain_requires_straight_way_to_target_or_targets_group() {
    // #6156 (`0x4DB8A0`): melee strike chaining tests a straight way (`0x4FCC80`, own id, flag 0)
    // to the target (`0x4DB946`) or else to a living member of the target's group (`0x4DBA7C`).
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    for y in 16..=24 {
        cells[y * SIDE + 12] = wall.clone();
    }
    let make_heights = || {
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: cells.clone(),
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    };
    let seed = (0_u32..1000)
        .find(|&s| Rng::of(s, 0, 0).below(4) == 0)
        .expect("seed rolling 0 mod 4");
    let run_case = |with_group_mate: bool| {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(Minds {
                rng: Rng::of(seed, 0, 0),
                ..Default::default()
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(make_heights())
            .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        let hero_at = at_cell(14.0, 20.0);
        app.world_mut()
            .spawn((Transform::from_translation(hero_at), Body::standing()));
        let layered = crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        };
        let striker_at = crate::iso::ground(11.7, 20.5);
        let mut foe_mind = Mind::new(striker_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        foe_mind.side = 1;
        foe_mind.group = Some(7);
        let mut striker_mind =
            Mind::new(striker_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        striker_mind.side = 2;
        assert!(striker_mind.send_at_hero());
        let reach = minds::reach_f32(striker_mind.size(), foe_mind.size());
        let foe_at = striker_at + Vec3::X * reach;
        assert_eq!(paths::cell_of(striker_at.x, striker_at.z), (11, 20));
        assert!(paths::cell_of(foe_at.x, foe_at.z).0 > 12);
        let foe = app
            .world_mut()
            .spawn((
                foe_mind,
                crate::groups::Listed::default(),
                Transform::from_translation(foe_at),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id();
        if with_group_mate {
            let mate_at = crate::iso::ground(10.5, 20.5);
            let mut mate_mind =
                Mind::new(mate_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
            mate_mind.side = 1;
            mate_mind.group = Some(7);
            app.world_mut().spawn((
                mate_mind,
                crate::groups::Listed::default(),
                Transform::from_translation(mate_at),
                InTheWay::of(0, 0, None),
                layered,
            ));
        }
        striker_mind.foe = Some(foe);
        let striker = app
            .world_mut()
            .spawn((
                striker_mind,
                Transform::from_translation(striker_at),
                InTheWay::of(0, 0, None),
                layered,
                crate::npcs::StrikeEnded,
            ))
            .id();
        app.update();
        app.world().get::<Strikes>(striker).is_some()
    };
    assert!(!run_case(false));
    assert!(run_case(true));
}

#[test]
fn type_56_dasher_straight_way_is_not_blocked_by_intervening_creatures() {
    // #6174 (`0x4D5B20`): type 56 dash straight-way test uses own id (`clear()`), so intervening
    // creatures in a 1-cell corridor do not prevent the dash when `below(11) == 0`.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    for x in 8..=18 {
        cells[19 * SIDE + x] = wall.clone();
        cells[21 * SIDE + x] = wall.clone();
    }
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let seed = (0_u32..1000)
        .find(|&s| Rng::of(s, 0, 0).below(11) == 0)
        .expect("seed rolling 0 mod 11");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .insert_resource(Minds {
            rng: Rng::of(seed, 0, 0),
            ..Default::default()
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(heights)
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let hero_at = at_cell(10.0, 20.0);
    let dasher_at = at_cell(15.0, 20.0);
    app.world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()));
    let bystander_a = app.world_mut().spawn_empty().id();
    let bystander_b = app.world_mut().spawn_empty().id();
    {
        let mut crowd = app.world_mut().resource_mut::<Crowd>();
        crowd.add((12, 20), bystander_a, InTheWay::of(0, 0, None));
        crowd.add((13, 20), bystander_b, InTheWay::of(0, 0, None));
    }
    let mut mind = Mind::new(
        dasher_at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (minds::DASHER, 2),
    );
    mind.side = 2;
    assert!(mind.send_at_hero());
    let dasher = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(dasher_at),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
        ))
        .id();
    app.update();
    let after = app.world().get::<Transform>(dasher).unwrap().translation;
    assert!(
        after.x < dasher_at.x - 50.0,
        "expected type 56 dasher to dash past corridor bystanders, got {after:?} from {dasher_at:?}"
    );
}

#[test]
fn way_onto_rejects_out_of_world_target_before_leg() {
    let heights = open_field();
    let inside = at_cell(10.0, 10.0);
    // Far out-of-world negative target (>25 cells away so `nearer` would otherwise pull it onto
    // an in-world leg): rejected by `0x4FABE0`'s `0..6400` bounds check.
    let far_negative = Spot::new(-2000.0, 10.0 * crate::iso::CELL);
    assert!(!way_onto(inside, None, (far_negative, None), &heights));
    let far_past_max = Spot::new(6500.0 * crate::iso::CELL, 10.0 * crate::iso::CELL);
    assert!(!way_onto(inside, None, (far_past_max, None), &heights));
    let near_inside = Spot::new(15.0 * crate::iso::CELL, 10.0 * crate::iso::CELL);
    assert!(way_onto(inside, None, (near_inside, None), &heights));
}

#[test]
fn riding_partner_is_stopped_unless_spared_and_non_riding_stop_skips_door_substates() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Nearest>()
        .add_systems(Update, reaim);
    let at = at_cell(10.0, 10.0);
    let target = at + Vec3::X * 50.0;
    let horse = app.world_mut().spawn_empty().id();
    let seat = crate::riding::Seat::Riding {
        horse,
        speeds: [70.0, 180.0],
        offset: Vec3::ZERO,
    };

    // Case 1: riding hero partner without state 1/4/8/12 is stopped when follower ends within
    // `within`.
    let mut body = Body::standing();
    body.send_onto(at + Vec3::X * 300.0, None);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(at), body, seat))
        .id();
    let mut follower_mind = Mind::new(at, 0x400, (false, false), None, [70.0, 180.0], (200, 3));
    follower_mind.partner = Some(hero);
    let follower = app
        .world_mut()
        .spawn((
            Transform::from_translation(at),
            follower_mind,
            Walk::to(target, None, 70.0).within(100.0),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(follower).is_none());
    assert!(!app.world().get::<Body>(hero).unwrap().ordered());

    // Case 2: riding hero in AI state 12 (`Collects`) is spared while follower's walk still ends.
    app.world_mut()
        .get_mut::<Body>(hero)
        .unwrap()
        .send_onto(at + Vec3::X * 300.0, None);
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::pickup::Collects::seeking());
    app.world_mut()
        .entity_mut(follower)
        .insert(Walk::to(target, None, 70.0).within(100.0));
    app.update();
    assert!(app.world().get::<Walk>(follower).is_none());
    assert!(app.world().get::<Body>(hero).unwrap().ordered());

    // Case 3: non-riding NPC partner stop is skipped when the follower is in door sub-state 2/3
    // (`mind.door.is_some() && mind.entering.is_none()`), and stops once clear of it.
    let partner_npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(at + Vec3::X * 40.0),
            InTheWay::of(0, 0, None),
            Mind::new(at, 0x400, (false, false), None, [70.0, 180.0], (200, 3)),
        ))
        .id();
    let door = app.world_mut().spawn_empty().id();
    let mut door_mind = Mind::new(at, 0x400, (false, false), None, [70.0, 180.0], (200, 3));
    door_mind.partner = Some(partner_npc);
    door_mind.door = Some(door);
    let door_walker = app
        .world_mut()
        .spawn((
            Transform::from_translation(at),
            door_mind,
            Walk::to(at + Vec3::X * 300.0, None, 70.0).within(100.0),
        ))
        .id();
    app.update();
    assert!(
        app.world().get::<Walk>(door_walker).is_some(),
        "non-riding partner stop must be skipped in AI sub-state 2/3"
    );
    app.world_mut().get_mut::<Mind>(door_walker).unwrap().door = None;
    app.update();
    assert!(app.world().get::<Walk>(door_walker).is_none());
}

#[test]
fn own_id_reaches_skips_creatures_but_stops_at_category_4_objects_and_way_onto_gated_enforces_gates()
 {
    let heights = open_field();
    let here = at_cell(30.0, 20.0);
    let target = spot(at_cell(36.0, 20.0));
    let mut world = World::new();
    let guard = world.spawn_empty().id();
    let mut crowd = Crowd::default();
    crowd.add((33, 20), guard, InTheWay::of(0, 0, None));
    assert!(reaches(here, None, target, &heights, Some(&crowd)));

    // Place a 3-cell vertical wall of category-4 objects so the straight-way single-cell detour
    // cannot step around them (`0x4FCC80` + `0x4F7E10`).
    for dy in -1..=1 {
        let obj = world.spawn_empty().id();
        crowd.add((33, 20 + dy), obj, InTheWay::object(None));
    }
    assert!(!reaches(here, None, target, &heights, Some(&crowd)));

    // `way_onto_gated` (`0x4F7710`) enforces unwalkable-start and 1,300-unit townsperson gates.
    let unowned_gate = WayGate {
        exempt_start: false,
        hero_follower: false,
        flags: 0x8,
    };
    let follower_gate = WayGate {
        exempt_start: true,
        hero_follower: true,
        flags: 0x8,
    };
    let far_spot = spot(at_cell(60.0, 20.0)); // > 1,300 units from (30, 20)
    assert!(!way_onto_gated(
        here,
        None,
        (far_spot, None),
        0,
        unowned_gate,
        &heights,
    ));
    assert!(way_onto_gated(
        here,
        None,
        (far_spot, None),
        0,
        follower_gate,
        &heights,
    ));
    // Unwalkable start cell (outside open_field at cell (-5, -5) vs inside closed cell):
    let closed_house = Heights::house();
    let wall_pos = at_cell(4.0, 4.0); // wall cell on ground in Heights::house()
    let open_goal = spot(at_cell(5.0, 9.0));
    assert!(!closed_house.walkable_on((4, 4), None));
    assert!(!way_onto_gated(
        wall_pos,
        None,
        (open_goal, None),
        0,
        unowned_gate,
        &closed_house,
    ));
    assert!(way_onto_gated(
        wall_pos,
        None,
        (open_goal, None),
        0,
        follower_gate,
        &closed_house,
    ));
}

#[test]
fn idle_action_stroll_requires_clear_straight_way_before_ordering() {
    // `0x54EA30` tests `0x4FCC80` at `0x54F261` (own id, flag 0) before ordering an idle stroll:
    // on open ground a strolling creature gets a `Walk`, while surrounded by closed cells it does
    // not.
    let run_stroll = |heights: Heights| -> bool {
        let mut app = App::new();
        let mut tick = crate::frame::WorldTick::default();
        tick.seconds = Some(0.5);
        let mut nearest = Nearest::default();
        nearest.looked = true;
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(42),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .insert_resource(nearest)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(heights)
            .insert_resource(tick)
            .insert_resource(FightRules::default())
            .insert_resource(crate::fight::Experience::default())
            .add_systems(Update, think);
        let at = at_cell(30.0, 20.0);
        // Place hero within `RANGE` (1,000) and past the standing wake gate (300) with
        // `looked = true`, so the hostile creature runs `idle_action` (`0x54EA30`) each tick.
        app.world_mut().spawn((
            Transform::from_translation(at_cell(45.0, 20.0)),
            Body::standing(),
        ));
        let mind = Mind::new(at, 0x1, (false, false), None, [70.0, 180.0], (76, 2));
        let creature = app
            .world_mut()
            .spawn((
                mind,
                Transform::from_translation(at),
                InTheWay::of(0, 0, None),
                Layered::of(&Heights::default(), None, 0),
            ))
            .id();
        for _ in 0..40 {
            app.update();
            if app.world().get::<Walk>(creature).is_some() {
                return true;
            }
        }
        false
    };
    assert!(
        run_stroll(open_field()),
        "open ground should allow idle-action strolls"
    );
    assert!(
        !run_stroll(Heights::default()),
        "unloaded/closed terrain should suppress idle-action strolls via 0x54F261"
    );
}
