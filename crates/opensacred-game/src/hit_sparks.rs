//! The combat arts' hit sparks (#1092's fifth family; docs/re/effects.md, "The hit sparks"): every
//! strike of a hero's art that sparks (`opensacred_rules::particles::sparks_of`), whether it lands
//! or not, bursts its class's sparks once at the struck creature's neck, else its root, or for a
//! kick at the kicker's foot (the system flag `0x40`): `FX_GLAD_SM_HIT` (842) green for the
//! Gladiator, the Dwarf, the Daemon and the Vampiress's kick, `FX_SERA_SM_HIT` (843) blue for the
//! Seraphim and the Mage's `Hardhit` and `Rundum`, `FX_ELVE_SM_HIT` (860) green for the Wood Elf
//! and the Mage's `Attacke`, `FX_VAMP_SM_HIT` (862) red for the Vampiress, `FX_DARK_SM_HIT` (864)
//! yellow for the Dark Elf (`particles::hit_sparks`, drawn by `puffs` over the creature they
//! burst at, depth tested against its model, untinted by the night, #4205); and its object lights
//! the night by 200 at the striker's place on the ground while it lives, the Dark Elf's kick's at
//! its target's (`particles::sparks_lit_at_struck`). A hero's flight that a
//! cell stops bursts the Dark Elf's at the hero's own neck, whatever the class (`making::leap`,
//! #3203). The Gladiator's hurled weapon 1013 bursts the Dark Elf's at the
//! creature it strikes, its light there (`hurled`, `0x44E56A`), and the Wood Elf's explosive arrow 1004 the Wood
//! Elf's at a creature its strike leaves alive, once the strike is resolved (`arrows`,
//! `opensacred_rules::particles::sparks_if_alive`, `0x5BC958`), its light at that creature, the
//! object's caster (#3129); a creature that its strike leaves dead takes them too where it rises
//! again, an undead whose death is not its last, and else bursts (`undead::Bursts`, `0x4E8DA0(1,
//! 2)`: its cloud, `CHAR_SPLASH`, its body gone, and under the violence its parts and its blood;
//! `0x5BC8FE`–`0x5BC9E9`, #3130).
//!
//! The Dwarf's `Attacke`, `Hardhit` and `Rundum` with a gun make none (`0x514DC4` to `0x515011`,
//! `0x515C21` to `0x516028`). Of the sparks' classes' variants that are not hits, the Gladiator's
//! rings of 1015 and 1016 are `glad_rings`'; the club arrow's ring and the spider arrow's smoke are
//! `arrow_sights`'; a horse's floops are `floops`' (#2329), the Dark Elf's 1042 and 1046 to 1048
//! `dark_sights`' (#2923), the Vampiress's 1030, 1031 and 1033 `bite_sights`' (#3062).
//! 843's 1003, a burst with the screen's quake, is not made: no hero reaches its maker
//! (docs/re/effects.md, "The hit sparks"). A horse's trample sends the
//! awe's at each creature it knocks and at the horse, the light at each (`trample`), and a riding creature's strike in passing and a flyer's swoop the same at
//! their target, their light there (`ai`, #4104). Each guarding bat that a strike at the
//! Vampiress passes through bursts her class's at its root (`0x54E350`, [`Guarded`], #4130).

use bevy::prelude::*;
use opensacred_rules::arts::dwarf_gun_art;
use opensacred_rules::particles::{
    SPARKS_LIFE, SPARKS_LIGHT, Sparks, SparksAt, hit_sparks, sparks_if_alive, sparks_lit_at_struck,
    sparks_of,
};
use opensacred_rules::spawning::Rng;

use crate::frame::Playing;
use crate::game::AppState;

/// A strike of the art `art` by `by` at the creature `on`: `making` sends one with each strike of
/// a hero's art, `trample` and `ai` the awe's for a horse's trample and a rider's passing strike,
/// `hurled` the hurled weapon's and `arrows` the explosive arrow's.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spark {
    /// The art whose sparks burst (`particles::sparks_of`).
    pub art: u16,
    /// The striker, under whom its light lies but for the Dark Elf's kick
    /// (`particles::sparks_lit_at_struck`).
    pub by: Entity,
    /// The creature struck.
    pub on: Entity,
}

