//! The big demon's illusion (917, `FX_BIG_DEMON_ILLUSION`; #3059; docs/re/effects.md, "The big
//! demon's illusion"): the FX object that side quest 402's `take402` makes once (`npcs`), shown
//! at every taking (docs/decisions/drawing.md, "The big demon's illusion shown at every taking"),
//! made again only by a load, of the save that kept it at its clock ([`SavedIllusion`], #3768). A
//! ghost of the big demon's model stands at its place facing the screen's left a little
//! downward, drawn added whole and unlit in `BIG_DEMON_TEX_FX`, its depth tested and not written
//! and untinted by the night, and plays its clip of the slot 154 once at half its speed, the
//! game's speed aside, its grey growing in over 1.94 s and fading over its last 1.94 s
//! (`opensacred_rules::particles::illusion_grey`) through twice its clip's length; it lights the
//! night within 200 of its place on the ground the while, and then goes with its object.

use bevy::camera::visibility::RenderLayers;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use opensacred_rules::particles::{
    ILLUSION_FRONT, ILLUSION_LIGHT, ILLUSION_MODEL, ILLUSION_RATE, ILLUSION_SLOT, ILLUSION_TEXTURE,
    illusion_grey, illusion_life,
};

use crate::blended::Layer;
use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::game::{AppState, Data};
use crate::models::{self as model_looks, Anchors, ModelMaterial, Pass, in_order};
use crate::{daynight, iso};

/// An illusion that a script made, at its record's point on the plane of height 0.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Illusion;

/// What the illusions take, found at the first: the model, relative to the asset directory, the
/// name of its clip of the slot 154, and the texture.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    model: Option<String>,
    clip: Option<String>,
    texture: Option<Handle<Image>>,
}

/// An illusion that shows: its model and its lamp, its material, its clip once it plays and its
/// life then, and its clock.
#[derive(Component)]
struct Shown {
    model: Option<Entity>,
    lamp: Entity,
    material: Handle<ModelMaterial>,
    life: Option<f32>,
    clock: f32,
}

/// An illusion's model or lamp, which goes with its object.
#[derive(Component)]
struct Of(Entity);

/// An illusion as a save keeps it (#3768), as the original's save keeps its FX object: its
/// placement's name, its place and its clock; a load shows it again there, its clip on at its
/// clock, and it ends as it would have.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedIllusion {
    index: u32,
    at: Vec3,
    clock: f32,
}

/// A loaded illusion's clock, which its show takes in place of 0 ([`show`]).
#[derive(Component)]
struct Resumed(f32);

/// The illusions in `world` as a save keeps them (#3768).
pub(crate) fn saved(world: &mut World) -> Vec<SavedIllusion> {
    let mut illusions = world
        .query_filtered::<(&crate::names::Named, &Transform, Option<&Shown>), With<Illusion>>();
    illusions
        .iter(world)
        .filter_map(|(named, at, shown)| match named.0 {
            crate::names::Id::Placed(index) => Some(SavedIllusion {
                index,
                at: at.translation,
                clock: shown.map_or(0.0, |shown| shown.clock),
            }),
            _ => None,
        })
        .collect()
}

/// Shows a loaded save's illusions again, each of its placement at its clock (#3768).
pub(crate) fn again(world: &mut World, illusions: Vec<SavedIllusion>) {
    for saved in illusions {
        match world.run_system_cached_with(crate::npcs::place_again, (saved.index, saved.at)) {
            Ok(Ok(entity)) => {
                world.entity_mut(entity).insert(Resumed(saved.clock));
            }
            Ok(Err(e)) => warn!("demon illusions: a saved illusion is not made: {e}"),
            Err(e) => warn!("demon illusions: a saved illusion is not made: {e}"),
        }
    }
}

/// Finds the model, its clip and the texture at the first illusion (`0x7A8550`).
fn find_looks(looks: &mut Looks, data: &Data, server: &AssetServer) {
    looks.made = true;
    let assets = &data.0.assets;
    looks.model = crate::npcs::model_files(assets)
        .ok()
        .and_then(|files| files.get(ILLUSION_MODEL).cloned());
    let Some(model) = &looks.model else {
        warn!("demon illusions: no model {ILLUSION_MODEL}; the illusion is not drawn");
        return;
    };
    looks.clip = crate::motions::Slots::read(&assets.join(model))
        .ok()
        .and_then(|slots| slots.slot(ILLUSION_SLOT).map(str::to_owned));
    if looks.clip.is_none() {
        warn!("demon illusions: {ILLUSION_MODEL} has no clip of the slot {ILLUSION_SLOT}");
    }
    // Sampled at its first level alone, as `0x40D310` samples it: its levels below would spread
    // its bright veins.
    looks.texture = crate::fx::wrapped_texture(assets, server, ILLUSION_TEXTURE);
    if looks.texture.is_none() {
        warn!("demon illusions: no texture {ILLUSION_TEXTURE}");
    }
}

