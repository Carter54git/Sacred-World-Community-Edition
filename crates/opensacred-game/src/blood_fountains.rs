//! The blood fountains (908, `FX_BLOODFONTAIN`, #1964; docs/re/effects.md, "The blood
//! fountain"): under `[gameplay] violence`, the original's `VIOLENCE`, a creature that bleeds
//! spurts blood from one of five bones in one death of ten, and a creature that a strike's open
//! wound's roll holds for spurts it from one of the bones' table's first 45 (the part 100,
//! [`spurt_at_hit`], #3159), with `BLEEDING01` or `02` at it
//! (`opensacred_rules::particles::BloodFountain`). Its drops are drawn as the fires' billboards
//! (`fx`), laid over the frame by their alpha, turned, and tinted by the night as the light at
//! them tints them; they stay in the world while the fountain keeps to its bone. A save keeps a
//! creature's part and the bone it spurted from ([`SavedBlood`], #5098).

use std::collections::HashMap;

use bevy::prelude::*;
use opensacred_rules::particles::{self, BloodFountain};

use crate::frame::{Playing, Unpaused};
use crate::fx::{Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::npcs::{Dies, Talk};
use crate::settings::Settings;
use crate::sfx::{Of, Play, Roll};
use crate::spawning::Rng;
use crate::{bolt_looks, iso};

/// The creatures' gib sets by their type (`items.pak +0x6F`), read at the start.
#[derive(Resource, Default)]
pub(crate) struct Gibs(HashMap<u32, u8>);

impl Gibs {
    /// The gib set of a creature of the type `creature`, 0 (red) where the table has none.
    pub(crate) fn of(&self, creature: u32) -> u8 {
        self.0.get(&creature).copied().unwrap_or(0)
    }

    /// The gib sets `sets` by their creatures' types.
    #[cfg(test)]
    pub(crate) fn of_types(sets: impl IntoIterator<Item = (u32, u8)>) -> Self {
        Self(sets.into_iter().collect())
    }
}

/// The rate's factor of a fountain's sound as it starts, its base and its roll (the floats
/// `0x890E94` and `0x8907D8`, at `0x77BFCC`–`0x77BFF7` and `0x77C00D`–`0x77C038`, `playSFX` at
/// `0x77C04E`).
const SOUND_RATE: (f32, Roll) = (0.4, Roll::Share(0.2));

/// The fountains' dice: the deaths' rolls, the parts, the sounds and the drops.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x908))
    }
}

/// The bone a creature's fountain spurted from (`+0xB0` bits `0x20` to `0x200`, `0x4E87E0`), over
/// which its body's puddle lies (`bodies`, #2516).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Bled(pub(crate) &'static str);

/// The part of six that a creature's deaths spurt from (`+0x574`), its bone
/// [`particles::BLOOD_BONES`]'s at it, the sixth none: rolled once for the creature, at its first
/// death that spurts, which the original rolls as it makes the creature (`0x52DFA1`).
#[derive(Component, Clone, Copy, Debug)]
struct BloodPart(u32);

/// A creature's blood as a save keeps it (#5098), as the original's creature's record keeps
/// `+0x574` and `+0xB0` (docs/re/saves.md, "A creature's record"): its part ([`BloodPart`]) and
/// the bone that its fountain spurted from ([`Bled`]), by its index in
/// [`particles::BLOOD_BONES`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SavedBlood {
    /// Its part of six, none before its first death that spurts.
    pub part: Option<u32>,
    /// The index of the bone that it spurted from, none before it spurts.
    pub bled: Option<u32>,
}

/// The blood of the creature `entity` as a save keeps it, none where it has neither a part nor a
/// bone that spurted.
pub(crate) fn blood_of(world: &World, entity: Entity) -> Option<SavedBlood> {
    let part = world.get::<BloodPart>(entity).map(|part| part.0);
    let bled = world.get::<Bled>(entity).and_then(|bled| {
        let index = particles::BLOOD_BONES
            .iter()
            .position(|&bone| bone == bled.0)?;
        u32::try_from(index).ok()
    });
    (part.is_some() || bled.is_some()).then_some(SavedBlood { part, bled })
}

