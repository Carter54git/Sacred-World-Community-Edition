//! The plant cages' looks (849, `FX_PLANTCAGE`, #1092; docs/re/effects.md, "The plant cage"): each
//! cage about a held creature, the Wood Elf's spell 40 (`spells`), a creature's at the hero
//! (`creature_casts`), the crab queen's (`spits`) or the ten of the hero's set 60 (`attack`, held
//! by [`hold`]), is a vine of dots facing the camera
//! from the creature's neck down to a base point on the ground within 50 of it, growing from the
//! ground up over 0.667 s, swaying as its waves run down it, seven spurs from its bends and a glow
//! flat on the ground at its base, all added by their alpha in its colour, green a hero's and blue
//! a creature's, untinted by the night, and its light at its base
//! (`opensacred_rules::particles::PlantCage`). Grown, the first cage of a cast holds its creature
//! for the hold's seconds (its action 7, `0x5B5CC8`; #3166), as long as the cages stand; after the
//! hold they sink as they rose. Every fifth cage of a cast plays `HELF_PFLANZENKONTROLLE` as it
//! comes.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, PlantCage};
use opensacred_rules::spells::{THORNS_SOUND, THORNS_SOUNDED};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;
use crate::spawning::Rng;

/// The bone a cage stands at (3), else its creature's root.
const NECK: [&str; 1] = [crate::making::NECK];

/// A cage to make about its creature ([`make`]): whose it is (a creature's whatever its target's
/// height, docs/decisions/drawing.md, "Creature's cage a creature's at any height"), its hold's
/// seconds, whether it sounds, and whether it holds its creature as it has grown (the first of a
/// cast).
#[derive(Component)]
struct Unmade {
    target: Entity,
    hero: bool,
    seconds: f32,
    sounded: bool,
    holds: bool,
}

/// A cage that stands: its creature, its look, its base point in the world, the meshes of its
/// dots and of its glow, and the seconds of the hold that it gives once it has grown, until then.
#[derive(Component)]
struct Cage {
    target: Entity,
    /// Whether a hero's, of which its light's colour is.
    hero: bool,
    look: PlantCage,
    base: Vec3,
    meshes: [Handle<Mesh>; 2],
    hold: Option<f32>,
}

/// The cages' materials, made as first asked: the vine's dots' and the glow's.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; 2]>);

/// The cages' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x849))
    }
}

/// A cage as a save keeps it (#3776): its creature by its name, whether a hero's, its look and
/// the hold it gives once it has grown; a load makes it again about its creature, growing on as
/// it grew, with no sound.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedCage {
    #[serde(with = "crate::names::required")]
    target: Entity,
    hero: bool,
    look: PlantCage,
    hold: Option<f32>,
}

