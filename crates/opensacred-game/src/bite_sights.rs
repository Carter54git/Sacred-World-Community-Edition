//! The Vampiress's sights of the hit class 862 that are no hits (`FX_VAMP_SM_HIT`; #3062;
//! docs/re/effects.md, "The hit sparks"): the blood bite's star at her `Bip01 Spine2` and at the
//! bitten creature's for the bite's hold ([`BITE_GLOW_SECONDS`]; 1030, `making`); the master's
//! bite's violet ghosts sweeping about the bitten creature's head ([`MasterGhost`]), each lighting
//! the night where she stood ([`GHOST_LIGHT`]) and looping `VAMP_BEHERRSCHUNG_LOOP` (1031,
//! `making`); and the flying skull's curse at each creature it curses ([`SkullCurse`]; 1033,
//! `spells`): its drops of blood over its neck, tinted by the night and lying in the world as the
//! neck moves on, and its blood splashes on the ground beside where it was cursed, the violence
//! on; without it a red glow at its neck and no splash; looping `VAMP_BLUTKUSS` while it lives.
//! The stars and the ghosts are added whole and untinted by the night.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::gltf::Gltf;
use bevy::prelude::*;
use opensacred_rules::particles::{
    BERSERK_POINTS, BITE_GLOW, BITE_GLOW_COLOUR, BITE_GLOW_HALF, BITE_GLOW_SECONDS, CURSE_DROPS,
    CURSE_GLOW, CURSE_GLOW_COLOUR, CURSE_GLOW_HALF, CURSE_SPLASH_COLOUR, CURSE_SPLASH_REACH,
    GHOST_LIGHT, GHOST_MODEL, GHOST_TEXTURE, MasterGhost, SkullCurse,
};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Orders, Quads, empty, particle_material,
    particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::models as model_looks;
use crate::spawning::Rng;
use crate::{daynight, iso};

/// The bones the sights stand at: the bite's spine (24), the curse's neck (3) and the ghosts'
/// head (20).
const SPINE: [&str; 1] = ["Bip01 Spine2"];
const NECK: [&str; 1] = [crate::making::NECK];
/// The master's bite's ghosts' loop, `VAMP_BEHERRSCHUNG_LOOP` (`0x793D52`), and the curse's,
/// `VAMP_BLUTKUSS` (`0x793C8E`).
const GHOST_LOOP: u32 = 2075;
const CURSE_LOOP: u32 = 2077;
/// The curse's loop's rate's factor and its roll, drawn once as it starts (`0x793C8E`, the
/// floats `0x890E94`, `0x8907D8` and `0x890718`).
const CURSE_RATE: (f32, crate::sfx::Roll) = (0.4, crate::sfx::Roll::Share(0.2));

/// A colour of 255ths, opaque.
fn opaque([r, g, b]: [u8; 3]) -> [f32; 4] {
    [r, g, b, 255].map(|c| f32::from(c) / 255.0)
}

/// The sights' materials and the ghosts' model, relative to the asset directory, found at the
/// first sight.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    star: Option<Handle<Effect>>,
    ghost: Option<Handle<Effect>>,
    drops: Option<Handle<Effect>>,
    glow: Option<Handle<Effect>>,
    model: Option<String>,
}

/// The sights' dice (`rand()`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x862))
    }
}

/// A sight to make.
#[derive(Component)]
enum Unmade {
    /// The blood bite's star at `on`'s spine.
    Star { on: Entity },
    /// A ghost of the master's bite about `target` of the size `size` for `seconds`, its light
    /// where she stood, `at`.
    Ghost {
        target: Entity,
        size: f32,
        seconds: f32,
        at: Vec3,
    },
    /// The skull's curse at `target` of the size `size`.
    Curse { target: Entity, size: f32 },
}

/// The blood bite's star at `on`'s `Bip01 Spine2`, else its root, for the bite's hold (1030's
/// 862, `0x50FFAC` and `0x51014D`).
pub(crate) fn bite(commands: &mut Commands, on: Entity) {
    commands.spawn((Unmade::Star { on }, DespawnOnExit(AppState::InGame)));
}

