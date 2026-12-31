//! The scripts' `Attack`s without an art (92, `0x4A2B40`; #1830; docs/re/netscript.md, "The
//! other kinds, the waits and the cinema"): outside the anim mode each attacker, a creature or
//! every member of a group, is sent at its target, the hero, a creature, or one member of a group
//! drawn for each attacker. Where the pair is hostile neither way, the attacker hostile to the
//! heroes, else the target hostile to them (or always where a group attacks a group) turns
//! against every side (`opensacred_rules::minds::attack_sides`), for good; then the attacker
//! fights the target where it is hostile to it (the event `0x100`), and a pair that stays
//! friendly fights not. The target is sent nothing: it fights back by its own mind.
//!
//! A creature's teleport that an `Attack` of `ECS_TELEPORT` orders ([`Phase`], #1831) is carried
//! out here too: its cast whenever it runs on the timer (`Without<sectors::OffTimer>`,
//! `0x6405D0`), its place at once when off the timer (`0x4A3E75`, `sdk_ENGINE_TP`); and its own
//! cast of the spell (`creature_casts`, [`cast_teleport`], #4760).

use bevy::prelude::*;
use opensacred_rules::minds::{self, AGAINST_EVERY_SIDE, Sided};
use opensacred_rules::spawning::Rng;

use opensacred_rules::spells;

use crate::ai::Mind;
use crate::frame::Playing;
use crate::hero::Body;
use crate::npcs::{Dies, Party, SCRIPT_GROUP, ScriptAttacks, ScriptName, Walk};
use crate::sfx::{Of, Play, Roll};
use crate::terrain::{Heights, Level};
use crate::{buildings, crowd, iso};

/// The sound of the teleport's cast at its caster (`0x7E7`).
const PHASE_SOUND: u32 = 2023;

/// A creature's teleport that a script's `Attack` of `ECS_TELEPORT` orders (`0x4A2B40`, `PHASEN`;
/// #1831), or its own cast of the spell ([`cast_teleport`], #4760), or set 46's bearer's
/// ([`send_teleport`]): where to, on which level,
/// whether it goes there with no test of the way (a cell of negative numbers), and the seconds
/// left until it is there once it casts.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the hero's attack's phase, which the saves' layout test traces by name
// (#2306); RON writes no struct names.
#[serde(rename = "ScriptAttackPhase")]
pub struct Phase {
    to: Vec3,
    level: Level,
    direct: bool,
    left: Option<f32>,
}

impl bevy::ecs::entity::MapEntities for Phase {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A script's attack's phase, which a save keeps (#3765).
impl crate::doings::Saves for Phase {
    type Saved = Phase;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl Phase {
    /// The same teleport not yet cast, as a save keeps a creature's queue (`npcs::SavedQueue`,
    /// #2890).
    pub fn again(self) -> Self {
        Self { left: None, ..self }
    }

    /// To the place `to` on the level `level`.
    pub fn to(to: Vec3, level: Level) -> Self {
        Self {
            to,
            level,
            direct: false,
            left: None,
        }
    }

    /// To the cell `(x, y)` on the floor `floor`, as the record gives it: a cell of negative
    /// numbers is the cell `|c| − 1` along each axis, which the cell's point loses its sign at
    /// (`⌊(c + 0.5) · 53.6656⌋`), reached with no test of the way while keeping `|floor|`
    /// (`0x522742`, `0x4A3E75`).
    pub fn to_cell((x, y, floor): (i32, i32, i32), heights: &Heights) -> Option<Self> {
        let direct = x < 0 && y < 0;
        let along = |c: i32| {
            if c < 0 {
                c.unsigned_abs() - 1
            } else {
                c.unsigned_abs()
            }
        };
        let (x, y) = (i32::try_from(along(x)).ok()?, i32::try_from(along(y)).ok()?);
        let floor = if direct {
            usize::try_from(floor.unsigned_abs()).ok()
        } else {
            usize::try_from(floor).ok()
        }
        .filter(|&floor| floor > 0);
        let level = floor.and_then(|floor| heights.on_floor((x, y), floor));
        Some(Self {
            direct,
            ..Self::to(iso::ground(x as f32 + 0.5, y as f32 + 0.5), level)
        })
    }
}

/// The dice of the members of a target group (`rand() % n`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x1830))
    }
}

/// The creatures that the attacks find, by their names and groups, and send.
type Creatures<'w, 's> = Query<
    'w,
    's,
    (Entity, Option<&'static ScriptName>, &'static mut Mind),
    (Without<Dies>, Without<Body>),
>;

/// An attacker's target: the hero, or a creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Hero,
    Creature(Entity),
}