impl bevy::ecs::entity::MapEntities for SavedCage {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// The cages in `world` as a save keeps them (#3776).
pub(crate) fn saved(world: &mut World) -> Vec<SavedCage> {
    let mut cages = world.query::<&Cage>();
    cages
        .iter(world)
        .map(|cage| SavedCage {
            target: cage.target,
            hero: cage.hero,
            look: cage.look.clone(),
            hold: cage.hold,
        })
        .collect()
}

/// Makes a loaded save's cages again (#3776); those about a creature the load finds not are left
/// out.
pub(crate) fn again(world: &mut World, cages: Vec<SavedCage>) {
    for saved in cages {
        if crate::names::found(Some(saved.target)).is_none() {
            continue;
        }
        world.spawn((
            Unmade {
                target: saved.target,
                hero: saved.hero,
                seconds: saved.hold.unwrap_or(0.0),
                sounded: false,
                holds: saved.hold.is_some(),
            },
            crate::fx::Resumes(saved.look),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Makes `count` cages about `target` for its hold of `seconds`, a hero's or a creature's (the
/// event `0x49` each, `0x52634B`), every fifth sounding from the first; the first holds it once
/// it has grown.
pub(crate) fn cage(
    commands: &mut Commands,
    target: Entity,
    count: u32,
    (hero, seconds): (bool, f32),
) {
    cages(commands, target, count, (hero, seconds), true);
}

/// Makes `count` cages about `target` as [`cage`] does, none of them sounding: a swooping flyer's
/// pass's (`0x4E26F1`, `ai::pass_terror`).
pub(crate) fn cage_silently(
    commands: &mut Commands,
    target: Entity,
    count: u32,
    (hero, seconds): (bool, f32),
) {
    cages(commands, target, count, (hero, seconds), false);
}

/// Holds `target` by the plant cage for `seconds` (the cages' action 7, the effect 15 keyed by
/// the spell 40, docs/re/effects.md, "The plant cage"): its time's factor 0 freezes it in what it
/// does, an NPC's clips and gait (`npc_time`, `npcs::refit`), the hero as `hero_held` holds it.
fn hold(commands: &mut Commands, target: Entity, seconds: f32) {
    let effect = opensacred_rules::fight::Effect {
        id: opensacred_rules::fight::TIME,
        whole: 0,
        value: 0.0,
        art: u32::from(opensacred_rules::spells::CAGE),
        level: 0,
    };
    commands
        .entity(target)
        .entry::<crate::effects::Effects>()
        .or_default()
        .and_modify(move |mut effects| effects.add(effect, seconds));
}

fn cages(
    commands: &mut Commands,
    target: Entity,
    count: u32,
    (hero, seconds): (bool, f32),
    sounds: bool,
) {
    debug!("plant cages: {count} about {target} for {seconds} s");
    for index in 0..count {
        commands.spawn((
            Unmade {
                target,
                hero,
                seconds,
                sounded: sounds && index % THORNS_SOUNDED == 0,
                holds: index == 0,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each new cage its look at its creature's place on the ground, its meshes, its light at
/// its base and its sound (`0x799720`, `0x79A610`).
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<PlantCage>>)>,
    places: Query<&GlobalTransform>,
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
    mut sounds: MessageWriter<crate::sfx::PlayAt>,
) {
    for (entity, unmade, resumed) in &unmade {
        let Ok(at) = places.get(unmade.target) else {
            commands.entity(entity).despawn();
            continue;
        };
        let [dots, glow] = looks
            .0
            .get_or_insert_with(|| {
                [particles::PLANT_TEXTURE, particles::PLANT_GLOW_TEXTURE].map(|name| {
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("plant cages: no texture {name}; it is not drawn");
                    }
                    image.map(|image| effects.add(particle_material(image, AlphaMode::Add)))
                })
            })
            .clone();
        // A loaded cage grows on as it grew (#3776).
        let look = match resumed {
            Some(crate::fx::Resumes(look)) => look.clone(),
            None => PlantCage::new(unmade.seconds, unmade.hero, &mut dice.0),
        };
        let place = at.translation();
        let base = place + world(look.base);
        if unmade.sounded {
            sounds.write(crate::sfx::PlayAt {
                sound: crate::sfx::Of::Id(THORNS_SOUND),
                point: place,
                rate: (0.5, crate::sfx::Roll::None),
                factor: 1.0,
            });
        }
        let parts = [meshes.add(empty()), meshes.add(empty())];
        let mut made = commands.entity(entity);
        made.remove::<(Unmade, crate::fx::Resumes<PlantCage>)>()
            .insert((Transform::IDENTITY, Visibility::default()));
        for (mesh, material) in parts.iter().zip([dots, glow]) {
            if let Some(material) = material {
                made.with_child((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                ));
            }
        }
        // Its Direct3D light at its base, a hero's green, a creature's blue (`0x799E10`).
        let light = crate::fx_lights::PLANTS[usize::from(!unmade.hero)];
        made.commands().spawn(crate::fx_lights::light(
            light,
            crate::fx_lights::LOW,
            base,
            entity,
            (None, Vec3::ZERO),
        ));
        debug!("plant cages: a cage about {} from {base}", unmade.target);
        made.insert(Cage {
            target: unmade.target,
            hero: unmade.hero,
            look,
            base,
            meshes: parts,
            hold: unmade.holds.then_some(unmade.seconds),
        });
    }
}

/// Runs each cage a frame on (`0x799D30`, `0x799E10`): its dots facing the camera from its
/// creature's neck to its base, and its glow flat on the ground at its base, the first of a cast
/// holding its creature as it has grown; it goes once it is over, or with its creature.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut cages: Query<(Entity, &mut Cage)>,
    (places, children, bones, worn): (
        Query<&GlobalTransform>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut meshes, orders): (ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    for (entity, mut cage) in &mut cages {
        let cage = &mut *cage;
        let Ok(at) = places.get(cage.target) else {
            commands.entity(entity).despawn();
            continue;
        };
        cage.look.update(dt);
        if cage.look.grown()
            && let Some(seconds) = cage.hold.take()
        {
            debug!(
                "plant cages: grown, they hold {} for {seconds} s",
                cage.target
            );
            hold(&mut commands, cage.target, seconds);
        }
        if cage.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let neck = crate::making::bone(cage.target, &NECK, &children, (&bones, &worn))
            .unwrap_or(at.translation());
        let colour = cage.look.colour;
        let mut dots = Quads::default();
        for (point, half) in cage.look.dots(models(cage.base - neck)) {
            dots.push(
                neck + world(point),
                half * s,
                0.0,
                (Vec2::ZERO, 1.0),
                colour,
            );
        }
        let mut glow = Quads::default();
        let half = cage.look.glow() * s;
        if half > 0.0 {
            let ground = cage.base + Vec3::Y * crate::iso::GROUND_LIFT;
            let (a, d) = (across * half, down * half);
            glow.push_corners(
                [
                    ground - a - d,
                    ground + a - d,
                    ground + a + d,
                    ground - a + d,
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                colour,
            );
        }
        // At its creature's place, each quad at its own depth from the root, as the original
        // draws the system after the creature it holds (#3458).
        let order = orders.borne_by(cage.target);
        for (handle, mut quads) in cage.meshes.iter().zip([dots, glow]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.in_order(order, Vec3::ZERO);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The plant cages' looks.
pub struct PlantCagesPlugin;

impl Plugin for PlantCagesPlugin {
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

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn a_cast_holds_its_creature_once_its_first_cage_has_grown() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .add_systems(Update, run);
        let goblin = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(Vec3::ZERO))
            .id();
        let mut dice = Rng::of(6, 6, 2);
        // Two cages of a cast, the first holding for 2 s.
        for hold in [Some(2.0), None] {
            let look = PlantCage::new(2.0, true, &mut dice);
            app.world_mut().spawn(Cage {
                target: goblin,
                hero: true,
                look,
                base: Vec3::ZERO,
                meshes: [Handle::default(), Handle::default()],
                hold,
            });
        }
        let held = |app: &App| {
            app.world()
                .get::<crate::effects::Effects>(goblin)
                .map_or(0, |effects| {
                    effects
                        .list()
                        .iter()
                        .filter(|effect| effect.id == opensacred_rules::fight::TIME)
                        .count()
                })
        };
        // Free while its cages grow, 0.667 s; held once, by the first, as they have grown.
        for _ in 0..6 {
            app.update();
        }
        assert_eq!(held(&app), 0);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(held(&app), 1);
        let effects = app.world().get::<crate::effects::Effects>(goblin);
        assert!(
            effects.is_some_and(|effects| effects.holds_any(&[opensacred_rules::spells::CAGE]))
        );
    }

    #[test]
    fn a_cage_saved_grows_on_about_the_creature_of_its_name() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let goblin = app.world_mut().spawn(Named(Id::Born(4))).id();
        let look = PlantCage::new(3.0, true, &mut crate::seed::dice(1));
        app.world_mut().spawn(Cage {
            target: goblin,
            hero: true,
            look: look.clone(),
            base: Vec3::ZERO,
            meshes: [Handle::default(), Handle::default()],
            hold: Some(3.0),
        });
        let mut refs = Refs::default();
        let kept = mapped(
            saved(app.world_mut()),
            &mut Saving {
                world: app.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, Vec<SavedCage>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..3).map(|_| ()));
        let goblin = loaded.world_mut().spawn(Named(Id::Born(4))).id();
        let kept = mapped(
            kept,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        again(loaded.world_mut(), kept);
        let world = loaded.world_mut();
        let made: Vec<(Entity, bool, f32, bool, PlantCage)> = world
            .query::<(&Unmade, &crate::fx::Resumes<PlantCage>)>()
            .iter(world)
            .map(|(unmade, resumed)| {
                (
                    unmade.target,
                    unmade.holds,
                    unmade.seconds,
                    unmade.sounded,
                    resumed.0.clone(),
                )
            })
            .collect();
        assert_eq!(made, [(goblin, true, 3.0, false, look)]);
    }
}
