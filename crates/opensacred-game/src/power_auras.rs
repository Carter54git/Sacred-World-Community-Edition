//! The auras of the effect 33 (#2767; docs/re/effects.md, "The effect 33's auras"): while a
//! creature holds the effect 33 of a whole value 0 to 5 (a statue's power-ups of the four damage
//! kinds, the purple and the blue potions), the model's draw (`0x44A9D0`) draws over its head
//! (`0x40A690`) two camera-facing quads of `FX_AURA01`, a ring of rays, in the whole value's
//! colour, pulsing and turning slowly against each other by the real time, added whole, untinted
//! by the night; each whole value held its own pair (`opensacred_rules::particles::{power_aura,
//! aura_quads}`). The quads lie where the head's texels lie, drawn after the model and depth
//! tested against it (`fx::Orders::over`), laid after the frame's transforms are propagated so
//! they read the same frame's cell anchor, root, head bone, and camera transform as the model
//! (`fx::lay`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::fight::effects::DAMAGE_OF;
use opensacred_rules::particles::{self, AURA_BONE, AURA_RISE, AURA_TEXTURE};

use crate::effects::Effects;
use crate::frame::Playing;
use crate::fx::{Effect, Orders, Quads, empty, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::iso;

/// An aura's look: its bearer and its quads' mesh.
#[derive(Component)]
struct Aura {
    bearer: Entity,
    mesh: Handle<Mesh>,
}

/// The entity of a bearer's aura.
#[derive(Component)]
struct Bears(Entity);

/// The auras' material, made as the first shows; none where its texture is missing.
#[derive(Resource, Default)]
struct Made(Option<Option<Handle<Effect>>>);

/// The colours of the auras that `effects` puts over its bearer's head: one for each whole value
/// of its effects 33, as each sets its bit of `+0xB0` once, in the order of the bits.
fn colours(effects: &Effects) -> Vec<u32> {
    let mut wholes: Vec<i32> = effects
        .timed()
        .iter()
        .filter(|timed| timed.effect.id == DAMAGE_OF)
        .map(|timed| timed.effect.whole)
        .collect();
    wholes.sort_unstable();
    wholes.dedup();
    wholes
        .into_iter()
        .filter_map(particles::power_aura)
        .collect()
}

/// Gives each creature that comes to hold an aura its look, and takes it from one that no
/// longer does.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn show(
    mut commands: Commands,
    bearers: Query<(Entity, &Effects, Option<&Bears>), Changed<Effects>>,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Made>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (bearer, effects, bears) in &bearers {
        let wanted = !colours(effects).is_empty();
        match (wanted, bears) {
            (true, None) => {
                let material = made
                    .0
                    .get_or_insert_with(|| {
                        let image = data.as_ref().and_then(|data| {
                            particle_texture(&data.0.assets, &assets, AURA_TEXTURE)
                        });
                        if image.is_none() {
                            warn!(
                                "power auras: no texture {AURA_TEXTURE}; the auras are not drawn"
                            );
                        }
                        image.map(|image| materials.add(whole_material(image)))
                    })
                    .clone();
                let mesh = meshes.add(empty());
                let mut aura = commands.spawn((
                    Transform::IDENTITY,
                    Visibility::default(),
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    DespawnOnExit(AppState::InGame),
                ));
                if let Some(material) = material {
                    aura.insert((Mesh3d(mesh.clone()), MeshMaterial3d(material)));
                }
                let aura = aura.insert(Aura { bearer, mesh }).id();
                commands.entity(bearer).insert(Bears(aura));
                debug!("power auras: {bearer} shows its aura");
            }
            (false, Some(&Bears(aura))) => {
                commands.entity(aura).despawn();
                commands.entity(bearer).remove::<Bears>();
                debug!("power auras: {bearer}'s aura goes");
            }
            _ => {}
        }
    }
}

