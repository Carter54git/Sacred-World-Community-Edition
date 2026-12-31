//! The sign of the Dwarf's war cry (1089, 1150, `cParticleSystem_kriegsschrei_sign`; #1092;
//! docs/re/effects.md, "The Dwarf's war cry's sign"): on the hero for the boon's seconds, a blue
//! glow flat at its feet and two opposite fans of blue rays flat about it, going round, the
//! longest leading, flashing as they pass a side; fading in and out over 2 s; the glow added
//! whole, the rays by their alpha, untinted by the night, drawn at its place in the order, each
//! quad at its own depth from its root (`fx::Orders::borne_by`, #3458)
//! (`opensacred_rules::particles::WarCrySign`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{
    WAR_CRY_BLUE, WAR_CRY_RAY_FROM, WAR_CRY_RAY_HALF, WAR_CRY_SIGN_TEXTURES, WarCrySign,
};

use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Orders, Quads, empty, particle_material,
    particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;

/// A sign to make: its bearer and its seconds.
#[derive(Component)]
struct Unmade {
    bearer: Entity,
    seconds: f32,
}

/// A sign that shows: its bearer, its look and the meshes of its glow and its rays.
#[derive(Component)]
struct Shown {
    bearer: Entity,
    look: WarCrySign,
    meshes: [Handle<Mesh>; 2],
}

/// A war cry's sign as a save keeps it (#3777, the epic #3753): its bearer by its name and its look; a
/// load makes it again on its bearer, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedWarCrySign")]
pub struct SavedSight {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    look: WarCrySign,
}

impl bevy::ecs::entity::MapEntities for SavedSight {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The sights in `world` as a save keeps them (#3777).
pub(crate) fn saved(world: &mut World) -> Vec<SavedSight> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedSight {
            bearer: shown.bearer,
            look: shown.look.clone(),
        })
        .collect()
}

