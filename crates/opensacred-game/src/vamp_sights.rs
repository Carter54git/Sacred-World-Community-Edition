//! The Vampiress's domination's ring and her raising's pentagram (#1092; docs/re/effects.md, "The
//! Vampiress's domination and raising"): the domination (1024, 1025) shows
//! `cParticleSystem_beherrschung` (857) about the dominated creature's neck, a band of runes of its
//! size's radius laid over in white, their red glow added twice, brightest in a band of twelve
//! columns that sweeps round with a red glow and a red light at its head; the raising (1034)
//! `cParticleSystem_liveundead` (866) under the rising dead, a pentagram and a ring of runes flat
//! on the ground, laid over and glowing red, turning against each other. Both untinted by the
//! night and drawn at their creature's place in the order, each quad at its own depth from its
//! root, as the original draws the system after the creature it follows (`fx::Orders::borne_by`,
//! #3458) (`opensacred_rules::particles::{Domination, Raising}`). A raising sounds
//! [`RAISE_SOUND`] as it starts, whoever raises.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{
    DOMINATION_GLOW, DOMINATION_GLOW_HALF, DOMINATION_HALF_HEIGHT, DOMINATION_LIGHT,
    DOMINATION_SEGMENTS, DOMINATION_TEXTURES, Domination, RAISING_HALVES, RAISING_TEXTURES,
    Raising,
};

use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, InOrder, LaidApart, Orders, Quads, empty, particle_material,
    particle_texture, repeated_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;

/// The bone the domination's ring stands at, else the root (`0x5A4D63`: the bone 3).
const NECK: [&str; 1] = [crate::making::NECK];

/// A sight to make about its creature ([`make`]).
#[derive(Component)]
enum Unmade {
    Domination { target: Entity, seconds: f32 },
    Raising { target: Entity, place: Vec3 },
}

/// A domination's ring that shows: its creature, its look, its meshes (the runes', their glow's
/// and the head's glow's) and its light.
#[derive(Component)]
struct Ring {
    target: Entity,
    look: Domination,
    parts: [Handle<Mesh>; 3],
    light: Entity,
}

/// A raising's pentagram that shows: its creature, its look, its place, its depth in the order
/// (its creature's while that is there, else its place's), and its meshes (the
/// pentagram's, the ring's, and their glows').
#[derive(Component)]
struct Pentagram {
    target: Entity,
    look: Raising,
    place: Vec3,
    order: Option<InOrder>,
    parts: [Handle<Mesh>; 4],
}

/// A domination's ring or a raising's pentagram as a save keeps it (#3809, the epic #3753): its
/// creature by its name, its look and the pentagram's place; a load makes it again there, going
/// on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedVampSight")]
pub enum SavedLook {
    Domination {
        #[serde(with = "crate::names::required")]
        target: Entity,
        look: Domination,
    },
    Raising {
        #[serde(with = "crate::names::required")]
        target: Entity,
        look: Raising,
        place: Vec3,
    },
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        match self {
            Self::Domination { target, .. } | Self::Raising { target, .. } => {
                *target = mapper.get_mapped(*target);
            }
        }
    }
}

/// The rings and the pentagrams in `world` as a save keeps them (#3809).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut rings = world.query::<&Ring>();
    let mut saved: Vec<SavedLook> = rings
        .iter(world)
        .map(|ring| SavedLook::Domination {
            target: ring.target,
            look: ring.look,
        })
        .collect();
    let mut pentagrams = world.query::<&Pentagram>();
    saved.extend(pentagrams.iter(world).map(|pentagram| SavedLook::Raising {
        target: pentagram.target,
        look: pentagram.look,
        place: pentagram.place,
    }));
    saved
}

