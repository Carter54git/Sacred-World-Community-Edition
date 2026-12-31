//! The teleport's sights (774 `FX_TELEPORT_OUT`, 775 `FX_TELEPORT_IN`, #1092; docs/re/effects.md,
//! "The teleport"): as the Mage's teleport acts, or a creature's that a script's `Attack` orders
//! (`script_attacks`, #1831), a ring of blue sparks about his feet and another at the arrival,
//! each opening, rising into a cylinder, holding, then sinking and closing; as the departure's
//! hold ends it puts him at the arrival ([`Arrives`], which `spells`' `Teleporting` and
//! `script_attacks`' `Phase` take, #4079) and stays where he was, its rides on him over, and the
//! arrival's rides on him from then (`0x771410`, `opensacred_rules::particles::TeleportSight`).
//! Each lights the night by 170; none is tinted by it.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{
    TELEPORT_CORNERS, TELEPORT_LIGHT, TELEPORT_TEXTURE, TeleportSight,
};

use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Quads, empty, particle_material, particle_texture,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::spawning::Rng;

/// The departure's sight's hold over: its caster is put at the arrival now (`0x52F206`, the
/// event 8 that the departure sends him, #4079).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arrives(pub(crate) Entity);

/// How long past its time a teleport waits for its departure's sight before it puts its caster at
/// the arrival all the same, should the sight be gone.
pub(crate) const LATE: f32 = 1.0;

/// A sight to make at its entity's place ([`make`]): its caster, whether it is the departure's,
/// and the cast's rate.
#[derive(Component)]
struct Unmade {
    caster: Entity,
    departure: bool,
    rate: f32,
}

/// A sight that shows: its caster, whether it rides on him now, its look and its mesh.
#[derive(Component)]
struct Shown {
    caster: Entity,
    rides: bool,
    departure: bool,
    look: TeleportSight,
    mesh: Handle<Mesh>,
}

/// A teleport's sight as a save keeps it (#3778): its caster by its name, whether at the
/// departure, its place and its look.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedTeleport")]
pub struct SavedLook {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    departure: bool,
    at: Vec3,
    look: TeleportSight,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.caster = mapper.get_mapped(self.caster);
    }
}

/// The looks in `world` as a save keeps them (#3778).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<(&Shown, &Transform)>();
    shown
        .iter(world)
        .map(|(shown, at)| SavedLook {
            caster: shown.caster,
            departure: shown.departure,
            at: at.translation,
            look: shown.look.clone(),
        })
        .collect()
}

/// Makes a loaded save's looks again (#3778), each going on as it went; one of a creature the
/// load finds not is left out.
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        if crate::names::found(Some(saved.caster)).is_none() {
            continue;
        }
        world.spawn((
            Unmade {
                caster: saved.caster,
                departure: saved.departure,
                rate: 1.0,
            },
            // At its place and lit, as its making gives it (#3822).
            crate::daynight::Light(TELEPORT_LIGHT),
            Transform::from_translation(saved.at),
            Visibility::default(),
            crate::fx::Resumes(saved.look),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The sparks' material, made as first asked; none where its texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<Option<Handle<Effect>>>);

/// The sights' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x774))
    }
}

/// Starts the teleport's two sights: at `caster`'s feet `from` and at the arrival `to`, at the
/// cast's rate (`0x522B28`, `0x522C00`).
pub(crate) fn spawn(commands: &mut Commands, caster: Entity, (from, to): (Vec3, Vec3), rate: f32) {
    for (at, departure) in [(from, true), (to, false)] {
        commands.spawn((
            Unmade {
                caster,
                departure,
                rate,
            },
            crate::daynight::Light(TELEPORT_LIGHT),
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each new sight its sparks, its mesh and its material (`0x771370`, `0x771E20`).
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<TeleportSight>>)>,
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, resumed) in &unmade {
        let material = looks
            .0
            .get_or_insert_with(|| {
                let image = data
                    .as_ref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, TELEPORT_TEXTURE));
                if image.is_none() {
                    warn!("teleports: no texture {TELEPORT_TEXTURE}; the teleports are not drawn");
                }
                image.map(|image| effects.add(particle_material(image, AlphaMode::Add)))
            })
            .clone();
        let mesh = meshes.add(empty());
        let look = resumed.map_or_else(
            || TeleportSight::new(unmade.rate, &mut dice.0),
            |crate::fx::Resumes(look)| look.clone(),
        );
        let mut shown = commands.entity(entity);
        shown
            .remove::<(Unmade, crate::fx::Resumes<TeleportSight>)>()
            .insert(Shown {
                caster: unmade.caster,
                // The departure's on him until its hold ends, the arrival's from then, a loaded
                // one by its stage (#4079).
                rides: unmade.departure != look.arrived(),
                departure: unmade.departure,
                look,
                mesh: mesh.clone(),
            });
        if let Some(material) = material {
            shown.with_child((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
                BoneMesh,
            ));
        }
    }
}

