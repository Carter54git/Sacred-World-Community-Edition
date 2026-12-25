//! Day and night (docs/re/daynight.md): the game's clock, its phases and the night's darkness.
//!
//! The clock starts at 08:00 and goes 24 seconds of the day a second, as the original's does
//! (**hypothesis** for the unit of the frame's time: a day lasts an hour). By the minutes of the
//! day, the dawn comes at 03:20, the day at 05:20, the dusk at 20:20 and the night at 22:20; the
//! night's level is 0 by day, 255 by night, and goes between them over the two hours of the dusk
//! and of the dawn.
//!
//! The original colours every point of the world by the light around it and the night's level:
//! by night a ramp of the light's level, built from the setting `NIGHT_DARKNESS` (50), and
//! `255 − level` added to each channel, so that the day is white. The game draws the frame first
//! and then multiplies it by that colour (`night.wesl`, a fullscreen pass): the same for the art,
//! which the original multiplies by its vertices' colour, if not for its blending. The effects
//! that the original leaves untinted, the fires and the fireflies, are drawn after the pass by a
//! camera of their own (`iso::Untinted`, #1191). Each model takes the colour at its place on the
//! ground into its light before the clamp, as the original's fixed function does
//! (`Night::colour_at`, `models::Anchors::colour`), and its lit pixels leave the pass by the
//! frame's alpha (#3693).
//!
//! The light's level at a point is 32 and, for every light source whose radius reaches it, the
//! radius less the distance, at most 223 each and 255 in all, in the pixels of the original's
//! screen at zoom 1 (`0x41B510`). The sources are the static objects of the types flagged
//! `0x20000` (the invisible `SimpleLightTiny`, `Small`, `Medium` and `Big`, of radii 220, 300, 450
//! and 600, some miniatures, the fires), each of its type's radius (`items.pak +0x32`), and the
//! hero, of radius 1000 − level · 700/255 between the dusk and the dawn, twice that for the Wood
//! Elf (`0x54A7B0`). In a dungeon (`world.ron`'s `dungeon`, keyx's entries of code 4) the lights
//! shine at any hour, the hero's of radius 200, and the colour is a grey ramp,
//! `(blue ramp) · 0.75 + 64`, whatever the night's level. The lamps' glows (`statics`) show from
//! the dusk to the dawn, (255, 236, 149) at an opacity of half the night's level, and in a
//! dungeon (255, 218, 43) at 64 out of 255 (`0x62FF60`). A lit torch in the hero's hand makes its
//! light 300 in a dungeon and half as much again by night, its items' effect of the light grows
//! it, and each of its followers is lit as a hero of its own (#61); the effects of the world, the
//! spells and the arts are sources of their own radii ([`Light`], #1092), each at its place in the
//! world, that of an entity carried by another too (#2909). A ridden horse's light, its rider's,
//! adds nothing that shows at its rider's place, which the hero's light holds (seen, #2909).

use std::collections::{HashMap, HashSet};

use anyhow::Result;
use bevy::asset::embedded_asset;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::ecs::query::QueryItem;
use bevy::math::{Vec2, Vec3, Vec4};
use bevy::prelude::{
    AlphaMode, App, AssetServer, Assets, Camera, ChildOf, Color, Commands, Component,
    DetectChanges, Entity, GlobalTransform, Has, InheritedVisibility, IntoScheduleConfigs,
    IsDefaultUiCamera, Local, OnExit, Plugin, PostUpdate, Projection, Query, Ref, Res, ResMut,
    Resource, StandardMaterial, Startup, Time, Transform, Update, Visibility, With, Without,
    default,
};
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::shader::ShaderRef;
use opensacred_data::tables::Item;
use opensacred_data::world::{Sector, StaticObject, World};

use crate::blended::{self, Layer};
use crate::fixed_step::LoadTracked as _;

/// The shader of [`Night`], embedded in the binary.
pub const SHADER: &str = "embedded://opensacred_game/night.wesl";

/// Seconds of the day that a second of the frames' time adds (the clock's `+0x0C`).
const SPEED: f64 = 24.0;
const DAY_SECONDS: f64 = 86_400.0;
/// The renderer's times, in minutes of the day: the dawn's start, the day's, the dusk's, the
/// night's.
const DAWN: f64 = 200.0;
const DAY: f64 = 320.0;
const DUSK: f64 = 1220.0;
const NIGHT: f64 = 1340.0;
/// The night's level per minute of the dusk and of the dawn (255 over 120 minutes).
const PER_MINUTE: f64 = 2.125;
/// `NIGHT_DARKNESS` of the original's settings (`Settings.cfg`, 50), as a fraction.
const DARKNESS: f32 = 0.5;
/// The light's level at a point that no light source reaches.
const DARK: f32 = 32.0;
/// The type flag of the light sources (`items.pak +0x00`).
const LIGHT: u32 = 0x20000;
/// The light sources the pass takes, the nearest the screen's centre first.
pub const LIGHTS: usize = 32;
/// The radius that the frame's table of lights takes a source only above (`0x41B200`,
/// `0x41B170`; docs/re/daynight.md, "The light").
const TAKEN_ABOVE: f32 = 10.0;
/// The original's screen height, in whose pixels the radii are (`iso::SCREEN_HEIGHT`).
const SCREEN: f32 = 768.0;

/// The phase of the day, as the renderer tells the sound manager (`+0xA34`: 0 to 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Day,
    Dusk,
    Night,
    Dawn,
}

/// The game's clock: the seconds of the day (docs/decisions/saves.md, "Calendar date omitted from
/// clock and saves").
#[derive(Resource, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Clock {
    seconds: f64,
}

impl Clock {
    /// A clock at `hours:minutes`.
    pub fn at(hours: u32, minutes: u32) -> Self {
        Self {
            seconds: f64::from(hours * 3600 + minutes * 60) % DAY_SECONDS,
        }
    }

    /// The minutes of the day, whole, as the original counts them (hours · 60 + minutes).
    pub fn minutes(&self) -> f64 {
        (self.seconds / 60.0).floor()
    }

