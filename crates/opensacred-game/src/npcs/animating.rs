//! An NPC's clips: the names of those it plays ([`ClipNames`]) and of its dying ones
//! ([`dying_names`], [`dying_choice`]), its animation graph ([`Clips`], [`animate`], [`posed`]), the
//! clips that start it or raise it ([`first_clip`], [`rise_from`]), the attacks' clips' hit
//! fractions ([`hit_fractions`], [`hit_points`]), the scripts' clips ([`script_clips`],
//! [`slot_clip`], [`hit_layer`]), the big demons' emerging ([`turn_emerged`],
//! [`big_demons_stand`]) and the jugglers' instruments ([`Plays`], [`instrument`]).
//!
//! An NPC plays the clip of its model that the client plays standing, by the class of what it holds
//! (`motions`; docs/re/motions.md).

use super::*;
use crate::fixed_step::LoadTracked as _;

/// The clips an NPC plays, by name (`motions`): standing, walking where a script sends it,
/// running where it flees, and its fight stance where its model has one
/// (`motions::Slots::stance`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct ClipNames {
    pub(super) stand: Option<String>,
    pub(super) walk: Option<String>,
    pub(super) run: Option<String>,
    /// Whether `0x5467A0(1)` fell back from walk to run slots 40 to 42, overwriting gait `+0x1F8`
    /// to 2 (`motions::gait_speeds`).
    #[serde(default)]
    pub(super) walk_runs: bool,
    /// Whether `0x5467A0(2)` fell back from run to walk slots 27 to 29, overwriting gait `+0x1F8`
    /// to 1 (`motions::gait_speeds`).
    #[serde(default)]
    pub(super) run_walks: bool,
    /// A flyer's clip aloft, the slot 179 (`*_FLY_LOOP`, `0x546ABF`, #2250).
    pub(super) fly: Option<String>,
    pub(super) stance: Option<String>,
    pub(super) talk: Option<String>,
    /// The jugglers' clips of the slots 180 to 183 (`*_FUN_IDLE_*`), by which they play their
    /// instruments.
    pub(super) fun: [Option<String>; 4],
    /// Its attack's clips (`motions::Slots::attacks`), and whether they are a stand-in for its
    /// class's, which `MOTIONS.PAK`'s record 0 times ([`LACKING`], #3314).
    pub(super) attacks: Vec<String>,
    #[serde(default)]
    pub(super) stand_in: bool,
    /// Its dying clips by their slots: 173 and 174 (`*_DYING_A`, `*_DYING_B`) and the flat
    /// falls 228 to 233, of which [`die`] rolls one at each death
    /// (`opensacred_rules::undead::dying_slot`, #3400); a rider's 168 among them.
    pub(super) dying: Vec<(u16, String)>,
    /// Whether its model has no clip in the slot 173, by which its body vanishes at its first
    /// tick of lying (`0x426250(type, 0xAD)`, `0x4117B0`; `bodies`, #2514).
    pub(super) unfallen: bool,
    /// The fidgets' slots 180 to 192 that its model has, bit `i` the slot `180 + i`
    /// (`minds::Mind::fun`), and its attack's first slot, which a fidget plays where it takes
    /// none of them (`0x5467A0(4)`, #1364).
    pub(super) fun_slots: u16,
    pub(super) attack_slot: u16,
    /// Its defending slot, where its model has one (`motions::Slots::defend_slot`): its parry's
    /// (#2487).
    pub(super) defend: Option<u16>,
    /// The class of what it holds, and the clips that the attack slots which the chooser fixes
    /// for some types play on its model, its own or the getter's stand-in, whether a stand-in
    /// ([`Self::of_creature`], `minds::fixed_attack_slot`, #3894); none for a rider, whose case
    /// comes first.
    #[serde(default)]
    pub(super) class: u8,
    #[serde(default)]
    pub(super) fixed: Option<Vec<(u16, String, bool)>>,
}

/// The factor of a riding black rider's shot's rate (`0x4DCDCC`; docs/re/fight.md, "A rider at
/// range").
pub(super) const RIDDEN_SHOT: f32 = 2.0;

/// The small spider, whose every action plays its walk, the slot 27 (`0x5467A0`, #2913).
pub(super) const SMALL_SPIDER: u32 = 71;
pub(super) const SCUTTLE: u16 = 27;

impl ClipNames {
    /// These clips for the creature of the type `creature`: the small spider's actions 0 to 5 on
    /// its walk's clip, its slot 27, so that its legs always scuttle (`0x5467D3`–`0x5467E3`;
    /// docs/re/motions.md, "The other cases"), while paths outside `0x5467A0` (dying, talk, fun)
    /// keep their own slots; hornets 190, 335 and 336 clear `fly` (`0x5467A0`, never slot 179);
    /// any other's as they are.
    pub(super) fn of_creature(self, creature: u32) -> Self {
        if creature == SMALL_SPIDER
            && let Some(walk) = self.walk.clone()
        {
            return Self {
                stand: Some(walk.clone()),
                run: Some(walk.clone()),
                walk_runs: false,
                run_walks: false,
                stance: Some(walk.clone()),
                attacks: vec![walk.clone()],
                stand_in: false,
                attack_slot: SCUTTLE,
                defend: Some(SCUTTLE),
                walk: Some(walk),
                ..self
            };
        }
        let clips = if opensacred_rules::casts::HORNETS.contains(&creature) {
            Self { fly: None, ..self }
        } else {
            self
        };
        clips.fixed_attack(creature)
    }

    /// These clips with the attack slot that the chooser fixes for the type `creature`, where it
    /// fixes one (`minds::fixed_attack_slot`, `0x546BCE`–`0x546C47`, #3894): its strike and its
    /// fidget's that slot's clip on its model, else the getter's stand-in, else none.
    pub(super) fn fixed_attack(self, creature: u32) -> Self {
        let (Some(slot), Some(fixed)) = (
            minds::fixed_attack_slot(creature, self.class),
            self.fixed.as_ref(),
        ) else {
            return self;
        };
        let (attacks, stand_in) = fixed
            .iter()
            .find(|(fixed, ..)| *fixed == slot)
            .map_or((Vec::new(), true), |(_, name, stand_in)| {
                (vec![name.clone()], *stand_in)
            });
        Self {
            attacks,
            stand_in,
            attack_slot: slot,
            ..self
        }
    }