/// Gives the creature `creature` a loaded save's blood, taking away the blood it had.
pub(crate) fn blood_again(creature: &mut EntityWorldMut<'_>, saved: Option<SavedBlood>) {
    creature.remove::<(BloodPart, Bled)>();
    let Some(saved) = saved else {
        return;
    };
    if let Some(part) = saved.part {
        creature.insert(BloodPart(part));
    }
    let bone = saved
        .bled
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| particles::BLOOD_BONES.get(index));
    if let Some(&bone) = bone {
        creature.insert(Bled(bone));
    }
}

/// The fountains of the part 100 that a strike's open wounds' rolls call at `creature`
/// (`fight::wound`), to start with the violence on ([`spurt_hits`]).
#[derive(Component)]
struct HitSpurts {
    creature: Entity,
    count: u8,
}

/// Asks `count` fountains of the part 100 at `creature`, which a strike's open wounds' rolls
/// call (`0x4E87E0(100, 1)`, docs/re/effects.md, "The blood fountain").
pub(crate) fn spurt_at_hit(commands: &mut Commands, creature: Entity, count: u8) {
    commands.spawn((
        HitSpurts { creature, count },
        DespawnOnExit(AppState::InGame),
    ));
}

/// The drops' material, made at the first fountain; none where the texture is missing.
#[derive(Resource, Default)]
struct Material(Option<Option<Handle<crate::fx::Effect>>>);

/// A fountain that spurts: its drops in the frame of its entity's place, where its creature fell,
/// the bone it keeps to and the mesh its drops go into.
#[derive(Component)]
struct Fountain {
    fountain: BloodFountain,
    /// Its creature and the name of the bone it keeps to, by which a load finds it again.
    creature: Entity,
    bone_name: &'static str,
    bone: Entity,
    mesh: Handle<Mesh>,
}

/// A fountain as a save keeps it (#3812, the epic #3753): its creature by its name, its bone's
/// name, where its creature fell and its drops; a load makes it again at its creature's bone,
/// else its root, spurting on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedFountain {
    #[serde(with = "crate::names::required")]
    creature: Entity,
    #[serde(with = "opensacred_rules::particles::statics")]
    bone: opensacred_rules::particles::statics::Name,
    at: Vec3,
    fountain: BloodFountain,
}

impl bevy::ecs::entity::MapEntities for SavedFountain {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.creature = mapper.get_mapped(self.creature);
    }
}

/// The fountains in `world` as a save keeps them (#3812).
pub(crate) fn saved(world: &mut World) -> Vec<SavedFountain> {
    let mut fountains = world.query::<(&Fountain, &Transform)>();
    fountains
        .iter(world)
        .map(|(fountain, at)| SavedFountain {
            creature: fountain.creature,
            bone: fountain.bone_name,
            at: at.translation,
            fountain: fountain.fountain.clone(),
        })
        .collect()
}

/// Makes a loaded save's fountains again (#3812); one whose creature the load finds not is left
/// out.
pub(crate) fn again(world: &mut World, fountains: Vec<SavedFountain>) {
    if fountains.is_empty() {
        return;
    }
    if let Err(e) = world.run_system_cached_with(fountains_again, fountains) {
        warn!("blood fountains: the saved fountains are not made: {e}");
    }
}