impl Spark {
    /// The strike of the art `art` at `on` whose object is made at the creature struck, so that
    /// its light lies under it: the hurled weapon's (`0x44E56A`), a trample's at a creature it
    /// knocks (`0x5975E2`) and a rider's passing strike's (`0x4E28A4`; docs/re/effects.md, "The
    /// hit sparks").
    pub fn at_struck(art: u16, on: Entity) -> Self {
        Self { art, by: on, on }
    }
}

/// A guarding bat of the Vampiress that the guard of a strike at her passes through
/// (`fight::resolve`): the hits' plain burst of her class at its root, the object 862 of the
/// value 1074 at the bone 0 that `0x54E350` makes at each (docs/re/effects.md, "The hit
/// sparks", #4130), its light at the bat.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guarded(pub Entity);

/// The neck's and the feet's bones (3, 36 and 37).
const NECK: [&str; 1] = [crate::making::NECK];
const RIGHT_FOOT: [&str; 1] = ["Bip01 R Foot"];
const LEFT_FOOT: [&str; 1] = ["Bip01 L Foot"];

/// A sparks' light at its striker's place for as long as the sparks live, the seconds left.
#[derive(Component)]
struct Lamp(f32);

/// The strikes whose sparks wait for their strike's resolution, to burst where it leaves its
/// creature alive ([`sparks_if_alive`]).
#[derive(Resource, Default)]
struct Waiting(Vec<Waits>);

/// A strike's sparks that wait: the frames they have waited, and whether the strike left its
/// creature dead, whose death tells whether it rises again.
#[derive(Clone, Copy, Debug)]
struct Waits {
    spark: Spark,
    frames: u8,
    dead: bool,
}

/// How many frames a strike's sparks wait for its resolution at most: `fight`'s resolution reads
/// a strike in its frame or the next.
const WAITS: u8 = 3;

/// The sparks' rolls.
#[derive(Resource)]
struct Rolls(Rng);

impl Default for Rolls {
    fn default() -> Self {
        Self(crate::seed::dice(0x843))
    }
}

