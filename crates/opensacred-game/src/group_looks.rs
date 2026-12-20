//! The sights of a script's `SetGroupState` (#2893; docs/re/netscript.md, "`SetGroupState`,
//! `DelNPC`, `SetOnKill` and `SetOnCollect`"): a group that its `0x51` removes vanishes in the
//! soul's sparks, an object 780 (`FX_PUZZLE_SOLVED`) by the FX event `0xC` at each member
//! (`0x49ED51`), its figure in pale green sparks rising where it stood as a body that has lain its
//! time leaves it (`soul_sparks`); a member whose side its `0x08` or `0x0E` changes flashes in the
//! generic sparks of its figure, an object 856 of the variant 0 by the FX event `0x50`
//! (`0x49F172`, `0x49F276`), red as it turns hostile and near white as it turns peaceful
//! (`opensacred_rules::minds::grouped_flash`), as an undead goblin burns away (`puffs`), and so
//! does a creature whose side a `SetNPCState` changes (`minds::stated_flash`). Each
//! takes the member's figure as the record runs, before the member goes. The flash serves the
//! black magician 271's blink too, its pale green sparks where it stood (`0x4D72E8`, #2898), and
//! the generic system's variant 9, a dark smoke, veils the Vampiress's night form as the sun burns
//! it (`dark_smoke`, `0x560CD4`).

use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use opensacred_rules::particles;

use crate::game::AppState;
use crate::spawning::Rng;
use crate::vertices::ModelPoints;

/// The dice of the flashes' sparks.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x2893))
    }
}

/// The place of `member` and the points of its figure that a burst of at most `most` particles
/// takes, every `⌊V/most⌋`th of its whole figure (`0x767FB0`), none where it has no place.
fn figure(world: &mut World, member: Entity, most: usize) -> Option<(Vec3, Vec<Vec3>)> {
    let at = world.get::<GlobalTransform>(member)?.translation();
    let mut state = SystemState::<(ModelPoints, Res<Assets<Mesh>>)>::new(world);
    let (shapes, meshes) = state.get(world).ok()?;
    Some((at, shapes.picked_at_most(member, &meshes, most)))
}

/// The removed `member`'s figure rising in the soul's sparks where it stood (780 by the FX event
/// `0xC`), taken now, before it goes.
pub(crate) fn vanish(world: &mut World, member: Entity) {
    let Some((at, points)) = figure(world, member, particles::GENERIC_PARTICLES) else {
        return;
    };
    debug!("group looks: {member} vanishes in {} sparks", points.len());
    world.spawn((
        Transform::from_translation(at),
        crate::soul_sparks::Sparks {
            from: member,
            rising: true,
        },
        crate::soul_sparks::Figure(points),
        DespawnOnExit(AppState::InGame),
    ));
}

/// `member`'s flash of the colour `colour` as its side changes: the generic sparks of the
/// variant 0 at its figure (856 by the FX event `0x50`).
pub(crate) fn flash(world: &mut World, member: Entity, colour: u32) {
    let Some((at, points)) = figure(world, member, particles::GENERIC_PARTICLES) else {
        return;
    };
    let mut points: Vec<[f32; 3]> = points
        .into_iter()
        .map(|point| crate::puffs::local(point, at))
        .collect();
    // A model not loaded yet bursts the whole count at its place.
    if points.is_empty() {
        points = vec![[0.0; 3]; particles::GENERIC_PARTICLES];
    }
    let Some(mut dice) = world.get_resource_mut::<Dice>() else {
        return;
    };
    let burst = particles::generic_sparks(&points, colour, &mut dice.0);
    debug!("group looks: {member} flashes {colour:#010x}");
    crate::puffs::spawn_over_in(world, burst, at, member);
}