    /// The minute of the day, 0 to 1439 (`minutes`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the minutes of a day are whole, from 0 to 1439"
    )]
    pub fn minute(&self) -> u16 {
        self.minutes() as u16
    }

    /// The renderer's wind at this minute, in the models' frame (`0x41A4F0`,
    /// `opensacred_rules::particles::renderer_wind`), which the particle systems that copy it
    /// drift by.
    pub fn wind(&self) -> [f32; 3] {
        opensacred_rules::particles::renderer_wind(self.minute())
    }

    pub fn phase(&self) -> Phase {
        phase(self.minutes())
    }

    /// Whether the clock stands in the day (`0x41BA60`: strictly between [`DAY`] and [`DUSK`] in
    /// whole minutes).
    pub fn is_day(&self) -> bool {
        self.phase() == Phase::Day
    }

    /// The clock after a frame's time of `seconds`.
    fn advance(&mut self, seconds: f64) {
        self.seconds = (self.seconds + seconds * SPEED).rem_euclid(DAY_SECONDS);
    }
}

impl Default for Clock {
    /// 08:00, the original's start.
    fn default() -> Self {
        Self::at(8, 0)
    }
}

/// The phase at a minute of the day (`0x41A4F0`).
pub fn phase(minutes: f64) -> Phase {
    if DAY < minutes && minutes < DUSK {
        Phase::Day
    } else if (DUSK..=NIGHT).contains(&minutes) {
        Phase::Dusk
    } else if !(DAWN..=NIGHT).contains(&minutes) {
        Phase::Night
    } else {
        Phase::Dawn
    }
}

/// The night's level at a minute of the day, 0 to 255 (`0x41C2D0`).
pub fn level(minutes: f64) -> f64 {
    match phase(minutes) {
        Phase::Day => 0.0,
        Phase::Dusk => (minutes - DUSK) * PER_MINUTE,
        Phase::Night => 255.0,
        Phase::Dawn => (DAY - minutes) * PER_MINUTE,
    }
}

/// The night ramp's red and green, and its blue, at a light's level, out of 255 (the renderer's
/// tables, `0x417F00`; `night.wesl` computes them).
#[cfg(test)]
fn ramp(light: f32) -> (f32, f32) {
    let base = 64.0 + 64.0 * DARKNESS;
    (base + light / 4.0, base + light / 3.0)
}

/// The clock, the night's pass and its shader, the lights, the glows and the shadows' fading.
pub struct DayNightPlugin;

impl Plugin for DayNightPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "night.wesl");
        app.add_plugins(FullscreenMaterialPlugin::<Night>::default())
            .init_resource::<Rates>()
            .add_systems(Startup, make_glow)
            .add_systems(
                Update,
                (rates, tick, light, glow, shadows, colour_models)
                    .chain()
                    .before(crate::frame::Step::Models)
                    // The light of where the hero stands in this frame's picture, a dungeon's from
                    // the frame it arrives in (#1650).
                    .after(crate::frame::Step::Follow)
                    .in_set(crate::frame::Playing),
            )
            .add_systems(OnExit(crate::game::AppState::InGame), leave)
            .add_systems(
                PostUpdate,
                (
                    follow.before(bevy::camera::CameraUpdateSystems),
                    // Before the interface takes its camera, the one that draws last.
                    on_demand.before(bevy::ui::UiSystems::Prepare),
                ),
            );
    }
}

/// Keeps the zoom of the camera of what the night leaves untinted (`iso::Untinted`, #1191) the
/// world camera's, whose projection it has. It writes only a zoom that differs: Bevy's
/// `camera_system` takes a camera's target size anew when its projection changes, else only when
/// the window reports a resize, and the two cameras of the window share one depth texture, so
/// that a frame failed when F11 had set the window's size and this camera alone had taken it
/// (#1590).
fn follow(
    worlds: Query<&Projection, (With<Night>, Without<crate::iso::Untinted>)>,
    mut untinted: Query<&mut Projection, With<crate::iso::Untinted>>,
) {
    let Some(Projection::Orthographic(world)) = worlds.iter().next() else {
        return;
    };
    for mut projection in &mut untinted {
        let differs =
            matches!(&*projection, Projection::Orthographic(ortho) if ortho.scale != world.scale);
        if differs && let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scale = world.scale;
        }
    }
}

/// How far past the view's edges, in the view's own halves (normalized device coordinates), a part
/// of the layer [`crate::iso::UNTINTED`] counts as shown: the parts are placed by the frame
/// before's transforms, and the view moves a little a frame.
const UNTINTED_MARGIN: f32 = 1.25;

/// The frames the untinted camera draws from its making whatever its layer holds: its view's
/// pipelines and textures made while the game loads, where made by its first drawing in a game
/// begun with nothing of its layer in view they took a frame of some 120 ms (#2681).
const UNTINTED_WARMING: u32 = 30;

/// Whether bounds spanning `min` to `max` in the view's normalized coordinates show within
/// [`UNTINTED_MARGIN`].
fn spans(min: Vec2, max: Vec2) -> bool {
    max.x >= -UNTINTED_MARGIN
        && min.x <= UNTINTED_MARGIN
        && max.y >= -UNTINTED_MARGIN
        && min.y <= UNTINTED_MARGIN
}

/// What tells whether a part of the layer [`crate::iso::UNTINTED`] shows.
type UntintedPart = (
    Ref<'static, bevy::camera::visibility::RenderLayers>,
    Option<Ref<'static, Visibility>>,
    Option<&'static InheritedVisibility>,
    Option<&'static GlobalTransform>,
    Option<&'static bevy::camera::primitives::Aabb>,
    Option<&'static bevy::prelude::Mesh3d>,
);