    /// The clips of a rider of a model of `slots` holding what is of `class`, on its horse
    /// (`0x5467A0` on horseback; docs/re/horses.md, "The control and the gait"): standing, walking,
    /// running and defending its slot 169, else 166 (never on-foot defending slots 53 to 65), its
    /// strike the rider's of its weapon's class (`motions::Slots::riding_attack`), its dying clips
    /// 168 and those of a creature on foot, rolled as a rider's; no stance, fidgets or juggling.
    pub(super) fn riding(slots: &motions::Slots, class: u8) -> Self {
        let named = |slot| slots.slot(slot).map(str::to_owned);
        let ride = named(RIDE_IDLE).or_else(|| named(RIDE));
        let defend = slots
            .slot(RIDE_IDLE)
            .map(|_| RIDE_IDLE)
            .or_else(|| slots.slot(RIDE).map(|_| RIDE));
        Self {
            stand: ride.clone(),
            walk: ride.clone(),
            run: ride,
            walk_runs: false,
            run_walks: false,
            stance: None,
            attacks: slots
                .riding_attack(class)
                .map(|name| vec![name.to_owned()])
                .unwrap_or_default(),
            stand_in: false,
            dying: named(RIDING_DEATH)
                .map(|name| (RIDING_DEATH, name))
                .into_iter()
                .chain(dying_names(slots))
                .collect(),
            fun: [None, None, None, None],
            fun_slots: 0,
            defend,
            // The rider's case comes first (`0x5467A0`).
            fixed: None,
            ..Self::of(slots, class)
        }
    }

    /// The clips of a model of `slots` that holds what is of `class` (`motions::class`).
    pub(super) fn of(slots: &motions::Slots, class: u8) -> Self {
        let walk = slots.clip(motions::Action::Walk, class);
        let run = slots.clip(motions::Action::Run, class);
        let attacks = slots.attacks(class);
        Self {
            stand: slots
                .clip(motions::Action::Stand, class)
                .map(|(name, _)| name.to_owned()),
            walk: walk.map(|(name, _)| name.to_owned()),
            run: run.map(|(name, _)| name.to_owned()),
            walk_runs: walk.is_some_and(|(_, gait)| gait == motions::Action::Run),
            run_walks: run.is_some_and(|(_, gait)| gait == motions::Action::Walk),
            fly: slots.slot(FLY).map(str::to_owned),
            stance: slots.stance(class).map(str::to_owned),
            attacks: attacks.clips,
            stand_in: attacks.stand_in,
            dying: dying_names(slots),
            unfallen: slots.slot(173).is_none(),
            talk: slots.talk().map(str::to_owned),
            fun: [180, 181, 182, 183].map(|slot| slots.slot(slot).map(str::to_owned)),
            fun_slots: (0..minds::FUN_COUNT)
                .filter(|&i| slots.slot(minds::FUN_SLOTS + i).is_some())
                .fold(0, |mask, i| mask | (1 << i)),
            attack_slot: motions::Slots::attack_slot(class),
            defend: slots.defend_slot(class),
            class,
            fixed: Some(
                minds::FIXED_ATTACK_SLOTS
                    .iter()
                    .filter_map(|&slot| match slots.slot(slot) {
                        Some(name) => Some((slot, name.to_owned(), false)),
                        None => minds::stand_ins(slot)
                            .iter()
                            .find_map(|&other| slots.slot(other))
                            .map(|name| (slot, name.to_owned(), true)),
                    })
                    .collect(),
            ),
        }
    }

    /// `[walk, run]` speeds adjusted for `0x5467A0`'s walk/run gait fallback
    /// (`motions::gait_speeds`).
    pub(super) fn speeds<T: Copy>(&self, speeds: [T; 2]) -> [T; 2] {
        motions::gait_speeds(speeds, self.walk_runs, self.run_walks)
    }
}

/// The dying clips of a model of `slots` by their slots, the plain falls 173 and 174 and the
/// flat ones 228 to 233 that it has (`0x53EF90`–`0x53F31D`, #3400).
pub(crate) fn dying_names(slots: &motions::Slots) -> Vec<(u16, String)> {
    use opensacred_rules::undead::{DYING_A, DYING_B, DYING_FLAT, DYING_FLAT_OTHERS};
    [DYING_A, DYING_B, DYING_FLAT]
        .into_iter()
        .chain(DYING_FLAT_OTHERS)
        .filter_map(|slot| slots.slot(slot).map(|name| (slot, name.to_owned())))
        .collect()
}

/// The index among `dying`, the dying clips by their slots, of the one that a death of the type
/// `creature`, a rider where `rides`, takes: rolled ([`opensacred_rules::undead::dying_slot`]);
/// none where none is the slot rolled, a model without its 173, which plays none
/// (`0x53F2C3`–`0x53F2D5`, #4397).
pub(crate) fn dying_choice(
    creature: u32,
    dying: &[u16],
    rides: bool,
    dice: &mut crate::spawning::Rng,
) -> Option<u32> {
    let slot =
        opensacred_rules::undead::dying_slot(creature, rides, |slot| dying.contains(&slot), dice);
    dying
        .iter()
        .position(|&had| had == slot)
        .and_then(|index| u32::try_from(index).ok())
}

/// The dice of the dying clips' rolls (`rand()` at `0x53EF90`).
#[derive(Resource)]
pub(crate) struct DyingDice(pub(crate) crate::spawning::Rng);

impl Default for DyingDice {
    fn default() -> Self {
        Self(crate::seed::dice(0x228))
    }
}

/// The instruments a juggler takes (`0x4F29E2`): the flute, the bell, the harp and the horn, their
/// `items.pak` slots and the slots of the clips that play them.
pub(super) const INSTRUMENTS: [(u32, u16); 4] =
    [(5108, 183), (5109, 180), (5110, 182), (5111, 181)];
/// The first of the jugglers' clips' slots; the bell's, which one without an instrument plays.
pub(super) const FUN: u16 = 180;
/// The slot of a flyer's clip aloft (`0x546ABF`, `0x5967C0`): the crows' `CROW_FLY_LOOP`, the
/// bats' `BATX_FLY_LOOP`.
pub(crate) const FLY: u16 = 179;

