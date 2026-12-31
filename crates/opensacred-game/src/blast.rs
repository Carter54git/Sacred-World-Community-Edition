//! The Daemon's blast as her charge 1091 lands, the object 1168 (`FX_KAMIKAZE`, #760;
//! docs/re/arts.md, "The Daemon's", the objects 1168 and 842): about where she landed, for 3 s,
//! its radius grows with its time to three quarters of its most and then falls
//! (`opensacred_rules::arts::Blast`).
//! At each frame each hostile creature alive on its level nearer it than its size and the radius,
//! once, takes the Daemon's strike of the charge's art and the share by her distance from it,
//! while her body stands, dead or alive (`Blast::share`; seen, #856), and then, by the kicks'
//! roll of the charge's level (**hypothesis**: the object's level word, which the original leaves
//! as it finds it), is knocked back by the blast's strength (`making::Knocked`)
//! (docs/decisions/arts.md, "Daemon's blast edge and level"). It looks as its system, the ring
//! of poison's with its own reach and colours (`poison_rings`, #1092).

use bevy::prelude::*;
use opensacred_rules::arts::{BLAST_LIFE, Blast};

use crate::ai::Mind;
use crate::crowd::InTheWay;
use crate::fight::{self, Health};
use crate::frame::{Playing, Step};
use crate::hero::Body;
use crate::npcs::Dies;
use crate::spawning::Rng;
use crate::terrain::Level;

/// A blast: its caster, its values, its level, the level of the charge that made it, its place,
/// its time, its radius, and the creatures it has touched.
#[derive(Component)]
pub struct Blasting {
    caster: Entity,
    blast: Blast,
    level: Level,
    art_level: u32,
    at: Vec3,
    time: f32,
    radius: f32,
    touched: Vec<Entity>,
}

/// A blast as a save keeps it (#3765): its caster and the creatures it touched by their names.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedBlasting {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    blast: Blast,
    level: Level,
    art_level: u32,
    at: Vec3,
    time: f32,
    radius: f32,
    #[serde(with = "crate::names::many")]
    touched: Vec<Entity>,
}

impl bevy::ecs::entity::MapEntities for SavedBlasting {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.caster = mapper.get_mapped(self.caster);
        for touched in &mut self.touched {
            *touched = mapper.get_mapped(*touched);
        }
    }
}

/// The blasts spreading, as a save keeps them.
pub fn saved(world: &mut World) -> Vec<SavedBlasting> {
    let mut blasts = world.query::<&Blasting>();
    blasts
        .iter(world)
        .map(|blasting| SavedBlasting {
            caster: blasting.caster,
            blast: blasting.blast,
            level: blasting.level,
            art_level: blasting.art_level,
            at: blasting.at,
            time: blasting.time,
            radius: blasting.radius,
            touched: blasting.touched.clone(),
        })
        .collect()
}

/// Makes a loaded save's blasts again, spreading on, their references mapped already.
pub fn again(world: &mut World, blasts: Vec<SavedBlasting>) {
    for saved in blasts {
        world.spawn((
            Blasting {
                caster: saved.caster,
                blast: saved.blast,
                level: saved.level,
                art_level: saved.art_level,
                at: saved.at,
                time: saved.time,
                radius: saved.radius,
                touched: saved
                    .touched
                    .into_iter()
                    .filter(|&entity| entity != Entity::PLACEHOLDER)
                    .collect(),
            },
            DespawnOnExit(crate::game::AppState::InGame),
        ));
    }
}

impl Blasting {
    /// The blast `blast` of `caster`'s charge of the level in play `art_level` at `at`, on
    /// `level`.
    pub fn new(caster: Entity, blast: Blast, level: Level, art_level: u32, at: Vec3) -> Self {
        Self {
            caster,
            blast,
            level,
            art_level,
            at,
            time: 0.0,
            radius: 0.0,
            touched: Vec::new(),
        }
    }
}

/// The dice of the knockbacks.
#[derive(Resource)]
struct Dice(Rng);

/// Gives each new blast its look (`0x7C1AB0`): the ring of its reach, `R` a second
/// (`poison_rings`).
fn show(
    blasts: Query<&Blasting, Added<Blasting>>,
    mut rings: MessageWriter<crate::poison_rings::Made>,
) {
    for blasting in &blasts {
        rings.write(crate::poison_rings::Made {
            at: blasting.at,
            kind: crate::poison_rings::Kind::Blast(blasting.blast.most),
            level: blasting.level,
        });
    }
}

