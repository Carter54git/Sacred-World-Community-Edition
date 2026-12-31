//! The look of the gust 28 (#1092; docs/re/effects.md, "The gust"): about its bearer for its
//! seconds (`spells`), `cParticleSystem_twister` (826, `0x788B80`) circles 250 puffs of
//! `PARTICLE_CLOUD01` in the colour of the ground under it as it is made (`0x524DC2`,
//! `0x41BA00`), kept wherever its bearer goes, laid over by
//! their alpha and tinted by the light at them, their column rising to 100, and once its seconds
//! are over spinning faster and climbing for 2 s more (`opensacred_rules::particles::Twister`).

use bevy::camera::visibility::{NoFrustumCulling, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, Twister, argb};

use crate::frame::Playing;
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;

/// The puffs' texture.
const TEXTURE: &str = "PARTICLE_CLOUD01";

/// A gust's object to give its look: its bearer and its seconds (`spells::strikes_about`).
#[derive(Component)]
pub(crate) struct Look {
    pub bearer: Option<Entity>,
    pub seconds: f32,
}

/// A gust as a save keeps it (#3775): its puffs and column, its bearer by its name, its place
/// and its colour; a load makes it again there, blowing on as it blew.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedGust {
    twister: Twister,
    #[serde(with = "crate::names::optional")]
    bearer: Option<Entity>,
    place: Vec3,
    /// Its colour ([`Gust::colour`]), none in a save that kept none.
    #[serde(default)]
    colour: Option<u32>,
}

impl bevy::ecs::entity::MapEntities for SavedGust {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = self.bearer.map(|bearer| mapper.get_mapped(bearer));
    }
}

/// The gusts in `world` as a save keeps them (#3775).
pub(crate) fn saved(world: &mut World) -> Vec<SavedGust> {
    let mut gusts = world.query::<&Gust>();
    gusts
        .iter(world)
        .map(|gust| SavedGust {
            twister: gust.twister.clone(),
            bearer: gust.bearer,
            place: gust.place,
            colour: gust.colour,
        })
        .collect()
}

/// Makes a loaded save's gusts again (#3775).
pub(crate) fn again(world: &mut World, gusts: Vec<SavedGust>) {
    if gusts.is_empty() {
        return;
    }
    if let Err(e) = world.run_system_cached_with(gusts_again, gusts) {
        warn!("twisters: the saved gusts are not made: {e}");
    }
}

/// Makes the saved gusts `gusts` again ([`again`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn gusts_again(
    In(gusts): In<Vec<SavedGust>>,
    mut commands: Commands,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Material>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    let material = material(&mut made, data.as_deref(), &assets, &mut materials);
    for saved in gusts {
        spawn_gust(
            &mut commands,
            (material.clone(), meshes.add(empty())),
            (
                saved.twister,
                crate::names::found(saved.bearer),
                saved.place,
                saved.colour,
            ),
        );
    }
}

/// The gusts' material, made as the first gust shows; none where its texture is missing.
fn material(
    made: &mut Material,
    data: Option<&Data>,
    assets: &AssetServer,
    materials: &mut Assets<Effect>,
) -> Option<Handle<Effect>> {
    made.0
        .get_or_insert_with(|| {
            let image = data.and_then(|data| particle_texture(&data.0.assets, assets, TEXTURE));
            if image.is_none() {
                warn!("twisters: no texture {TEXTURE}; the gust is not drawn");
            }
            image.map(|image| {
                materials.add(crate::fx::among_objects(particle_material(
                    image,
                    AlphaMode::Blend,
                )))
            })
        })
        .clone()
}