/// An NPC's animation graph: its idle clip, and its walk, run and stance clips if it has them.
#[derive(Clone)]
pub(super) struct Clips {
    pub(super) graph: Handle<AnimationGraph>,
    pub(super) idle: AnimationNodeIndex,
    pub(super) walk: Option<AnimationNodeIndex>,
    pub(super) run: Option<AnimationNodeIndex>,
    pub(super) fly: Option<AnimationNodeIndex>,
    pub(super) stance: Option<AnimationNodeIndex>,
    /// A second node of the idle clip and of the stance's, into which a shot's end blends the
    /// standing clip in play to start it anew, a clip blending into no node of its own
    /// ([`Self::again`], #3562).
    pub(super) idle_again: AnimationNodeIndex,
    pub(super) stance_again: Option<AnimationNodeIndex>,
    pub(super) talk: Option<AnimationNodeIndex>,
    pub(super) fun: [Option<AnimationNodeIndex>; 4],
    /// The attack's clips, each with its clip and the fractions at which it hits.
    pub(super) attacks: Vec<(AnimationNodeIndex, Handle<AnimationClip>, [f32; 2])>,
    /// The dying clips by their slots ([`ClipNames::dying`]).
    pub(super) dying: Vec<(u16, AnimationNodeIndex)>,
    /// The clips of the slots that the scripts' `PlayAnim`s played, added to its graph as they
    /// come (#1277), each with its clip and whether it is an `0x4118B0` stand-in.
    pub(super) scripted: HashMap<u16, (AnimationNodeIndex, Handle<AnimationClip>, bool)>,
    /// Its hit clip's nodes laid over the clip in play, the first added the first time it plays,
    /// apart from the scripts' clips ([`hit_layer`], #3637).
    pub(super) layered: Option<crate::hit_clips::HitNodes>,
}

impl Clips {
    /// The other node of the standing clip `node`, its idle or its stance, none for another clip.
    pub(super) fn again(&self, node: AnimationNodeIndex) -> Option<AnimationNodeIndex> {
        if node == self.idle {
            Some(self.idle_again)
        } else if node == self.idle_again {
            Some(self.idle)
        } else if Some(node) == self.stance {
            self.stance_again
        } else if Some(node) == self.stance_again {
            self.stance
        } else {
            None
        }
    }

    /// Whether `node` plays the clip of `wanted`, its own node or the other of a standing clip.
    pub(super) fn same(&self, node: AnimationNodeIndex, wanted: AnimationNodeIndex) -> bool {
        node == wanted || self.again(node) == Some(wanted)
    }

    /// The clip of a walk: its flight's where it flies and has one (`0x546ABF`), its run clip
    /// where it runs and has one, else its walk clip.
    pub(super) fn moving(&self, walk: &Walk) -> Option<AnimationNodeIndex> {
        if !walk.moved {
            None
        } else if walk.flies {
            self.fly.or(self.run).or(self.walk)
        } else if walk.runs {
            self.run.or(self.walk)
        } else {
            self.walk
        }
    }
}

/// The fractions of the attack's clips at which they hit (`0x4EA1F0`, docs/re/fight.md), none
/// where `tables/motions.ron` cannot be read.
pub fn hit_fractions(tables: &Tables) -> HashMap<String, [f32; 2]> {
    tables
        .motions()
        .unwrap_or_default()
        .iter()
        .filter(|m| m.floats_62[1] > 0.0 || m.floats_62[2] > 0.0)
        .map(|m| {
            let name = m.name.to_ascii_uppercase();
            let name = name.strip_suffix(".GRN").unwrap_or(&name).to_owned();
            (name, [m.floats_62[1], m.floats_62[2]])
        })
        .collect()
}

/// The floats of each motion from `MotionDesc +0xA0` (`floats_62[1..]` of `tables/motions.ron`),
/// whose leading ones above 0 are the hit points of an art's clip (#509,
/// `opensacred_rules::arts::hit_points`), by the motion's name as [`hit_fractions`] has it; none
/// where the table cannot be read.
pub fn hit_points(tables: &Tables) -> HashMap<String, Vec<f32>> {
    tables
        .motions()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let name = m.name.to_ascii_uppercase();
            let name = name.strip_suffix(".GRN").unwrap_or(&name).to_owned();
            (name, m.floats_62[1..].to_vec())
        })
        .collect()
}

/// Takes [`models::Unposed`] off each NPC whose animation player [`animate`] gave its graph in an
/// earlier frame, as Bevy animates a graph from the frame after the one it is added in, and off
/// one whose model spawned with no animation player.
pub fn posed(
    mut commands: Commands,
    npcs: Query<(Entity, &Npc, Has<models::Spawned>), With<models::Unposed>>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
) {
    for (entity, npc, spawned) in &npcs {
        let still = || {
            !children
                .iter_descendants(entity)
                .any(|entity| players.contains(entity))
        };
        if npc.player.is_some() || spawned && still() {
            commands.entity(entity).remove::<models::Unposed>();
        }
    }
}

/// Marks an [`AnimationPlayer`] whose owning glTF holds no animation clips so [`animate`] and
/// [`door_clips`] do not walk its ancestor chain on later frames.
#[derive(Component)]
pub struct StaticPlayer;

