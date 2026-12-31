//! An NPC's strikes and shots (docs/re/fight.md): one of its attack's clips played once, hitting at
//! its fractions ([`Strikes`], [`strike`]), at its rate ([`clip_rate`]), the clip of a shot of
//! bolts ([`bolt_clip`]), a spider held in its shot ([`hold_shots`]), the pace of a searching
//! creature's clip ([`paced`]), and what ends a strike or a shot ([`StrikeEnded`],
//! [`ShotEnded`]).

use super::*;

/// The rate at which an NPC plays its strike's or shot's clip: its attack speed `attack` times its
/// shot's `chain` and its clip's `share`, or a shot of bolts at its `bolt`'s own rate by its
/// chained attack speed (`0x4DCCF7`–`0x4DCDE3`; docs/re/fight.md, "The archers"), its chain
/// kept from shot to shot as any archer's ("At range: the AI's state 8").
pub(super) fn clip_rate(
    attack: f32,
    chain: f32,
    share: f32,
    bolt: Option<opensacred_rules::arts::Bolt>,
) -> f32 {
    bolt.map_or(attack * chain * share, |bolt| bolt.rate(attack * chain))
}

/// An NPC that strikes at `target` (the attack action 3, `0x4E4CF0`): one of its attack's clips,
/// chosen by `choice`, once, which hits at its fractions (`0x4EA1F0`); or that shoots at it (the
/// action 5, `0x4DCB80`), the clip at its attack speed times its chain's factor (`+0x210`), whose
/// arrow leaves at the frame its clip reaches its first fraction (`0x4DD90E`), or its motion's
/// release, or its bolts under the Seraphim's effects ([`Strikes::bolts`]).
#[derive(Component)]
pub struct Strikes {
    pub(super) target: Entity,
    pub(super) choice: u32,
    /// A shot's factor of its chain, none for a strike.
    pub(super) shot: Option<f32>,
    /// A shot's combat art, whose own arrows it looses (the projectile `+0x18E`), none for a
    /// plain shot ([`Strikes::special`]).
    pub(super) special: Option<arrows::Special>,
    /// A shot's bolts in place of its arrow, by the effect 16 or 17 it holds (#2899): the bolt
    /// whose clip it plays, and the bolt it looses, none where it looses nothing (#3030).
    pub(super) bolt: Option<opensacred_rules::arts::Bolt>,
    pub(super) fires: Option<opensacred_rules::arts::Bolt>,
    /// The clip it plays, its length and the fractions at which it hits, once it plays.
    pub(super) playing: Option<(AnimationNodeIndex, f32, [f32; 2])>,
    /// A shot's share of its clip at which its arrow leaves the bow where its motion's is
    /// repaired (`motions::Releases`), once it plays; none for a strike, a shot of bolts and a
    /// clip whose arrow leaves at its first fraction (docs/decisions/fight.md, "Arrows leave the
    /// bow before it swings aside").
    pub(super) release: Option<f32>,
    /// How many hits it has struck: a shot's one at the first tick past its clip's first
    /// fraction, as the original's action steps, whenever its arrow left.
    pub(super) struck: u8,
    /// Whether a shot's arrow has left.
    pub(super) loosed: bool,
    /// Whether the strike begins its attack, the action's sub-state 0, rather than chaining.
    pub(super) opens: bool,
    /// Whether a shot that plays no clip ([`BoltClip::Kept`]) has seen its start's frame, and the
    /// world's ticks since its bolts left.
    pub(super) begun: bool,
    pub(super) after: u8,
    /// Whether it is a loaded save's, its clip played again from its start with the hits it has
    /// struck (#3759), its start's gunfire not heard again.
    pub(super) resumed: bool,
}

#[cfg(test)]
impl Strikes {
    /// Builds a minimal melee strike targeting `target`, for tests.
    pub(crate) fn for_test(target: Entity) -> Self {
        Self {
            target,
            choice: 0,
            shot: None,
            special: None,
            bolt: None,
            fires: None,
            playing: None,
            release: None,
            struck: 0,
            loosed: false,
            opens: true,
            begun: false,
            after: 0,
            resumed: false,
        }
    }
}