/// Carries out the scripts' `Attack`s (`0x4A2B40`): group paths empty the attacker's and
/// target's script queues before sending them into combat.
fn attack(
    mut commands: Commands,
    mut attacks: ResMut<ScriptAttacks>,
    mut dice: ResMut<Dice>,
    heroes: Query<Entity, With<Body>>,
    mut creatures: Creatures,
) {
    if attacks.0.is_empty() {
        return;
    }
    for attack in std::mem::take(&mut attacks.0) {
        let party = |party: &Party| -> Vec<Entity> {
            let named = |name: &str| {
                creatures
                    .iter()
                    .find(|(_, named, _)| named.is_some_and(|named| named.0 == name))
                    .map(|(entity, ..)| entity)
            };
            match party {
                Party::Hero => Vec::new(),
                Party::Named(name) => named(name).into_iter().collect(),
                Party::Group(group) => creatures
                    .iter()
                    .filter(|(.., mind)| mind.group == Some(SCRIPT_GROUP | group))
                    .map(|(entity, ..)| entity)
                    .collect(),
            }
        };
        let attackers = party(&attack.attacker);
        let members = party(&attack.target);
        let hero = heroes.iter().next();
        let has_group =
            matches!(attack.attacker, Party::Group(_)) || matches!(attack.target, Party::Group(_));
        let groups = matches!(
            (&attack.attacker, &attack.target),
            (Party::Group(_), Party::Group(_))
        );
        for attacker in attackers {
            let target = match &attack.target {
                Party::Hero if hero.is_some() => Target::Hero,
                Party::Hero => continue,
                Party::Named(_) => match members.first() {
                    Some(&member) => Target::Creature(member),
                    None => continue,
                },
                Party::Group(_) => {
                    let Ok(n) = u32::try_from(members.len()) else {
                        continue;
                    };
                    let drawn = usize::try_from(dice.0.below(n)).unwrap_or(0);
                    match members.get(drawn) {
                        Some(&member) => Target::Creature(member),
                        None => continue,
                    }
                }
            };
            if Target::Creature(attacker) == target {
                continue;
            }
            if has_group {
                commands
                    .entity(attacker)
                    .remove::<crate::npcs::ScriptQueue>();
                match target {
                    Target::Creature(entity) => {
                        commands.entity(entity).remove::<crate::npcs::ScriptQueue>();
                    }
                    Target::Hero => {
                        if let Some(hero) = hero {
                            commands.entity(hero).remove::<crate::npcs::ScriptQueue>();
                        }
                    }
                }
            }
            send(attacker, target, groups, &mut creatures);
        }
    }
}

/// Turns one of the pair `attacker`, `target` against every side where the pair is hostile
/// neither way, then sends the attacker at its target where it is hostile to it.
fn send(attacker: Entity, target: Target, groups: bool, creatures: &mut Creatures) {
    let sides = |creatures: &Creatures, entity: Entity| {
        creatures
            .get(entity)
            .ok()
            .map(|(.., mind)| (mind.side, mind.creature))
    };
    let Some(own) = sides(creatures, attacker) else {
        return;
    };
    let other = match target {
        Target::Hero => None,
        Target::Creature(entity) => match sides(creatures, entity) {
            Some(other) => Some(other),
            None => return,
        },
    };
    let turned = match minds::attack_sides(own, other, groups) {
        Sided::Attacker => Some(attacker),
        Sided::Target => match target {
            Target::Creature(entity) => Some(entity),
            Target::Hero => None,
        },
        Sided::Neither => None,
    };
    if let Some(turned) = turned
        && let Ok((.., mut mind)) = creatures.get_mut(turned)
    {
        info!(
            "script_attacks: {turned}, a {}, turns against every side",
            mind.creature
        );
        mind.side = AGAINST_EVERY_SIDE;
    }
    let Some((side, creature)) = sides(creatures, attacker) else {
        return;
    };
    let hostile = match target {
        Target::Hero => minds::hostile_to_heroes(side, creature),
        Target::Creature(entity) => sides(creatures, entity)
            .is_some_and(|(other_side, other)| minds::hostile(side, creature, other_side, other)),
    };
    if !hostile {
        debug!("script_attacks: {attacker} is no foe of its target");
        return;
    }
    let Ok((.., mut mind)) = creatures.get_mut(attacker) else {
        return;
    };
    let goes = match target {
        Target::Hero => mind.send_at_hero(),
        Target::Creature(entity) => mind.send_at(entity),
    };
    info!("script_attacks: {attacker} sent at {target:?}: {goes}");
}

