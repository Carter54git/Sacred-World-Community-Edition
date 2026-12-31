//! The look of the fire skin and of the fire spiral's flames (#1092; docs/re/effects.md, "The fire
//! skin", "The fire spiral"): on its bearer for its seconds (`spells`), `cParticleSystem_fireskin`
//! (821, `0x78BBA0`) leaves flames standing on the ground about it, added by their alpha
//! (`opensacred_rules::particles::fire_skin`), over a glow on the ground added whole, both untinted
//! by the night, its light of 200 with it; its seconds over, its flames burn out. Each of the
//! spiral's five objects leaves the wider flames of `cParticleSystem_fireCircle` (790, `0x775BC0`;
//! `particles::fire_circle`) where it goes, with no glow, its light of 300. A creature's skin or
//! spiral is blue, of `PARTICLE_FIRE09` (`+0xA9`).
//! Its bearer's skin of lava is `skins`'.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, System, fire_circle, fire_skin};
use opensacred_rules::spawning::Rng;

use crate::bolt_looks::models;
use crate::frame::Playing;
use crate::fx::{
    Effect, InOrder, LaidApart, Orders, Quads, blend_material, empty, particle_texture,
    whole_material,
};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// An object to give its look (`spells`): a fire skin, a hero's or a creature's, on its bearer,
/// or a flame of the fire spiral, a hero's or a creature's.
#[derive(Component, Clone, Copy)]
pub(crate) enum Look {
    Skin { hero: bool, bearer: Option<Entity> },
    Spiral { creature: bool },
}

impl Look {
    /// Its kind, the index of its fire: 0 a hero's skin, 1 a creature's, 2 a hero's spiral's
    /// flame, 3 a creature's.
    fn kind(self) -> usize {
        match self {
            Self::Skin { hero: true, .. } => 0,
            Self::Skin { hero: false, .. } => 1,
            Self::Spiral { creature: false } => 2,
            Self::Spiral { creature: true } => 3,
        }
    }
}

/// A look, which outlives its object while its flames burn out: its object while it lives, its
/// kind ([`Look::kind`]), a skin's bearer and the depth of its place in the order of drawing,
/// which its flames keep as they burn out (`fx::Orders`, #2178), its flames, their dice, its
/// place, its lamp, and its parts' meshes, the flames' and the glow's.
#[derive(Component)]
struct Skin {
    object: Option<Entity>,
    kind: usize,
    bearer: Option<Entity>,
    order: Option<InOrder>,
    flames: System,
    dice: Rng,
    place: Vec3,
    lamp: Entity,
    parts: [Handle<Mesh>; 2],
}

/// The flames' systems by their kind, and their materials and the glow's (the fire skin's alone),
/// made as the first look shows; none where a texture is missing.
#[derive(Resource)]
struct Looks {
    fires: [particles::Fire; 4],
    materials: Option<[Option<Handle<Effect>>; 5]>,
}

impl Default for Looks {
    fn default() -> Self {
        Self {
            fires: [
                fire_skin(true),
                fire_skin(false),
                fire_circle(true),
                fire_circle(false),
            ],
            materials: None,
        }
    }
}

/// The index of the glow's material among the looks' materials.
const GLOW: usize = 4;

/// The seed of the looks' `rand()` (**estimate**: any).
const SEED: usize = 0x335;

/// A fire skin's look as a save keeps it with its object (#3777, `spells::SpellLook`): its kind,
/// whose (a skin's `hero`, a spiral's `creature`) and its bearer by its name, and its flames,
/// dice and place, none for one not shown yet.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the other modules' saved looks, which the saves' layouts trace by name (#4097);
// RON writes no names.
#[serde(rename = "FireSkinLook")]
pub struct SavedLook {
    spiral: bool,
    hero: bool,
    // A save of the version 114 or older keeps no whose: its spiral takes the hero's look.
    #[serde(default)]
    creature: bool,
    #[serde(with = "crate::names::optional")]
    bearer: Option<Entity>,
    // The last of `shown` none: a save of the version 127 or older keeps there the place
    // before, which nothing reads.
    shown: Option<(System, Rng, Vec3, Option<Vec3>)>,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = self.bearer.map(|bearer| mapper.get_mapped(bearer));
    }
}

