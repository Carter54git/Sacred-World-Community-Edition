//! The scripts' `Partikel`s (99, `0x4A8BB0`; #1828; docs/re/netscript.md, "The other kinds, the
//! waits and the cinema"): each makes the generic system 856 and starts it with the FX event
//! `0x50` in the record's colour and of its variant, at the creature that its first name names
//! (`hero` the hero), else at the centre of its cell on its floor, else nowhere ([`Variant`]): the
//! variants 1 and 4, a ring of sparks rising about the place, the variant 4 with `SOUND_FX_SPAWN`
//! (`opensacred_rules::particles::generic_ring`); 10 to 12, puffs of smoke that the night darkens
//! (`particles::generic_smoke`); 3, a gold arrow that marks the place for good (`beacons`); 7 and
//! 8, the death flames over a scorch (`fx::last_burning`); at a creature 0, 2, 5, 6 and 9 at its
//! figure's points, and about a place with no creature 0 and 5 (`particles::place_points`); each
//! drawn as the other bursts (`puffs`), standing where it was made, as the original places it once
//! at the creature's root (docs/re/effects.md, "The generic system's flashes").
//!
//! The statues' power-up (`statue_ok`, `Partikel`'s two numbers and no name, `0x4A9502`; #1846)
//! gives the hero the effect 33 of the whole value of the first number for the seconds of the
//! second (`0x582D50(33, n0, 0, n1, …)`), whose adder takes its value of 0 for a half, heals
//! the hero whole and readies its arts (`0x5841DA`), plays its pick-up's clip (172) where it
//! stands, its gold sparks of the variant 2 at every `⌊V/500⌋`th vertex of its model as last
//! posed (`particles::vertex_sparks`, #2766), drawn over its model as the level-up's are
//! (`puffs::spawn_over`), and the jingle `LEVELUP01`. Seen in the original (#1846): the power-up
//! 2 raised the hero's third damage factor from 1 to 1.5.

use bevy::prelude::*;
use opensacred_rules::particles::{self, GOLD_ARROW, SMOKE_PUFFS, SPAWN_RING, SPAWN_SOUND};
use opensacred_rules::spawning::Rng;

use crate::buildings::Layered;
use crate::frame::Playing;
use crate::hero::Body;
use crate::npcs::ScriptName;
use crate::puffs::On;
use crate::scripts::Partikel;
use crate::sfx::{Of, Play, Roll};
use crate::terrain::Heights;

/// The dice of the bursts' particles.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x1828))
    }
}

/// Where a `Partikel` makes its system: at the hero for `hero`, at the creature of its name, the
/// first in the world, else at its cell's centre on its floor (`n4`, `0x4A9351`), else nowhere
/// (`0x4A9091`); each place as `hero`, `creature` and `ground` give it.
fn place<T>(
    partikel: &Partikel,
    hero: Option<T>,
    creature: impl Fn(&str) -> Option<T>,
    ground: impl Fn((i32, i32), u8) -> T,
) -> Option<T> {
    let named = partikel.at.as_deref().and_then(|name| match name {
        "hero" => hero,
        name => creature(name),
    });
    named.or_else(|| Some(ground(partikel.cell?, partikel.floor)))
}

/// What a `Partikel` of the variant `variant` makes (`0x796E10`'s cases), at a creature's figure
/// where `figure` holds, else about a place with no creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    /// A burst at the figure's points, at most this many.
    Figure(usize),
    /// A burst about the place ([`particles::place_points`]), of this many sparks.
    Place(usize),
    /// The ring of sparks of the variants 1 and 4, the smoke of 10 to 12.
    Burst,
    /// The gold arrow.
    Arrow,
    /// The death flames over a scorch.
    Flames,
    /// Nothing: a variant that wants a creature finds none (2, 6, 9), or one of none of the cases.
    Nothing,
}