/// Carries out the scripts' teleports: a creature on the timer (`Without<sectors::OffTimer>`,
/// `+8` bit 7 via `0x6405D0`, including every queued `Attack` step, `0x59E5A6`) casts `PHASEN`
/// regardless of whether it is on screen, playing its cast's clip once (the slot of `0x522030`
/// for the spell 1, 163 but for the dragons and Anducar, #2753), its sound at it and the
/// teleport's sights at its feet and at its end (774 and 775, `teleports`, #2751), and stands at
/// its end as its departure's sight's hold ends, 3.35 s over its cast's rate later
/// (`teleports::Arrives`, #4079), as the hero's teleport takes it (`spells::teleport`): along the
/// line to the place in steps, as far as the spell's value at the level that a creature lacking
/// it casts it at, `⌊level / 5⌋ + 1`, or onto a cell of negative numbers with no test, its end
/// worked out as it casts (`0x522742`). One off the timer (`sectors::OffTimer`, `0x6405D0 == 0`)
/// on an unqueued `Attack` is put on the place at once (`0x4A3E75`, `sdk_ENGINE_TP`), moving its
/// followers and mount and stamping fog explored with no cast or sights. The departure's sight's
/// end stamps the land about the arrival explored (`explored::stamp_about`, `0x771B19`), where it
/// puts its caster there; the hero's own stamp is that of its first cell there (`explored`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn phase(
    mut commands: Commands,
    (time, heights, arts, rules): (
        Res<Time>,
        Res<Heights>,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::fight::Rules>>,
    ),
    heroes: Query<(), With<Body>>,
    mut phasing: Query<
        (
            Entity,
            &mut Phase,
            &mut Transform,
            Option<&mut Mind>,
            Option<&crate::fight::Combat>,
            Option<&crate::fight::Ranked>,
            Option<&mut crowd::InTheWay>,
            Option<&mut buildings::Layered>,
            (
                Has<crate::sectors::OffTimer>,
                Has<crate::riding::OwnHorse>,
                Option<&crate::riding::Ridden>,
            ),
        ),
        Without<Dies>,
    >,
    (mut sounds, mut arrives): (
        MessageWriter<Play>,
        MessageReader<crate::teleports::Arrives>,
    ),
    (mut land, clock, dungeons): (
        Option<ResMut<crate::explored::Land>>,
        Option<Res<crate::daynight::Clock>>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
) {
    let arrived: Vec<Entity> = arrives.read().map(|arrives| arrives.0).collect();
    for (
        entity,
        mut phase,
        mut transform,
        mut mind,
        combat,
        ranked,
        way,
        layered,
        (off_timer, own_horse, ridden),
    ) in &mut phasing
    {
        let here = transform.translation;
        let instant = match phase.left {
            None => {
                if !off_timer {
                    sounds.write(Play {
                        sound: Of::Id(PHASE_SOUND),
                        at: Some(entity),
                        rate: (0.5, Roll::None),
                    });
                    // Its end as it casts, on its own level, where the arrival's sight stands; a
                    // boss or champion takes its rank's spell factor (`0x580A10`, #5846).
                    if !phase.direct {
                        let level = way.as_ref().and_then(|way| way.level);
                        let rank = ranked.map_or(opensacred_rules::fight::Rank::Common, |r| r.0);
                        let spell_level = mind.as_deref().map_or(1, |mind| {
                            rules.as_deref().map_or_else(
                                || {
                                    opensacred_rules::fight::Rules::of(None)
                                        .creature_spell_level(mind.level, rank)
                                },
                                |rules| rules.creature_spell_level(mind.level, rank),
                            )
                        });
                        let points = arts
                            .as_ref()
                            .and_then(|arts| {
                                arts.tables.spells.iter().find(|s| s.id == spells::TELEPORT)
                            })
                            .map_or(0, |record| spells::value(record, 0, spell_level));
                        phase.to = teleport_end(&heights, here, phase.to, level, points);
                        phase.level = level;
                    }
                    if let Some(y) = heights.standing(phase.to.x, phase.to.z, phase.level) {
                        phase.to.y = y;
                    }
                    let rate = opensacred_rules::arts::cast_rate(
                        combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.0.cast),
                    );
                    phase.left = Some(spells::TELEPORT_TIME / rate);
                    let creature = mind.as_deref().map_or(0, |mind| mind.creature);
                    let slot = opensacred_rules::casts::clip(
                        spells::TELEPORT,
                        creature,
                        opensacred_rules::casts::dragon(creature),
                    );
                    commands
                        .entity(entity)
                        .remove::<Walk>()
                        .insert(crate::npcs::ScriptClip::cast(slot, rate));
                    crate::teleports::spawn(&mut commands, entity, (here, phase.to), rate);
                    continue;
                }
                // `0x4A3E75` -> `sdk_ENGINE_TP`: refuses dungeon cells for a player-owned or
                // hero-ridden horse (`0x63D1C0`).
                let player_horse =
                    own_horse || ridden.is_some_and(|ridden| heroes.contains(ridden.rider));
                if player_horse
                    && dungeons
                        .as_deref()
                        .is_some_and(|dungeons| dungeons.holds(phase.to.x, phase.to.z))
                {
                    info!(
                        "script_attacks: off-timer ECS_TELEPORT of {entity} refused: dungeon cell for player horse"
                    );
                    commands.entity(entity).remove::<Phase>();
                    continue;
                }
                true
            }
            Some(left) => {
                let left = left - time.delta_secs();
                if !arrived.contains(&entity) && left > -crate::teleports::LATE {
                    phase.left = Some(left);
                    continue;
                }
                false
            }
        };
        let level = phase.level;
        let mut to = phase.to;
        if let Some(y) = heights.standing(to.x, to.z, level) {
            to.y = y;
        }
        info!("script_attacks: {entity} teleports to {to}");
        if (instant || arrived.contains(&entity))
            && let Some(land) = land.as_deref_mut()
        {
            crate::explored::stamp_about(
                land,
                crate::paths::cell_of(to.x, to.z),
                clock.as_deref(),
                dungeons.as_deref(),
            );
        }
        transform.translation = to;
        if let Some(mut way) = way {
            way.level = level;
        }
        if let Some(mut layered) = layered {
            *layered = buildings::Layered::at(&heights, to.x, to.z, level);
        }
        if instant {
            if let Some(mind) = mind.as_deref_mut() {
                mind.stop();
            }
            let facing = transform.rotation;
            commands.queue(move |world: &mut bevy::prelude::World| {
                crate::npcs::sync_teleported_party(world, entity, to, facing, level);
            });
            commands
                .entity(entity)
                .remove::<(Phase, Walk)>()
                .insert(crate::npcs::JustPlaced);
        } else {
            commands.entity(entity).remove::<(Phase, Walk)>();
        }
    }
}

