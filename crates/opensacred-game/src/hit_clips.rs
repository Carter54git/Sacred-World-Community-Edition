//! The struck creature's hit clip over the clip in play (#3637; docs/re/fight.md, "The struck
//! creature's hit clip"; docs/re/motions.md, "A clip over the clip in play"): a blow that leaves
//! a creature alive (`fight::Struck`, `0x534FAB`) and a knock above 10 (`making::hit_clip`)
//! play its slot 175 once at three times the rate, a Granny control of its own laid over the
//! clip in play and the controls before it (`0x593770`, [`Control`], #4415), its weight rising
//! from 0.25, 0.1 for the heroes' class (`opensacred_rules::arts::hit_clip_weight`); a clip
//! started after it hides it by its own blend. None plays on a creature casting or deaf, held or
//! riding, nor on the hero but standing idle; an NPC walking that a shot strikes from farther
//! than 300 stops instead (`0x5358E0`–`0x53594E`, **seen**, #4387). Two asked in one frame, the
//! cannon's and the Daemon's blast's (`0x5178C9`, `0x5B1F6C`), move the pose by `1 − (1 − w)²`.

use bevy::prelude::*;
use opensacred_rules::arts::{HEROES_HIT_CLIP_WEIGHT, HIT_CLIP_RATE, HIT_CLIP_WEIGHT};
use opensacred_rules::minds::HEROES_CLASS;

use crate::fight::Struck;
use crate::frame::{Playing, Unpaused};
use crate::game::AppState;

/// A creature's hit clip asked this frame, with its weight at its start
/// ([`opensacred_rules::arts::HIT_CLIP_WEIGHT`]) and how many were asked, each a control laid over
/// the last ([`ask_clip`]).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct HitClipAsked {
    pub(crate) weight: f32,
    pub(crate) layers: u8,
}

/// Asks the hit clip of `creature` from the weight `weight`: a second ask in the same frame lays a
/// second over it, as each call of `0x593770` adds a control (the cannon's strike, the Daemon's
/// blast; #3708).
pub(crate) fn ask_clip(commands: &mut Commands, creature: Entity, weight: f32) {
    commands
        .entity(creature)
        .entry::<HitClipAsked>()
        .and_modify(|mut asked| asked.layers = asked.layers.saturating_add(1))
        .or_insert(HitClipAsked { weight, layers: 1 });
}

/// How far, in the world's units, a ranged weapon's shot strikes a walking NPC from for it to stop
/// rather than play its hit clip (`0x5358E0`).
const STOPS_FROM: f32 = 300.0;

/// A creature's hit clip's nodes in its animation graph, one for each control that plays at once
/// ([`Control`]), and its clip.
#[derive(Clone, Debug)]
pub(crate) struct HitNodes {
    /// The nodes, each of the clip, as many as have played at once.
    nodes: Vec<AnimationNodeIndex>,
    /// The hit clip, of the model's slot 175.
    clip: Handle<AnimationClip>,
}

impl HitNodes {
    /// The nodes of `clip`, the first `first`, which the graph holds already.
    pub(crate) fn new(first: AnimationNodeIndex, clip: Handle<AnimationClip>) -> Self {
        Self {
            nodes: vec![first],
            clip,
        }
    }

    /// A node that none of the controls `busy` plays, one added to `graph` where all do, as each
    /// call of `0x593770` adds a control however many play.
    fn free(
        &mut self,
        busy: &[Control],
        graph: &Handle<AnimationGraph>,
        graphs: &mut Assets<AnimationGraph>,
    ) -> Option<AnimationNodeIndex> {
        if let Some(&node) = self
            .nodes
            .iter()
            .find(|&&node| busy.iter().all(|control| control.node != node))
        {
            return Some(node);
        }
        let mut graph = graphs.get_mut(graph)?;
        let root = graph.root;
        let node = graph.add_clip(self.clip.clone(), 1.0, root);
        self.nodes.push(node);
        Some(node)
    }
}

/// A hit clip's control playing over a creature's clip in play (`0x593770`).
#[derive(Debug)]
struct Control {
    /// The node of the hit clip it plays.
    node: AnimationNodeIndex,
    /// Its weight at its start ([`HitClipAsked::weight`]).
    start: f32,
    /// The asks of one frame it lays ([`HitClipAsked::layers`]).
    layers: u8,
    /// The seconds since its start.
    seconds: f32,
    /// The clip in play as it started.
    over: Option<AnimationNodeIndex>,
    /// The last clip started after it, once its blend has begun to weigh.
    hider: Option<AnimationNodeIndex>,
    /// The share of it that the blends of the clips started after it leave shown, from 1.
    shown: f32,
}

