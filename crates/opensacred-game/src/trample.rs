//! The horse's trample, its override (docs/re/horses.md, "Fighting from horseback", #2302): an
//! art that may not be made on horseback, made from the saddle, reaches the horse instead
//! (`0x52FEEB`), which, its own regeneration timer ([`Cooldown`]) run out and no trample running,
//! takes the effect 24 for its seconds (`0x582D50`, [`Trampling`]) and starts its regeneration
//! timer (`+0x4E8`/`+0x4EC`, `0x552F60`). On a fixed 60 Hz cadence whenever the horse has advanced
//! at least 1 world unit (`0x5953C0`, `0x596E48`; docs/decisions/horses.md, "Trample pass runs on
//! a fixed 60 Hz cadence"), it takes the hero's near hostiles within two thirds of the reach of
//! the two: a big one against a light horse stops it and takes one strike, any other is knocked
//! back and falls, and each strike resolves synchronously via `fight::resolve_one` (`0x4EA3F0`,
//! `0x597B0C`), deducting its post-resistance health taken inline until the trample's damage
//! budget is spent. Meanwhile no creature stops the rider's steps (`hero::run`).
//!
//! A black rider's horse takes the same effect, of the value 0, as its rider charges again
//! (`charge`, #2288): its trample strikes nothing.

use bevy::prelude::*;
use opensacred_rules::horses;
use opensacred_rules::minds;

use crate::fight;
use crate::frame::{Step, WorldTick};
use crate::hero::{self, Body};
use crate::npcs::{Dies, Npcs};
use crate::riding::{Horse, Seat};

/// The balance's `HorseOverrideTime`, the trample's seconds before the rider's skill
/// (`0xAD5704`), where the balance lacks it.
pub(crate) const OVERRIDE_TIME: f32 = 10.0;
/// The riding skill.
const RIDING: u8 = 22;
/// The sight of the trample's sparks, the Gladiator's awe's (842's `+0x3C` 1014), which
/// `hit_sparks` bursts at a creature's neck.
pub(crate) const TRAMPLE_SPARKS: u16 = 1014;
/// Fixed cadence between trample passes (60 Hz), independent of monitor frame rate
/// (docs/decisions/horses.md, "Trample pass runs on a fixed 60 Hz cadence").
const PASS_INTERVAL: f32 = 1.0 / 60.0;
/// Minimum horizontal travel in world units required to trigger a trample pass
/// (`+0x379 >= 0x10000`, `0x5953C0`–`0x59545B`).
const STEP_UNITS: f32 = 1.0;
/// Upper bound on fixed-cadence sub-steps executed in a single low-FPS frame.
const MAX_STEPS_PER_FRAME: u16 = 4;

fn ready_step() -> f32 {
    PASS_INTERVAL
}

/// A horse's trample while it runs (the effect 24 on it, its adder's `+0x2B7` bit `0x10`): what
/// is left of the damage it deals in all (the effect's value, truncated as it is given), the
/// most one strike deals (its factor), the seconds left, the horse's last sampled position, its
/// fixed-cadence accumulator toward [`PASS_INTERVAL`], and horizontal travel accumulated toward
/// [`STEP_UNITS`].
#[derive(
    Component,
    Clone,
    Debug,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    bevy::ecs::entity::MapEntities,
)]
pub struct Trampling {
    pub value: f32,
    pub factor: f32,
    pub left: f32,
    at: Vec3,
    #[serde(default = "ready_step")]
    step_clock: f32,
    #[serde(default)]
    travel: f32,
}

#[cfg(test)]
impl Trampling {
    /// A minimal trampling state for tests outside this module.
    pub(crate) fn for_test() -> Self {
        Self {
            value: 0.0,
            factor: 0.0,
            left: 10.0,
            at: Vec3::ZERO,
            step_clock: PASS_INTERVAL,
            travel: 0.0,
        }
    }
}

/// A trample under way, kept across saves (#3765).
impl crate::doings::Saves for Trampling {
    type Saved = Trampling;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(self.clone())
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A horse's own trample regeneration timer (`+0x4E8` and `+0x4EC` on the horse, set by
/// `0x552F60` and checked by `0x52FEEB`; docs/decisions/horses.md, "Art-slot trample bar reads
/// the ridden horse's cooldown"): its seconds left and its whole duration.
#[derive(
    Component,
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    bevy::ecs::entity::MapEntities,
)]
pub struct Cooldown {
    pub left: f32,
    pub whole: f32,
}