/// The teleport's two tests of a point on the level `on` (`0x522742`): whether it passes the
/// point, a cell that may be walked on or that an arrow flies over ([`Heights::passes`],
/// `0x636A60`); and whether its caster may stand there, a cell that may be walked on, in the
/// loaded sectors (`0x636DB0`).
pub(crate) fn teleport_tests(
    heights: &Heights,
    on: Level,
) -> (
    impl Fn([f32; 2]) -> bool + '_,
    impl Fn([f32; 2]) -> bool + '_,
) {
    let passes = move |[x, z]: [f32; 2]| heights.passes(crate::paths::cell_of(x, z), on);
    let stands = move |[x, z]: [f32; 2]| {
        heights.walkable_on(crate::paths::cell_of(x, z), on) && heights.standing(x, z, on).is_some()
    };
    (passes, stands)
}

/// The end of a creature's teleport from `here` toward `to` on its level `on`: along the line and
/// past `to`, which stops a player's alone, as far as `points` steps, the last point where it may
/// stand, at its ground's height there, else at `here`'s (`spells::teleport_through`,
/// `0x522742`).
fn teleport_end(heights: &Heights, here: Vec3, to: Vec3, on: Level, points: u32) -> Vec3 {
    let (passes, stands) = teleport_tests(heights, on);
    let [x, z] = spells::teleport_through([here.x, here.z], [to.x, to.z], points, passes, stands);
    Vec3::new(x, heights.standing(x, z, on).unwrap_or(here.y), z)
}

