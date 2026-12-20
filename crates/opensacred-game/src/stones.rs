//! The flesh to stone's sight (822, `cParticleSystem_stoned`, #1092; docs/re/effects.md, "The flesh
//! to stone"): the creature that the stone holds, a hero's cast's or a creature's, stands in a block
//! of stone (`freeze_stone.grn` in its item's texture `FREEZE_STONE01`) at its feet, turned about
//! the upright at random, following it while the hold lasts (the flag `0x200`), and its model wears
//! the stone's skin as long (`skins`, the state 9).

use bevy::prelude::*;
use opensacred_rules::spawning::Rng;
use opensacred_rules::spells::{STONED_MODEL, STONED_TEXTURE};

use crate::frame::{Playing, Unpaused};
use crate::game::{AppState, Data};
use crate::iso;
use crate::npcs::Retexture;
use crate::skins::{Asked, Overlay};

/// A stone to make about its creature for its seconds ([`make`]).
#[derive(Component)]
struct Unmade {
    target: Entity,
    seconds: f32,
}

/// A stone that stands: its creature and its seconds left.
#[derive(Component)]
struct Stone {
    target: Entity,
    left: f32,
}

/// A stone's look as a save keeps it (#3778): its creature by its name and its seconds left.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedStone")]
pub struct SavedLook {
    #[serde(with = "crate::names::required")]
    target: Entity,
    left: f32,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// The looks in `world` as a save keeps them (#3778).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut stones = world.query::<&Stone>();
    stones
        .iter(world)
        .map(|stone| SavedLook {
            target: stone.target,
            left: stone.left,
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
                seconds: saved.left,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The stone's model and its texture, once looked for.
#[derive(Resource, Default)]
struct Looks(Option<(Option<String>, Option<String>)>);

/// The stones' turns' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x822))
    }
}

/// Holds `target` in stone for `seconds`: its block of stone, and its skin of stone (the action 7,
/// the event `0x109`).
pub(crate) fn stone(commands: &mut Commands, target: Entity, seconds: f32) {
    commands.spawn((Unmade { target, seconds }, DespawnOnExit(AppState::InGame)));
    commands
        .entity(target)
        .insert(Asked(Overlay::Stone, seconds));
}

/// Gives each new stone its model at its creature's feet, turned at random (`0x786120`), in the
/// stone's texture.
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade)>,
    places: Query<&GlobalTransform>,
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
) {
    for (entity, unmade) in &unmade {
        let (model, texture) = looks
            .0
            .get_or_insert_with(|| {
                let Some(data) = data.as_deref() else {
                    return (None, None);
                };
                let model = crate::npcs::model_files(&data.0.assets)
                    .ok()
                    .and_then(|files| files.get(STONED_MODEL).cloned());
                if model.is_none() {
                    warn!("stones: no {STONED_MODEL}; the stones are not drawn");
                }
                (
                    model,
                    crate::fx::texture_path(&data.0.assets, STONED_TEXTURE),
                )
            })
            .clone();
        let (Some(model), Ok(at)) = (model, places.get(unmade.target)) else {
            commands.entity(entity).despawn();
            continue;
        };
        // `rand()` / 32767 of a whole turn.
        let roll = dice.0.unit();
        let turn = roll * std::f32::consts::TAU;
        let mut made = commands.entity(entity);
        made.remove::<Unmade>().insert((
            crate::models::scene(&assets, &model),
            Transform::from_translation(at.translation())
                .with_rotation(iso::model_turn(turn))
                .with_scale(Vec3::splat(iso::MODEL_SCALE)),
            crate::models::Ordered::default(),
            Stone {
                target: unmade.target,
                left: unmade.seconds,
            },
        ));
        if let Some(texture) = &texture {
            made.insert(Retexture::load(&assets, texture));
        }
        debug!(
            "stones: {} stands in stone for {:.1} s",
            unmade.target, unmade.seconds
        );
    }
}

/// Keeps each stone at its creature's feet (`0x5A9C50`), and takes it off as its seconds end or its
/// creature goes (`0x786000`).
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut stones: Query<(Entity, &mut Stone, &mut Transform)>,
    places: Query<&GlobalTransform, Without<Stone>>,
) {
    for (entity, mut stone, mut transform) in &mut stones {
        stone.left -= time.delta_secs();
        let Ok(at) = places.get(stone.target) else {
            commands.entity(entity).despawn();
            continue;
        };
        if stone.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = at.translation();
    }
}

/// The flesh to stone's sight.
pub struct StonesPlugin;

impl Plugin for StonesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                (make, run)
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

    #[test]
    fn a_stone_saved_holds_on_the_creature_of_its_name_for_its_time_left() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let goblin = app.world_mut().spawn(Named(Id::Born(3))).id();
        app.world_mut().spawn(Stone {
            target: goblin,
            left: 1.75,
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
        let (refs, kept): (Refs, Vec<SavedLook>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..2).map(|_| ()));
        let goblin = loaded.world_mut().spawn(Named(Id::Born(3))).id();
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
        let made: Vec<(Entity, f32)> = world
            .query::<&Unmade>()
            .iter(world)
            .map(|unmade| (unmade.target, unmade.seconds))
            .collect();
        assert_eq!(made, [(goblin, 1.75)]);
    }
}