impl Cooldown {
    /// Whether a new trample may start on this horse: its regeneration run out
    /// (`1 − [+0x4E8]/[+0x4EC]` at least 1, `0x5300BE`).
    pub fn ready(&self) -> bool {
        self.left <= 0.0
    }

    /// The share of its regeneration run, `1 − left/whole`, 1 where none runs, by which the art
    /// slots' horse images fill (`bar::art_icon`).
    pub fn share(&self) -> f32 {
        if self.whole > 0.0 {
            (1.0 - self.left / self.whole).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}

/// A horse's trample cooldown, kept per-horse across saves and sector exits.
impl crate::doings::Saves for Cooldown {
    type Saved = Cooldown;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        (!self.ready()).then_some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        (!saved.ready()).then_some(saved)
    }
}

/// An art of the hero's that may not be made on horseback, made from the saddle: the event
/// `0x105` that reaches its horse (`0x52FEEB`), whose trample starts where it may.
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct Start;

pub struct TramplePlugin;

impl Plugin for TramplePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Start>().add_systems(
            Update,
            (start, wear, pass, end)
                .chain()
                .after(hero::run)
                .in_set(Step::HeroMove)
                .in_set(crate::frame::Unpaused),
        );
    }
}

/// The balance's `HorseOverrideTime` (`0xAD5704`), [`OVERRIDE_TIME`] where it lacks it.
pub(crate) fn override_time(data: Option<&crate::game::Data>) -> f32 {
    data.and_then(|data| data.0.tables.balance().ok())
        .and_then(|balance| balance.f32("HorseOverrideTime"))
        .unwrap_or(OVERRIDE_TIME)
}

/// Starts the riding hero's horse's trample at a [`Start`] where that horse's [`Cooldown`] has
/// run out and it holds no [`Trampling`] (`0x52FEEB`, `0x5300BE`): inserts the effect 24 of the
/// value, factor and seconds of [`horses::trample`] and starts [`Cooldown`] on the horse.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn start(
    mut commands: Commands,
    mut starts: MessageReader<Start>,
    (arts, experience, npcs, data): (
        Option<Res<crate::arts::HeroArts>>,
        Res<fight::Experience>,
        Option<Res<Npcs>>,
        Option<Res<crate::game::Data>>,
    ),
    heroes: Query<&Seat, With<Body>>,
    horses: Query<
        (
            &Horse,
            &crate::ai::Mind,
            &Transform,
            Has<Trampling>,
            Option<&Cooldown>,
        ),
        Without<Dies>,
    >,
) {
    if starts.read().count() == 0 {
        return;
    }
    let Some(horse) = heroes.iter().find_map(Seat::ridden) else {
        return;
    };
    let Ok((kind, mind, at, running, cooldown)) = horses.get(horse) else {
        return;
    };
    if running || cooldown.is_some_and(|cooldown| !cooldown.ready()) {
        info!("trample: {horse} may not trample yet");
        return;
    }
    let skill = arts
        .as_deref()
        .and_then(|arts| arts.skills.iter().find(|&&(skill, _)| skill == RIDING))
        .map_or(0, |&(_, level)| level);
    let row = npcs
        .as_deref()
        .map(|npcs| npcs.horse_row(kind.class))
        .unwrap_or_default();
    let trample = horses::trample(
        &row,
        (mind.level, experience.level, skill),
        override_time(data.as_deref()),
    );
    let mut entity = commands.entity(horse);
    entity.insert(Trampling {
        value: trample.damage.trunc(),
        factor: trample.most,
        left: trample.seconds,
        at: at.translation,
        step_clock: PASS_INTERVAL,
        travel: 0.0,
    });
    if trample.regeneration > 0.0 {
        entity.insert(Cooldown {
            left: trample.regeneration,
            whole: trample.regeneration,
        });
    } else {
        entity.remove::<Cooldown>();
    }
    info!(
        "trample: {horse} tramples for {:.1} s, {} in all, at most {:.1} a strike, again in {:.1} s",
        trample.seconds,
        trample.damage.trunc(),
        trample.most,
        trample.regeneration
    );
}