/// Sends the creature `entity`, standing at `here` on its level `on`, on the teleport of set 46's
/// bearer standing at `from` (`0x52278F`; docs/re/sets.md, "Set 46's teleport"): from `from`
/// along the line toward `toward` and past it as far as `points` steps
/// (`spells::teleport_through`), the last point where it may stand; the sights at the creature
/// and at its end (`teleports`), and it stands there [`spells::TELEPORT_TIME`] over its own cast's
/// `rate` later, or as its departure's sight's hold ends ([`phase`]).
pub(crate) fn send_teleport(
    commands: &mut Commands,
    heights: &Heights,
    entity: Entity,
    (from, here, toward, on): (Vec3, Vec3, Vec3, Level),
    (points, rate): (u32, f32),
) {
    let (passes, stands) = teleport_tests(heights, on);
    let [x, z] = spells::teleport_through(
        [from.x, from.z],
        [toward.x, toward.z],
        points,
        passes,
        stands,
    );
    let to = Vec3::new(x, heights.standing(x, z, on).unwrap_or(here.y), z);
    let rate = rate.max(f32::EPSILON);
    commands.entity(entity).insert(Phase {
        to,
        level: on,
        direct: false,
        left: Some(spells::TELEPORT_TIME / rate),
    });
    crate::teleports::spawn(commands, entity, (here, to), rate);
}

/// Sends the creature `entity` on its own cast of the teleport, its clip already playing
/// (`creature_casts`, #4760): from `here` toward `toward` on its level `on` as far as `points`
/// ([`teleport_end`]), the sights at both ends (`teleports`), and stands there
/// [`spells::TELEPORT_TIME`] over its cast's `rate` later, or as its departure's sight's hold
/// ends ([`phase`]).
pub(crate) fn cast_teleport(
    commands: &mut Commands,
    heights: &Heights,
    entity: Entity,
    (here, toward, on): (Vec3, Vec3, Level),
    (points, rate): (u32, f32),
) {
    let to = teleport_end(heights, here, toward, on, points);
    let rate = rate.max(f32::EPSILON);
    commands.entity(entity).insert(Phase {
        to,
        level: on,
        direct: false,
        left: Some(spells::TELEPORT_TIME / rate),
    });
    crate::teleports::spawn(commands, entity, (here, to), rate);
}

/// The scripts' `Attack`s.
pub struct ScriptAttacksPlugin;