impl Variant {
    /// What the variant `variant` makes, at a creature's figure where `figure` holds.
    fn of(variant: u8, figure: bool) -> Self {
        match (variant, figure) {
            (GOLD_ARROW, _) => Self::Arrow,
            (particles::FLAMES | particles::PALE_FLAMES, _) => Self::Flames,
            (particles::FLASH | particles::STATUE_SPARKS, true) => {
                Self::Figure(particles::GENERIC_PARTICLES)
            }
            (particles::FALLING, true) => Self::Figure(particles::FALLING_SPARKS),
            (particles::POISON_GLOW, true) => Self::Figure(particles::POISON_GLOWS),
            (particles::DARK_SMOKE, true) => Self::Figure(particles::DARK_PUFFS),
            (particles::FLASH, false) => Self::Place(particles::FLASH_AT_PLACE),
            (particles::FALLING, false) => Self::Place(particles::FALLING_AT_PLACE),
            (particles::RISING_RING | SPAWN_RING | SMOKE_PUFFS..=12, _) => Self::Burst,
            _ => Self::Nothing,
        }
    }
}

/// The sparks of the variant `variant` in `colour` at the figure's points `points` in the
/// system's frame, of a creature of the size `size`, none for a variant of no figure.
fn at_figure(
    variant: u8,
    colour: u32,
    (points, size): (&[[f32; 3]], f32),
    dice: &mut Rng,
) -> Option<particles::Burst> {
    Some(match variant {
        particles::FLASH => particles::generic_sparks(points, colour, dice),
        particles::STATUE_SPARKS => particles::vertex_sparks(points, colour, dice),
        particles::FALLING => particles::falling_sparks(points, colour),
        particles::POISON_GLOW => particles::poison_glows(points, size),
        particles::DARK_SMOKE => particles::dark_smoke(points, dice),
        _ => return None,
    })
}

/// The sparks of the variant `variant` in `colour` about a place with no creature, `count` of
/// them, none for another variant.
fn at_place(variant: u8, colour: u32, count: usize, dice: &mut Rng) -> Option<particles::Burst> {
    let points = particles::place_points(count, dice);
    match variant {
        particles::FLASH => Some(particles::generic_sparks(&points, colour, dice)),
        particles::FALLING => Some(particles::falling_sparks(&points, colour)),
        _ => None,
    }
}

/// The creatures and objects that a `Partikel` names, with their floors, and the creatures' sizes.
type Named<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static ScriptName,
            &'static Transform,
            Option<&'static Layered>,
        ),
        Without<Body>,
    >,
    Query<
        'w,
        's,
        (
            Entity,
            &'static crate::npcs::ObjectName,
            &'static Transform,
            Option<&'static Layered>,
        ),
        Without<Body>,
    >,
    Query<'w, 's, &'static crate::arrows::Size>,
);

