//! The look of the Daemon's forms (1014, `FX_DEMONFORM`, #1092; docs/re/effects.md, "The Daemon's
//! forms"): while a form of 1097 to 1100 holds on her (`making`), three comets in the form's
//! colour whirl about her head and chest, ribbons of `FX_DEMONFORM_DEMON` led by flares, and a
//! crest of seven ray bursts stands over her head in its middle plane from front to back, fanned
//! about the upright, a spike seen from the front and a burst from the side, growing over 2 s and
//! pulsing, all added whole and untinted by the night; its light circles with the first comet
//! (`fx_lights`). It goes at once as her form ends (`opensacred_rules::particles::DemonForm`).
//! The items fastened to the bearer take the form's vision's look meanwhile (`skins`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, DEMON_FORM_SQUARES, DemonForm};

use crate::bolt_looks::world;
use crate::effects::Effects;
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Quads, empty, particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;

/// The bones the look follows (`0x5A56D2`, the bone 20): her head, else her neck
/// (docs/decisions/drawing.md, "Sights fall back to the neck and the hands").
const HEAD: [&str; 2] = [crate::making::HEAD, crate::making::NECK];

/// The Daemon's cast as the look starts (`0x7B27D0`).
const CAST: u32 = 2122;

/// A form's look to make at its bearer: the art and its seconds (`making`, `0x51A47B`).
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Form {
    pub(crate) bearer: Entity,
    pub(crate) art: u16,
    pub(crate) seconds: f32,
}

/// The looks' materials: the crest's three ray bursts, the ribbons' and the flares'.
#[derive(Resource, Default)]
struct Looks(Option<Materials>);

/// The materials of a look's parts.
type Materials = (
    [Option<Handle<Effect>>; 3],
    Option<Handle<Effect>>,
    Option<Handle<Effect>>,
);

/// A form's look: its bearer and art, its system, its crest's seven meshes, its ribbons' and its
/// flares' meshes, and its light.
#[derive(Component)]
struct Shown {
    bearer: Entity,
    art: u16,
    look: DemonForm,
    squares: Vec<Handle<Mesh>>,
    ribbons: Handle<Mesh>,
    flares: Handle<Mesh>,
    light: Entity,
}

/// A form's look as a save keeps it (#3777): its bearer by its name, its art and its look; a load
/// makes it again at its bearer, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedForm {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    art: u16,
    look: DemonForm,
}

impl bevy::ecs::entity::MapEntities for SavedForm {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The forms' looks in `world` as a save keeps them (#3777).
pub(crate) fn saved(world: &mut World) -> Vec<SavedForm> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedForm {
            bearer: shown.bearer,
            art: shown.art,
            look: shown.look,
        })
        .collect()
}

/// Makes a loaded save's forms' looks again (#3777); one whose bearer the load finds not is left
/// out.
pub(crate) fn again(world: &mut World, forms: Vec<SavedForm>) {
    for saved in forms {
        if crate::names::found(Some(saved.bearer)).is_none() {
            continue;
        }
        world.spawn((
            Form {
                bearer: saved.bearer,
                art: saved.art,
                seconds: 0.0,
            },
            crate::fx::Resumes(saved.look),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each new form's look its parts (`0x7B1D50`, `0x7B27D0`): its crest's squares, each of
/// a ray burst at random, its ribbons, its flares, its light and its cast's sound; a look of the
/// bearer's other form goes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    forms: Query<(Entity, &Form, Option<&crate::fx::Resumes<DemonForm>>), Added<Form>>,
    shown: Query<(Entity, &Shown)>,
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<crate::spells::Dice>,
    ),
    (mut effects, mut meshes, mut sounds): (
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
        MessageWriter<crate::sfx::Play>,
    ),
) {
    for (entity, form, resumed) in &forms {
        for (other, look) in &shown {
            if look.bearer == form.bearer {
                commands.entity(other).despawn();
            }
        }
        let (crests, ribbon, flare) = looks
            .0
            .get_or_insert_with(|| {
                let mut material = |name: &str| {
                    let image = data
                        .as_deref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("demon forms: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| effects.add(whole_material(image)))
                };
                (
                    particles::DEMON_FORM_CRESTS.map(&mut material),
                    material(particles::DEMON_FORM_RIBBON),
                    material(particles::DEMON_FORM_FLARE),
                )
            })
            .clone();
        // A loaded look goes on as it went (#3777).
        let look = match resumed {
            Some(crate::fx::Resumes(look)) => *look,
            None => DemonForm::new(DemonForm::variant_of(form.art), form.seconds),
        };
        let part = |commands: &mut Commands,
                    meshes: &mut Assets<Mesh>,
                    material: Option<Handle<Effect>>| {
            let mesh = meshes.add(empty());
            if let Some(material) = material {
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    BoneMesh,
                    ChildOf(entity),
                ));
            }
            mesh
        };
        // Each square's burst one of the three at random, fixed for its life (`rand() % 3`).
        let squares = (0..DEMON_FORM_SQUARES)
            .map(|_| {
                let pick = usize::try_from(dice.0.below(3)).unwrap_or(0);
                part(&mut commands, &mut meshes, crests[pick].clone())
            })
            .collect();
        let ribbons = part(&mut commands, &mut meshes, ribbon);
        let flares = part(&mut commands, &mut meshes, flare);
        let light = commands
            .spawn(crate::fx_lights::child(
                look.light(),
                crate::fx_lights::LOW,
                entity,
            ))
            .id();
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(CAST),
            at: Some(form.bearer),
            rate: (0.5, crate::sfx::Roll::None),
        });
        commands.entity(entity).insert((
            Shown {
                bearer: form.bearer,
                art: form.art,
                look,
                squares,
                ribbons,
                flares,
                light,
            },
            Transform::IDENTITY,
            Visibility::default(),
        ));
    }
}