impl Plugin for ScriptAttacksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>().add_systems(
            Update,
            (attack, phase)
                .after(crate::frame::Step::Models)
                .in_set(Playing),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn a_creatures_own_teleport_goes_its_steps_toward_its_target_and_stands_there_as_its_sight_ends()
     {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::house())
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                0.5,
            )))
            .add_message::<Play>()
            .add_message::<crate::teleports::Arrives>()
            .init_resource::<crate::explored::Land>()
            .add_systems(Update, phase);
        // On the open ground beside the house, toward a target 100 away along a world axis, as
        // far as 4 points: 3 steps of 10 from its own place.
        let here = iso::ground(1.5, 1.5);
        let toward = here + Vec3::Z * 100.0;
        let priest = app
            .world_mut()
            .spawn(Transform::from_translation(here))
            .id();
        let heights = Heights::house();
        let mut commands = app.world_mut().commands();
        cast_teleport(
            &mut commands,
            &heights,
            priest,
            (here, toward, None),
            (4, 1.2),
        );
        app.world_mut().flush();
        let to = here + Vec3::Z * 30.0;
        let phase = *app.world().get::<Phase>(priest).unwrap();
        assert!((phase.to - to).length() < 1e-3, "{}", phase.to);
        let left = phase.left.unwrap();
        assert!((left - spells::TELEPORT_TIME / 1.2).abs() < 1e-5);
        // It stands where it was until its departure's sight's hold ends (`teleports`), then at
        // its end.
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(
            app.world().get::<Transform>(priest).unwrap().translation,
            here
        );
        assert!(
            !app.world()
                .resource::<crate::explored::Land>()
                .explored(crate::paths::cell_of(to.x, to.z))
        );
        app.world_mut()
            .write_message(crate::teleports::Arrives(priest));
        app.update();
        let now = app.world().get::<Transform>(priest).unwrap().translation;
        assert!((now - to).length() < 1e-3, "{now}");
        assert!(app.world().get::<Phase>(priest).is_none());
        // Its departure's end stamps the land about its arrival explored (`0x771B19`).
        let land = app.world().resource::<crate::explored::Land>();
        let (x, y) = crate::paths::cell_of(to.x, to.z);
        assert!(land.explored((x, y)) && land.explored((x + 5, y + 5)));
    }

    #[test]
    fn a_creatures_own_teleport_passes_a_target_nearer_than_its_reach() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        // Its target 15 away along a world axis, as far as 4 points: past it, 3 steps of 10.
        let here = iso::ground(1.5, 1.5);
        let toward = here + Vec3::Z * 15.0;
        let priest = app
            .world_mut()
            .spawn(Transform::from_translation(here))
            .id();
        let heights = Heights::house();
        let mut commands = app.world_mut().commands();
        cast_teleport(
            &mut commands,
            &heights,
            priest,
            (here, toward, None),
            (4, 1.2),
        );
        app.world_mut().flush();
        let phase = *app.world().get::<Phase>(priest).unwrap();
        let to = here + Vec3::Z * 30.0;
        assert!((phase.to - to).length() < 1e-3, "{}", phase.to);
    }

    #[test]
    fn set_46s_teleport_sends_a_creature_from_its_bearers_place_on_past_the_point() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        // Its bearer on the open ground beside the house, the point 20 from him along a world
        // axis, the creature 50 off him: as far as 4 points from him, past the point.
        let from = iso::ground(1.5, 1.5);
        let toward = from + Vec3::Z * 20.0;
        let here = from + Vec3::X * 50.0;
        let goblin = app
            .world_mut()
            .spawn(Transform::from_translation(here))
            .id();
        let heights = Heights::house();
        let mut commands = app.world_mut().commands();
        send_teleport(
            &mut commands,
            &heights,
            goblin,
            (from, here, toward, None),
            (4, 1.2),
        );
        app.world_mut().flush();
        let phase = *app.world().get::<Phase>(goblin).unwrap();
        let to = from + Vec3::Z * 30.0;
        assert!((phase.to - to).length() < 1e-3, "{}", phase.to);
        assert!((phase.left.unwrap() - spells::TELEPORT_TIME / 1.2).abs() < 1e-5);
    }

    #[test]
    fn a_teleport_passes_a_cell_that_arrows_fly_over_but_stands_only_on_one_walked_on() {
        // docs/re/arts.md, "`PHASEN` (1), the teleport": each point passes `0x636A60`, a cell
        // walked on or of the ground byte's low nibble 2; its end the last on which it may stand
        // (`0x636DB0`, a cell walked on).
        let heights = Heights::row(&[0x40, 0x42, 0x40]);
        let here = iso::ground(0.5, 0.5);
        let toward = iso::ground(2.5, 0.5);
        // Ten points 10 apart along the row: over the water of cell 1 onto cell 2.
        let end = teleport_end(&heights, here, toward, None, 10);
        assert!((end - (here + Vec3::X * 90.0)).length() < 1e-3, "{end}");
        // Seven: its last four points on the water, where it may not stand.
        let end = teleport_end(&heights, here, toward, None, 7);
        assert!((end - (here + Vec3::X * 20.0)).length() < 1e-3, "{end}");
    }

    #[test]
    fn a_teleport_to_a_cell_of_negative_numbers_lands_a_cell_short_with_no_test_and_keeps_floor() {
        let heights = Heights::built_house();
        // Quest 1002's (−1655, −2409, 0): on 1654, 2408 of the ground, straight there.
        let phase = Phase::to_cell((-1655, -2409, 0), &heights).unwrap();
        assert!(phase.direct);
        assert_eq!(phase.to, iso::ground(1654.5, 2408.5));
        assert_eq!(phase.level, None);
        // `Init61`'s `posMagierEnklaveShareefECS` form: negative cell with floor 1 keeps floor 1
        // (`0x522742`, `abs(floor)`). `Heights::built_house()` puts floor 1 over cell (5, 5).
        let floor1 = heights.on_floor((5, 5), 1).expect("floor 1 at (5, 5)");
        let upper = Phase::to_cell((-6, -6, 1), &heights).unwrap();
        assert!(upper.direct);
        assert_eq!(upper.to, iso::ground(5.5, 5.5));
        assert_eq!(upper.level, Some(floor1));
        let neg_floor = Phase::to_cell((-6, -6, -1), &heights).unwrap();
        assert_eq!(neg_floor.level, Some(floor1));
        // A cell of its own, by the way's tests.
        let phase = Phase::to_cell((3252, 2583, 0), &heights).unwrap();
        assert!(!phase.direct && phase.left.is_none());
        assert_eq!(phase.to, iso::ground(3252.5, 2583.5));
    }

    #[test]
    fn a_boss_or_champion_phasing_by_script_takes_its_ranks_teleport_reach() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::row(&[0x40; 10]))
            .insert_resource(crate::fight::Rules::default())
            .insert_resource(crate::arts::HeroArts {
                tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                    spells: vec![opensacred_data::tables::Spell {
                        id: spells::TELEPORT,
                        name: 0,
                        description: 0,
                        short_description: 0,
                        icon: String::new(),
                        sprites: [0; 3],
                        launch: 0,
                        regeneration: [0, 0],
                        effects: [[0, 0]; 13],
                        values: [[2, 1], [0, 0], [0, 0]],
                        caps: [0; 3],
                        element: 0,
                        classes: 0,
                        flags: 0,
                    }],
                    weapon_arts: Vec::new(),
                }),
                ..default()
            })
            .add_message::<Play>()
            .add_message::<crate::teleports::Arrives>()
            .add_systems(Update, phase);
        let here = iso::ground(0.5, 0.5);
        let target = here + Vec3::X * 500.0;
        let spawn = |app: &mut App, rank: Option<opensacred_rules::fight::Rank>| {
            let mut mind = Mind::new(here, 0, (false, true), None, [0.0; 2], (76, 0));
            mind.level = 45;
            let mut entity = app.world_mut().spawn((
                Transform::from_translation(here),
                Phase {
                    to: target,
                    level: None,
                    direct: false,
                    left: None,
                },
                mind,
            ));
            if let Some(rank) = rank {
                entity.insert(crate::fight::Ranked(rank));
            }
            entity.id()
        };
        let common = spawn(&mut app, None);
        let champion = spawn(&mut app, Some(opensacred_rules::fight::Rank::Champion));
        let boss = spawn(&mut app, Some(opensacred_rules::fight::Rank::Boss));
        app.update();
        let reach = |entity| (app.world().get::<Phase>(entity).unwrap().to - here).length();
        // Level 45: base spell level 10 (points 12 -> 110 u); champion (1.2x -> 12, 14 -> 130);
        // boss (1.4_f32 * 10 = 13.99999976 -> 13, 15 -> 140).
        assert!((reach(common) - 110.0).abs() < 1e-3, "{}", reach(common));
        assert!(
            (reach(champion) - 130.0).abs() < 1e-3,
            "{}",
            reach(champion)
        );
        assert!((reach(boss) - 140.0).abs() < 1e-3, "{}", reach(boss));
    }

    #[test]
    fn phase_uses_creatures_combat_cast_speed() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::row(&[0x40; 10]))
            .add_message::<Play>()
            .add_message::<crate::teleports::Arrives>()
            .add_systems(Update, phase);
        let here = iso::ground(0.5, 0.5);
        let combat = crate::fight::Combat(opensacred_rules::fight::Combat {
            attack: 10.0,
            defence: 10.0,
            damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            resistance: [0.0; 4],
            damping: [0; 4],
            speed: 100.0,
            pace: 100.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: 200.0,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 10.0,
            defence_base: 10.0,
        });
        let fast = app
            .world_mut()
            .spawn((
                Transform::from_translation(here),
                Phase {
                    to: here + Vec3::X * 100.0,
                    level: None,
                    direct: true,
                    left: None,
                },
                Mind::new(here, 0, (false, true), None, [0.0; 2], (76, 0)),
                combat,
            ))
            .id();
        app.update();
        let left = app.world().get::<Phase>(fast).unwrap().left.unwrap();
        assert!(
            (left - spells::TELEPORT_TIME / 2.0).abs() < 1e-5,
            "expected {}, got {left}",
            spells::TELEPORT_TIME / 2.0
        );
        // Teleport cast clip also plays at cast speed (`200 / 100 = 2.0`, `0x521C14`).
        let clip_rate = app
            .world()
            .get::<crate::npcs::ScriptClip>(fast)
            .and_then(crate::npcs::ScriptClip::rate);
        assert_eq!(clip_rate, Some(2.0));
    }

    #[test]
    fn active_offscreen_creature_casts_phasen_while_off_timer_teleports_immediately() {
        // `0x4A3E75` / `0x6405D0` / `0x59E5A6` (docs/re/netscript.md, "The other kinds, the waits
        // and the cinema"): an active creature (`Without<OffTimer>`) casts `PHASEN` even with no
        // `ViewVisibility` (off-screen), playing sound 2023 and waiting on `774`/`775`; an
        // `OffTimer` creature teleports immediately via `sdk_ENGINE_TP`, syncing followers and
        // stamping explored without sound or sights, and refuses dungeon cells for player horses.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::row(&[0x40; 20]))
            .init_resource::<crate::explored::Land>()
            .insert_resource(crate::daynight::Dungeons::with_sectors([
                crate::music::sector_of(iso::ground(15.5, 0.5).x, iso::ground(15.5, 0.5).z),
            ]))
            .add_message::<Play>()
            .add_message::<crate::teleports::Arrives>()
            .add_systems(Update, phase);

        let here = iso::ground(0.5, 0.5);
        let far = iso::ground(15.5, 0.5);
        // 1. Active creature without any `ViewVisibility` child (off-screen, e.g. quest 1002's
        //    inquisitor 29.7 cells away from the bell) MUST cast `PHASEN`, not snap immediately.
        let active = app
            .world_mut()
            .spawn((
                Transform::from_translation(here),
                Phase {
                    to: far,
                    level: None,
                    direct: true,
                    left: None,
                },
                Mind::new(here, 0, (false, true), None, [0.0; 2], (267, 14)),
            ))
            .id();
        // 2. Off-timer creature (`0x6405D0 == 0`, e.g. quest 11 Valor's ghost) teleports at once
        //    skipping `0x522742` range/LOS, stamping explored, stopping combat, and syncing its
        //    follower.
        let mut off_mind = Mind::new(here, 0, (false, true), None, [0.0; 2], (76, 2));
        off_mind.send_at_hero();
        let off = app
            .world_mut()
            .spawn((
                Transform::from_translation(here),
                Phase {
                    to: far,
                    level: None,
                    direct: false,
                    left: None,
                },
                off_mind,
                crate::sectors::OffTimer,
            ))
            .id();
        let follower = app
            .world_mut()
            .spawn((
                Transform::from_translation(here),
                crate::followers::Follower::of(off),
                crowd::InTheWay::object(None),
            ))
            .id();
        // 3. Off-timer player-owned horse refuses dungeon destination (`0x63D1C0`).
        let horse = app
            .world_mut()
            .spawn((
                Transform::from_translation(here),
                Phase {
                    to: far,
                    level: None,
                    direct: true,
                    left: None,
                },
                crate::sectors::OffTimer,
                crate::riding::OwnHorse,
            ))
            .id();

        app.update();

        // Active off-screen caster stayed at `here` with `left: Some(...)`, clip 163, and sound 2023.
        assert_eq!(
            app.world().get::<Transform>(active).unwrap().translation,
            here
        );
        assert!(app.world().get::<Phase>(active).unwrap().left.is_some());
        assert!(app.world().get::<crate::npcs::ScriptClip>(active).is_some());
        let plays: Vec<Play> = app
            .world_mut()
            .resource_mut::<Messages<Play>>()
            .drain()
            .collect();
        assert_eq!(plays.len(), 1);
        assert_eq!(plays[0].sound, Of::Id(PHASE_SOUND));
        assert_eq!(plays[0].at, Some(active));

        // Off-timer creature jumped immediately to `far`, stamped explored, stopped combat,
        // marked `JustPlaced`, and moved its follower.
        let off_pos = app.world().get::<Transform>(off).unwrap().translation;
        assert!((off_pos - far).xz().length() < 1e-3, "{off_pos}");
        assert!(app.world().get::<Phase>(off).is_none());
        assert!(app.world().get::<crate::npcs::JustPlaced>(off).is_some());
        assert!(!app.world().get::<Mind>(off).unwrap().fighting());
        assert!(
            app.world()
                .resource::<crate::explored::Land>()
                .explored(crate::paths::cell_of(far.x, far.z))
        );
        let fol_pos = app.world().get::<Transform>(follower).unwrap().translation;
        assert!((fol_pos - far).xz().length() < iso::CELL * 4.0);

        // Off-timer player horse stayed at `here` and cleared `Phase`.
        assert_eq!(
            app.world().get::<Transform>(horse).unwrap().translation,
            here
        );
        assert!(app.world().get::<Phase>(horse).is_none());
    }

    #[test]
    fn group_attack_empties_attacker_and_target_script_queues() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ScriptAttacks>()
            .init_resource::<Dice>()
            .add_systems(Update, attack);
        let attacker = app
            .world_mut()
            .spawn((
                Mind::new(
                    Vec3::ZERO,
                    0x1,
                    (false, true),
                    Some(SCRIPT_GROUP | 10),
                    [70.0, 180.0],
                    (76, 2),
                ),
                crate::npcs::ScriptQueue::default(),
            ))
            .id();
        let target = app
            .world_mut()
            .spawn((
                ScriptName("target".into()),
                Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
                crate::npcs::ScriptQueue::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ScriptAttacks>()
            .0
            .push(crate::npcs::ScriptAttack {
                attacker: Party::Group(10),
                target: Party::Named("target".into()),
            });
        app.update();
        assert!(
            app.world()
                .get::<crate::npcs::ScriptQueue>(attacker)
                .is_none()
        );
        assert!(
            app.world()
                .get::<crate::npcs::ScriptQueue>(target)
                .is_none()
        );
    }
}