/// An NPC's strike as a save keeps it (#3759): its target by its name, the hits it has struck and
/// its shot's state; a load plays its clip again from its start at its own rate, as the original's
/// load plays the slot in play anew (docs/decisions/fight.md, "Clips at their own rate after a load"), so that a strike saved before its hit hits once and one saved after it hits
/// no more (docs/re/saves.md, "What a load gives back of the doings").
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedStrikes {
    #[serde(with = "crate::names::required")]
    pub(super) target: Entity,
    pub(super) choice: u32,
    pub(super) shot: Option<f32>,
    /// An older save's shot is a plain one.
    #[serde(default)]
    pub(super) special: Option<arrows::Special>,
    pub(super) bolt: Option<opensacred_rules::arts::Bolt>,
    pub(super) fires: Option<opensacred_rules::arts::Bolt>,
    pub(super) struck: u8,
    pub(super) loosed: bool,
    pub(super) opens: bool,
    pub(super) begun: bool,
    pub(super) after: u8,
}

impl MapEntities for SavedStrikes {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

impl crate::doings::Saves for Strikes {
    type Saved = SavedStrikes;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedStrikes> {
        Some(SavedStrikes {
            target: self.target,
            choice: self.choice,
            shot: self.shot,
            special: self.special,
            bolt: self.bolt,
            fires: self.fires,
            struck: self.struck,
            loosed: self.loosed,
            opens: self.opens,
            begun: self.begun,
            after: self.after,
        })
    }

    fn again(saved: SavedStrikes, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            target: crate::names::found(Some(saved.target))?,
            choice: saved.choice,
            shot: saved.shot,
            special: saved.special,
            bolt: saved.bolt,
            fires: saved.fires,
            playing: None,
            release: None,
            struck: saved.struck,
            loosed: saved.loosed,
            opens: saved.opens,
            begun: saved.begun,
            after: saved.after,
            resumed: true,
        })
    }
}

impl Strikes {
    /// A strike at `target`, with the clip `choice` of its attack's.
    pub fn at(target: Entity, choice: u32) -> Self {
        Self {
            target,
            choice,
            shot: None,
            special: None,
            bolt: None,
            fires: None,
            playing: None,
            release: None,
            struck: 0,
            loosed: false,
            opens: false,
            begun: false,
            after: 0,
            resumed: false,
        }
    }

    /// The strike, `opens` where it begins its attack rather than chaining onto one.
    pub fn opening(self, opens: bool) -> Self {
        Self { opens, ..self }
    }

    /// A shot at `target`, with the clip `choice` of its attack's, at its attack speed times
    /// `chain`.
    pub fn shot(target: Entity, choice: u32, chain: f32) -> Self {
        Self {
            shot: Some(chain),
            ..Self::at(target, choice)
        }
    }

    /// The shot, of the combat art `special`, whose own arrows it looses (the action 5 with the
    /// projectile `+0x18E`, `0x4DCB80`; docs/re/fight.md, "The shots' chain").
    pub fn special(self, special: arrows::Special) -> Self {
        Self {
            special: Some(special),
            ..self
        }
    }

    /// A shot of the bolts `bolt`, where it holds the Seraphim's effect 16 or 17 (`0x4DCB80`,
    /// #2899): its bolt's own clip at its own rate where the model has it, else its stand-in or
    /// none ([`BoltClip`]), and the bolts at its first fraction in place of an arrow.
    pub fn bolts(self, bolt: Option<opensacred_rules::arts::Bolt>) -> Self {
        Self {
            bolt,
            fires: bolt,
            ..self
        }
    }

    /// Its bolts of the clip's `bolt`, looses `fires` (`0x4DCD70`, `0x4DD92F`, #3030): with
    /// both effects the effect 16's clip and the effect 17's bolts, and the effect 16's bolt
    /// only while its staff is in the right hand (`0x4DE38C`), none else.
    pub fn firing(self, fires: Option<opensacred_rules::arts::Bolt>) -> Self {
        Self { fires, ..self }
    }

    /// Whether it is a shot, which a call to fight may reach in its course (`ai`, #3313).
    pub fn is_shot(&self) -> bool {
        self.shot.is_some()
    }

    /// Its target `target` from now, an arrow not loosed yet flying at it (`+0x158 := +0x104`,
    /// `0x4DC503`–`0x4DC577`, #3313).
    pub fn retarget(&mut self, target: Entity) {
        self.target = target;
    }

    /// The creature it strikes or shoots at.
    #[cfg(test)]
    pub(crate) fn target(&self) -> Entity {
        self.target
    }