/// `member`'s figures in the generic sparks of the variant 0 of the colour `colour`, its figure as
/// it stands now moved onto each of `places` on the ground, world `(x, z)` (the 856 by the FX
/// event `0x50` made at each: the Vampiress's dash, `0x50F857`, #3468).
pub(crate) fn figures_at(world: &mut World, member: Entity, places: &[[f32; 2]], colour: u32) {
    let Some((at, points)) = figure(world, member, particles::GENERIC_PARTICLES) else {
        return;
    };
    let mut points: Vec<[f32; 3]> = points
        .into_iter()
        .map(|point| crate::puffs::local(point, at))
        .collect();
    // A model not loaded yet bursts the whole count at its place.
    if points.is_empty() {
        points = vec![[0.0; 3]; particles::GENERIC_PARTICLES];
    }
    // Each figure as high over its place's ground as the member stands over its own.
    let heights = world.get_resource::<crate::terrain::Heights>();
    let here = heights.and_then(|heights| heights.at(at.x, at.z));
    let places: Vec<Vec3> = places
        .iter()
        .map(|&[x, z]| {
            let there = heights.and_then(|heights| heights.at(x, z));
            let rise = here.zip(there).map_or(0.0, |(here, there)| there - here);
            Vec3::new(x, at.y + rise, z)
        })
        .collect();
    debug!(
        "group looks: {member} leaves {} figures in sparks",
        places.len()
    );
    for place in places {
        let Some(mut dice) = world.get_resource_mut::<Dice>() else {
            return;
        };
        let burst = particles::generic_sparks(&points, colour, &mut dice.0);
        crate::puffs::spawn_drawn_in(world, burst, place, member);
    }
}

/// `bearer`'s glows of a poison's strike, the generic system's variant 6 at its figure by its
/// type's size (`0x560872`; its `items.pak +0x14`, `0x428CE0`, `arrows::Size`, the hero's and a
/// type's of none 50; #3081).
pub(crate) fn poison_glow(world: &mut World, bearer: Entity) {
    let size = world
        .get::<crate::arrows::Size>(bearer)
        .map_or(opensacred_rules::arrows::size(0), |size| size.0);
    let Some((at, points)) = figure(world, bearer, particles::POISON_GLOWS) else {
        return;
    };
    let mut points: Vec<[f32; 3]> = points
        .into_iter()
        .map(|point| crate::puffs::local(point, at))
        .collect();
    if points.is_empty() {
        points.push([0.0; 3]);
    }
    debug!("group looks: {bearer}'s poison strikes, of the size {size}");
    crate::puffs::spawn_over_in(world, particles::poison_glows(&points, size), at, bearer);
}

/// [`poison_glow`] at `bearer`, and at its horse where it rides (a poison's strike, `0x560872`,
/// `0x560968`; the effect 62's blow of the poison's kind, `0x563A4B`, `0x563B36`).
pub(crate) fn poison_glows(world: &mut World, bearer: Entity) {
    let mount = world
        .get::<crate::riding::Seat>(bearer)
        .and_then(crate::riding::Seat::ridden);
    poison_glow(world, bearer);
    if let Some(mount) = mount {
        poison_glow(world, mount);
    }
}

/// `bearer`'s dark smoke, the generic system's variant 9 at its figure
/// (`particles::dark_smoke`): the Vampiress's night form burnt by the sun (`0x560CD4`), standing
/// where it was made.
pub(crate) fn dark_smoke(world: &mut World, bearer: Entity) {
    let Some((at, points)) = figure(world, bearer, particles::DARK_PUFFS) else {
        return;
    };
    let mut points: Vec<[f32; 3]> = points
        .into_iter()
        .map(|point| crate::puffs::local(point, at))
        .collect();
    if points.is_empty() {
        points.push([0.0; 3]);
    }
    let Some(mut dice) = world.get_resource_mut::<Dice>() else {
        return;
    };
    let burst = particles::dark_smoke(&points, &mut dice.0);
    debug!("group looks: {bearer} smokes darkly");
    crate::puffs::spawn_over_in(world, burst, at, bearer);
}

/// The groups' sights' dice.
pub struct GroupLooksPlugin;