/// The master's bite's three ghosts about `target`, a creature of the size `size`, for the
/// bite's `seconds`, each lighting the night where she stands, `at` (1031's 862, `0x50FC88`).
pub(crate) fn master_bite(
    commands: &mut Commands,
    target: Entity,
    (size, seconds): (f32, f32),
    at: Vec3,
) {
    for _ in 0..opensacred_rules::particles::MASTER_GHOSTS {
        commands.spawn((
            Unmade::Ghost {
                target,
                size,
                seconds,
                at,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The skull's curse at `target`, a creature of the size `size` (1033's 862, `0x5AF08A`).
pub(crate) fn curse(commands: &mut Commands, target: Entity, size: f32) {
    commands.spawn((
        Unmade::Curse { target, size },
        DespawnOnExit(AppState::InGame),
    ));
}

/// A blood bite's star: its bearer, its place once found, its clock and its mesh.
#[derive(Component)]
struct Star {
    on: Entity,
    place: Option<Vec3>,
    clock: f32,
    mesh: Handle<Mesh>,
}

/// A master's bite's ghost: its creature, its look, its model, the model's points once found,
/// whether its clip plays, its mesh and its lamp.
#[derive(Component)]
struct Ghost {
    target: Entity,
    look: MasterGhost,
    /// Where she stood, which its lamp lights, and the seconds its clip has played.
    at: Vec3,
    clip: f32,
    model: Option<Entity>,
    points: Option<[Entity; 9]>,
    playing: bool,
    mesh: Handle<Mesh>,
    lamp: Entity,
}

/// A skull's curse: its creature, its look, where it was cursed and on which level, its neck's
/// place at the last frame, and its meshes of the drops and of the glow.
#[derive(Component)]
struct Curse {
    target: Entity,
    look: SkullCurse,
    origin: (Vec3, crate::terrain::Level),
    before: Option<Vec3>,
    meshes: [Handle<Mesh>; 2],
}

/// A star's kept state: its place once found and its clock.
type StarState = (Option<Vec3>, f32);

/// A ghost's kept state: its look and the seconds its clip has played.
type GhostState = (MasterGhost, f32);

/// A curse's kept state: its look, where it was cursed and on which level, and its neck's place
/// at the last frame.
type CurseState = (SkullCurse, (Vec3, crate::terrain::Level), Option<Vec3>);

/// A bite's sight as a save keeps it (#3809, the epic #3753): its creature by its name and its
/// state; a load makes it again at its creature, going on as it went, a ghost's clip run on from
/// where it was.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedBiteSight")]
pub enum SavedLook {
    Star {
        #[serde(with = "crate::names::required")]
        on: Entity,
        kept: StarState,
    },
    Ghost {
        #[serde(with = "crate::names::required")]
        target: Entity,
        at: Vec3,
        kept: GhostState,
    },
    Curse {
        #[serde(with = "crate::names::required")]
        target: Entity,
        kept: CurseState,
    },
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        match self {
            Self::Star { on: target, .. }
            | Self::Ghost { target, .. }
            | Self::Curse { target, .. } => *target = mapper.get_mapped(*target),
        }
    }
}

/// The bites' sights in `world` as a save keeps them (#3809).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut stars = world.query::<&Star>();
    let mut saved: Vec<SavedLook> = stars
        .iter(world)
        .map(|star| SavedLook::Star {
            on: star.on,
            kept: (star.place, star.clock),
        })
        .collect();
    let mut ghosts = world.query::<&Ghost>();
    saved.extend(ghosts.iter(world).map(|ghost| SavedLook::Ghost {
        target: ghost.target,
        at: ghost.at,
        kept: (ghost.look.clone(), ghost.clip),
    }));
    let mut curses = world.query::<&Curse>();
    saved.extend(curses.iter(world).map(|curse| SavedLook::Curse {
        target: curse.target,
        kept: (curse.look.clone(), curse.origin, curse.before),
    }));
    saved
}

/// Makes a loaded save's bites' sights again (#3809); one whose creature the load finds not is
/// left out.
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        let gone = DespawnOnExit(AppState::InGame);
        match saved {
            SavedLook::Star { on, kept } => {
                if crate::names::found(Some(on)).is_some() {
                    world.spawn((Unmade::Star { on }, crate::fx::Resumes(kept), gone));
                }
            }
            SavedLook::Ghost { target, at, kept } => {
                if crate::names::found(Some(target)).is_some() {
                    world.spawn((
                        Unmade::Ghost {
                            target,
                            size: 0.0,
                            seconds: 0.0,
                            at,
                        },
                        crate::fx::Resumes(kept),
                        gone,
                    ));
                }
            }
            SavedLook::Curse { target, kept } => {
                if crate::names::found(Some(target)).is_some() {
                    world.spawn((
                        Unmade::Curse { target, size: 0.0 },
                        crate::fx::Resumes(kept),
                        gone,
                    ));
                }
            }
        }
    }
}

