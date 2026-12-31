//! The look of the Daemon's force of hell (63; #1092; docs/re/effects.md, "The force of hell"):
//! two `cParticleSystem_forceofhell` (1173) at its bearer, one a hand, each along the blade that
//! hand holds, between its bones `weapon_fx01` and `weapon_fx02`, for the spell's seconds: a chain
//! of soft orange beads every 2 units along it (`0x40DA80`) and tiny orange sparks raining from
//! random points along its sweep, falling, fading over 0.85 s, riding with the bearer, the beads
//! until its last spark dies; added by their alpha, untinted by the night, drawn at the bearer's
//! place in the order, each quad at its own depth from its root, as the original draws the system
//! after the creature it follows (`fx::Orders::borne_by`, #3458)
//! (`opensacred_rules::particles::ForceOfHell`). Each frame a blade is the item then in its hand,
//! and a hand that holds nothing keeps its points as they were, none before its first item; an
//! item without either bone takes its root for it (`0x5A9FC4`, `0x5B6840`, #3168). At the top
//! detail each spark
//! draws its trail back along its way (`ForceOfHell::trail`, `0x7C4000`, #3168).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{FORCE_COLOUR, FORCE_LINE, FORCE_TEXTURE, ForceOfHell};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Orders, Quads, empty, particle_material,
    particle_texture,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::spawning::Rng;

/// A blade's bones, its glow line's ends (`+0x72` 15, `+0x74` 16, the handler's case `0x93`).
const BLADE: [&str; 2] = ["weapon_fx01", "weapon_fx02"];

/// An item's bone 0, which stands for a blade's bone that the item lacks (`0x5B6840`).
const ITEM_ROOT: &str = "__Root";

/// A force to show at its bearer for its seconds, made with its spell (`spells`).
#[derive(Component)]
struct Unmade {
    bearer: Entity,
    seconds: f32,
}

/// Starts the force of hell's look at `bearer` for `seconds`, the spell's value 0 at its level
/// (`0x5283E9`, `0x5284B2`: an object a hand, the FX event `0x93`).
pub(crate) fn show(commands: &mut Commands, bearer: Entity, seconds: f32) {
    commands.spawn((Unmade { bearer, seconds }, DespawnOnExit(AppState::InGame)));
}

/// The forces' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x1173))
    }
}

/// The forces' material, `PARTICLE_GLOW01` added by its alpha, made as the first asks; `None`
/// where the texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<Option<Handle<Effect>>>);

/// A blade's force that shows: its bearer, its hand, the item it found there last, its look, that
/// item's blade's bones once found, where the blade lay a frame ago in the frame of the bearer's
/// place, and the meshes of its sparks and its line.
#[derive(Component)]
struct Blade {
    bearer: Entity,
    /// Its hand's half of a weapon set, 0 the left and 1 the right (`npcs::Wielded::half`): the
    /// first object's item `+0x1D4`, the second's `+0x1D8` (`0x5B6840`).
    hand: usize,
    weapon: Option<Entity>,
    look: ForceOfHell,
    bones: Option<[Entity; 2]>,
    last: Option<[[f32; 3]; 2]>,
    meshes: [Handle<Mesh>; 2],
}

/// A force of hell's blades as a save keeps them (#3777): their bearer by its name and each
/// blade's look in the order of its hands, the left's first; a load lays them again on its hands.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedForce {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    looks: Vec<ForceOfHell>,
}