/// Whether `part` shows in the view of `camera` at `eye`: made, put on the layer or shown again in
/// this frame, whose transforms and visibility Bevy tells only after this, or shown and within
/// the view by the frame before's, its bounds Bevy's or, for a part that Bevy does not cull (the
/// effects', whose meshes change every frame), its mesh's own.
fn untinted_shows(
    (layers, visibility, inherited, place, bounds, mesh): &QueryItem<'_, '_, UntintedPart>,
    (camera, eye): (&Camera, &GlobalTransform),
    meshes: &Assets<bevy::prelude::Mesh>,
) -> bool {
    if !layers.intersects(&bevy::camera::visibility::RenderLayers::layer(
        crate::iso::UNTINTED,
    )) {
        return false;
    }
    let new = layers.is_changed() || visibility.as_ref().is_some_and(DetectChanges::is_changed);
    if new {
        return true;
    }
    if !inherited.is_some_and(|inherited| inherited.get()) {
        return false;
    }
    let Some(place) = place else {
        return true;
    };
    let own = || {
        mesh.as_ref()
            .and_then(|mesh| meshes.get(&mesh.0))
            .and_then(bevy::camera::primitives::MeshAabb::get_aabb)
    };
    let corners: Vec<Vec3> = match bounds.copied().or_else(own) {
        Some(aabb) => {
            let (centre, half) = (Vec3::from(aabb.center), Vec3::from(aabb.half_extents));
            (0..8)
                .map(|k| {
                    let sign = |bit: u32| if k & bit == 0 { -1.0 } else { 1.0 };
                    place.transform_point(centre + half * Vec3::new(sign(1), sign(2), sign(4)))
                })
                .collect()
        }
        None => vec![place.translation()],
    };
    let (mut min, mut max) = (Vec2::MAX, Vec2::MIN);
    for corner in corners {
        // A point the projection does not take: counted as shown.
        let Some(ndc) = camera.world_to_ndc(eye, corner) else {
            return true;
        };
        min = min.min(ndc.truncate());
        max = max.max(ndc.truncate());
    }
    spans(min, max)
}

/// The camera of what the night leaves untinted (`iso::Untinted`, #1191) draws only while a part
/// of its layer shows (#2662): with the window's MSAA, it wrote the night's frame back into the
/// samples, resolved them again and ran its own output pass whatever its layer held, some 1 ms a
/// frame at 3,840 × 2,160 (research #2637). The interface goes with it: Bevy draws it through
/// the window's camera of the highest order, the untinted one while it draws (over the effects),
/// else the world's (`IsDefaultUiCamera`), after the night's pass either way. Its second, of what
/// lies behind the veil (`veil::Behind`), draws while it does and the veil holds a fade.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn on_demand(
    mut commands: Commands,
    mut untinted: Query<
        (Entity, &mut Camera, &ChildOf, Has<IsDefaultUiCamera>),
        (With<crate::iso::Untinted>, Without<crate::veil::Behind>),
    >,
    mut worlds: Query<
        (&mut Camera, &GlobalTransform, Has<IsDefaultUiCamera>),
        Without<crate::iso::Untinted>,
    >,
    parts: Query<UntintedPart, Without<Camera>>,
    meshes: Res<Assets<bevy::prelude::Mesh>>,
    mut drawn: Local<HashMap<Entity, u32>>,
) {
    for (entity, mut camera, parent, marked) in &mut untinted {
        let world = parent.parent();
        let Ok((mut world_camera, eye, world_marked)) = worlds.get_mut(world) else {
            continue;
        };
        let frames = drawn.entry(entity).or_default();
        let warming = *frames < UNTINTED_WARMING;
        *frames = frames.saturating_add(1);
        let shows = warming
            || parts
                .iter()
                .any(|part| untinted_shows(&part, (&world_camera, eye), &meshes));
        if camera.is_active != shows {
            camera.is_active = shows;
        }
        // The untinted camera lays the whole frame of both onto the window: laid by the world's
        // first, it would be written twice.
        if matches!(
            world_camera.output_mode,
            bevy::camera::CameraOutputMode::Skip
        ) != shows
        {
            world_camera.output_mode = if shows {
                bevy::camera::CameraOutputMode::Skip
            } else {
                bevy::camera::CameraOutputMode::default()
            };
        }
        if shows && (!marked || world_marked) {
            commands.entity(entity).insert(IsDefaultUiCamera);
            commands.entity(world).remove::<IsDefaultUiCamera>();
        } else if !shows && (marked || !world_marked) {
            commands.entity(entity).remove::<IsDefaultUiCamera>();
            commands.entity(world).insert(IsDefaultUiCamera);
        }
    }
}

/// Lifts the night of the game left off the camera, which the menus draw through.
fn leave(mut nights: Query<&mut Night>) {
    for mut night in &mut nights {
        *night = Night::default();
    }
}

/// `HH:MM` of a time of day.
pub fn parse_time(text: &str) -> Result<Clock, String> {
    let (h, m) = text.split_once(':').ok_or("expected HH:MM")?;
    let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
    let (hours, minutes) = (number(h)?, number(m)?);
    if hours > 23 || minutes > 59 {
        return Err(format!("{text}: not a time of day"));
    }
    Ok(Clock::at(hours, minutes))
}

/// The clock's rates of the day, from 07:00 to 19:59, and of the night, the rest (`+0x10`,
/// `+0x14`), which the local hero's items' effects 851 and 850 slow at each recomputation of its
/// stats (`opensacred_rules::fight::clock_rates`, docs/re/daynight.md, "The clock", #3496); 1.0
/// each without them.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Rates(pub [f32; 2]);

impl Default for Rates {
    fn default() -> Self {
        Self([1.0; 2])
    }
}

/// The day's hours of the clock's rates, from 07:00 to 19:59, in minutes (`0x4176C0`).
const DAYS_RATE: std::ops::Range<f64> = 420.0..1200.0;

impl Rates {
    /// The rate at the minute `minutes` of the day: the day's from 07:00 to 19:59, else the
    /// night's.
    pub fn at(&self, minutes: f64) -> f32 {
        if DAYS_RATE.contains(&minutes) {
            self.0[0]
        } else {
            self.0[1]
        }
    }
}

/// Sets the clock's rates by the hero's items, as each recomputation of its stats does.
fn rates(
    hero: Query<
        (
            Option<&crate::fight::Holding>,
            Option<&crate::fight::Combat>,
        ),
        With<crate::hero::Body>,
    >,
    mut rates: ResMut<Rates>,
) {
    let new = hero.iter().next().map_or([1.0; 2], |(holding, combat)| {
        holding.map_or([1.0; 2], |holding| {
            opensacred_rules::fight::clock_rates(
                &holding.0.items,
                crate::drops::attributes_of(combat),
            )
        })
    });
    if rates.0 != new {
        bevy::log::debug!("daynight: the clock's rates of the day and the night {new:?}");
        rates.0 = new;
    }
}