/// The look of the object `object` as a save keeps it, if it has one.
pub(crate) fn saved_look(world: &World, object: Entity) -> Option<SavedLook> {
    let (spiral, hero, creature, bearer) = match *world.get::<Look>(object)? {
        Look::Skin { hero, bearer } => (false, hero, false, bearer),
        Look::Spiral { creature } => (true, false, creature, None),
    };
    let shown = world.try_query::<&Skin>().and_then(|mut skins| {
        skins
            .iter(world)
            .find(|skin| skin.object == Some(object))
            .map(|skin| (skin.flames.clone(), skin.dice.clone(), skin.place, None))
    });
    Some(SavedLook {
        spiral,
        hero,
        creature,
        bearer,
        shown,
    })
}

/// Gives the loaded object `object` its look as the save kept it.
pub(crate) fn look_again(object: &mut EntityWorldMut<'_>, saved: SavedLook) {
    object.insert(if saved.spiral {
        Look::Spiral {
            creature: saved.creature,
        }
    } else {
        Look::Skin {
            hero: saved.hero,
            bearer: crate::names::found(saved.bearer),
        }
    });
    if let Some((flames, dice, place, _)) = saved.shown {
        object.insert(crate::fx::Resumes((flames, dice, place)));
    }
}

/// Gives each new object its look (`0x78BE10`, `0x775DF0`): an entity of its own, its lamp and
/// its parts.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn show(
    mut commands: Commands,
    skins: Query<
        (
            Entity,
            &Look,
            &GlobalTransform,
            Option<&crate::fx::Resumes<(System, Rng, Vec3)>>,
        ),
        Added<Look>,
    >,
    mut looks: ResMut<Looks>,
    (data, assets, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (object, look, place, resumed) in &skins {
        let fires = looks
            .fires
            .each_ref()
            .map(|fire| (fire.texture, fire.blends.first().copied()));
        let made = looks
            .materials
            .get_or_insert_with(|| {
                let image = |name: &str| {
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("fire skins: no texture {name}; its part is not drawn");
                    }
                    image
                };
                let [hero, creature, spiral, creature_spiral] = fires.map(|(name, blend)| {
                    let image = image(name)?;
                    blend.map(|blend| materials.add(blend_material(image, blend)))
                });
                let glow = image(particles::FIRE_SKIN_GLOW_TEXTURE)
                    .map(|image| materials.add(whole_material(image)));
                [hero, creature, spiral, creature_spiral, glow]
            })
            .clone();
        let kind = look.kind();
        let place = place.translation();
        let lamp = commands
            .spawn((
                Transform::from_translation(place.with_y(0.0)),
                daynight::Light(looks.fires[kind].light),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let skin = commands
            .spawn((
                Transform::IDENTITY,
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let parts = [meshes.add(empty()), meshes.add(empty())];
        let glow = made[GLOW]
            .clone()
            .filter(|_| matches!(look, Look::Skin { .. }));
        for (mesh, material) in parts.iter().zip([made[kind].clone(), glow]) {
            if let Some(material) = material {
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    ChildOf(skin),
                ));
            }
        }
        let index = usize::try_from(skin.index_u32()).unwrap_or(0);
        // A loaded look burns on as it burned (#3777).
        let (flames, dice, place) = match resumed {
            Some(crate::fx::Resumes(shown)) => shown.clone(),
            None => (
                System::new(looks.fires[kind].count),
                crate::seed::dice(SEED ^ index),
                place,
            ),
        };
        commands
            .entity(object)
            .remove::<crate::fx::Resumes<(System, Rng, Vec3)>>();
        // On the layer its bearer, else its object, stands on, hidden with that floor and
        // following it from floor to floor (docs/re/effects.md, "Where in the frame").
        let bearer = match *look {
            Look::Skin { bearer, .. } => bearer,
            Look::Spiral { .. } => None,
        };
        // Its lamp on the same, dark while that floor is hidden (`daynight::shining`).
        let layer_from: Vec<Entity> = bearer.into_iter().chain(std::iter::once(object)).collect();
        crate::buildings::follow_layer(&mut commands, skin, layer_from.clone());
        crate::buildings::follow_layer(&mut commands, lamp, layer_from);
        commands.entity(skin).insert(Skin {
            object: Some(object),
            kind,
            bearer,
            order: None,
            flames,
            dice,
            place,
            lamp,
            parts,
        });
    }
}

/// Runs each look a frame on (`0x78BB00`, `0x78BBA0`; `0x775A70`, `0x775BC0`): while its object
/// lives, flames at its place and, for a fire skin, the glow under it, both drawn at its bearer's
/// place in the order, each quad at its own depth from the root, as the original draws the system
/// after the creature it follows (#3458); a spiral's flames, which its moving object leaves over
/// many cells, each quad where a model's texel at its point of the cell under its centre lies, as
/// the original depth tests them against the creatures about them (#4080); then its flames burn
/// out and it goes, its lamp with it.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    looks: Res<Looks>,
    mut skins: Query<(Entity, &mut Skin)>,
    objects: Query<&GlobalTransform, (With<Look>, Without<daynight::Light>)>,
    mut lamps: Query<
        (&mut Transform, &mut GlobalTransform),
        (With<daynight::Light>, Without<Look>, LaidApart),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: Orders,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut skin) in &mut skins {
        let skin = &mut *skin;
        let fire = &looks.fires[skin.kind];
        let burning = match skin.object.map(|object| objects.get(object)) {
            Some(Ok(place)) => {
                skin.place = place.translation();
                true
            }
            _ => {
                skin.object = None;
                false
            }
        };
        skin.flames.update(dt, &fire.layers);
        if burning {
            skin.flames.emit_along(
                &fire.blocks,
                &fire.layers,
                fire.count,
                models(skin.place),
                &mut skin.dice,
            );
        }
        // A skin at its bearer's place, each quad at its own depth from the root (#3458); a
        // spiral's glow at its object's place, each quad where a model's texel at its point of the
        // cell lies (#4080).
        if burning {
            skin.order = match skin.bearer {
                Some(bearer) => orders.borne_by(bearer),
                None => orders.drawn_at(skin.place),
            };
        }
        if !burning && skin.flames.particles.is_empty() {
            commands.entity(skin.lamp).despawn();
            commands.entity(entity).despawn();
            continue;
        }
        if let Ok((mut lamp, mut global)) = lamps.get_mut(skin.lamp) {
            let origin = skin.place.with_y(0.0);
            lamp.translation = origin;
            *global = GlobalTransform::from_translation(origin);
        }
        if let Some(mut mesh) = meshes.get_mut(&skin.parts[0]) {
            let mut flames = crate::breath::wall_quads(fire, &skin.flames);
            if skin.bearer.is_some() {
                flames.in_order(skin.order, Vec3::ZERO);
            } else {
                let ground = skin.place.y;
                flames.in_cells(Vec3::ZERO, |centre| orders.drawn_at(centre.with_y(ground)));
            }
            flames.into_mesh(&mut mesh);
        }
        if let Some(mut mesh) = meshes.get_mut(&skin.parts[1]) {
            let mut glow = Quads::default();
            if burning && skin.kind < 2 {
                let s = iso::MODEL_SCALE;
                let (across, down) = iso::fx_axes();
                let half = particles::FIRE_SKIN_GLOW_HALF * s;
                let ground = skin.place + Vec3::Y * crate::iso::GROUND_LIFT;
                glow.push_corners(
                    [
                        ground + (-across - down) * half,
                        ground + (across - down) * half,
                        ground + (across + down) * half,
                        ground + (-across + down) * half,
                    ],
                    [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                    particles::FIRE_SKIN_GLOW_COLOURS[skin.kind],
                );
            }
            glow.in_order(skin.order, Vec3::ZERO);
            glow.into_mesh(&mut mesh);
        }
    }
}