/// Makes the scripts' `Partikel`s.
fn make(
    mut commands: Commands,
    mut made: MessageReader<Partikel>,
    (heights, mut dice): (Res<Heights>, ResMut<Dice>),
    heroes: Query<(Entity, &Transform, Option<&Layered>), With<Body>>,
    (shapes, meshes): (crate::vertices::ModelPoints, Res<Assets<Mesh>>),
    (creatures, objects, sizes): Named,
    mut sounds: MessageWriter<Play>,
) {
    for partikel in made.read() {
        // On the floor of the hero or the creature it is made at, or on the record's floor at a
        // cell.
        let hero = heroes.iter().next().map(|(hero, at, layered)| {
            (
                at.translation,
                On::LayerOf(hero),
                Some((hero, layered.copied())),
            )
        });
        if let (Some((whole, seconds)), Some((entity, at, _))) =
            (partikel.power_up, heroes.iter().next())
        {
            power_up(&mut commands, entity, (whole, seconds), &mut sounds);
            let at = at.translation;
            let points: Vec<[f32; 3]> = shapes
                .picked(entity, &meshes)
                .into_iter()
                .map(|point| crate::puffs::local(point, at))
                .collect();
            let burst = particles::vertex_sparks(&points, partikel.colour, &mut dice.0);
            crate::puffs::spawn_over(&mut commands, burst, at, entity);
            continue;
        }
        let creature = |name: &str| {
            creatures
                .iter()
                .find(|(_, named, ..)| named.0 == name)
                .map(|(creature, _, at, layered)| {
                    (
                        at.translation,
                        On::LayerOf(creature),
                        Some((creature, layered.copied())),
                    )
                })
                .or_else(|| {
                    objects.iter().find(|(_, named, ..)| named.0 == name).map(
                        |(object, _, at, layered)| {
                            (
                                at.translation,
                                On::LayerOf(object),
                                Some((object, layered.copied())),
                            )
                        },
                    )
                })
        };
        let ground = |(x, y): (i32, i32), floor: u8| {
            let at = crate::iso::ground(x as f32 + 0.5, y as f32 + 0.5);
            let level = (floor > 0)
                .then(|| {
                    let building = heights.building_on_floor((x, y), usize::from(floor))?;
                    heights.floor_level(building, usize::from(floor))
                })
                .flatten();
            let y = heights.standing(at.x, at.z, level).unwrap_or(at.y);
            (Vec3::new(at.x, y, at.z), On::Level(level), None)
        };
        let Some((at, on, figure)) = place(partikel, hero, creature, ground) else {
            debug!("script_particles: {partikel:?} finds no place");
            continue;
        };
        let (variant, colour) = (partikel.variant, partikel.colour);
        let burst = match Variant::of(variant, figure.is_some()) {
            Variant::Arrow => {
                crate::beacons::spawn(&mut commands, at, colour);
                continue;
            }
            Variant::Flames => {
                let layered = figure
                    .and_then(|(_, layered)| layered)
                    .or_else(|| match on {
                        On::Level(level @ Some(_)) => {
                            Some(Layered::at(&heights, at.x, at.z, level))
                        }
                        _ => None,
                    });
                crate::fx::last_burning(&mut commands, variant, at, layered);
                continue;
            }
            Variant::Figure(most) => {
                let Some((entity, _)) = figure else {
                    continue;
                };
                let mut points: Vec<[f32; 3]> = shapes
                    .picked_at_most(entity, &meshes, most)
                    .into_iter()
                    .map(|point| crate::puffs::local(point, at))
                    .collect();
                // A model not loaded yet bursts the whole count at its place.
                if points.is_empty() {
                    points = vec![[0.0; 3]; most];
                }
                let size = sizes
                    .get(entity)
                    .map_or(opensacred_rules::arrows::size(0), |size| size.0);
                if let Some(burst) = at_figure(variant, colour, (&points, size), &mut dice.0) {
                    crate::puffs::spawn_over(&mut commands, burst, at, entity);
                }
                debug!(
                    "script_particles: the variant {variant} in {colour:08X} at {entity}'s figure"
                );
                continue;
            }
            Variant::Place(count) => at_place(variant, colour, count, &mut dice.0),
            Variant::Burst => {
                if (SMOKE_PUFFS..=12).contains(&variant) {
                    particles::generic_smoke(variant, colour, &mut dice.0)
                } else {
                    particles::generic_ring(variant, colour, &mut dice.0)
                }
            }
            Variant::Nothing => None,
        };
        let Some(burst) = burst else {
            debug!("script_particles: the variant {variant} makes nothing at {at}");
            continue;
        };
        let entity = crate::puffs::spawn(&mut commands, burst, at, on);
        if variant == SPAWN_RING {
            sounds.write(Play {
                sound: Of::Id(SPAWN_SOUND),
                at: Some(entity),
                rate: (0.5, Roll::None),
            });
        }
        debug!("script_particles: the variant {variant} in {colour:08X} at {at}");
    }
}

/// The jingle of a statue's power-up, the level-up's (`LEVELUP01`).
const POWER_UP_SOUND: u32 = 7002;
/// The effect that a statue's power-up gives the hero (`0x4A954A`).
const POWER_UP: u32 = 33;