/// Gives each NPC's animation player its clips (`ClipNames`): the one it stands in, else its
/// model's first, its walk and run clips, which play while the NPC walks or runs, and its
/// flight, stance, talk, fun, attack and dying clips, each where its model has it (`Clips`).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub fn animate(
    mut commands: Commands,
    data: Res<Npcs>,
    mut npcs: Query<(&mut Npc, Option<&Walk>, Option<&Lay>)>,
    (gltfs, clip_assets): (Res<Assets<Gltf>>, Res<Assets<AnimationClip>>),
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut players: Query<
        (Entity, &mut AnimationPlayer),
        (Without<AnimationGraphHandle>, Without<StaticPlayer>),
    >,
    parents: Query<&ChildOf>,
    (speed, factors): (Res<hero::GameSpeed>, Option<Res<crate::motions::Factors>>),
) {
    for (entity, mut player) in &mut players {
        // The NPC this player belongs to: the nearest ancestor with `Npc`.
        let mut ancestor = entity;
        let npc = loop {
            if let Ok(npc) = npcs.get_mut(ancestor) {
                break Some(npc);
            }
            match parents.get(ancestor) {
                Ok(parent) => ancestor = parent.parent(),
                Err(_) => break None,
            }
        };
        let Some((mut npc, walk, lay)) = npc else {
            continue;
        };
        let lay = lay.copied();
        if npc.graph.is_none() {
            let Some(gltf) = gltfs.get(&npc.gltf) else {
                continue;
            };
            let clip = |name: &Option<String>| {
                name.as_deref()
                    .and_then(|name| gltf.named_animations.get(name))
            };
            let Some(idle) = clip(&npc.names.stand)
                .or_else(|| gltf.animations.first())
                .cloned()
            else {
                commands.entity(entity).insert(StaticPlayer);
                continue;
            };
            let mut graph = AnimationGraph::new();
            let root = graph.root;
            let idle_clip = idle.clone();
            let idle = graph.add_clip(idle, 1.0, root);
            let mut add = |name| clip(name).map(|clip| graph.add_clip(clip.clone(), 1.0, root));
            let (walk, run, fly, stance, talk) = (
                add(&npc.names.walk),
                add(&npc.names.run),
                add(&npc.names.fly),
                add(&npc.names.stance),
                add(&npc.names.talk),
            );
            let names = npc.names.fun.clone();
            let fun = [0, 1, 2, 3].map(|i| add(&names[i]));
            let dying = npc
                .names
                .dying
                .iter()
                .filter_map(|(slot, name)| {
                    let clip = gltf.named_animations.get(name.as_str())?;
                    Some((*slot, graph.add_clip(clip.clone(), 1.0, root)))
                })
                .collect();
            let attacks = npc
                .names
                .attacks
                .iter()
                .filter_map(|name| {
                    let clip = gltf.named_animations.get(name.as_str())?.clone();
                    // A stand-in timed by the record 0 (`0x4EA1F0` reading the entry 0's, #3314).
                    let timed_by = if npc.names.stand_in {
                        LACKING.to_owned()
                    } else {
                        name.to_ascii_uppercase()
                    };
                    let hits = data.hits.get(&timed_by).copied().unwrap_or_default();
                    Some((graph.add_clip(clip.clone(), 1.0, root), clip, hits))
                })
                .collect();
            // The standing clips' second nodes, last, the others' nodes as they were.
            let idle_again = graph.add_clip(idle_clip, 1.0, root);
            let stance_again =
                clip(&npc.names.stance).map(|stance| graph.add_clip(stance.clone(), 1.0, root));
            npc.graph = Some(Clips {
                graph: graphs.add(graph),
                idle,
                walk,
                run,
                fly,
                stance,
                idle_again,
                stance_again,
                talk,
                fun,
                attacks,
                dying,
                scripted: HashMap::new(),
                layered: None,
            });
        }
        if let Some(clips) = npc.graph.clone() {
            let moving = walk.and_then(|walk| clips.moving(walk));
            let node = moving.unwrap_or(clips.idle);
            // The clips change through transitions, which blend them (`stance`); a walk's and a
            // run's play at its pace too (`0x413610`, #599), scaled by the motion's own factor in
            // `[0.8, 5)`.
            let rate = if moving.is_some() { npc.pace } else { 1.0 };
            let factor = factors.as_deref().map_or(1.0, |factors| {
                factors.of_node(Some(&graphs), &clips.graph, node)
            });
            // A risen undead starts from the last pose of the dying clip it lay by ([`rise_from`]).
            let lying = lay.and_then(|Lay(slot)| {
                let node = clips.dying.iter().find(|&&(s, _)| s == slot)?.1;
                let name = npc.names.dying.iter().find(|(s, _)| *s == slot)?.1.as_str();
                let length = gltfs
                    .get(&npc.gltf)
                    .and_then(|gltf| gltf.named_animations.get(name))
                    .and_then(|handle| clip_assets.get(handle))
                    .map(AnimationClip::duration)?;
                Some((node, length))
            });
            let transitions = match lying {
                Some(lying) => rise_from(&mut player, lying, node, speed.0 * rate * factor),
                None => first_clip(&mut player, node, speed.0 * rate * factor),
            };
            if lay.is_some() {
                commands.entity(ancestor).remove::<Lay>();
            }
            commands
                .entity(entity)
                .insert((AnimationGraphHandle(clips.graph), transitions));
            npc.player = Some(entity);
        }
    }
}

/// An undead risen from its body (`undead`): the slot of the dying clip it lay by, from whose
/// last pose its first clip fades in ([`rise_from`], #4411).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Lay(pub(crate) u16);

/// How long a risen undead's lying pose fades into its stance (`0x541E8D`, `0x541A0D`;
/// docs/re/fight.md, "The undead that rise again").
pub(super) const RISE_FADE: Duration = Duration::from_millis(200);

/// Starts `player` as [`first_clip`] does, on the clip `node` at `speed`, from the last pose of
/// the dying clip `lying` of its length in seconds, which fades out over [`RISE_FADE`].
pub(super) fn rise_from(
    player: &mut AnimationPlayer,
    (lying, length): (AnimationNodeIndex, f32),
    node: AnimationNodeIndex,
    speed: f32,
) -> AnimationTransitions {
    player.stop_all();
    let mut transitions = AnimationTransitions::new();
    // Played on past its end, a clip that plays once holds its last pose.
    transitions
        .play(player, lying, Duration::ZERO)
        .seek_to(length);
    transitions
        .play(player, node, RISE_FADE)
        .repeat()
        .set_speed(speed);
    transitions
}

/// Starts `player` on the clip `node` of its new graph, on and on at `speed`, and the transitions
/// that change its clips from there. A player whose graph [`rearm`] took keeps the old graph's
/// clips by their nodes, which the new graph gives to others, and they go first: a stale stance
/// looping on at what is now the dying clip's node made a corpse replay its death on and on, as
/// `AnimationPlayer::start` keeps an active clip's repeat (#1538). At its beginning, as the
/// original's standing action and moving order start it (docs/decisions/ai.md, "A creature's
/// first clip at its beginning").
pub(super) fn first_clip(
    player: &mut AnimationPlayer,
    node: AnimationNodeIndex,
    speed: f32,
) -> AnimationTransitions {
    player.stop_all();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(player, node, Duration::ZERO)
        .repeat()
        .set_speed(speed);
    transitions
}