/// Bursts each strike's sparks where its art makes them, and lights its striker's place; those of
/// an art that sparks only at a creature left alive wait for their strike's resolution
/// (`fight::Struck`) and burst where its creature lives on, or where its death is not its last
/// (`npcs::Dies::rises`); a creature that dies of it otherwise bursts ([`crate::undead::Bursts`],
/// `0x5BC8FE`–`0x5BC9E9`); and the guarding bats' ([`Guarded`]).
fn burst(
    mut commands: Commands,
    (mut sparks, mut struck, mut guarded): (
        MessageReader<Spark>,
        MessageReader<crate::fight::Struck>,
        MessageReader<Guarded>,
    ),
    hero: Option<Res<crate::hero::Hero>>,
    (places, lives, deaths): (
        Query<&GlobalTransform>,
        Query<&crate::fight::Health, Without<crate::npcs::Dies>>,
        Query<&crate::npcs::Dies>,
    ),
    heroes: Query<(), With<crate::hero::Body>>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut rolls, mut waiting): (ResMut<Rolls>, ResMut<Waiting>),
) {
    let gun = hero.is_some_and(|hero| hero.armed.gun);
    let mut due: Vec<Spark> = Vec::new();
    for &spark in sparks.read() {
        if sparks_if_alive(spark.art) {
            // A player's hero (an id up to 16) neither bursts nor takes the sight of 1004
            // (`0x5BC8FE`–`0x5BC953`).
            if !heroes.contains(spark.on) {
                waiting.0.push(Waits {
                    spark,
                    frames: 0,
                    dead: false,
                });
            }
        } else {
            due.push(spark);
        }
    }
    let resolved: Vec<Entity> = struck.read().map(|struck| struck.target).collect();
    waiting.0.retain_mut(|waits| {
        let on = waits.spark.on;
        if !waits.dead && resolved.contains(&on) {
            if lives.get(on).is_ok_and(|health| health.current > 0) {
                due.push(waits.spark);
                return false;
            }
            waits.dead = true;
            waits.frames = 0;
        }
        // Dead of it: the sight where it rises again, else its burst (`0x549460(1)`).
        if waits.dead
            && let Ok(dies) = deaths.get(on)
        {
            if dies.rises {
                due.push(waits.spark);
            } else {
                debug!("hit_sparks: {on}, dead of {}, bursts", waits.spark.art);
                commands.entity(on).insert(crate::undead::Bursts);
            }
            return false;
        }
        waits.frames += 1;
        waits.frames <= WAITS
    });
    // Each burst's class, its place, its striker, its struck creature and the one its light lies
    // under.
    let mut bursts: Vec<(Sparks, SparksAt, Entity, Entity, Entity)> = due
        .into_iter()
        .filter(|spark| !(gun && dwarf_gun_art(spark.art)))
        .filter_map(|spark| {
            let lit = if sparks_lit_at_struck(spark.art) {
                spark.on
            } else {
                spark.by
            };
            sparks_of(spark.art).map(|(kind, at)| (kind, at, spark.by, spark.on, lit))
        })
        .collect();
    bursts.extend(
        guarded
            .read()
            .map(|&Guarded(bat)| (Sparks::Vamp, SparksAt::Root, bat, bat, bat)),
    );
    for (kind, at, by, on, lit) in bursts {
        let (whom, names): (Entity, &[&str]) = match at {
            SparksAt::Neck => (on, &NECK),
            SparksAt::Root => (on, &[]),
            SparksAt::RightFoot => (by, &RIGHT_FOOT),
            SparksAt::LeftFoot => (by, &LEFT_FOOT),
        };
        // At the creature's place where its model lacks the bone (docs/decisions/drawing.md, "Hit
        // sparks at a bone the struck model lacks").
        let Some(point) = crate::making::bone(whom, names, &children, (&bones, &worn))
            .or_else(|| places.get(whom).ok().map(GlobalTransform::translation))
        else {
            continue;
        };
        debug!("hit_sparks: {kind:?} at {on}, at {point}");
        // Over the creature it bursts at, depth tested against its model as the original's
        // (docs/re/effects.md, "The Gladiator's 842 measured"), in that creature's place in the
        // order (docs/decisions/drawing.md, "Hit sparks drawn over the struck creature").
        crate::puffs::spawn_over(&mut commands, hit_sparks(kind, &mut rolls.0), point, whom);
        if let Ok(at) = places.get(lit) {
            let lamp = commands
                .spawn((
                    Lamp(SPARKS_LIFE),
                    crate::daynight::Light(SPARKS_LIGHT),
                    Transform::from_translation(at.translation().with_y(0.0)),
                    Visibility::default(),
                    DespawnOnExit(AppState::InGame),
                ))
                .id();
            // On the floor of the creature it lies under, dark while that floor is hidden
            // (`daynight::shining`).
            crate::buildings::take_layer(&mut commands, lamp, vec![lit]);
        }
    }
}

/// A sparks' light as a save keeps it (#3812, the epic #3753): its place and its seconds left; a
/// load lights it again there.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedLamp {
    at: Vec3,
    left: f32,
}

/// The sparks' lights in `world` as a save keeps them (#3812).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLamp> {
    let mut lamps = world.query::<(&Lamp, &Transform)>();
    lamps
        .iter(world)
        .map(|(lamp, at)| SavedLamp {
            at: at.translation,
            left: lamp.0,
        })
        .collect()
}