/// Advances the clock by the frame's time at its rate of the hour.
pub fn tick(time: Res<Time>, mut clock: ResMut<Clock>, rates: Res<Rates>) {
    let rate = rates.at(clock.minutes());
    clock.advance(f64::from(time.delta_secs() * rate));
}

/// The frame's colour by the night: the ramp of the light's level, and the part of the day's
/// white that the night's level leaves, added to it.
#[derive(Component, ExtractComponent, Clone, Copy, Debug, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct Night {
    /// The darkness (`NIGHT_DARKNESS` as a fraction), the dark's level, the day's part out of 1,
    /// and the light sources' count.
    params: Vec4,
    /// The original's screen pixels per unit of the texture coordinates across and down, and 1
    /// in a dungeon.
    scale: Vec4,
    /// The light sources: their texture coordinates and radius in the original's pixels.
    lights: [Vec4; LIGHTS],
}

impl Night {
    /// The colour by which the night's pass multiplies the frame at its texture coordinates `uv`,
    /// as `night.wesl` takes it (the renderer's tables `0x417F00`, the sources' sum `0x41B510`):
    /// the dark's level and each source's radius less its distance on the original's screen, at
    /// most 223 each and 255 in all; its ramp with the day's part added to each channel, up to
    /// white, or in a dungeon the grey ramp.
    pub fn colour_at(&self, uv: Vec2) -> Vec3 {
        let mut level = self.params.y;
        for (at, source) in self.lights.iter().enumerate() {
            if f32::from(u8::try_from(at).unwrap_or(u8::MAX)) >= self.params.w {
                break;
            }
            let reach = source.z
                - ((uv - source.truncate().truncate()) * self.scale.truncate().truncate()).length();
            if reach >= 1.0 {
                level += reach.min(223.0);
            }
        }
        let level = level.min(255.0);
        let base = 64.0 + 64.0 * self.params.x;
        if self.scale.z > 0.5 {
            return Vec3::splat(((base + level / 3.0) * 0.75 + 64.0) / 255.0);
        }
        let ramp = Vec3::new(base + level / 4.0, base + level / 4.0, base + level / 3.0) / 255.0;
        (ramp + Vec3::splat(self.params.z)).min(Vec3::ONE)
    }
}

/// Gives each model the world's colour at its place on the ground, the night's at that place's
/// point of the world camera's view (`Night::colour_at`), by which the models' shader scales its
/// light before the clamp, as the original's fixed function takes the colour at the object's
/// place (docs/re/drawing.md, "The models' light", #3693); white by day.
fn colour_models(
    cameras: Query<(&Camera, &GlobalTransform, &Night)>,
    models: Query<(&crate::models::Ordered, &GlobalTransform)>,
    mut anchors: ResMut<crate::models::Anchors>,
) {
    let Some((camera, view, night)) = cameras.iter().next() else {
        return;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    for (ordered, place) in &models {
        let Some(slot) = ordered.slot() else {
            continue;
        };
        let colour = camera
            .world_to_viewport(view, place.translation())
            .map_or(Vec3::ONE, |p| {
                night.colour_at(Vec2::new(p.x / size.x, p.y / size.y))
            });
        anchors.colour(slot, colour);
    }
}

/// The radius of each light source's type, by the type (`items.pak +0x32` of the types flagged
/// [`LIGHT`]).
#[derive(Resource, Default)]
pub struct LightTypes(HashMap<u32, f32>);

impl LightTypes {
    /// Reads the light sources' types of `items.ron`.
    pub fn read(tables: &crate::tables::Tables) -> Result<Self> {
        Ok(Self(
            tables
                .items()?
                .iter()
                .filter(|item| flags(item) & LIGHT != 0)
                .map(|item| (item.slot, f32::from(radius(item))))
                .collect(),
        ))
    }
}

/// A type's flags, `items.pak +0x00` as a u32.
fn flags(item: &Item) -> u32 {
    u32::from_le_bytes([item.kind, item.class, item.subclass, item.byte_03])
}

/// A light source's radius, `items.pak +0x32`.
fn radius(item: &Item) -> u16 {
    let [_, _, low, high] = item.words_14[7].to_le_bytes();
    u16::from_le_bytes([low, high])
}

/// The dungeons' sectors (`world.ron`).
#[derive(Resource, Default)]
pub struct Dungeons(HashSet<(u32, u32)>);

impl Dungeons {
    #[cfg(test)]
    pub(crate) fn with_sectors(sectors: impl IntoIterator<Item = (u32, u32)>) -> Self {
        Self(sectors.into_iter().collect())
    }

    pub fn of(world: &World) -> Self {
        Self(
            world
                .sectors
                .iter()
                .filter(|s| s.dungeon)
                .map(|s| (s.x, s.y))
                .collect(),
        )
    }

    /// Whether world `(x, z)` lies in a dungeon's sector.
    pub(crate) fn holds(&self, x: f32, z: f32) -> bool {
        self.0.contains(&crate::music::sector_of(x, z))
    }

    /// Whether sector `at` is a dungeon's.
    pub fn sector(&self, at: (u32, u32)) -> bool {
        self.0.contains(&at)
    }

    /// Whether sector `at`, of the sectors' signed coordinates, is a dungeon's.
    pub fn holds_sector(&self, (x, y): (i32, i32)) -> bool {
        u32::try_from(x)
            .ok()
            .zip(u32::try_from(y).ok())
            .is_some_and(|at| self.sector(at))
    }

    /// Whether sector `at` is hidden (`0x6238C0`, `opensacred_rules::explored::hidden`;
    /// docs/decisions/interface.md, "Compass points at the way out of a dungeon"): a dungeon's
    /// outside the two blocks of them that are not; a missing sector counts as outside.
    pub fn hides(&self, (x, y): (i32, i32)) -> bool {
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return false;
        };
        opensacred_rules::explored::hidden((x, y), self.sector((x, y)))
    }
}

/// The glows' texture, relative to the asset directory (`PARTICLE_GLOW01`).
#[derive(Resource)]
pub struct GlowTexture(pub String);