/// Plays each creature's scripts' clip ([`ScriptClip`]): its slot's clip of its model, added to
/// its graph the first time, blended in over `opensacred_rules::arts::clip_blend` (`0x593320`:
/// wanted blend over raw rate, capped at 0.2 s) at its own rate, else its attack speed's
/// hundredth (`0x584FE0`; 1.0 for a creature of none), looped its count of times; it ends at the
/// clip's end, or 0.2 s before it for the slots 53 to 65 (`0x545204`), and the creature stands
/// again (`stance`); one of the standing action, a script's, a parry, a fidget or an emerging
/// creature's, starts and ends at the world's ticks alone ([`ScriptClip::turns`]). As the clip passes their shares once its blend in has run (`0x51D472`), a cast's act is marked
/// ([`ClipActs`]) and an art's hits are sent ([`ArtHit`]). A slot its model lacks plays nothing, a cast of one
/// acting at once. Shaddar's clip of the slot 163 never ends: at each world's tick past its blend
/// in where the share of its span left is below 0.35 or above 0.85 it leaps back to its half,
/// with no blend, so that his body holds one stretch of it (`0x544C58`–`0x544DC3`,
/// `opensacred_rules::shaddar::held_clip_leaps`, #3449), until another clip takes its place. A
/// creature held or thrown keeps its clip's last pose once it has ended, until its hold ends or
/// it lands, as the original's standing action waits for either (`0x544890` at `0x5448B7` and
/// `0x5448CA`, #4075): the backbreaker's target lies where it fell through its hold. A lifted
/// health-0 creature does not die again at the standing tail (docs/decisions/netscript.md, "Lifted
/// health-0 creature does not die again at standing tail").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
pub(super) fn script_clips(
    mut commands: Commands,
    (data, tick): (Res<Npcs>, Res<WorldTick>),
    mut npcs: Query<(
        Entity,
        &mut Npc,
        &mut ScriptClip,
        Option<&fight::Combat>,
        (Option<&ai::Mind>, Option<&Corpse>, Option<&Stashed>),
        (
            Has<crate::backbreaker::Flung>,
            Has<crate::making::Knocked>,
            Has<Dies>,
        ),
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    (gltfs, clips): (Res<Assets<Gltf>>, Res<Assets<AnimationClip>>),
    mut graphs: ResMut<Assets<AnimationGraph>>,
    (speed, factors, mut art_hits): (
        Res<hero::GameSpeed>,
        Res<crate::motions::Factors>,
        MessageWriter<ArtHit>,
    ),
) {
    for (entity, mut npc, mut clip, combat, (mind, corpse, stashed), (flung, knocked, dead)) in
        &mut npcs
    {
        let Some(player_entity) = npc.player else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player_entity) else {
            continue;
        };
        let is_shaddar = mind.is_some_and(|mind| mind.creature == SHADDAR)
            || corpse.is_some_and(|corpse| corpse.creature == SHADDAR)
            || stashed.is_some_and(|stashed| stashed.mind.creature == SHADDAR);
        if let Some((node, handle)) = clip.playing.clone() {
            let length = clips.get(&handle).map_or(0.0, AnimationClip::duration);
            if clip.slot == opensacred_rules::shaddar::HELD_SLOT && is_shaddar {
                if transitions.get_main_animation() != Some(node) {
                    bevy::log::debug!("npcs: {entity}'s held clip gives way to another");
                    commands.entity(entity).remove::<ScriptClip>();
                } else if tick.seconds.is_some()
                    && length > 0.0
                    && let Some(active) = player.animation_mut(node)
                    && active.weight() >= 1.0
                {
                    let loops = f32::from(u16::try_from(clip.loops.max(1)).unwrap_or(u16::MAX));
                    let span = length * loops;
                    let completed =
                        f32::from(u16::try_from(active.completions()).unwrap_or(u16::MAX));
                    let total = completed * length + active.seek_time();
                    let pos = total + clip.held_shift;
                    let left = (span - pos).max(0.0) / span;
                    if opensacred_rules::shaddar::held_clip_leaps(left) {
                        if active.is_finished() {
                            active.replay();
                        }
                        let half = span / 2.0;
                        let seek = half % length;
                        active.seek_to(seek);
                        let after =
                            f32::from(u16::try_from(active.completions()).unwrap_or(u16::MAX))
                                * length
                                + seek;
                        clip.held_shift = half - after;
                        bevy::log::debug!("npcs: {entity}'s held clip leaps back to its half");
                    }
                }
                continue;
            }
            // A cast's act at its share of the clip once its blend in has run (`0x51D472`), or
            // as it ends.
            let acts = clip.acts_at.is_some_and(|share| {
                player.animation(node).is_none_or(|active| {
                    active.is_finished()
                        || (active.elapsed() >= clip.blended_in
                            && active.seek_time() >= length * share)
                })
            });
            let defending = DEFENDING.contains(&clip.slot);
            let ended = player.animation(node).is_none_or(|active| {
                let loops_left = clip.loops.saturating_sub(active.completions() + 1);
                let clip_left = (length - active.seek_time()).max(0.0)
                    + f32::from(u16::try_from(loops_left).unwrap_or(u16::MAX)) * length;
                let time_left = if clip.played_rate > 0.0 {
                    clip_left / clip.played_rate
                } else {
                    f32::INFINITY
                };
                let max_left = if defending {
                    DEFENDING_MAX_LEFT
                } else {
                    CLIP_MAX_LEFT
                };
                active.is_finished()
                    || (clip.ticks && time_left > max_left)
                    || (defending
                        && active.completions() + 1 >= clip.loops
                        && active.seek_time() >= length - DEFENDING_BACK * clip.played_rate)
            });
            if acts && !dead {
                commands.entity(entity).insert(ClipActs);
                clip.acts_at = None;
            }
            // An art's hit points once its blend-in has run (`0x51D472`, `+0x241`), the last at
            // its end at the latest.
            let at = player
                .animation(node)
                .map_or(length, |active| active.seek_time());
            let finished = player
                .animation(node)
                .is_none_or(|active| active.is_finished());
            let blended = player
                .animation(node)
                .is_none_or(|active| active.is_finished() || active.elapsed() >= clip.blended_in);
            if blended && !dead {
                let shares = clip.hits.clone().unwrap_or_default();
                while let Some(&share) = shares.get(clip.passed) {
                    if !finished && at < length * share {
                        break;
                    }
                    art_hits.write(ArtHit {
                        creature: entity,
                        n: clip.passed,
                    });
                    clip.passed += 1;
                }
            }
            let kept = mind.is_some_and(|mind| mind.held()) || flung || knocked;
            if ended && !kept && clip.turns(&tick) {
                let mut target = commands.entity(entity);
                target.remove::<ScriptClip>();
                // Non-defending standing clips blend back to standing over 0.05 s (`0x544F06`),
                // while defending slots 53–65 blend over 0.15 s (`0x545204`).
                if clip.ticks && !defending {
                    target.insert(ClipEnded);
                }
                if clip.slot == EMERGING {
                    target.insert(Emerged);
                }
            }
            continue;
        }
        // Combat casts, weapon arts, parries and fidgets never start on a dead NPC, while a
        // corpse's own script `PlayAnim` or thrown hit clip still plays.
        if dead && (clip.acts_at.is_some() || clip.hits.is_some() || clip.parry || clip.fidget) {
            commands.entity(entity).remove::<ScriptClip>();
            continue;
        }
        if !clip.turns(&tick) {
            continue;
        }
        let resolved = data
            .slots
            .get(&npc.model)
            .and_then(|slots| slots.resolve_slot(clip.slot));
        // An art's clip's hit points by its name (or `LACKING` record 0 for an `0x4118B0`
        // stand-in), its half where it has none and asks it.
        if clip.hits.is_some() {
            let floats = resolved
                .and_then(|(name, stand_in)| {
                    let key = if stand_in {
                        motions::LACKING.to_owned()
                    } else {
                        name.to_ascii_uppercase()
                    };
                    data.points.get(&key)
                })
                .cloned()
                .unwrap_or_default();
            let mut points = opensacred_rules::arts::hit_points(&floats);
            if points.is_empty() && clip.half {
                points.push(0.5);
            }
            clip.hits = Some(points);
        }
        if npc.graph.is_none() {
            continue;
        }
        let scripted = slot_clip(&mut npc, clip.slot, &data, (&gltfs, &mut graphs));
        let Some((node, handle, stand_in)) = scripted else {
            bevy::log::debug!(
                "npcs: {entity} has no clip of the slot {} to play",
                clip.slot
            );
            // A cast without its clip acts at once (`0x51D150`, #1852).
            if clip.acts_at.is_some() {
                commands.entity(entity).insert(ClipActs);
            }
            commands.entity(entity).remove::<ScriptClip>();
            continue;
        };
        // Times its motion's own factor (`0x413610`, #3567; `1.0` for an `0x4118B0` stand-in),
        // times 1.8 for slot 172 (`0x544B6A`, docs/re/netscript.md, "`PlayAnim`"); a
        // standing-action clip with no prior clip starts unblended at 1.0, and carried slot 175
        // cuts in unblended (`0x5930B0`).
        let no_prior = transitions.get_main_animation().is_none();
        let unblended_standing = no_prior && clip.ticks && clip.rate.is_none() && !clip.unblended;
        let slot_factor = if clip.slot == PICKUP_SLOT {
            PICKUP_RATE
        } else {
            1.0
        };
        let raw_rate = if unblended_standing {
            1.0
        } else {
            clip.rate
                .unwrap_or_else(|| combat.map_or(1.0, |combat| combat.0.speed / 100.0))
                * slot_factor
        };
        let factor = if stand_in { 1.0 } else { factors.of(&handle) };
        let rate = if unblended_standing {
            1.0
        } else {
            raw_rate * factor
        };
        let blend_secs = if clip.unblended || unblended_standing {
            0.0
        } else {
            opensacred_rules::arts::clip_blend(clip.blend, raw_rate * npc.time)
        };
        let active = transitions.play(&mut player, node, Duration::from_secs_f32(blend_secs));
        active.replay();
        let repeat = if clip.slot == opensacred_rules::shaddar::HELD_SLOT && is_shaddar {
            bevy::animation::RepeatAnimation::Forever
        } else {
            bevy::animation::RepeatAnimation::Count(clip.loops)
        };
        active.set_repeat(repeat).set_speed(speed.0 * rate);
        clip.played_rate = rate;
        clip.blended_in = blend_secs;
        clip.held_shift = 0.0;
        clip.playing = Some((node, handle));
    }
}

