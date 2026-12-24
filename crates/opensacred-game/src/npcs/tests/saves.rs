//! Tests of saved followers' state (`following`, `respawn_following`, `SavedTalk`).

use bevy::asset::AssetApp;

use super::*;

#[test]
fn a_saved_follower_holds_again_what_it_held() {
    let values = fight::ItemValues::default();
    let bow = InHand {
        item: 1732,
        category: WEAPON,
        kind: Some(BOW),
        hand: Hand::Left,
    };
    // Holding what it was made with, it changes nothing.
    let hands = [(1732, Hand::Left, Some(values))];
    assert_eq!(rearms_for(&hands, &[bow]), None);
    // A sword given into its right hand: that hand takes it, with its values.
    let given = [(1732, Hand::Left, None), (1753, Hand::Right, Some(values))];
    let rearms = rearms_for(&given, &[bow]).unwrap();
    assert_eq!(rearms.away, [Hand::Right]);
    assert_eq!(rearms.takes, [(1753, Hand::Right, Some(values))]);
    // Its bow taken back: the left hand emptied.
    let rearms = rearms_for(&[], &[bow]).unwrap();
    assert_eq!((rearms.away, rearms.takes), (vec![Hand::Left], Vec::new()));
    // Its save reads back as written.
    let following = Following {
        made: Made::Filled(
            (51, 39),
            Box::new(Placement {
                model: "thief".to_owned(),
                holding: vec![bow],
                ..Placement::default()
            }),
        ),
        stood: Stood {
            marked: false,
            cell: (3300, 2518),
            layer: 1,
            heading: 0.0,
            health: fight::Health {
                current: 30,
                most: 50,
                level: 4,
            },
        },
        flags: minds::FOLLOWS,
        side: 3,
        stands: ways::InTheWay {
            stops: true,
            hostile: false,
            creature: true,
        },
        escorted: true,
        listed: true,
        hands: given.to_vec(),
        given: Some(crate::mercenaries::Given::default()),
        own: Some(crate::mercenaries::Own::default()),
        effects: None,
        rises: true,
        lain: Some(7.5),
        queue: SavedQueue(vec![Queued::Sound(7), Queued::Call("sprich_15".into())]),
        talk: SavedTalk::Line("dialog_follow".into()),
    };
    let text = crate::saves::text_of(&following).unwrap();
    assert_eq!(ron::from_str::<Following>(&text).unwrap(), following);
    let summoned = Made::Roams {
        creature: 1026,
        rank: fight::Rank::Common,
        born: Some(41),
    };
    let text = crate::saves::text_of(&summoned).unwrap();
    assert_eq!(ron::from_str::<Made>(&text).unwrap(), summoned);
}

#[test]
fn a_saved_follower_preserves_its_current_dialogue_or_absence() {
    let mut world = bevy::prelude::World::new();
    let hero = world.spawn(hero::Body::standing()).id();
    let mind = ai::Mind::new(
        Vec3::ZERO,
        minds::FOLLOWS,
        (false, true),
        None,
        [70.0, 180.0],
        (697, 3),
    );
    let way = crowd::InTheWay::of(0, 0, None);
    let health = fight::Health {
        current: 100,
        most: 100,
        level: 5,
    };
    let spawn_follower = |world: &mut bevy::prelude::World, talk: Option<&str>| {
        let arms = Arms {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: Vec::new(),
            worn: Vec::new(),
            mounted: false,
            horse_pace: None,
        };
        let entity = world
            .spawn((
                arms,
                Transform::from_xyz(1_000.0, 0.0, 1_000.0),
                mind.clone(),
                way,
                health,
            ))
            .id();
        if let Some(talk) = talk {
            world.entity_mut(entity).insert(Talk(talk.to_owned()));
        }
        crate::followers::rehire(world, entity, hero, (false, true));
        entity
    };
    spawn_follower(&mut world, Some("dialog_after"));
    spawn_follower(&mut world, None);
    let saved = following(&mut world);
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0].talk, SavedTalk::Line("dialog_after".into()));
    assert_eq!(saved[1].talk, SavedTalk::None);

    // Respawning from a placement whose initial recruitment dialogue is set applies the saved
    // talk state: changed, cleared, or kept from the placement for an older save lacking `talk`.
    let mut app = App::new();
    app.add_plugins((
        bevy::app::TaskPoolPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>()
    .init_resource::<Heights>()
    .init_resource::<buildings::Buildings>()
    .insert_resource(Npcs::bare(&[]))
    .insert_resource(crate::game::Data(std::sync::Arc::new(
        crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world: opensacred_data::world::World {
                sectors: Vec::new(),
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
            shadows: None,
        },
    )));
    let placement = Placement {
        model: "hero".into(),
        talk: Some("dialog_recruit".into()),
        dialogue: true,
        ..Placement::default()
    };
    let mut make = |talk: SavedTalk| {
        let saved = Following {
            made: Made::Filled((50, 50), Box::new(placement.clone())),
            stood: Stood {
                marked: false,
                cell: (3200, 3200),
                layer: 0,
                heading: 0.0,
                health,
            },
            flags: minds::FOLLOWS,
            side: 3,
            stands: ways::InTheWay {
                stops: true,
                hostile: false,
                creature: true,
            },
            escorted: false,
            listed: true,
            hands: Vec::new(),
            given: None,
            own: None,
            effects: None,
            rises: false,
            lain: None,
            queue: SavedQueue::default(),
            talk,
        };
        app.world_mut()
            .run_system_cached_with(respawn_following, saved)
            .unwrap()
            .unwrap()
    };
    let changed = make(SavedTalk::Line("dialog_after".into()));
    let cleared = make(SavedTalk::None);
    let legacy = make(SavedTalk::Placement);
    let talk_of = |entity| {
        (
            app.world().get::<Talk>(entity).map(|t| t.0.clone()),
            app.world().get::<ai::Mind>(entity).map(|m| m.dialogue),
        )
    };
    assert_eq!(talk_of(changed), (Some("dialog_after".into()), Some(true)));
    assert_eq!(talk_of(cleared), (None, Some(false)));
    assert_eq!(talk_of(legacy), (Some("dialog_recruit".into()), Some(true)));
}