/// Advances each sight a frame on (`0x771410`): as the departure's hold ends its caster is put at
/// the arrival ([`Arrives`]) and it stays where he was, and the arrival's rides on him from then;
/// it goes once it is closed.
fn step(
    mut commands: Commands,
    time: Res<Time>,
    mut sights: Query<(Entity, &mut Shown, &mut Transform)>,
    places: Query<(Option<&Transform>, Option<&GlobalTransform>), Without<Shown>>,
    (mut dice, mut arrives): (ResMut<Dice>, MessageWriter<Arrives>),
) {
    let dt = time.delta_secs();
    for (entity, mut shown, mut transform) in &mut sights {
        let shown = &mut *shown;
        if shown.look.update(dt, 0.0, &mut dice.0) {
            if shown.rides
                && shown.departure
                && let Ok((at, global)) = places.get(shown.caster)
                && let Some(place) = at
                    .map(|at| at.translation)
                    .or_else(|| global.map(GlobalTransform::translation))
            {
                transform.translation = place;
            }
            shown.rides = !shown.departure;
            if shown.departure {
                arrives.write(Arrives(shown.caster));
            }
        }
        if shown.look.done() {
            commands.entity(entity).despawn();
        }
    }
}

/// Lays each sight's sparks (`0x771C10`) after transform propagation: on its caster's feet while
/// it rides (`fx::lay`, `fx::Orders::borne_by`), else at its own place (`fx::Orders::at`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn run(
    mut sights: Query<
        (
            &Shown,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        LaidApart,
    >,
    places: Query<&GlobalTransform, (Without<Shown>, Without<BoneMesh>)>,
    (mut meshes, mut dice, orders, mut laid): (
        ResMut<Assets<Mesh>>,
        ResMut<Dice>,
        crate::fx::Orders,
        BoneMeshes,
    ),
) {
    for (shown, (mut transform, mut global), parts) in &mut sights {
        if shown.rides
            && let Ok(at) = places.get(shown.caster)
        {
            crate::fx::lay(
                at.translation(),
                (&mut transform, &mut global),
                parts,
                &mut laid,
            );
        }
        let mut quads = Quads::default();
        for (at, half, turn) in shown.look.sparks(&mut dice.0) {
            quads.push_facing_turned(world(at), half * iso::MODEL_SCALE, turn, TELEPORT_CORNERS);
        }
        if let Some(mut mesh) = meshes.get_mut(&shown.mesh) {
            // At its caster's place while it rides on him, each quad at its own depth from his
            // root, as the original draws the system after the creature it follows (#3458), else
            // at its place (#2188).
            let order = if shown.rides {
                orders.borne_by(shown.caster)
            } else {
                orders.at(transform.translation)
            };
            quads.in_order(order, transform.translation);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The teleport's sights.
pub struct TeleportsPlugin;

impl Plugin for TeleportsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_message::<Arrives>()
            .add_systems(
                Update,
                (make, step)
                    .chain()
                    .in_set(Playing)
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

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// The casters the sights put at their arrivals, in turn.
    #[derive(Resource, Default)]
    struct Jumps(Vec<Entity>);

    fn collect(mut arrives: MessageReader<Arrives>, mut jumps: ResMut<Jumps>) {
        jumps
            .0
            .extend(arrives.read().map(|&Arrives(caster)| caster));
    }

    /// An app that makes and runs the sights at frames of `frame` seconds, of no texture.
    fn app(frame: f32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                frame,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .init_resource::<Looks>()
            .init_resource::<Dice>()
            .init_resource::<Jumps>()
            .add_message::<Arrives>()
            .add_systems(Update, (make, step, collect).chain())
            .add_systems(PostUpdate, run);
        app
    }

    /// The departure's sight, or the arrival's: whether it rides on its caster, and its place.
    fn sight(app: &mut App, departure: bool) -> Option<(bool, Vec3)> {
        let world = app.world_mut();
        world
            .query::<(&Shown, &Transform)>()
            .iter(world)
            .find(|(shown, _)| shown.departure == departure)
            .map(|(shown, at)| (shown.rides, at.translation))
    }

    #[test]
    fn a_teleport_lights_a_sight_at_the_casters_feet_and_one_at_the_arrival() {
        // The spell 1's executor (`0x522742`; docs/re/effects.md, "The teleport"):
        // 774 at the caster, 775 at the arrival, both of the cast's rate, each lighting by 170.
        let mut world = World::new();
        let caster = world.spawn_empty().id();
        let (from, to) = (Vec3::new(1.0, 0.0, 2.0), Vec3::new(300.0, 4.0, 400.0));
        spawn(&mut world.commands(), caster, (from, to), 1.2);
        world.flush();
        let mut made: Vec<(Entity, bool, f32, Vec3, f32)> = world
            .query::<(&Unmade, &Transform, &crate::daynight::Light)>()
            .iter(&world)
            .map(|(sight, at, light)| {
                (
                    sight.caster,
                    sight.departure,
                    sight.rate,
                    at.translation,
                    light.0,
                )
            })
            .collect();
        made.sort_by_key(|&(_, departure, ..)| !departure);
        assert_eq!(
            made,
            [
                (caster, true, 1.2, from, TELEPORT_LIGHT),
                (caster, false, 1.2, to, TELEPORT_LIGHT),
            ]
        );
    }

    #[test]
    fn a_teleports_departure_rides_him_to_its_hold_then_stays_as_he_is_put_at_the_arrival() {
        // `0x771410` (docs/re/effects.md, "The teleport", "The jump and the two pillars"): at the
        // Mage's rate of 1.2 the departure's puts him at the arrival `3.35/s` s after the act,
        // once, and from then stands where he was, the arrival's riding on him; both end at
        // `6.69/s` s.
        let rate = 1.2;
        let mut app = app(0.01);
        let (from, to) = (Vec3::new(10.0, 0.0, 20.0), Vec3::new(400.0, 5.0, 300.0));
        let caster = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(from))
            .id();
        spawn(&mut app.world_mut().commands(), caster, (from, to), rate);
        app.world_mut().flush();
        let elapsed = |app: &App| app.world().resource::<Time>().elapsed_secs();
        let mut walked = from;
        loop {
            walked += Vec3::X;
            app.world_mut()
                .entity_mut(caster)
                .insert(GlobalTransform::from_translation(walked));
            app.update();
            if !app.world().resource::<Jumps>().0.is_empty() {
                break;
            }
            assert_eq!(sight(&mut app, true), Some((true, walked)));
            assert_eq!(sight(&mut app, false), Some((false, to)));
            assert!(elapsed(&app) < 5.0);
        }
        let jumped = elapsed(&app);
        assert!((jumped - 3.35 / rate).abs() < 0.05, "{jumped}");
        let left = walked;
        walked = to;
        while sight(&mut app, true).is_some() || sight(&mut app, false).is_some() {
            walked += Vec3::Z;
            app.world_mut()
                .entity_mut(caster)
                .insert(GlobalTransform::from_translation(walked));
            app.update();
            if let Some(departure) = sight(&mut app, true) {
                assert_eq!(departure, (false, left));
            }
            if let Some(arrival) = sight(&mut app, false) {
                assert_eq!(arrival, (true, walked));
            }
            assert!(elapsed(&app) < 10.0);
        }
        let gone = elapsed(&app);
        assert!((gone - 6.69 / rate).abs() < 0.1, "{gone}");
        assert_eq!(app.world().resource::<Jumps>().0, [caster]);
    }

    #[test]
    fn a_loaded_teleports_sight_rides_on_its_caster_by_its_stage() {
        // `0x771410` (docs/re/effects.md, "The teleport"): the departure's rides on him until its
        // hold ends, the arrival's from then; one of a caster the load found not is left out.
        let mut dice = crate::seed::dice(3);
        let fresh = TeleportSight::new(1.0, &mut dice);
        let mut past = fresh.clone();
        while !past.update(0.05, 0.0, &mut dice) {}
        let mut app = app(0.01);
        let caster = app
            .world_mut()
            .spawn(GlobalTransform::from_xyz(5.0, 0.0, 5.0))
            .id();
        let kept = |caster, departure, look: &TeleportSight| SavedLook {
            caster,
            departure,
            at: Vec3::ZERO,
            look: look.clone(),
        };
        again(
            app.world_mut(),
            vec![
                kept(caster, true, &fresh),
                kept(caster, false, &fresh),
                kept(caster, true, &past),
                kept(caster, false, &past),
                kept(Entity::PLACEHOLDER, true, &fresh),
            ],
        );
        app.update();
        let world = app.world_mut();
        let mut rides: Vec<(bool, bool, bool)> = world
            .query::<&Shown>()
            .iter(world)
            .map(|shown| (shown.departure, shown.look.arrived(), shown.rides))
            .collect();
        rides.sort_unstable();
        assert_eq!(
            rides,
            [
                (false, false, false),
                (false, true, true),
                (true, false, true),
                (true, true, false),
            ]
        );
    }

    #[test]
    fn a_teleports_sight_comes_back_at_its_place_lit() {
        let mut world = World::new();
        let caster = world.spawn_empty().id();
        let look = TeleportSight::new(1.0, &mut crate::seed::dice(1));
        world.spawn((
            Shown {
                caster,
                rides: false,
                departure: true,
                look: look.clone(),
                mesh: Handle::default(),
            },
            Transform::from_xyz(7.0, 1.0, 3.0),
        ));
        let kept = saved(&mut world);
        let text = crate::saves::text_of(&kept).unwrap();
        let kept: Vec<SavedLook> = ron::from_str(&text).unwrap();
        let mut loaded = World::new();
        again(&mut loaded, kept);
        let made: Vec<(Vec3, f32, bool)> = loaded
            .query::<(
                &Transform,
                &crate::daynight::Light,
                Has<Visibility>,
                &Unmade,
            )>()
            .iter(&loaded)
            .map(|(at, light, shows, _)| (at.translation, light.0, shows))
            .collect();
        assert_eq!(made, [(Vec3::new(7.0, 1.0, 3.0), TELEPORT_LIGHT, true)]);
    }
}