/// Plays any queued script clip (`PlayAnim` naming `HERO`, `0x4A2550`, `0x544B6A`) on the hero's
/// animation player, ending it once finished or when the hero's model lacks the slot.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(super) fn hero_script_clips(
    mut commands: Commands,
    (data, tick, hero, clips): (
        Res<Npcs>,
        Res<WorldTick>,
        Option<Res<hero::Hero>>,
        Option<ResMut<hero::Clips>>,
    ),
    mut heroes: Query<(Entity, &mut ScriptClip, Option<&fight::Combat>), With<hero::Body>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    (gltfs, animations): (Res<Assets<Gltf>>, Res<Assets<AnimationClip>>),
    mut graphs: ResMut<Assets<AnimationGraph>>,
    (speed, factors): (Res<hero::GameSpeed>, Res<crate::motions::Factors>),
) {
    let (Some(hero), Some(mut clips)) = (hero, clips) else {
        return;
    };
    let Some(player_entity) = clips.player else {
        return;
    };
    let Ok((mut player, mut transitions)) = players.get_mut(player_entity) else {
        return;
    };
    for (entity, mut clip, combat) in &mut heroes {
        if let Some((node, handle)) = clip.playing.clone() {
            let length = animations.get(&handle).map_or(0.0, AnimationClip::duration);
            let defending = DEFENDING.contains(&clip.slot);
            let ended = transitions.get_main_animation() != Some(node)
                || player.animation(node).is_none_or(|active| {
                    let loops_left = clip.loops.saturating_sub(active.completions() + 1);
                    let clip_left = (length - active.seek_time()).max(0.0)
                        + f32::from(u16::try_from(loops_left).unwrap_or(u16::MAX)) * length;
                    let time_left = if clip.played_rate > 0.0 {
                        clip_left / clip.played_rate
                    } else {
                        f32::INFINITY
                    };
                    let max_left = if defending {
                        DEFENDING_MAX_LEFT
                    } else {
                        CLIP_MAX_LEFT
                    };
                    active.is_finished()
                        || (clip.ticks && time_left > max_left)
                        || (defending
                            && active.completions() + 1 >= clip.loops
                            && active.seek_time() >= length - DEFENDING_BACK * clip.played_rate)
                });
            if ended && clip.turns(&tick) {
                commands.entity(entity).remove::<ScriptClip>();
            }
            continue;
        }
        if !clip.turns(&tick) {
            continue;
        }
        let Some(gltf) = hero.gltf() else {
            continue;
        };
        let Some((node, handle, stand_in)) =
            clips.script_clip(clip.slot, &hero.model, gltf, &data, (&gltfs, &mut graphs))
        else {
            commands.entity(entity).remove::<ScriptClip>();
            continue;
        };
        let slot_factor = if clip.slot == PICKUP_SLOT {
            PICKUP_RATE
        } else {
            1.0
        };
        let raw_rate = clip
            .rate
            .unwrap_or_else(|| combat.map_or(1.0, |combat| combat.0.speed / 100.0))
            * slot_factor;
        let factor = if stand_in { 1.0 } else { factors.of(&handle) };
        let rate = raw_rate * factor;
        let blend_secs = if clip.unblended {
            0.0
        } else {
            opensacred_rules::arts::clip_blend(clip.blend, raw_rate)
        };
        let active = transitions.play(&mut player, node, Duration::from_secs_f32(blend_secs));
        active.replay();
        active
            .set_repeat(bevy::animation::RepeatAnimation::Count(clip.loops))
            .set_speed(speed.0 * rate);
        clip.played_rate = rate;
        clip.blended_in = blend_secs;
        clip.playing = Some((node, handle));
    }
}

