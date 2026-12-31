//! The burning bones (788, `FX_BURNING_BONE`, #2061; docs/re/effects.md, "The arrows'
//! elements"): a burning arrow sets the head of what it hits burning for half a second
//! (`opensacred_rules::particles::BurningBone`), one arrow's at a time on a creature ([`Gates`]),
//! and the fire skin the head of each one it strikes (`spells`); a burn of the effect 62 in fire
//! (`burns`) sets about a third of its target's bones burning in grey flames for its seconds and
//! half a second more (#4098; docs/re/arts.md, "The Daemon's"), and sets 27 and 31's effect 38
//! ignites every existing bone (`0x583379`–`0x58346E`; docs/re/sets.md, "Sets 27 and 31's burn
//! (effect 38)"): flames rising from each, added whole and untinted by the night, lighting it.

use std::collections::HashSet;

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, BurningBone};

use crate::beams::BONES;
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::spawning::Rng;
use crate::{bolt_looks, daynight, iso};

/// The bone of the table of bones' names (`beams::BONES`) that an arrow's or the fire skin's
/// burning keeps to (the FX event `0x14`'s bone 20, `Bip01 Head`).
const HEAD: usize = 20;

/// The flames' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x788))
    }
}

/// The flames' material, made at the first burning; none where the texture is missing.
#[derive(Resource, Default)]
struct Material(Option<Option<Handle<Effect>>>);

/// The creatures whose head an arrow's burn holds from the next arrows' (`0x5FA150`, its triples
/// of the creature's id, 788 and 20 at `0xAD5C18`): taken as an arrow's burn is made, given back
/// as a flame at the head of that creature ends, whoever's it is (`0x5FC7FE`).
#[derive(Resource, Default)]
struct Gates(HashSet<Entity>);

/// A burning arrow's `TORCH_HIT01` at the creature whose head it sets burning, at a rate factor
/// of `0.4 + (rand() % 20) / 90` (`0x5BCCF4`, `sfx::rate` adds 0.5).
const BURNING_ARROW_SOUND: u32 = 708;
const BURNING_ARROW_RATE: f32 = 0.4;

/// A burning to start on its target.
#[derive(Component)]
struct Unmade {
    target: Entity,
    kind: Kind,
}

/// What an [`Unmade`] burning starts: an arrow's at the head, with its sound, unless an arrow's
/// holds its target's [`Gates`] (`0x5FA150`); the fire skin's at the head, whatever burns there
/// (`0x5AD4F0`); a blaze of its seconds, on its target's bones that its roll burns; an all-bones
/// blaze for effect 38 on every existing bone `0..50` (`0x583379`–`0x58346E`); or a saved one at
/// its bone of the table, going on as it went.
enum Kind {
    Arrow,
    Head,
    Blaze(f32),
    BlazeAll(f32),
    Again(usize, BurningBone),
}

/// A bone that burns: its flames in the frame of its entity's place, its creature, the bone of
/// the table of bones' names (`beams::BONES`) and its node, and the mesh its flames go
/// into.
#[derive(Component)]
struct Burning {
    bone: BurningBone,
    target: Entity,
    index: usize,
    joint: Option<Entity>,
    mesh: Handle<Mesh>,
}

/// A burning bone as a save keeps it (#3778): its creature by its name, its bone of the table and
/// its look.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedBurningBone")]
pub struct SavedLook {
    #[serde(with = "crate::names::required")]
    target: Entity,
    #[serde(with = "crate::saves::fixed::index")]
    index: usize,
    bone: BurningBone,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// The looks in `world` as a save keeps them (#3778).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut burning = world.query::<&Burning>();
    burning
        .iter(world)
        .map(|burning| SavedLook {
            target: burning.target,
            index: burning.index,
            bone: burning.bone.clone(),
        })
        .collect()
}