/// Makes the saved fountains `fountains` again ([`again`]).
fn fountains_again(
    In(fountains): In<Vec<SavedFountain>>,
    mut commands: Commands,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for saved in fountains {
        let Some(creature) = crate::names::found(Some(saved.creature)) else {
            continue;
        };
        let bone = crate::making::bone_entity(creature, &[saved.bone], &children, (&bones, &worn))
            .unwrap_or(creature);
        commands.spawn((
            Fountain {
                fountain: saved.fountain,
                creature,
                bone_name: saved.bone,
                bone,
                mesh: meshes.add(empty()),
            },
            Transform::from_translation(saved.at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Reads the gib sets off the assets' tables at the start; without them every creature bleeds
/// red.
fn read(mut commands: Commands, data: Option<Res<Data>>) {
    let Some(data) = data else {
        return;
    };
    match data.0.tables.items() {
        Ok(items) => commands.insert_resource(Gibs(
            items
                .iter()
                .map(|item| (item.slot, item.gib_set()))
                .collect(),
        )),
        Err(e) => warn!("blood fountains: no gib sets: {e:#}"),
    }
}

/// Starts a fountain at each creature that dies and bleeds, with the violence on (`0x53F37C`):
/// none with a dialogue (`+0x245`), none that follows the hero (its master the local player), none
/// kept to rise again ([`crate::npcs::RisesAgain`], `+0x2B7` bit 8); the hero as any creature, of
/// its type, the class 1 and its gib set, so that the heroes' types 1 to 7 bleed none
/// (`0x4281F0`) and the Dwarf (8) and the Daemon (9) spurt (#3401); in one case of ten
/// (`0x53F38F`), three of ten for one of the second knock-down's mark, which a death by a combat
/// art's strike gives it (`fight::KnockMarks`, #3673), at the bone of its part ([`BloodPart`]),
/// the sixth none, and none once its head has spurted ([`Bled`] of the head, `+0xB0` bit `0x20`,
/// `0x4E8823`). A hero's rise clears none of `+0xB0`'s bits, so that its later fountains spurt
/// from its part's bone and its later puddles lie under it (`bodies`). Where its model lacks that
/// bone, its sound plays and none shows, as the original's lies at the world's origin
/// (docs/re/effects.md, "The blood fountain").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn spurt(
    mut commands: Commands,
    settings: Option<Res<Settings>>,
    (gibs, hero): (Option<Res<Gibs>>, Option<Res<crate::hero::Hero>>),
    dying: Query<
        (
            Entity,
            Option<&crate::ai::Mind>,
            &GlobalTransform,
            (
                Has<crate::hero::Body>,
                (Option<&Bled>, Option<&BloodPart>),
                Has<crate::fight::Downed>,
                Option<&crate::fight::KnockMarks>,
            ),
            &Dies,
            Option<&crate::npcs::ScriptClip>,
        ),
        (
            Added<Dies>,
            Without<Talk>,
            Without<crate::followers::Follower>,
            Without<crate::npcs::RisesAgain>,
        ),
    >,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut dice, mut sounds, mut meshes): (ResMut<Dice>, MessageWriter<Play>, ResMut<Assets<Mesh>>),
) {
    if !settings.is_some_and(|settings| settings.gameplay.violence) {
        return;
    }
    for (entity, mind, at, (is_hero, (bled, part), downed, marks), dies, clip) in &dying {
        // Dead in its knock-down's fall, or a creature in any dying clip it plays, it is asked no
        // clip and its fountain is not rolled (`0x53EF2A`, #3465, #4397); dead suddenly, it never
        // reaches the dead state that rolls it (`0x52F3C3`, #4044).
        if downed || dies.sudden || clip.is_some_and(crate::npcs::ScriptClip::dying) {
            continue;
        }
        let (creature, class) = match (mind, is_hero) {
            (_, true) => (
                hero.as_deref().map_or(0, |hero| hero.creature),
                opensacred_rules::minds::HEROES,
            ),
            (Some(mind), false) => (mind.creature, mind.class),
            (None, false) => continue,
        };
        let set = gibs.as_ref().map_or(0, |gibs| gibs.of(creature));
        let marked = marks.is_some_and(|marks| marks.second());
        if !particles::bleeds(creature, class, set)
            || !particles::spurts_at_death(&mut dice.0, marked)
        {
            continue;
        }
        if bled.is_some_and(|bled| bled.0 == particles::BLOOD_BONES[0]) {
            continue;
        }
        let part = match part {
            Some(part) => part.0,
            None => {
                let part = dice.0.below(particles::BLOOD_PARTS);
                commands.entity(entity).insert(BloodPart(part));
                part
            }
        };
        let Some(&name) = usize::try_from(part)
            .ok()
            .and_then(|part| particles::BLOOD_BONES.get(part))
        else {
            continue;
        };
        debug!("blood fountains: {entity}, a {creature} of the set {set}, bleeds from its {name}");
        commands.entity(entity).insert(Bled(name));
        match crate::making::bone_entity(entity, &[name], &children, (&bones, &worn)) {
            Some(bone) => {
                commands.spawn((
                    Fountain {
                        fountain: BloodFountain::new(set),
                        creature: entity,
                        bone_name: name,
                        bone,
                        mesh: meshes.add(empty()),
                    },
                    Transform::from_translation(at.translation()),
                    Visibility::default(),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            None => debug!("blood fountains: {entity} has no {name}; its fountain shows nothing"),
        }
        sounds.write(Play {
            sound: Of::Id(particles::blood_sound(&mut dice.0)),
            at: Some(entity),
            rate: SOUND_RATE,
        });
    }
}

/// Starts the fountains of the part 100 that the strikes call, with the violence on
/// (`0x4E8C54`–`0x4E8CFA`): each at the creature's place, at a bone of the bones' table's first 45
/// rolled anew (`rand() % 45`), in its gib set's colour, with no test of who bleeds; none once the
/// creature's head has spurted ([`Bled`] of the head, `+0xB0` bit `0x20`). Where its model
/// lacks the bone rolled, its sound plays and none shows, as the original's lies at the world's
/// origin, far from every sector (docs/re/effects.md, "The blood fountain").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn spurt_hits(
    mut commands: Commands,
    asked: Query<(Entity, &HitSpurts)>,
    settings: Option<Res<Settings>>,
    (gibs, hero): (Option<Res<Gibs>>, Option<Res<crate::hero::Hero>>),
    creatures: Query<(
        &GlobalTransform,
        Option<&crate::ai::Mind>,
        Has<crate::hero::Body>,
        Option<&Bled>,
    )>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut dice, mut sounds, mut meshes): (ResMut<Dice>, MessageWriter<Play>, ResMut<Assets<Mesh>>),
) {
    let violence = settings.is_some_and(|settings| settings.gameplay.violence);
    for (marker, &HitSpurts { creature, count }) in &asked {
        commands.entity(marker).despawn();
        if !violence {
            continue;
        }
        let Ok((at, mind, is_hero, bled)) = creatures.get(creature) else {
            continue;
        };
        if bled.is_some_and(|bled| bled.0 == particles::BLOOD_BONES[0]) {
            continue;
        }
        let kind = match (mind, is_hero) {
            (_, true) => hero.as_deref().map_or(0, |hero| hero.creature),
            (Some(mind), false) => mind.creature,
            (None, false) => continue,
        };
        let set = gibs.as_ref().map_or(0, |gibs| gibs.of(kind));
        for _ in 0..count {
            let roll = dice.0.below(particles::HIT_BLOOD_BONES);
            let Some(names) = usize::try_from(roll)
                .ok()
                .and_then(|index| crate::beams::BONES.get(index..=index))
            else {
                continue;
            };
            debug!(
                "blood fountains: {creature} spurts at a hit from its {}",
                names[0]
            );
            match crate::making::bone_entity(creature, names, &children, (&bones, &worn)) {
                Some(bone) => {
                    commands.spawn((
                        Fountain {
                            fountain: BloodFountain::new(set),
                            creature,
                            bone_name: names[0],
                            bone,
                            mesh: meshes.add(empty()),
                        },
                        Transform::from_translation(at.translation()),
                        Visibility::default(),
                        DespawnOnExit(AppState::InGame),
                    ));
                }
                None => debug!(
                    "blood fountains: {creature} has no {}; its fountain shows nothing",
                    names[0]
                ),
            }
            sounds.write(Play {
                sound: Of::Id(particles::blood_sound(&mut dice.0)),
                at: Some(creature),
                rate: SOUND_RATE,
            });
        }
    }
}

/// Gives each new fountain the drops' material, in the world's camera, which the night tints.
fn make(
    mut commands: Commands,
    fountains: Query<(Entity, &Fountain), Without<Children>>,
    data: Option<Res<Data>>,
    assets: Res<AssetServer>,
    (mut material, mut materials): (ResMut<Material>, ResMut<Assets<crate::fx::Effect>>),
) {
    for (entity, fountain) in &fountains {
        let made = material
            .0
            .get_or_insert_with(|| {
                let image = data.as_ref().and_then(|data| {
                    particle_texture(&data.0.assets, &assets, particles::BLOOD_TEXTURE)
                });
                if image.is_none() {
                    warn!(
                        "blood fountains: no texture {}; they are not drawn",
                        particles::BLOOD_TEXTURE
                    );
                }
                image.map(|image| {
                    materials.add(crate::fx::among_objects(particle_material(
                        image,
                        AlphaMode::Blend,
                    )))
                })
            })
            .clone();
        let Some(made) = made else {
            continue;
        };
        commands.entity(entity).with_children(|parts| {
            parts.spawn((
                Mesh3d(fountain.mesh.clone()),
                MeshMaterial3d(made),
                Transform::default(),
                bevy::camera::visibility::NoFrustumCulling,
            ));
        });
    }
}

/// Runs each fountain a frame on at its bone (`0x77BA90`): its drops leave along the bone's
/// axis, its own `x`, and die on the ground where the creature fell; a fountain ends as its
/// strength runs out, or as its bone goes.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut fountains: Query<(Entity, &mut Fountain, &Transform)>,
    places: Query<&GlobalTransform>,
    (mut dice, mut meshes, orders): (ResMut<Dice>, ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut fountain, transform) in &mut fountains {
        let Ok(bone) = places.get(fountain.bone) else {
            commands.entity(entity).despawn();
            continue;
        };
        let origin = transform.translation;
        let to = bolt_looks::models(bone.translation() - origin);
        let axis = Vec3::from(bolt_looks::models(bone.affine().transform_vector3(Vec3::X)))
            .normalize_or_zero();
        let Fountain {
            fountain: system,
            mesh,
            ..
        } = &mut *fountain;
        system.update(dt, to, (axis.to_array(), 0.0), &mut dice.0);
        if system.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut quads = Quads::default();
        for particle in &system.system.particles {
            quads.push(
                bolt_looks::world(particle.place),
                particle.size * iso::MODEL_SCALE,
                particle.angle,
                (Vec2::ZERO, 1.0),
                system.ramp.at(particle.life),
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&*mesh) {
            // At its object's place in the order, as the original draws the system (#2188).
            quads.in_order(orders.at(origin), origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The blood fountains of the creatures' deaths and of the strikes' open wounds.
pub struct BloodFountainsPlugin;

impl Plugin for BloodFountainsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .init_resource::<Material>()
            .add_systems(Startup, read)
            .add_systems(
                Update,
                (spurt, spurt_hits, make, run)
                    .chain()
                    .after(crate::frame::Step::Models)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// A creature's type that bleeds, and its class.
    const KIND: (u32, u8) = (76, 2);

    /// A world with the violence on, the fountains' dice of a seed of their own.
    fn world() -> World {
        let mut world = World::new();
        let mut settings = Settings::default();
        settings.gameplay.violence = true;
        world.insert_resource(settings);
        world.insert_resource(Dice(Rng::of(0, 0, 0x908)));
        world.init_resource::<Messages<Play>>();
        world.init_resource::<Assets<Mesh>>();
        world
    }

    /// A creature that bleeds red, with the five parts' bones.
    fn bleeder(world: &mut World) -> Entity {
        let creature = world
            .spawn((
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], KIND),
                GlobalTransform::default(),
            ))
            .id();
        for name in particles::BLOOD_BONES {
            let bone = world
                .spawn((Name::new(name), GlobalTransform::default()))
                .id();
            world.entity_mut(creature).add_child(bone);
        }
        creature
    }

    /// The bones of the fountains that `creature`'s `deaths` deaths started, each death its own
    /// run of [`spurt`].
    fn deaths(world: &mut World, creature: Entity, deaths: usize) -> Vec<&'static str> {
        let mut bones = Vec::new();
        for _ in 0..deaths {
            world.entity_mut(creature).insert(Dies::default());
            world.run_system_once(spurt).unwrap();
            world.entity_mut(creature).remove::<Dies>();
            let started: Vec<_> = world
                .query::<(Entity, &Fountain)>()
                .iter(world)
                .map(|(fountain, of)| (fountain, of.bone_name))
                .collect();
            for (fountain, bone) in started {
                world.despawn(fountain);
                bones.push(bone);
            }
        }
        bones
    }

    #[test]
    fn a_creature_spurts_from_one_part_rolled_once_the_sixth_none() {
        let mut world = world();
        let mut parts = [0; 6];
        for _ in 0..40 {
            let creature = bleeder(&mut world);
            let bones = deaths(&mut world, creature, 60);
            let part = world.get::<BloodPart>(creature).map(|part| part.0);
            match part.and_then(|part| particles::BLOOD_BONES.get(usize::try_from(part).unwrap())) {
                // Its head spurts once, as below; its other bones at each death that spurts.
                Some(&head) if head == particles::BLOOD_BONES[0] => assert_eq!(bones, [head]),
                Some(&bone) => assert!(!bones.is_empty() && bones.iter().all(|&b| b == bone)),
                None => assert!(bones.is_empty()),
            }
            if let Some(part) = part {
                parts[usize::try_from(part).unwrap()] += 1;
            }
        }
        // Each part rolled among the forty, the sixth too.
        assert!(parts.iter().all(|&count| count > 0), "{parts:?}");
    }

    #[test]
    fn a_save_keeps_a_creatures_part_and_the_bone_it_spurted_from() {
        let mut world = world();
        let creature = bleeder(&mut world);
        assert_eq!(blood_of(&world, creature), None);
        world
            .entity_mut(creature)
            .insert((BloodPart(0), Bled(particles::BLOOD_BONES[0])));
        let blood = blood_of(&world, creature);
        assert_eq!(
            blood,
            Some(SavedBlood {
                part: Some(0),
                bled: Some(0)
            })
        );
        let text = crate::saves::text_of(&blood).unwrap();
        let read: Option<SavedBlood> = ron::from_str(&text).unwrap();
        // A loaded creature whose head spurted spurts no more, as before the save.
        let loaded = bleeder(&mut world);
        world.entity_mut(loaded).insert(BloodPart(3));
        blood_again(&mut world.entity_mut(loaded), read);
        assert_eq!(blood_of(&world, loaded), blood);
        assert_eq!(deaths(&mut world, loaded, 100), [] as [&str; 0]);
        // One of a part not yet spurted spurts from its part's bone, which its puddle lies under.
        let part = bleeder(&mut world);
        blood_again(
            &mut world.entity_mut(part),
            Some(SavedBlood {
                part: Some(2),
                bled: None,
            }),
        );
        let bones = deaths(&mut world, part, 100);
        assert!(!bones.is_empty() && bones.iter().all(|&bone| bone == particles::BLOOD_BONES[2]));
        assert_eq!(
            world.get::<Bled>(part).map(|bled| bled.0),
            Some(particles::BLOOD_BONES[2])
        );
        // A save of no blood takes away what the creature had.
        blood_again(&mut world.entity_mut(part), None);
        assert_eq!(blood_of(&world, part), None);
    }

    #[test]
    fn a_death_on_a_bone_missing_shows_no_fountain_and_plays_its_sound() {
        // The start plays its sound at the object (`0x77C04E`) and asks no bone, which the draw
        // alone looks up (`0x5B6730`); the maker sets its part's bit of `+0xB0` all the same.
        let mut world = world();
        let creature = world
            .spawn((
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], KIND),
                GlobalTransform::default(),
                BloodPart(1),
            ))
            .id();
        assert_eq!(deaths(&mut world, creature, 100), [] as [&str; 0]);
        let played: Vec<_> = world.resource_mut::<Messages<Play>>().drain().collect();
        assert!(!played.is_empty());
        assert!(played.iter().all(|play| play.at == Some(creature)));
        assert_eq!(
            world.get::<Bled>(creature).map(|bled| bled.0),
            Some(particles::BLOOD_BONES[1])
        );
    }

    #[test]
    fn a_creature_of_the_sixth_part_never_spurts() {
        let mut world = world();
        let creature = bleeder(&mut world);
        world.entity_mut(creature).insert(BloodPart(5));
        assert_eq!(deaths(&mut world, creature, 100), [] as [&str; 0]);
    }

    #[test]
    fn a_head_that_spurted_spurts_no_more() {
        let mut world = world();
        let creature = bleeder(&mut world);
        world
            .entity_mut(creature)
            .insert((BloodPart(0), Bled(particles::BLOOD_BONES[0])));
        assert_eq!(deaths(&mut world, creature, 100), [] as [&str; 0]);
        // A creature of the head's part spurts from it at one death alone.
        let fresh = bleeder(&mut world);
        world.entity_mut(fresh).insert(BloodPart(0));
        assert_eq!(deaths(&mut world, fresh, 100), [particles::BLOOD_BONES[0]]);
    }

    #[test]
    fn a_creature_kept_to_rise_spurts_none() {
        let mut world = world();
        let creature = bleeder(&mut world);
        world
            .entity_mut(creature)
            .insert((BloodPart(1), crate::npcs::RisesAgain));
        assert_eq!(deaths(&mut world, creature, 100), [] as [&str; 0]);
        // Its mark taken, it spurts from its part's bone.
        world
            .entity_mut(creature)
            .remove::<crate::npcs::RisesAgain>();
        let bones = deaths(&mut world, creature, 100);
        assert!(!bones.is_empty() && bones.iter().all(|&bone| bone == particles::BLOOD_BONES[1]));
    }

    /// A creature of the type and the class `kind` at `at`, with a bone of each of `names` lying
    /// 60 over it.
    fn struck(world: &mut World, kind: (u32, u8), at: Vec3, names: &[&'static str]) -> Entity {
        let creature = world
            .spawn((
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], kind),
                GlobalTransform::from_translation(at),
            ))
            .id();
        for &name in names {
            let bone = world
                .spawn((
                    Name::new(name),
                    GlobalTransform::from_translation(at + Vec3::Y * 60.0),
                ))
                .id();
            world.entity_mut(creature).add_child(bone);
        }
        creature
    }

    /// A fountain started: its creature, its bone, its place and its ramp.
    type Started = (Entity, &'static str, Vec3, particles::Ramp);

    /// A sound played: its id and where.
    type Played = (u32, Option<Entity>);

    /// The fountains that `count` fountains of the part 100 asked at `creature` started and the
    /// sounds they played, the fountains taken away.
    fn hit(world: &mut World, creature: Entity, count: u8) -> (Vec<Started>, Vec<Played>) {
        let marker = world.spawn(HitSpurts { creature, count }).id();
        world.run_system_once(spurt_hits).unwrap();
        assert!(world.get_entity(marker).is_err(), "the ask is spent");
        let started: Vec<_> = world
            .query::<(Entity, &Fountain, &Transform)>()
            .iter(world)
            .map(|(entity, of, at)| {
                (
                    entity,
                    (
                        of.creature,
                        of.bone_name,
                        at.translation,
                        of.fountain.ramp.clone(),
                    ),
                )
            })
            .collect();
        let mut fountains = Vec::new();
        for (entity, fountain) in started {
            world.despawn(entity);
            fountains.push(fountain);
        }
        let sounds = world
            .resource_mut::<Messages<Play>>()
            .drain()
            .map(|play| match play.sound {
                Of::Id(id) => (id, play.at),
                Of::Profile(..) => panic!("a blood fountain plays a sound of its id"),
            })
            .collect();
        (fountains, sounds)
    }

    #[test]
    fn a_hit_spurts_its_count_at_the_creatures_place_from_bones_of_the_tables_first_45() {
        // `0x4E8C54`–`0x4E8CFA` (docs/re/effects.md, "The blood fountain"): each at the
        // creature's place, of the bone `rand() % 45`, setting no bit of `+0xB0`, and
        // `BLEEDING01` or `02` at the object.
        let mut world = world();
        let at = Vec3::new(100.0, 0.0, 50.0);
        let creature = struck(&mut world, KIND, at, &crate::beams::BONES);
        let (fountains, sounds) = hit(&mut world, creature, 3);
        assert_eq!(fountains.len(), 3);
        assert_eq!(sounds.len(), 3);
        let red = BloodFountain::new(0).ramp;
        for (of, _, place, ramp) in &fountains {
            assert_eq!((*of, *place), (creature, at));
            assert_eq!(*ramp, red);
        }
        for (sound, played_at) in sounds {
            assert!(particles::BLOOD_SOUNDS.contains(&sound), "{sound}");
            assert_eq!(played_at, Some(creature));
        }
        assert!(world.get::<Bled>(creature).is_none());
        // Many hits roll every name of the first 45, the five parts' bones and the others alike,
        // and none of the table's last five.
        let mut rolled = std::collections::HashSet::new();
        for _ in 0..3 {
            let (fountains, _) = hit(&mut world, creature, 200);
            assert_eq!(fountains.len(), 200);
            rolled.extend(fountains.into_iter().map(|(_, bone, ..)| bone));
        }
        let first: std::collections::HashSet<&str> =
            crate::beams::BONES[..45].iter().copied().collect();
        assert_eq!(rolled, first);
        assert!(
            crate::beams::BONES[45..]
                .iter()
                .all(|bone| !first.contains(bone))
        );
    }

    #[test]
    fn a_hit_spurts_from_whoever_it_strikes_in_its_gib_sets_colour() {
        // `0x4E8C54` calls no test of who bleeds (`0x4281F0`'s one caller is the death): an
        // undead of the green set spurts at a hit, where its death never spurts.
        let mut world = world();
        let undead = (KIND.0, 5);
        assert!(!particles::bleeds(undead.0, undead.1, 1));
        world.insert_resource(Gibs::of_types([(KIND.0, 1)]));
        let creature = struck(&mut world, undead, Vec3::ZERO, &crate::beams::BONES);
        let (fountains, _) = hit(&mut world, creature, 2);
        assert_eq!(fountains.len(), 2);
        let green = BloodFountain::new(1).ramp;
        assert!(fountains.iter().all(|(.., ramp)| *ramp == green));
        // The hero of the type 1, which bleeds none at its death, as any creature, of its type.
        world.insert_resource(crate::hero::Hero::new(
            String::new(),
            Default::default(),
            Vec3::ZERO,
        ));
        assert!(!particles::bleeds(1, opensacred_rules::minds::HEROES, 0));
        let hero = world
            .spawn((crate::hero::Body::standing(), GlobalTransform::default()))
            .id();
        let bone = world
            .spawn((Name::new(PARTICLE_BONE), GlobalTransform::default()))
            .id();
        world.entity_mut(hero).add_child(bone);
        let (fountains, _) = hit(&mut world, hero, 255);
        assert!(!fountains.is_empty());
        assert!(
            fountains
                .iter()
                .all(|&(of, bone, ..)| of == hero && bone == PARTICLE_BONE)
        );
    }

    /// A name that the bones' table holds twice among its first 45, at 5 and 8.
    const PARTICLE_BONE: &str = "bip01_particle01";

    #[test]
    fn a_hit_spurts_none_without_the_violence_once_the_head_spurted_or_on_a_bone_missing() {
        // `0x4E87E0`: nothing unless `VIOLENCE` is 1, nothing once `+0xB0` has `0x20`; and where
        // the model lacks the bone rolled the original's system lies at the world's origin and
        // shows nothing (`0x5A9C66`, `0x5A9F42`), its sound played all the same (`0x77C04E`).
        let mut world = world();
        let creature = struck(&mut world, KIND, Vec3::ZERO, &crate::beams::BONES);
        world.resource_mut::<Settings>().gameplay.violence = false;
        let (fountains, sounds) = hit(&mut world, creature, 5);
        assert!(fountains.is_empty() && sounds.is_empty());
        world.resource_mut::<Settings>().gameplay.violence = true;
        world
            .entity_mut(creature)
            .insert(Bled(particles::BLOOD_BONES[0]));
        let (fountains, sounds) = hit(&mut world, creature, 5);
        assert!(fountains.is_empty() && sounds.is_empty());
        // Another bone that spurted at a death stops nothing.
        world
            .entity_mut(creature)
            .insert(Bled(particles::BLOOD_BONES[1]));
        assert_eq!(hit(&mut world, creature, 5).0.len(), 5);
        // A model of one bone of the 45 spurts from it alone, at its rolls of it.
        let lone = struck(&mut world, KIND, Vec3::ZERO, &[PARTICLE_BONE]);
        let (fountains, sounds) = hit(&mut world, lone, 255);
        assert!(
            !fountains.is_empty() && fountains.len() < 50,
            "{}",
            fountains.len()
        );
        assert_eq!(sounds.len(), 255);
        assert!(fountains.iter().all(|&(_, bone, ..)| bone == PARTICLE_BONE));
    }
}