    /// A shot's factor of its chain and its combat art, for the tests of other modules.
    #[cfg(test)]
    pub(crate) fn shot_of(&self) -> Option<(f32, Option<arrows::Special>)> {
        self.shot.map(|chain| (chain, self.special))
    }
}

/// The name of `MOTIONS.PAK`'s record 0, whose fractions a slot that a model lacks takes
/// ([`motions::LACKING`]).
pub(super) const LACKING: &str = motions::LACKING;

/// The clip that a shot of bolts plays (`0x4DCB80`'s sub-state 0 through `0x593320` and the
/// models' clip getter `0x4118B0`; docs/re/motions.md, "Where the model lacks the slot"; #3303).
pub(super) enum BoltClip {
    /// The clip of its slot, at the fractions of its name, or, where the model lacks the slot, of
    /// its first stand-in that the model has (`0x4118B0`, `minds::stand_ins`), at the fractions of
    /// [`LACKING`], together with whether it is a stand-in (factor `1.0`).
    Plays(AnimationNodeIndex, Handle<AnimationClip>, [f32; 2], bool),
    /// None, the slot lacking without a stand-in (the railgun's 164): the clip in play goes on.
    Kept,
}

/// The clip of a shot of `bolt` for an NPC's model ([`BoltClip`]).
pub(super) fn bolt_clip(
    npc: &mut Npc,
    bolt: opensacred_rules::arts::Bolt,
    data: &Npcs,
    (gltfs, graphs): (&Assets<Gltf>, &mut Assets<AnimationGraph>),
) -> BoltClip {
    let fractions = |name: &str| {
        data.hits
            .get(&name.to_ascii_uppercase())
            .copied()
            .unwrap_or_default()
    };
    let Some((node, clip, stand_in)) = slot_clip(npc, bolt.slot(), data, (gltfs, &mut *graphs))
    else {
        return BoltClip::Kept;
    };
    let hits = if stand_in {
        fractions(LACKING)
    } else {
        data.slots
            .get(&npc.model)
            .and_then(|slots| slots.slot(bolt.slot()))
            .map(fractions)
            .unwrap_or_default()
    };
    BoltClip::Plays(node, clip, hits, stand_in)
}

/// Holds each medium spider in its shot (`creature_casts::ShotHeld`, #3697): at each world tick,
/// until less than 0.05 of its standing clip's loop is left, or the clip has ended, then two ticks
/// more (`0x4E55FD`–`0x4E574D`, `opensacred_rules::casts::shot_ends`), after which its cast ends.
pub(super) fn hold_shots(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut held: Query<
        (Entity, &Npc, &mut crate::creature_casts::ShotHeld),
        Without<crate::sectors::OffTimer>,
    >,
    players: Query<(&AnimationPlayer, &AnimationTransitions)>,
    (graphs, clips): (Res<Assets<AnimationGraph>>, Res<Assets<AnimationClip>>),
) {
    if tick.seconds.is_none() {
        return;
    }
    for (entity, npc, mut shot) in &mut held {
        match shot.0 {
            Some(0) => {
                commands
                    .entity(entity)
                    .remove::<crate::creature_casts::ShotHeld>();
            }
            Some(ticks) => shot.0 = Some(ticks - 1),
            None => {
                let share = npc
                    .player
                    .and_then(|player| players.get(player).ok())
                    .zip(npc.graph.as_ref())
                    .and_then(|((player, transitions), graph)| {
                        loop_share(transitions, player, graph, (&graphs, &clips))
                    });
                if opensacred_rules::casts::shot_ends(share.map(|share| 1.0 - share)) {
                    shot.0 = Some(opensacred_rules::casts::SHOT_TICKS_AFTER - 1);
                }
            }
        }
    }
}

/// The share of its loop that an NPC's clip in play has played, its time in its clip over the
/// clip's length, which a shot that plays no clip reads (`0x4DCB80`, #3562).
pub(super) fn loop_share(
    transitions: &AnimationTransitions,
    player: &AnimationPlayer,
    graph: &Clips,
    (graphs, clips): (&Assets<AnimationGraph>, &Assets<AnimationClip>),
) -> Option<f32> {
    let main = transitions.get_main_animation()?;
    let bevy::animation::graph::AnimationNodeType::Clip(clip) =
        &graphs.get(&graph.graph)?.get(main)?.node_type
    else {
        return None;
    };
    let length = clips.get(clip)?.duration();
    let active = player.animation(main)?;
    (length > 0.0).then(|| active.seek_time() / length)
}

