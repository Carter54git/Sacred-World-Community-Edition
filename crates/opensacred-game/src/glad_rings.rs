//! The Gladiator's rings under the bearer of his heroic courage (1015) or his dagger stare (1016)
//! (#4074; docs/re/effects.md, "The hit sparks", 842's 1015 and 1016): made with the art's effects
//! (`making`), an object 842 lies at its bearer's root for the effects' seconds
//! (`opensacred_rules::particles::GladRings`). The heroic courage's six squares lie flat and
//! unturned, five rings and a glow, a dim blue with a pale pulse running out across them every
//! 2.56 s; the dagger stare's three rings of rays swell out from the bearer to the radius 90 every
//! second, orange-yellow. All added whole, untinted by the night, drawn at the bearer's place in
//! the order (`fx::Orders::borne_by`), with a light of 200 where the bearer stood at the making
//! (**hypothesis**, as the hits' light lies at the striker's). Set 43's boon keeps the heroic
//! courage's rings under its wearer for as long as it holds, their light put at him at each
//! renewal ([`keep`]).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{
    GLAD_RAYS_SEGMENTS, GLAD_RAYS_TEXTURE, GLAD_RINGS_HALF, GLAD_RINGS_TEXTURES, GladRings,
};

use crate::effects::Effects;
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    Effect, LaidApart, Orders, Quads, Resumes, empty, particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// The parts of a look: the heroic courage's six squares, then the dagger stare's rays.
const PARTS: usize = 7;

/// The seconds of set 43's rings ([`keep`]), which go with its boon before their end.
const KEPT_SECONDS: f32 = 1.0e6;

/// Rings to show under their bearer, made with the art's effects (`making`): their bearer, the
/// art and the effects' seconds, and whether set 43's boon keeps them ([`keep`]).
#[derive(Component, Clone, Copy)]
pub(crate) struct Rings {
    pub bearer: Entity,
    pub art: u16,
    pub seconds: f32,
    pub kept: bool,
}

/// Set 43's rings under `bearer`, the heroic courage's, for as long as he holds the set's boon
/// (`opensacred_rules::fight::effects::KEPT` keyed by 1015): the effects' adder's case 40 makes
/// an 842 with the boon, and its taker renews it every second until a piece comes off, putting
/// the 842, and so its light, at his place (`0x5835B1`, `0x5871A1`–`0x5872A0`, `0x5FCCB0`;
/// docs/re/sets.md, "Set 43's 1015").
pub(crate) fn keep(commands: &mut Commands, bearer: Entity) {
    commands.spawn((
        Rings {
            bearer,
            art: u16::try_from(opensacred_rules::set_bonuses::KEPT_ART).unwrap_or_default(),
            seconds: KEPT_SECONDS,
            kept: true,
        },
        DespawnOnExit(AppState::InGame),
    ));
}

/// Whether `effects` hold set 43's boon, which its rings go with ([`keep`]).
fn kept_by(effects: Option<&Effects>) -> bool {
    effects.is_some_and(|effects| {
        effects.holds_keyed(
            opensacred_rules::fight::effects::KEPT,
            opensacred_rules::set_bonuses::KEPT_ART,
        )
    })
}

/// The parts' materials, made at the first rings, none where a texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; PARTS]>);

/// Rings that show: their bearer, their look, their lamp and their parts' meshes, and whether set
/// 43's boon keeps them.
#[derive(Component)]
struct Shown {
    bearer: Entity,
    look: GladRings,
    lamp: Entity,
    meshes: [Handle<Mesh>; PARTS],
    kept: bool,
    /// The seconds to the boon's next renewal, at which set 43's rings' lamp goes to their bearer.
    renews: f32,
}

/// A loaded look and its lamp's place, which [`show`] takes in place of new ones.
type Kept = (GladRings, Vec3);