/// Makes a loaded save's looks again (#3778), each going on as it went; one of a creature the
/// load finds not is left out.
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        if crate::names::found(Some(saved.target)).is_none() {
            continue;
        }
        world.spawn((
            Unmade {
                target: saved.target,
                kind: Kind::Again(saved.index, saved.bone),
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Sets `target`'s head burning for a burning arrow's hit, with its sound, unless an arrow's
/// burns there already ([`Gates`]).
pub fn burn_by_arrow(commands: &mut Commands, target: Entity) {
    commands.spawn(Unmade {
        target,
        kind: Kind::Arrow,
    });
}

/// Sets `target`'s head burning for the fire skin's strike, whatever burns there (`0x5AD4F0`).
pub fn burn(commands: &mut Commands, target: Entity) {
    commands.spawn(Unmade {
        target,
        kind: Kind::Head,
    });
}

/// Sets `target` ablaze for a burn of `seconds` (`0x584E17` to `0x584F60`, #4098): each of the
/// bones that its roll burns and its skeleton holds burns, whatever burns on it already.
pub fn blaze(commands: &mut Commands, target: Entity, seconds: f32) {
    commands.spawn(Unmade {
        target,
        kind: Kind::Blaze(seconds),
    });
}

/// Sets every existing bone `0..50` of `target` ablaze for sets 27 and 31's effect 38 of `seconds`
/// (`0x583379`–`0x58346E`; docs/re/sets.md, "Sets 27 and 31's burn (effect 38)"), with no random
/// roll.
pub fn blaze_all_in(world: &mut World, target: Entity, seconds: f32) {
    world.spawn(Unmade {
        target,
        kind: Kind::BlazeAll(seconds),
    });
}

/// `target`'s bone of the table's `index` ([`BONES`]), but its worn items'.
fn joint(
    target: Entity,
    index: usize,
    children: &Query<&Children>,
    (bones, worn): (&Query<(&Name, &GlobalTransform)>, &crate::making::Worn),
) -> Option<Entity> {
    let name = BONES.get(index..=index)?;
    crate::making::bone_entity(target, name, children, (bones, worn))
}

/// Starts each burning asked for at its target's place: an arrow's where its gate lets it, the
/// fire skin's at the head, a blaze's on each bone it burns.
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade)>,
    (mut gates, mut sounds): (ResMut<Gates>, MessageWriter<crate::sfx::Play>),
    places: Query<&GlobalTransform>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (data, assets, mut dice): (Option<Res<Data>>, Res<AssetServer>, ResMut<Dice>),
    (mut made, mut materials, mut meshes): (
        ResMut<Material>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, unmade) in &unmade {
        commands.entity(entity).despawn();
        let target = unmade.target;
        let Ok(at) = places.get(target) else {
            continue;
        };
        let burns: Vec<(usize, Option<Entity>, BurningBone)> = match &unmade.kind {
            Kind::Arrow => {
                if !gates.0.insert(target) {
                    continue;
                }
                sounds.write(crate::sfx::Play {
                    sound: crate::sfx::Of::Id(BURNING_ARROW_SOUND),
                    at: Some(target),
                    rate: (BURNING_ARROW_RATE, crate::sfx::Roll::Twentieths),
                });
                vec![(HEAD, None, BurningBone::new(0.0, 0))]
            }
            Kind::Head => vec![(HEAD, None, BurningBone::new(0.0, 0))],
            Kind::Blaze(seconds) => particles::blaze_bones(&mut dice.0)
                .into_iter()
                .filter_map(|index| {
                    let joint = joint(target, index, &children, (&bones, &worn))?;
                    Some((index, Some(joint), BurningBone::blaze(*seconds)))
                })
                .collect(),
            Kind::BlazeAll(seconds) => (0..particles::BLAZE_BONES)
                .filter_map(|index| {
                    let joint = joint(target, index, &children, (&bones, &worn))?;
                    Some((index, Some(joint), BurningBone::blaze(*seconds)))
                })
                .collect(),
            Kind::Again(index, bone) => vec![(*index, None, bone.clone())],
        };
        if burns.is_empty() {
            continue;
        }
        let material = made
            .0
            .get_or_insert_with(|| {
                let image = data.as_ref().and_then(|data| {
                    particle_texture(&data.0.assets, &assets, particles::BURNING_BONE_TEXTURE)
                });
                if image.is_none() {
                    warn!(
                        "burning bones: no texture {}; they are not drawn",
                        particles::BURNING_BONE_TEXTURE
                    );
                }
                image.map(|image| materials.add(whole_material(image)))
            })
            .clone();
        for (index, joint, bone) in burns {
            debug!("burning bones: {target} burns at its bone {index}");
            let mesh = meshes.add(empty());
            let mut shown = commands.spawn((
                Transform::from_translation(at.translation()),
                Visibility::default(),
                daynight::Light(particles::BURNING_BONE_LIGHT),
                DespawnOnExit(AppState::InGame),
            ));
            if let Some(material) = material.clone() {
                shown.with_children(|children| {
                    children.spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        NoFrustumCulling,
                        RenderLayers::layer(iso::UNTINTED),
                    ));
                });
            }
            shown.insert(Burning {
                bone,
                target,
                index,
                joint,
                mesh,
            });
        }
    }
}