/// A creature whose idle handler searches a way to its target as it takes it up after its shot
/// (`0x4F7710` at `0x544217`, `opensacred_rules::minds::searches_after_shot`), which sets its
/// standing clip in play to its pace's rate ([`paced`], #3562).
#[derive(Component)]
pub struct SearchesWay;

/// Sets each searching creature's standing clip in play to its pace's rate, the game's speed
/// times its pace times the clip's own motion factor in `[0.8, 5)`, keeping its place in its loop,
/// where the blend that started it is over (`0x4F75F0` through `0x413610`;
/// `opensacred_rules::minds::search_paces`; docs/re/motions.md, "The rate of the clip in play",
/// #3562): until its next clip starts, as the ice druid's stance loops in 0.5046 s after some of
/// its shots, or any non-standing factored clip already in play past its blend. Before the
/// blend's end the outgoing clip keeps its speed (docs/decisions/motions.md, "Outgoing clip keeps
/// its speed during a blend").
pub(super) fn paced(
    mut commands: Commands,
    searching: Query<(Entity, &Npc), With<SearchesWay>>,
    mut players: Query<(&mut AnimationPlayer, &AnimationTransitions)>,
    speed: Res<hero::GameSpeed>,
    graphs: Option<Res<Assets<AnimationGraph>>>,
    factors: Option<Res<crate::motions::Factors>>,
) {
    for (entity, npc) in &searching {
        commands.entity(entity).remove::<SearchesWay>();
        let (Some(graph), Some(player)) = (&npc.graph, npc.player) else {
            continue;
        };
        let Ok((mut player, transitions)) = players.get_mut(player) else {
            continue;
        };
        let Some(main) = transitions.get_main_animation() else {
            continue;
        };
        if let Some(active) = player.animation_mut(main)
            && minds::search_paces(active.elapsed())
        {
            let stand_in_clip = (npc.names.stand_in
                && graph.attacks.iter().any(|&(node, ..)| node == main))
                || graph
                    .scripted
                    .values()
                    .any(|&(node, _, stand_in)| stand_in && node == main);
            let factor = if stand_in_clip {
                1.0
            } else {
                factors.as_deref().map_or(1.0, |factors| {
                    factors.of_node(graphs.as_deref(), &graph.graph, main)
                })
            };
            bevy::log::debug!("npcs: {entity}'s search sets its clip in play to its pace's rate");
            active.set_speed(speed.0 * npc.pace * factor);
        }
    }
}

/// An NPC whose strike, not a shot, has just played its clip whole: its mind decides whether the
/// next one chains (`ai::pursue`, `opensacred_rules::minds::Mind::ends_strike`, `0x4E4CF0`).
#[derive(Component)]
pub struct StrikeEnded;

/// An NPC whose shot has just ended, standing dormant until its own timer or the hero's look
/// through its gate wakes it (`opensacred_rules::minds::Mind::woken_after_shot`), or a rider's
/// horse, or its group's alarm, and its decisions take it up again (`ai::pursue`); its group's
/// alarm that carries a target and a blow send it to its decision at once (`ai::think`,
/// `ai::raise_alarms`, `ai::struck::turn_on_attackers`, #4370).
#[derive(Component, Default)]
pub struct ShotEnded {
    /// The world's ticks since its wake, none before it.
    pub woken: Option<u8>,
    /// Whether its group's alarm woke it, to take it up at the next tick as the hero's look does
    /// (`0x46B336`).
    pub roused: bool,
}

impl ShotEnded {
    /// Whether it stands dormant still, its AI in the state 0 that its group's alarm reaches
    /// (`0x46B17F`); woken, its idle handler has taken its target up, the AI's state 8.
    pub fn dormant(&self) -> bool {
        self.woken.is_none()
    }
}