/// A statue's power-up on the hero `hero` of the whole value `whole` for `seconds` seconds: its
/// effect 33 of the adder's half (whose whole values 0 to 3 add it to a damage kind's factor,
/// 4 and 5 the potions' bits, docs/re/inventory.md), its health whole, its arts ready (or every
/// combo filled while a combo runs or its mark holds: `0x562470` of −1000 s for both kinds,
/// `arts::refresh`), its pick-up's clip and the jingle. The adder's
/// effect 30 of a second, a cure of 0 per cent, cures nothing (docs/re/inventory.md, "7. The
/// potions and the belt").
fn power_up(
    commands: &mut Commands,
    hero: Entity,
    (whole, seconds): (i32, i32),
    sounds: &mut MessageWriter<Play>,
) {
    let effect = opensacred_rules::fight::Effect {
        whole,
        ..opensacred_rules::fight::Effect::new(
            POWER_UP,
            opensacred_rules::fight::effects::DAMAGE_OF_GIVEN,
        )
    };
    let seconds = f32::from(i16::try_from(seconds).unwrap_or(i16::MAX));
    commands
        .entity(hero)
        .insert(crate::pickup::Kneels)
        .entry::<crate::effects::Effects>()
        .or_default()
        .and_modify(move |mut effects| effects.add_alone(effect, seconds));
    commands.queue(move |world: &mut World| {
        if let Some(mut health) = world.get_mut::<crate::fight::Health>(hero) {
            health.current = health.most;
        }
        crate::arts::refresh(world);
    });
    sounds.write(Play {
        sound: Of::Id(POWER_UP_SOUND),
        at: None,
        rate: (0.5, Roll::None),
    });
    debug!("script_particles: the hero's power-up {whole} for {seconds} s");
}

/// The scripts' `Partikel`s.
pub struct ScriptParticlesPlugin;