/// A crest's square about its middle 8 over the head bone's point, as an offset from that point
/// (`0x7B24B6`; docs/re/effects.md, "The Daemon's forms"): its sides along the bone's glTF `+x`,
/// the burst's `u` from left to right, and `+z`, the burst's top, which are the original's bone
/// `x` and `y`, each `half` models' units either way, the square turned by `turn` about the world's
/// upright through its middle. The bone's axes are taken of length 1, as the original's are a
/// rotation's alone, so the models' scale does not shrink it. Its corners and their texture's
/// corners in the order of [`Quads::push_corners`].
fn crest_square(head: &GlobalTransform, half: f32, turn: f32) -> ([Vec3; 4], [Vec2; 4]) {
    let s = iso::MODEL_SCALE;
    let axes = head.affine().matrix3;
    let turned = Quat::from_rotation_y(turn);
    let across = turned * Vec3::from(axes.x_axis).normalize_or_zero() * half * s;
    let up = turned * Vec3::from(axes.z_axis).normalize_or_zero() * half * s;
    let middle = Vec3::Y * particles::DEMON_FORM_CREST_HIGH * s;
    (
        [
            middle - across + up,
            middle + across + up,
            middle + across - up,
            middle - across - up,
        ],
        [
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
        ],
    )
}

/// Runs each look a frame on at its bearer's head (`0x7B20F0`, `0x7B2230`): its comets' ribbons
/// and flares about it, its crest over it upright in the head's middle plane, and its light at
/// the first comet; it goes at its seconds' end, as her form ends, or with her.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn whirl(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<
        (Entity, &mut Shown, (&mut Transform, &mut GlobalTransform)),
        (Without<crate::fx_lights::FxLight>, LaidApart),
    >,
    mut lights: Query<
        (&mut Transform, &mut GlobalTransform),
        (With<crate::fx_lights::FxLight>, Without<Shown>, LaidApart),
    >,
    (bearers, children, bones, worn): (
        Query<Option<&Effects>>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, crate::fx::Orders, BoneMeshes),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    for (entity, mut look, (mut transform, mut global)) in &mut shown {
        let look = &mut *look;
        look.look.update(dt);
        let holds = bearers
            .get(look.bearer)
            .is_ok_and(|effects| effects.is_some_and(|effects| holds_form(effects, look.art)));
        let head = crate::making::bone_entity(look.bearer, &HEAD, &children, (&bones, &worn))
            .and_then(|bone| bones.get(bone).ok())
            .map(|(_, at)| *at);
        let (true, Some(head)) = (holds && !look.look.done(), head) else {
            commands.entity(entity).despawn();
            continue;
        };
        crate::fx::lay(
            head.translation(),
            (&mut transform, &mut global),
            children.get(entity).ok(),
            &mut laid,
        );
        // At her place, each quad at its own depth from her root, as the original draws the
        // system after the creature it follows (#3458).
        let order = orders.borne_by(look.bearer);
        if let Ok((mut light, mut light_global)) = lights.get_mut(look.light) {
            let offset = world(look.look.ring(0)[0]);
            light.translation = offset;
            *light_global = GlobalTransform::from_translation(head.translation() + offset);
        }
        let colour = look.look.colour();
        // The ribbons, their texture's `v` from the head to the tail, and the flares at the heads.
        let mut ribbons = Quads::default();
        let mut flares = Quads::default();
        for r in 0..3 {
            let edges = look.look.ribbon(r);
            for (k, pair) in edges.windows(2).enumerate() {
                let [(a0, b0), (a1, b1)] = [pair[0], pair[1]];
                let v = |i: usize| f32::from(u8::try_from(i).unwrap_or(0)) / 8.0;
                ribbons.push_corners(
                    [world(a0), world(a1), world(b1), world(b0)],
                    [
                        Vec2::new(0.0, v(k)),
                        Vec2::new(0.0, v(k + 1)),
                        Vec2::new(1.0, v(k + 1)),
                        Vec2::new(1.0, v(k)),
                    ],
                    colour,
                );
            }
            flares.push(
                world(look.look.ring(r)[0]),
                particles::DEMON_FORM_FLARE_HALF * s,
                0.0,
                (Vec2::ZERO, 1.0),
                colour,
            );
        }
        // The crest's squares upright in the head's middle plane, fanned about the world's upright,
        // 8 over the head.
        for (k, mesh) in look.squares.iter().enumerate() {
            let (half, turn, colour) = look.look.square(k);
            let (corners, uvs) = crest_square(&head, half, turn);
            let mut quad = Quads::default();
            quad.push_corners(corners, uvs, colour);
            if let Some(mut mesh) = meshes.get_mut(mesh) {
                quad.in_order(order, head.translation());
                quad.into_mesh(&mut mesh);
            }
        }
        for (mut quads, mesh) in [(ribbons, &look.ribbons), (flares, &look.flares)] {
            if let Some(mut mesh) = meshes.get_mut(mesh) {
                quads.in_order(order, head.translation());
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// Whether the bearer's `effects` still keep the look of the Daemon's form `art`
/// (docs/re/arts.md, "The Daemon's"; docs/re/sets.md, "Set 55's form"): a cast form's look ends
/// with its effect 60 keyed by [`opensacred_rules::arts::DAEMON_FORM`] (`0x58887C`) or its form's
/// key (`0x5888F0`); set 55's kept form has no effect 60 and ends with its marked effect 7.
fn holds_form(effects: &Effects, art: u16) -> bool {
    effects.holds_any(&[art])
        && effects.timed().iter().any(|timed| {
            (timed.effect.id == opensacred_rules::arts::FORM_MARK
                && timed.effect.art == opensacred_rules::arts::DAEMON_FORM)
                || opensacred_rules::set_bonuses::kept_form_mark(&timed.effect)
        })
}

/// The Daemon's forms' looks.
pub struct DemonFormsPlugin;

impl Plugin for DemonFormsPlugin {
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
                whirl
                    .after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 1e-4
    }

    #[test]
    fn the_crest_stands_in_the_heads_middle_plane_whatever_its_scale() {
        let s = iso::MODEL_SCALE;
        // A head turned a quarter about the upright, its `+x` up the world and its `+z` along the
        // world's `−x`, in a model of the models' scale.
        let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
            * Quat::from_rotation_arc(Vec3::X, Vec3::Y);
        let head = GlobalTransform::from(
            Transform::from_xyz(3.0, 4.0, 5.0)
                .with_rotation(turn)
                .with_scale(Vec3::splat(s)),
        );
        let (x, z) = (turn * Vec3::X, turn * Vec3::Z);
        let middle = Vec3::Y * particles::DEMON_FORM_CREST_HIGH * s;
        let (corners, uvs) = crest_square(&head, 2.0, 0.0);
        // Its sides along the head's `x` and `z`, two models' units either way, the burst's top at
        // `+z`: none across the head's `y`.
        assert!(near(corners[0], middle + (z - x) * 2.0 * s));
        assert!(near(corners[1], middle + (z + x) * 2.0 * s));
        assert!(near(corners[2], middle + (x - z) * 2.0 * s));
        assert!(near(corners[3], middle - (x + z) * 2.0 * s));
        let side = turn * Vec3::Y;
        assert!(corners.iter().all(|c| (*c - middle).dot(side).abs() < 1e-5));
        assert_eq!(uvs[0], Vec2::ZERO);
        assert_eq!(uvs[2], Vec2::ONE);
        // Turned about the world's upright through its middle, counter-clockwise from above.
        let fanned = crest_square(&head, 2.0, 0.3).0;
        for (plain, turned) in corners.iter().zip(fanned) {
            assert!(near(
                turned,
                middle + Quat::from_rotation_y(0.3) * (*plain - middle)
            ));
        }
    }

    #[test]
    fn a_forms_look_saved_goes_on_at_its_bearer() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let daemon = app.world_mut().spawn(Named(Id::Hero)).id();
        let look = DemonForm::new(DemonForm::variant_of(1097), 12.0);
        app.world_mut().spawn(Shown {
            bearer: daemon,
            art: 1097,
            look,
            squares: Vec::new(),
            ribbons: Handle::default(),
            flares: Handle::default(),
            light: Entity::PLACEHOLDER,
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
        let (refs, kept): (Refs, Vec<SavedForm>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..2).map(|_| ()));
        let daemon = loaded.world_mut().spawn(Named(Id::Hero)).id();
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
        let made: Vec<(Entity, u16, DemonForm)> = world
            .query::<(&Form, &crate::fx::Resumes<DemonForm>)>()
            .iter(world)
            .map(|(form, resumed)| (form.bearer, form.art, resumed.0))
            .collect();
        assert_eq!(made, [(daemon, 1097, look)]);
    }

    #[test]
    fn a_cast_forms_look_ends_with_effect_60_and_set_55_with_marked_7() {
        // docs/re/arts.md, "The Daemon's" (`0x58887C`, `0x5888F0`, #5599): a cast form's look
        // ends as soon as its effect 60 (`DAEMON_FORM`) is taken off (as 1091's landing does),
        // even though its resistance keyed by the form stays; set 55's kept form stays while its
        // marked effect 7 holds.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .add_systems(Update, whirl);
        let form_record = |id| opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 2,
            factor: [44.0, 1.0],
            value_58: [10.0, 20.0],
            value_60: [15, 5],
            value_68: [15, 871],
            classes: 0x80_0000,
            flags: 0,
        };
        let mut effects = Effects::default();
        let boon = opensacred_rules::arts::form(&form_record(1098), 5).expect("1098 boon");
        for (effect, seconds) in boon.effects {
            effects.add(effect, seconds);
        }
        let daemon = app.world_mut().spawn(effects).id();
        app.world_mut().spawn((
            Name::new(crate::making::HEAD),
            GlobalTransform::default(),
            ChildOf(daemon),
        ));
        let cast_look = app
            .world_mut()
            .spawn((
                Shown {
                    bearer: daemon,
                    art: 1098,
                    look: DemonForm::new(DemonForm::variant_of(1098), 60.0),
                    squares: Vec::new(),
                    ribbons: Handle::default(),
                    flares: Handle::default(),
                    light: Entity::PLACEHOLDER,
                },
                Transform::IDENTITY,
            ))
            .id();
        app.update();
        assert!(app.world().get::<Shown>(cast_look).is_some());
        // 1091's landing takes off keys 1094 and `DAEMON_FORM`, leaving resistance keyed by 1098.
        app.world_mut()
            .get_mut::<Effects>(daemon)
            .unwrap()
            .take_off(&[1094, opensacred_rules::arts::DAEMON_FORM]);
        assert!(
            app.world()
                .get::<Effects>(daemon)
                .unwrap()
                .holds_any(&[1098])
        );
        app.update();
        assert!(app.world().get::<Shown>(cast_look).is_none());
        // Set 55's kept form (1097) has no effect 60, only its marked effect 7.
        {
            let mut effects = app.world_mut().get_mut::<Effects>(daemon).unwrap();
            *effects = Effects::default();
            for (effect, seconds) in opensacred_rules::set_bonuses::kept_form(&form_record(1097), 5)
            {
                effects.add(effect, seconds);
            }
        }
        let set_look = app
            .world_mut()
            .spawn((
                Shown {
                    bearer: daemon,
                    art: 1097,
                    look: DemonForm::new(DemonForm::variant_of(1097), 60.0),
                    squares: Vec::new(),
                    ribbons: Handle::default(),
                    flares: Handle::default(),
                    light: Entity::PLACEHOLDER,
                },
                Transform::IDENTITY,
            ))
            .id();
        app.update();
        assert!(app.world().get::<Shown>(set_look).is_some());
        app.world_mut()
            .get_mut::<Effects>(daemon)
            .unwrap()
            .take_off(&[
                u32::from(opensacred_rules::set_bonuses::KEPT_FORM),
                opensacred_rules::arts::DAEMON_FORM,
            ]);
        app.update();
        assert!(app.world().get::<Shown>(set_look).is_none());
    }
}