/// Finds the materials and the model at the first sight (`0x792890`).
fn find_looks(looks: &mut Looks, data: &Data, server: &AssetServer, effects: &mut Assets<Effect>) {
    looks.made = true;
    let assets = &data.0.assets;
    let texture = |name: &str| {
        let image = particle_texture(assets, server, name);
        if image.is_none() {
            warn!("bite sights: no texture {name}; its part is not drawn");
        }
        image
    };
    looks.star = texture(BITE_GLOW).map(|image| effects.add(whole_material(image)));
    looks.ghost = texture(GHOST_TEXTURE).map(|image| effects.add(whole_material(image)));
    looks.drops =
        texture(CURSE_DROPS).map(|image| effects.add(particle_material(image, AlphaMode::Blend)));
    looks.glow = texture(CURSE_GLOW).map(|image| effects.add(whole_material(image)));
    looks.model = crate::npcs::model_files(assets)
        .ok()
        .and_then(|files| files.get(GHOST_MODEL).cloned());
    if looks.model.is_none() {
        warn!("bite sights: no model {GHOST_MODEL}; the master's bite's ghosts are not drawn");
    }
}

/// A mesh of quads in `material`, a child of `parent`, untinted by the night where `untinted`.
fn quads_mesh(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    parent: Entity,
    (material, untinted): (Option<Handle<Effect>>, bool),
) -> Handle<Mesh> {
    let mesh = meshes.add(empty());
    if let Some(material) = material {
        let mut part = commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            NoFrustumCulling,
            BoneMesh,
            ChildOf(parent),
        ));
        if untinted {
            part.insert(RenderLayers::layer(iso::UNTINTED));
        }
    }
    mesh
}