/// Gives each new rings their lamp where their bearer stands and their parts (`0x78F180`); one
/// whose bearer is gone goes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    rings: Query<(Entity, &Rings, Option<&Resumes<Kept>>), Added<Rings>>,
    places: Query<&GlobalTransform>,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, rings, resumed) in &rings {
        // A loaded look goes on as it went, its lamp where it lay (#4074).
        let kept = match resumed {
            Some(Resumes(kept)) => Some(*kept),
            None => places
                .get(rings.bearer)
                .ok()
                .and_then(|at| Some((GladRings::new(rings.art, rings.seconds)?, at.translation()))),
        };
        let Some((look, lamp_at)) = kept else {
            commands.entity(entity).despawn();
            continue;
        };
        let materials = looks
            .0
            .get_or_insert_with(|| {
                let mut names = GLAD_RINGS_TEXTURES.to_vec();
                names.push(GLAD_RAYS_TEXTURE);
                std::array::from_fn(|k| {
                    let name = names[k];
                    let image = data
                        .as_deref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("glad rings: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| effects.add(whole_material(image)))
                })
            })
            .clone();
        let parts: [Handle<Mesh>; PARTS] = std::array::from_fn(|_| meshes.add(empty()));
        let lamp = commands
            .spawn((
                Transform::from_translation(lamp_at),
                daynight::Light(opensacred_rules::particles::SPARKS_LIGHT),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let mut shown = commands.entity(entity);
        shown.remove::<(Rings, Resumes<Kept>)>().insert((
            Shown {
                bearer: rings.bearer,
                look,
                lamp,
                meshes: parts.clone(),
                kept: rings.kept,
                renews: opensacred_rules::set_bonuses::KEPT_HELD,
            },
            Transform::IDENTITY,
            Visibility::default(),
        ));
        for (mesh, material) in parts.into_iter().zip(materials) {
            if let Some(material) = material {
                shown.with_child((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                ));
            }
        }
        debug!("glad rings: {}'s rings of {}", rings.bearer, rings.art);
    }
}

/// Runs each rings a frame on (`0x78EA70`) and draws them at their bearer's root (`0x78ED70`):
/// the heroic courage's squares flat and unturned in their ramp's colours, the dagger stare's
/// rings of rays about it; they go, their lamp with them, past their seconds, with their bearer,
/// or, set 43's, as he holds its boon no more, whose renewals put their lamp at him ([`keep`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut rings: Query<(Entity, &mut Shown)>,
    (places, effects, mut lamps): (
        Query<&GlobalTransform, Without<daynight::Light>>,
        Query<&Effects>,
        Query<
            (&mut Transform, &mut GlobalTransform),
            (With<daynight::Light>, Without<Shown>, LaidApart),
        >,
    ),
    mut meshes: ResMut<Assets<Mesh>>,
    orders: Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let (across, depth) = iso::fx_axes();
    for (entity, mut shown) in &mut rings {
        let root = places.get(shown.bearer).map(GlobalTransform::translation);
        let held = !shown.kept || kept_by(effects.get(shown.bearer).ok());
        let (Ok(root), true, true) = (root, shown.look.update(dt), held) else {
            commands.entity(shown.lamp).try_despawn();
            commands.entity(entity).despawn();
            continue;
        };
        if shown.kept {
            shown.renews -= dt;
            if shown.renews <= 0.0 {
                shown.renews += opensacred_rules::set_bonuses::KEPT_HELD;
                if let Ok((mut lamp, mut global)) = lamps.get_mut(shown.lamp) {
                    lamp.translation = root;
                    *global = GlobalTransform::from_translation(root);
                }
            }
        }
        let ground = root + Vec3::Y * crate::iso::GROUND_LIFT;
        let mut quads: [Quads; PARTS] = std::array::from_fn(|_| Quads::default());
        if let Some(colours) = shown.look.courage() {
            let half = GLAD_RINGS_HALF * s;
            let corner = |x: f32, y: f32| ground + (across * x + depth * y) * half;
            for (part, colour) in quads.iter_mut().zip(colours) {
                part.push_corners(
                    [
                        corner(-1.0, -1.0),
                        corner(1.0, -1.0),
                        corner(1.0, 1.0),
                        corner(-1.0, 1.0),
                    ],
                    [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                    colour,
                );
            }
        }
        for (inner, outer, colour) in shown.look.rays() {
            quads[PARTS - 1].push_ring(ground, (inner * s, outer * s), GLAD_RAYS_SEGMENTS, colour);
        }
        let order = orders.borne_by(shown.bearer);
        for (handle, mut part) in shown.meshes.iter().zip(quads) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, Vec3::ZERO);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// Rings as a save keeps them (#4074): their bearer by its name, their look and their lamp's
/// place; a load makes them again under their bearer, going on as they went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedRings {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    look: GladRings,
    lamp: Vec3,
}

impl bevy::ecs::entity::MapEntities for SavedRings {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The rings in `world` as a save keeps them (#4074), but set 43's, which its boon makes again
/// after a load (`spells::set_boon`).
pub(crate) fn saved(world: &mut World) -> Vec<SavedRings> {
    let mut shown = world.query::<&Shown>();
    let kept: Vec<(Entity, GladRings, Entity)> = shown
        .iter(world)
        .filter(|shown| !shown.kept)
        .map(|shown| (shown.bearer, shown.look, shown.lamp))
        .collect();
    kept.into_iter()
        .map(|(bearer, look, lamp)| SavedRings {
            bearer,
            look,
            lamp: world
                .get::<Transform>(lamp)
                .map_or(Vec3::ZERO, |at| at.translation),
        })
        .collect()
}

/// Makes a loaded save's rings again (#4074); those whose bearer the load finds not are left out.
pub(crate) fn again(world: &mut World, rings: Vec<SavedRings>) {
    for saved in rings {
        if crate::names::found(Some(saved.bearer)).is_none() {
            continue;
        }
        world.spawn((
            Rings {
                bearer: saved.bearer,
                art: saved.look.art,
                seconds: saved.look.seconds,
                kept: false,
            },
            Resumes((saved.look, saved.lamp)),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The Gladiator's rings.
pub struct GladRingsPlugin;

impl Plugin for GladRingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(
                Update,
                show.in_set(Playing)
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
    use opensacred_rules::fight::effects::KEPT;

    use super::*;

    #[test]
    fn set_43s_rings_go_with_its_boon() {
        let held = |id, art| {
            let mut effects = Effects::default();
            effects.add(
                Effect {
                    art,
                    ..Effect::new(id, 0.7)
                },
                1.0,
            );
            effects
        };
        assert!(kept_by(Some(&held(KEPT, 1015))));
        // A cast 1015's effects and another key's 40 keep none, nor no effects.
        assert!(!kept_by(Some(&held(1, 1015))));
        assert!(!kept_by(Some(&held(KEPT, 1016))));
        assert!(!kept_by(None));
    }

    #[test]
    fn set_43s_rings_lamp_goes_to_its_bearer_at_each_renewal() {
        // docs/re/sets.md, "Set 43's 1015": the taker's renewal every second puts the 842 at the
        // Gladiator's place (`0x5871A1`–`0x5872A0`, `0x5FCCB0`), and its light with it.
        use crate::fx::tests::{looks_app, tick};
        use opensacred_rules::set_bonuses::KEPT_HELD;
        let mut app = looks_app();
        let world = app.world_mut();
        let mut effects = Effects::default();
        effects.add(
            Effect {
                art: 1015,
                ..Effect::new(KEPT, 0.7)
            },
            KEPT_HELD,
        );
        let made_at = Vec3::new(100.0, 0.0, 100.0);
        let bearer = world
            .spawn((GlobalTransform::from_translation(made_at), effects))
            .id();
        let lamp = world
            .spawn((
                Transform::from_translation(made_at),
                daynight::Light(opensacred_rules::particles::SPARKS_LIGHT),
            ))
            .id();
        let meshes: [Handle<Mesh>; PARTS] =
            std::array::from_fn(|_| world.resource_mut::<Assets<Mesh>>().add(crate::fx::empty()));
        world.spawn(Shown {
            bearer,
            look: GladRings::new(1015, KEPT_SECONDS).unwrap(),
            lamp,
            meshes,
            kept: true,
            renews: KEPT_HELD,
        });
        // It walks on: the lamp stays until the renewal, then lies at it.
        let walked = Vec3::new(400.0, 0.0, 250.0);
        world
            .entity_mut(bearer)
            .insert(GlobalTransform::from_translation(walked));
        let lamp_at = |world: &World| world.get::<Transform>(lamp).unwrap().translation;
        let frames = |world: &mut World, n: u8| {
            for _ in 0..n {
                tick(world, 0.1);
                world.run_system_cached(run).unwrap();
            }
        };
        frames(world, 9);
        assert_eq!(lamp_at(world), made_at);
        frames(world, 2);
        assert_eq!(lamp_at(world), walked);
    }
}
