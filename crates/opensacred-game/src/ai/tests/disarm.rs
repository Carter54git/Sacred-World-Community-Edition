//! Tests of post-disarm weapon recovery ([`recover_weapon`]).

use super::*;

#[test]
fn disarm_recovery_swaps_right_to_empty_left_or_walks_and_picks_up_dropped_weapon() {
    const WEAPON: u8 = 5;

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(250),
        ))
        .add_systems(Update, recover_weapon);

    // Case 1: left hand empty, right hand holds weapon 1711 -> after 2 s swaps right to left.
    let dropped_unused = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::new(300.0, 0.0, 0.0)),
            crate::drops::Lying {
                dropped: opensacred_rules::drops::Dropped {
                    kind: opensacred_rules::drops::Kind::Weapon,
                    item: 1711,
                    level: 1,
                    key: 16,
                    quality: 0,
                    amount: 1,
                    values: None,
                    named: None,
                    socketed: Vec::new(),
                    name_key: 0,
                    script: None,
                },
                resting: true,
                level: None,
            },
        ))
        .id();
    let swapper = app
        .world_mut()
        .spawn((
            Transform::default(),
            InTheWay::of(0, 0, None),
            Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 140.0], (76, 8)),
            crate::npcs::Arms::for_test(
                opensacred_rules::fight::Base::default(),
                &[(1711, WEAPON, None)],
                &[],
            ),
            DisarmRecovery::pending(dropped_unused),
        ))
        .id();

    // Case 2: both hands empty -> after 2 s sets +0x1F4 bit 0, walks to dropped weapon, and picks it up.
    let thrown = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::new(200.0, 0.0, 0.0)),
            crate::drops::Lying {
                dropped: opensacred_rules::drops::Dropped {
                    kind: opensacred_rules::drops::Kind::Weapon,
                    item: 1711,
                    level: 1,
                    key: 16,
                    quality: 0,
                    amount: 1,
                    values: None,
                    named: None,
                    socketed: Vec::new(),
                    name_key: 0,
                    script: None,
                },
                resting: true,
                level: None,
            },
        ))
        .id();
    let picker = app
        .world_mut()
        .spawn((
            Transform::default(),
            InTheWay::of(0, 0, None),
            Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 140.0], (76, 8)),
            crate::npcs::Arms::for_test(opensacred_rules::fight::Base::default(), &[], &[]),
            DisarmRecovery::pending(thrown),
        ))
        .id();

    // First frame initializes delta (0 s); 7 frames of 250 ms = 1.75 s -> still waiting.
    for _ in 0..8 {
        app.update();
    }
    assert!(app.world().get::<Rearms>(swapper).is_none());
    assert!(app.world().get::<Walk>(picker).is_none());

    // Eighth 250 ms step reaches 2.0 s: event 0x214 fires!
    app.update();
    assert_eq!(
        app.world().get::<Rearms>(swapper),
        Some(&Rearms::move_right_to_left(1711, None))
    );
    assert!(app.world().get::<DisarmRecovery>(swapper).is_none());

    assert_ne!(
        app.world().get::<Mind>(picker).unwrap().flags & opensacred_rules::ways::HOSTILE,
        0
    );
    assert!(app.world().get::<RecoveringWeapon>(picker).is_some());
    assert!(app.world().get::<Walk>(picker).is_some());

    // Move picker within pickup reach of thrown weapon -> re-equips and despawns ground item.
    app.world_mut()
        .get_mut::<Transform>(picker)
        .unwrap()
        .translation = Vec3::new(190.0, 0.0, 0.0);
    app.update();
    assert!(app.world().get::<Rearms>(picker).is_some());
    assert!(app.world().get::<DisarmRecovery>(picker).is_none());
    assert!(app.world().get::<RecoveringWeapon>(picker).is_none());
    assert!(app.world().get_entity(thrown).is_err());
}
