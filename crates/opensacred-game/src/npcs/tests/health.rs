//! Tests of script `SetHP` handling ([`script_healths`]).

use super::*;

/// `refresh_a`'s `SetHP` 100 on Anducar dead (#2477): a share above 0 lifts a dead creature
/// of the name at that health, one below 2 leaves it dead, and 0 leaves it as it is; one lifted
/// dies again at a later 0 of the same run.
#[test]
fn a_set_hp_above_0_raises_a_dead_creature_of_its_name() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<crate::scripts::Healths>()
        .add_systems(Update, script_healths);
    let mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 140.0],
        (76, 2),
    );
    let dead = |app: &mut App, name: &str, most: u32| {
        app.world_mut()
            .spawn((
                ScriptName(name.into()),
                fight::Health {
                    current: 0,
                    most,
                    level: 40,
                },
                Dies::default(),
                Stashed {
                    mind: mind.clone(),
                    way: crowd::InTheWay::of(0, 0, None),
                    lain: 0.0,
                },
            ))
            .id()
    };
    let anducar = dead(&mut app, "res:17810", 900);
    let faint = dead(&mut app, "faint", 100);
    let kept = dead(&mut app, "kept", 100);
    let set = |name: &str, share| crate::scripts::SetHealth {
        name: Some(name.into()),
        share,
    };
    let vilya = dead(&mut app, "res:17790", 3524);
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 = vec![
        set("res:17810", 100),
        set("faint", 1),
        set("kept", 0),
        set("res:17790", 1),
        set("res:17790", 0),
    ];
    app.update();
    let health = |app: &App, entity| app.world().get::<fight::Health>(entity).unwrap().current;
    assert_eq!(health(&app, anducar), 900);
    assert!(app.world().get::<Dies>(anducar).is_none());
    assert!(app.world().get::<ai::Mind>(anducar).is_some());
    assert_eq!(health(&app, faint), 1);
    assert!(app.world().get::<Dies>(faint).is_some());
    assert_eq!(health(&app, kept), 0);
    assert!(app.world().get::<Dies>(kept).is_some());
    // Lifted and laid down again by one run, as `the_end_of_uw` does to Vilya.
    assert_eq!(health(&app, vilya), 0);
    assert!(app.world().get::<Dies>(vilya).is_some());
    assert!(app.world().get::<ai::Mind>(vilya).is_some());
}

#[test]
fn set_hp_initializes_zero_most_health_and_kills_or_lifts_the_hero() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<crate::scripts::Healths>()
        .add_systems(Update, script_healths);
    let npc = app
        .world_mut()
        .spawn((
            ScriptName("zero_npc".into()),
            fight::Health {
                current: 0,
                most: 0,
                level: 4,
            },
        ))
        .id();
    let hero = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            fight::Health {
                current: 0,
                most: 0,
                level: 2,
            },
        ))
        .id();
    let set = |name: Option<&str>, share| crate::scripts::SetHealth {
        name: name.map(str::to_owned),
        share,
    };
    // 1. `most < 1` initializes to `(level + 1) * 100` before scaling by `share`.
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 =
        vec![set(Some("ZERO_NPC"), 50), set(None, 50)];
    app.update();
    assert_eq!(
        *app.world().get::<fight::Health>(npc).unwrap(),
        fight::Health {
            current: 250,
            most: 500,
            level: 4,
        }
    );
    assert_eq!(
        *app.world().get::<fight::Health>(hero).unwrap(),
        fight::Health {
            current: 150,
            most: 300,
            level: 2,
        }
    );
    // 2. Hero `SetHP 0` kills the living hero (`Dies` inserted).
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 = vec![set(None, 0)];
    app.update();
    assert_eq!(app.world().get::<fight::Health>(hero).unwrap().current, 0);
    assert!(app.world().get::<Dies>(hero).is_some());
    // 3. Fallen hero with result < 2 stays dead; result >= 2 lifts (`Dies` and `Fallen` removed,
    //    `Body::halt` called).
    app.world_mut().entity_mut(hero).insert((
        hero::Fallen::now(),
        fight::Health {
            current: 0,
            most: 100,
            level: 2,
        },
    ));
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 = vec![set(None, 1)];
    app.update();
    assert_eq!(app.world().get::<fight::Health>(hero).unwrap().current, 1);
    assert!(app.world().get::<Dies>(hero).is_some());
    assert!(app.world().get::<hero::Fallen>(hero).is_some());

    app.world_mut().resource_mut::<crate::scripts::Healths>().0 = vec![set(None, 50)];
    app.update();
    assert_eq!(app.world().get::<fight::Health>(hero).unwrap().current, 50);
    assert!(app.world().get::<Dies>(hero).is_none());
    assert!(app.world().get::<hero::Fallen>(hero).is_none());
    assert!(
        app.world()
            .get::<hero::Body>(hero)
            .unwrap()
            .order_and_halt()
            .1
    );
}