/// Spreads each blast a frame on and strikes what it reaches (`0x5A6680`, `0x5AB490`,
/// `0x5ABD80` at `0x5B1DFB`): a Daemon who died while it spreads, her body standing, strikes and
/// knocks back on, and one gone ends it at once, as the original's stamp of its caster's object
/// does (docs/re/arts.md, "The objects 1168 and 842").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn spread(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    mut blasts: Query<(Entity, &mut Blasting)>,
    casters: Query<&Transform, (With<Body>, Without<Blasting>)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &Mind,
            &Health,
            Option<&crate::arrows::Size>,
        ),
        (Without<Body>, Without<Blasting>, Without<Dies>),
    >,
    (ranks, mut hits): (Query<&fight::Ranked>, MessageWriter<fight::Hit>),
) {
    for (entity, mut blasting) in &mut blasts {
        blasting.time += time.delta_secs();
        if blasting.time >= BLAST_LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        let Ok(from) = casters.get(blasting.caster).map(|t| t.translation) else {
            debug!("blast: {entity} ends, its caster {} gone", blasting.caster);
            commands.entity(entity).despawn();
            continue;
        };
        let radius = blasting.blast.radius(blasting.time, blasting.radius);
        blasting.radius = radius;
        let at = blasting.at.xz();
        let reached: Vec<(Entity, Vec3, &Mind)> = creatures
            .iter()
            .filter(|(e, place, way, mind, health, size)| {
                way.creature
                    && way.level == blasting.level
                    && mind.hostile()
                    && health.current > 0
                    && !blasting.touched.contains(e)
                    && (place.translation.xz() - at).length()
                        < size.map_or(crate::arrows::size(0), |size| size.0) + radius
            })
            .map(|(e, place, _, mind, ..)| (e, place.translation, mind))
            .collect();
        for (target, place, mind) in reached {
            blasting.touched.push(target);
            let distance = crate::making::whole_distance(from, place);
            if let Some(share) = blasting.blast.share(distance) {
                debug!(
                    "blast: {entity} of {} strikes {target} {distance} off, its share {share:.3}",
                    blasting.caster
                );
                hits.write(fight::Hit {
                    attacker: blasting.caster,
                    target,
                    share,
                    ranged: false,
                    art: Some(blasting.art_level),
                    fixed: None,
                    kind: fight::Kind::Art,
                    word: fight::Word::None,
                    ward: false,
                    object: true,
                    weapon: None,
                });
            }
            if crate::making::knocks_back(
                &mut dice.0,
                blasting.art_level,
                mind,
                crate::making::is_boss(&ranks, target),
            ) {
                // Its hit clip `0xAF` at three times the rate (#3141).
                crate::making::hit_clip(&mut commands, target, blasting.blast.strength);
                commands
                    .entity(target)
                    .queue(crate::making::stop)
                    .insert(crate::making::Knocked {
                        by: blasting.caster,
                        left: blasting.blast.strength,
                        held: 0.0,
                        throw: None,
                        unheld: false,
                    });
            }
        }
    }
}

/// The Daemon's blasts.
pub struct BlastPlugin;