/// Gives each new sight its look, its meshes, its model and its lamp and loop (`0x7938D0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        (
            Option<&crate::fx::Resumes<StarState>>,
            Option<&crate::fx::Resumes<GhostState>>,
            Option<&crate::fx::Resumes<CurseState>>,
        ),
    )>,
    (places, ways): (Query<&GlobalTransform>, Query<&crate::crowd::InTheWay>),
    (data, server, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, (star, ghost, curse)) in &unmade {
        if !looks.made {
            let Some(data) = data.as_deref() else {
                return;
            };
            find_looks(&mut looks, data, &server, &mut effects);
        }
        commands.entity(entity).remove::<(
            Unmade,
            crate::fx::Resumes<StarState>,
            crate::fx::Resumes<GhostState>,
            crate::fx::Resumes<CurseState>,
        )>();
        debug!(
            "bite sights: {}",
            match unmade {
                Unmade::Star { on } => format!("a star at {on}"),
                Unmade::Ghost { target, .. } => format!("a ghost about {target}"),
                Unmade::Curse { target, .. } => format!("a curse at {target}"),
            }
        );
        match *unmade {
            Unmade::Star { on } => {
                let mesh = quads_mesh(
                    &mut commands,
                    &mut meshes,
                    entity,
                    (looks.star.clone(), true),
                );
                // A loaded star goes on as it went (#3809).
                let (place, clock) = star.map_or((None, 0.0), |crate::fx::Resumes(kept)| *kept);
                commands.entity(entity).insert((
                    Star {
                        on,
                        place,
                        clock,
                        mesh,
                    },
                    Transform::IDENTITY,
                    Visibility::default(),
                ));
            }
            Unmade::Ghost {
                target,
                size,
                seconds,
                at,
            } => {
                let model = looks.model.as_ref().map(|model| {
                    commands
                        .spawn((
                            model_looks::scene(&server, model),
                            Transform::IDENTITY,
                            Visibility::Hidden,
                            DespawnOnExit(AppState::InGame),
                        ))
                        .id()
                });
                let lamp = commands
                    .spawn((
                        Transform::from_translation(at.with_y(0.0)),
                        daynight::Light(GHOST_LIGHT),
                        DespawnOnExit(AppState::InGame),
                    ))
                    .id();
                let mesh = quads_mesh(
                    &mut commands,
                    &mut meshes,
                    entity,
                    (looks.ghost.clone(), true),
                );
                let place = places.get(target).map_or(at, GlobalTransform::translation);
                // A loaded ghost goes on as it went, its clip run on from where it was (#3809).
                let (look, clip) = ghost.map_or_else(
                    || (MasterGhost::new(size, seconds, &mut dice.0), 0.0),
                    |crate::fx::Resumes(kept)| kept.clone(),
                );
                commands.entity(entity).insert((
                    Ghost {
                        target,
                        look,
                        at,
                        clip,
                        model,
                        points: None,
                        playing: false,
                        mesh,
                        lamp,
                    },
                    Transform::from_translation(place),
                    Visibility::default(),
                    // docs/decisions/saves.md, "Effect loops sound again after a load".
                    crate::hums::Hum(GHOST_LOOP),
                ));
            }
            Unmade::Curse { target, size } => {
                let Ok(place) = places.get(target).map(GlobalTransform::translation) else {
                    commands.entity(entity).despawn();
                    continue;
                };
                let level = ways.get(target).ok().and_then(|way| way.level);
                let meshes = [
                    quads_mesh(
                        &mut commands,
                        &mut meshes,
                        entity,
                        (looks.drops.clone(), false),
                    ),
                    quads_mesh(
                        &mut commands,
                        &mut meshes,
                        entity,
                        (looks.glow.clone(), true),
                    ),
                ];
                // A loaded curse goes on as it went (#3809).
                let (look, origin, before) = curse.map_or_else(
                    || (SkullCurse::new(size), (place, level), None),
                    |crate::fx::Resumes(kept)| kept.clone(),
                );
                commands.entity(entity).insert((
                    Curse {
                        target,
                        look,
                        origin,
                        before,
                        meshes,
                    },
                    Transform::from_translation(place),
                    Visibility::default(),
                    // docs/decisions/saves.md, "Effect loops sound again after a load".
                    crate::hums::Hum(CURSE_LOOP),
                    crate::hums::Rate(CURSE_RATE),
                ));
            }
        }
    }
}

