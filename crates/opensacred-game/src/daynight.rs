//! Day and night (docs/re/daynight.md): the game's clock, its phases and the night's darkness.
//!
//! [`Clock`] advances the seconds of the day ([`Phase`], [`Rates`]; docs/decisions/saves.md,
//! "Calendar date omitted from clock and saves"), [`Dungeons`] tracks dungeon sectors, and
//! [`Night`] drives the fullscreen lighting pass (`night.wesl`; docs/decisions/drawing.md, "Night
//! as a pass over the frame", "Night level and hero light radius in floats", "Night darkness held
//! at 50") with [`Light`], static [`Source`]s (docs/re/drawing.md, "The miniatures";
//! docs/re/effects.md, "Lights"), and [`HeroLight`] (classes 5 and 7). [`make_glow`] and [`glow`]
//! tint the lamps' glows (`statics::Glow`, `blended::Veiled`; docs/decisions/drawing.md, "Effects
//! dimmed by the faded sprites before them"), and [`shadows`] fades static shadows by the night
//! level. Registered by [`DayNightPlugin`].

use std::collections::HashMap;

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

/// `NIGHT_DARKNESS` fraction held at the default 50 (docs/decisions/drawing.md, "Night darkness
/// held at 50").
const DARKNESS: f32 = 0.5;
/// The light's level at a point that no light source reaches.
const DARK: f32 = 32.0;
/// The type flag of the light sources (`items.pak +0x00`).
const LIGHT: u32 = 0x20000;
/// The light sources the pass takes, the nearest the screen's centre first
/// (docs/decisions/drawing.md, "Night as a pass over the frame").
pub const LIGHTS: usize = 32;
/// The radius that the frame's table of lights takes a source only above (`0x41B200`,
/// `0x41B170`; docs/re/daynight.md, "The light").
const TAKEN_ABOVE: f32 = 10.0;
/// The original's screen height, in whose pixels the radii are (`iso::SCREEN_HEIGHT`).
const SCREEN: f32 = 768.0;

pub use opensacred_rules::daynight::{Phase, level, phase};

/// The game's clock resource wrapping [`opensacred_rules::daynight::Clock`] (docs/decisions/saves.md,
/// "Calendar date omitted from clock and saves").
#[derive(Resource, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Clock(pub opensacred_rules::daynight::Clock);

impl Clock {
    /// A clock at `hours:minutes`.
    pub fn at(hours: u32, minutes: u32) -> Self {
        Self(opensacred_rules::daynight::Clock::at(hours, minutes))
    }

    /// The minutes of the day, whole, as the original counts them (`hours · 60 + minutes`).
    pub fn minutes(&self) -> f64 {
        self.0.minutes()
    }

    /// The minute of the day, 0 to 1439 (`minutes`).
    pub fn minute(&self) -> u16 {
        self.0.minute()
    }

    /// The renderer's wind at this minute, in the models' frame (`opensacred_rules::daynight::Clock::wind`).
    pub fn wind(&self) -> [f32; 3] {
        self.0.wind()
    }

    /// The current [`Phase`] of the day.
    pub fn phase(&self) -> Phase {
        self.0.phase()
    }

    /// Whether the clock stands in the day (`opensacred_rules::daynight::Clock::is_day`).
    pub fn is_day(&self) -> bool {
        self.0.is_day()
    }

