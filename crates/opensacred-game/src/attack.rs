//! The hero's attack (#283; docs/re/fight.md, "The hero's attack"): a left click on a hostile
//! creature sends the hero at it (`0x6172C0`, the AI's states 1 and 4): it comes into the band of
//! its reach and strikes once, again while the button stays held or for each click during a
//! strike (#705), until the creature dies or the player sends it elsewhere; with Ctrl held it
//! strikes once, at once, where it stands, and a click on the ground strikes the air there. Its
//! hits resolve as the creatures' (`fight`). Where it stands, when it strikes and when
//! its hits land are the rules' (`opensacred_rules::minds`). With a bow it shoots arrows
//! (`arrows`), and with the Seraphim's effects of 1018 and 1019 bolts (`bolts`).

use std::time::Duration;

use bevy::prelude::*;
use opensacred_rules::arts::{BFG, Bolt, RAILGUN};
use opensacred_rules::minds;

use crate::ai::Mind;
use crate::fight::{self, Health};
use crate::frame::{Control, Step, Unpaused, WorldTick};
use crate::hero::{self, Body, Clips, GameSpeed};
use crate::npcs::Dies;
use crate::spawning::Rng;

/// Whether the left button's press went to an attack: then it does not steer the hero while it
/// is held (`hero::steer_held`).
#[derive(Resource, Default)]
pub struct Aim(pub bool);

/// The hero's attack: its target, or none for a strike in the air at `point`; whether it strikes
/// at once, where it stands, once; whether it ends with its strike, the player having sent the
/// hero elsewhere; whether the button that sent it is still held; whether a click still asks
/// for a strike that has not begun; whether its first strike spoke its `ATTACK` line; where its
/// AI stands; the combat art it is a shot of (a special arrow), if any; and whether its shot goes
/// on once whatever the button and its target, the flag `+0x18C` that a Ctrl click on the ground
/// in mid-shot sets (`0x4DC51A`, `0x4DF109`; #3577).
#[derive(Component)]
pub struct Attack {
    target: Option<Entity>,
    point: Vec3,
    at_once: bool,
    ends: bool,
    held: bool,
    asked: bool,
    spoke: bool,
    phase: Phase,
    special: Option<crate::arrows::Special>,
    goes_on: bool,
}

/// Where the hero's attack stands in the AI's state 4 (`0x4E0300`), which steps at the world's
/// ticks alone (#617): the original's hero, sent by a click at a target in its band, took the
/// state 4 at the click's tick, its sub-state 2 at the next and struck at the one after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Phase {
    /// Sent by a click, an order that the next tick takes (`0x60F130`, after the hero's update).
    Ordered,
    /// Deciding (the sub-state 0, or 6 after a strike that did not chain).
    Deciding,
    /// Coming on to the band (the sub-state 1 into 2, `0x4E2066`–`0x4E210A`): its move stops
    /// between ticks only nearer than the reach (`0x5987E8`, keeping its gait clip until the
    /// tick), and at the first tick in the band it strikes at once (`0x4E4536`–`0x4E46C0`).
    ComesOn,
    /// In the band, turned to its target (the sub-state 2): it strikes at the next tick.
    InBand,
}

impl Attack {
    /// The creature it attacks, if any.
    pub fn target(&self) -> Option<Entity> {
        self.target
    }

    /// Whether it strikes the air at once, a Ctrl click on the ground: the event 4's handler
    /// gives the fight's state and the point alone (`0x52EEA1`–`0x52EF16`), and at the next
    /// update the fight finds no creature for its target and takes the attack action at the
    /// point, its strike starting in that update (`0x4E49DA`, `0x4E4B13`–`0x4E4C63`,
    /// `0x4E4E20`), so that it strikes at the first tick after the click, with no tick of a
    /// decision or of the band (docs/re/fight.md, "The hero's attack").
    fn in_the_air(&self) -> bool {
        self.at_once && self.target.is_none()
    }

    /// It ends with its strike under way, as the player's sending the hero elsewhere ends it:
    /// no strike follows it (`hero_held`).
    pub(crate) fn ends_with_strike(&mut self) {
        self.ends = true;
    }

    /// Whether it ends with its strike under way ([`Self::ends_with_strike`]).
    #[cfg(test)]
    pub(crate) fn ends(&self) -> bool {
        self.ends
    }

    /// Whether it is the shot of a combat art ([`Self::shot`]), at whose end a running combo gives
    /// its next step (`crate::making::Called`, `0x4FDAC8`).
    pub(crate) fn art_shot(&self) -> bool {
        self.special.is_some()
    }

    /// Its target `from` handed to `to` (`spells`' changeling).
    pub(crate) fn hand_target(&mut self, from: Entity, to: Entity) {
        if self.target == Some(from) {
            self.target = Some(to);
        }
    }

    /// The hero's attack on `target`, as a click on it orders it, the button not held (the
    /// console's `attack`).
    pub fn ordered(target: Entity) -> Self {
        Self {
            target: Some(target),
            point: Vec3::ZERO,
            at_once: false,
            ends: false,
            held: false,
            asked: true,
            spoke: false,
            phase: Phase::Ordered,
            special: None,
            goes_on: false,
        }
    }

    /// The hero's shot of the combat art `special` at `target`, at once, where it stands, once,
    /// at the next tick (the action 5 that the Wood Elf's executor sets for her special arrows,
    /// `0x50AC00`).
    pub fn shot(target: Entity, special: crate::arrows::Special) -> Self {
        Self {
            at_once: true,
            phase: Phase::InBand,
            special: Some(special),
            ..Self::ordered(target)
        }
    }

    /// The hero's shot of the combat art `special` at `point`, of no creature, at once, as
    /// [`Self::shot`]: an art whose launch test Ctrl skipped on the ground (`0x4FD462`).
    pub fn shot_at(point: Vec3, special: crate::arrows::Special) -> Self {
        Self {
            target: None,
            point,
            ..Self::shot(Entity::PLACEHOLDER, special)
        }
    }

    /// A Ctrl-click attack in the air at `point`, of no target creature (`0x52EEA1`).
    #[cfg(test)]
    pub(crate) fn in_air(point: Vec3) -> Self {
        Self {
            target: None,
            point,
            at_once: true,
            ..Self::ordered(Entity::PLACEHOLDER)
        }
    }
}

/// Ends the hero's attack `attack` with its strike: a combat art's shot with the combos' runner's
/// call ([`crate::making::Called`]), its order's sub-state 1 calling it at the shot's sub-state 2
/// (`0x4FDAC8`).
fn ended(commands: &mut Commands, hero: Entity, attack: &Attack) {
    let mut ends = commands.entity(hero);
    ends.remove::<Attack>();
    if attack.art_shot() {
        ends.insert(crate::making::Called);
    }
}

