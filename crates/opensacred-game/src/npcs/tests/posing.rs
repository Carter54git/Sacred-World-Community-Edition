//! Tests of how an NPC's model waits, veiled, for its first pose (`models::Unposed`).

use super::*;

#[test]
fn an_npc_shows_from_the_frame_after_its_animation_player_takes_its_graph() {
    let mut app = App::new();
    app.add_systems(Update, posed);
    let npc_of = |player| Npc {
        gltf: Handle::default(),
        model: String::new(),
        names: ClipNames::default(),
        graph: None,
        player,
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
    let world = app.world_mut();
    // One whose player has no graph yet, one whose player took its graph a frame before, one of
    // a model with no player, and one whose model has not spawned.
    let waiting = world
        .spawn((npc_of(None), models::Unposed, models::Spawned))
        .id();
    world.spawn((AnimationPlayer::default(), ChildOf(waiting)));
    let player = world.spawn(AnimationPlayer::default()).id();
    let given = world
        .spawn((npc_of(Some(player)), models::Unposed, models::Spawned))
        .id();
    world.entity_mut(player).insert(ChildOf(given));
    let still = world
        .spawn((npc_of(None), models::Unposed, models::Spawned))
        .id();
    let unspawned = world.spawn((npc_of(None), models::Unposed)).id();
    app.update();
    let unposed = |entity| app.world().get::<models::Unposed>(entity).is_some();
    assert!(unposed(waiting));
    assert!(!unposed(given));
    assert!(!unposed(still));
    assert!(unposed(unspawned));
}