impl Plugin for GroupLooksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_vanishes_and_flashes_where_it_stands() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>();
        let member = world.spawn(GlobalTransform::from_xyz(10.0, 0.0, 5.0)).id();
        // Its soul's sparks of the figure taken now, rising where it stands.
        vanish(&mut world, member);
        let mut souls = world.query::<(
            &Transform,
            &crate::soul_sparks::Sparks,
            &crate::soul_sparks::Figure,
        )>();
        let (at, sparks, figure) = souls.single(&world).unwrap();
        assert_eq!(at.translation, Vec3::new(10.0, 0.0, 5.0));
        assert!(sparks.from == member && sparks.rising);
        assert!(figure.0.is_empty());
        // A flash wants the dice; with them, a burst at it.
        let mut bursts = world.query::<(&Transform, &crate::puffs::Unmade)>();
        flash(&mut world, member, particles::TURNED_HOSTILE);
        assert_eq!(bursts.iter(&world).count(), 0);
        world.init_resource::<Dice>();
        flash(&mut world, member, particles::TURNED_HOSTILE);
        let (at, unmade) = bursts.single(&world).unwrap();
        assert_eq!(at.translation, Vec3::new(10.0, 0.0, 5.0));
        // Drawn over its figure, as the original draws the system after it (#5050).
        assert_eq!((unmade.over(), unmade.follows()), (Some(member), None));
        assert!(!unmade.drawn());
        // None for a member gone.
        let gone = world.spawn_empty().id();
        vanish(&mut world, gone);
        flash(&mut world, gone, particles::TURNED_PEACEFUL);
        assert_eq!(souls.iter(&world).count(), 1);
        assert_eq!(bursts.iter(&world).count(), 1);
    }

    /// A world of no model loaded.
    fn bare() -> World {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>();
        world
    }

    /// The bursts made in `world`, each where it stands, the creature whose model it is drawn
    /// over and its burst; none follows a creature.
    fn bursts(world: &mut World) -> Vec<(Vec3, Option<Entity>, particles::Burst)> {
        world
            .query::<(&Transform, &crate::puffs::Unmade)>()
            .iter(world)
            .map(|(at, unmade)| {
                assert_eq!(unmade.follows(), None);
                (at.translation, unmade.over(), unmade.burst().clone())
            })
            .collect()
    }

    #[test]
    fn a_members_figures_where_it_no_longer_stands_are_drawn_against_their_cells_models() {
        // `0x7967B0` (docs/re/effects.md, "The generic system's flashes"): each figure's billboards
        // depth tested against the models standing there (#5050), over no creature.
        let mut world = bare();
        world.init_resource::<Dice>();
        let vampiress = world.spawn(GlobalTransform::from_xyz(7.0, 0.0, 9.0)).id();
        figures_at(
            &mut world,
            vampiress,
            &[[20.0, 9.0], [30.0, 9.0]],
            opensacred_rules::arts::DASH_SPARKS,
        );
        let mut made: Vec<(Vec3, Option<Entity>, bool)> = world
            .query::<(&Transform, &crate::puffs::Unmade)>()
            .iter(&world)
            .map(|(at, unmade)| (at.translation, unmade.over(), unmade.drawn()))
            .collect();
        made.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        assert_eq!(
            made,
            [
                (Vec3::new(20.0, 0.0, 9.0), None, true),
                (Vec3::new(30.0, 0.0, 9.0), None, true)
            ]
        );
    }

    #[test]
    fn a_poisons_strike_glows_at_its_bearer_of_its_types_size_and_at_the_mount_it_rides() {
        // `0x560872`, `0x560968` (docs/re/effects.md, "The generic system's flashes"): the variant
        // 6 at the bearer, `s` its type's size (`items.pak +0x14`, 50 for none), and at its mount
        // where it rides; standing where made.
        let mut world = bare();
        let goblin = world
            .spawn((
                GlobalTransform::from_xyz(10.0, 0.0, 5.0),
                crate::arrows::Size(25.0),
            ))
            .id();
        poison_glows(&mut world, goblin);
        let made = bursts(&mut world);
        assert_eq!(made.len(), 1);
        let (at, over, glows) = &made[0];
        assert_eq!((*at, *over), (Vec3::new(10.0, 0.0, 5.0), Some(goblin)));
        assert_eq!(glows.texture, "PARTICLE_GLOW03");
        // Each glow of the size `0.03·s` and the buoyancy `−5·s`.
        let glow = glows.particles[0];
        assert_eq!((glow.size, glow.buoyancy), (0.03 * 25.0, -5.0 * 25.0));
        let mut unmade = world.query_filtered::<Entity, With<crate::puffs::Unmade>>();
        let made: Vec<Entity> = unmade.iter(&world).collect();
        for entity in made {
            world.despawn(entity);
        }
        // A hero of no size of its own riding a horse of 60: at each, of its own size.
        let horse = world
            .spawn((
                GlobalTransform::from_xyz(-3.0, 0.0, 4.0),
                crate::arrows::Size(60.0),
            ))
            .id();
        let hero = world
            .spawn((
                GlobalTransform::from_xyz(-3.0, 40.0, 4.0),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [0.0; 2],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        poison_glows(&mut world, hero);
        let mut made: Vec<(Vec3, Option<Entity>, f32)> = bursts(&mut world)
            .into_iter()
            .map(|(at, over, glows)| (at, over, glows.particles[0].size))
            .collect();
        made.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        assert_eq!(
            made,
            [
                (Vec3::new(-3.0, 0.0, 4.0), Some(horse), 0.03 * 60.0),
                (Vec3::new(-3.0, 40.0, 4.0), Some(hero), 0.03 * 50.0)
            ]
        );
        // None at a bearer of no place.
        let gone = world.spawn_empty().id();
        poison_glow(&mut world, gone);
        assert_eq!(bursts(&mut world).len(), 2);
    }

    #[test]
    fn the_glows_and_the_dark_smoke_cover_the_whole_figure() {
        // `0x79727E`, `0x7975AA`, `0x767FB0` (docs/re/effects.md, "The generic system's
        // flashes"): a glow or a puff at every `⌊V/300⌋`th vertex of the figure, up to 300.
        use bevy::asset::RenderAssetUsages;
        use bevy::mesh::PrimitiveTopology;
        let mut world = bare();
        let vertices: Vec<[f32; 3]> = (0u16..1000).map(|i| [f32::from(i), 0.0, 0.0]).collect();
        let mesh = world.resource_mut::<Assets<Mesh>>().add(
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices.clone()),
        );
        let bearer = world.spawn(GlobalTransform::IDENTITY).id();
        let node = world
            .spawn((GlobalTransform::IDENTITY, ChildOf(bearer)))
            .id();
        world.spawn((Mesh3d(mesh), GlobalTransform::IDENTITY, ChildOf(node)));
        let figure: Vec<[f32; 3]> = vertices
            .iter()
            .map(|&vertex| crate::puffs::local(Vec3::from(vertex), Vec3::ZERO))
            .collect();
        poison_glow(&mut world, bearer);
        let made = bursts(&mut world);
        let glows = &made[0].2;
        assert_eq!(
            *glows,
            particles::poison_glows(&figure, opensacred_rules::arrows::size(0))
        );
        // The vertices 0, 3, … 897.
        assert_eq!(glows.particles.len(), particles::POISON_GLOWS);
        assert_eq!(
            glows.particles.last().map(|glow| glow.place),
            Some(figure[897])
        );
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        dark_smoke(&mut world, bearer);
        let smoke = bursts(&mut world)
            .into_iter()
            .find(|(.., burst)| burst.texture == particles::PARTICLE_CLOUD)
            .map(|(.., burst)| burst);
        assert_eq!(
            smoke,
            Some(particles::dark_smoke(&figure, &mut Rng::of(1, 2, 3)))
        );
    }

    #[test]
    fn a_dark_smoke_veils_its_bearer_where_it_stands() {
        // `0x560CD4` (docs/re/effects.md, "The generic system's flashes"): the variant 9 at the
        // figure, puffs of the size 5 and the buoyancy −20 of `PARTICLE_CLOUD01` laid over by
        // their alpha, standing where made.
        let mut world = bare();
        let vampiress = world.spawn(GlobalTransform::from_xyz(7.0, 0.0, 9.0)).id();
        // It wants the dice.
        dark_smoke(&mut world, vampiress);
        assert!(bursts(&mut world).is_empty());
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        dark_smoke(&mut world, vampiress);
        let made = bursts(&mut world);
        assert_eq!(made.len(), 1);
        let (at, over, smoke) = &made[0];
        assert_eq!((*at, *over), (Vec3::new(7.0, 0.0, 9.0), Some(vampiress)));
        assert_eq!(
            *smoke,
            particles::dark_smoke(&[[0.0; 3]], &mut Rng::of(1, 2, 3))
        );
        assert_eq!(smoke.texture, particles::PARTICLE_CLOUD);
        assert_eq!(smoke.blend, particles::Blend::Over);
        let puff = smoke.particles[0];
        assert_eq!((puff.size, puff.buoyancy), (5.0, -20.0));
        // None at a bearer of no place.
        let gone = world.spawn_empty().id();
        dark_smoke(&mut world, gone);
        assert_eq!(bursts(&mut world).len(), 1);
    }
}