/// Runs each blood bite's star a frame on and draws it (`0x793230`): placed once at its bearer's
/// spine, else its root, as it is first drawn, the same at every frame; it goes after the bite's
/// hold.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn stars(
    mut commands: Commands,
    time: Res<Time>,
    mut stars: Query<(Entity, &mut Star, &mut Transform)>,
    (places, children, bones, worn): (
        Query<&GlobalTransform>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    mut meshes: ResMut<Assets<Mesh>>,
    orders: Orders,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut star, mut transform) in &mut stars {
        star.clock += dt;
        if star.clock > BITE_GLOW_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        if star.place.is_none() {
            star.place = crate::making::bone(star.on, &SPINE, &children, (&bones, &worn))
                .or_else(|| places.get(star.on).ok().map(GlobalTransform::translation));
        }
        let Some(place) = star.place else {
            continue;
        };
        transform.translation = place;
        let mut quads = Quads::default();
        quads.push_facing(
            Vec3::ZERO,
            BITE_GLOW_HALF * iso::MODEL_SCALE,
            [opaque(BITE_GLOW_COLOUR); 4],
        );
        if let Some(mut mesh) = meshes.get_mut(&star.mesh) {
            quads.in_order(orders.at(place), place);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Plays each ghost's clip, looping at its speed, once its player is there, and finds its nine
/// points.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn play(
    mut commands: Commands,
    mut ghosts: Query<&mut Ghost>,
    (children, sources, names, worn): (
        Query<&Children>,
        Query<&model_looks::Source>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut players, gltfs, mut graphs): (
        Query<&mut AnimationPlayer, Without<AnimationGraphHandle>>,
        Res<Assets<Gltf>>,
        ResMut<Assets<AnimationGraph>>,
    ),
) {
    for mut ghost in &mut ghosts {
        let Some(model) = ghost.model else {
            continue;
        };
        if !ghost.playing {
            let clip = sources
                .get(model)
                .ok()
                .and_then(|source| gltfs.get(&source.0))
                .and_then(|gltf| gltf.animations.first().cloned());
            if let Some(clip) = clip {
                for entity in children.iter_descendants(model) {
                    if let Ok(mut player) = players.get_mut(entity) {
                        let (graph, node) = AnimationGraph::from_clip(clip.clone());
                        // A loaded ghost's clip runs on from where it was (#3809).
                        player
                            .play(node)
                            .repeat()
                            .set_speed(ghost.look.speed())
                            .seek_to(ghost.clip * ghost.look.speed());
                        commands
                            .entity(entity)
                            .insert(AnimationGraphHandle(graphs.add(graph)));
                        ghost.playing = true;
                    }
                }
            }
        }
        if ghost.points.is_none() {
            let found: Option<Vec<Entity>> = BERSERK_POINTS
                .iter()
                .map(|name| crate::making::bone_entity(model, &[name], &children, (&names, &worn)))
                .collect();
            ghost.points = found.and_then(|found| found.try_into().ok());
        }
    }
}

/// Runs each ghost a frame on (`0x792F60`) and draws it (`0x793230`): its ribbon at its creature's
/// root at its head's height, a strip of its nine pairs (`u` across, `v` along by eighths); it
/// goes, with its model and its lamp, once it has faded out, or with its creature.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn ghosts(
    mut commands: Commands,
    time: Res<Time>,
    mut ghosts: Query<(Entity, &mut Ghost, &mut Transform)>,
    (places, children, bones, worn): (
        Query<&GlobalTransform>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    mut meshes: ResMut<Assets<Mesh>>,
    orders: Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    for (entity, mut ghost, mut transform) in &mut ghosts {
        let ghost = &mut *ghost;
        ghost.look.update(dt);
        if ghost.playing {
            ghost.clip += dt;
        }
        let root = places
            .get(ghost.target)
            .map(GlobalTransform::translation)
            .ok();
        let Some(root) = root.filter(|_| !ghost.look.done()) else {
            if let Some(model) = ghost.model {
                commands.entity(model).try_despawn();
            }
            commands.entity(ghost.lamp).try_despawn();
            commands.entity(entity).despawn();
            continue;
        };
        // At its root's height where the target's model has no head (docs/decisions/drawing.md,
        // "The master's bite's ghosts at a target with no head").
        let head = crate::making::bone(
            ghost.target,
            &[crate::making::HEAD],
            &children,
            (&bones, &worn),
        )
        .map_or(root.y, |head| head.y);
        let origin = Vec3::new(root.x, head, root.z);
        transform.translation = origin;
        // Its clip's points in the model's frame, the model standing at the origin unscaled.
        let points = ghost.points.and_then(|points| {
            let mut found = [[0.0; 3]; 9];
            for (point, entity) in found.iter_mut().zip(points) {
                *point = models(places.get(entity).ok()?.translation() * s);
            }
            Some(found)
        });
        let mut quads = Quads::default();
        if let Some(ribbon) = points.map(|points| ghost.look.ribbon(&points)) {
            for k in 0..8u8 {
                let (v0, v1) = (f32::from(k) / 8.0, f32::from(k + 1) / 8.0);
                let ([a0, b0], [a1, b1]) = (ribbon[usize::from(k)], ribbon[usize::from(k + 1)]);
                quads.push_corners(
                    [world(a0), world(b0), world(b1), world(a1)],
                    [
                        Vec2::new(0.0, v0),
                        Vec2::new(1.0, v0),
                        Vec2::new(1.0, v1),
                        Vec2::new(0.0, v1),
                    ],
                    [1.0; 4],
                );
            }
        }
        if let Some(mut mesh) = meshes.get_mut(&ghost.mesh) {
            quads.in_order(orders.at(origin), origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Runs each curse a frame on (`0x792F60`) and draws it (`0x793230`): its drops along its
/// creature's neck, a blood splash where one is due, with the violence on, and its drops facing
/// the camera in the ramp's colours, else its glow at the neck, after its creature's model
/// (`fx::Orders::over`); it goes with its last drop.
fn curses(
    mut commands: Commands,
    time: Res<Time>,
    mut curses: Query<(Entity, &mut Curse, (&mut Transform, &mut GlobalTransform)), LaidApart>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut dice, mut meshes, settings): (
        ResMut<Dice>,
        ResMut<Assets<Mesh>>,
        Option<Res<crate::settings::Settings>>,
    ),
    (orders, mut laid): (Orders, BoneMeshes),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let violence = settings.is_some_and(|settings| settings.gameplay.violence);
    let ramp = SkullCurse::ramp();
    for (entity, mut curse, (mut transform, mut global)) in &mut curses {
        let curse = &mut *curse;
        // At its neck, else where its neck last was; no neck ever, no place: nothing shows
        // (**hypothesis**: the original's system at the frame's origin, `0x5B6730`).
        let neck = crate::making::bone(curse.target, &NECK, &children, (&bones, &worn));
        let placed = neck.or(curse.before);
        let now = placed.unwrap_or(curse.origin.0);
        let splash = curse.look.update(dt, models(now), &mut dice.0);
        curse.before = placed;
        if curse.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        crate::fx::lay(
            now,
            (&mut transform, &mut global),
            children.get(entity).ok(),
            &mut laid,
        );
        if let Some(angle) = splash.filter(|_| violence) {
            let (sin, cos) = angle.sin_cos();
            let at =
                curse.origin.0 + world([CURSE_SPLASH_REACH * cos, CURSE_SPLASH_REACH * sin, 0.0]);
            let [r, g, b, _] = opaque(CURSE_SPLASH_COLOUR);
            crate::marks::splashes(&mut commands, (at, curse.origin.1), [r, g, b]);
        }
        let mut drops = Quads::default();
        let mut glow = Quads::default();
        if placed.is_some() {
            if violence {
                for drop in &curse.look.system.particles {
                    drops.push(
                        world(drop.place) - now,
                        drop.size * s,
                        drop.angle,
                        (Vec2::ZERO, 1.0),
                        ramp.at(drop.life),
                    );
                }
            } else if neck.is_some() {
                glow.push_facing(
                    Vec3::ZERO,
                    CURSE_GLOW_HALF * s,
                    [opaque(CURSE_GLOW_COLOUR); 4],
                );
            }
        }
        // Drawn after its creature's model in its cell, depth tested against it, so that the drops
        // before it veil it (seen).
        let order = orders.over(curse.target);
        for (mut quads, mesh) in [drops, glow].into_iter().zip(&curse.meshes) {
            if let Some(mut mesh) = meshes.get_mut(mesh) {
                quads.as_drawn(order, now);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The Vampiress's sights of 862 that are no hits.
pub struct BiteSightsPlugin;

impl Plugin for BiteSightsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                (make, stars, play, ghosts)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                curses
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
    use crate::fx::tests::{looks_app, quads_of, tick};

    #[test]
    fn a_curse_shows_its_drops_at_its_creatures_neck_and_nothing_with_no_neck() {
        // docs/re/effects.md, "The hit sparks", 862's 1033: the curse's drops along its
        // creature's neck.
        let mut app = looks_app();
        app.init_resource::<Dice>();
        let mut settings = crate::settings::Settings::default();
        settings.gameplay.violence = true;
        app.insert_resource(settings);
        let world = app.world_mut();
        let cursed = |world: &mut World, neck: bool| {
            let target = world.spawn(GlobalTransform::from_xyz(50.0, 0.0, 50.0)).id();
            if neck {
                world.spawn((
                    Name::new(crate::making::NECK),
                    GlobalTransform::from_xyz(50.0, 60.0, 50.0),
                    ChildOf(target),
                ));
            }
            let meshes: [Handle<Mesh>; 2] = std::array::from_fn(|_| {
                world.resource_mut::<Assets<Mesh>>().add(crate::fx::empty())
            });
            world.spawn((
                Curse {
                    target,
                    look: SkullCurse::new(50.0),
                    origin: (Vec3::new(50.0, 0.0, 50.0), crate::terrain::Level::default()),
                    before: None,
                    meshes: meshes.clone(),
                },
                Transform::IDENTITY,
            ));
            meshes[0].clone()
        };
        let necked = cursed(world, true);
        let neckless = cursed(world, false);
        for _ in 0..5 {
            tick(world, 0.1);
            world.run_system_cached(curses).unwrap();
        }
        assert!(!quads_of(world, &necked).is_empty());
        assert!(quads_of(world, &neckless).is_empty());
    }
}