/// Makes the glows' material (`statics::Glow`), hidden until the dusk: the texture times the
/// colour, unlit, blended over what is drawn by its opacity, as the original blends it, over the
/// other blended things, and dimmed by the faded sprites before it, which the original draws
/// after it over it by their alpha (`blended::Veiled`, #3889).
pub fn make_glow(
    mut commands: Commands,
    texture: Option<Res<GlowTexture>>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<blended::Veiled>>,
) {
    let Some(texture) = texture.filter(|t| !t.0.is_empty()) else {
        return;
    };
    let material = StandardMaterial {
        base_color: Color::NONE,
        base_color_texture: Some(assets.load_tracked(texture.0.clone())),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    };
    commands.insert_resource(crate::statics::Glow(
        materials.add(blended::veiled(material, Layer::Glows)),
    ));
}

/// The glows' colour by the night (`0x62FF60`): from the dusk to the dawn (255, 236, 149) at an
/// opacity of half the night's level, in a dungeon (255, 218, 43) at 64, at any hour; none by day.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "half the night's level, from 0 to 127"
)]
fn glow_colour(minutes: f64, dungeon: bool) -> Color {
    if dungeon {
        Color::srgba_u8(255, 218, 43, 64)
    } else if phase(minutes) == Phase::Day {
        Color::NONE
    } else {
        Color::srgba_u8(255, 236, 149, (level(minutes) / 2.0) as u8)
    }
}

/// Keeps the glows' colour by the clock and the hero's sector.
pub fn glow(
    clock: Res<Clock>,
    dungeons: Res<Dungeons>,
    hero: Query<&Transform, With<crate::hero::Body>>,
    glow: Option<Res<crate::statics::Glow>>,
    mut materials: ResMut<Assets<blended::Veiled>>,
) {
    let Some(glow) = glow else {
        return;
    };
    let dungeon = hero
        .iter()
        .next()
        .is_some_and(|t| dungeons.holds(t.translation.x, t.translation.z));
    let colour = glow_colour(clock.minutes(), dungeon);
    if materials
        .get(&glow.0)
        .is_some_and(|m| m.base.base_color != colour)
        && let Some(mut material) = materials.get_mut(&glow.0)
    {
        material.base.base_color = colour;
    }
}

/// The statics' shadows' alpha at a minute of the day, out of 1: their vertices' `255 − N`
/// (`0x41B9E0`, `0x631EB0`), so they fade out over the dusk and come back over the dawn, in a
/// dungeon too.
fn shadow_alpha(minutes: f64) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a level of 0 to 255, out of 255"
    )]
    let alpha = ((255.0 - level(minutes)) / 255.0) as f32;
    alpha
}

/// Keeps the statics' shadows' alpha by the clock.
pub fn shadows(
    clock: Res<Clock>,
    shadows: Option<Res<crate::statics::StaticShadows>>,
    mut materials: ResMut<Assets<crate::statics::SpriteMaterial>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    let Some(shadows) = shadows else {
        return;
    };
    // None at the options' lowest detail, whose draw lists take no shadow (`0x62BA03`,
    // `0x62AE90`).
    let alpha = if crate::settings::detail(settings.as_deref()) == 0 {
        0.0
    } else {
        shadow_alpha(clock.minutes())
    };
    for handle in [&shadows.list1, &shadows.with_sprites, &shadows.on_floors] {
        if materials.get(handle).is_some_and(|m| m.tint.w != alpha)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.tint.w = alpha;
        }
    }
}

/// A light source in the world, of its radius in the pixels of the original's screen: it lights
/// the screen about the point at the height 0 under its entity, whatever the height it stands at
/// (`0x5AA26E`, `0x41B200`; docs/re/effects.md, "Lights"), while its entity is drawn or has no
/// visibility ([`shining`]).
#[derive(Component)]
pub struct Light(pub f32);

/// A lamp of the radius `radius` for a child of an effect's look: a [`Light`] at its parent's
/// place, dark while its parent is hidden ([`shining`]), going with it.
pub fn lamp(radius: f32) -> (Transform, Visibility, Light) {
    (Transform::IDENTITY, Visibility::default(), Light(radius))
}

/// The light sources among `sector`'s static objects: where they stand on the ground (at height
/// 0) and their radii.
pub fn sources(sector: &Sector, types: &LightTypes) -> Vec<(Vec3, f32)> {
    fn walk(objects: &[StaticObject], types: &LightTypes, out: &mut Vec<(Vec3, f32)>) {
        for object in objects {
            if object.type_flags & LIGHT != 0
                && let Some(&radius) = types.0.get(&object.kind)
            {
                // `48 (cx − cy)` and `24 (cx + cy)` back to the cell.
                let (across, down) = (object.x as f32 / 48.0, object.y as f32 / 24.0);
                let (cx, cy) = ((across + down) / 2.0, (down - across) / 2.0);
                out.push((crate::iso::ground(cx, cy), radius));
            }
            walk(&object.children, types, out);
        }
    }
    let mut out = Vec::new();
    walk(&sector.statics, types, &mut out);
    out
}