    /// Advances the clock by a frame's time of `seconds`.
    fn advance(&mut self, seconds: f64) {
        self.0.advance(seconds);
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

/// `HH:MM` of a time of day ([`opensacred_rules::daynight::parse_time`]).
pub fn parse_time(text: &str) -> Result<Clock, String> {
    opensacred_rules::daynight::parse_time(text).map(Clock)
}

/// The clock's rates of the day and of the night ([`opensacred_rules::daynight::Rates`]),
/// updated from the hero's worn items (`opensacred_rules::fight::clock_rates`).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Rates(pub [f32; 2]);

impl Default for Rates {
    fn default() -> Self {
        Self(opensacred_rules::daynight::Rates::default().0)
    }
}

impl Rates {
    /// The rate at the minute `minutes` of the day (`opensacred_rules::daynight::Rates::at`).
    pub fn at(&self, minutes: f64) -> f32 {
        opensacred_rules::daynight::Rates(self.0).at(minutes)
    }
}

/// Sets the clock's rates by the hero's items, as each recomputation of its stats does, using
/// its holder type and pre-item grown attributes (`0x5796A0`; docs/re/items.md, "The bonus slots
/// in the values (`0x5796A0`)").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn rates(
    hero: Query<
        (
            Option<&crate::fight::Base>,
            Option<&crate::fight::Health>,
            Option<&crate::fight::Holding>,
        ),
        With<crate::hero::Body>,
    >,
    experience: Option<Res<crate::fight::Experience>>,
    mut rates: ResMut<Rates>,
) {
    let new = hero
        .iter()
        .next()
        .map_or([1.0; 2], |(base, health, holding)| {
            holding.map_or([1.0; 2], |holding| {
                let (holder, attributes) = match base {
                    Some(base) => {
                        let level = health
                            .map(|health| health.level)
                            .or_else(|| experience.as_deref().map(|exp| exp.level))
                            .unwrap_or(1);
                        (
                            base.0.id,
                            opensacred_rules::fight::grown_attributes(&base.0, level),
                        )
                    }
                    None => (0, [0.0; 6]),
                };
                opensacred_rules::fight::clock_rates(&holding.0.items, holder, attributes)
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
    /// The original's screen pixels per unit of the texture coordinates across and down, 1 in a
    /// dungeon, and the share of the frame that the world is drawn into (`scale::Share`).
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
/// place (docs/re/drawing.md, "The models' light"; docs/decisions/drawing.md, "Night as a pass
/// over the frame"); white by day.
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
            .world_to_viewport(view, ground(place))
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

/// The dungeons' sectors and their `world.ron` areas (`world.ron`).
#[derive(Resource, Default)]
pub struct Dungeons(HashMap<(u32, u32), u8>);

impl Dungeons {
    #[cfg(test)]
    pub(crate) fn with_sectors(sectors: impl IntoIterator<Item = (u32, u32)>) -> Self {
        Self(sectors.into_iter().map(|sector| (sector, 1)).collect())
    }

    #[cfg(test)]
    pub(crate) fn with_areas(sectors: impl IntoIterator<Item = ((u32, u32), u8)>) -> Self {
        Self(sectors.into_iter().collect())
    }

    pub fn of(world: &World) -> Self {
        Self(
            world
                .sectors
                .iter()
                .filter(|s| s.dungeon)
                .map(|s| ((s.x, s.y), s.area))
                .collect(),
        )
    }

    /// Whether world `(x, z)` lies in a dungeon's sector.
    pub(crate) fn holds(&self, x: f32, z: f32) -> bool {
        self.0.contains_key(&crate::music::sector_of(x, z))
    }

    /// Whether sector `at` is a dungeon's.
    pub fn sector(&self, at: (u32, u32)) -> bool {
        self.0.contains_key(&at)
    }

    /// The `world.ron` area of dungeon sector `at`, if `at` is a dungeon sector.
    pub fn area(&self, (x, y): (i32, i32)) -> Option<u8> {
        let sector = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
        self.0.get(&sector).copied()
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
/// colour, unlit, blended over what is drawn by its opacity in [`Layer::Glows`], and dimmed by
/// faded sprites before it (`blended::Veiled`; docs/decisions/drawing.md, "Effects dimmed by the
/// faded sprites before them").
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
    for handle in shadows.all() {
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

/// A static light source of a sector: its ground point at height 0, its radius, and its building
/// part when the static is gated by a building's mask (`0x62FF60`, `0x62E410`;
/// docs/re/drawing.md, "Buildings: masks and layers").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    /// World point on the ground (height 0) where the lamp shines.
    pub at: Vec3,
    /// Light radius in the original's screen pixels (`items.pak +0x32`).
    pub radius: f32,
    /// Building anchor and visibility mask when gated by a building's state.
    pub part: Option<(crate::buildings::Anchor, u8)>,
}

/// The isometric screen pixel `(x, y)` where a static light registers (`0x62FF60`,
/// `0x630C6D`–`0x630CA5`; docs/re/drawing.md, "The miniatures"): miniatures add half their
/// frame or square size and truncate, while non-miniatures (`SimpleLight*`) keep `(object.x,
/// object.y)`.
fn miniature_light_point(object: &StaticObject) -> (f32, f32) {
    if object.flags & crate::statics::MINIATURE == 0 {
        return (object.x as f32, object.y as f32);
    }
    let Some(mini) = object.miniature else {
        return (object.x as f32, object.y as f32);
    };
    let [cols, rows, size, _, _] = mini.params;
    let (half_w, half_h) = if object.flags & crate::statics::ANIMATED != 0 {
        if cols == 0 || rows == 0 {
            return (object.x as f32, object.y as f32);
        }
        (
            f64::from(crate::statics::MINIATURE_ATLAS) / f64::from(cols) * 0.5,
            f64::from(crate::statics::MINIATURE_ATLAS) / f64::from(rows) * 0.5,
        )
    } else {
        let half = f64::from(size) * 0.5;
        (half, half)
    };
    #[expect(
        clippy::cast_possible_truncation,
        reason = "truncated isometric pixel coordinates fit in f32"
    )]
    let point = (
        (f64::from(object.x) + half_w).trunc() as f32,
        (f64::from(object.y) + half_h).trunc() as f32,
    );
    point
}

/// The light sources among `sector`'s static objects (`0x62AE90`, `0x62FF60`, `0x630C6D`–
/// `0x630CA5`): visible `LIGHT` statics (skipping `statics::HIDDEN`, while still traversing
/// children), centred on miniature quads where applicable, with their radii and building parts.
pub fn sources(sector: &Sector, types: &LightTypes) -> Vec<Source> {
    fn walk(sector: &Sector, objects: &[StaticObject], types: &LightTypes, out: &mut Vec<Source>) {
        for object in objects {
            if object.type_flags & LIGHT != 0
                && object.flags & crate::statics::HIDDEN == 0
                && let Some(&radius) = types.0.get(&object.kind)
            {
                // `48 (cx − cy)` and `24 (cx + cy)` back to the cell.
                let (px, py) = miniature_light_point(object);
                let (across, down) = (px / 48.0, py / 24.0);
                let (cx, cy) = ((across + down) / 2.0, (down - across) / 2.0);
                out.push(Source {
                    at: crate::iso::ground(cx, cy),
                    radius,
                    part: crate::statics::part_of(object, sector),
                });
            }
            walk(sector, &object.children, types, out);
        }
    }
    let mut out = Vec::new();
    walk(sector, &sector.statics, types, &mut out);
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

/// The hero's light's radius at the night's level (`0x54A7B0`; docs/decisions/drawing.md, "Night
/// level and hero light radius in floats"): in a dungeon 200 at any hour, multiplied by
/// [`opensacred_rules::daynight::TORCH_LIGHT_FACTOR`] (300) with a lit torch among its items
/// (`torch`, [`opensacred_rules::daynight::TORCHES`]); elsewhere 700 by day, whatever it holds,
/// and from the dusk to the dawn 1000 − level · 700/255, doubled where `doubled`, and multiplied
/// by [`opensacred_rules::daynight::TORCH_LIGHT_FACTOR`] with a torch. The items' light then grows
/// it ([`lit`]).
fn hero_radius(phase: Phase, level: f32, dungeon: bool, (doubled, torch): (bool, bool)) -> f32 {
    let torch_factor = if torch {
        opensacred_rules::daynight::TORCH_LIGHT_FACTOR
    } else {
        1.0
    };
    if dungeon {
        200.0 * torch_factor
    } else if phase == Phase::Day {
        700.0
    } else {
        let radius = 1000.0 - level * 700.0 / 255.0;
        let radius = if doubled { 2.0 * radius } else { radius };
        radius * torch_factor
    }
}

/// Creature types whose outdoor night light radius doubles (`0x54A7B0`): Wood Elf (5) and
/// Vampiress night form (7).
const DOUBLED_TYPES: [u32; 2] = [5, opensacred_rules::arts::VAMPIRESS_BY_NIGHT];

/// The light's radius `radius` of a creature of type `holder` holding/wearing `items`, with
/// `combat`'s attributes, grown by effect 865 (`0x54A9C3`, `opensacred_rules::fight::lit_radius`).
fn lit_items(
    radius: f32,
    holder: u32,
    items: &[opensacred_rules::fight::ItemValues],
    combat: Option<&crate::fight::Combat>,
) -> f32 {
    use opensacred_rules::fight as rules;
    let value = rules::item_effect(
        items,
        holder,
        rules::LIGHT,
        crate::drops::attributes_of(combat),
        None,
    );
    rules::lit_radius(radius, value)
}

/// The light's radius `radius` of a hero holding `holding`, of `combat`'s attributes, grown by
/// its items' effect of the light ([`lit_items`]); as it was without items.
fn lit(
    radius: f32,
    (base, holding, combat): (
        Option<&crate::fight::Base>,
        Option<&crate::fight::Holding>,
        Option<&crate::fight::Combat>,
    ),
) -> f32 {
    let holder = base.map_or(0, |base| base.id);
    let items = holding.map_or(&[][..], |holding| &holding.0.items);
    lit_items(radius, holder, items, combat)
}

/// Whether the hero holds a lit torch: one in a hand of its weapon set selected, among the items
/// it wears and holds (`+0x1A4`'s 19).
pub(crate) fn holds_torch(sets: Option<&crate::sets::WeaponSets>) -> bool {
    sets.and_then(|sets| sets.halves.get(sets.selected))
        .is_some_and(|halves| {
            halves
                .iter()
                .flatten()
                .any(|held| opensacred_rules::daynight::is_lit_torch(held.item))
        })
}

/// Where a light source at `at` lights the screen: the point at the height 0 under it ([`Light`]).
fn ground(at: &GlobalTransform) -> Vec3 {
    at.translation().with_y(0.0)
}

/// The light sources of `lights` that shine, where each lights the ground and its radius: those
/// drawn, and unmasked statics, which have no visibility. One hidden — such as an effect's lamp
/// or an indoor `LIGHT` static (`buildings::Part`) on a storey that its building's state hides —
/// gives none, as the original adds a light only when drawn (`0x5AA27E`, `0x62FF60`, `0x62E410`;
/// docs/re/effects.md, "Lights"; docs/re/drawing.md, "Buildings: masks and layers").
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

/// Keeps the camera's night pass by the clock and up to [`LIGHTS`] nearest light sources on screen
/// (docs/decisions/drawing.md, "Night as a pass over the frame").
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
                Option<&crate::fight::Base>,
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
        Query<(
            Entity,
            &Transform,
            &crate::followers::Follower,
            Option<&InheritedVisibility>,
            Option<&crate::npcs::Arms>,
            Option<&crate::fight::Combat>,
        )>,
        Query<(&crate::npcs::Piece, &crate::models::OrderedWith), With<crate::npcs::Wielded>>,
    ),
) {
    let minutes = clock.minutes();
    let level = level(minutes) as f32;
    let hero = hero.iter().next();
    let dungeon = hero.is_some_and(|(_, t, _)| dungeons.holds(t.translation.x, t.translation.z));
    let radius = |doubled, torch| hero_radius(phase(minutes), level, dungeon, (doubled, torch));
    // The hero's light and its drawn followers' (`0x54A7DE`: a creature of the flags `0x104` whose
    // master is the player): both project at ground height 0 (`with_y(0.0)`), double for creature
    // types 5 and 7, and scale by item effect 865 ([`lit_items`]), skipping hidden followers.
    let heroes: Vec<(Vec3, f32)> = hero
        .map(|(_, t, holding)| {
            let torch = holds_torch(sets.as_deref());
            (
                t.translation.with_y(0.0),
                lit(radius(hero_light.doubled, torch), holding),
            )
        })
        .into_iter()
        .chain(
            followers
                .iter()
                .filter(|(_, _, follower, drawn, _, _)| {
                    hero.is_some_and(|(hero, _, _)| follower.master == hero)
                        && drawn.is_none_or(|drawn| drawn.get())
                })
                .map(|(follower, t, _, _, arms, combat)| {
                    let torch = held.iter().any(|(piece, &crate::models::OrderedWith(by))| {
                        by == follower && crate::torches::lit(piece.model())
                    });
                    let holder = arms.map_or(0, crate::npcs::Arms::creature_id);
                    let doubled = DOUBLED_TYPES.contains(&holder);
                    let items = arms.map(crate::npcs::Arms::item_values).unwrap_or_default();
                    (
                        t.translation.with_y(0.0),
                        lit_items(radius(doubled, torch), holder, &items, combat),
                    )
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
            scale: Vec4::new(
                across,
                down,
                f32::from(u8::from(dungeon)),
                crate::scale::Share::asked().0,
            ),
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
            animation: None,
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
        assert_eq!(
            found,
            [Source {
                at: crate::iso::ground(10.0, 4.0),
                radius: 300.0,
                part: None,
            }]
        );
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

    #[test]
    fn clock_rates_use_pre_item_attributes_and_admit_by_holder() {
        use opensacred_rules::fight::{Bonus, DAY_SLOWER, Holds, ItemValues, NIGHT_SLOWER};
        let mut item = ItemValues::default();
        // Item raises `a0` by +100 (`815`) and slows day (`851`) scaled by `a0`: `rates` must
        // scale by pre-item `a0 = 50` (giving 50 * 5 / 100 = 2.5 -> rate 0.75), not post-item 150.
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: 815,
            value: 100,
        };
        item.bonuses[1] = Bonus {
            condition: 0,
            effect: DAY_SLOWER | 1 << 16,
            value: 5,
        };
        // Night slower restricted to holder 3 (`0x0300`): must be ignored for holder 2.
        item.bonuses[2] = Bonus {
            condition: 0x0300,
            effect: NIGHT_SLOWER,
            value: 4,
        };
        let mut base = opensacred_rules::fight::Base {
            id: 2,
            ..opensacred_rules::fight::Base::default()
        };
        base.attributes[0] = 50;
        let mut app = App::new();
        app.init_resource::<Rates>().add_systems(Update, rates);
        let hero = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                crate::fight::Base(base),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                crate::fight::Holding(Holds {
                    items: vec![item],
                    ..Holds::default()
                }),
            ))
            .id();
        app.update();
        let got = app.world().resource::<Rates>().0;
        assert!(
            (got[0] - 0.75).abs() < 1e-6 && (got[1] - 1.0).abs() < 1e-6,
            "holder 2 should scale day by pre-item a0=50 and skip holder-3 night slot: {got:?}"
        );
        app.world_mut()
            .get_mut::<crate::fight::Base>(hero)
            .unwrap()
            .0
            .id = 3;
        app.update();
        let got = app.world().resource::<Rates>().0;
        assert!(
            (got[0] - 0.75).abs() < 1e-6 && (got[1] - 0.6).abs() < 1e-6,
            "holder 3 should admit holder-3 night slot: {got:?}"
        );
    }

    #[test]
    fn colour_models_projects_ground_height_zero_for_airborne_models() {
        // docs/re/drawing.md, "The models' light" (`0x62FF60`, `0x41B3C0` -> `0x41B510`): world
        // light colour `g` is sampled at the object's ground `(x, z)` at height 0, so a grounded
        // model and an airborne model at the same `(x, z)` receive the exact same colour.
        use bevy::asset::AssetApp;
        use bevy::prelude::{AssetPlugin, MinimalPlugins, OrthographicProjection, UVec2};
        use bevy::render::storage::ShaderBuffer;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<ShaderBuffer>()
            .init_resource::<crate::models::Anchors>()
            .add_systems(Update, colour_models);

        let ground_pos = crate::iso::ground(10.5, 10.5);
        let view = GlobalTransform::from(
            Transform::from_translation(ground_pos - crate::iso::forward() * crate::iso::DISTANCE)
                .looking_at(ground_pos, Vec3::Y),
        );
        use bevy::camera::CameraProjection;
        let mut camera = Camera::default();
        let mut proj = OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: crate::iso::SCREEN_HEIGHT / crate::iso::PIXELS_PER_UNIT,
            },
            near: 0.0,
            far: crate::iso::DISTANCE * 2.0,
            ..OrthographicProjection::default_3d()
        };
        proj.update(1024.0, 768.0);
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1024, 768),
            scale_factor: 1.0,
        });
        camera.computed.clip_from_view = proj.get_clip_from_view();
        // Midnight with one light source right at screen centre (where `ground_pos` projects),
        // so shifting y up-screen moves off the light's centre and lowers `colour_at`.
        let mut night = Night {
            params: Vec4::new(0.0, 1.0, 0.0, 1.0),
            scale: Vec4::new(1024.0, 768.0, 0.0, 0.0),
            ..Night::default()
        };
        night.lights[0] = Vec4::new(0.5, 0.5, 200.0, 0.0);

        let (slot_ground, slot_air, slot_shifted) = {
            let mut anchors = app.world_mut().resource_mut::<crate::models::Anchors>();
            (anchors.claim(), anchors.claim(), anchors.claim())
        };
        app.world_mut().spawn((camera, view, night));
        app.world_mut().spawn((
            crate::models::Ordered::with_slot(slot_ground),
            GlobalTransform::from_translation(ground_pos),
        ));
        app.world_mut().spawn((
            crate::models::Ordered::with_slot(slot_air),
            GlobalTransform::from_translation(ground_pos + Vec3::Y * 120.0),
        ));
        app.world_mut().spawn((
            crate::models::Ordered::with_slot(slot_shifted),
            GlobalTransform::from_translation(crate::iso::ground(6.5, 6.5)),
        ));

        app.update();
        let anchors = app.world().resource::<crate::models::Anchors>();
        let c_ground = anchors.colour_of(slot_ground);
        let c_air = anchors.colour_of(slot_air);
        let c_shifted = anchors.colour_of(slot_shifted);
        assert_eq!(c_ground, c_air);
        assert_ne!(c_ground, c_shifted);
    }