/// Makes a gust of `twister` about `bearer` at `place` in the colour `colour`, of `material` in
/// `mesh`, tinted by the light at it: drawn with the world under the night's pass.
fn spawn_gust(
    commands: &mut Commands,
    (material, mesh): (Option<Handle<Effect>>, Handle<Mesh>),
    (twister, bearer, place, colour): (Twister, Option<Entity>, Vec3, Option<u32>),
) {
    let mut gust = commands.spawn((
        Gust {
            twister,
            bearer,
            place,
            colour,
            mesh: mesh.clone(),
        },
        Transform::IDENTITY,
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
    if let Some(material) = material {
        gust.with_child((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            NoFrustumCulling,
        ));
    }
}

/// A gust: its puffs and column, its bearer, its place, its colour, and its mesh.
#[derive(Component)]
struct Gust {
    twister: Twister,
    bearer: Option<Entity>,
    place: Vec3,
    /// The colour (ARGB) of the ground under it as it was made, which it keeps (`0x524D7E`,
    /// `0x788D90`): of its first frame for a gust of a save that kept none.
    colour: Option<u32>,
    mesh: Handle<Mesh>,
}

/// The colour (ARGB) of the ground's nature at `place` (`0x41BA00`), else the colour of none.
fn ground_colour(heights: &crate::terrain::Heights, place: Vec3) -> u32 {
    heights
        .nature(place.x, place.z)
        .and_then(|nature| particles::GROUND_COLOURS.get(usize::from(nature)))
        .copied()
        .unwrap_or(particles::NO_GROUND_COLOUR)
}

/// The puffs' material, made as the first gust blows; none where its texture is missing.
#[derive(Resource, Default)]
struct Material(Option<Option<Handle<Effect>>>);

/// The gusts' dice.
#[derive(Resource)]
struct Rolls(opensacred_rules::spawning::Rng);

impl Default for Rolls {
    fn default() -> Self {
        Self(crate::seed::dice(0x33A))
    }
}

/// Gives each new gust its look (`0x788D90`), an entity of its own that outlives its object, in
/// the colour of the ground under it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn show(
    mut commands: Commands,
    looks: Query<(&Look, &GlobalTransform), Added<Look>>,
    (mut rolls, heights): (ResMut<Rolls>, Res<crate::terrain::Heights>),
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Material>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (look, place) in &looks {
        let material = material(&mut made, data.as_deref(), &assets, &mut materials);
        spawn_gust(
            &mut commands,
            (material, meshes.add(empty())),
            (
                Twister::new(look.seconds, &mut rolls.0),
                look.bearer,
                place.translation(),
                Some(ground_colour(&heights, place.translation())),
            ),
        );
    }
}

/// Runs each gust a frame on (`0x7888E0`, `0x788B80`) about its bearer, in its colour; once it
/// has gone it ends.
fn blow(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<crate::terrain::Heights>,
    mut gusts: Query<(Entity, &mut Gust)>,
    bearers: Query<&GlobalTransform>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    for (entity, mut gust) in &mut gusts {
        let gust = &mut *gust;
        if let Some(place) = gust.bearer.and_then(|bearer| bearers.get(bearer).ok()) {
            gust.place = place.translation();
        }
        gust.twister.update(dt);
        if gust.twister.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let colour = argb(
            *gust
                .colour
                .get_or_insert_with(|| ground_colour(&heights, gust.place)),
        );
        let mut quads = Quads::default();
        for puff in &gust.twister.puffs {
            let ([x, y, z], half) = puff.at(gust.twister.height);
            quads.push(
                gust.place + (across * x + down * y + Vec3::Y * z) * s,
                half * s,
                puff.turn,
                (Vec2::ZERO, 1.0),
                colour,
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&gust.mesh) {
            // At its bearer's place, each quad at its own depth from the root, as the original
            // draws the system after the creature it follows (#3458), else at its place (#2188).
            let order = gust
                .bearer
                .map_or_else(|| orders.at(gust.place), |bearer| orders.borne_by(bearer));
            quads.in_order(order, Vec3::ZERO);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The gusts' looks.
pub struct TwistersPlugin;

impl Plugin for TwistersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Material>()
            .init_resource::<Rolls>()
            .add_systems(
                Update,
                show.in_set(Playing).run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                blow.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use opensacred_data::world::{Cell, SIDE, Sector};

    use super::*;
    use crate::fx::tests::{centre, looks_app, quads_of, tick};

    /// The ground of the sector (0, 0), each cell of the ground byte `ground`, whose high nibble is
    /// its nature.
    fn ground(ground: u8) -> crate::terrain::Heights {
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground,
        };
        let mut heights = crate::terrain::Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    /// An app of the gusts on the ground of the ground byte `byte`.
    fn gusts(byte: u8) -> App {
        let mut app = looks_app();
        app.insert_resource(ground(byte))
            .init_resource::<Material>()
            .init_resource::<Rolls>();
        app
    }

    /// The gust's object of `seconds` about `bearer`, where `bearer` stands.
    fn gust_about(world: &mut World, bearer: Option<Entity>, at: Vec3, seconds: f32) {
        world.spawn((
            Look { bearer, seconds },
            GlobalTransform::from_translation(at),
        ));
        world.run_system_cached(show).unwrap();
    }

    /// The gusts of `world`: their twisters, bearers, places and meshes.
    fn blowing(world: &mut World) -> Vec<(Twister, Option<Entity>, Vec3, Handle<Mesh>)> {
        world
            .query::<&Gust>()
            .iter(world)
            .map(|gust| {
                (
                    gust.twister.clone(),
                    gust.bearer,
                    gust.place,
                    gust.mesh.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn a_gust_circles_its_bearer_in_the_colour_of_the_ground_under_it() {
        // docs/re/effects.md, "The gust": made at its bearer in the colour of the ground's nature
        // under it (`0x524D7E`, `0x41BA00`), else (128, 128, 128); its puffs about its bearer.
        let mut app = gusts(0x30);
        let world = app.world_mut();
        let at = Vec3::new(1_000.0, 12.0, 900.0);
        let bearer = world.spawn(GlobalTransform::from_translation(at)).id();
        gust_about(world, Some(bearer), at, 5.0);
        // One off the loaded ground, of no bearer.
        let off = Vec3::new(-500.0, 0.0, -500.0);
        gust_about(world, None, off, 5.0);
        let s = iso::MODEL_SCALE;
        let (across, down) = iso::fx_axes();
        for frame in 0..3 {
            if frame == 2 {
                // Its bearer gone on off the loaded ground, the gust with it.
                world
                    .entity_mut(bearer)
                    .insert(GlobalTransform::from_xyz(-1_200.0, 30.0, -1_100.0));
            }
            tick(world, 0.1);
            world.run_system_cached(blow).unwrap();
            let gusts = blowing(world);
            assert_eq!(gusts.len(), 2);
            for (twister, of, place, mesh) in gusts {
                let (expected, colour) = match of {
                    Some(of) => {
                        assert_eq!(of, bearer);
                        let bearer = world.get::<GlobalTransform>(bearer).unwrap();
                        (bearer.translation(), particles::GROUND_COLOURS[3])
                    }
                    None => (off, particles::NO_GROUND_COLOUR),
                };
                assert_eq!(place, expected);
                let quads = quads_of(world, &mesh);
                assert_eq!(quads.len(), 250);
                // The colour of its ground where it was made, wherever its bearer goes.
                assert!(
                    quads
                        .iter()
                        .all(|(_, colours)| *colours == [argb(colour); 4])
                );
                for ((corners, _), puff) in quads.iter().zip(&twister.puffs) {
                    let ([x, y, z], _) = puff.at(twister.height);
                    let expected = place + (across * x + down * y + Vec3::Y * z) * s;
                    assert!(centre(corners).distance(expected) < 1e-3);
                    let off = (centre(corners) - place).xz().length();
                    assert!((30.0 * s - 1e-3..=56.0 * s).contains(&off), "{off}");
                }
            }
        }
    }

    #[test]
    fn a_gust_ends_once_its_column_has_climbed_its_last_2_s() {
        // docs/re/effects.md, "The gust" (`0x7888E0`): its column rising at 30 a second to 100,
        // standing to its seconds, then climbing for 2 s, when it ends.
        let mut app = gusts(0x30);
        let world = app.world_mut();
        gust_about(world, None, Vec3::new(500.0, 0.0, 500.0), 1.0);
        let [(mut twister, ..)] = blowing(world).try_into().unwrap();
        let mut ended = None;
        for frame in 1..=80_u8 {
            tick(world, 0.1);
            twister.update(0.1);
            world.run_system_cached(blow).unwrap();
            let blows = !blowing(world).is_empty();
            assert_eq!(blows, !twister.done(), "{frame}");
            if !blows && ended.is_none() {
                ended = Some(frame);
            }
        }
        // Its rise of 3.3 s and its last 2 s at least, its seconds within its rise.
        assert!(
            ended.is_some_and(|frame| (54..60).contains(&frame)),
            "{ended:?}"
        );
    }

    #[test]
    fn a_gust_saved_blows_on_about_its_bearer_of_its_name() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut saved = gusts(0x30);
        saved.add_plugins(NamesPlugin);
        let world = saved.world_mut();
        let at = Vec3::new(700.0, 5.0, 800.0);
        let hero = world
            .spawn((Named(Id::Hero), GlobalTransform::from_translation(at)))
            .id();
        gust_about(world, Some(hero), at, 4.0);
        for _ in 0..5 {
            tick(world, 0.1);
            world.run_system_cached(blow).unwrap();
        }
        let [(twister, ..)] = blowing(world).try_into().unwrap();
        let mut refs = Refs::default();
        let gusts = self::saved(world);
        let mut saving = Saving {
            world: &*world,
            refs: &mut refs,
        };
        let gusts: Vec<SavedGust> = gusts
            .into_iter()
            .map(|gust| mapped(gust, &mut saving))
            .collect();
        let text = crate::saves::text_of(&(&refs, &gusts)).unwrap();
        let (refs, gusts): (Refs, Vec<SavedGust>) = ron::from_str(&text).unwrap();
        let mut loaded = self::gusts(0x30);
        loaded.add_plugins(NamesPlugin);
        let world = loaded.world_mut();
        world.spawn_batch((0..3).map(|_| ()));
        let hero = world
            .spawn((Named(Id::Hero), GlobalTransform::from_translation(at)))
            .id();
        let mut loading = Loading {
            refs: &refs,
            names: world.resource::<Names>(),
            lost: 0,
        };
        let gusts: Vec<SavedGust> = gusts
            .into_iter()
            .map(|gust| mapped(gust, &mut loading))
            .collect();
        again(world, gusts);
        let again: Vec<(Twister, Option<Entity>, Vec3)> = blowing(world)
            .into_iter()
            .map(|(twister, bearer, place, _)| (twister, bearer, place))
            .collect();
        assert_eq!(again, [(twister, Some(hero), at)]);
        // Its colour kept.
        let colours: Vec<Option<u32>> = world
            .query::<&Gust>()
            .iter(world)
            .map(|gust| gust.colour)
            .collect();
        assert_eq!(colours, [Some(particles::GROUND_COLOURS[3])]);
    }

    #[test]
    fn a_gust_of_a_save_that_kept_no_colour_takes_its_grounds_at_its_first_frame() {
        let mut app = gusts(0x30);
        let world = app.world_mut();
        let at = Vec3::new(700.0, 5.0, 800.0);
        let saved = SavedGust {
            twister: Twister::new(4.0, &mut opensacred_rules::spawning::Rng::of(1, 2, 3)),
            bearer: None,
            place: at,
            colour: None,
        };
        again(world, vec![saved]);
        tick(world, 0.1);
        world.run_system_cached(blow).unwrap();
        let colours: Vec<Option<u32>> = world
            .query::<&Gust>()
            .iter(world)
            .map(|gust| gust.colour)
            .collect();
        assert_eq!(colours, [Some(particles::GROUND_COLOURS[3])]);
    }
}