/// The strike the hero plays (the attack action 3, `0x4E4CF0`): its clip's node, its length,
/// its motion's own factor of its speed (`motions::Factors`), the fractions at which it hits, a
/// shot's share of its clip at which its arrow leaves the bow where its motion's is repaired
/// (`motions::Releases`), how many hits it has sent, whether a shot's arrow has left, and the
/// bolt it shoots, if it is a shot of bolts (the action 8, `0x4DCB80`).
#[derive(Component)]
pub struct Striking {
    node: AnimationNodeIndex,
    length: f32,
    factor: f32,
    fractions: [f32; 2],
    release: Option<f32>,
    struck: u8,
    loosed: bool,
    bolt: Option<Bolt>,
    /// The rate its clip plays at, which a save keeps.
    rate: f32,
    /// Whether its clip is to play again from its start, a loaded save's strike's (#3759), as the
    /// original's load plays the slot in play anew (docs/re/saves.md, "What a load gives back of
    /// the doings").
    resume: bool,
    /// The world's ticks since the first tick at or after the frame its shot's arrow left, at
    /// which the original's leaves (`0x4DD90E`), by which an unheld shot's action ends
    /// (`minds::strike_ends`); none before that tick.
    after: Option<u8>,
    /// Whether its shot's action is over, its clip playing out (`0x4DCB80`'s sub-state 2) as
    /// the attack decides anew.
    over: bool,
}

impl Striking {
    /// A melee strike of the node 5 under way, its first hit to come, for the other modules'
    /// tests.
    #[cfg(test)]
    pub(crate) fn stand_in() -> Self {
        Self {
            node: AnimationNodeIndex::new(5),
            length: 1.0,
            factor: 1.0,
            fractions: [0.5, 0.0],
            release: None,
            struck: 0,
            loosed: false,
            bolt: None,
            rate: 1.0,
            resume: false,
            after: None,
            over: false,
        }
    }
}

/// The hero's attack as a save keeps it (#3759): its target by its name, and where it stands;
/// the button held is the player's, not kept.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedAttack {
    #[serde(with = "crate::names::optional")]
    target: Option<Entity>,
    point: Vec3,
    at_once: bool,
    ends: bool,
    asked: bool,
    spoke: bool,
    phase: Phase,
    special: Option<crate::arrows::Special>,
    goes_on: bool,
}

impl bevy::ecs::entity::MapEntities for SavedAttack {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = self.target.map(|target| mapper.get_mapped(target));
    }
}

impl crate::doings::Saves for Attack {
    type Saved = SavedAttack;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedAttack> {
        Some(SavedAttack {
            target: self.target,
            point: self.point,
            at_once: self.at_once,
            ends: self.ends,
            asked: self.asked,
            spoke: self.spoke,
            phase: self.phase,
            special: self.special,
            goes_on: self.goes_on,
        })
    }

    fn again(saved: SavedAttack, _: &crate::doings::Moment) -> Option<Self> {
        // One at a creature that is not back ends.
        let target = match saved.target {
            Some(target) => Some(crate::names::found(Some(target))?),
            None => None,
        };
        Some(Self {
            target,
            point: saved.point,
            at_once: saved.at_once,
            ends: saved.ends,
            held: false,
            asked: saved.asked,
            spoke: saved.spoke,
            phase: saved.phase,
            special: saved.special,
            goes_on: saved.goes_on,
        })
    }
}

/// The hero's strike as a save keeps it (#3759): its clip by its node in the hero's graph, which
/// its model and what it holds make again alike, its rate, and the hits it has sent, so that a
/// strike saved after its hit hits no more and one saved before hits once.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedStriking {
    node: u32,
    length: f32,
    factor: f32,
    fractions: [f32; 2],
    release: Option<f32>,
    struck: u8,
    loosed: bool,
    bolt: Option<Bolt>,
    rate: f32,
}

impl bevy::ecs::entity::MapEntities for SavedStriking {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Striking {
    type Saved = SavedStriking;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedStriking> {
        Some(SavedStriking {
            node: u32::try_from(self.node.index()).ok()?,
            length: self.length,
            factor: self.factor,
            fractions: self.fractions,
            release: self.release,
            struck: self.struck,
            loosed: self.loosed,
            bolt: self.bolt,
            rate: self.rate,
        })
    }

    fn again(saved: SavedStriking, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            node: AnimationNodeIndex::new(usize::try_from(saved.node).ok()?),
            length: saved.length,
            factor: saved.factor,
            fractions: saved.fractions,
            release: saved.release,
            struck: saved.struck,
            loosed: saved.loosed,
            bolt: saved.bolt,
            rate: saved.rate,
            resume: true,
            after: None,
            over: false,
        })
    }
}

/// The hero's chain `+0x210`, the factor of its shots' rate, which its shot that goes on raises by
/// 0.1 up to 1.5, and a Ctrl click on the ground up to 1.7, and keeps for its later shots, a new
/// click's, a walk's, a cast's and a save's alike, and which a strike's decision sets back to 1.0
/// (`opensacred_rules::minds:: held_shot_chain`, `0x4DFC8D`, `0x4E1443`; seen, #3568); 1.0 where
/// the hero has none.
#[derive(Component, Clone, Copy, Debug)]
pub struct ShotChain(pub f32);

/// The dice of the hero's strikes.
#[derive(Resource)]
struct Dice(Rng);