/// The hit clips' controls playing over a creature's clip in play, each laid over those started
/// before it.
#[derive(Component, Debug)]
struct Layered {
    /// The entity of the creature's animation player.
    player: Entity,
    /// The controls, the earliest first.
    controls: Vec<Control>,
}

/// The weights of clip nodes laid in order over the pose of the graph's other clips, which weigh
/// `others` in all, each moving the pose so far by its share of `shares` toward its own, as Granny
/// lays each control of a weight below 1 over the pose so far (`0x10007420`): the graph
/// normalises its clips' weights, so the node `i` weighs `T · s_i · ∏_{j>i} (1 − s_j)` and the
/// others `T · ∏ (1 − s_j)`, `T = others / ∏ (1 − s_j)`; one share `s` weighs `s · others /
/// (1 − s)`.
fn laid_weights(shares: &[f32], others: f32) -> Vec<f32> {
    let shares: Vec<f32> = shares
        .iter()
        .map(|share| share.clamp(0.0, 1.0 - f32::EPSILON))
        .collect();
    let rest: f32 = shares.iter().map(|share| 1.0 - share).product();
    let whole = others / rest;
    (0..shares.len())
        .map(|i| {
            let over: f32 = shares[i + 1..].iter().map(|share| 1.0 - share).product();
            whole * shares[i] * over
        })
        .collect()
}

/// The share of the pose that `layers` controls of the weight `weight` each take, laid one over
/// the other: `1 − (1 − w)^layers`.
fn layered_share(weight: f32, layers: u8) -> f32 {
    1.0 - (1.0 - weight).powi(i32::from(layers.max(1)))
}

/// What a blow's struck creature is and does, by which it plays its hit clip or not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Struckee {
    alive: bool,
    /// Whether it holds `+0x200` bit `0x10`: it casts, or a script's wait, its emergence or its
    /// talk with the hero holds the bit (`opensacred_rules::minds::Mind::deaf`).
    spared: bool,
    held: bool,
    rides: bool,
    /// Whether it is the hero, and whether the hero stands idle (the AI's state 0, its action 0).
    hero: Option<bool>,
    heroes_class: bool,
    /// Whether it is an NPC that walks, struck from farther than [`STOPS_FROM`] by a ranged
    /// weapon's shot.
    shot_walking: bool,
}

/// What a blow does to its struck creature ([`blow_does`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reaction {
    /// It stops its walk and plays no hit clip.
    Stops,
    /// It plays its hit clip, of this weight at its start.
    Plays(f32),
}

/// What a blow does to its struck creature, none where it does nothing (the event 5's handler,
/// `0x534FAB`–`0x535986`), in the handler's order: nothing where the blow left it dead, it holds
/// `+0x200` bit `0x10` (`0x534FB2`), is held or rides, or is the hero not standing idle (`0x53588F`–`0x5358DA`);
/// else, walking and shot from afar, it stops (`0x5358E0`–`0x53594E`); else its hit clip, of the
/// weight 0.1 for the heroes' class.
fn blow_does(struck: Struckee) -> Option<Reaction> {
    let free = struck.alive
        && !struck.spared
        && !struck.held
        && !struck.rides
        && struck.hero.is_none_or(|idle| idle);
    if !free {
        return None;
    }
    if struck.shot_walking {
        return Some(Reaction::Stops);
    }
    Some(Reaction::Plays(if struck.heroes_class {
        HEROES_HIT_CLIP_WEIGHT
    } else {
        HIT_CLIP_WEIGHT
    }))
}