#[test]
fn set_hp_reaches_away_placements() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<crate::scripts::Healths>()
        .add_systems(Update, script_healths);
    let mut npcs = bare_npcs();
    let group_target = Some(SCRIPT_GROUP | 1202);
    let group_soldier = Some(SCRIPT_GROUP | 51);
    // 0: never-spawned ordinary target (like `zeit1202`): `SetHP 0` kills it away (`went = None`).
    npcs.placements.push(Placement {
        name: Some("zeit_target".into()),
        group: group_target,
        cell: (100, 100),
        started: true,
        ..Placement::default()
    });
    // 1: never-spawned held-body soldier (`dialogue`): `SetHP 0` sets `health_share = Some(0)`
    //    so `living_groups` drops it while `away` still finds its cell.
    npcs.placements.push(Placement {
        name: Some("dying_soldier".into()),
        group: group_soldier,
        cell: (120, 100),
        started: true,
        dialogue: true,
        talk: Some("DlgSoldier".into()),
        ..Placement::default()
    });
    // 2: away living `Stood` with `most == 0`: `SetHP 50` initializes `most` and updates HP, then
    //    `SetHP 0` kills it to `None`.
    npcs.placements.push(Placement {
        name: Some("stood_alive".into()),
        cell: (140, 100),
        started: true,
        ..Placement::default()
    });
    // 3: away lying `Stood` with `LIES_ON`: `SetHP 1` (1 HP < 2) stays lying, `SetHP 50` lifts it.
    npcs.placements.push(Placement {
        name: Some("stood_lying".into()),
        cell: (160, 100),
        started: true,
        creature: (83, 0, opensacred_rules::undead::LIES_ON),
        ..Placement::default()
    });
    npcs.kept.went.insert(
        2,
        Some(kept::Stood {
            cell: (140, 100),
            layer: 0,
            heading: 0.0,
            health: fight::Health {
                current: 1,
                most: 0,
                level: 3,
            },
            marked: false,
        }),
    );
    npcs.kept.went.insert(
        3,
        Some(kept::Stood {
            cell: (160, 100),
            layer: 0,
            heading: 0.0,
            health: fight::Health {
                current: 0,
                most: 100,
                level: 5,
            },
            marked: false,
        }),
    );
    app.insert_resource(npcs);

    let set = |name: &str, share| crate::scripts::SetHealth {
        name: Some(name.into()),
        share,
    };
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 = vec![
        set("zeit_target", 0),
        set("dying_soldier", 0),
        set("stood_alive", 50),
        set("stood_lying", 1),
    ];
    app.update();
    {
        let npcs = app.world().resource::<Npcs>();
        assert_eq!(npcs.kept.went.get(&0), Some(&None));
        assert!(!npcs.living_groups().contains(&(SCRIPT_GROUP | 1202)));
        assert_eq!(npcs.away("zeit_target"), None);

        assert_eq!(npcs.placements[1].health_share, Some(0));
        assert!(!npcs.living_groups().contains(&(SCRIPT_GROUP | 51)));
        assert_eq!(npcs.away("dying_soldier"), Some((120, 100)));

        let alive = npcs.kept.went.get(&2).unwrap().unwrap();
        assert_eq!(alive.health.most, 400);
        assert_eq!(alive.health.current, 200);

        let lying = npcs.kept.went.get(&3).unwrap().unwrap();
        assert!(lying.lies(), "1 HP < 2 does not lift an away lying body");
    }

    // Second pass: kill `stood_alive` to `None`, lift `stood_lying` at 50%.
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 =
        vec![set("stood_alive", 0), set("stood_lying", 50)];
    app.update();
    let npcs = app.world().resource::<Npcs>();
    assert_eq!(npcs.kept.went.get(&2), Some(&None));
    let lifted = npcs.kept.went.get(&3).unwrap().unwrap();
    assert_eq!(lifted.health.current, 50);
    assert!(!lifted.lies());
}