/// On a press of the left button, the hero's attack: the hostile creature alive that the cursor
/// picks (`under_cursor`, `0x626C50`) becomes its target, which with Alt held an item under the
/// cursor comes before; with Ctrl held it strikes at once, at the creature or in the air at the
/// cursor; a press elsewhere ends the attack once
/// its strike ends, and steers the hero. On the button's release the attack ends with its strike,
/// unless a click still asks for one. A [`crate::hero::Deaf`] hero loses the press.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub(crate) fn aim(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: crate::controls::Keys,
    pointer: Res<crate::hud::Pointer>,
    camera: Single<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
    mut aim: ResMut<Aim>,
    // A creature of a dialogue is spoken to, hostile or not (`0x53A170`, `crate::talk`).
    (creatures, under, ridden): (
        Query<
            (&Mind, &Health),
            (
                Without<Dies>,
                Without<crate::npcs::Talk>,
                // A ridden horse redirects to its non-hero rider below (docs/re/cursor.md).
                Without<crate::riding::Ridden>,
            ),
        >,
        Res<crate::under_cursor::UnderCursor>,
        Query<&crate::riding::Ridden>,
    ),
    mut heroes: Query<
        (
            Entity,
            &Transform,
            Option<&mut Attack>,
            Has<crate::making::Playing>,
            Has<crate::hero::Deaf>,
        ),
        (With<Body>, Without<Dies>),
    >,
) {
    if !buttons.pressed(MouseButton::Left) {
        aim.0 = false;
        for (_, _, attack, ..) in &mut heroes {
            if let Some(mut attack) = attack.filter(|attack| attack.held) {
                attack.held = false;
            }
        }
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(cursor) = pointer.0 else {
        return;
    };
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    // Clicking a mounted foe's horse (or its Alt label) redirects to its non-hero rider
    // (`0x611E70`; docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)").
    let target = under.0.map(|entity| {
        ridden
            .get(entity)
            .ok()
            .filter(|ridden| !heroes.contains(ridden.rider))
            .map_or(entity, |ridden| ridden.rider)
    });
    let picked = target.filter(|&entity| {
        creatures
            .get(entity)
            .is_ok_and(|(mind, health)| mind.hostile() && health.current > 0)
    });
    let at_once = keys.pressed(crate::controls::Action::StrikeAtOnce);
    for (hero, transform, attack, playing, deaf) in &mut heroes {
        // Where the cursor's line of sight meets the hero's height: the air it strikes, Ctrl held
        // and no creature under the cursor, whatever it attacked before (docs/decisions/fight.md,
        // "Ctrl click on the ground strikes the air").
        let point = crate::pick::at_height(ray, transform.translation.y);
        aim.0 = picked.is_some() || at_once;
        // Holding `+0x200` bit `0x10`, it loses the click, the attack it orders and the walk
        // that would end its attack alike (`0x52FB88`, `0x52EE6B`; `hero::Deaf`).
        if deaf {
            continue;
        }
        let next = Attack {
            target: picked,
            point,
            at_once,
            ends: false,
            held: true,
            asked: true,
            spoke: false,
            phase: Phase::Ordered,
            special: None,
            goes_on: false,
        };
        match (aim.0, attack) {
            // A click on a foe while an attack is already under way updates its target without
            // resetting the AI's sub-state (`0x52FD8F`–`0x52FDE3`; docs/re/fight.md, "From the
            // AI's states 4 and 8"), and on the same target keeps that its first strike spoke.
            (true, Some(mut attack)) => {
                let spoke = attack.spoke && attack.target == next.target;
                let phase = if !next.at_once && !attack.at_once && attack.special.is_none() {
                    attack.phase
                } else {
                    next.phase
                };
                *attack = Attack {
                    spoke,
                    phase,
                    ..next
                };
            }
            (true, None) => {
                let mut hero = commands.entity(hero);
                // An art under way keeps its order, as the button leaves it (`making::aim`):
                // the attack waits for its act, or its end (`engage`, #1215, #4203).
                if !playing {
                    hero.remove::<crate::making::Making>()
                        .insert(crate::making::Cut);
                }
                hero.insert(next);
            }
            (false, Some(mut attack)) => attack.ends = true,
            (false, None) => {}
        }
        if let Some(target) = picked {
            debug!("attack: the hero attacks {target}");
        }
    }
}

/// Whether an attack ordered while the art `playing` plays waits at this frame ([`engage`]): until
/// the second tick after the art's last act ([`crate::making::Playing::lets_go`]), and on while a
/// combo runs (`combo_runs`), whose next step or end past its last takes it away
/// (`0x53AA63`–`0x53AAC8`; docs/re/arts.md, "A left click during a combo").
pub(crate) fn waits_for_art(playing: Option<&crate::making::Playing>, combo_runs: bool) -> bool {
    playing.is_some_and(|playing| !playing.lets_go() || combo_runs)
}

/// What a gun's shot needs to strike: the shooter's gun's muzzle ([`crate::gun_fires::muzzle`])
/// and the terrain's line of sight or flight ([`crate::making::in_sight`]).
type GunSight<'w, 's> = (
    Query<'w, 's, &'static Children>,
    Query<'w, 's, (&'static Name, &'static GlobalTransform)>,
    crate::making::Worn<'w, 's>,
    Option<Res<'w, crate::terrain::Heights>>,
    Option<Res<'w, crate::daynight::Dungeons>>,
);

/// The strike of the hero's gun's shot as its clip begins (`0x4DD12C`–`0x4DD331`, and at a held
/// shot's going on `0x4DF3DB`–`0x4DF586`; docs/re/fight.md, "A gun's shot", #3960): the attack
/// action's plain hit at its target, of its share and at range, where the gun's model has its
/// muzzle, the bone whose flash shows with it, and a line of sight or flight leads from the hero
/// on its level to the target; none at a point, which names no creature. Nothing flies.
fn gun_strike(
    hero: Entity,
    (here, level): (Vec3, crate::terrain::Level),
    (target, at): (Option<Entity>, Option<Vec3>),
    share: f32,
    (children, bones, worn, heights, dungeons): &GunSight,
) -> Option<fight::Hit> {
    let (target, at) = (target?, at?);
    crate::gun_fires::muzzle(hero, children, (bones, worn))?;
    let heights = heights.as_deref()?;
    let dungeon = dungeons
        .as_deref()
        .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
    crate::making::in_sight(here, at, level, (heights, dungeon)).then_some(fight::Hit {
        fixed: None,
        kind: fight::Kind::Plain,
        word: fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
        attacker: hero,
        target,
        share,
        ranged: true,
        art: None,
    })
}

/// The hero's attack (the AI's state 4 for a hero, docs/re/fight.md), deciding at the world's
/// ticks ([`Phase`], #617): the click's order taken at a tick, it decides at the next, but a
/// strike in the air, which strikes at the first tick ([`Attack::in_the_air`]); farther
/// than its band from its target it runs to it, after it as it moves, its move ending between
/// ticks only nearer than its reach while keeping its gait clip (`0x5987E8`) and striking at once
/// at the first tick in its band (`0x4E4536`–`0x4E46C0`); deciding in the band, it stops and turns
/// to the target, and at the next tick strikes: one of its attack clips, its first four times in five (`minds::hero_attack`), once,
/// at the game's speed, which hits at the first tick past the clip's fractions (0.5 for a first of 0; a second where there is one) when the
/// target is then within 1.5 times the reach, its strikes at an even pace; a shot's arrow leaves
/// the bow at the frame its clip reaches its share for it (`minds::loose_at`), or its motion's
/// repaired release, rather than at its hit's tick (docs/decisions/fight.md, "Arrows leave the bow
/// before it swings aside"). It strikes again while the button that sent it is held or a click
/// asks for another (the original's attack action keeps its first half while the button is held,
/// #705), until the target dies or turns from hostile; a strike at once or in
/// the air is one. With the button held, the next strike starts as soon as this one's hits are
/// struck and its clip has the turn to the next left (`minds::strike_gives_way`, #707), at any
/// frame as the clip queued at the hit starts; a click waits for the clip's end, which a tick
/// sees, and strikes then; a strike that does not chain ends there and its AI decides again at
/// the next tick. An unheld shot's action ends at the second tick after its arrow, its clip
/// playing out, and a click kept meanwhile is taken as a new click's order then.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn engage(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut dice: ResMut<Dice>,
    clips: Option<Res<Clips>>,
    speed: Res<GameSpeed>,
    (animations, factors, releases): (
        Res<Assets<AnimationClip>>,
        Res<crate::motions::Factors>,
        Res<crate::motions::Releases>,
    ),
    mut heroes: Query<
        (
            Entity,
            &mut Transform,
            &mut Body,
            &mut Attack,
            Option<&mut Striking>,
            Option<&fight::Combat>,
            Option<&crate::hero::Size>,
            Option<&fight::Holding>,
            Option<&fight::Frenzy>,
            Option<&crate::effects::Effects>,
            Option<&crate::making::Playing>,
            Option<&crate::riding::Seat>,
            Option<&mut ShotChain>,
            Has<crate::ai::Shoos>,
        ),
        (
            Without<Dies>,
            Without<crate::fight::Downed>,
            Without<crate::fight::Pushed>,
        ),
    >,
    targets: Query<
        (
            &GlobalTransform,
            &Health,
            Option<&crate::ai::Mind>,
            Option<&crate::crowd::InTheWay>,
        ),
        Without<Dies>,
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    (mut hits, mut shots, mut bolts, mut pushes): (
        MessageWriter<fight::Hit>,
        MessageWriter<crate::arrows::Loose>,
        MessageWriter<crate::bolts::Fire>,
        MessageWriter<crate::ai::Push>,
    ),
    mut lines: MessageWriter<crate::voices::Speak>,
    (mut blows, mut fires): (
        MessageWriter<crate::sfx::Blow>,
        MessageWriter<crate::sfx::Gunfire>,
    ),
    (difficulty, arts, the_hero, under, nearest, arsenal, combo, rules): (
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::hero::Hero>>,
        Res<crate::under_cursor::UnderCursor>,
        Res<crate::crowd::Nearest>,
        Option<Res<crate::arsenal::Arsenal>>,
        Option<Res<crate::combos::ComboRun>>,
        Option<Res<fight::Rules>>,
    ),
    sight: GunSight,
) {
    let Some(clips) = clips else {
        return;
    };
    let difficulty = difficulty.map_or_else(Default::default, |difficulty| difficulty.0);
    // The hold of set 60's cages: the plant cage's value 0 at their level (`0x4E07F4`, #2547).
    let bind_seconds = arts.as_deref().and_then(|arts| {
        let cage = arts
            .tables
            .spells
            .iter()
            .find(|spell| spell.id == opensacred_rules::spells::CAGE)?;
        let seconds = opensacred_rules::spells::value(cage, 0, minds::BIND_LEVEL);
        Some(u16::try_from(seconds).map_or(f32::MAX, f32::from))
    });
    for (
        hero,
        mut transform,
        mut body,
        mut attack,
        striking,
        combat,
        size,
        holding,
        frenzy,
        effects,
        playing,
        seat,
        mut chain,
        shooed,
    ) in &mut heroes
    {
        // Ordered while an art plays, it waits until the second tick after the art's last act,
        // or the art's end (`aim`, #1215; docs/re/arts.md, "The click after the act", #4203), a
        // Ctrl click on the ground too (docs/decisions/arts.md, "A Ctrl click on the ground while
        // an art plays"); while a combo runs it waits on, its next step or its end past its last
        // taking the click away (`combos`, `0x53AA63`–`0x53AAC8`; docs/re/arts.md, "A left click
        // during a combo").
        let combo_runs = combo
            .as_deref()
            .is_some_and(|combo| combo.running.is_some());
        if waits_for_art(playing, combo_runs) {
            continue;
        }
        let target = attack
            .target
            .and_then(|target| targets.get(target).ok())
            .filter(|(_, health, ..)| health.current > 0);
        // Its target alive and hostile to it, which a held strike's chain and a held shot's going
        // on ask, and the attack's going on after a strike (`0x549080`, `0x548F60` at `0x4E67E4`
        // and `0x4E67F4`; docs/re/fight.md, "The hero's attack").
        let foe = target
            .and_then(|(_, _, mind, _)| mind)
            .is_some_and(|mind| mind.hostile());
        // With the Seraphim's effect 17, or 16 beyond 200, it shoots bolts (`0x53A170` at
        // `0x53AACE`), by the effect 16's clip where that holds (`Bolt::of`).
        let bolt = effects.and_then(|effects| {
            let distance = target.map(|(at, ..)| {
                (at.translation() - transform.translation)
                    .with_y(0.0)
                    .length()
            });
            Bolt::of(effects.holds(BFG), effects.holds(RAILGUN), distance)
        });
        // The bolts its shot looses as it looses them, the effect 17's, else the effect 16's from
        // its staff in its hand (`Bolt::fired`).
        let staff = arsenal
            .as_deref()
            .is_some_and(crate::arsenal::Arsenal::staff);
        let fired = effects
            .and_then(|effects| Bolt::fired(effects.holds(BFG), effects.holds(RAILGUN), staff));
        // With a bow or a crossbow in hand it shoots (the AI's state 8 for a hero, #784).
        let ranged = holding.is_some_and(|holding| holding.0.ranged) || bolt.is_some();
        // The class of what it holds and its hits' share of a strike (`0x4EA1F0`, `0x4EA3F0`).
        let class = holding.map_or(0, |holding| holding.0.class);
        let share = holding.map_or(1.0, |holding| holding.0.share());
        // From the saddle it strikes by its own clip (`0x5467A0`; docs/re/horses.md,
        // "Fighting from horseback").
        let riding = seat.is_some_and(|seat| seat.ridden().is_some());
        // The type of the horse it rides, which a shot's turn of it reads.
        let mount = seat
            .and_then(crate::riding::Seat::ridden)
            .and_then(|horse| targets.get(horse).ok())
            .and_then(|(_, _, mind, _)| mind)
            .map_or(0, |mind| mind.creature);
        // The reach of the hero and its target, by their own sizes (`0x4DBC60`, #642;
        // docs/re/horses.md, "Fighting from horseback").
        let reach = minds::reach(
            size.map_or(minds::SIZE, |size| size.0),
            target
                .and_then(|(_, _, mind, _)| mind)
                .map_or(minds::SIZE, |mind| mind.size()),
        );
        // The level it stands on, which the hero's way to it is tested on (`0x4F8560`), and
        // whether the hero stands on it, its layer and its floor, on which alone its melee
        // strikes (`0x4E1DE8`–`0x4E1E12`; docs/re/fight.md, "Across a building's levels", #4379).
        let onto = target.and_then(|(.., way)| way).map(|way| way.level);
        let levels_meet = onto.is_none_or(|onto| onto == body.level());
        // A ranged fighter or a mage, which set 60's cages take (`0x4E07D2`).
        let bindable = target
            .and_then(|(_, _, mind, _)| mind)
            .is_some_and(|mind| minds::bindable(mind.ranged, mind.creature, mind.spell));
        let mut target = target.map(|(at, ..)| at.translation());
        let here = transform.translation;
        let Some((mut player, mut transitions)) =
            clips.player.and_then(|player| players.get_mut(player).ok())
        else {
            continue;
        };
        // At its attack speed (`0x4E4CF0`): its strikes' `+0x210` stays 1, held or clicked (#704).
        // Quickened by the Dwarf's frenzy and braked by `Kampfdaemonbremse` (`0x584FE0`).
        let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
        let attack_speed =
            fight::attack_speed(combat, frenzy, (kind, effects, rules.as_deref())) / 100.0;
        // A shot at its attack speed times its chain, a gun's at its type's factor in place of
        // the chain (`0x4DCB80`, `0x4DCD0F`; [`ShotChain`], #3568), the gun in its right hand.
        let gun = holding.is_some_and(|holding| holding.0.gun);
        let kept = chain.as_ref().map_or(1.0, |chain| chain.0);
        let chained = if ranged {
            let gun = gun.then(|| {
                the_hero
                    .as_ref()
                    .and_then(|the_hero| the_hero.armed.kind)
                    .unwrap_or_default()
            });
            opensacred_rules::fight::shot_rate(attack_speed, kept, gun)
        } else {
            attack_speed
        };
        // A shot of bolts at its own rate by the attack speed (`0x4DCB80`).
        let rate = |bolt: Option<Bolt>| bolt.map_or(chained, |bolt| bolt.rate(chained));
        let ticked = tick.seconds.is_some();
        // The held button's next strike's blend, over what is left of the one before.
        let mut blend = None;
        // Whether a strike starts at this frame whatever the AI's step: the next of a held button
        // or of a click.
        let mut now = false;
        // A shot whose action is over plays its clip out (`0x4DCB80`'s sub-state 2) as the attack
        // decides anew, and goes as the clip ends ([`play_out`] where the attack has ended).
        let striking = match striking {
            Some(striking) if striking.over => {
                if player
                    .animation(striking.node)
                    .is_none_or(bevy::animation::ActiveAnimation::is_finished)
                {
                    commands.entity(hero).remove::<Striking>();
                }
                None
            }
            striking => striking,
        };
        if let Some(mut striking) = striking {
            // The strike stays what it began as, a shot or a swing, whatever its target does as
            // it plays: the decision chooses the action, which holds to its end (`0x53A170` at
            // `0x53AACE`), so that a swing of the effect 16's staff whose target dies or steps
            // beyond 200 looses no arrow and goes on as no shot (#4325).
            let ranged = holding.is_some_and(|holding| holding.0.ranged) || striking.bolt.is_some();
            // A loaded save's strike plays its clip again from its start at its own rate
            // (docs/decisions/fight.md, "Clips at their own rate after a load").
            if std::mem::take(&mut striking.resume) {
                transitions
                    .play(&mut player, striking.node, Duration::ZERO)
                    .set_speed(striking.rate);
            }
            let Some(active) = player.animation(striking.node) else {
                commands.entity(hero).remove::<Striking>();
                continue;
            };
            // On horseback, plain strikes (`0x4E65D5`) and shots (`0x4DD7CC`) turn the mount at
            // each tick while playing/aiming as well as at start (docs/re/horses.md, "Fighting
            // from horseback").
            let turn_mount = |transform: &mut Transform, toward: Vec3| {
                let turn = if ranged {
                    opensacred_rules::horses::MountTurn::Shot
                } else {
                    opensacred_rules::horses::MountTurn::Strike
                };
                let rider = arts.as_deref().map_or(0, |arts| arts.kind);
                if let Some(facing) =
                    crate::riding::mount_facing(toward - here, turn, (rider, mount))
                {
                    transform.rotation = facing;
                }
            };
            if ticked && riding {
                turn_mount(&mut transform, target.unwrap_or(attack.point));
            }
            let done = active.seek_time() / striking.length;
            // A shot of arrows: its arrow its one hit.
            let arrow = ranged && !gun && striking.bolt.is_none();
            // The action tests its hits at its steps, the world's ticks, alone (`0x4EA1F0`); with
            // two weapons it hits twice whatever its clip, each hit of half the share (`0x4EA3F0`,
            // #2748), the hero being of the heroes' class, which takes its second hit (#3686).
            // A railgun's second bolt once its clip's second fraction is left (`0x4DE20A`, #4398).
            let firing = striking.bolt.and(fired);
            let due = ticked
                && !arrow
                && match firing {
                    Some(Bolt::Railgun) if striking.struck == 1 => {
                        opensacred_rules::arts::second_bolt_due(done, striking.fractions[1])
                    }
                    _ => minds::hit_due(striking.fractions, striking.struck, done, class, true),
                };
            if ticked && striking.loosed {
                striking.after = Some(striking.after.map_or(0, |after| after.saturating_add(1)));
            }
            // Its shot's arrow leaves the bow at the frame its clip reaches its share for it, its
            // first fraction as a creature's (`minds::loose_at`, `0x4DD90E`), or its repaired
            // release, not at the tick after (docs/decisions/fight.md, "Arrows leave the bow before
            // it swings aside"), from its left hand toward its target (`0x4EB700`), which the
            // arrows fly and hit, with its bow's sound as a creature's (`0x4DCB80`, #1475); one of
            // a Ctrl click on the ground toward the click's point, which names no creature (seen,
            // #3577). A gun's looses nothing, its strike struck as its clip began (`0x4DE6BB`,
            // #3960).
            let looses = arrow
                && !striking.loosed
                && done
                    >= striking
                        .release
                        .unwrap_or_else(|| minds::loose_at(striking.fractions[0]));
            if looses {
                debug!(
                    "attack: the hero's arrow leaves at {done:.3} of its clip, its release {:?}",
                    striking.release
                );
                striking.loosed = true;
                striking.struck = 1;
                striking.after = ticked.then_some(0);
                blows.write(crate::sfx::Blow::Shot { shooter: hero });
                // Every bow or crossbow arrow release speaks `ATTACK` right after `SHOOT`
                // (`0x4DF06C` in `0x4DCB80`); guns and bolts speak none.
                lines.write(crate::voices::Speak {
                    speaker: hero,
                    group: crate::voices::ATTACK,
                });
                shots.write(crate::arrows::Loose {
                    shooter: hero,
                    target: attack.target.unwrap_or(Entity::PLACEHOLDER),
                    at: attack.target.is_none().then_some(attack.point),
                    special: attack.special,
                });
            }
            if due {
                striking.struck += 1;
                if striking.bolt.is_some() {
                    // Its first bolt leaves at the clip's first hit toward its target, or the point
                    // it strikes (`0x4DDD2A`, `0x4DE162`, `0x4DE5EC`), a railgun's second at its
                    // own tick, which the bolts fly and hit; none where it looses none.
                    let only = u32::from(striking.struck) - 1;
                    if let Some(bolt) = firing
                        && only < bolt.count()
                    {
                        bolts.write(crate::bolts::Fire {
                            shooter: hero,
                            toward: target.unwrap_or(attack.point),
                            bolt,
                            only: Some(only),
                        });
                    }
                } else if !ranged
                    && levels_meet
                    && let (Some(entity), Some(at)) = (attack.target, target)
                    && minds::hit_lands((at - here).with_y(0.0).length(), reach, true, false)
                {
                    // The swing at a hit within reach on the same floor (`0x4EA3F0`, `0x4EA6FD`,
                    // #712); a gun's shot counts its hits alone, its strike struck as its clip
                    // began, near or far.
                    blows.write(crate::sfx::Blow::Swing {
                        striker: hero,
                        air: None,
                    });
                    hits.write(fight::Hit {
                        fixed: None,
                        kind: fight::Kind::Plain,
                        word: fight::Word::None,
                        ward: false,
                        object: false,
                        weapon: None,
                        attacker: hero,
                        target: entity,
                        share,
                        ranged: false,
                        art: None,
                    });
                }
            }
            // A Ctrl click on the ground in mid-shot with a ranged weapon in hand: at the tick
            // after it the decision finds the shot playing, raises the chain by 0.1 up to 1.7 and
            // sets the flag by which the shot goes on once, at the click's point (the state 8,
            // `0x52EEEC`–`0x52EF16`, `0x4DC51A`; seen, #3568, #3577).
            if ticked
                && attack.phase == Phase::Ordered
                && attack.at_once
                && attack.target.is_none()
                && striking.bolt.is_none()
                && holding.is_some_and(|holding| holding.0.ranged)
            {
                let raised = minds::ground_shot_chain(kept);
                match chain.as_mut() {
                    Some(chain) => chain.0 = raised,
                    None => {
                        commands.entity(hero).insert(ShotChain(raised));
                    }
                }
                debug!("attack: a Ctrl click on the ground raises the hero's chain to {raised:.1}");
                attack.goes_on = true;
                attack.phase = Phase::Deciding;
                continue;
            }
            // With the button held, the foe alive under the cursor, another than its target,
            // becomes the target of the shot that would go on, so that it shoots on at it
            // (`cMouse +0x6C`, `0x549000`, `0x4DF142`–`0x4DF16D`; seen, #3578).
            let left = (striking.length - active.seek_time()).max(0.0) / active.speed().max(0.001);
            if ranged
                && ticked
                && striking.struck > 0
                && attack.held
                && minds::held_shot_goes_on(left)
                && let Some((foe, at)) = under
                    .0
                    .filter(|&foe| Some(foe) != attack.target && foe != hero)
                    .and_then(|foe| {
                        let (at, health, mind, _) = targets.get(foe).ok()?;
                        (health.current > 0 && mind.is_some_and(|mind| mind.hostile()))
                            .then(|| (foe, at.translation()))
                    })
            {
                debug!("attack: the hero's held shot turns to {foe} under the cursor");
                attack.target = Some(foe);
                target = Some(at);
                if riding {
                    turn_mount(&mut transform, at);
                }
            }
            // Its shot, the button held and its target alive and hostile, or its flag set whatever
            // both, no art's arrow and its bolts' effect still on it, goes on: at the first tick
            // with less than 0.1 s of its clip left, the clip plays again an eighth in at its
            // attack speed times its chain as it was, the chain raised by 0.1 up to 1.5, the flag
            // cleared, and looses anew; a shot of the effect 17 or of a gun from its start at the
            // speed it had (`0x4DFC8D`, `0x4DF306`, `0x4DF109`; seen, #3563, #3568). A plain click
            // while it plays goes on with nothing: its own shot follows the shot's end.
            if ranged
                && ticked
                && striking.struck > 0
                && attack.special.is_none()
                && (attack.goes_on || (attack.held && foe))
                && !attack.ends
                && (striking.bolt.is_none() || bolt.is_some())
                && minds::held_shot_goes_on(left)
            {
                let whole = firing == Some(Bolt::Railgun) || gun;
                let played = if whole {
                    active.speed()
                } else {
                    speed.0 * attack_speed * kept * striking.factor
                };
                if let Some(active) = player.animation_mut(striking.node) {
                    active.replay();
                    active.seek_to(minds::held_shot_restart(striking.length, whole));
                    active.set_speed(played);
                }
                striking.rate = played;
                let raised = minds::held_shot_chain(kept);
                match chain.as_mut() {
                    Some(chain) => chain.0 = raised,
                    None => {
                        commands.entity(hero).insert(ShotChain(raised));
                    }
                }
                debug!("attack: the hero's shot goes on at {played:.3}, its chain {raised:.1}");
                attack.goes_on = false;
                striking.struck = 0;
                striking.loosed = false;
                striking.after = None;
                if striking.bolt.is_none() {
                    fires.write(crate::sfx::Gunfire { shooter: hero });
                    if gun
                        && let Some(hit) = gun_strike(
                            hero,
                            (here, body.level()),
                            (attack.target, target),
                            share,
                            &sight,
                        )
                    {
                        blows.write(crate::sfx::Blow::Swing {
                            striker: hero,
                            air: None,
                        });
                        hits.write(hit);
                    }
                }
                continue;
            }
            // With the button held, the next strike starts before this one's clip ends, the one
            // fading into the other over what is left (`0x5491F0`, #707); a shot goes on instead.
            let rate = rate(striking.bolt);
            if attack.held
                && !ranged
                && !attack.at_once
                && !attack.ends
                && foe
                && minds::strike_gives_way(striking.fractions, striking.struck, (left, rate), class)
            {
                commands.entity(hero).remove::<Striking>();
                blend = Some(Duration::from_secs_f32(left.max(0.001)));
                now = true;
            } else if arrow
                && !attack.held
                && !attack.goes_on
                && striking.after.is_some_and(|after| {
                    minds::strike_ends(Some(minds::SHOT_ENDS_AFTER), after, false)
                })
            {
                // An unheld shot's action ends at the second tick after its arrow, its clip
                // playing out (`0x4DFD47`); a click kept meanwhile takes the state 8 at the next
                // tick and shoots after, as a new click (the state 1 waits for the shot's end,
                // `0x53AB68`; seen, 0.33 s after the end).
                striking.over = true;
                debug!("attack: the hero's shot ends at {done:.3} of its clip");
                if minds::attack_ends(attack.at_once, attack.ends, foe, attack.asked) {
                    ended(&mut commands, hero, &attack);
                } else {
                    attack.phase = Phase::Ordered;
                }
                continue;
            } else if !(ticked && active.is_finished()) {
                continue;
            } else {
                commands.entity(hero).remove::<Striking>();
                if minds::attack_ends(
                    attack.at_once,
                    attack.ends,
                    foe,
                    attack.held || attack.asked,
                ) {
                    ended(&mut commands, hero, &attack);
                    continue;
                }
                if !attack.asked {
                    // Not chained, the action ends and the AI decides again (the sub-state 6).
                    attack.phase = Phase::Deciding;
                    continue;
                }
                now = true;
            }
        }
        if !now && !ticked {
            // Between the ticks only the come-on walk's own stop ends movement (`0x5987E8`–
            // `0x5989C1`, `0x59892D`–`0x598936`): for melee, strictly nearer than `R` (`+0x176`,
            // 45 units inside the hero's strike band) on the target's level, leaving the gait clip
            // playing until the next tick (`+0x152 = 2`, `body.arrives()`).
            if attack.phase == Phase::ComesOn
                && !attack.ends
                && body.target().is_some()
                && let Some(at) = target
            {
                let distance = (at - here).with_y(0.0).length();
                let arrived = if ranged {
                    !minds::hero_comes_on_to_shoot(false, distance, true)
                } else {
                    minds::hero_come_on_arrives(distance, reach, levels_meet)
                };
                if arrived {
                    body.arrives();
                }
            }
            continue;
        }
        let aimed = match (attack.target, target) {
            (Some(_), Some(at)) => at,
            (None, _) if attack.at_once => attack.point,
            _ => {
                commands.entity(hero).remove::<Attack>();
                continue;
            }
        };
        if attack.ends {
            commands.entity(hero).remove::<Attack>();
            continue;
        }
        if !now && attack.phase == Phase::Ordered && !attack.in_the_air() {
            // The click's order taken at this tick, it decides at the next. In melee, the hero of
            // set 60 first cages a ranged fighter or a mage beyond 200 by `R(0, 99)` below
            // `⌊30·D⌋`: ten cages of the plant cage at the level 2 (the AI's sub-state 0,
            // `0x4E06FD`–`0x4E09D1`; #2547).
            if !ranged
                && holding.is_some_and(|holding| holding.0.sets.binds())
                && let (Some(entity), Some(at), Some(seconds)) =
                    (attack.target, target, bind_seconds)
            {
                let distance = (at - here).with_y(0.0).length();
                let roll = if distance > minds::BINDS_BEYOND {
                    dice.0.below(100)
                } else {
                    u32::MAX
                };
                if minds::binds(distance, bindable, roll, difficulty) {
                    debug!("attack: the hero's set 60 cages {entity} for {seconds} s");
                    crate::plant_cages::cage(
                        &mut commands,
                        entity,
                        minds::BIND_CAGES,
                        (true, seconds),
                    );
                }
            }
            attack.phase = Phase::Deciding;
            continue;
        }
        let distance = (aimed - here).with_y(0.0).length();
        let comes_on = if ranged {
            minds::hero_comes_on_to_shoot(attack.at_once, distance, attack.phase == Phase::ComesOn)
        } else {
            minds::hero_comes_on(attack.at_once, distance, reach, levels_meet)
        };
        if comes_on {
            body.send_to(aimed, onto);
            attack.phase = Phase::ComesOn;
            continue;
        }
        // Moving as the tick finds it nearer than its band, it strikes at once and pushes its
        // target back to the band's lower bound (`0x4E4589`–`0x4E4672`; docs/re/fight.md,
        // "Stepping off its target", #4156).
        let pushed = match (attack.target, target) {
            (Some(entity), Some(at)) if !ranged && attack.phase == Phase::ComesOn => {
                let spot = |at: Vec3| minds::Spot::new(at.x, at.z);
                minds::hero_pushes(body.moving().is_some(), spot(here), spot(at), reach)
                    .map(|to| (entity, Vec3::new(to.x, at.y, to.y)))
            }
            _ => None,
        };
        if let Some((entity, to)) = pushed {
            debug!("attack: the hero walks into {entity} and pushes it to {to}");
            pushes.write(crate::ai::Push {
                creature: entity,
                to,
            });
        }
        body.stop();
        // From the saddle it turns its horse with it, off the line to its target, a strike's
        // 45° and a shot's 85° (`0x4E50CC`, `0x4E65D5`, `0x4DCF82`, `0x4DD7CC`; docs/re/horses.md,
        // "The mount's turns", #4045), at the start and at each tick.
        if !riding {
            transform.rotation = hero::facing((aimed - here).with_y(0.0));
        } else {
            let turn = if ranged {
                opensacred_rules::horses::MountTurn::Shot
            } else {
                opensacred_rules::horses::MountTurn::Strike
            };
            let rider = arts.as_deref().map_or(0, |arts| arts.kind);
            if let Some(facing) = crate::riding::mount_facing(aimed - here, turn, (rider, mount)) {
                transform.rotation = facing;
            }
        }
        if !now && attack.phase == Phase::Deciding && !attack.in_the_air() {
            // Deciding in the band (sub-state 0 -> 2, `0x4E139C`), turned to its target, it
            // strikes at the next tick; coming on (already in sub-state 2, `0x4E210A`), it
            // strikes at once (`0x4E4536`–`0x4E46C0`).
            attack.phase = Phase::InBand;
            continue;
        }
        // A shot of bolts plays its own clip, the railgun's slot 164 or the BFG's 145, where the
        // model has it (`0x4DCB80`, #1371); else one of its attack clips by its roll.
        let shot = bolt.and_then(|bolt| match bolt {
            Bolt::Railgun => clips.bolts[0].as_ref(),
            Bolt::Bfg => clips.bolts[1].as_ref(),
        });
        if let (Some(bolt), Some(_)) = (bolt, shot) {
            debug!("attack: the hero shoots its {bolt:?} bolts by their own clip");
        }
        // In the Daemon's form of 1094 every strike and shot is her form's 147 (`0x5467A0` at
        // `0x546A69`, #3887).
        let formed = clips
            .soaring
            .as_ref()
            .filter(|_| hero::soaring(effects))
            .map(|form| &form.strike);
        let strike = if riding {
            clips.riding_attack.as_ref()
        } else if formed.is_some() {
            formed
        } else {
            // Its first clip four times in five, else one of the others (`0x5467A0`, #3893).
            let count = clips.attacks.len();
            let index = if count < 2 {
                0
            } else {
                let first = dice.0.unit();
                minds::hero_attack(count, first, || dice.0.unit())
            };
            clips.attacks.get(index)
        };
        let Some((node, clip, fractions)) = shot.or(strike) else {
            commands.entity(hero).remove::<Attack>();
            continue;
        };
        // A strike's decision sets the chain back to 1.0 before the strike starts (`0x4E1443`;
        // seen, #3568).
        if !ranged && let Some(chain) = chain.as_mut() {
            chain.0 = 1.0;
        }
        let length = animations
            .get(clip)
            .map_or(1.0, AnimationClip::duration)
            .max(0.01);
        // The Dwarf's sword strike that begins the attack at its share (`0x4E5229`, #3353).
        let share = the_hero.as_ref().map_or(1.0, |the_hero| {
            minds::strike_clip_share(the_hero.creature, class, !attack.spoke)
        });
        // Times its motion's own factor, the bows' and the crossbows' of some classes
        // (`0x413610`, #3567); a stand-in reads `INVALID_MOTION` record 0 (factor `1.0`).
        let attack_stand_in =
            shot.is_none() && !riding && formed.is_none() && clips.attacks_stand_in;
        let factor = if attack_stand_in {
            1.0
        } else {
            factors.of(clip)
        };
        let asked = rate(bolt) * if bolt.is_some() { 1.0 } else { share };
        let played = speed.0 * asked * factor;
        // Blended in over its blend over the rate it asks, its motion's own factor not in it, at
        // most 0.2 s (`0x593320`): a strike's, or a shot's, a gun's none out of its stance.
        let blend = blend.unwrap_or_else(|| {
            let wanted = if ranged {
                let stance = hero::in_stance(&nearest, holding, shooed);
                minds::shot_blend(bolt, gun, stance)
            } else {
                minds::strike_blend(true)
            };
            Duration::from_secs_f32(opensacred_rules::arts::clip_blend(wanted, asked))
        });
        transitions
            .play(&mut player, *node, blend)
            .set_speed(played);
        // Over the clip of an art that has let it go, which ends with it (docs/decisions/arts.md,
        // "Art after its act ended by the attack's strike", "A Ctrl click on the ground while an
        // art plays").
        if playing.is_some() {
            debug!("attack: the hero's strike takes the action from its art");
            crate::making::cut_art(&mut commands, hero);
        }
        attack.asked = false;
        attack.phase = Phase::Deciding;
        // A melee attack's first strike speaks (`0x4E52D1`, the action's sub-state 0); chained
        // melee strikes do not (#711), while bows speak on every arrow release (`0x4DF06C`) and
        // guns and bolts speak none. A melee strike in the air swings there, once, by its attack
        // speed (`0x4E52B7`, #3346); a shot at a point sounds as its arrow leaves, as any shot's.
        if !attack.spoke {
            attack.spoke = true;
            if !ranged {
                if attack.target.is_none() {
                    blows.write(crate::sfx::Blow::Swing {
                        striker: hero,
                        air: Some(attack_speed * 100.0),
                    });
                }
                lines.write(crate::voices::Speak {
                    speaker: hero,
                    group: crate::voices::ATTACK,
                });
            }
        }
        // A shot's clip that starts fires a gun held (`0x4DD1FE`, `0x4DF442`; #1963), which
        // strikes at once (#3960).
        if ranged && bolt.is_none() {
            fires.write(crate::sfx::Gunfire { shooter: hero });
            if gun
                && let Some(hit) = gun_strike(
                    hero,
                    (here, body.level()),
                    (attack.target, target),
                    share,
                    &sight,
                )
            {
                blows.write(crate::sfx::Blow::Swing {
                    striker: hero,
                    air: None,
                });
                hits.write(hit);
            }
        }
        commands.entity(hero).insert(Striking {
            node: *node,
            length,
            factor,
            fractions: *fractions,
            release: releases
                .of(clip)
                .filter(|_| ranged && !gun && bolt.is_none()),
            struck: 0,
            loosed: false,
            bolt,
            rate: played,
            resume: false,
            after: None,
            over: false,
        });
    }
}