/// Asks the hit clip of each creature that a blow left alive and that plays one, or stops the
/// walk of one shot from afar ([`blow_does`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(crate) fn ask(
    mut commands: Commands,
    mut blows: MessageReader<Struck>,
    creatures: Query<(
        Option<&crate::fight::Health>,
        Option<&crate::ai::Mind>,
        Has<crate::creature_casts::Casting>,
        Option<&crate::creature_arts::Makes>,
        Has<crate::npcs::Dies>,
        Option<&crate::hero::Body>,
        Has<crate::npcs::Walk>,
    )>,
    places: Query<&GlobalTransform>,
    heroes: Query<
        (
            Has<crate::attack::Attack>,
            Has<crate::attack::Striking>,
            Option<&crate::hero_defence::Defending>,
            Has<crate::making::Making>,
            Has<crate::fight::Downed>,
            Option<&crate::riding::Seat>,
        ),
        With<crate::hero::Body>,
    >,
    knock_held: Query<(), With<crate::knock_down::KnockHeld>>,
    arts: Query<(&crate::making::Making, &crate::making::Playing)>,
) {
    for blow in blows.read() {
        let Ok((health, mind, casting, makes, dies, body, walks)) = creatures.get(blow.target)
        else {
            continue;
        };
        // A walking NPC that a ranged weapon's shot strikes from afar stops and stands, and plays
        // no hit clip, where nothing before holds it (`0x5358E0`–`0x53594E`; seen: a goblin shot
        // by the Seraphim from 762 to 966 stood two ticks and came on again, #3708, #4387).
        let from_afar = blow.shooter.is_some_and(|shooter| {
            places
                .get(shooter)
                .ok()
                .zip(places.get(blow.target).ok())
                .is_some_and(|(shooter, target)| {
                    (target.translation() - shooter.translation()).xz().length() > STOPS_FROM
                })
        });
        let hero = body.map(|body| {
            body.moving().is_none()
                && heroes.get(blow.target).is_ok_and(
                    |(attack, striking, defending, making, downed, seat)| {
                        let defending =
                            defending.is_some_and(crate::hero_defence::Defending::plays);
                        !(attack || striking || defending || making || downed)
                            && seat.and_then(crate::riding::Seat::ridden).is_none()
                    },
                )
        });
        let struck = Struckee {
            alive: !dies && health.is_none_or(|health| health.current > 0),
            // `+0x200` bit `0x10`: a cast's, a creature art's, a deaf mind's, or a hero art's that
            // sets it (`0x534FB2`).
            spared: casting
                || makes.is_some_and(crate::creature_arts::Makes::bars_walks)
                || mind.is_some_and(|mind| mind.thinks.deaf())
                || arts
                    .get(blow.target)
                    .is_ok_and(|(making, playing)| playing.holds_bit(making.art)),
            // The hero held by a knock-back as a creature held (`0x53588F`, #4147).
            held: mind.is_some_and(|mind| mind.held()) || knock_held.contains(blow.target),
            rides: mind.is_some_and(|mind| mind.rides),
            hero,
            heroes_class: hero.is_some() || mind.is_some_and(|mind| mind.class == HEROES_CLASS),
            shot_walking: walks && body.is_none() && from_afar,
        };
        match blow_does(struck) {
            Some(Reaction::Stops) => {
                debug!("hit clips: {} stops, shot from afar", blow.target);
                commands
                    .entity(blow.target)
                    .remove::<crate::npcs::Walk>()
                    .insert(crate::npcs::Halted);
            }
            Some(Reaction::Plays(weight)) => ask_clip(&mut commands, blow.target, weight),
            None => {}
        }
    }
}