/// Lights a loaded save's sparks' lights again (#3812).
pub(crate) fn again(world: &mut World, lamps: Vec<SavedLamp>) {
    for saved in lamps {
        world.spawn((
            Lamp(saved.left),
            crate::daynight::Light(SPARKS_LIGHT),
            Transform::from_translation(saved.at),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Puts out each sparks' light as its sparks die.
fn put_out(mut commands: Commands, time: Res<Time>, mut lamps: Query<(Entity, &mut Lamp)>) {
    for (entity, mut lamp) in &mut lamps {
        lamp.0 -= time.delta_secs();
        if lamp.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// The hit sparks.
pub struct HitSparksPlugin;

impl Plugin for HitSparksPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Spark>()
            .add_message::<Guarded>()
            .init_resource::<Rolls>()
            .init_resource::<Waiting>()
            // After the strikes' resolution, whose deaths it reads, and before the dead are laid
            // down as corpses (`npcs::die`), which a burst takes at once (`undead`).
            .add_systems(
                Update,
                (burst, put_out)
                    .in_set(Playing)
                    .after(crate::fight::resolve)
                    .before(crate::frame::Step::Npcs)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), |mut waiting: ResMut<Waiting>| {
                waiting.0.clear()
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fight::{Health, SetBlow, Struck};

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Spark>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .add_message::<Guarded>()
            .init_resource::<Rolls>()
            .init_resource::<Waiting>()
            .add_systems(Update, burst);
        app
    }

    fn creature(app: &mut App, current: u32) -> Entity {
        app.world_mut()
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                Health {
                    current,
                    most: 50,
                    level: 1,
                },
            ))
            .id()
    }

    fn bursts(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<crate::puffs::Unmade>>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn the_explosive_arrows_sparks_wait_for_its_strike_and_burst_where_it_lives() {
        let mut app = app();
        let alive = creature(&mut app, 20);
        let dead = creature(&mut app, 0);
        for on in [alive, dead] {
            app.world_mut().write_message(Spark {
                art: 1004,
                by: on,
                on,
            });
        }
        app.update();
        // Not before its strike is resolved.
        assert_eq!(bursts(&mut app), 0);
        for target in [alive, dead] {
            app.world_mut().write_message(Struck {
                target,
                attacker: None,
                damage: 30,
                health: 0,
                most: 50,
                shooter: None,
                through: None,
            });
        }
        app.update();
        // At the creature left alive alone; the dead one waits for its death.
        assert_eq!(bursts(&mut app), 1);
        assert_eq!(app.world().resource::<Waiting>().0.len(), 1);
    }

    #[test]
    fn the_explosive_arrows_sparks_spare_a_living_hero_and_burst_on_a_creature() {
        // docs/re/arts.md, "The Wood Elf's" (`0x5BC8FE`–`0x5BC953`): a player's hero takes no
        // sight of 1004, while a living creature does.
        let mut both = app();
        let hero = creature(&mut both, 50);
        both.world_mut()
            .entity_mut(hero)
            .insert(crate::hero::Body::standing());
        let goblin = creature(&mut both, 50);
        for on in [hero, goblin] {
            both.world_mut().write_message(Spark {
                art: 1004,
                by: on,
                on,
            });
            both.world_mut().write_message(Struck {
                target: on,
                attacker: None,
                damage: 10,
                health: 40,
                most: 50,
                shooter: None,
                through: None,
            });
        }
        both.update();
        assert_eq!(bursts(&mut both), 1);
        assert!(both.world().resource::<Waiting>().0.is_empty());
        // Only the hero gets no sparks when hit alone.
        let mut alone_app = app();
        let alone_hero = creature(&mut alone_app, 50);
        alone_app
            .world_mut()
            .entity_mut(alone_hero)
            .insert(crate::hero::Body::standing());
        alone_app.world_mut().write_message(Spark {
            art: 1004,
            by: alone_hero,
            on: alone_hero,
        });
        alone_app.world_mut().write_message(Struck {
            target: alone_hero,
            attacker: None,
            damage: 10,
            health: 40,
            most: 50,
            shooter: None,
            through: None,
        });
        alone_app.update();
        assert_eq!(bursts(&mut alone_app), 0);
    }

    #[test]
    fn a_creature_the_explosive_arrow_kills_bursts_but_where_it_rises_again() {
        let mut app = app();
        let dead = creature(&mut app, 0);
        let rises = creature(&mut app, 0);
        app.world_mut()
            .entity_mut(dead)
            .insert(crate::npcs::Dies::default());
        let mut rising = crate::npcs::Dies::default();
        rising.rises = true;
        app.world_mut().entity_mut(rises).insert(rising);
        for on in [dead, rises] {
            app.world_mut().write_message(Spark {
                art: 1004,
                by: on,
                on,
            });
            app.world_mut().write_message(Struck {
                target: on,
                attacker: None,
                damage: 60,
                health: 0,
                most: 50,
                shooter: None,
                through: None,
            });
        }
        app.update();
        // The dead bursts, its sparks none; the undead that will rise takes the sight.
        assert!(app.world().get::<crate::undead::Bursts>(dead).is_some());
        assert!(app.world().get::<crate::undead::Bursts>(rises).is_none());
        assert_eq!(bursts(&mut app), 1);
        assert!(app.world().resource::<Waiting>().0.is_empty());
    }

    #[test]
    fn a_guarding_bat_bursts_her_classs_sparks_at_its_root() {
        let mut app = app();
        let bat = app
            .world_mut()
            .spawn((
                Transform::from_xyz(3.0, 4.0, 5.0),
                GlobalTransform::from_xyz(3.0, 4.0, 5.0),
            ))
            .id();
        app.world_mut().write_message(Guarded(bat));
        app.update();
        let mut made = app
            .world_mut()
            .query::<(&Transform, &crate::puffs::Unmade)>();
        let (at, _) = made.single(app.world()).unwrap();
        assert_eq!(at.translation, Vec3::new(3.0, 4.0, 5.0));
        // Its light at the bat's place on the ground.
        let mut lamps = app.world_mut().query::<(&Lamp, &Transform)>();
        let (_, lamp) = lamps.single(app.world()).unwrap();
        assert_eq!(lamp.translation, Vec3::new(3.0, 0.0, 5.0));
    }

    #[test]
    fn a_strike_made_at_the_creature_struck_lights_under_it_however_far_its_striker() {
        let mut app = app();
        let on = creature(&mut app, 50);
        let at = Vec3::new(300.0, 40.0, 0.0);
        app.world_mut().entity_mut(on).insert((
            Transform::from_translation(at),
            GlobalTransform::from_translation(at),
        ));
        // The hurled weapon's 1013, its thrower 300 away at the origin.
        app.world_mut().write_message(Spark::at_struck(1013, on));
        app.update();
        let mut lamps = app.world_mut().query::<(&Lamp, &Transform)>();
        let (_, lamp) = lamps.single(app.world()).unwrap();
        assert_eq!(lamp.translation, Vec3::new(300.0, 0.0, 0.0));
    }

    #[test]
    fn the_dark_elfs_kick_lights_under_its_target_and_her_other_strikes_under_her() {
        // docs/re/arts.md, "The kicks" (#4708).
        for (art, lit) in [(1068, Vec3::new(30.0, 0.0, 50.0)), (1067, Vec3::ZERO)] {
            let mut app = app();
            let by = creature(&mut app, 50);
            let on = creature(&mut app, 50);
            let at = Vec3::new(30.0, 40.0, 50.0);
            app.world_mut().entity_mut(on).insert((
                Transform::from_translation(at),
                GlobalTransform::from_translation(at),
            ));
            app.world_mut().write_message(Spark { art, by, on });
            app.update();
            let mut lamps = app.world_mut().query::<(&Lamp, &Transform)>();
            let (_, lamp) = lamps.single(app.world()).unwrap();
            assert_eq!(lamp.translation, lit, "{art}");
        }
    }

    #[test]
    fn a_hurled_weapons_sparks_burst_at_once_and_unresolved_ones_are_given_up() {
        let mut app = app();
        let on = creature(&mut app, 0);
        app.world_mut().write_message(Spark {
            art: 1013,
            by: on,
            on,
        });
        app.world_mut().write_message(Spark {
            art: 1004,
            by: on,
            on,
        });
        app.update();
        assert_eq!(bursts(&mut app), 1);
        for _ in 0..=WAITS {
            app.update();
        }
        assert!(app.world().resource::<Waiting>().0.is_empty());
    }
}