impl FullscreenMaterial for Night {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The hero's light.
#[derive(Resource, Default)]
pub struct HeroLight {
    /// Whether the hero's light is doubled by night: the Wood Elf's, class 5, and the
    /// Vampiress's in her night's form, class 7 (`forms`, #758).
    pub doubled: bool,
}

/// The lit torches' types, `TORCH_SMALL_ON` and `TORCH_LARGE_ON` (`0x1600`, `0x1601`).
const TORCHES: [u32; 2] = [0x1600, 0x1601];

/// The hero's light's radius at the night's level (`0x54A7B0`): in a dungeon 200 at any hour, 300
/// with a lit torch among its items (`torch`, [`TORCHES`]); elsewhere 700 by day, whatever it
/// holds, and from the dusk to the dawn 1000 − level · 700/255, doubled where `doubled`, and half
/// as much again with a torch. The items' light then grows it ([`lit`]).
fn hero_radius(phase: Phase, level: f32, dungeon: bool, (doubled, torch): (bool, bool)) -> f32 {
    if dungeon {
        if torch { 300.0 } else { 200.0 }
    } else if phase == Phase::Day {
        700.0
    } else {
        let radius = 1000.0 - level * 700.0 / 255.0;
        let radius = if doubled { 2.0 * radius } else { radius };
        if torch { 1.5 * radius } else { radius }
    }
}

/// The light's radius `radius` of a creature holding `holding`, of `combat`'s attributes, grown
/// by its items' effect of the light (865, `0x54A9C3`, `opensacred_rules::fight::lit_radius`); as
/// it was without items.
fn lit(
    radius: f32,
    (holding, combat): (
        Option<&crate::fight::Holding>,
        Option<&crate::fight::Combat>,
    ),
) -> f32 {
    use opensacred_rules::fight as rules;
    let value = holding.map_or(0.0, |holding| {
        rules::item_effect(
            &holding.0.items,
            rules::LIGHT,
            crate::drops::attributes_of(combat),
            None,
        )
    });
    rules::lit_radius(radius, value)
}

/// Whether the hero holds a lit torch: one in a hand of its weapon set selected, among the items
/// it wears and holds (`+0x1A4`'s 19).
fn holds_torch(sets: Option<&crate::sets::WeaponSets>) -> bool {
    sets.and_then(|sets| sets.halves.get(sets.selected))
        .is_some_and(|halves| {
            halves
                .iter()
                .flatten()
                .any(|held| TORCHES.contains(&held.item))
        })
}

/// Where a light source at `at` lights the screen: the point at the height 0 under it ([`Light`]).
fn ground(at: &GlobalTransform) -> Vec3 {
    at.translation().with_y(0.0)
}

/// The light sources of `lights` that shine, where each lights the ground and its radius: those
/// drawn, and the statics', which have no visibility. One hidden, as with its look on a storey
/// that its building's state hides, gives none, as the original adds an FX object's light by its
/// draw alone (`0x5AA27E`; docs/re/effects.md, "Lights").
fn shining<'a>(
    lights: impl IntoIterator<
        Item = (
            &'a GlobalTransform,
            &'a Light,
            Option<&'a InheritedVisibility>,
        ),
    >,
) -> impl Iterator<Item = (Vec3, f32)> {
    lights
        .into_iter()
        .filter(|(_, _, drawn)| drawn.is_none_or(|drawn| drawn.get()))
        .map(|(at, light, _)| (ground(at), light.0))
}

/// Whether the frame's table of lights takes a source of the radius `radius`
/// ([`TAKEN_ABOVE`]).
fn taken(radius: f32) -> bool {
    radius > TAKEN_ABOVE
}