/// Gives each new illusion its model, turned to the screen's left a little downward at its place,
/// its material and its lamp of 200 on the ground (`0x7A8A40`, `0x7A87B0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn show(
    mut commands: Commands,
    illusions: Query<
        (Entity, &GlobalTransform, Option<&Resumed>),
        (With<Illusion>, Without<Shown>),
    >,
    (data, server, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (anchors, mut materials): (Res<Anchors>, ResMut<Assets<ModelMaterial>>),
) {
    for (entity, place, resumed) in &illusions {
        if !looks.made {
            let Some(data) = data.as_deref() else {
                return;
            };
            find_looks(&mut looks, data, &server);
        }
        let place = place.translation();
        let model = looks.model.as_ref().map(|file| {
            commands
                .spawn((
                    model_looks::scene(&server, file),
                    Transform::from_translation(place)
                        .with_rotation(crate::hero::facing(world(ILLUSION_FRONT)))
                        .with_scale(Vec3::splat(iso::MODEL_SCALE)),
                    model_looks::Ordered::default(),
                    Of(entity),
                    DespawnOnExit(AppState::InGame),
                ))
                .id()
        });
        let lamp = commands
            .spawn((
                Transform::from_translation(place.with_y(0.0)),
                daynight::Light(ILLUSION_LIGHT),
                Of(entity),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        // Its texture added whole by its grey, unlit, its depth tested and not written
        // (`0x40D310`).
        let material = materials.add(in_order(
            StandardMaterial {
                base_color: Color::BLACK,
                base_color_texture: looks.texture.clone(),
                unlit: true,
                ..default()
            },
            &anchors,
            Pass::Added(Layer::Objects),
        ));
        debug!("demon illusions: an illusion shows at {place}");
        // A loaded illusion shows on at its clock (#3768).
        commands.entity(entity).remove::<Resumed>().insert(Shown {
            model,
            lamp,
            material,
            life: None,
            clock: resumed.map_or(0.0, |Resumed(clock)| *clock),
        });
    }
}

/// Dresses each illusion's model in its material, untinted by the night, whenever its meshes come,
/// and plays its clip once at [`ILLUSION_RATE`] once its player is there, its life then
/// twice the clip's length (`0x7A8550`). Its mesh is drawn once, as the original's (`0x40D310`,
/// seen, #3318): the copies that the models give a mesh of a translucent texture
/// ([`model_looks::Fringe`]) and of the big demon's effect ([`model_looks::WithEffect`]) go at
/// each frame they show up, which would add its veins three times.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn dress(
    mut commands: Commands,
    mut shown: Query<&mut Shown>,
    (children, meshes, sources): (
        Query<&Children>,
        Query<(
            Has<model_looks::Fringe>,
            Has<model_looks::WithEffect>,
            &MeshMaterial3d<ModelMaterial>,
        )>,
        Query<&model_looks::Source>,
    ),
    (mut players, gltfs, clips, mut graphs): (
        Query<&mut AnimationPlayer, Without<AnimationGraphHandle>>,
        Res<Assets<Gltf>>,
        Res<Assets<AnimationClip>>,
        ResMut<Assets<AnimationGraph>>,
    ),
    looks: Res<Looks>,
) {
    for mut look in &mut shown {
        let Some(model) = look.model else {
            continue;
        };
        // The copies go and its own meshes wear its material, whenever they come: a mesh may go
        // with the frame that the commands dressing it are applied in.
        let mut dressed = 0;
        for entity in children.iter_descendants(model) {
            let Ok((fringe, with_effect, worn)) = meshes.get(entity) else {
                continue;
            };
            if fringe || with_effect {
                commands.entity(entity).try_despawn();
            } else if worn.0 != look.material {
                commands.entity(entity).try_insert((
                    MeshMaterial3d(look.material.clone()),
                    RenderLayers::layer(iso::UNTINTED),
                ));
                dressed += 1;
            }
        }
        if dressed > 0 {
            debug!("demon illusions: {dressed} meshes dressed");
        }
        if look.life.is_some() {
            continue;
        }
        let Some(clip) = sources
            .get(model)
            .ok()
            .and_then(|source| gltfs.get(&source.0))
            .zip(looks.clip.as_deref())
            .and_then(|(gltf, name)| gltf.named_animations.get(name).cloned())
        else {
            continue;
        };
        let Some(length) = clips.get(&clip).map(AnimationClip::duration) else {
            continue;
        };
        for entity in children.iter_descendants(model) {
            if let Ok(mut player) = players.get_mut(entity) {
                let (graph, node) = AnimationGraph::from_clip(clip.clone());
                // From where its clock stands, a loaded one's on (#3768).
                player
                    .play(node)
                    .set_speed(ILLUSION_RATE)
                    .seek_to(look.clock * ILLUSION_RATE);
                commands
                    .entity(entity)
                    .insert(AnimationGraphHandle(graphs.add(graph)));
                look.life = Some(illusion_life(length));
                debug!("demon illusions: its clip of {length:.2} s plays");
            }
        }
    }
}

/// Runs each illusion a frame on (`0x7A8780`, `0x7A87B0`): its grey by its clock, and past its
/// life its end with its model and its lamp.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown)>,
    mut materials: ResMut<Assets<ModelMaterial>>,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut look) in &mut shown {
        let Some(life) = look.life else {
            continue;
        };
        look.clock += dt;
        if look.clock >= life {
            debug!("demon illusions: an illusion ends");
            if let Some(model) = look.model {
                commands.entity(model).try_despawn();
            }
            commands.entity(look.lamp).try_despawn();
            commands.entity(entity).despawn();
            continue;
        }
        let grey = illusion_grey(look.clock, life);
        if let Some(mut material) = materials.get_mut(&look.material) {
            material.base.base_color = Color::srgb(grey, grey, grey);
        }
    }
}