/// The fire skins' and the fire spiral's looks.
pub struct FireSkinsPlugin;

impl Plugin for FireSkinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(
                Update,
                show.in_set(Playing).run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                burn.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::tests::{centre, looks_app, quads_of, tick};

    /// An app of the fire skins' looks.
    fn skins() -> App {
        let mut app = looks_app();
        app.init_resource::<Looks>();
        app
    }

    /// A look's state: its object, kind, bearer, flames' count, place, lamp and parts.
    type Burning = (
        Option<Entity>,
        usize,
        Option<Entity>,
        usize,
        Vec3,
        Entity,
        [Handle<Mesh>; 2],
    );

    /// The looks of `world`.
    fn burning(world: &mut World) -> Vec<Burning> {
        world
            .query::<&Skin>()
            .iter(world)
            .map(|skin| {
                (
                    skin.object,
                    skin.kind,
                    skin.bearer,
                    skin.flames.particles.len(),
                    skin.place,
                    skin.lamp,
                    skin.parts.clone(),
                )
            })
            .collect()
    }

    /// The lamps of `world`: their radii and places.
    fn lamps(world: &mut World) -> Vec<(f32, Vec3)> {
        world
            .query::<(&daynight::Light, &Transform)>()
            .iter(world)
            .map(|(light, at)| (light.0, at.translation))
            .collect()
    }

    #[test]
    fn each_look_burns_its_own_fire_a_creatures_blue_and_the_spirals_lit_300() {
        // docs/re/effects.md, "The fire skin", "The fire spiral": `PARTICLE_FIRE02`, a creature's
        // `09` (`+0xA9`); the skin's light 200, the spiral's flame's 300.
        let looks = Looks::default();
        for (look, texture, light) in [
            (
                Look::Skin {
                    hero: true,
                    bearer: None,
                },
                "PARTICLE_FIRE02",
                200.0,
            ),
            (
                Look::Skin {
                    hero: false,
                    bearer: None,
                },
                "PARTICLE_FIRE09",
                200.0,
            ),
            (Look::Spiral { creature: false }, "PARTICLE_FIRE02", 300.0),
            (Look::Spiral { creature: true }, "PARTICLE_FIRE09", 300.0),
        ] {
            let fire = &looks.fires[look.kind()];
            assert_eq!(
                (fire.texture, fire.light),
                (texture, light),
                "{}",
                look.kind()
            );
        }
    }

    #[test]
    fn a_fire_skin_burns_on_its_bearer_over_its_glow_and_burns_out_after_its_object() {
        // docs/re/effects.md, "The fire skin" (`0x78BB00`, `0x78BBA0`): while it burns, a glow of
        // the half side 60 in its glow's colour under its flames; its seconds over, it emits no
        // more and ends with its last flame, its light 200 with it.
        let mut app = skins();
        let world = app.world_mut();
        let at = Vec3::new(800.0, 10.0, 700.0);
        let bearer = world.spawn(GlobalTransform::from_translation(at)).id();
        let object = world
            .spawn((
                Look::Skin {
                    hero: false,
                    bearer: Some(bearer),
                },
                GlobalTransform::from_translation(at),
            ))
            .id();
        world.run_system_cached(show).unwrap();
        let [(of, kind, borne_by, _, place, _, parts)] = burning(world).try_into().unwrap();
        assert_eq!(
            (of, kind, borne_by, place),
            (Some(object), 1, Some(bearer), at)
        );
        assert_eq!(lamps(world), [(200.0, at.with_y(0.0))]);
        let s = iso::MODEL_SCALE;
        let lift = Vec3::Y * iso::GROUND_LIFT;
        for frame in 0..6_u8 {
            // It goes with its object.
            let at = at + Vec3::X * 20.0 * f32::from(frame);
            world
                .entity_mut(object)
                .insert(GlobalTransform::from_translation(at));
            tick(world, 0.1);
            world.run_system_cached(burn).unwrap();
            let [(.., flames, place, _, _)] = burning(world).try_into().unwrap();
            assert_eq!(place, at);
            assert!(flames > 0);
            assert_eq!(lamps(world), [(200.0, at.with_y(0.0))]);
            assert!(!quads_of(world, &parts[0]).is_empty());
            let [(corners, colours)] = quads_of(world, &parts[1]).try_into().unwrap();
            assert_eq!(colours, [particles::FIRE_SKIN_GLOW_COLOURS[1]; 4]);
            assert!(centre(&corners).distance(at + lift) < 1e-3);
            let corner = (corners[0] - at - lift).length();
            assert!((corner - 60.0 * s * std::f32::consts::SQRT_2).abs() < 1e-3);
        }
        // Its object gone, its glow goes, its flames burn out where it was, and it goes with its
        // lamp once the last has, within the 0.73 s of a flame's life.
        world.despawn(object);
        let mut last = usize::MAX;
        let mut went = None;
        for frame in 1..=10_u8 {
            tick(world, 0.1);
            world.run_system_cached(burn).unwrap();
            match burning(world).as_slice() {
                [(None, .., flames, _, lamp, _)] => {
                    assert!(*flames <= last && *flames > 0, "{frame}");
                    last = *flames;
                    assert!(world.get_entity(*lamp).is_ok());
                    assert!(quads_of(world, &parts[1]).is_empty());
                }
                [] => {
                    went.get_or_insert(frame);
                    assert!(lamps(world).is_empty());
                }
                _ => panic!("one look at most"),
            }
        }
        assert!(
            went.is_some_and(|frame| (2..=9).contains(&frame)),
            "{went:?}"
        );
    }

    #[test]
    fn a_fire_spirals_flame_lights_300_and_lays_no_glow() {
        // docs/re/effects.md, "The fire spiral" (`0x775BC0`): its flames alone, no glow
        // (`PARTICLE_GLOW03` loaded and unused), its light 300.
        let mut app = skins();
        let world = app.world_mut();
        let at = Vec3::new(800.0, 10.0, 700.0);
        world.spawn((
            Look::Spiral { creature: true },
            GlobalTransform::from_translation(at),
        ));
        world.run_system_cached(show).unwrap();
        let [(_, kind, bearer, _, _, _, parts)] = burning(world).try_into().unwrap();
        assert_eq!((kind, bearer), (3, None));
        assert_eq!(lamps(world), [(300.0, at.with_y(0.0))]);
        for _ in 0..3 {
            tick(world, 0.1);
            world.run_system_cached(burn).unwrap();
            assert!(!quads_of(world, &parts[0]).is_empty());
            assert!(quads_of(world, &parts[1]).is_empty());
        }
    }

    #[test]
    fn a_fire_skin_saved_burns_on_on_its_bearer_of_its_name() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = skins();
        app.add_plugins(NamesPlugin);
        let world = app.world_mut();
        let at = Vec3::new(800.0, 10.0, 700.0);
        let hero = world
            .spawn((Named(Id::Hero), GlobalTransform::from_translation(at)))
            .id();
        let skin = world
            .spawn((
                Look::Skin {
                    hero: true,
                    bearer: Some(hero),
                },
                GlobalTransform::from_translation(at),
            ))
            .id();
        let spiral = world
            .spawn((
                Look::Spiral { creature: true },
                GlobalTransform::from_translation(at),
            ))
            .id();
        world.run_system_cached(show).unwrap();
        for _ in 0..3 {
            tick(world, 0.1);
            world.run_system_cached(burn).unwrap();
        }
        let shown: Vec<(System, Rng, Vec3)> = world
            .query::<&Skin>()
            .iter(world)
            .filter(|look| look.object == Some(skin))
            .map(|look| (look.flames.clone(), look.dice.clone(), look.place))
            .collect();
        let none = world.spawn_empty().id();
        assert!(saved_look(world, none).is_none());
        let looks = [
            saved_look(world, skin).unwrap(),
            saved_look(world, spiral).unwrap(),
        ];
        let mut refs = Refs::default();
        let mut saving = Saving {
            world: &*world,
            refs: &mut refs,
        };
        let looks = looks.map(|look| mapped(look, &mut saving));
        let text = crate::saves::text_of(&(&refs, &looks)).unwrap();
        let (refs, looks): (Refs, [SavedLook; 2]) = ron::from_str(&text).unwrap();
        let mut loaded = skins();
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
        let looks = looks.map(|look| mapped(look, &mut loading));
        let again = looks.map(|look| {
            let mut object = world.spawn(GlobalTransform::from_translation(at));
            look_again(&mut object, look);
            object.id()
        });
        let given: Vec<Look> = again
            .iter()
            .map(|&o| *world.get::<Look>(o).unwrap())
            .collect();
        assert!(matches!(
            given[..],
            [
                Look::Skin {
                    hero: true,
                    bearer: Some(bearer)
                },
                Look::Spiral { creature: true }
            ] if bearer == hero
        ));
        world.run_system_cached(show).unwrap();
        let resumed: Vec<(System, Rng, Vec3)> = world
            .query::<&Skin>()
            .iter(world)
            .filter(|look| look.object == Some(again[0]))
            .map(|look| (look.flames.clone(), look.dice.clone(), look.place))
            .collect();
        assert_eq!(resumed, shown);
        // A save of the version 114 or older keeps no whose: its spiral takes the hero's look.
        let old: SavedLook =
            ron::from_str("(spiral: true, hero: false, bearer: None, shown: None)").unwrap();
        let mut object = world.spawn_empty();
        look_again(&mut object, old);
        assert!(matches!(
            object.get::<Look>(),
            Some(Look::Spiral { creature: false })
        ));
    }
}