/// A black rider's charge again (`0x4E33D5`–`0x4E343D`, #2288): the effect 24 of the value 0 on
/// its horse for 10 s, its floops showing, its trample striking nothing.
pub(crate) fn charge(world: &mut World, rider: Entity) {
    let Some(horse) = world.get::<Seat>(rider).and_then(Seat::ridden) else {
        return;
    };
    let Some(at) = world.get::<Transform>(horse).map(|at| at.translation) else {
        return;
    };
    world.entity_mut(horse).insert(Trampling {
        value: 0.0,
        factor: 0.0,
        left: opensacred_rules::minds::CHARGE_EFFECT_SECONDS,
        at,
        step_clock: PASS_INTERVAL,
        travel: 0.0,
    });
}

/// Each horse's trample duration and regeneration [`Cooldown`] run at each tick of the world.
fn wear(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut cooldowns: Query<(Entity, &mut Cooldown)>,
    mut horses: Query<(Entity, &mut Trampling)>,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (horse, mut cooldown) in &mut cooldowns {
        cooldown.left = (cooldown.left - seconds).max(0.0);
        if cooldown.ready() {
            commands.entity(horse).remove::<Cooldown>();
        }
    }
    for (horse, mut trampling) in &mut horses {
        trampling.left -= seconds;
        if trampling.left <= 0.0 {
            info!("trample: {horse}'s trample ends");
            commands.entity(horse).remove::<Trampling>();
        }
    }
}