impl Plugin for ScriptParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .add_systems(Update, make.after(crate::frame::Step::Npcs).in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partikel_stands_at_its_creature_else_at_its_cell() {
        let partikel = |at: Option<&str>, cell, floor| Partikel {
            power_up: None,
            at: at.map(str::to_owned),
            cell,
            floor,
            colour: 0xFFFF_0000,
            variant: 1,
        };
        let hero = Some((Vec3::new(1.0, 2.0, 3.0), 0u8));
        let creature = |name: &str| (name == "res:d1dorf_01").then_some((Vec3::X, 0u8));
        let ground = |(x, y): (i32, i32), floor: u8| {
            (
                crate::iso::ground(x as f32 + 0.5, y as f32 + 0.5) + Vec3::Y,
                floor,
            )
        };
        // A villager of `OMO-1D1Change`, the hero, a cell of `EffektTimer`; a name that names
        // nothing falls back to the cell with its floor, and with neither nothing.
        assert_eq!(
            place(
                &partikel(Some("res:d1dorf_01"), None, 2),
                hero,
                creature,
                ground
            ),
            Some((Vec3::X, 0))
        );
        assert_eq!(
            place(&partikel(Some("hero"), None, 2), hero, creature, ground),
            hero
        );
        let cell = Some((crate::iso::ground(6287.5, 1437.5) + Vec3::Y, 2));
        assert_eq!(
            place(
                &partikel(None, Some((6287, 1437)), 2),
                hero,
                creature,
                ground
            ),
            cell
        );
        assert_eq!(
            place(
                &partikel(Some("res:gone"), Some((6287, 1437)), 2),
                hero,
                creature,
                ground
            ),
            cell
        );
        assert_eq!(
            place(&partikel(Some("res:gone"), None, 0), hero, creature, ground),
            None
        );
    }

    #[test]
    fn each_variant_makes_its_burst_at_a_creature_or_about_a_place() {
        // At a creature's figure: 0 and 2 at most 500 points, 5 at most 250, 6 and 9 300.
        let figures = [0, 2, 5, 6, 9].map(|variant| Variant::of(variant, true));
        assert_eq!(figures, [500, 500, 250, 300, 300].map(Variant::Figure),);
        // About a place: 0 and 5 of 150 and 75 sparks, and 2, 6 and 9 nothing.
        assert_eq!(Variant::of(0, false), Variant::Place(150));
        assert_eq!(Variant::of(5, false), Variant::Place(75));
        for variant in [2, 6, 9, 13] {
            assert_eq!(Variant::of(variant, false), Variant::Nothing);
        }
        // Everywhere the arrow, the flames, the rings and the smoke.
        for figure in [true, false] {
            assert_eq!(Variant::of(3, figure), Variant::Arrow);
            assert_eq!(Variant::of(7, figure), Variant::Flames);
            assert_eq!(Variant::of(8, figure), Variant::Flames);
            for variant in [1, 4, 10, 11, 12] {
                assert_eq!(Variant::of(variant, figure), Variant::Burst);
            }
        }
        let mut dice = crate::seed::dice(1);
        let points = [[0.0, 0.0, 50.0]; 400];
        let count = |variant, dice: &mut Rng| {
            at_figure(variant, 0xFFFF_0000, (&points, 50.0), dice)
                .map(|burst| burst.particles.len())
        };
        assert_eq!(count(0, &mut dice), Some(400));
        assert_eq!(count(5, &mut dice), Some(250));
        assert_eq!(count(9, &mut dice), Some(300));
        assert_eq!(count(1, &mut dice), None);
        let place = at_place(5, 0xFFFF_0000, 75, &mut dice).unwrap();
        assert_eq!(place.particles.len(), 75);
        assert!(place.particles.iter().all(|spark| spark.place[2] >= 20.0));
        assert!(at_place(2, 0xFFFF_0000, 75, &mut dice).is_none());
    }

    #[test]
    fn a_partikels_numbers_are_its_cell_colour_and_variant() {
        // `particles { _01 = "", _0B = { 3940, 1706, 44287, 1 } }`, quest 2002's.
        assert_eq!(
            Partikel::of(&[""], &[3940, 1706, 44287, 1]),
            Some(Partikel {
                at: None,
                cell: Some((3940, 1706)),
                floor: 0,
                colour: 0xFF00_ACFF,
                variant: 1,
                power_up: None,
            })
        );
        // Fifth `0x0B` (`n4`, `0x4A8CEE`–`0x4A8D5E`, `0x4A9351`) is truncated to `u8` floor.
        assert_eq!(
            Partikel::of(&[""], &[3940, 1706, 44287, 1, 2]),
            Some(Partikel {
                at: None,
                cell: Some((3940, 1706)),
                floor: 2,
                colour: 0xFF00_ACFF,
                variant: 1,
                power_up: None,
            })
        );
        // A creature's, of no cell; the colour −1 white.
        let at = Partikel::of(&["Res:17246"], &[-1, -1, -1]).unwrap();
        assert_eq!(
            (at.at.as_deref(), at.cell, at.floor, at.colour, at.variant),
            (Some("res:17246"), None, 0, 0xFFFF_FFFF, 0)
        );
        // The statues' two numbers and no name: the power-up on the hero.
        let statue = Partikel::of(&[], &[3, 60]).unwrap();
        assert_eq!(
            (statue.at.as_deref(), statue.variant, statue.power_up),
            (Some("hero"), 2, Some((3, 60)))
        );
        // Two numbers and a name do nothing.
        assert_eq!(Partikel::of(&["res:1"], &[3, 60]), None);
    }

    #[test]
    fn a_cell_partikel_with_floor_places_on_the_buildings_floor_level() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
            .insert_resource(Heights::built_house())
            .init_resource::<Dice>()
            .add_message::<Partikel>()
            .add_message::<Play>()
            .add_systems(Update, make);

        // `Heights::house()` puts floor 1 over cell (5, 5).
        let floor_level = app
            .world()
            .resource::<Heights>()
            .building_on_floor((5, 5), 1)
            .and_then(|b| app.world().resource::<Heights>().floor_level(b, 1))
            .expect("house has floor 1 at (5, 5)");
        let expected_y = app
            .world()
            .resource::<Heights>()
            .standing(
                crate::iso::ground(5.5, 5.5).x,
                crate::iso::ground(5.5, 5.5).z,
                Some(floor_level),
            )
            .unwrap();

        app.world_mut()
            .resource_mut::<Messages<Partikel>>()
            .write(Partikel {
                at: None,
                cell: Some((5, 5)),
                floor: 1,
                colour: 0xFFFF_0000,
                variant: 1,
                power_up: None,
            });
        app.update();

        let mut puffs = app.world_mut().query::<(&Transform, &Layered)>();
        let spawned: Vec<_> = puffs.iter(app.world()).collect();
        assert_eq!(spawned.len(), 1);
        assert!((spawned[0].0.translation.y - expected_y).abs() < 1e-3);
        assert_eq!(spawned[0].1.layer, 1);
    }
}