/// The node, clip, and whether it is an `0x4118B0` stand-in for `slot` of an NPC's model in its
/// graph, added to it the first time it is asked (#1277; `motions::Slots::resolve_slot`); none
/// where it has no graph or its model lacks the slot and any stand-in.
pub(super) fn slot_clip(
    npc: &mut Npc,
    slot: u16,
    data: &Npcs,
    (gltfs, graphs): (&Assets<Gltf>, &mut Assets<AnimationGraph>),
) -> Option<(AnimationNodeIndex, Handle<AnimationClip>, bool)> {
    let Npc {
        graph, model, gltf, ..
    } = npc;
    let graph = graph.as_mut()?;
    if let Some(scripted) = graph.scripted.get(&slot) {
        return Some(scripted.clone());
    }
    let (name, stand_in) = data.slots.get(model.as_str())?.resolve_slot(slot)?;
    let handle = gltfs.get(&*gltf)?.named_animations.get(name)?.clone();
    let mut graph_asset = graphs.get_mut(&graph.graph)?;
    let root = graph_asset.root;
    let added = (
        graph_asset.add_clip(handle.clone(), 1.0, root),
        handle,
        stand_in,
    );
    graph.scripted.insert(slot, added.clone());
    Some(added)
}

/// The entity of an NPC's animation player, its animation graph, and the nodes of its hit clip
/// laid over its clip in play (`hit_clips`, #3637): its model's slot 175, the first node added to
/// its graph the first time apart from its scripts' clips, none where its model lacks the slot or
/// it has no player yet.
pub(crate) fn hit_layer<'a>(
    npc: &'a mut Npc,
    data: &Npcs,
    (gltfs, graphs): (&Assets<Gltf>, &mut Assets<AnimationGraph>),
) -> Option<(
    Entity,
    Handle<AnimationGraph>,
    &'a mut crate::hit_clips::HitNodes,
)> {
    let player = npc.player?;
    let Npc {
        graph, model, gltf, ..
    } = npc;
    let graph = graph.as_mut()?;
    if graph.layered.is_none() {
        let name = data
            .slots
            .get(model.as_str())?
            .slot(opensacred_rules::arts::HIT_CLIP)?;
        let handle = gltfs.get(&*gltf)?.named_animations.get(name)?.clone();
        let mut graph_asset = graphs.get_mut(&graph.graph)?;
        let root = graph_asset.root;
        let node = graph_asset.add_clip(handle.clone(), 1.0, root);
        graph.layered = Some(crate::hit_clips::HitNodes::new(node, handle));
    }
    let handle = graph.graph.clone();
    Some((player, handle, graph.layered.as_mut()?))
}

/// A creature whose clip of [`EMERGING`] has just ended ([`turn_emerged`]).
#[derive(Component)]
pub(super) struct Emerged;

/// Turns each big demon whose clip of [`EMERGING`] has ended hostile (the standing action's
/// sub-state `0x66`, `0x544EAE`, #2461): its side 2 and its flags word's bit 0, by which the hero's
/// look wakes it and takes the hero for its foe; its kept placement with it, so that it comes back
/// so with its sector or a save. Quest 74's Sakkara demon, which `HornTot74` makes peaceful with
/// [`EMERGES`], fights so some 7 s after it is made. Another type stays as it was.
pub(super) fn turn_emerged(
    mut commands: Commands,
    mut npcs: ResMut<Npcs>,
    mut emerged: Query<(Entity, &mut ai::Mind, Option<&Placed>), With<Emerged>>,
) {
    for (entity, mut mind, placed) in &mut emerged {
        commands.entity(entity).remove::<Emerged>();
        if mind.creature != BIG_DEMON {
            continue;
        }
        mind.side = 2;
        mind.flags |= 1;
        if let Some(Source::Kept(index)) = placed.map(|placed| &placed.source)
            && let Some(placement) = npcs.placements.get_mut(*index)
        {
            placement.side = 2;
            placement.creature.2 |= 1;
            placement.emerges = false;
        }
        bevy::log::info!("npcs: {entity}, a big demon, has emerged and turns hostile");
    }
}

/// Gives each big demon standing in the AI's state 0 the side 9 and its flags word's bit 0 at each
/// world's tick (`0x546038`; docs/re/fight.md, "Sides", #3074): one that its clip of
/// [`EMERGING`] turned to the side 2 stands on the side 9 at its next tick, which differs from
/// the side 2 toward the side 15 alone.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
pub(super) fn big_demons_stand(
    tick: Res<WorldTick>,
    mut demons: Query<
        &mut ai::Mind,
        (
            Without<Walk>,
            Without<Strikes>,
            Without<ScriptClip>,
            Without<Dies>,
        ),
    >,
) {
    if tick.seconds.is_none() {
        return;
    }
    for mut mind in &mut demons {
        if mind.creature == BIG_DEMON && mind.idle() && (mind.side != 9 || mind.flags & 1 == 0) {
            mind.side = 9;
            mind.flags |= 1;
        }
    }
}