/// Plays each striking NPC's attack once, and at the first tick of the world past the clip's
/// first fraction (0.5 for one of 0), or at its end, sends a hit of its share when the target is
/// then within reach; a creature of the heroes' class alone a second, where its clip's second
/// fraction is above 0 or with two weapons whatever the clip (#2748, #3686), as the action steps
/// at the ticks alone (#617); a walk ends the strike (`0x4E4CF0`, `0x4EA1F0`). A shot plays its clip at its attack speed times its chain, and looses its arrow
/// (`arrows::Loose`) at the frame its clip reaches its first fraction, or its motion's repaired
/// release (docs/decisions/fight.md, "Arrows leave the bow before it swings aside"), where the
/// original looses it at the first tick past the fraction, or at the clip's end (`0x4DD90E`),
/// from which tick the shot's end counts here too;
/// a shot of bolts plays its bolt's clip at its own rate, its stand-in where the model lacks it,
/// and sends its bolts in place of the arrow (`bolts::Fire`, `0x4DCB80`, #2899), a railgun's
/// second once what is left of its clip's loop is at most the slot's second fraction
/// (`opensacred_rules::arts::second_bolt_due`, `0x4DE20A`, #4398); one whose model has neither
/// plays nothing, the clip in play going on: the creature's stance, whose fractions are 0, so
/// that its first bolt leaves at the first tick after its start (#3303) and a railgun's second at
/// the first tick after it at which the stance has played 0.6 of its loop (#3562). A shot ends at
/// the second tick after its arrow or its last bolt, whatever is left of its clip, and never at
/// its clip's end, a clip played out before that tick holding its last pose till then
/// (`0x4DCB80`'s sub-state 2, `0x4DFD47`; seen, #3312, #4315), a railgun's at the first after its
/// second bolt (`opensacred_rules::arts::Bolt::ends_after`, #3572), its creature then dormant
/// ([`ShotEnded`]); one that played no clip starts its standing clip anew at the rate 1.0,
/// blended in over 0.2 s from its other node ([`Clips::again`]).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub(super) fn strike(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut strikers: Query<
        (
            Entity,
            &mut Npc,
            &mut Strikes,
            Has<Walk>,
            Option<&mut Transform>,
            &GlobalTransform,
            Option<&fight::Combat>,
            (
                Option<&crate::ai::Mind>,
                Option<&Arms>,
                Option<&crate::crowd::InTheWay>,
                Option<&crate::riding::Seat>,
            ),
        ),
        (
            Without<Dies>,
            Without<crate::making::Knocked>,
            Without<crate::backbreaker::Flung>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    places: Query<(
        &GlobalTransform,
        Option<&hero::Size>,
        Option<&crate::ai::Mind>,
        (
            Option<&fight::Health>,
            Has<Dies>,
            Option<&crate::crowd::InTheWay>,
            Option<&hero::Body>,
        ),
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    (clips, gltfs, mut graphs, data): (
        Res<Assets<AnimationClip>>,
        Res<Assets<Gltf>>,
        ResMut<Assets<AnimationGraph>>,
        Res<Npcs>,
    ),
    (speed, factors, releases): (
        Res<hero::GameSpeed>,
        Res<crate::motions::Factors>,
        Res<crate::motions::Releases>,
    ),
    mut hits: MessageWriter<fight::Hit>,
    (mut shots, mut bolts): (
        MessageWriter<arrows::Loose>,
        MessageWriter<crate::bolts::Fire>,
    ),
    (mut blows, mut fires, mut lines): (
        MessageWriter<crate::sfx::Blow>,
        MessageWriter<crate::sfx::Gunfire>,
        MessageWriter<crate::voices::Speak>,
    ),
) {
    for (entity, mut npc, mut strikes, walking, transform, at, combat, (mind, arms, way, seat)) in
        &mut strikers
    {
        // A shot of bolts takes its bolt's clip, its stand-in or none ([`BoltClip`]).
        let bolt_clip = match (strikes.playing, strikes.bolt) {
            (None, Some(bolt)) => Some(bolt_clip(&mut npc, bolt, &data, (&gltfs, &mut graphs))),
            _ => None,
        };
        let (Some(graph), Some(player)) = (&npc.graph, npc.player) else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player) else {
            continue;
        };
        if walking || graph.attacks.is_empty() {
            commands.entity(entity).remove::<Strikes>();
            continue;
        }
        // Mounted riders turn their mount on every tick while a melee strike (`0x4E65D5`) or
        // standing shot (`0x4DD645`) plays (docs/re/horses.md, "Fighting from horseback").
        if tick.seconds.is_some()
            && (seat.and_then(crate::riding::Seat::ridden).is_some()
                || mind.is_some_and(|mind| mind.rides))
            && let (Some(mut transform), Ok((target, ..))) = (transform, places.get(strikes.target))
        {
            let rider = mind.map_or(0, |mind| mind.creature);
            let mount = seat
                .and_then(crate::riding::Seat::ridden)
                .and_then(|horse| places.get(horse).ok())
                .and_then(|(_, _, horse_mind, _)| horse_mind)
                .map_or(0, |horse_mind| horse_mind.creature);
            let turn = if strikes.shot.is_some() {
                opensacred_rules::horses::MountTurn::Shot
            } else {
                opensacred_rules::horses::MountTurn::Strike
            };
            if let Some(facing) = crate::riding::mount_facing(
                target.translation() - transform.translation,
                turn,
                (rider, mount),
            ) {
                transform.rotation = facing;
            }
        }
        let Some((node, length, fractions)) = strikes.playing else {
            // No clip: its first bolt at the first tick after its start, a railgun's second at the
            // first tick after it at which the clip in play has played 0.6 of its loop, and the
            // shot's end at the first tick after a railgun's second bolt, the second after a BFG's,
            // which starts its standing clip anew at the rate 1.0 (`0x4DCB80`, #3562, #3572).
            if let (Some(BoltClip::Kept), Some(bolt)) = (&bolt_clip, strikes.bolt) {
                if !std::mem::replace(&mut strikes.begun, true) || tick.seconds.is_none() {
                    continue;
                }
                let count = strikes.fires.unwrap_or(bolt).count();
                let struck = u32::from(strikes.struck);
                // The stance's slot has no second fraction (seen: past 0.6 of its loop, #3562).
                let looses = struck == 0
                    || (struck < count
                        && loop_share(&transitions, &player, graph, (&graphs, &clips))
                            .is_some_and(|share| {
                                opensacred_rules::arts::second_bolt_due(share, 0.0)
                            }));
                if looses {
                    bevy::log::debug!(
                        "npcs: {entity} shoots its bolt {struck} in the clip it plays"
                    );
                    strikes.struck += 1;
                    let toward = places
                        .get(strikes.target)
                        .map_or(at.translation(), |(target, ..)| target.translation());
                    if let Some(bolt) = strikes.fires {
                        bolts.write(crate::bolts::Fire {
                            shooter: entity,
                            toward,
                            bolt,
                            only: Some(struck),
                        });
                    }
                } else if struck >= count {
                    strikes.after += 1;
                    if strikes.after >= strikes.fires.unwrap_or(bolt).ends_after() {
                        commands
                            .entity(entity)
                            .remove::<Strikes>()
                            .insert(ShotEnded::default());
                        if let Some(again) = transitions
                            .get_main_animation()
                            .and_then(|main| graph.again(main))
                        {
                            let factor = factors.of_node(Some(&*graphs), &graph.graph, again);
                            transitions
                                .play(
                                    &mut player,
                                    again,
                                    Duration::from_secs_f32(minds::SHOT_END_BLEND),
                                )
                                .repeat()
                                .set_speed(speed.0 * factor);
                        }
                    }
                }
                continue;
            }
            let index = usize::try_from(strikes.choice).unwrap_or(0) % graph.attacks.len();
            let (node, clip, fractions, stand_in) = match bolt_clip {
                Some(BoltClip::Plays(node, clip, fractions, stand_in)) => {
                    (node, clip, fractions, stand_in)
                }
                _ => {
                    let (node, clip, fractions) = graph.attacks[index].clone();
                    (node, clip, fractions, npc.names.stand_in)
                }
            };
            let length = clips.get(&clip).map_or(1.0, AnimationClip::duration);
            // At its attack speed (`0x4E4CF0`), a shot's times its chain (`0x4DCB80`).
            let attack = combat.map_or(1.0, |combat| combat.clip_speed());
            // A riding black rider's shot at twice the rate (`0x4DCDCC`, #2288).
            let doubled = strikes.shot.is_some()
                && mind.is_some_and(|mind| mind.rides && mind.creature == minds::BLACK_RIDER);
            let chain = strikes.shot.unwrap_or(1.0) * if doubled { RIDDEN_SHOT } else { 1.0 };
            // The Dwarf's sword strike that begins its attack at its share (`0x4E5229`, #3353).
            let share = mind.map_or(1.0, |mind| {
                let class = arms.map_or(0, |arms| arms.armed(Some(&*data)).class);
                opensacred_rules::minds::strike_clip_share(mind.creature, class, strikes.opens)
            });
            let rate = clip_rate(attack, chain, share, strikes.bolt);
            // Times its motion's own factor, the bows' and the crossbows' of some types
            // (`0x413610`, #3567); `1.0` for an `0x4118B0` stand-in (`INVALID_MOTION` record 0).
            let factor = if stand_in { 1.0 } else { factors.of(&clip) };
            if factor != 1.0 {
                bevy::log::debug!("npcs: {entity}'s strike takes its motion's own factor {factor}");
            }
            // Blended in over its blend over `rate * npc.time`, its motion's own factor not in it,
            // at most 0.2 s (`0x593320`): a shot's, a gun's none as no creature takes the stance's
            // bit; a strike's, the first of its attack's or a chained one's.
            let gun = arms.is_some_and(|arms| arms.armed(Some(&*data)).gun);
            let wanted = if strikes.shot.is_some() {
                opensacred_rules::minds::shot_blend(strikes.bolt, gun, false)
            } else {
                opensacred_rules::minds::strike_blend(strikes.opens)
            };
            let blend = opensacred_rules::arts::clip_blend(wanted, rate * npc.time);
            // Outgoing clip keeps its own speed during the fade (docs/decisions/motions.md,
            // "Outgoing clip keeps its speed during a blend").
            transitions
                .play(&mut player, node, Duration::from_secs_f32(blend))
                .set_speed(speed.0 * rate * factor);
            strikes.playing = Some((node, length.max(0.01), fractions));
            strikes.release = releases
                .of(&clip)
                .filter(|_| strikes.shot.is_some() && !gun && strikes.bolt.is_none());
            // A shot's clip that starts fires a gun held (`0x4DD1FE`, `0x4DF442`; #1963), which
            // strikes at once (`0x4DD331`, `0x4EA6FD`); one of bolts fires none.
            if strikes.shot.is_some() && strikes.bolt.is_none() && !strikes.resumed {
                fires.write(crate::sfx::Gunfire { shooter: entity });
                if gun {
                    blows.write(crate::sfx::Blow::Swing {
                        striker: entity,
                        air: None,
                    });
                    hits.write(fight::Hit {
                        fixed: None,
                        kind: fight::Kind::Plain,
                        word: fight::Word::None,
                        ward: false,
                        object: false,
                        weapon: None,
                        attacker: entity,
                        target: strikes.target,
                        share: npc.hits.share,
                        ranged: true,
                        art: None,
                    });
                }
            }
            strikes.resumed = false;
            continue;
        };
        let Some(active) = player.animation(node) else {
            commands.entity(entity).remove::<Strikes>();
            continue;
        };
        let done = active.seek_time() / length;
        // At a tick, or for a strike as the clip ends between two, which the next tick's thought
        // then sees, a shot's at a tick alone (`0x4DD8DF`, #4315); a second hit for a creature of
        // the heroes' class alone, with two weapons whatever the clip (`0x4EA1F0`, `0x4E726C`,
        // #2748, #3686); the first marked whether or not the target is within reach
        // (`0x4EA304`), so that one beyond it takes nothing that swing.
        let shot = strikes.shot.is_some();
        // A shot's bolts, each at its own tick: the first at the first fraction, a railgun's
        // second once its second fraction is left (`0x4DE20A`, #4398).
        let shot_bolt = strikes.fires.or(strikes.bolt);
        let count = shot_bolt.map_or(1, opensacred_rules::arts::Bolt::count);
        let due = opensacred_rules::minds::strike_steps(
            shot,
            tick.seconds.is_some(),
            active.is_finished(),
        ) && match (strikes.shot, strikes.struck) {
            (Some(_), 0) => opensacred_rules::minds::looses(fractions[0], done),
            (Some(_), struck) => {
                u32::from(struck) < count
                    && opensacred_rules::arts::second_bolt_due(done, fractions[1])
            }
            (None, struck) => opensacred_rules::minds::hit_due(
                fractions,
                struck,
                done,
                npc.hits.class,
                mind.is_some_and(|mind| mind.class == minds::HEROES_CLASS),
            ),
        };
        // A shot's arrow leaves the bow at the frame its clip reaches its first fraction or its
        // repaired release, not at the tick after (docs/decisions/fight.md, "Arrows leave the bow
        // before it swings aside"); at the clip's end at the latest.
        let release = strikes
            .release
            .unwrap_or_else(|| opensacred_rules::minds::loose_at(fractions[0]));
        let gun = arms.is_some_and(|arms| arms.armed(Some(&*data)).gun);
        let looses = strikes.shot.is_some()
            && !gun
            && strikes.bolt.is_none()
            && !strikes.loosed
            && (due || done >= release);
        if looses {
            strikes.loosed = true;
            blows.write(crate::sfx::Blow::Shot { shooter: entity });
            // Every bow or crossbow arrow release speaks `ATTACK` (`0x4DF06C` in `0x4DCB80`);
            // guns and bolts speak none.
            lines.write(crate::voices::Speak {
                speaker: entity,
                group: crate::voices::ATTACK,
            });
            shots.write(arrows::Loose {
                shooter: entity,
                target: strikes.target,
                at: None,
                special: strikes.special,
            });
        }
        if due && strikes.shot.is_some() {
            let only = u32::from(strikes.struck);
            strikes.struck += 1;
            if strikes.bolt.is_some() {
                // Its bolt of this tick toward its target's place (the FX events of `0x4DCB80`),
                // none where it looses none (#3030).
                let toward = places
                    .get(strikes.target)
                    .map_or(at.translation(), |(target, ..)| target.translation());
                if let Some(bolt) = strikes.fires {
                    bolts.write(crate::bolts::Fire {
                        shooter: entity,
                        toward,
                        bolt,
                        only: Some(only),
                    });
                }
            }
        } else if due {
            strikes.struck += 1;
            let size = mind.map_or(minds::SIZE, |mind| mind.size());
            let attacker_level = way.and_then(|way| way.level);
            // Skip both swing sound and hit if the target is dead or on another floor
            // (`0x4EA3F0`, `0x4EA48A`, `0x4EA6FD`).
            let reaches = places.get(strikes.target).is_ok_and(
                |(target, hero, other, (health, dead, target_way, body))| {
                    if dead || health.is_some_and(|health| health.current == 0) {
                        return false;
                    }
                    let target_level = body
                        .map(hero::Body::level)
                        .unwrap_or_else(|| target_way.and_then(|way| way.level));
                    if target_level != attacker_level {
                        return false;
                    }
                    let other = hero
                        .map(|hero| hero.0)
                        .or_else(|| other.map(|mind| mind.size()))
                        .unwrap_or(minds::SIZE);
                    // Its reach the mean of their sizes (`0x4DBC60`, #677).
                    minds::hit_lands(
                        (target.translation() - at.translation())
                            .with_y(0.0)
                            .length(),
                        minds::reach(size, other),
                        false,
                        mind.is_some_and(|mind| mind.big),
                    )
                },
            );
            if reaches {
                // The swing within reach (`0x4EA6FD`, #712).
                blows.write(crate::sfx::Blow::Swing {
                    striker: entity,
                    air: None,
                });
                hits.write(fight::Hit {
                    fixed: None,
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: false,
                    object: false,
                    weapon: None,
                    attacker: entity,
                    target: strikes.target,
                    share: npc.hits.share,
                    ranged: false,
                    art: None,
                });
            }
        }
        // A shot's ticks after its arrow or its last bolt, the tick that loosed it aside; a
        // strike ends with its clip, a shot at the second of them alone, a railgun's at the first
        // (`0x4DFD47`, `0x4DE20A`, #4315, #4398).
        if shot && u32::from(strikes.struck) >= count && !due && tick.seconds.is_some() {
            strikes.after += 1;
        }
        let ends_after = shot.then(|| {
            shot_bolt.map_or(
                opensacred_rules::minds::SHOT_ENDS_AFTER,
                opensacred_rules::arts::Bolt::ends_after,
            )
        });
        if opensacred_rules::minds::strike_ends(ends_after, strikes.after, active.is_finished()) {
            let mut ended = commands.entity(entity);
            ended.remove::<Strikes>();
            if shot {
                ended.insert((ShotEnded::default(), ShotClipEnded));
            } else {
                ended.insert(StrikeEnded);
            }
        }
    }
}