impl Plugin for BlastPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(crate::seed::dice(5))).add_systems(
            Update,
            (show, spread)
                .chain()
                .after(Step::Npcs)
                .in_set(Playing)
                .in_set(crate::frame::Unpaused),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// The hits struck and the rings shown.
    #[derive(Resource, Default)]
    struct Seen(Vec<fight::Hit>, Vec<(Vec3, crate::poison_rings::Kind)>);

    fn seen(
        mut hits: MessageReader<fight::Hit>,
        mut rings: MessageReader<crate::poison_rings::Made>,
        mut seen: ResMut<Seen>,
    ) {
        seen.0.extend(hits.read().copied());
        seen.1.extend(rings.read().map(|ring| (ring.at, ring.kind)));
    }

    /// An app that spreads the blasts at frames of a twentieth of a second.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(Dice(crate::seed::dice(5)))
            .init_resource::<Seen>()
            .add_message::<fight::Hit>()
            .add_message::<crate::poison_rings::Made>()
            .add_systems(Update, (show, spread, seen).chain());
        app
    }

    /// A creature of `side` and `level` at `at` on the level `on`, `alive` or not.
    fn creature(
        app: &mut App,
        (side, level): (u8, u32),
        at: Vec3,
        on: Level,
        alive: bool,
    ) -> Entity {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0,
            (false, false),
            None,
            [10.0, 20.0],
            (if side == 7 { 279 } else { 76 }, side),
        );
        mind.side = side;
        mind.level = level;
        app.world_mut()
            .spawn((
                Transform::from_translation(at),
                InTheWay {
                    stands: opensacred_rules::ways::InTheWay {
                        stops: true,
                        hostile: true,
                        creature: true,
                    },
                    level: on,
                },
                mind,
                Health {
                    current: u32::from(alive) * 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id()
    }

    /// The Daemon's blast of the reach 200 and the factor 1.65 (the charge's level 2) about her.
    fn blast(daemon: Entity) -> Blasting {
        let blast = Blast {
            most: 200.0,
            factor: 1.65,
            strength: 20.0,
        };
        Blasting::new(daemon, blast, None, 2, Vec3::ZERO)
    }

    /// Runs `app` until `seconds` have passed since its start.
    fn run_to(app: &mut App, seconds: f32) {
        while app.world().resource::<Time>().elapsed_secs() < seconds - 1e-4 {
            app.update();
        }
    }

    #[test]
    fn a_blast_strikes_each_hostile_creature_its_reach_takes_once_the_harder_the_nearer() {
        // `0x5AB490`, `0x5ABD80` (docs/re/arts.md, "The objects 1168 and 842"; the
        // row "Daemon's blast edge and level" of docs/decisions/arts.md): for 3 s, its radius `R·t`
        // to three quarters of `R`, then falling; each hostile creature alive on its level nearer
        // it than its size and the radius, once, of the share `(R − d)/R · max(1, f/2)`, none
        // beyond `R`; the ring of its reach shown as it comes (`0x7C1AB0`).
        let mut app = app();
        let daemon = app
            .world_mut()
            .spawn((crate::hero::Body::standing(), Transform::default()))
            .id();
        let near = creature(&mut app, (2, 10), Vec3::new(50.0, 0.0, 0.0), None, true);
        let lower = creature(&mut app, (2, 0), Vec3::new(0.0, 5.0, 80.0), None, true);
        let upstairs = creature(
            &mut app,
            (2, 10),
            Vec3::new(50.0, 0.0, 0.0),
            Some((0, 0, 1)),
            true,
        );
        let friend = creature(&mut app, (7, 10), Vec3::new(50.0, 0.0, 0.0), None, true);
        let dead = creature(&mut app, (2, 10), Vec3::new(50.0, 0.0, 0.0), None, false);
        let dying = creature(&mut app, (2, 10), Vec3::new(50.0, 0.0, 0.0), None, true);
        app.world_mut()
            .entity_mut(dying)
            .insert(crate::npcs::Dies::default());
        // Beyond three quarters of the reach and its size of 50; and one of the size 100 that
        // the radius takes beyond the reach.
        let far = creature(&mut app, (2, 10), Vec3::new(0.0, 0.0, -205.0), None, true);
        let big = creature(&mut app, (2, 10), Vec3::new(205.0, 0.0, 0.0), None, true);
        app.world_mut()
            .entity_mut(big)
            .insert(crate::arrows::Size(100.0));
        let blasting = app.world_mut().spawn(blast(daemon)).id();
        run_to(&mut app, 2.9);
        let touched = app
            .world()
            .get::<Blasting>(blasting)
            .unwrap()
            .touched
            .clone();
        let mut sorted = touched.clone();
        sorted.sort();
        let mut expected = vec![near, lower, big];
        expected.sort();
        assert_eq!(sorted, expected);
        for out in [upstairs, friend, dead, dying, far] {
            assert!(!touched.contains(&out));
        }
        run_to(&mut app, 3.05);
        assert!(app.world().get_entity(blasting).is_err());
        let Seen(hits, rings) = app.world().resource::<Seen>();
        assert_eq!(
            rings[..],
            [(Vec3::ZERO, crate::poison_rings::Kind::Blast(200.0))]
        );
        let struck: Vec<(Entity, f32)> = hits.iter().map(|hit| (hit.target, hit.share)).collect();
        assert_eq!(struck.len(), 2, "{struck:?}");
        for (target, share) in [(near, 0.75), (lower, 0.6)] {
            assert!(
                struck
                    .iter()
                    .any(|&(t, s)| t == target && (s - share).abs() < 1e-5)
            );
        }
        for hit in hits {
            assert_eq!(
                (hit.attacker, hit.art, hit.kind, hit.ranged, hit.object),
                (daemon, Some(2), fight::Kind::Art, false, true)
            );
        }
    }

    #[test]
    fn a_blast_knocks_back_by_the_kicks_chance_of_its_charges_level() {
        // `0x4FC9D0` (docs/re/arts.md, "The objects 1168 and 842"; the row "Daemon's blast edge
        // and level" of docs/decisions/arts.md): the chance `5L/M` of the charge's level 2, sure
        // against the level 10, none against a creature of no level; the strength 20 above 10
        // plays its hit clip.
        let mut app = app();
        let daemon = app
            .world_mut()
            .spawn((crate::hero::Body::standing(), Transform::default()))
            .id();
        let sure = creature(&mut app, (2, 10), Vec3::new(50.0, 0.0, 0.0), None, true);
        let never = creature(&mut app, (2, 0), Vec3::new(0.0, 0.0, 50.0), None, true);
        app.world_mut().spawn(blast(daemon));
        run_to(&mut app, 0.5);
        let knocked = app.world().get::<crate::making::Knocked>(sure).unwrap();
        assert_eq!((knocked.by, knocked.left), (daemon, 20.0));
        assert!(
            app.world()
                .get::<crate::hit_clips::HitClipAsked>(sure)
                .is_some()
        );
        assert!(app.world().get::<crate::making::Knocked>(never).is_none());
    }

    #[test]
    fn a_blast_of_a_daemon_dead_strikes_on_and_one_of_a_daemon_gone_ends() {
        // `0x5AB490`, `0x5ABD80` (docs/re/arts.md, "The objects 1168 and 842"): the stamp of the
        // caster's object passes for a dead Daemon whose body stands, which strikes and knocks
        // back on, and ends the system once her object is destroyed.
        let mut app = app();
        let daemon = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                Transform::default(),
                crate::npcs::Dies::default(),
            ))
            .id();
        let goblin = creature(&mut app, (2, 10), Vec3::new(50.0, 0.0, 0.0), None, true);
        let blasting = app.world_mut().spawn(blast(daemon)).id();
        run_to(&mut app, 1.0);
        let touched = &app.world().get::<Blasting>(blasting).unwrap().touched;
        assert_eq!(touched[..], [goblin]);
        let hits = &app.world().resource::<Seen>().0;
        assert_eq!(
            hits.iter()
                .map(|hit| (hit.attacker, hit.target))
                .collect::<Vec<_>>(),
            [(daemon, goblin)]
        );
        assert!(app.world().get::<crate::making::Knocked>(goblin).is_some());
        // Her object gone, the blast ends at its next frame.
        app.world_mut().despawn(daemon);
        app.update();
        assert!(app.world().get_entity(blasting).is_err());
    }

    #[test]
    fn a_blast_saved_spreads_on_from_the_daemon_and_the_creatures_of_their_names() {
        // Docs/re/effects.md, "Each frame", "Through a save": its time, radius and touched kept.
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let daemon = app.world_mut().spawn(Named(Id::Hero)).id();
        let goblin = app.world_mut().spawn(Named(Id::Born(4))).id();
        let mut blasting = blast(daemon);
        (blasting.time, blasting.radius, blasting.touched) = (1.2, 105.0, vec![goblin]);
        app.world_mut().spawn(blasting);
        let mut refs = Refs::default();
        let kept = mapped(
            saved(app.world_mut()),
            &mut Saving {
                world: app.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, Vec<SavedBlasting>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..3).map(|_| ()));
        let goblin = loaded.world_mut().spawn(Named(Id::Born(4))).id();
        let daemon = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let kept = mapped(
            kept,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        again(loaded.world_mut(), kept);
        let world = loaded.world_mut();
        assert_eq!(
            world
                .query_filtered::<Entity, (With<Blasting>, With<DespawnOnExit<crate::game::AppState>>)>()
                .iter(world)
                .count(),
            1,
            "loaded blasts must carry DespawnOnExit(AppState::InGame)"
        );
        let made: Vec<(Entity, f32, f32, Vec<Entity>, u32, Blast)> = world
            .query::<&Blasting>()
            .iter(world)
            .map(|b| {
                (
                    b.caster,
                    b.time,
                    b.radius,
                    b.touched.clone(),
                    b.art_level,
                    b.blast,
                )
            })
            .collect();
        assert_eq!(
            made,
            [(daemon, 1.2, 105.0, vec![goblin], 2, blast(daemon).blast)]
        );
    }

    #[test]
    fn blast_plugin_does_not_spread_while_unpaused_set_is_gated() {
        #[derive(Resource)]
        struct Running(bool);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BlastPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(Running(false))
            .configure_sets(Update, crate::frame::Unpaused.run_if(|r: Res<Running>| r.0))
            .add_message::<fight::Hit>()
            .add_message::<crate::poison_rings::Made>()
            .init_resource::<Seen>()
            .add_systems(Update, seen.after(spread));
        let daemon = app
            .world_mut()
            .spawn((crate::hero::Body::standing(), Transform::default()))
            .id();
        let foe = creature(&mut app, (2, 10), Vec3::new(10.0, 0.0, 0.0), None, true);
        let blasting = app.world_mut().spawn(blast(daemon)).id();

        // While paused (`Running(false)`), BlastPlugin does not show or spread.
        app.update();
        assert!(
            app.world()
                .get::<Blasting>(blasting)
                .unwrap()
                .touched
                .is_empty()
        );
        assert!(app.world().resource::<Seen>().0.is_empty());
        assert!(app.world().resource::<Seen>().1.is_empty());

        // Once unpaused (`Running(true)`), BlastPlugin shows the ring and hits the foe.
        app.world_mut().resource_mut::<Running>().0 = true;
        app.update();
        assert_eq!(
            app.world().get::<Blasting>(blasting).unwrap().touched,
            vec![foe]
        );
        assert_eq!(app.world().resource::<Seen>().0.len(), 1);
    }
}