/// Starts each hit clip asked as a control of its own over those playing: its node's clip once
/// from its start at three times the rate by the game's speed and its motion's own factor
/// (`0x593770`), the hero's of its own clips and an NPC's of its graph, a node added to the graph
/// where every node plays ([`HitNodes::free`]); none where the model lacks the slot 175.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn start(
    mut commands: Commands,
    mut asked: Query<(
        Entity,
        &HitClipAsked,
        Option<&mut crate::npcs::Npc>,
        Option<&mut Layered>,
    )>,
    heroes: Query<(), With<crate::hero::Body>>,
    (mut hero_clips, data, speed, factors): (
        Option<ResMut<crate::hero::Clips>>,
        Option<Res<crate::npcs::Npcs>>,
        Res<crate::hero::GameSpeed>,
        Res<crate::motions::Factors>,
    ),
    (gltfs, mut graphs): (
        Res<Assets<bevy::gltf::Gltf>>,
        ResMut<Assets<AnimationGraph>>,
    ),
    mut players: Query<(&mut AnimationPlayer, &AnimationTransitions)>,
) {
    for (entity, asked, npc, mut layered) in &mut asked {
        commands.entity(entity).remove::<HitClipAsked>();
        let layer = if heroes.contains(entity) {
            hero_clips
                .as_deref_mut()
                .and_then(crate::hero::Clips::hit_layer)
        } else {
            npc.zip(data.as_deref()).and_then(|(npc, data)| {
                crate::npcs::hit_layer(npc.into_inner(), data, (&gltfs, &mut graphs))
            })
        };
        let Some((player_entity, graph, hit)) = layer else {
            continue;
        };
        let Ok((mut player, transitions)) = players.get_mut(player_entity) else {
            continue;
        };
        let playing = layered
            .as_deref()
            .filter(|layered| layered.player == player_entity)
            .map_or(&[][..], |layered| layered.controls.as_slice());
        let Some(node) = hit.free(playing, &graph, &mut graphs) else {
            continue;
        };
        let rate = speed.0 * HIT_CLIP_RATE * factors.of(&hit.clip);
        debug!(
            "hit clips: {entity}'s hit clip over its clip in play from the weight {} at the rate \
             {rate}, {} laid, over {} playing",
            asked.weight,
            asked.layers,
            playing.len()
        );
        player
            .start(node)
            .set_repeat(bevy::animation::RepeatAnimation::Never)
            .set_speed(rate)
            .set_weight(0.0)
            .replay();
        let control = Control {
            node,
            start: asked.weight,
            layers: asked.layers,
            seconds: 0.0,
            over: transitions.get_main_animation(),
            hider: None,
            shown: 1.0,
        };
        match layered.as_deref_mut() {
            Some(layered) if layered.player == player_entity => layered.controls.push(control),
            _ => {
                commands.entity(entity).insert(Layered {
                    player: player_entity,
                    controls: vec![control],
                });
            }
        }
    }
}

/// Lays each hit clip's control over its creature's clip in play at each frame, over those started
/// before it, its share of the pose rising from its weight at its start
/// ([`opensacred_rules::arts::hit_clip_weight`]); a clip started after it hides it as that clip
/// blends in, its weight rising from 0 to 1 over its own blend. A control ends with its clip, or
/// once hidden.
fn lay(
    mut commands: Commands,
    time: Res<Time>,
    mut layered: Query<(Entity, &mut Layered)>,
    mut players: Query<(&mut AnimationPlayer, &AnimationTransitions)>,
) {
    let dt = time.delta_secs();
    for (entity, mut layered) in &mut layered {
        let Ok((mut player, transitions)) = players.get_mut(layered.player) else {
            commands.entity(entity).remove::<Layered>();
            continue;
        };
        let main = transitions.get_main_animation();
        let main_weight = main
            .and_then(|main| player.animation(main))
            .map_or(0.0, bevy::animation::ActiveAnimation::weight);
        layered.controls.retain_mut(|control| {
            control.seconds += dt;
            if main != control.over {
                if control.hider == main {
                    control.shown = control.shown.min(1.0 - main_weight);
                } else {
                    // A clip started this frame weighs 1 until `advance_transitions` gives it its
                    // blend's share, from the next frame on.
                    control.hider = main;
                }
            }
            let finished = player
                .animation(control.node)
                .is_none_or(bevy::animation::ActiveAnimation::is_finished);
            let ends = finished || control.shown <= 0.0;
            if ends {
                player.stop(control.node);
            }
            !ends
        });
        if layered.controls.is_empty() {
            commands.entity(entity).remove::<Layered>();
            continue;
        }
        let others: f32 = player
            .playing_animations()
            .filter(|&(&node, _)| layered.controls.iter().all(|control| control.node != node))
            .map(|(_, active)| active.weight())
            .sum();
        let shares: Vec<f32> = layered
            .controls
            .iter()
            .map(|control| {
                let one = opensacred_rules::arts::hit_clip_weight(control.start, control.seconds);
                layered_share(one, control.layers) * control.shown
            })
            .collect();
        for (control, weight) in layered.controls.iter().zip(laid_weights(&shares, others)) {
            if let Some(active) = player.animation_mut(control.node) {
                active.set_weight(weight);
            }
        }
    }
}

pub struct HitClipsPlugin;