/// Burns each bone a frame on at its creature's bone (`0x7754B0`), its flames rising in the world;
/// it goes with its last flame, or as its creature goes, a flame at the head giving its creature's
/// [`Gates`] back.
fn run(
    mut commands: Commands,
    (time, mut gates): (Res<Time>, ResMut<Gates>),
    mut burning: Query<(Entity, &mut Burning, &Transform)>,
    places: Query<&GlobalTransform>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut dice, mut meshes, orders): (ResMut<Dice>, ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let grid = particles::BURNING_BONE_GRID;
    for (entity, mut fire, place) in &mut burning {
        if places.get(fire.target).is_err() {
            ends(&mut commands, entity, &fire, &mut gates);
            continue;
        }
        if fire.joint.is_none() {
            fire.joint = joint(fire.target, fire.index, &children, (&bones, &worn));
        }
        let at = fire
            .joint
            .and_then(|joint| places.get(joint).ok())
            .or_else(|| places.get(fire.target).ok())
            .map(GlobalTransform::translation)
            .unwrap_or(place.translation);
        let to = bolt_looks::models(at - place.translation);
        let Burning { bone, mesh, .. } = &mut *fire;
        bone.update(dt, to, &mut dice.0);
        if bone.done() {
            ends(&mut commands, entity, &fire, &mut gates);
            continue;
        }
        let grey = bone.grey;
        let mut quads = Quads::default();
        for particle in &bone.system.particles {
            let frame = particles::age_frame(particle.life, grid);
            let side = f32::from(grid);
            let corner = Vec2::new(f32::from(frame % grid), f32::from(frame / grid)) / side;
            quads.push(
                bolt_looks::world(particle.place),
                particle.size * s,
                particle.angle,
                (corner, 1.0 / side),
                [grey, grey, grey, 0.0],
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&*mesh) {
            // At the place of the creature it burns, each quad at its own depth from the root, as
            // the original draws the system after the creature it follows (#3458).
            quads.in_order(orders.borne_by(fire.target), place.translation);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Ends `fire`, its entity `entity`: a flame at the head gives its creature's gate back
/// (`0x5FC7FE`).
fn ends(commands: &mut Commands, entity: Entity, fire: &Burning, gates: &mut Gates) {
    if fire.index == HEAD {
        gates.0.remove(&fire.target);
    }
    commands.entity(entity).despawn();
}

/// The burning bones.
pub struct BurningBonesPlugin;

impl Plugin for BurningBonesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .init_resource::<Material>()
            .init_resource::<Gates>()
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
            )
            .add_systems(OnExit(AppState::InGame), |mut gates: ResMut<Gates>| {
                gates.0.clear();
            });
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// A world that makes the burnings of `asks`, each of an arrow or of the fire skin, on a
    /// creature at the origin, its head burning first by an arrow's where `head` says: the head
    /// burnings on it then, and the sounds played.
    fn burnt(head: bool, asks: &[bool]) -> (usize, usize) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .add_message::<crate::sfx::Play>()
            .init_resource::<Dice>()
            .init_resource::<Material>()
            .init_resource::<Gates>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<Mesh>>();
        let world = app.world_mut();
        let target = world.spawn(GlobalTransform::default()).id();
        // A blaze's flame at another bone holds no gate.
        world.spawn(Burning {
            bone: BurningBone::new(0.0, 0),
            target,
            index: 3,
            joint: None,
            mesh: Handle::default(),
        });
        let ask = |world: &mut World, arrow: bool| {
            world.spawn(Unmade {
                target,
                kind: if arrow { Kind::Arrow } else { Kind::Head },
            });
        };
        if head {
            ask(world, true);
            world.run_system_once(make).unwrap();
            world.resource_mut::<Messages<crate::sfx::Play>>().clear();
        }
        for &arrow in asks {
            ask(world, arrow);
        }
        world.run_system_once(make).unwrap();
        let heads = world
            .query::<&Burning>()
            .iter(world)
            .filter(|fire| fire.target == target && fire.index == HEAD)
            .count();
        let sounds = world.resource::<Messages<crate::sfx::Play>>().len();
        (heads, sounds)
    }

    #[test]
    fn an_arrows_burn_waits_on_an_arrows_alone_and_the_fire_skins_on_none() {
        // A creature ablaze takes an arrow's head burn and its sound.
        assert_eq!(burnt(false, &[true]), (1, 1));
        // One whose head an arrow burns takes no other arrow's, nor its sound.
        assert_eq!(burnt(true, &[true]), (1, 0));
        // Two arrows in one frame: one burn, one sound.
        assert_eq!(burnt(false, &[true, true]), (1, 1));
        // The fire skin burns its head whatever burns there, soundless.
        assert_eq!(burnt(true, &[false]), (2, 0));
    }

    #[test]
    fn a_flame_at_the_head_gives_its_creatures_gate_back_as_it_ends() {
        let mut world = World::new();
        world.init_resource::<Gates>();
        let target = world.spawn_empty().id();
        world.resource_mut::<Gates>().0.insert(target);
        let fire = |index| Burning {
            bone: BurningBone::new(0.0, 0),
            target,
            index,
            joint: None,
            mesh: Handle::default(),
        };
        for (index, held) in [(3, true), (HEAD, false)] {
            let entity = world.spawn_empty().id();
            let burning = fire(index);
            world
                .run_system_once(move |mut commands: Commands, mut gates: ResMut<Gates>| {
                    ends(&mut commands, entity, &burning, &mut gates);
                })
                .unwrap();
            assert_eq!(world.resource::<Gates>().0.contains(&target), held);
            assert!(world.get_entity(entity).is_err());
        }
    }

    #[test]
    fn blaze_all_ignites_every_existing_bone_without_rolling() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .add_message::<crate::sfx::Play>()
            .init_resource::<Dice>()
            .init_resource::<Material>()
            .init_resource::<Gates>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<Mesh>>();
        let world = app.world_mut();
        let bones = [0_usize, 1, 2, HEAD, 24, 49];
        let names: Vec<&str> = bones.iter().map(|&i| BONES[i]).collect();
        let target = world
            .spawn(GlobalTransform::default())
            .with_children(|children| {
                for &name in &names {
                    children.spawn((Name::new(name), GlobalTransform::default()));
                }
            })
            .id();
        blaze_all_in(world, target, 4.2);
        world.run_system_once(make).unwrap();
        let mut lit: Vec<usize> = world
            .query::<&Burning>()
            .iter(world)
            .filter(|fire| fire.target == target)
            .map(|fire| fire.index)
            .collect();
        lit.sort_unstable();
        let expected: Vec<usize> = (0..BONES.len())
            .filter(|&i| names.contains(&BONES[i]))
            .collect();
        assert_eq!(lit, expected);
    }
}