/// Runs the riding hero's trampling horse pass on a fixed 60 Hz cadence ([`PASS_INTERVAL`]) once
/// the horse has advanced at least [`STEP_UNITS`] world units (`+0x379 >= 0x10000`,
/// `0x5953C0`–`0x59545B`, `0x596E48`–`0x597B71`; docs/decisions/horses.md, "Trample pass runs on
/// a fixed 60 Hz cadence"): each near hostile (`crowd::Nearest`, `0xAD3CE0`) within two thirds of
/// reach ([`horses::tramples`]) is struck synchronously via [`fight::resolve_one`] (`0x4EA3F0`)
/// and its actual post-resistance health taken is deducted from `Trampling::value` inline before
/// moving to the next target, ending the trample immediately once spent; a big creature against a
/// light horse ([`horses::stops_trample`]) stops the horse and ends the pass, while any other not
/// already knocked is knocked back [`horses::TRAMPLE_KNOCK`] and plays [`horses::TRAMPLE_FALL`].
fn pass(world: &mut World) {
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta_secs);
    let riders: Vec<(Entity, Entity)> = world
        .query_filtered::<(Entity, &Seat), With<Body>>()
        .iter(world)
        .filter_map(|(hero, seat)| Some((hero, seat.ridden()?)))
        .collect();
    for (hero, horse) in riders {
        let Some((kind, mind_level, here, prev_at, steps)) = ({
            let Ok(mut entity) = world.get_entity_mut(horse) else {
                continue;
            };
            if entity.contains::<Dies>() {
                continue;
            }
            let (Some(&kind), Some(mind), Some(&transform)) = (
                entity.get::<Horse>(),
                entity.get::<crate::ai::Mind>(),
                entity.get::<Transform>(),
            ) else {
                continue;
            };
            let mind_level = mind.level;
            let here = transform.translation;
            let Some(mut trampling) = entity.get_mut::<Trampling>() else {
                continue;
            };
            let prev_at = trampling.at;
            let moved = (here - prev_at).xz().length();
            trampling.at = here;
            trampling.travel += moved;
            let cap = PASS_INTERVAL * f32::from(MAX_STEPS_PER_FRAME);
            trampling.step_clock = (trampling.step_clock + dt).min(cap);
            if trampling.travel < STEP_UNITS {
                trampling.step_clock = trampling.step_clock.min(PASS_INTERVAL);
                None
            } else {
                let mut steps = 0_u16;
                let mut clock = trampling.step_clock;
                let mut dist = trampling.travel;
                while steps < MAX_STEPS_PER_FRAME && clock >= PASS_INTERVAL && dist >= STEP_UNITS {
                    clock -= PASS_INTERVAL;
                    dist -= STEP_UNITS;
                    steps += 1;
                }
                if steps == 0 {
                    None
                } else {
                    trampling.step_clock = clock;
                    trampling.travel = 0.0;
                    Some((kind, mind_level, here, prev_at, steps))
                }
            }
        }) else {
            continue;
        };

        let hostiles: Vec<Entity> = world
            .get_resource::<crate::crowd::Nearest>()
            .map(|nearest| nearest.hostiles.clone())
            .unwrap_or_default();

        let mut stopped = false;
        let mut spent = false;
        for step in 1..=steps {
            let sample = if steps == 1 {
                here
            } else {
                prev_at.lerp(here, f32::from(step) / f32::from(steps))
            };
            for &creature in &hostiles {
                let Some((value, factor)) = world
                    .get::<Trampling>(horse)
                    .map(|tr| (tr.value, tr.factor))
                else {
                    spent = true;
                    break;
                };
                if value <= 0.0 {
                    spent = true;
                    break;
                }
                let Some((foe_pos, foe_size, foe_big, knocked)) =
                    world.get_entity(creature).ok().and_then(|entity| {
                        if entity.contains::<Dies>()
                            || entity.contains::<Body>()
                            || entity.contains::<Trampling>()
                        {
                            return None;
                        }
                        let health = entity.get::<fight::Health>()?;
                        if health.current == 0 {
                            return None;
                        }
                        let place = entity.get::<GlobalTransform>()?;
                        let foe = entity.get::<crate::ai::Mind>()?;
                        Some((
                            place.translation(),
                            foe.size(),
                            foe.big,
                            entity.contains::<crate::making::Knocked>(),
                        ))
                    })
                else {
                    continue;
                };
                let reach = minds::reach(horses::SIZE, foe_size);
                let distance = crate::making::whole_distance(sample, foe_pos);
                if !horses::tramples(distance, reach) {
                    continue;
                }
                let amount = horses::trample_strike(value, factor);
                if amount == 0 {
                    spent = true;
                    break;
                }
                // A big one's strike carries the kind 1, the others' knocks 0 (`0x597BD8`,
                // `0x597B3C`).
                let stops = horses::stops_trample(foe_big, mind_level, kind.class);
                if world.contains_resource::<Messages<crate::sfx::Blow>>() {
                    world.write_message(crate::sfx::Blow::Swing {
                        striker: horse,
                        air: None,
                    });
                }
                let hit = fight::Hit {
                    attacker: horse,
                    target: creature,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some([fight_f32(amount), 0.0, 0.0, 0.0]),
                    kind: if stops {
                        fight::Kind::Art
                    } else {
                        fight::Kind::Plain
                    },
                    word: fight::Word::None,
                    ward: false,
                    object: false,
                    weapon: None,
                };
                let taken = world
                    .run_system_cached_with(fight::resolve_one, hit)
                    .unwrap_or(0);
                world.flush();

                if let Some(mut trampling) = world.get_mut::<Trampling>(horse) {
                    trampling.value -= fight_f32(taken);
                    if trampling.value <= 0.0 {
                        spent = true;
                    }
                } else {
                    spent = true;
                }

                if stops {
                    info!("trample: {creature} stops {horse}");
                    if let Some(mut body) = world.get_mut::<Body>(hero) {
                        body.stop();
                    }
                    stopped = true;
                } else {
                    // The Gladiator's green sparks (842 of the sight 1014, made at `0x5975E2` and
                    // `0x597857`) at the knocked creature's neck, and at the horse for each it
                    // strikes, the light of each where it is made.
                    if world.contains_resource::<Messages<crate::hit_sparks::Spark>>() {
                        if !knocked {
                            world.write_message(crate::hit_sparks::Spark::at_struck(
                                TRAMPLE_SPARKS,
                                creature,
                            ));
                        }
                        world.write_message(crate::hit_sparks::Spark {
                            art: TRAMPLE_SPARKS,
                            by: horse,
                            on: horse,
                        });
                    }
                    if !knocked
                        && world
                            .get_entity(creature)
                            .is_ok_and(|entity| !entity.contains::<Dies>())
                    {
                        crate::making::stop(world.entity_mut(creature));
                        if let Ok(mut entity) = world.get_entity_mut(creature) {
                            entity.insert((
                                crate::making::Knocked {
                                    by: horse,
                                    left: horses::TRAMPLE_KNOCK,
                                    held: 0.0,
                                    throw: None,
                                    unheld: false,
                                },
                                crate::npcs::ScriptClip::fall(horses::TRAMPLE_FALL),
                            ));
                        }
                    }
                    info!("trample: {horse} tramples {creature} for {amount} (took {taken})");
                }

                if spent {
                    info!("trample: {horse}'s trample is spent");
                    if let Ok(mut entity) = world.get_entity_mut(horse) {
                        entity.remove::<Trampling>();
                    }
                    break;
                }
                if stopped {
                    break;
                }
            }
            if stopped || spent {
                break;
            }
        }
    }
}