/// Makes a loaded save's sights again on their bearers (#3777); one whose bearer the load finds
/// not is left out.
pub(crate) fn again(world: &mut World, sights: Vec<SavedSight>) {
    for saved in sights {
        if crate::names::found(Some(saved.bearer)).is_none() {
            continue;
        }
        world.spawn((
            Unmade {
                bearer: saved.bearer,
                seconds: 0.0,
            },
            crate::fx::Resumes(saved.look),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The signs' materials, the glow's added whole and the rays' added by their alpha, made as the
/// first asks; `None` where a texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; 2]>);

/// Shows the war cry's sign on `bearer` for `seconds`, the boon's (`0x51630A`).
pub(crate) fn show(commands: &mut Commands, bearer: Entity, seconds: f32) {
    commands.spawn((Unmade { bearer, seconds }, DespawnOnExit(AppState::InGame)));
}

/// Shares the war cry of the Dwarf `hero` standing at `at` with each of his followers, whatever
/// its distance: its `effects` halved (`opensacred_rules::spells::war_cry_shared`), or where an
/// effect keyed by the war cry holds on it, those it holds raised to the cry's whole values
/// (`Effects::raise_keyed`, `0x516579`); and the sign on one near him
/// (`opensacred_rules::spells::war_cry_signed`); `0x426610` admits every creature (#3431).
pub(crate) fn share(
    world: &mut World,
    (hero, at): (Entity, Vec3),
    effects: &[(opensacred_rules::fight::Effect, f32)],
) {
    let halved = opensacred_rules::spells::war_cry_shared(effects);
    let seconds = halved.first().map_or(0.0, |&(_, seconds)| seconds);
    let mut followers = world.query::<(Entity, &crate::followers::Follower, &GlobalTransform)>();
    let shared: Vec<(Entity, bool)> = followers
        .iter(world)
        .filter(|(_, follower, _)| follower.master == hero)
        .map(|(entity, _, place)| {
            let near =
                opensacred_rules::spells::war_cry_signed((place.translation() - at).xz().length());
            (entity, near)
        })
        .collect();
    for (follower, near) in shared {
        if let Ok(mut entity) = world.get_entity_mut(follower) {
            let mut entry = entity.entry::<crate::effects::Effects>().or_default();
            let mut held = entry.get_mut();
            if held.holds_any(&[WAR_CRY]) {
                let whole: Vec<_> = effects.iter().map(|&(effect, _)| effect).collect();
                held.raise_keyed(&whole);
            } else {
                for &(effect, seconds) in &halved {
                    held.add(effect, seconds);
                }
            }
        }
        if near {
            world.spawn((
                Unmade {
                    bearer: follower,
                    seconds,
                },
                DespawnOnExit(AppState::InGame),
            ));
        }
        debug!("war cry signs: {follower} shares the war cry, the sign {near}");
    }
}

/// Gives each new sign its meshes and its materials (`0x7B8740`, `0x7B8E10`).
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<WarCrySign>>)>,
    places: Query<&GlobalTransform>,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, resumed) in &unmade {
        let Ok(at) = places.get(unmade.bearer).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        let materials = looks
            .0
            .get_or_insert_with(|| {
                let [glow, rays] = WAR_CRY_SIGN_TEXTURES.map(|name| {
                    let image = data
                        .as_deref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("war cry signs: no texture {name}; its part is not drawn");
                    }
                    image
                });
                [
                    glow.map(|image| effects.add(whole_material(image))),
                    rays.map(|image| effects.add(particle_material(image, AlphaMode::Add))),
                ]
            })
            .clone();
        let parts: [Handle<Mesh>; 2] = std::array::from_fn(|_| meshes.add(empty()));
        let mut made = commands.entity(entity);
        made.remove::<(Unmade, crate::fx::Resumes<WarCrySign>)>()
            .insert((
                Shown {
                    bearer: unmade.bearer,
                    look: resumed.map_or_else(
                        || WarCrySign::new(unmade.seconds),
                        |crate::fx::Resumes(look)| look.clone(),
                    ),
                    meshes: parts.clone(),
                },
                Transform::from_translation(at),
                Visibility::default(),
            ));
        for (mesh, material) in parts.into_iter().zip(materials) {
            if let Some(material) = material {
                made.with_child((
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
}

/// Runs each sign a frame on (`0x7B88E0`) and draws it (`0x7B89C0`) at its bearer's feet: its glow
/// flat, then each ray flat from 20 out to its end, 8 wide, turned about the upright (the
/// ray's `(x, y)` to `(x·cos a − y·sin a, x·sin a + y·cos a)`), at each of its alphas; it goes
/// once it has faded out, or with its bearer.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<
        (
            Entity,
            &mut Shown,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        LaidApart,
    >,
    places: Query<&GlobalTransform, (Without<Shown>, Without<BoneMesh>)>,
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, Orders, BoneMeshes),
) {
    let dt = time.delta_secs().min(0.1);
    let [r, g, b] = WAR_CRY_BLUE;
    let uvs = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
    for (entity, mut sign, (mut transform, mut global), parts) in &mut shown {
        let sign = &mut *sign;
        let Ok(origin) = places.get(sign.bearer).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        sign.look.update(dt);
        if sign.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        crate::fx::lay(origin, (&mut transform, &mut global), parts, &mut laid);
        let half = sign.look.glow_half();
        let mut glow = Quads::default();
        glow.push_corners(
            [
                world([-half, -half, crate::iso::GROUND_LIFT]),
                world([half, -half, crate::iso::GROUND_LIFT]),
                world([half, half, crate::iso::GROUND_LIFT]),
                world([-half, half, crate::iso::GROUND_LIFT]),
            ],
            uvs,
            [r, g, b, 1.0],
        );
        let mut rays = Quads::default();
        for ray in sign.look.rays() {
            let corner = |x: f32, y: f32| {
                let [x, y] = opensacred_rules::particles::flat_turn([x, y], ray.angle);
                world([x, y, crate::iso::GROUND_LIFT])
            };
            let w = WAR_CRY_RAY_HALF;
            // The texture's `v` 1 at the inner end, 0 at the outer.
            let corners = [
                corner(-w, ray.outer),
                corner(w, ray.outer),
                corner(w, WAR_CRY_RAY_FROM),
                corner(-w, WAR_CRY_RAY_FROM),
            ];
            for alpha in ray.alphas {
                rays.push_corners(corners, uvs, [r, g, b, alpha]);
            }
        }
        let order = orders.borne_by(sign.bearer);
        for (handle, mut part) in sign.meshes.iter().zip([glow, rays]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, origin);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

use opensacred_rules::arts::WAR_CRY;

/// The Dwarf's war cry's signs.
pub struct WarCrySignsPlugin;

impl Plugin for WarCrySignsPlugin {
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
    use opensacred_rules::fight::Effect;

    use super::*;
    use crate::effects::Effects;

    #[test]
    fn a_follower_takes_the_war_cry_at_half_its_second_value_and_one_that_holds_it_raised() {
        let mut world = World::new();
        let hero = world.spawn(GlobalTransform::default()).id();
        let follower = world
            .spawn((
                crate::followers::Follower::of(hero),
                GlobalTransform::from_translation(Vec3::new(2_000.0, 0.0, 0.0)),
            ))
            .id();
        let keyed = |id, value| Effect {
            art: u32::from(WAR_CRY),
            ..Effect::new(id, value)
        };
        let cry = [(keyed(1, 0.5), 30.0), (keyed(2, 0.6), 30.0)];
        let held = |world: &World| {
            let effects = world.get::<Effects>(follower).expect("its effects");
            effects
                .timed()
                .iter()
                .map(|timed| (timed.effect.id, timed.effect.value, timed.left))
                .collect::<Vec<_>>()
        };
        // Both at half the second's value.
        share(&mut world, (hero, Vec3::ZERO), &cry);
        assert_eq!(held(&world), [(1, 0.3, 30.0), (2, 0.3, 30.0)]);
        // A second cry while they hold adds none and renews no time: it raises them to its whole
        // values, a lower one left as it is.
        world
            .get_mut::<Effects>(follower)
            .expect("its effects")
            .change(2, |effect| effect.value = 0.9);
        share(
            &mut world,
            (hero, Vec3::ZERO),
            &[(keyed(1, 0.5), 40.0), (keyed(2, 0.6), 40.0)],
        );
        assert_eq!(held(&world), [(1, 0.5, 30.0), (2, 0.9, 30.0)]);
    }
}
