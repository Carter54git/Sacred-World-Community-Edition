//! An NPC's clips at its time's factor (#4114; docs/re/arts.md, "The spells' lock and their
//! objects' tables"; docs/decisions/arts.md, "Effect 15's end restores the time factor"): the
//! value of its last effect 15 (`opensacred_rules::fight::time_factor`, `0x537160`) scales the
//! speed of every clip it plays, as its pace scales its gait (`npcs::refit`), so that the effect
//! 15 of 0 of the stone, the cage and the blood bite freezes it in what it does, its strike's blow
//! held back with its clip, and it goes on where it was as the effect ends; its AI keeps its
//! state, its action and its target. A creature off the timer (`sectors::OffTimer`) plays its
//! clips at a speed of 0, as its update stands. A dying creature's clips keep their speeds, as
//! `0x537160` leaves a dead creature's.

use bevy::animation::graph::AnimationNodeIndex;
use bevy::prelude::*;

use crate::npcs::{Dies, Npc};

/// The speeds of the clips slowed for the frame's advance, each its player, its clip's node and
/// its speed as it was, given back once the clips have advanced.
#[derive(Resource, Default)]
struct Slowed(Vec<(Entity, AnimationNodeIndex, f32)>);

/// Scales the speed of each clip that an NPC under the effect 15 plays by its time's factor, and
/// stops those of one off the timer, just before the clips advance.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn slow(
    mut slowed: ResMut<Slowed>,
    npcs: Query<
        (
            &Npc,
            Option<&crate::effects::Effects>,
            Has<crate::sectors::OffTimer>,
        ),
        Without<Dies>,
    >,
    mut players: Query<&mut AnimationPlayer>,
) {
    slowed.0.clear();
    for (npc, effects, off) in &npcs {
        // Derived from active effect 15 entries so ending a hold inside a ring of frost restores
        // 1.0 instead of leaving `+0x2C9` stuck (docs/decisions/arts.md, "Effect 15's end restores
        // the time factor").
        let factor = match effects {
            _ if off => 0.0,
            Some(effects) if effects.holds(opensacred_rules::fight::TIME) => {
                opensacred_rules::fight::time_factor(&effects.list())
            }
            _ => continue,
        };
        let Some(entity) = npc.player() else {
            continue;
        };
        let Ok(mut player) = players.get_mut(entity) else {
            continue;
        };
        for (&node, active) in player.playing_animations_mut() {
            slowed.0.push((entity, node, active.speed()));
            active.set_speed(active.speed() * factor);
        }
    }
}

/// Gives each clip slowed its speed back once the clips have advanced, so that the code that
/// sets a clip's speed reads and writes its own.
fn give_back(mut slowed: ResMut<Slowed>, mut players: Query<&mut AnimationPlayer>) {
    for (entity, node, speed) in slowed.0.drain(..) {
        if let Ok(mut player) = players.get_mut(entity)
            && let Some(active) = player.animation_mut(node)
        {
            active.set_speed(speed);
        }
    }
}

pub struct NpcTimePlugin;

impl Plugin for NpcTimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Slowed>().add_systems(
            PostUpdate,
            (
                slow.before(bevy::animation::advance_animations),
                give_back
                    .after(bevy::animation::advance_animations)
                    .before(bevy::animation::animate_targets),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn the_effect_15_slows_every_clip_an_npc_plays_one_off_the_timer_stands_and_its_speed_comes_back()
     {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
            NpcTimePlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
        let mut clip = AnimationClip::default();
        clip.set_duration(100.0);
        let clip = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(clip);
        let mut graph = AnimationGraph::new();
        let node = graph.add_clip(clip, 1.0, graph.root);
        let graph = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let mut player = AnimationPlayer::default();
        player.play(node).repeat().set_speed(2.0);
        let player = app
            .world_mut()
            .spawn((player, AnimationGraphHandle(graph)))
            .id();
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect::new(opensacred_rules::fight::TIME, 0.25),
            60.0,
        );
        let npc = app
            .world_mut()
            .spawn((Npc::with_player(player), effects))
            .id();
        let seek = |app: &App| {
            app.world()
                .get::<AnimationPlayer>(player)
                .and_then(|player| player.animation(node))
                .map(|active| (active.seek_time(), active.speed()))
                .unwrap_or_default()
        };
        app.update();
        app.update();
        let (before, _) = seek(&app);
        app.update();
        let (after, speed) = seek(&app);
        // A quarter of its speed of 2 for the frame's 0.1 s, and its speed its own again.
        assert!((after - before - 0.05).abs() < 1e-5, "{before} {after}");
        assert_eq!(speed, 2.0);
        // A dying NPC's clip keeps its speed.
        app.world_mut().entity_mut(npc).insert(Dies::default());
        let (before, _) = seek(&app);
        app.update();
        let (after, _) = seek(&app);
        assert!((after - before - 0.2).abs() < 1e-5, "{before} {after}");
        // So does the clip of one under no effect 15.
        app.world_mut().entity_mut(npc).remove::<Dies>();
        app.world_mut()
            .entity_mut(npc)
            .insert(crate::effects::Effects::default());
        let (before, _) = seek(&app);
        app.update();
        let (after, _) = seek(&app);
        assert!((after - before - 0.2).abs() < 1e-5, "{before} {after}");
        // One off the timer, of no effects, stands in its clip, its speed its own.
        app.world_mut()
            .entity_mut(npc)
            .remove::<crate::effects::Effects>()
            .insert(crate::sectors::OffTimer);
        let (before, _) = seek(&app);
        app.update();
        let (after, speed) = seek(&app);
        assert!((after - before).abs() < 1e-6, "{before} {after}");
        assert_eq!(speed, 2.0);
    }
}