/// A trample ends with its horse's rider off it, however it got off, and with the horse's death
/// (every dismount clears `+0x2B7` bit `0x10` on both, `0x53ECA0` at the death): the hero's or a
/// black rider's, whose charge's trample holds its 10 s (#2824).
fn end(
    mut commands: Commands,
    riders: Query<&Seat>,
    horses: Query<(Entity, Has<Dies>), With<Trampling>>,
) {
    for (horse, dies) in &horses {
        let ridden = riders.iter().any(|seat| seat.ridden() == Some(horse));
        if dies || !ridden {
            commands.entity(horse).remove::<Trampling>();
        }
    }
}

/// A health as the float a strike carries.
#[expect(
    clippy::cast_precision_loss,
    reason = "a health, far below the floats' whole numbers' range"
)]
fn fight_f32(value: u32) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn combat_with_resistance(physical: f32) -> fight::Combat {
        let mut combat = fight::Combat(opensacred_rules::fight::combat(
            &opensacred_rules::fight::Base::default(),
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &opensacred_rules::fight::Rules::default(),
        ));
        combat.0.resistance[0] = physical;
        combat
    }

    fn trample_test_app() -> App {
        let mut app = App::new();
        app.add_plugins((AssetPlugin::default(), fight::FightPlugin))
            .init_resource::<Time>()
            .init_resource::<Time<Real>>()
            .init_resource::<UiScale>()
            .init_resource::<crate::crowd::Nearest>()
            .init_resource::<WorldTick>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::hit_sparks::Spark>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::PileFromHit>()
            .add_message::<Start>()
            .add_systems(Update, (start, wear, pass, end).chain());
        app
    }

    fn spawn_test_horse(app: &mut App, class: u8, at: Vec3) -> Entity {
        let mut mind = crate::ai::Mind::new(at, 0, (false, false), None, [100.0, 200.0], (551, 4));
        mind.level = 10;
        app.world_mut()
            .spawn((
                Horse { class },
                mind,
                combat_with_resistance(0.0),
                fight::Health {
                    current: 500,
                    most: 500,
                    level: 10,
                },
                Transform::from_translation(at),
                GlobalTransform::from_translation(at),
            ))
            .id()
    }

    fn spawn_test_foe(app: &mut App, at: Vec3, health: u32, phys_resist: f32) -> Entity {
        let mut mind = crate::ai::Mind::new(at, 1, (false, false), None, [80.0, 160.0], (32, 5));
        mind.level = 1;
        app.world_mut()
            .spawn((
                mind,
                combat_with_resistance(phys_resist),
                fight::Health {
                    current: health,
                    most: health,
                    level: 1,
                },
                Transform::from_translation(at),
                GlobalTransform::from_translation(at),
            ))
            .id()
    }

    #[test]
    fn a_trample_saved_keeps_its_budget_and_seconds() {
        let trampling = Trampling {
            value: 40.0,
            factor: 15.0,
            left: 0.6,
            at: Vec3::ZERO,
            step_clock: PASS_INTERVAL,
            travel: 0.25,
        };
        let text = crate::saves::text_of(&trampling).unwrap();
        let back: Trampling = ron::from_str(&text).unwrap();
        assert_eq!(back, trampling);
    }

    #[test]
    fn a_trample_waits_for_its_per_horse_regeneration() {
        assert!(Cooldown::default().ready());
        let cooldown = Cooldown {
            left: 15.0,
            whole: 20.0,
        };
        assert!(!cooldown.ready());
        assert!((cooldown.share() - 0.25).abs() < 1e-6);
        assert_eq!(Cooldown::default().share(), 1.0);
    }

    #[test]
    fn a_trample_holds_while_any_rider_sits_on_its_horse() {
        let mut app = App::new();
        app.add_systems(Update, end);
        let trampling = || Trampling {
            value: 0.0,
            factor: 0.0,
            left: 10.0,
            at: Vec3::ZERO,
            step_clock: PASS_INTERVAL,
            travel: 0.0,
        };
        // A black rider's horse, its rider no hero, and a horse no one rides.
        let ridden = app.world_mut().spawn(trampling()).id();
        app.world_mut().spawn(Seat::Riding {
            horse: ridden,
            speeds: [0.0; 2],
            offset: Vec3::ZERO,
        });
        let alone = app.world_mut().spawn(trampling()).id();
        app.update();
        assert!(app.world().get::<Trampling>(ridden).is_some());
        assert!(app.world().get::<Trampling>(alone).is_none());
    }

    #[test]
    fn swapping_to_a_fresh_horse_tramples_immediately_with_per_horse_cooldown() {
        let mut app = trample_test_app();
        // Horse class 1 row with regeneration = 30 s so cooldown stays active after starting.
        app.insert_resource(Npcs::with_horses(&[(1, [140, 20, 100, 10, 50, 30, 0])]));
        let horse_a = spawn_test_horse(&mut app, 1, Vec3::ZERO);
        let horse_b = spawn_test_horse(&mut app, 1, Vec3::new(100.0, 0.0, 0.0));
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                Seat::Riding {
                    horse: horse_a,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();

        app.world_mut().write_message(Start);
        app.update();
        assert!(app.world().get::<Trampling>(horse_a).is_some());
        let cd_a = app.world().get::<Cooldown>(horse_a).copied().unwrap();
        assert!(!cd_a.ready());
        assert!((cd_a.whole - 30.0).abs() < 1e-4);

        // Dismount A (ending its Trampling, keeping its Cooldown) and mount fresh B.
        app.world_mut().entity_mut(hero).insert(Seat::Riding {
            horse: horse_b,
            speeds: [100.0, 200.0],
            offset: Vec3::ZERO,
        });
        app.world_mut().write_message(Start);
        app.update();
        assert!(app.world().get::<Trampling>(horse_a).is_none());
        assert!(app.world().get::<Cooldown>(horse_a).is_some());
        assert!(
            app.world().get::<Trampling>(horse_b).is_some(),
            "fresh horse B must trample immediately while horse A is still on cooldown"
        );
        assert!(app.world().get::<Cooldown>(horse_b).is_some());
    }

    #[test]
    fn pass_runs_off_world_tick_at_fixed_cadence_and_requires_one_world_unit() {
        let mut app = trample_test_app();
        let horse = spawn_test_horse(&mut app, 1, Vec3::ZERO);
        let foe = spawn_test_foe(&mut app, Vec3::new(20.0, 0.0, 0.0), 200, 0.0);
        app.world_mut().entity_mut(horse).insert(Trampling {
            value: 100.0,
            factor: 25.0,
            left: 10.0,
            at: Vec3::ZERO,
            step_clock: PASS_INTERVAL,
            travel: 0.0,
        });
        app.world_mut().spawn((
            Body::standing(),
            Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ));
        app.world_mut()
            .resource_mut::<crate::crowd::Nearest>()
            .hostiles = vec![foe];

        // WorldTick is None: moving < 1.0 world unit must deal no damage and insert no Knocked.
        app.world_mut()
            .get_mut::<Transform>(horse)
            .unwrap()
            .translation = Vec3::new(0.5, 0.0, 0.0);
        app.world_mut().resource_mut::<WorldTick>().seconds = None;
        app.update();
        assert_eq!(app.world().get::<fight::Health>(foe).unwrap().current, 200);
        assert!(app.world().get::<crate::making::Knocked>(foe).is_none());

        // Moving >= 1.0 world unit with WorldTick == None triggers pass synchronously.
        app.world_mut()
            .get_mut::<Transform>(horse)
            .unwrap()
            .translation = Vec3::new(1.5, 0.0, 0.0);
        app.update();
        let hp_after_first = app.world().get::<fight::Health>(foe).unwrap().current;
        assert_eq!(hp_after_first, 175);
        assert!(app.world().get::<crate::making::Knocked>(foe).is_some());
        assert_eq!(app.world().get::<Trampling>(horse).unwrap().value, 75.0);

        // High-FPS sub-frame (< PASS_INTERVAL) does not fire another pass even after >= 1.0 unit.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(PASS_INTERVAL * 0.25));
        app.world_mut()
            .get_mut::<Transform>(horse)
            .unwrap()
            .translation = Vec3::new(3.5, 0.0, 0.0);
        app.update();
        assert_eq!(
            app.world().get::<fight::Health>(foe).unwrap().current,
            hp_after_first,
            "pass must wait for fixed 60 Hz cadence before firing again"
        );

        // Once the remaining cadence elapses, the accumulated travel fires the next pass.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(PASS_INTERVAL));
        app.update();
        assert_eq!(app.world().get::<fight::Health>(foe).unwrap().current, 150);
    }

    #[test]
    fn pass_deducts_post_resistance_damage_inline_and_ends_when_budget_spent() {
        // 1. Resistant crowd: with budget 30 and factor 30, pre-resistance reservation would
        // exhaust the budget on foe_a alone; inline post-resistance deduction leaves remaining
        // budget so foe_b is also struck in the same pass.
        {
            let mut app = trample_test_app();
            let horse = spawn_test_horse(&mut app, 1, Vec3::ZERO);
            let foe_a = spawn_test_foe(&mut app, Vec3::new(10.0, 0.0, 0.0), 200, 100.0);
            let foe_b = spawn_test_foe(&mut app, Vec3::new(15.0, 0.0, 0.0), 200, 100.0);
            app.world_mut().entity_mut(horse).insert(Trampling {
                value: 30.0,
                factor: 30.0,
                left: 10.0,
                at: Vec3::ZERO,
                step_clock: PASS_INTERVAL,
                travel: 0.0,
            });
            app.world_mut().spawn((
                Body::standing(),
                Seat::Riding {
                    horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ));
            app.world_mut()
                .resource_mut::<crate::crowd::Nearest>()
                .hostiles = vec![foe_a, foe_b];
            app.world_mut()
                .get_mut::<Transform>(horse)
                .unwrap()
                .translation = Vec3::new(2.0, 0.0, 0.0);
            app.update();

            let took_a = 200 - app.world().get::<fight::Health>(foe_a).unwrap().current;
            let took_b = 200 - app.world().get::<fight::Health>(foe_b).unwrap().current;
            assert!(
                took_a > 0 && took_a < 30,
                "foe_a should take resisted damage (< 30), got {took_a}"
            );
            assert!(
                took_b > 0,
                "inline post-resistance budget must still strike foe_b, got {took_b}"
            );
        }

        // 2. Exhausting the exact budget mid-pass removes Trampling inline and skips foe_c.
        {
            let mut app = trample_test_app();
            let horse = spawn_test_horse(&mut app, 1, Vec3::ZERO);
            let foe_a = spawn_test_foe(&mut app, Vec3::new(10.0, 0.0, 0.0), 200, 0.0);
            let foe_b = spawn_test_foe(&mut app, Vec3::new(15.0, 0.0, 0.0), 200, 0.0);
            let foe_c = spawn_test_foe(&mut app, Vec3::new(20.0, 0.0, 0.0), 200, 0.0);
            app.world_mut().entity_mut(horse).insert(Trampling {
                value: 20.0,
                factor: 10.0,
                left: 10.0,
                at: Vec3::ZERO,
                step_clock: PASS_INTERVAL,
                travel: 0.0,
            });
            app.world_mut().spawn((
                Body::standing(),
                Seat::Riding {
                    horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ));
            app.world_mut()
                .resource_mut::<crate::crowd::Nearest>()
                .hostiles = vec![foe_a, foe_b, foe_c];
            app.world_mut()
                .get_mut::<Transform>(horse)
                .unwrap()
                .translation = Vec3::new(2.0, 0.0, 0.0);
            app.update();

            assert_eq!(
                app.world().get::<fight::Health>(foe_a).unwrap().current,
                190
            );
            assert_eq!(
                app.world().get::<fight::Health>(foe_b).unwrap().current,
                190
            );
            assert_eq!(
                app.world().get::<fight::Health>(foe_c).unwrap().current,
                200,
                "spent budget must stop before foe_c"
            );
            assert!(
                app.world().get::<Trampling>(horse).is_none(),
                "Trampling must be removed inline once budget is spent"
            );
        }
    }
}