/// Takes away the hero's shot whose action is over and whose attack has ended as its clip ends
/// (`0x4DCB80`'s sub-state 2); one whose attack goes on [`engage`] takes away.
fn play_out(
    mut commands: Commands,
    clips: Option<Res<Clips>>,
    players: Query<&AnimationPlayer>,
    over: Query<(Entity, &Striking), Without<Attack>>,
) {
    let player = clips
        .and_then(|clips| clips.player)
        .and_then(|player| players.get(player).ok());
    for (hero, striking) in &over {
        if striking.over
            && player
                .and_then(|player| player.animation(striking.node))
                .is_none_or(bevy::animation::ActiveAnimation::is_finished)
        {
            commands.entity(hero).remove::<Striking>();
        }
    }
}

/// The hero's attack.
pub struct AttackPlugin;

impl Plugin for AttackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Aim>()
            .insert_resource(Dice(crate::seed::dice(1)))
            .add_systems(
                Update,
                (
                    aim.in_set(Control)
                        .in_set(crate::frame::OnWorld)
                        .before(hero::steer),
                    // After the arts, whose acts and ends it waits for (#4203).
                    engage
                        .after(hero::steer)
                        .after(crate::making::Made)
                        .before(hero::take_orders),
                    play_out.after(engage),
                )
                    .in_set(Unpaused)
                    .in_set(Step::HeroMove),
            );
    }
}

#[cfg(test)]
mod tests;