/// Lays each aura's quads over its bearer's head at the real time, where the head's texels lie
/// in the order; none while the bearer is hidden, and the look goes with its bearer. Run in
/// `PostUpdate` after `TransformSystems::Propagate` so it reads the same frame's cell anchor,
/// root, head bone, and camera transform as the rendered model (`fx::lay`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their disjointness filters"
)]
fn keep(
    mut commands: Commands,
    mut auras: Query<
        (Entity, &Aura, &mut Transform, &mut GlobalTransform),
        (
            Without<Effects>,
            Without<Name>,
            Without<crate::models::Ordered>,
            Without<Camera3d>,
        ),
    >,
    bearers: Query<(&Effects, &GlobalTransform, Option<&InheritedVisibility>)>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut meshes, orders, time): (ResMut<Assets<Mesh>>, Orders, Res<Time<Real>>),
) {
    let millis = u64::try_from(time.elapsed().as_millis()).unwrap_or(0);
    let pair = particles::aura_quads(millis);
    for (aura, look, mut at, mut global) in &mut auras {
        let Ok((effects, root, shown)) = bearers.get(look.bearer) else {
            commands.entity(aura).despawn();
            continue;
        };
        let root = root.translation();
        at.translation = root;
        *global = GlobalTransform::from_translation(root);
        let mut quads = Quads::default();
        let head = crate::making::bone(look.bearer, &[AURA_BONE], &children, (&bones, &worn));
        if let Some(head) = head.filter(|_| shown.is_none_or(|shown| shown.get())) {
            let centre = head + Vec3::Y * AURA_RISE * iso::MODEL_SCALE - root;
            for colour in colours(effects) {
                let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
                for (half, angle) in pair {
                    quads.push_facing_turned(
                        centre,
                        half * iso::MODEL_SCALE,
                        angle,
                        [[r, g, b, a]; 4],
                    );
                }
            }
            quads.as_drawn(orders.over(look.bearer), root);
        }
        if let Some(mut mesh) = meshes.get_mut(&look.mesh) {
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The auras of the effect 33.
pub struct PowerAurasPlugin;

impl Plugin for PowerAurasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Made>()
            .add_systems(
                Update,
                show.after(crate::frame::Step::Models)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                keep.after(TransformSystems::Propagate)
                    .after(VisibilitySystems::VisibilityPropagate)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use opensacred_rules::fight::Effect;

    use super::*;

    #[test]
    fn each_whole_value_of_the_effect_33_shows_one_aura() {
        let mut effects = Effects::default();
        assert!(colours(&effects).is_empty());
        // A blue potion's, a statue's magic power-up twice, and another effect.
        for (id, whole) in [(DAMAGE_OF, 5), (DAMAGE_OF, 2), (DAMAGE_OF, 2), (30, 2)] {
            effects.add(
                Effect {
                    whole,
                    ..Effect::new(id, 0.5)
                },
                60.0,
            );
        }
        assert_eq!(colours(&effects), [0xFF00_3000, 0xFFFF_8030]);
    }

    #[test]
    fn aura_follows_same_frame_transform_and_cell_anchor() {
        use bevy::asset::AssetApp;
        use bevy::mesh::VertexAttributeValues;
        use bevy::render::storage::ShaderBuffer;

        #[derive(Resource)]
        struct StepMove {
            bearer: Entity,
            next_pos: Vec3,
            next_slot: u32,
            moved: bool,
        }

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
            TransformPlugin,
            crate::frame::FramePlugin,
            PowerAurasPlugin,
        ))
        .insert_state(AppState::InGame)
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<crate::fx::Effect>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<crate::models::Anchors>()
        .add_systems(
            Update,
            (
                (|step: Option<Res<StepMove>>, mut transforms: Query<&mut Transform>| {
                    let Some(step) = step.filter(|step| step.moved) else {
                        return;
                    };
                    if let Ok(mut at) = transforms.get_mut(step.bearer) {
                        at.translation = step.next_pos;
                    }
                })
                .in_set(crate::frame::Step::HeroMove),
                (|step: Option<Res<StepMove>>, mut ordered: Query<&mut crate::models::Ordered>| {
                    let Some(step) = step.filter(|step| step.moved) else {
                        return;
                    };
                    if let Ok(mut slot) = ordered.get_mut(step.bearer) {
                        *slot = crate::models::Ordered::with_slot(step.next_slot);
                    }
                })
                .in_set(crate::frame::Step::Models),
            ),
        );

        let pos0 = iso::ground(5.5, 5.5);
        let pos1 = iso::ground(4.5, 4.5);
        let anchor0 = crate::models::place_of(pos0);
        let anchor1 = crate::models::place_of(pos1);
        let (slot0, slot1) = {
            let mut anchors = app.world_mut().resource_mut::<crate::models::Anchors>();
            (
                anchors.set_test_slot(anchor0, Vec4::ZERO),
                anchors.set_test_slot(anchor1, Vec4::ZERO),
            )
        };
        app.world_mut().spawn((
            Camera3d::default(),
            Transform::from_translation(pos0 - iso::forward() * iso::DISTANCE),
        ));
        let mut effects = Effects::default();
        effects.add(
            Effect {
                whole: 5,
                ..Effect::new(DAMAGE_OF, 0.5)
            },
            60.0,
        );
        let bearer = app
            .world_mut()
            .spawn((
                effects,
                Transform::from_translation(pos0),
                crate::models::Ordered::with_slot(slot0),
                InheritedVisibility::VISIBLE,
            ))
            .with_child((
                Name::new(AURA_BONE),
                Transform::from_translation(Vec3::Y * 40.0),
            ))
            .id();
        app.insert_resource(StepMove {
            bearer,
            next_pos: pos1,
            next_slot: slot1,
            moved: false,
        });

        // Frame 1: `show` spawns the aura in `Update`, `keep` places it in `PostUpdate`.
        app.update();
        let aura_state = |app: &mut App| -> (Vec3, Vec3, f32) {
            let (at, global, mesh_handle) = {
                let mut q = app
                    .world_mut()
                    .query::<(&Aura, &Transform, &GlobalTransform)>();
                let (aura, at, global) = q.single(app.world()).expect("one aura spawned");
                (at.translation, global.translation(), aura.mesh.clone())
            };
            let meshes = app.world().resource::<Assets<Mesh>>();
            let mesh = meshes.get(&mesh_handle).expect("aura mesh present");
            let Some(VertexAttributeValues::Float32x3(positions)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("aura mesh missing positions");
            };
            let mean: Vec3 = positions.iter().map(|&p| Vec3::from_array(p)).sum::<Vec3>()
                / f32::from(u16::try_from(positions.len()).expect("quad count"));
            let depth = (global + mean).dot(-iso::forward());
            (at, global, depth)
        };
        let (at0, global0, depth0) = aura_state(&mut app);
        assert_eq!(at0, pos0);
        assert_eq!(global0, pos0);

        // Frame 2: bearer crosses into cell (4, 4) in `Step::HeroMove` and updates its anchor in
        // `Step::Models`; `keep` in `PostUpdate` must read both in the same frame so depth moves
        // with the new cell (~33 units further back) rather than popping in front of the bearer.
        app.world_mut().resource_mut::<StepMove>().moved = true;
        app.update();
        let (at1, global1, depth1) = aura_state(&mut app);
        assert_eq!(at1, pos1);
        assert_eq!(global1, pos1);
        let cell_step = (anchor0.xyz() - anchor1.xyz()).dot(-iso::forward());
        assert!(cell_step > 30.0);
        assert!(
            ((depth0 - depth1) - cell_step).abs() < 1.0,
            "aura depth must move with the new cell anchor in the same frame: \
             depth0={depth0}, depth1={depth1}, cell_step={cell_step}"
        );
    }
}