/// Keeps the camera's night by the clock and the light sources on screen.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "a level from 0 to 255 and a count of 32 in floats of the shader"
)]
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub fn light(
    clock: Res<Clock>,
    dungeons: Res<Dungeons>,
    (hero_light, sets): (Res<HeroLight>, Option<Res<crate::sets::WeaponSets>>),
    mut cameras: Query<(&Camera, &GlobalTransform, &Projection, &mut Night)>,
    hero: Query<
        (
            Entity,
            &Transform,
            (
                Option<&crate::fight::Holding>,
                Option<&crate::fight::Combat>,
            ),
        ),
        With<crate::hero::Body>,
    >,
    lights: Query<
        (&GlobalTransform, &Light, Option<&InheritedVisibility>),
        Without<crate::hero::Body>,
    >,
    (followers, held): (
        Query<(Entity, &Transform, &crate::followers::Follower)>,
        Query<(&crate::npcs::Piece, &crate::models::OrderedWith), With<crate::npcs::Wielded>>,
    ),
) {
    let minutes = clock.minutes();
    let level = level(minutes) as f32;
    let hero = hero.iter().next();
    let dungeon = hero.is_some_and(|(_, t, _)| dungeons.holds(t.translation.x, t.translation.z));
    let radius = |doubled, torch| hero_radius(phase(minutes), level, dungeon, (doubled, torch));
    // The hero's light, grown by its items' light, and its followers', each lit as a hero by its
    // own items, of a type that doubles none (`0x54A7DE`: a creature of the flags `0x104` whose
    // master is the player); the followers' items carry no values here, so their light grows
    // by none.
    let heroes: Vec<(Vec3, f32)> = hero
        .map(|(_, t, holding)| {
            let torch = holds_torch(sets.as_deref());
            (
                t.translation,
                lit(radius(hero_light.doubled, torch), holding),
            )
        })
        .into_iter()
        .chain(
            followers
                .iter()
                .filter(|(_, _, follower)| hero.is_some_and(|(hero, _, _)| follower.master == hero))
                .map(|(follower, t, _)| {
                    let torch = held.iter().any(|(piece, &crate::models::OrderedWith(by))| {
                        by == follower && crate::torches::lit(piece.model())
                    });
                    (t.translation, radius(false, torch))
                }),
        )
        .collect();
    for (camera, view, projection, mut night) in &mut cameras {
        let Some(size) = camera.logical_viewport_size() else {
            continue;
        };
        // The view spans the original's 768 pixels down at zoom 1, and its share of them across.
        let scale = match projection {
            Projection::Orthographic(ortho) => ortho.scale,
            _ => 1.0,
        };
        let down = SCREEN * scale;
        let across = down * size.x / size.y;
        let uv = |world: Vec3| {
            camera
                .world_to_viewport(view, world)
                .ok()
                .map(|p| Vec2::new(p.x / size.x, p.y / size.y))
        };
        let mut found: Vec<(Vec2, f32)> = heroes
            .iter()
            .filter_map(|&(at, r)| uv(at).map(|p| (p, r)))
            .chain(shining(&lights).filter_map(|(at, r)| uv(at).map(|p| (p, r))))
            // The sources that the table takes, and that can reach the view.
            .filter(|&(_, r)| taken(r))
            .filter(|(p, r)| {
                let reach = Vec2::new(r / across, r / down);
                p.x > -reach.x && p.x < 1.0 + reach.x && p.y > -reach.y && p.y < 1.0 + reach.y
            })
            .collect();
        found.sort_by(|a, b| {
            let d = |p: Vec2| (p - Vec2::splat(0.5)).length_squared();
            d(a.0).total_cmp(&d(b.0))
        });
        found.truncate(LIGHTS);
        let mut lights = [Vec4::ZERO; LIGHTS];
        for (slot, (p, r)) in lights.iter_mut().zip(&found) {
            *slot = Vec4::new(p.x, p.y, *r, 0.0);
        }
        let next = Night {
            params: Vec4::new(DARKNESS, DARK, (255.0 - level) / 255.0, found.len() as f32),
            scale: Vec4::new(across, down, f32::from(u8::from(dungeon)), 0.0),
            lights,
        };
        if night.params != next.params || night.scale != next.scale || night.lights != next.lights {
            *night = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_night_gives_a_place_its_ramp_and_a_dungeon_its_grey() {
        let near = |a: Vec3, b: Vec3| (a * 255.0 - b).abs().max_element() < 0.5;
        let mut lights = [Vec4::ZERO; LIGHTS];
        // A source of the radius 200 at the view's centre, the original's 1024 × 768 pixels.
        lights[0] = Vec4::new(0.5, 0.5, 200.0, 0.0);
        let night = |day: f32, dungeon: bool, count: f32| Night {
            params: Vec4::new(DARKNESS, DARK, day, count),
            scale: Vec4::new(1024.0, 768.0, f32::from(u8::from(dungeon)), 0.0),
            lights,
        };
        // Far from any light by night, (104, 104, 107); at the brightest (160, 160, 181).
        let dark = night(0.0, false, 1.0).colour_at(Vec2::new(0.0, 0.0));
        assert!(near(dark, Vec3::new(104.0, 104.0, 106.67)), "{dark}");
        let lit = night(0.0, false, 1.0).colour_at(Vec2::new(0.5, 0.5));
        assert!(near(lit, Vec3::new(154.0, 154.0, 173.33)), "{lit}");
        let mut bright = night(0.0, false, 2.0);
        bright.lights[1] = Vec4::new(0.5, 0.5, 200.0, 0.0);
        assert!(near(
            bright.colour_at(Vec2::splat(0.5)),
            Vec3::new(159.75, 159.75, 181.0)
        ));
        // By day white; in a dungeon the grey ramp, 144 in the dark.
        assert_eq!(night(1.0, false, 1.0).colour_at(Vec2::ZERO), Vec3::ONE);
        let grey = night(1.0, true, 0.0).colour_at(Vec2::ZERO);
        assert!(near(grey, Vec3::splat(144.0)), "{grey}");
    }

    #[test]
    fn the_clock_runs_at_the_days_rate_from_seven_to_eight_at_night() {
        let rates = Rates([0.5, 2.0]);
        assert_eq!(rates.at(419.0), 2.0);
        assert_eq!(rates.at(420.0), 0.5);
        assert_eq!(rates.at(1199.0), 0.5);
        assert_eq!(rates.at(1200.0), 2.0);
        assert_eq!(Rates::default().at(0.0), 1.0);
        // A frame at the rate 0.5 by day advances it by half.
        let mut clock = Clock::at(12, 0);
        clock.advance(f64::from(10.0 * rates.at(clock.minutes())));
        assert_eq!(clock.minutes(), 12.0 * 60.0 + 2.0);
    }

    #[test]
    fn an_untinted_part_shows_within_the_view_and_its_margin() {
        // #2662: within the view, across its edge, within its margin; past it.
        let shows = |min: (f32, f32), max: (f32, f32)| spans(Vec2::from(min), Vec2::from(max));
        assert!(shows((-0.2, -0.2), (0.2, 0.2)));
        assert!(shows((0.9, 0.0), (1.5, 0.3)));
        assert!(shows((1.2, 1.2), (1.3, 1.3)));
        assert!(shows((-3.0, -3.0), (3.0, 3.0)));
        assert!(!shows((1.3, 0.0), (1.6, 0.2)));
        assert!(!shows((0.0, -2.0), (0.2, -1.3)));
    }

    #[test]
    fn the_phases_and_the_nights_level_follow_the_renderers_times() {
        let at = |h: f64, m: f64| h * 60.0 + m;
        assert_eq!(phase(at(8.0, 0.0)), Phase::Day);
        assert_eq!(phase(at(20.0, 20.0)), Phase::Dusk);
        assert_eq!(phase(at(23.0, 0.0)), Phase::Night);
        assert_eq!(phase(at(1.0, 0.0)), Phase::Night);
        assert_eq!(phase(at(4.0, 0.0)), Phase::Dawn);
        assert_eq!(level(at(12.0, 0.0)), 0.0);
        assert_eq!(level(at(21.0, 20.0)), 127.5);
        assert_eq!(level(at(22.0, 20.0)), 255.0);
        assert_eq!(level(at(0.0, 0.0)), 255.0);
        assert_eq!(level(at(4.0, 20.0)), 127.5);
        assert_eq!(level(at(5.0, 20.0)), 0.0);
    }

    #[test]
    fn the_clock_starts_at_eight_and_a_day_lasts_an_hour() {
        let mut clock = Clock::default();
        assert_eq!(clock.minutes(), 480.0);
        clock.advance(1800.0);
        assert_eq!(clock.minutes(), 480.0 + 720.0);
        clock.advance(1800.0);
        assert_eq!(clock.minutes(), 480.0);
        assert_eq!(Clock::at(22, 30).phase(), Phase::Night);
    }

    #[test]
    fn a_static_light_stands_at_its_cell() {
        // `SimpleLightSmall` of radius 300 at the iso position of cell (10, 4).
        let mut types = LightTypes::default();
        types.0.insert(1000, 300.0);
        let object = |kind, type_flags| StaticObject {
            cell: 0,
            kind,
            flags: 0,
            x: 48 * (10 - 4),
            y: 24 * (10 + 4),
            record: 0,
            type_flags,
            mask: 0,
            sprite: 0,
            miniature: None,
            shadow: None,
            floor: None,
            children: Vec::new(),
        };
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: Vec::new(),
            statics: vec![object(1000, 0x20009), object(1001, 0x9)],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let found = sources(&sector, &types);
        assert_eq!(found, [(crate::iso::ground(10.0, 4.0), 300.0)]);
        assert_eq!(hero_radius(Phase::Day, 0.0, false, (true, false)), 700.0);
        assert_eq!(
            hero_radius(Phase::Night, 255.0, false, (false, false)),
            300.0
        );
        assert_eq!(
            hero_radius(Phase::Night, 255.0, false, (true, false)),
            600.0
        );
        assert_eq!(hero_radius(Phase::Dusk, 0.0, false, (false, false)), 1000.0);
        assert_eq!(hero_radius(Phase::Night, 255.0, true, (true, false)), 200.0);
        // A torch: 300 in a dungeon, half as much again by night, nothing by day.
        assert_eq!(hero_radius(Phase::Night, 255.0, true, (false, true)), 300.0);
        assert_eq!(
            hero_radius(Phase::Night, 255.0, false, (false, true)),
            450.0
        );
        assert_eq!(hero_radius(Phase::Night, 255.0, false, (true, true)), 900.0);
        assert_eq!(hero_radius(Phase::Day, 0.0, false, (false, true)), 700.0);
    }

    #[test]
    fn a_torch_lights_the_hero_from_the_set_in_its_hands() {
        use opensacred_rules::drops::{Dropped, Kind};
        let torch = Dropped {
            kind: Kind::Other,
            item: 0x1601,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut sets = crate::sets::WeaponSets::default();
        sets.halves[1][0] = Some(torch);
        assert!(!holds_torch(Some(&sets)));
        sets.selected = 1;
        assert!(holds_torch(Some(&sets)));
        assert!(!holds_torch(None));
    }

    #[test]
    fn a_fires_light_pools_at_the_ground_under_it() {
        // docs/re/effects.md, "Lights": a brazier's fire drawn 27 up lights the
        // screen about the point at the height 0 under it.
        let fire = GlobalTransform::from_translation(Vec3::new(120.0, 27.0, 340.0));
        assert_eq!(ground(&fire), Vec3::new(120.0, 0.0, 340.0));
    }

    #[test]
    fn a_light_of_a_radius_up_to_its_least_is_not_taken() {
        // docs/re/daynight.md, "The light": the table takes a source only of a radius above it.
        assert!(!taken(TAKEN_ABOVE));
        assert!(!taken(0.0));
        assert!(taken(TAKEN_ABOVE + 1.0));
    }

    #[test]
    fn a_light_hidden_with_its_look_gives_none_and_a_statics_shines() {
        let at = GlobalTransform::from_translation(Vec3::new(10.0, 5.0, 20.0));
        let (hidden, drawn) = (InheritedVisibility::HIDDEN, InheritedVisibility::VISIBLE);
        let lights = [
            (&at, &Light(100.0), Some(&hidden)),
            (&at, &Light(200.0), Some(&drawn)),
            (&at, &Light(300.0), None),
        ];
        let under = Vec3::new(10.0, 0.0, 20.0);
        assert_eq!(
            shining(lights).collect::<Vec<_>>(),
            [(under, 200.0), (under, 300.0)]
        );
    }

    #[test]
    fn the_glows_show_by_night_and_in_the_dungeons() {
        let minutes = |h: f64| h * 60.0;
        assert_eq!(glow_colour(minutes(12.0), false), Color::NONE);
        assert_eq!(
            glow_colour(minutes(23.5), false),
            Color::srgba_u8(255, 236, 149, 127)
        );
        // Half way through the dusk: the night's level 127, the glow's opacity 63.
        assert_eq!(
            glow_colour(minutes(21.0) + 20.0, false),
            Color::srgba_u8(255, 236, 149, 63)
        );
        assert_eq!(
            glow_colour(minutes(12.0), true),
            Color::srgba_u8(255, 218, 43, 64)
        );
    }

    #[test]
    fn the_shadows_fade_out_by_night() {
        let minutes = |h: f64| h * 60.0;
        assert_eq!(shadow_alpha(minutes(12.0)), 1.0);
        assert_eq!(shadow_alpha(minutes(23.5)), 0.0);
        // Half way through the dusk, the night's level 127.5.
        assert!((shadow_alpha(minutes(21.0) + 20.0) - 0.5).abs() < 0.01);
    }

    #[test]
    fn the_cameras_of_the_window_take_its_size_in_the_same_frames() {
        use bevy::camera::CameraUpdateSystems;
        use bevy::math::UVec2;
        use bevy::prelude::{AssetEvent, Assets, Image, Window};
        use bevy::window::{
            PrimaryWindow, WindowCreated, WindowResized, WindowResolution, WindowScaleFactorChanged,
        };
        let mut app = App::new();
        app.add_message::<WindowResized>()
            .add_message::<WindowCreated>()
            .add_message::<WindowScaleFactorChanged>()
            .add_message::<AssetEvent<Image>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<bevy::render::texture::ManualTextureViews>()
            .add_systems(
                PostUpdate,
                (
                    follow.before(CameraUpdateSystems),
                    bevy::render::camera::camera_system.in_set(CameraUpdateSystems),
                ),
            );
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(3840, 2160).with_scale_factor_override(1.0),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let world = app
            .world_mut()
            .spawn((crate::iso::camera(Vec3::ZERO, 1.0), Night::default()))
            .id();
        let untinted = app.world_mut().spawn(crate::iso::untinted()).id();
        app.update();
        let sizes = |app: &App| {
            [world, untinted].map(|camera| {
                app.world()
                    .get::<Camera>(camera)
                    .and_then(Camera::physical_target_size)
            })
        };
        assert_eq!(sizes(&app), [Some(UVec2::new(3840, 2160)); 2]);
        // F11 to a window sets the window's size at once (`settings::display`), and the system
        // reports the resize frames later: the two cameras of the window share a depth texture,
        // which they must not size differently in between (#1590).
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set_physical_resolution(1920, 1080);
        for _ in 0..3 {
            app.update();
            let [a, b] = sizes(&app);
            assert_eq!(a, b);
        }
        app.world_mut().write_message(WindowResized {
            window,
            width: 1920.0,
            height: 1080.0,
        });
        app.update();
        assert_eq!(sizes(&app), [Some(UVec2::new(1920, 1080)); 2]);
        // The zoom follows the world camera's.
        if let Some(mut projection) = app.world_mut().get_mut::<Projection>(world)
            && let Projection::Orthographic(ortho) = &mut *projection
        {
            ortho.scale = 2.0;
        }
        app.update();
        let scale = |camera| match app.world().get::<Projection>(camera) {
            Some(Projection::Orthographic(ortho)) => ortho.scale,
            _ => 0.0,
        };
        assert_eq!((scale(world), scale(untinted)), (2.0, 2.0));
    }

    #[test]
    fn the_night_ramp_is_a_bluish_grey() {
        let (rg, b) = ramp(DARK);
        assert_eq!((rg, b.round()), (104.0, 107.0));
        let (rg, b) = ramp(255.0);
        assert_eq!((rg.round(), b), (160.0, 181.0));
    }
}