/// Makes a loaded save's rings and pentagrams again (#3809): a ring whose creature the load finds
/// not is left out, a pentagram stays at its place.
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        match saved {
            SavedLook::Domination { target, look } => {
                if crate::names::found(Some(target)).is_none() {
                    continue;
                }
                world.spawn((
                    Unmade::Domination {
                        target,
                        seconds: 0.0,
                    },
                    crate::fx::Resumes(look),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            SavedLook::Raising {
                target,
                look,
                place,
            } => {
                world.spawn((
                    Unmade::Raising { target, place },
                    crate::fx::Resumes(look),
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
    }
}

/// The sights' materials, made as first asked, none where a texture is missing: the ring's runes
/// laid over by their alpha, their glow and the head's glow added whole; the raising's pentagram
/// and ring laid over, their glows added whole.
#[derive(Resource, Default)]
struct Looks(Option<Materials>);

/// [`Looks`]' materials.
struct Materials {
    ring: [Option<Handle<Effect>>; 3],
    raising: [Option<Handle<Effect>>; 4],
}

/// Starts the domination's ring about `target` for its `seconds` (`0x5124CE`, the event `0x51`).
pub(crate) fn dominate(commands: &mut Commands, target: Entity, seconds: f32) {
    commands.spawn((
        Unmade::Domination { target, seconds },
        DespawnOnExit(AppState::InGame),
    ));
}

/// The raising's object's sound as it starts, at its place (866, `0x79E5D0`): `VAMP_PENTA`.
const RAISE_SOUND: u32 = 2082;

/// Starts the raising's pentagram under `target`, a corpse lying at `place` (`0x51127E`, the event
/// `0x5A`): the corpse itself rises (`followers::raise`), and the pentagram follows it at its root
/// while it is there, else stays at its last place, before a creature standing on it.
pub(crate) fn raise(commands: &mut Commands, target: Entity, place: Vec3) {
    commands.spawn((
        Unmade::Raising { target, place },
        DespawnOnExit(AppState::InGame),
    ));
}

/// Gives each new sight its look at its creature, its meshes and its materials (`0x79D480`,
/// `0x79DBF0`; `0x79E180`, `0x79E5D0`), the ring its light, and a raising its sound
/// ([`RAISE_SOUND`]) unless a load resumes it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        Option<&crate::fx::Resumes<Domination>>,
        Option<&crate::fx::Resumes<Raising>>,
    )>,
    (places, sizes): (Query<&GlobalTransform>, Query<&crate::arrows::Size>),
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes, mut points): (
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
        MessageWriter<crate::sfx::PlayAt>,
    ),
) {
    for (entity, unmade, ring, raising) in &unmade {
        let at = match *unmade {
            Unmade::Domination { target, .. } => {
                places.get(target).map(GlobalTransform::translation)
            }
            Unmade::Raising { target, place } => Ok(places
                .get(target)
                .map_or(place, GlobalTransform::translation)),
        };
        let Ok(at) = at else {
            commands.entity(entity).despawn();
            continue;
        };
        let materials = looks.0.get_or_insert_with(|| {
            let mut material = |name: &str, whole: bool, repeated: bool| {
                let image = data.as_ref().and_then(|data| {
                    if repeated {
                        repeated_texture(&data.0.assets, &assets, name)
                    } else {
                        particle_texture(&data.0.assets, &assets, name)
                    }
                });
                if image.is_none() {
                    warn!("vamp sights: no texture {name}; its part is not drawn");
                }
                image.map(|image| {
                    effects.add(if whole {
                        whole_material(image)
                    } else {
                        particle_material(image, AlphaMode::Blend)
                    })
                })
            };
            let [runes, glow, head] = DOMINATION_TEXTURES;
            let [penta, ring, penta_glow, ring_glow] = RAISING_TEXTURES;
            Materials {
                ring: [
                    material(runes, false, true),
                    material(glow, true, true),
                    material(head, true, false),
                ],
                raising: [
                    material(penta, false, false),
                    material(ring, false, false),
                    material(penta_glow, true, false),
                    material(ring_glow, true, false),
                ],
            }
        });
        let chosen: Vec<Option<Handle<Effect>>> = match unmade {
            Unmade::Domination { .. } => materials.ring.to_vec(),
            Unmade::Raising { .. } => materials.raising.to_vec(),
        };
        let parts: Vec<Handle<Mesh>> = chosen.iter().map(|_| meshes.add(empty())).collect();
        let mut made = commands.entity(entity);
        made.remove::<(
            Unmade,
            crate::fx::Resumes<Domination>,
            crate::fx::Resumes<Raising>,
        )>()
        .insert((Transform::from_translation(at), Visibility::default()));
        for (mesh, material) in parts.iter().zip(chosen) {
            if let Some(material) = material {
                made.with_child((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    BoneMesh,
                ));
            }
        }
        match *unmade {
            Unmade::Domination { target, seconds } => {
                let size = sizes.get(target).map_or(50.0, |size| size.0);
                // Its Direct3D light, at the band's head (`0x642B90`, `0x642EF0`).
                let light = commands
                    .spawn((
                        crate::fx_lights::FxLight {
                            colour: DOMINATION_LIGHT,
                            owner: entity,
                            follows: None,
                            offset: Vec3::ZERO,
                            priority: crate::fx_lights::HIGH,
                        },
                        Transform::IDENTITY,
                        Visibility::default(),
                        ChildOf(entity),
                    ))
                    .id();
                commands.entity(entity).insert(Ring {
                    target,
                    // A loaded ring goes on as it went (#3809).
                    look: ring.map_or_else(
                        || Domination::new(seconds, size),
                        |crate::fx::Resumes(look)| *look,
                    ),
                    parts: [parts[0].clone(), parts[1].clone(), parts[2].clone()],
                    light,
                });
            }
            Unmade::Raising { target, .. } => {
                if raising.is_none() {
                    points.write(crate::sfx::PlayAt {
                        sound: crate::sfx::Of::Id(RAISE_SOUND),
                        point: at,
                        rate: (0.5, crate::sfx::Roll::None),
                        factor: 1.0,
                    });
                }
                commands.entity(entity).insert(Pentagram {
                    target,
                    look: raising.map_or_else(Raising::default, |crate::fx::Resumes(look)| *look),
                    place: at,
                    order: None,
                    parts: [
                        parts[0].clone(),
                        parts[1].clone(),
                        parts[2].clone(),
                        parts[3].clone(),
                    ],
                });
            }
        }
    }
}

/// The point of the models' frame `[x, y, z]` turned by `turn` about the upright, which takes the
/// band's point at the angle `a`, `(sin a, cos a)`, to the angle `a + turn`, in world units.
fn turned([x, y, z]: [f32; 3], turn: f32) -> Vec3 {
    let (sin, cos) = turn.sin_cos();
    let (across, depth) = iso::fx_axes();
    (across * (x * cos + y * sin) + depth * (y * cos - x * sin) + Vec3::Y * z) * iso::MODEL_SCALE
}

/// Runs each domination's ring a frame on (`0x79D610`) and draws it (`0x79D770`): at its
/// creature's neck, else its root, the band of runes laid over in white, then their glow added
/// twice in the band's greys, and the glow at the band's head with its light; it goes once it has
/// shrunk away, or with its creature.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn ring_on(
    mut commands: Commands,
    time: Res<Time>,
    mut rings: Query<
        (Entity, &mut Ring, (&mut Transform, &mut GlobalTransform)),
        (Without<crate::fx_lights::FxLight>, LaidApart),
    >,
    mut lights: Query<
        (&mut Transform, &mut GlobalTransform),
        (With<crate::fx_lights::FxLight>, Without<Ring>, LaidApart),
    >,
    (places, children, bones, worn): (
        Query<
            &GlobalTransform,
            (
                Without<Ring>,
                Without<BoneMesh>,
                Without<crate::fx_lights::FxLight>,
            ),
        >,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, Orders, BoneMeshes),
) {
    let dt = time.delta_secs();
    for (entity, mut ring, (mut transform, mut global)) in &mut rings {
        let ring = &mut *ring;
        let Ok(at) = places.get(ring.target) else {
            commands.entity(entity).despawn();
            continue;
        };
        ring.look.update(dt);
        if ring.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let neck = crate::making::bone(ring.target, &NECK, &children, (&bones, &worn))
            .unwrap_or(at.translation());
        crate::fx::lay(
            neck,
            (&mut transform, &mut global),
            children.get(entity).ok(),
            &mut laid,
        );
        let (radius, growth, turn) = (ring.look.radius(), ring.look.growth(), ring.look.turn());
        let half = DOMINATION_HALF_HEIGHT * growth;
        let point = |column: u8, z: f32| {
            let a = std::f32::consts::TAU * f32::from(column) / f32::from(DOMINATION_SEGMENTS);
            turned([radius * a.sin(), radius * a.cos(), z], turn)
        };
        let (mut runes, mut glows) = (Quads::default(), Quads::default());
        for column in 0..DOMINATION_SEGMENTS {
            let next = column + 1;
            let corners = [
                point(column, -half),
                point(next, -half),
                point(next, half),
                point(column, half),
            ];
            let (u0, u1) = (f32::from(column) / 15.0, f32::from(next) / 15.0);
            let uvs = [
                Vec2::new(u0, 0.0),
                Vec2::new(u1, 0.0),
                Vec2::new(u1, 1.0),
                Vec2::new(u0, 1.0),
            ];
            runes.push_corners(corners, uvs, [1.0; 4]);
            let grey = |c: u8| {
                let g = ring.look.grey(c);
                [g, g, g, 1.0]
            };
            let colours = [grey(column), grey(next), grey(next), grey(column)];
            // Added twice (`0x79D770`).
            for _ in 0..2 {
                glows.push_corners_shaded(corners, uvs, colours);
            }
        }
        let angle = ring.look.glow_angle();
        let head = turned([radius * angle.sin(), radius * angle.cos(), 0.0], 0.0);
        let mut glow = Quads::default();
        glow.push(
            head,
            DOMINATION_GLOW_HALF * growth * iso::MODEL_SCALE,
            0.0,
            (Vec2::ZERO, 1.0),
            DOMINATION_GLOW,
        );
        if let Ok((mut light, mut light_global)) = lights.get_mut(ring.light) {
            light.translation = head;
            *light_global = GlobalTransform::from_translation(neck + head);
        }
        let order = orders.borne_by(ring.target);
        for (handle, mut part) in ring.parts.iter().zip([runes, glows, glow]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, neck);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// Runs each raising's pentagram a frame on (`0x79E250`) and draws it (`0x79E300`): at its
/// creature's root, the pentagram and the ring of runes flat on the ground, laid over in white at
/// its fade's alpha, then their glows added in its fade's grey, the pentagram turned by its turn
/// and the ring by minus it; it goes once it has faded out.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn pentagram_on(
    mut commands: Commands,
    time: Res<Time>,
    mut pentagrams: Query<
        (
            Entity,
            &mut Pentagram,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        LaidApart,
    >,
    places: Query<&GlobalTransform, (Without<Pentagram>, Without<BoneMesh>)>,
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, Orders, BoneMeshes),
) {
    let dt = time.delta_secs();
    for (entity, mut sight, (mut transform, mut global), parts) in &mut pentagrams {
        let sight = &mut *sight;
        // At its creature while it is there, else at its place, before a creature standing on it.
        if let Ok(at) = places.get(sight.target) {
            sight.place = at.translation();
            sight.order = orders.borne_by(sight.target);
        } else {
            sight.order = orders.at(sight.place);
        }
        sight.look.update(dt);
        if sight.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        crate::fx::lay(sight.place, (&mut transform, &mut global), parts, &mut laid);
        let (fade, turn) = (sight.look.fade(), sight.look.turn());
        let flat = |half: f32, angle: f32, colour: [f32; 4]| {
            let mut quads = Quads::default();
            quads.push_corners(
                [
                    turned([-half, -half, 0.0], angle),
                    turned([half, -half, 0.0], angle),
                    turned([half, half, 0.0], angle),
                    turned([-half, half, 0.0], angle),
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                colour,
            );
            quads
        };
        let [penta, ring] = RAISING_HALVES;
        let (white, grey) = ([1.0, 1.0, 1.0, fade], [fade, fade, fade, 1.0]);
        let quads = [
            flat(penta, turn, white),
            flat(ring, -turn, white),
            flat(penta, turn, grey),
            flat(ring, -turn, grey),
        ];
        for (handle, mut part) in sight.parts.iter().zip(quads) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(sight.order, sight.place);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The Vampiress's domination's ring and her raising's pentagram.
pub struct VampSightsPlugin;

impl Plugin for VampSightsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(
                Update,
                make.in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                (ring_on, pentagram_on)
                    .after(TransformSystems::Propagate)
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

    use bevy::mesh::VertexAttributeValues;
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// An app that makes and runs the sights at frames of a twentieth of a second, of no texture.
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
            .init_resource::<Looks>()
            .add_message::<crate::sfx::PlayAt>()
            .add_systems(Update, (make, ring_on, pentagram_on).chain());
        app
    }

    /// The ids of the sounds played at points that `app`'s last update wrote.
    fn heard(app: &App) -> Vec<(u32, Vec3)> {
        app.world()
            .resource::<Messages<crate::sfx::PlayAt>>()
            .iter_current_update_messages()
            .filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some((id, play.point)),
                crate::sfx::Of::Profile(..) => None,
            })
            .collect()
    }

    /// The quads of the mesh `mesh`, each its corners and their colours, the one quad of no size
    /// that an empty mesh holds left out.
    fn quads(app: &App, mesh: &Handle<Mesh>) -> Vec<([Vec3; 4], [[f32; 4]; 4])> {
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
                (
                    std::array::from_fn(|k| Vec3::from_array(corners[k])),
                    std::array::from_fn(|k| colours[k]),
                )
            })
            .collect()
    }

    /// Runs `app` until `seconds` have passed since its start.
    fn run_to(app: &mut App, seconds: f32) {
        while app.world().resource::<Time>().elapsed_secs() < seconds - 1e-4 {
            app.update();
        }
    }

    /// A ring: its creature, its place, its radius in world units, its parts' meshes and its
    /// light.
    type Shown = (Entity, Vec3, f32, [Handle<Mesh>; 3], Entity);

    /// Each ring.
    fn rings(app: &mut App) -> Vec<Shown> {
        let world = app.world_mut();
        world
            .query::<(&Ring, &Transform)>()
            .iter(world)
            .map(|(ring, at)| {
                (
                    ring.target,
                    at.translation,
                    ring.look.radius() * iso::MODEL_SCALE,
                    ring.parts.clone(),
                    ring.light,
                )
            })
            .collect()
    }

    #[test]
    fn a_dominations_ring_stands_at_its_creatures_neck_else_its_root_of_its_size() {
        // The handler's `0x5A4D63` and the draw `0x79D770` (docs/re/effects.md, "The Vampiress's
        // domination and raising"): at the bone 3, `Bip01 Neck`, else the root; a band of 30
        // columns of runes of the target's size's radius, 50 for none, in white; their glow added
        // twice; a glow of (255, 72, 72) at the band's head, and the light there.
        let mut app = app();
        let neck = Vec3::new(101.0, 70.0, 99.0);
        let ogre = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(100.0, 0.0, 100.0),
                crate::arrows::Size(80.0),
            ))
            .id();
        app.world_mut().spawn((
            Name::new(crate::making::NECK),
            GlobalTransform::from_translation(neck),
            ChildOf(ogre),
        ));
        let root = Vec3::new(-50.0, 3.0, 20.0);
        let bare = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(root))
            .id();
        for target in [ogre, bare] {
            dominate(&mut app.world_mut().commands(), target, 5.0);
        }
        app.world_mut().flush();
        run_to(&mut app, 2.0);
        let mut rings = rings(&mut app);
        rings.sort_by_key(|&(target, ..)| target != ogre);
        let s = iso::MODEL_SCALE;
        for ((target, at, radius, [runes, glow, head], light), (of, place, size)) in rings
            .into_iter()
            .zip([(ogre, neck, 80.0), (bare, root, 50.0)])
        {
            assert_eq!((target, at), (of, place));
            assert!((size * s..=1.1 * size * s).contains(&radius), "{radius}");
            let runes = quads(&app, &runes);
            assert_eq!(runes.len(), usize::from(DOMINATION_SEGMENTS));
            for (corners, colours) in &runes {
                for corner in corners {
                    let flat = corner.with_y(0.0).length();
                    assert!((flat - radius).abs() < 1e-3 * radius, "{flat} {radius}");
                    assert!(corner.y.abs() <= DOMINATION_HALF_HEIGHT * s + 1e-4);
                }
                assert_eq!(*colours, [[1.0; 4]; 4]);
            }
            assert_eq!(quads(&app, &glow).len(), 2 * runes.len());
            let [(corners, colours)] = quads(&app, &head)[..] else {
                panic!("not one glow at the head");
            };
            assert_eq!(colours, [DOMINATION_GLOW; 4]);
            let lit = app.world().get::<crate::fx_lights::FxLight>(light).unwrap();
            assert_eq!(lit.colour, DOMINATION_LIGHT);
            let centre = corners.iter().sum::<Vec3>() / 4.0;
            let shines = app.world().get::<Transform>(light).unwrap().translation;
            assert!(shines.distance(centre) < 1e-4, "{shines} {centre}");
        }
    }

    #[test]
    fn a_dominations_ring_lives_its_seconds_and_a_second_more_and_goes_with_its_creature() {
        // `0x79D610` (docs/re/effects.md, "The Vampiress's domination and raising"): grown over a
        // second, held to its seconds, shrunk over a second, so `max(v, 1) + 1` s.
        let mut app = app();
        let [short, long, gone] =
            [(); 3].map(|()| app.world_mut().spawn(GlobalTransform::default()).id());
        for (target, seconds) in [(short, 0.5), (long, 2.0), (gone, 5.0)] {
            dominate(&mut app.world_mut().commands(), target, seconds);
        }
        app.world_mut().flush();
        let shown = |app: &mut App| {
            let mut targets: Vec<Entity> = rings(app).into_iter().map(|ring| ring.0).collect();
            targets.sort();
            targets
        };
        let sorted = |mut targets: Vec<Entity>| {
            targets.sort();
            targets
        };
        let lights = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<&crate::fx_lights::FxLight>()
                .iter(world)
                .count()
        };
        run_to(&mut app, 0.5);
        assert_eq!(shown(&mut app), sorted(vec![short, long, gone]));
        assert_eq!(lights(&mut app), 3);
        app.world_mut().despawn(gone);
        run_to(&mut app, 1.9);
        assert_eq!(shown(&mut app), sorted(vec![short, long]));
        assert_eq!(lights(&mut app), 2);
        run_to(&mut app, 2.15);
        assert_eq!(shown(&mut app), [long]);
        run_to(&mut app, 2.9);
        assert_eq!(shown(&mut app), [long]);
        run_to(&mut app, 3.15);
        assert_eq!(shown(&mut app), [] as [Entity; 0]);
        assert_eq!(lights(&mut app), 0);
    }

    #[test]
    fn a_raisings_pentagram_follows_its_corpse_and_stays_where_it_last_lay() {
        // The FX event `0x5A` following the corpse at its root, the run `0x79E250` and the draw
        // `0x79E300` (docs/re/effects.md, "The Vampiress's domination and raising"): flat on the
        // ground, the pentagram of the half side 30 turned by its turn, the ring of 40 by minus
        // it, white at its fade's alpha, their glows in its grey; it lives 1.67 s.
        let mut app = app();
        let lay = Vec3::new(10.0, 2.0, 30.0);
        let corpse = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(lay))
            .id();
        raise(&mut app.world_mut().commands(), corpse, Vec3::ZERO);
        app.world_mut().flush();
        // Its start sounds once at its place, whoever raised (`0x79E5D0`).
        app.update();
        assert_eq!(heard(&app), [(RAISE_SOUND, lay)]);
        let pentagram = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<(&Pentagram, &Transform)>()
                .iter(world)
                .next()
                .map(|(sight, at)| (sight.look, sight.parts.clone(), at.translation))
        };
        run_to(&mut app, 0.5);
        let (look, parts, at) = pentagram(&mut app).unwrap();
        assert_eq!(at, lay);
        let (fade, turn) = (look.fade(), look.turn());
        assert!(fade > 0.0 && turn > 0.0);
        let [penta, ring] = RAISING_HALVES;
        let (white, grey) = ([1.0, 1.0, 1.0, fade], [fade, fade, fade, 1.0]);
        for (mesh, (half, by, colour)) in parts.iter().zip([
            (penta, turn, white),
            (ring, -turn, white),
            (penta, turn, grey),
            (ring, -turn, grey),
        ]) {
            let [(corners, colours)] = quads(&app, mesh)[..] else {
                panic!("not one quad");
            };
            assert_eq!(colours, [colour; 4]);
            let (sin, cos) = by.sin_cos();
            for (corner, [x, y]) in
                corners
                    .iter()
                    .zip([[-half, -half], [half, -half], [half, half], [-half, half]])
            {
                let [mx, my, mz] = crate::bolt_looks::models(*corner);
                let turned = [x * cos + y * sin, y * cos - x * sin];
                assert!((mx - turned[0]).abs() < 1e-3 && (my - turned[1]).abs() < 1e-3);
                assert!(mz.abs() < 1e-4);
            }
        }
        // It follows its corpse, and stays where it last lay once it is gone.
        let moved = lay + Vec3::X * 40.0;
        app.world_mut()
            .entity_mut(corpse)
            .insert(GlobalTransform::from_translation(moved));
        run_to(&mut app, 0.6);
        assert_eq!(pentagram(&mut app).map(|(.., at)| at), Some(moved));
        app.world_mut().despawn(corpse);
        run_to(&mut app, 1.6);
        assert_eq!(pentagram(&mut app).map(|(.., at)| at), Some(moved));
        run_to(&mut app, 1.75);
        assert_eq!(pentagram(&mut app).map(|(.., at)| at), None);
    }

    #[test]
    fn a_vampiress_sight_saved_goes_on_and_a_ring_of_a_creature_found_not_is_left_out() {
        // Docs/re/effects.md, "Each frame", "Through a save": a ring goes on about its creature
        // as it went, a pentagram at its place.
        let mut app = app();
        let thrall = app
            .world_mut()
            .spawn(GlobalTransform::from_xyz(4.0, 0.0, 6.0))
            .id();
        let mut ring = Domination::new(3.0, 60.0);
        ring.update(1.5);
        let mut raising = Raising::default();
        raising.update(0.5);
        let place = Vec3::new(30.0, 1.0, 40.0);
        again(
            app.world_mut(),
            vec![
                SavedLook::Domination {
                    target: thrall,
                    look: ring,
                },
                SavedLook::Domination {
                    target: Entity::PLACEHOLDER,
                    look: ring,
                },
                SavedLook::Raising {
                    target: Entity::PLACEHOLDER,
                    look: raising,
                    place,
                },
            ],
        );
        app.update();
        // Its start not run again, it sounds not.
        assert!(heard(&app).is_empty());
        let world = app.world_mut();
        let rings: Vec<(Entity, Domination, Vec3)> = world
            .query::<(&Ring, &Transform)>()
            .iter(world)
            .map(|(kept, at)| (kept.target, kept.look, at.translation))
            .collect();
        assert_eq!(rings, [(thrall, ring, Vec3::new(4.0, 0.0, 6.0))]);
        let pentagrams: Vec<(Raising, Vec3)> = world
            .query::<&Pentagram>()
            .iter(world)
            .map(|kept| (kept.look, kept.place))
            .collect();
        assert_eq!(pentagrams, [(raising, place)]);
    }
}