impl bevy::ecs::entity::MapEntities for SavedForce {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The forces of hell in `world` as a save keeps them (#3777), each bearer's blades together.
pub(crate) fn saved(world: &mut World) -> Vec<SavedForce> {
    let mut blades: Vec<&Blade> = world.query::<&Blade>().iter(world).collect();
    blades.sort_by_key(|blade| blade.hand);
    let mut saved: Vec<SavedForce> = Vec::new();
    for blade in blades {
        match saved.iter_mut().find(|kept| kept.bearer == blade.bearer) {
            Some(kept) => kept.looks.push(blade.look.clone()),
            None => saved.push(SavedForce {
                bearer: blade.bearer,
                looks: vec![blade.look.clone()],
            }),
        }
    }
    saved
}

/// Lays a loaded save's forces of hell again (#3777); those of a bearer the load finds not are
/// left out.
pub(crate) fn again(world: &mut World, forces: Vec<SavedForce>) {
    for saved in forces {
        if crate::names::found(Some(saved.bearer)).is_none() {
            continue;
        }
        world.spawn((
            Unmade {
                bearer: saved.bearer,
                seconds: 0.0,
            },
            crate::fx::Resumes(saved.looks),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each new force a look for each hand of its bearer, the left's and the right's (the case
/// 63's two objects, `+0x38` 0 and 1).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        Option<&crate::fx::Resumes<Vec<ForceOfHell>>>,
    )>,
    places: Query<&GlobalTransform>,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, resumed) in &unmade {
        commands.entity(entity).despawn();
        let Ok(at) = places.get(unmade.bearer) else {
            continue;
        };
        let material = looks
            .0
            .get_or_insert_with(|| {
                let image = data
                    .as_deref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, FORCE_TEXTURE));
                if image.is_none() {
                    warn!("hell forces: no texture {FORCE_TEXTURE}; they are not drawn");
                }
                image.map(|image| effects.add(particle_material(image, AlphaMode::Add)))
            })
            .clone();
        let Some(material) = material else {
            continue;
        };
        for hand in 0..2 {
            let parts: [Handle<Mesh>; 2] = std::array::from_fn(|_| meshes.add(empty()));
            let mut blade = commands.spawn((
                Transform::from_translation(at.translation()),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ));
            for mesh in &parts {
                blade.with_child((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    BoneMesh,
                ));
            }
            blade.insert(Blade {
                bearer: unmade.bearer,
                hand,
                weapon: None,
                // A loaded force goes on as it went (#3777).
                look: resumed
                    .and_then(|crate::fx::Resumes(looks)| looks.get(hand).cloned())
                    .unwrap_or_else(|| ForceOfHell::new(unmade.seconds)),
                bones: None,
                last: None,
                meshes: parts,
            });
            debug!("hell forces: {} glows along its hand {hand}", unmade.bearer);
        }
    }
}

/// Runs each blade's force a frame on (`0x7C3F80`) and draws it (`0x7C4000`): at its bearer's
/// place, its blade the item then in its hand (`0x5A9FC4`, `0x5B6840`), its points as they were
/// where the hand holds none, its sparks along its blade's sweep and, within its seconds, its
/// beads along the blade; it goes with its last spark, or with its bearer.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn run(
    mut commands: Commands,
    (time, settings): (Res<Time>, Option<Res<crate::settings::Settings>>),
    mut blades: Query<(Entity, &mut Blade, (&mut Transform, &mut GlobalTransform)), LaidApart>,
    weapons: Query<(Entity, &crate::models::OrderedWith, &crate::npcs::Wielded)>,
    (places, children, bones, worn): (
        Query<&GlobalTransform, (Without<Blade>, Without<BoneMesh>)>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut dice, mut meshes, orders, mut laid): (
        ResMut<Dice>,
        ResMut<Assets<Mesh>>,
        Orders,
        BoneMeshes,
    ),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    // The sparks' trails at the top detail alone (`DETAILLEVEL` 2).
    let trails = crate::settings::detail(settings.as_deref()) == 2;
    for (entity, mut blade, (mut transform, mut global)) in &mut blades {
        let blade = &mut *blade;
        let Ok(origin) = places.get(blade.bearer).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        crate::fx::lay(
            origin,
            (&mut transform, &mut global),
            children.get(entity).ok(),
            &mut laid,
        );
        let held = weapons
            .iter()
            .find(|(_, with, wielded)| with.0 == blade.bearer && wielded.half() == blade.hand)
            .map(|(weapon, ..)| weapon);
        if held != blade.weapon {
            blade.weapon = held;
            blade.bones = None;
        }
        if let Some(weapon) = blade.weapon
            && blade.bones.is_none()
        {
            // A bone the item lacks, its bone 0 (`0x5B6840`).
            let [first, second] = BLADE.map(|bone| {
                crate::making::bone_entity(weapon, &[bone, ITEM_ROOT], &children, (&bones, &worn))
            });
            blade.bones = first.zip(second).map(|(a, b)| [a, b]);
        }
        let points = blade
            .bones
            .and_then(|[a, b]| {
                let (a, b) = (places.get(a).ok()?, places.get(b).ok()?);
                Some([
                    models(a.translation() - origin),
                    models(b.translation() - origin),
                ])
            })
            .or(blade.last);
        blade.look.update(dt, points, &mut dice.0);
        blade.last = points;
        if blade.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let whole = (Vec2::ZERO, 1.0);
        let mut sparks = Quads::default();
        for spark in &blade.look.system.particles {
            let colour = ForceOfHell::colour(spark.life);
            sparks.push(world(spark.place), spark.size * s, 0.0, whole, colour);
            if trails {
                for (place, half) in ForceOfHell::trail(spark) {
                    sparks.push(world(place), half * s, 0.0, whole, colour);
                }
            }
        }
        let mut line = Quads::default();
        if let Some([a, b]) = points {
            let [r, g, bl] = FORCE_COLOUR;
            for bead in FORCE_LINE.points(a, b) {
                line.push(
                    world(bead),
                    ForceOfHell::bead_half(&mut dice.0) * s,
                    0.0,
                    whole,
                    [r, g, bl, 1.0],
                );
            }
        }
        let order = orders.borne_by(blade.bearer);
        for (handle, mut quads) in blade.meshes.iter().zip([sparks, line]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.in_order(order, origin);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The force of hell's looks.
pub struct HellForcesPlugin;

impl Plugin for HellForcesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                make.in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::mesh::VertexAttributeValues;
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// An app that makes and runs the forces at frames of a twentieth of a second, their material
    /// made already.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .insert_resource(Looks(Some(Some(Handle::default()))))
            .init_resource::<Dice>()
            .add_systems(Update, (make, run).chain());
        app
    }

    /// A weapon that `bearer` holds in the hand of the slot `slot`, of the bones `bones` each at
    /// its place.
    fn weapon(app: &mut App, bearer: Entity, slot: u8, bones: &[(&'static str, Vec3)]) -> Entity {
        let weapon = app
            .world_mut()
            .spawn((
                crate::npcs::Wielded::in_slot(slot),
                crate::models::OrderedWith(bearer),
                GlobalTransform::default(),
            ))
            .id();
        for &(name, at) in bones {
            app.world_mut().spawn((
                Name::new(name),
                GlobalTransform::from_translation(at),
                ChildOf(weapon),
            ));
        }
        weapon
    }

    /// The quads of the mesh `mesh`: each its centre in the world and its first vertex's colour,
    /// the one quad of no size that an empty mesh holds left out.
    fn quads(app: &App, mesh: &Handle<Mesh>) -> Vec<(Vec3, [f32; 4])> {
        let mesh = app.world().resource::<Assets<Mesh>>().get(mesh).unwrap();
        let (
            Some(VertexAttributeValues::Float32x3(positions)),
            Some(VertexAttributeValues::Float32x4(colours)),
        ) = (
            mesh.attribute(Mesh::ATTRIBUTE_POSITION),
            mesh.attribute(Mesh::ATTRIBUTE_COLOR),
        )
        else {
            panic!("a mesh of no quads");
        };
        positions
            .chunks(4)
            .zip(colours.chunks(4))
            .filter(|(corners, _)| corners.iter().any(|corner| corner != &corners[0]))
            .map(|(corners, colours)| {
                let centre = corners.iter().map(|&p| Vec3::from_array(p)).sum::<Vec3>() / 4.0;
                (centre, colours[0])
            })
            .collect()
    }

    /// The distance of `point` from the segment from `a` to `b`.
    fn off_segment(point: Vec3, (a, b): (Vec3, Vec3)) -> f32 {
        let along = (b - a).length_squared();
        let share = if along > 0.0 {
            ((point - a).dot(b - a) / along).clamp(0.0, 1.0)
        } else {
            0.0
        };
        point.distance(a + (b - a) * share)
    }

    /// How many beads a glow line of `length` units lays: `max(1, ⌊0.5·length⌋)` (`0x40DA80`).
    fn beads(length: f32) -> usize {
        let mut count = 1;
        while f32::from(u16::try_from(count + 1).unwrap()) <= 0.5 * length {
            count += 1;
        }
        count
    }

    /// What a force along a blade that a Daemon at `at` holds shows after three frames, its item
    /// of the bones `bones`: its place, its blade's points in the models' frame about her place,
    /// its line's beads, each its centre in the world and its colour, and its sparks' places in
    /// that frame.
    type Shown = (
        Vec3,
        Option<[[f32; 3]; 2]>,
        Vec<(Vec3, [f32; 4])>,
        Vec<[f32; 3]>,
    );

    fn shown(at: Vec3, bones: &[(&'static str, Vec3)]) -> Shown {
        let mut app = app();
        let daemon = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at))
            .id();
        weapon(&mut app, daemon, 13, bones);
        show(&mut app.world_mut().commands(), daemon, 30.0);
        app.world_mut().flush();
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let (blade, place) = world
            .query::<(&Blade, &Transform)>()
            .iter(world)
            .find(|(blade, _)| blade.hand == 1)
            .unwrap();
        let sparks = blade
            .look
            .system
            .particles
            .iter()
            .map(|p| p.place)
            .collect();
        let (last, line, place) = (blade.last, blade.meshes[1].clone(), place.translation);
        let beads = quads(&app, &line)
            .into_iter()
            .map(|(centre, colour)| (place + centre, colour))
            .collect();
        (place, last, beads, sparks)
    }

    /// A Daemon's place and the places of an item's bones that she holds: its root, its blade's
    /// two.
    fn bones() -> (Vec3, [Vec3; 3]) {
        let at = Vec3::new(500.0, 10.0, 300.0);
        let s = iso::MODEL_SCALE;
        (
            at,
            [
                at + Vec3::new(20.0, 30.0, 0.0) * s,
                at + Vec3::new(0.0, 60.0, 50.0) * s,
                at + Vec3::new(30.0, 100.0, 10.0) * s,
            ],
        )
    }

    #[test]
    fn a_force_of_hell_makes_a_blade_a_hand_on_the_item_held_there() {
        // The case 63's two objects 1173 (`0x5283E9`, `0x5284B2`; docs/re/effects.md, "The force
        // of hell"), one a hand, each on the item that hand holds, none for a hand that holds
        // nothing; none for a bearer gone.
        let mut app = app();
        let daemon = app.world_mut().spawn(GlobalTransform::default()).id();
        let other = app.world_mut().spawn(GlobalTransform::default()).id();
        let bare = app.world_mut().spawn(GlobalTransform::default()).id();
        let gone = app.world_mut().spawn_empty().id();
        let left = weapon(&mut app, daemon, 12, &[]);
        let right = weapon(&mut app, daemon, 13, &[]);
        weapon(&mut app, other, 13, &[]);
        weapon(&mut app, gone, 13, &[]);
        for bearer in [daemon, bare, gone] {
            show(&mut app.world_mut().commands(), bearer, 30.0);
        }
        app.world_mut().flush();
        app.update();
        let world = app.world_mut();
        let mut blades: Vec<(Entity, usize, Option<Entity>)> = world
            .query::<&Blade>()
            .iter(world)
            .map(|blade| (blade.bearer, blade.hand, blade.weapon))
            .collect();
        blades.sort();
        let mut held = vec![
            (daemon, 0, Some(left)),
            (daemon, 1, Some(right)),
            (bare, 0, None),
            (bare, 1, None),
        ];
        held.sort();
        assert_eq!(blades, held);
        assert_eq!(world.query::<&Unmade>().iter(world).count(), 0);
    }

    #[test]
    fn a_force_of_hell_runs_between_its_items_blade_bones_and_rains_its_sparks_from_it() {
        // `0x5A9FC4`, `0x5B6840` (docs/re/effects.md, "The force of hell"): the points of its
        // item's bones `weapon_fx01` and `weapon_fx02` in the frame of its bearer's place, where
        // it stands; its glow line a bead every 2 units from its point 0 to its point 1
        // (`0x40DA80`), opaque in its colour; its sparks from random points along the blade.
        let (at, [root, hilt, tip]) = bones();
        let (place, last, beads, sparks) =
            shown(at, &[(ITEM_ROOT, root), (BLADE[0], hilt), (BLADE[1], tip)]);
        let models = |point: Vec3| crate::bolt_looks::models(point - at);
        assert_eq!(place, at);
        assert_eq!(last, Some([models(hilt), models(tip)]));
        assert_eq!(
            beads.len(),
            self::beads((tip - hilt).length() / iso::MODEL_SCALE)
        );
        let [r, g, b] = FORCE_COLOUR;
        for (centre, colour) in beads {
            assert!(off_segment(centre, (hilt, tip)) < 1e-3, "{centre}");
            assert_eq!(colour, [r, g, b, 1.0]);
        }
        // Born on the blade within the last tenth of a second, at most 20 units a second off it
        // along each axis and falling at 60 ± 10.
        assert!(!sparks.is_empty());
        let blade = (
            Vec3::from_array(models(hilt)),
            Vec3::from_array(models(tip)),
        );
        for spark in sparks {
            assert!(
                off_segment(Vec3::from_array(spark), blade) < 5.0,
                "{spark:?}"
            );
        }
    }

    #[test]
    fn a_force_of_hell_runs_along_the_item_then_in_its_hand_and_as_it_was_in_an_empty_one() {
        // `0x5A9FC4`, `0x5B6840` (docs/re/effects.md, "The force of hell"): each frame its points
        // from the item in its hand, another taken up the new one's; none held, as they were.
        let (at, [root, hilt, tip]) = bones();
        let models = |point: Vec3| crate::bolt_looks::models(point - at);
        let mut app = app();
        let daemon = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at))
            .id();
        let first = weapon(
            &mut app,
            daemon,
            13,
            &[(ITEM_ROOT, root), (BLADE[0], hilt), (BLADE[1], tip)],
        );
        show(&mut app.world_mut().commands(), daemon, 30.0);
        app.world_mut().flush();
        app.update();
        let right = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<&Blade>()
                .iter(world)
                .find(|blade| blade.hand == 1)
                .map(|blade| (blade.weapon, blade.last))
                .unwrap()
        };
        assert_eq!(
            right(&mut app),
            (Some(first), Some([models(hilt), models(tip)]))
        );
        app.world_mut().entity_mut(first).despawn();
        let second = weapon(
            &mut app,
            daemon,
            13,
            &[(ITEM_ROOT, root), (BLADE[0], root), (BLADE[1], hilt)],
        );
        app.update();
        assert_eq!(
            right(&mut app),
            (Some(second), Some([models(root), models(hilt)]))
        );
        app.world_mut().entity_mut(second).despawn();
        app.update();
        assert_eq!(right(&mut app), (None, Some([models(root), models(hilt)])));
    }

    #[test]
    fn a_force_of_hell_takes_its_items_root_for_a_blade_bone_it_lacks() {
        // `0x5B6840` (docs/re/effects.md, "The force of hell"): a bone missing, the item's bone
        // 0; an item of none, no points, so neither a line nor a spark.
        let (at, [root, hilt, tip]) = bones();
        let models = |point: Vec3| crate::bolt_looks::models(point - at);
        for (bones, ends) in [
            (vec![(ITEM_ROOT, root), (BLADE[0], hilt)], (hilt, root)),
            (vec![(ITEM_ROOT, root), (BLADE[1], tip)], (root, tip)),
            (vec![(ITEM_ROOT, root)], (root, root)),
        ] {
            let (_, last, beads, _) = shown(at, &bones);
            assert_eq!(last, Some([models(ends.0), models(ends.1)]), "{bones:?}");
            let length = (ends.1 - ends.0).length() / iso::MODEL_SCALE;
            assert_eq!(beads.len(), self::beads(length));
            assert!(
                beads
                    .iter()
                    .all(|&(centre, _)| off_segment(centre, ends) < 1e-3)
            );
        }
        let (_, last, beads, sparks) = shown(at, &[]);
        assert_eq!(last, None);
        assert!(beads.is_empty() && sparks.is_empty());
    }

    #[test]
    fn a_force_of_hell_rides_with_its_bearer_ends_with_its_last_spark_and_goes_with_him() {
        // `0x7C3F80` (docs/re/effects.md, "The force of hell"): sparks of 0.85 s for its seconds,
        // then it dies with its last; it follows its bearer, and goes with him.
        let (at, [root, hilt, tip]) = bones();
        let mut app = app();
        let daemon = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at))
            .id();
        let gone = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at))
            .id();
        let bones = [(ITEM_ROOT, root), (BLADE[0], hilt), (BLADE[1], tip)];
        weapon(&mut app, daemon, 13, &bones);
        weapon(&mut app, gone, 13, &bones);
        show(&mut app.world_mut().commands(), daemon, 0.2);
        show(&mut app.world_mut().commands(), gone, 30.0);
        app.world_mut().flush();
        app.update();
        app.world_mut().despawn(gone);
        let mut last = 0.0;
        loop {
            let walked = at + Vec3::X * app.world().resource::<Time>().elapsed_secs();
            app.world_mut()
                .entity_mut(daemon)
                .insert(GlobalTransform::from_translation(walked));
            app.update();
            let world = app.world_mut();
            let blades: Vec<(Entity, Vec3)> = world
                .query::<(&Blade, &Transform)>()
                .iter(world)
                .map(|(blade, place)| (blade.bearer, place.translation))
                .collect();
            if blades.is_empty() {
                break;
            }
            assert!(blades.iter().all(|&blade| blade == (daemon, walked)));
            last = app.world().resource::<Time>().elapsed_secs();
            assert!(last < 3.0);
        }
        assert!((0.9..1.15).contains(&last), "{last}");
    }

    #[test]
    fn a_force_of_hell_saved_lays_its_bearers_blades_again_on_his_items() {
        // Docs/re/effects.md, "Each frame", "Through a save": its looks kept, the bearer's
        // together; one of a bearer the load found not is left out.
        let mut world = World::new();
        let daemon = world.spawn_empty().id();
        let other = world.spawn_empty().id();
        let looks = [5.0, 7.0, 9.0].map(ForceOfHell::new);
        for (bearer, hand, look) in [
            (daemon, 1, &looks[0]),
            (other, 0, &looks[1]),
            (daemon, 0, &looks[2]),
        ] {
            world.spawn(Blade {
                bearer,
                hand,
                weapon: None,
                look: look.clone(),
                bones: None,
                last: None,
                meshes: [Handle::default(), Handle::default()],
            });
        }
        let kept = saved(&mut world);
        let mut grouped: Vec<(Entity, usize)> = kept
            .iter()
            .map(|force| (force.bearer, force.looks.len()))
            .collect();
        grouped.sort();
        let mut expected = vec![(daemon, 2), (other, 1)];
        expected.sort();
        assert_eq!(grouped, expected);
        // The left hand's first.
        let ours = kept
            .iter()
            .find(|force| force.bearer == daemon)
            .unwrap()
            .looks
            .clone();
        assert_eq!(ours, [looks[2].clone(), looks[0].clone()]);
        let mut app = app();
        let bearer = app.world_mut().spawn(GlobalTransform::default()).id();
        again(
            app.world_mut(),
            vec![
                SavedForce {
                    bearer,
                    looks: ours.clone(),
                },
                SavedForce {
                    bearer: Entity::PLACEHOLDER,
                    looks: vec![looks[1].clone()],
                },
            ],
        );
        app.world_mut().run_system_once(make).unwrap();
        let world = app.world_mut();
        let mut laid: Vec<(Entity, usize, ForceOfHell)> = world
            .query::<&Blade>()
            .iter(world)
            .map(|blade| (blade.bearer, blade.hand, blade.look.clone()))
            .collect();
        laid.sort_by_key(|&(_, hand, _)| hand);
        assert_eq!(
            laid,
            [(bearer, 0, ours[0].clone()), (bearer, 1, ours[1].clone())]
        );
    }
}