/// A juggler that plays its instrument where it stands (`0x4F29E2`): `instrument` the one it
/// takes into its right hand when both its hands are empty, of [`INSTRUMENTS`]; `on` whether it
/// plays on, one of the flag `0x10000000`.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Plays {
    #[serde(with = "crate::saves::fixed::index")]
    pub instrument: usize,
    pub on: bool,
}

impl MapEntities for Plays {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Plays {
    type Saved = Plays;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Gives a juggler about to play its instrument, its hands empty, the instrument in its right hand.
pub(super) fn instrument(
    mut commands: Commands,
    npcs: Res<Npcs>,
    assets: Res<AssetServer>,
    mut jugglers: Query<(Entity, &mut Npc, &Plays), Without<Walk>>,
) {
    for (entity, mut npc, plays) in &mut jugglers {
        if !npc.hands_empty || npc.instrument.is_some() || npc.player.is_none() {
            continue;
        }
        let Some(Some((model, texture))) = npcs.instruments.get(plays.instrument) else {
            continue;
        };
        npc.hands_empty = false;
        npc.instrument = Some(plays.instrument);
        commands.entity(entity).insert(Equipment(vec![Equip {
            piece: Piece {
                item: 0,
                model: model.clone(),
                texture: texture.clone(),
                hand: Hand::Right,
                mount: Mount::Hand,
            },
            gltf: assets.load_tracked(model.clone()),
            texture: texture.as_ref().map(|t| load_texture(&assets, t)),
            ready: true,
            waits: 0,
        }]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riding_clips_use_slot_169_for_stand_walk_and_run_and_fall_back_to_166() {
        // docs/re/horses.md, "The control and the gait" (`0x5467A0`): riding NPCs select slot 169 else
        // 166 across standing, walking and running.
        let both = motions::Slots::of([(RIDE_IDLE, "RIDE_IDLE"), (RIDE, "RIDE_MOVE")]);
        let clips = ClipNames::riding(&both, 0);
        assert_eq!(clips.stand.as_deref(), Some("RIDE_IDLE"));
        assert_eq!(clips.walk.as_deref(), Some("RIDE_IDLE"));
        assert_eq!(clips.run.as_deref(), Some("RIDE_IDLE"));

        let fallback = motions::Slots::of([(RIDE, "RIDE_MOVE")]);
        let clips = ClipNames::riding(&fallback, 0);
        assert_eq!(clips.stand.as_deref(), Some("RIDE_MOVE"));
        assert_eq!(clips.walk.as_deref(), Some("RIDE_MOVE"));
        assert_eq!(clips.run.as_deref(), Some("RIDE_MOVE"));
    }

    #[test]
    fn riding_clips_defend_with_169_or_166_never_on_foot_slots() {
        // `0x5467A0(5)` on horseback returns 169 else 166, never 53..=65 (#6755).
        let with_both = motions::Slots::of([
            (54, "DEF_1H"),
            (RIDE_IDLE, "RIDE_IDLE"),
            (RIDE, "RIDE_MOVE"),
        ]);
        let clips = ClipNames::riding(&with_both, 1);
        assert_eq!(clips.defend, Some(RIDE_IDLE));
        assert!(!ScriptClip::parry(RIDE_IDLE).defends());

        let with_ride = motions::Slots::of([(54, "DEF_1H"), (RIDE, "RIDE_MOVE")]);
        let clips = ClipNames::riding(&with_ride, 1);
        assert_eq!(clips.defend, Some(RIDE));
        assert!(!ScriptClip::parry(RIDE).defends());

        let on_foot_only = motions::Slots::of([(54, "DEF_1H")]);
        let clips = ClipNames::riding(&on_foot_only, 1);
        assert_eq!(clips.defend, None);
    }

    #[test]
    fn hornets_clear_slot_179_fly_clip_while_bats_keep_it() {
        // `0x5467A0` excludes hornets 190, 335 and 336 from flight slot 179 (#6760).
        let slots = motions::Slots::of([(FLY, "FLY_LOOP")]);
        for hornet in opensacred_rules::casts::HORNETS {
            let clips = ClipNames::of(&slots, 0).of_creature(hornet);
            assert_eq!(clips.fly, None, "hornet {hornet} should not keep slot 179");
        }
        let bat = ClipNames::of(&slots, 0).of_creature(514);
        assert_eq!(bat.fly.as_deref(), Some("FLY_LOOP"));
    }

    #[test]
    fn gait_fallback_speeds_substitute_walk_and_run_but_spare_small_spider() {
        // `0x5467A0` walk->run (`40..=42`) and run->walk (`27..=29`) fallbacks overwrite `+0x1F8`
        // gait speed, while small spider `71` returns `27` before any fallback (#6757).
        let run_only = motions::Slots::of([(1, "IDLE"), (40, "RUN")]);
        let clips = ClipNames::of(&run_only, 0).of_creature(76);
        assert!(clips.walk_runs && !clips.run_walks);
        assert_eq!(clips.speeds([70.0, 180.0]), [180.0, 180.0]);

        let walk_only = motions::Slots::of([(1, "IDLE"), (27, "WALK")]);
        let clips = ClipNames::of(&walk_only, 0).of_creature(76);
        assert!(!clips.walk_runs && clips.run_walks);
        assert_eq!(clips.speeds([70.0, 180.0]), [70.0, 70.0]);

        // Small spider `71` has only slot `27` (`SMSP_WALK_BH`), yet keeps `[30, 200]`.
        let spider = ClipNames::of(&walk_only, 0).of_creature(SMALL_SPIDER);
        assert!(!spider.walk_runs && !spider.run_walks);
        assert_eq!(spider.speeds([30.0, 200.0]), [30.0, 200.0]);

        // Mounted rider `169`/`166` clears gait fallbacks as well.
        let mounted = motions::Slots::of([(27, "WALK"), (RIDE_IDLE, "RIDE")]);
        let rider = ClipNames::riding(&mounted, 0);
        assert!(!rider.walk_runs && !rider.run_walks);
        assert_eq!(rider.speeds([100.0, 200.0]), [100.0, 200.0]);
    }
}