/// Takes away the models and the lamps of the illusions gone with their sectors.
fn orphans(mut commands: Commands, parts: Query<(Entity, &Of)>, shown: Query<(), With<Shown>>) {
    for (part, &Of(object)) in &parts {
        if !shown.contains(object) {
            commands.entity(part).try_despawn();
        }
    }
}

/// The big demon's illusions.
pub struct DemonIllusionsPlugin;

impl Plugin for DemonIllusionsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(
            Update,
            (show, dress, run, orphans)
                .chain()
                .in_set(Playing)
                .in_set(Unpaused)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mesh that [`doom`] takes away, as another system's commands may take one in the
    /// frame that [`dress`] queues its own.
    #[derive(Resource)]
    struct Doomed(Option<Entity>);

    fn doom(mut commands: Commands, doomed: Res<Doomed>) {
        if let Some(entity) = doomed.0 {
            commands.entity(entity).despawn();
        }
    }

    #[test]
    fn its_meshes_wear_its_material_whenever_they_come_and_one_gone_meanwhile_breaks_nothing() {
        let mut app = App::new();
        let materials = Assets::<ModelMaterial>::default();
        let (plain, own) = (materials.reserve_handle(), materials.reserve_handle());
        app.insert_resource(materials)
            .init_resource::<Assets<Gltf>>()
            .init_resource::<Assets<AnimationClip>>()
            .init_resource::<Assets<AnimationGraph>>()
            .init_resource::<Looks>()
            .add_systems(Update, (doom, dress).chain_ignore_deferred());
        let mesh = |world: &mut World| world.spawn(MeshMaterial3d(plain.clone())).id();
        let world = app.world_mut();
        let first = mesh(world);
        let model = world.spawn_empty().add_children(&[first]).id();
        let lamp = world.spawn_empty().id();
        world.spawn(Shown {
            model: Some(model),
            lamp,
            material: own.clone(),
            life: None,
            clock: 0.0,
        });
        world.insert_resource(Doomed(Some(first)));
        // Its mesh goes in the frame whose commands dress it.
        app.update();
        assert!(app.world().get_entity(first).is_err());
        // A mesh made again wears its material, untinted by the night.
        let world = app.world_mut();
        world.insert_resource(Doomed(None));
        let again = mesh(world);
        world.entity_mut(model).add_child(again);
        app.update();
        let worn = app.world().get::<MeshMaterial3d<ModelMaterial>>(again);
        assert_eq!(worn.map(|worn| worn.0.id()), Some(own.id()));
        assert_eq!(
            app.world().get::<RenderLayers>(again),
            Some(&RenderLayers::layer(iso::UNTINTED))
        );
    }
}