    #[test]
    fn indoor_light_static_carries_building_part_and_shines_only_when_entered() {
        // docs/re/drawing.md, "Buildings: masks and layers"; docs/re/daynight.md, "The light"
        // (`0x62FF60`, `0x62E410`): a `LIGHT` static flagged `0x8` with `mask = 2` on a building
        // cell carries `buildings::Part`, stays hidden while the building is `OUTSIDE` (1), and
        // shines when the building is `INSIDE` (2).
        use opensacred_data::world::{Cell, SIDE};
        let mut types = LightTypes::default();
        types.0.insert(1000, 300.0);
        let mut cells = vec![
            Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            SIDE * SIDE
        ];
        // Building anchored at (4, 4); cell (5, 5) carries BUILDING_CELL flag 0x1 with offset (-1, -1).
        let idx = 5 * SIDE + 5;
        cells[idx].flags = crate::buildings::BUILDING_CELL;
        cells[idx].offsets = [-1, -1];
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: vec![StaticObject {
                kind: 1000,
                type_flags: LIGHT,
                cell: u16::try_from(idx).unwrap(),
                x: 0,
                y: 264,
                record: 0,
                flags: 0x8,
                mask: 2,
                sprite: 0,
                animation: None,
                miniature: None,
                shadow: None,
                floor: None,
                children: Vec::new(),
            }],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let found = sources(&sector, &types);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].part, Some(((4, 4), 2)));

        use bevy::asset::AssetApp;
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::prelude::AssetPlugin::default(),
            bevy::transform::TransformPlugin,
            bevy::camera::visibility::VisibilityPlugin,
        ))
        .init_asset::<bevy::prelude::Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .insert_resource(crate::terrain::Heights::built_house())
        .init_resource::<crate::buildings::Buildings>()
        .add_systems(Update, crate::buildings::enter);

        let source = found[0];
        let (building, mask) = source.part.unwrap();
        let light_entity = app
            .world_mut()
            .spawn((
                Transform::from_translation(source.at),
                Visibility::Hidden,
                Light(source.radius),
                crate::buildings::Part { building, mask },
            ))
            .id();
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(crate::iso::ground(1.5, 1.5)),
                crate::hero::Body::standing(),
            ))
            .id();

        app.update();
        let active = |app: &mut App| -> usize {
            let mut q = app
                .world_mut()
                .query::<(&GlobalTransform, &Light, Option<&InheritedVisibility>)>();
            shining(q.iter(app.world())).count()
        };
        assert_eq!(active(&mut app), 0, "hidden while building is OUTSIDE");

        // Hero enters floor 1 (building state becomes INSIDE = 2).
        let floor1 = app
            .world()
            .resource::<crate::terrain::Heights>()
            .on_floor((5, 5), 1)
            .expect("built_house has floor 1 at (5, 5)");
        app.world_mut().entity_mut(hero).insert((
            Transform::from_translation(crate::iso::ground(5.5, 5.5)),
            crate::hero::Body::standing_on(Some(floor1)),
        ));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(light_entity).copied(),
            Some(Visibility::Inherited)
        );
        assert_eq!(active(&mut app), 1, "shines once building is INSIDE");
    }

    /// Builds a 1024 × 768 orthographic test camera looking at `focus` on the ground.
    fn test_camera_at(focus: Vec3) -> (Camera, GlobalTransform, Projection) {
        use bevy::camera::CameraProjection;
        use bevy::prelude::{OrthographicProjection, UVec2};
        let view = GlobalTransform::from(
            Transform::from_translation(focus - crate::iso::forward() * crate::iso::DISTANCE)
                .looking_at(focus, Vec3::Y),
        );
        let mut camera = Camera::default();
        let mut proj = OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: crate::iso::SCREEN_HEIGHT / crate::iso::PIXELS_PER_UNIT,
            },
            near: 0.0,
            far: crate::iso::DISTANCE * 2.0,
            ..OrthographicProjection::default_3d()
        };
        proj.update(1024.0, 768.0);
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1024, 768),
            scale_factor: 1.0,
        });
        camera.computed.clip_from_view = proj.get_clip_from_view();
        (camera, view, Projection::Orthographic(proj))
    }

    #[test]
    fn sources_offsets_miniature_centres_and_skips_hidden_0x290_statics() {
        use opensacred_data::world::Miniature;
        let mut types = LightTypes::default();
        types.0.insert(1000, 300.0);
        types.0.insert(1053, 200.0);
        types.0.insert(778, 30.0);

        let iso_at = |px: f32, py: f32| {
            let (across, down) = (px / 48.0, py / 24.0);
            crate::iso::ground((across + down) / 2.0, (down - across) / 2.0)
        };
        let make = |kind, flags, x, y, miniature, children| StaticObject {
            cell: 0,
            kind,
            flags,
            x,
            y,
            record: 0,
            type_flags: LIGHT,
            mask: 0,
            sprite: 0,
            animation: None,
            miniature,
            shadow: None,
            floor: None,
            children,
        };
        let mini = |params| Some(Miniature { atlas: 0, params });

        // Base isometric position of cell (10, 4): x = 288, y = 336.
        let (bx, by) = (48 * (10 - 4), 24 * (10 + 4));
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: Vec::new(),
            statics: vec![
                // Non-miniature `SimpleLightSmall`: unshifted.
                make(1000, 0x0, bx, by, None, Vec::new()),
                // Building-masked visible `SimpleLightSmall` (`0x8`): kept, unshifted.
                make(1000, 0x8, bx + 48, by, None, Vec::new()),
                // Square animated miniature (`4 x 4` -> cell 64 x 64 -> +32, +32).
                make(1053, 0x60, bx, by, mini([4, 4, 0, 2, 16]), Vec::new()),
                // Asymmetric animated miniature (`4 x 2` -> cell 64 x 128 -> +32, +64).
                make(
                    1053,
                    0x860, // non-0x290 high bit `0x800` must remain visible
                    bx,
                    by,
                    mini([4, 2, 0, 2, 8]),
                    Vec::new(),
                ),
                // Odd-sized still miniature (size 33 -> half 16.5 -> trunc(x + 16.5)).
                make(1053, 0x20, bx, by, mini([0, 0, 33, 0, 0]), Vec::new()),
                // Zero-dimension animated miniature: safely falls back to unshifted.
                make(1053, 0x60, bx, by, mini([0, 4, 0, 2, 4]), Vec::new()),
                // Non-0x290 high bit `0x400`: kept.
                make(1000, 0x400, bx + 96, by, None, Vec::new()),
                // Hidden flags (`0x10`, `0x80`, `0x200`, `0x410`): skipped, while non-hidden
                // child under a `0x80` parent is still emitted.
                make(778, 0x10, bx, by, None, Vec::new()),
                make(
                    778,
                    0x80,
                    bx,
                    by,
                    None,
                    vec![make(1000, 0x0, bx + 144, by, None, Vec::new())],
                ),
                make(778, 0x200, bx, by, None, Vec::new()),
                make(778, 0x410, bx, by, None, Vec::new()),
            ],
            layers: Vec::new(),
            buildings: Vec::new(),
        };

        let found = sources(&sector, &types);
        let expected_positions = [
            iso_at(bx as f32, by as f32),
            iso_at((bx + 48) as f32, by as f32),
            iso_at((bx + 32) as f32, (by + 32) as f32),
            iso_at((bx + 32) as f32, (by + 64) as f32),
            iso_at((bx + 16) as f32, (by + 16) as f32),
            iso_at(bx as f32, by as f32),
            iso_at((bx + 96) as f32, by as f32),
            iso_at((bx + 144) as f32, by as f32),
        ];
        assert_eq!(found.len(), expected_positions.len(), "{found:?}");
        for (got, expected) in found.iter().zip(expected_positions) {
            assert!(
                (got.at - expected).length() < 1e-4,
                "got {:?}, expected {:?}",
                got.at,
                expected
            );
        }
    }

    #[test]
    fn follower_light_applies_item_effect_865_and_type_5_7_doubling() {
        use opensacred_rules::fight::{Bonus, ItemValues, LIGHT as LIGHT_BONUS, lit_radius};

        let focus = crate::iso::ground(10.5, 10.5);
        let (camera, view, proj) = test_camera_at(focus);
        let mut app = App::new();
        app.insert_resource(Clock::at(0, 0))
            .init_resource::<Dungeons>()
            .init_resource::<HeroLight>()
            .add_systems(Update, light);

        let cam_entity = app
            .world_mut()
            .spawn((camera.clone(), view, proj, Night::default()))
            .id();
        let hero_pos = focus;
        let hero = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                Transform::from_translation(hero_pos),
            ))
            .id();

        // Follower 1: creature id 2 carrying `LIGHT` 10 scaled by `a0` gated to holder 2
        // (`0x0200`, worn), with `Combat` `attributes[0] = 200` (+20 -> `lit_radius(300.0, 20.0)`).
        let mut held_item = ItemValues::default();
        held_item.bonuses[0] = Bonus {
            condition: 0,
            effect: LIGHT_BONUS,
            value: 50,
        };
        let mut worn_item = ItemValues::default();
        worn_item.bonuses[0] = Bonus {
            condition: 0x0200,
            effect: LIGHT_BONUS | 1 << 16,
            value: 10,
        };
        let mut base_holder2 = opensacred_rules::fight::Base {
            id: 2,
            ..Default::default()
        };
        base_holder2.attributes[0] = 200;
        let combat_200 = opensacred_rules::fight::combat(
            &base_holder2,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &opensacred_rules::fight::Rules::default(),
        );
        let f1_pos = crate::iso::ground(11.5, 10.5);
        app.world_mut().spawn((
            Transform::from_translation(f1_pos),
            crate::followers::Follower::of(hero),
            InheritedVisibility::VISIBLE,
            crate::npcs::Arms::for_test_valued(base_holder2, &[], &[(2000, 2, Some(worn_item))]),
            crate::fight::Combat(combat_200),
        ));

        // Follower 2: creature id 1 carrying unconditional held `LIGHT` 50 ->
        // `lit_radius(300.0, 50.0) == 449.0` (53-bit `0.01f`).
        let base_holder1 = opensacred_rules::fight::Base {
            id: 1,
            ..Default::default()
        };
        let f2_pos = crate::iso::ground(9.5, 10.5);
        app.world_mut().spawn((
            Transform::from_translation(f2_pos),
            crate::followers::Follower::of(hero),
            InheritedVisibility::VISIBLE,
            crate::npcs::Arms::for_test_valued(
                base_holder1,
                &[(1000, 5, None, Some(held_item))],
                &[],
            ),
            crate::fight::Combat(combat_200),
        ));

        // Follower 3 (type 5, Wood Elf) and Follower 4 (type 7, Vampiress night form): both
        // double midnight 300.0 to 600.0.
        let f3_pos = crate::iso::ground(10.5, 11.5);
        app.world_mut().spawn((
            Transform::from_translation(f3_pos),
            crate::followers::Follower::of(hero),
            InheritedVisibility::VISIBLE,
            crate::npcs::Arms::for_test(
                opensacred_rules::fight::Base {
                    id: 5,
                    ..Default::default()
                },
                &[],
                &[],
            ),
        ));
        let f4_pos = crate::iso::ground(10.5, 9.5);
        app.world_mut().spawn((
            Transform::from_translation(f4_pos),
            crate::followers::Follower::of(hero),
            InheritedVisibility::VISIBLE,
            crate::npcs::Arms::for_test(
                opensacred_rules::fight::Base {
                    id: opensacred_rules::arts::VAMPIRESS_BY_NIGHT,
                    ..Default::default()
                },
                &[],
                &[],
            ),
        ));

        // Follower 5: creature id 1 carrying only the holder-2-gated worn item -> ignored, stays
        // at midnight 300.0.
        let f5_pos = crate::iso::ground(11.5, 11.5);
        app.world_mut().spawn((
            Transform::from_translation(f5_pos),
            crate::followers::Follower::of(hero),
            InheritedVisibility::VISIBLE,
            crate::npcs::Arms::for_test_valued(base_holder1, &[], &[(2000, 2, Some(worn_item))]),
            crate::fight::Combat(combat_200),
        ));

        app.update();
        let night = app.world().get::<Night>(cam_entity).unwrap();
        assert_eq!(night.params.w, 6.0);
        let uv_of = |pos: Vec3| {
            let p = camera.world_to_viewport(&view, pos).unwrap();
            Vec2::new(p.x / 1024.0, p.y / 768.0)
        };
        let radius_at = |pos: Vec3| {
            let target = uv_of(pos);
            night.lights[..6]
                .iter()
                .find(|l| (Vec2::new(l.x, l.y) - target).length() < 1e-4)
                .map(|l| l.z)
                .unwrap_or_else(|| panic!("no light at {pos:?}"))
        };
        assert_eq!(radius_at(hero_pos), 300.0);
        assert_eq!(radius_at(f1_pos), lit_radius(300.0, 20.0));
        assert_eq!(radius_at(f2_pos), lit_radius(300.0, 50.0));
        assert_eq!(radius_at(f2_pos), 449.0);
        assert_eq!(radius_at(f3_pos), 600.0);
        assert_eq!(radius_at(f4_pos), 600.0);
        assert_eq!(radius_at(f5_pos), 300.0);
    }

    #[test]
    fn hero_and_follower_lights_project_at_ground_height_zero_and_skip_hidden_followers() {
        let focus = crate::iso::ground(10.5, 10.5);
        let (camera, view, proj) = test_camera_at(focus);
        let mut app = App::new();
        app.insert_resource(Clock::at(0, 0))
            .init_resource::<Dungeons>()
            .init_resource::<HeroLight>()
            .add_systems(Update, light);

        let cam_entity = app
            .world_mut()
            .spawn((camera.clone(), view, proj, Night::default()))
            .id();
        let hero_ground = focus;
        let hero_elevated = hero_ground + Vec3::Y * 120.0;
        let hero = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                Transform::from_translation(hero_elevated),
            ))
            .id();

        let vis_ground = crate::iso::ground(11.5, 10.5);
        let vis_elevated = vis_ground + Vec3::Y * 120.0;
        app.world_mut().spawn((
            Transform::from_translation(vis_elevated),
            crate::followers::Follower::of(hero),
            InheritedVisibility::VISIBLE,
        ));
        let hidden_ground = crate::iso::ground(9.5, 10.5);
        app.world_mut().spawn((
            Transform::from_translation(hidden_ground),
            crate::followers::Follower::of(hero),
            InheritedVisibility::HIDDEN,
        ));

        app.update();
        let night = app.world().get::<Night>(cam_entity).unwrap();
        assert_eq!(night.params.w, 2.0, "hidden follower must emit no light");
        let uv_of = |pos: Vec3| {
            let p = camera.world_to_viewport(&view, pos).unwrap();
            Vec2::new(p.x / 1024.0, p.y / 768.0)
        };
        let got: Vec<Vec2> = night.lights[..2]
            .iter()
            .map(|l| Vec2::new(l.x, l.y))
            .collect();
        for (ground_pos, elevated_pos) in [(hero_ground, hero_elevated), (vis_ground, vis_elevated)]
        {
            let expected = uv_of(ground_pos);
            let shifted = uv_of(elevated_pos);
            assert!(
                (expected - shifted).length() > 1e-2,
                "elevation must change viewport UV"
            );
            assert!(
                got.iter().any(|&uv| (uv - expected).length() < 1e-4),
                "light UV must match y=0 ground projection {expected:?}, got {got:?}"
            );
            assert!(
                got.iter().all(|&uv| (uv - shifted).length() > 1e-2),
                "light UV must not match elevated projection {shifted:?}"
            );
        }
    }
}