impl Plugin for HitClipsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (ask.after(crate::fight::resolve), start, lay)
                .chain()
                .before(crate::frame::Step::Sectors)
                .in_set(Playing)
                .in_set(Unpaused)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layered_clip_moves_the_pose_by_its_share() {
        // Against others of 1 in all, a share of 0.25 weighs a third, so that a value of the
        // others' 0 and its 1 blends to 0.25, as the graph's normalised blend gives it.
        let weight = laid_weights(&[0.25], 1.0)[0];
        assert!((weight - 1.0 / 3.0).abs() < 1e-6);
        assert!((weight / (1.0 + weight) - 0.25).abs() < 1e-6);
        // Two others fading across each other weigh 1.5 in all.
        let weight = laid_weights(&[0.1], 1.5)[0];
        assert!((weight / (1.5 + weight) - 0.1).abs() < 1e-6);
        assert_eq!(laid_weights(&[0.0], 1.0), [0.0]);
        assert!(laid_weights(&[1.0], 1.0)[0] > 1e6);
        assert!(laid_weights(&[], 1.0).is_empty());
    }

    #[test]
    fn a_later_control_is_laid_over_the_pose_an_earlier_one_moved() {
        // The first moves the others' pose by 0.3, the second that pose by 0.2: the first keeps
        // 0.3 · 0.8 of the pose, the second 0.2, the others 0.7 · 0.8.
        let weights = laid_weights(&[0.3, 0.2], 1.5);
        let whole = 1.5 + weights[0] + weights[1];
        assert!((weights[0] / whole - 0.3 * 0.8).abs() < 1e-6);
        assert!((weights[1] / whole - 0.2).abs() < 1e-6);
        assert!((1.5 / whole - 0.7 * 0.8).abs() < 1e-6);
    }

    #[test]
    fn a_clip_started_after_a_control_hides_it_by_its_own_blend() {
        use bevy::animation::transition::advance_transitions;
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;
        let node = AnimationNodeIndex::new;
        let hit = node(5);
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut player, node(0), Duration::ZERO);
        player.start(hit).set_weight(0.0);
        let player = world.spawn((player, transitions)).id();
        let creature = world
            .spawn(Layered {
                player,
                controls: vec![Control {
                    node: hit,
                    start: 0.25,
                    layers: 1,
                    seconds: 0.0,
                    over: Some(node(0)),
                    hider: None,
                    shown: 1.0,
                }],
            })
            .id();
        let frame = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system_once(advance_transitions).ok();
            world.run_system_once(lay).ok();
        };
        let shown = |world: &World| {
            world
                .get::<Layered>(creature)
                .and_then(|layered| layered.controls.first())
                .map(|control| control.shown)
        };
        frame(&mut world, 0.0);
        let weight = world
            .get::<AnimationPlayer>(player)
            .and_then(|player| player.animation(hit))
            .map(bevy::animation::ActiveAnimation::weight);
        assert!(weight.is_some_and(|weight| (weight - 1.0 / 3.0).abs() < 1e-6));
        // The idle gives way to another clip over a second: the hit clip is shown as the other
        // is not yet, and hidden once it is.
        let mut players = world.query::<(&mut AnimationPlayer, &mut AnimationTransitions)>();
        if let Ok((mut animations, mut transitions)) = players.get_mut(&mut world, player) {
            transitions.play(&mut animations, node(1), Duration::from_secs(1));
        }
        frame(&mut world, 0.0);
        assert_eq!(shown(&world), Some(1.0));
        frame(&mut world, 0.25);
        assert!(shown(&world).is_some_and(|shown| (shown - 0.75).abs() < 1e-4));
        frame(&mut world, 0.25);
        assert!(shown(&world).is_some_and(|shown| (shown - 0.5).abs() < 1e-4));
        frame(&mut world, 0.6);
        assert!(world.get::<Layered>(creature).is_none());
        assert!(
            world
                .get::<AnimationPlayer>(player)
                .is_some_and(|player| player.animation(hit).is_none())
        );
    }

    #[test]
    fn a_blow_takes_a_node_no_control_plays_and_adds_one_where_all_do() {
        let mut graphs = Assets::<AnimationGraph>::default();
        let (graph, first) = AnimationGraph::from_clip(Handle::default());
        let graph = graphs.add(graph);
        let mut hit = HitNodes::new(first, Handle::default());
        let control = |node| Control {
            node,
            start: 0.25,
            layers: 1,
            seconds: 0.0,
            over: None,
            hider: None,
            shown: 1.0,
        };
        assert_eq!(hit.free(&[], &graph, &mut graphs), Some(first));
        let second = hit.free(&[control(first)], &graph, &mut graphs);
        assert!(second.is_some_and(|second| second != first));
        let Some(second) = second else { return };
        // The first's control ended: its node plays the next.
        assert_eq!(
            hit.free(&[control(second)], &graph, &mut graphs),
            Some(first)
        );
        let third = hit.free(&[control(first), control(second)], &graph, &mut graphs);
        assert!(third.is_some_and(|third| third != first && third != second));
        assert_eq!(hit.nodes.len(), 3);
    }

    #[test]
    fn two_clips_of_one_frame_move_the_pose_as_two_controls_laid_over_each_other() {
        assert!((layered_share(0.25, 1) - 0.25).abs() < 1e-6);
        assert!((layered_share(0.25, 2) - 0.4375).abs() < 1e-6);
        assert!((layered_share(0.1, 0) - 0.1).abs() < 1e-6);
        // Two asks in one frame make one request of two layers.
        let mut world = World::new();
        let creature = world.spawn_empty().id();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, &world);
            ask_clip(&mut commands, creature, 0.25);
            ask_clip(&mut commands, creature, 0.25);
        }
        queue.apply(&mut world);
        assert_eq!(
            world.get::<HitClipAsked>(creature),
            Some(&HitClipAsked {
                weight: 0.25,
                layers: 2
            })
        );
    }

    #[test]
    fn a_blow_plays_the_hit_clip_on_whom_it_leaves_alive_and_free_or_stops_one_shot_walking() {
        let npc = Struckee {
            alive: true,
            ..Struckee::default()
        };
        assert_eq!(blow_does(npc), Some(Reaction::Plays(0.25)));
        assert_eq!(
            blow_does(Struckee {
                heroes_class: true,
                ..npc
            }),
            Some(Reaction::Plays(0.1))
        );
        // Walking, shot from afar, it stops and plays none.
        let shot = Struckee {
            shot_walking: true,
            ..npc
        };
        assert_eq!(blow_does(shot), Some(Reaction::Stops));
        // Dead, casting or deaf, held or riding: none.
        for none in [
            Struckee {
                alive: false,
                ..npc
            },
            Struckee {
                spared: true,
                ..npc
            },
            Struckee { held: true, ..npc },
            Struckee { rides: true, ..npc },
        ] {
            assert_eq!(blow_does(none), None, "{none:?}");
        }
        // Those tests come before the stop: one held, walking and shot from afar keeps its walk
        // (#4387), and so does one dead, casting or deaf, or riding.
        for kept in [
            Struckee { held: true, ..shot },
            Struckee {
                alive: false,
                ..shot
            },
            Struckee {
                spared: true,
                ..shot
            },
            Struckee {
                rides: true,
                ..shot
            },
        ] {
            assert_eq!(blow_does(kept), None, "{kept:?}");
        }
        // The hero standing idle alone, at 0.1.
        let hero = Struckee {
            hero: Some(true),
            heroes_class: true,
            ..npc
        };
        assert_eq!(blow_does(hero), Some(Reaction::Plays(0.1)));
        assert_eq!(
            blow_does(Struckee {
                hero: Some(false),
                ..hero
            }),
            None
        );
    }

    #[test]
    fn a_creature_making_an_art_of_the_bit_0x10_is_spared_its_hit_clip() {
        // docs/re/fight.md, "A strike at a holder of the bit `0x10`" (#5482): an ice druid making
        // 1018 holds `+0x200` bit `0x10` (`Makes::bars_walks`) and plays no hit clip, whereas a
        // strike art like 1059 does not spare it.
        let run = |makes: Option<crate::creature_arts::Makes>| {
            let mut app = App::new();
            app.add_message::<Struck>().add_systems(Update, ask);
            let attacker = app.world_mut().spawn_empty().id();
            let mut creature = app.world_mut().spawn(crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            });
            if let Some(makes) = makes {
                creature.insert(makes);
            }
            let target = creature.id();
            app.world_mut().write_message(Struck {
                target,
                attacker: Some(attacker),
                damage: 5,
                health: 45,
                most: 50,
                shooter: None,
                through: Some([5.0, 0.0, 0.0, 0.0]),
            });
            app.update();
            app.world().get::<HitClipAsked>(target).is_some()
        };
        assert!(!run(Some(crate::creature_arts::Makes::for_test(
            1018,
            Entity::PLACEHOLDER,
            true
        ))));
        assert!(run(Some(crate::creature_arts::Makes::for_test(
            1059,
            Entity::PLACEHOLDER,
            false
        ))));
        assert!(run(None));
    }
}
