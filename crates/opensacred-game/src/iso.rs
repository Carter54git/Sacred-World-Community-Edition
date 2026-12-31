//! The original's isometric view in 3D (docs/02 §5.3): a 2:1 dimetric orthographic camera over
//! the ground plane, so that a cell's diamond is 96 × 48 pixels at zoom 1 and the world keeps the
//! original's units (a sector is 3,434 units, docs/02 §5.1), the units of the models too.
//!
//! The ground is the XZ plane, Y up: global cell `(cx, cy)` (column, row) spans
//! `[cx, cx + 1] × [cy, cy + 1]` cells along X and Z. On screen, X runs right-down and Z
//! left-down, as `48 (cx − cy)`, `24 (cx + cy)` do in the original.

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4, FRAC_PI_6, SQRT_2};

use bevy::camera::ScalingMode;
#[cfg(not(feature = "webgl"))]
use bevy::core_pipeline::prepass::DepthPrepass as ModelDepths;
/// The prepass of the models' true depths, which the WebGL build, whose device cannot copy a depth
/// buffer, keeps in the normals' texture (`nearest.wesl`).
#[cfg(feature = "webgl")]
use bevy::core_pipeline::prepass::NormalPrepass as ModelDepths;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::pbr::MeshPipelineKey;
use bevy::prelude::*;
use opensacred_rules::arrows::{Frame, Point};
use opensacred_rules::minds::Spot;

/// How far over the ground every quad that an effect lays flat on it lies, a creature's health
/// ring and rank symbol too, in world units, so that the ground's own faces do not cut it where
/// the original draws it at the ground's height (docs/decisions/drawing.md, "Small fire's burnt
/// ground lifted").
pub const GROUND_LIFT: f32 = 0.5;
/// World units per cell side: 24·√5, the edge of a cell's diamond in screen pixels, as the
/// original places a creature at `(cell + 0.5) · 53.66563` (`CreateNPC`, `0x482E9D`; docs/02
/// §5.1). A sector's 3,434 in `sectors.keyx` is 64 cells truncated.
pub const CELL: f32 = 53.665_63;
/// Screen pixels per world unit at zoom 1: the cell's diagonal is a diamond 96 pixels wide.
pub const PIXELS_PER_UNIT: f32 = 96.0 / (CELL * SQRT_2);
/// The original's screen height: the camera shows as much of the world at any resolution.
pub const SCREEN_HEIGHT: f32 = 768.0;
/// World units per unit of the models (and of the creatures' speeds). The original projects its
/// models with `ortho(±267, ±200)` onto 1024 × 768 pixels, 1.92 pixels a unit (docs/05 §1),
/// while its ground has 1.26 pixels a world unit: so a model is 1.52 world units a unit. A hero
/// then stands about 120 pixels tall at zoom 1, as tall as the well and the bench beside the
/// citizens of the village suggest.
pub const MODEL_SCALE: f32 = 1024.0 / 534.0 / PIXELS_PER_UNIT;

/// Screen pixels at zoom 1 per unit of the models' height in the original, whose view looks
/// down at atan(1/2) (`0x6284E0`) under `ortho(±200)` on 768 pixels: the original raises a point
/// of height `z` by this many pixels, `768 / 400 · 2 / √5` (docs/re/drawing.md, "Depth").
pub const PIXELS_PER_MODEL_HEIGHT: f32 = 1.717_300_2;

/// How far behind the objects the ground lies along the line of sight: it changes nothing on
/// screen, but the ground never hides an object, as in the original, which draws the ground
/// first and the objects over it.
pub const GROUND_BEHIND: f32 = 5_000.0;

/// The camera's pitch below the horizon: sin 30° = 1/2 squeezes a square into a 2:1 diamond.
/// The models and the effects are seen at it too, where the original's view of them looks down
/// at atan(1/2): what lies flat in their frame shows √5/2 as deep on the screen and the models
/// 0.968 as high (docs/decisions/drawing.md, "Models and effects seen as the ground is").
const PITCH: f32 = FRAC_PI_6;
/// How far back the camera stands from what it looks at (also in `sprites.wesl`).
pub const DISTANCE: f32 = 20_000.0;

/// The point of the ground at the corner of global cell `(cx, cy)`, at height 0.
pub fn ground(cx: f32, cy: f32) -> Vec3 {
    Vec3::new(cx * CELL, 0.0, cy * CELL)
}

/// World units of a height given in screen pixels at zoom 1 (cell heights): a vertical unit
/// spans cos 30° units on screen.
pub fn height(pixels: f32) -> f32 {
    pixels / (PIXELS_PER_UNIT * PITCH.cos())
}

/// Screen pixels at zoom 1 by which a height of `height` world units raises a point, [`height`]'s
/// inverse.
pub fn pixels_of(height: f32) -> f32 {
    height * PIXELS_PER_UNIT * PITCH.cos()
}

/// The direction the camera looks in: toward −X −Z, down at 30°.
pub fn forward() -> Vec3 {
    let horizontal = PITCH.cos() * FRAC_1_SQRT_2;
    Vec3::new(-horizontal, -PITCH.sin(), -horizontal)
}

/// The point at height `height` that shows on screen where `point` does: along the line of
/// sight, `√(3/2)` units along X and along Z for a unit of height.
pub fn at_height(point: Vec3, height: f32) -> Vec3 {
    let sight = forward();
    point + sight * ((height - point.y) / sight.y)
}

/// The camera's orientation.
fn view() -> Transform {
    Transform::IDENTITY.looking_to(forward(), Vec3::Y)
}

/// Screen right in the world: toward +X −Z.
pub fn right() -> Vec3 {
    view().right().as_vec3()
}

/// Screen up in the world.
pub fn up() -> Vec3 {
    view().up().as_vec3()
}

/// The ground's axes of the effects' systems' frame (docs/re/effects.md, "Their flight"): its x
/// along the screen's horizontal, toward +X −Z, and its y down the screen, toward +X +Z (the
/// original's world (1, −1) and (1, 1)).
pub fn fx_axes() -> (Vec3, Vec3) {
    (
        Vec3::new(FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2),
        Vec3::new(FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2),
    )
}

/// The world's turn about the upright of a model turned by `a` in the effects' systems' frame
/// (`0x653790`, anticlockwise as seen from above): Bevy's turn by `a + π/4`, the frame's axes
/// ([`fx_axes`]) an eighth of a turn about the upright from the world's X and Z
/// (docs/re/effects.md, "The turns about the upright and the quads' sides").
pub fn model_turn(a: f32) -> Quat {
    Quat::from_rotation_y(a + FRAC_PI_4)
}

/// The foreshortening of the effects' frame's second axis on the ground, the camera's tilt
/// `2/√5`.
const FLIGHT_TILT: f32 = 0.894_427_2;

/// The world's vector on the ground of `[x, y]` in the effects' systems' frame, as their flight
/// takes a system's place to the ground (`0x5AA330` by `0x623AD0`; docs/re/effects.md, "Their
/// flight"): its x [`MODEL_SCALE`] world units along [`fx_axes`]' first, its y `2/√5` of that
/// along the second.
pub fn flight([x, y]: [f32; 2]) -> Vec3 {
    let (across, down) = fx_axes();
    (across * x + down * (y * FLIGHT_TILT)) * MODEL_SCALE
}

/// The effects' frame's `[x, y]` of the world's vector `world` on the ground, [`flight`]'s
/// inverse; its height left out.
pub fn in_flight(world: Vec3) -> [f32; 2] {
    let (across, down) = fx_axes();
    [
        world.dot(across) / MODEL_SCALE,
        world.dot(down) / (MODEL_SCALE * FLIGHT_TILT),
    ]
}

/// The world's vector of `[x, y, z]` in the effects' systems' frame in three dimensions, as their
/// flight takes a system's place to the world (`0x5AA330`): [`flight`]'s on the ground, its
/// height `z` of the models' units, [`MODEL_SCALE`] world units each.
pub fn flight_3d([x, y, z]: [f32; 3]) -> Vec3 {
    flight([x, y]) + Vec3::Y * (z * MODEL_SCALE)
}

/// The effects' frame's `[x, y, z]` of the world's vector `world`, [`flight_3d`]'s inverse.
pub fn in_flight_3d(world: Vec3) -> [f32; 3] {
    let [x, y] = in_flight(world);
    [x, y, world.y / MODEL_SCALE]
}

/// The effects' frame as the rules take it (`opensacred_rules::flight`; `0x5AA330` by
/// `0x623AD0`): a unit [`flight`]'s across the screen and down it, and [`MODEL_SCALE`] high.
pub fn fx_frame() -> Frame {
    let across = flight([1.0, 0.0]);
    let down = flight([0.0, 1.0]);
    Frame {
        across: Spot::new(across.x, across.z),
        down: Spot::new(down.x, down.z),
        up: MODEL_SCALE,
    }
}

/// The rules' point of the world's point `at`.
pub fn point(at: Vec3) -> Point {
    Point::new(spot(at.xz()), at.y)
}

/// The world's point of the rules' point `point`.
pub fn from_point(point: Point) -> Vec3 {
    Vec3::new(point.ground.x, point.height, point.ground.y)
}

/// The rules' point of the ground of the world's `ground` (its x and z).
pub fn spot(ground: Vec2) -> Spot {
    Spot::new(ground.x, ground.y)
}

/// The world's ground (its x and z) of the rules' point of the ground `spot`.
pub fn from_spot(spot: Spot) -> Vec2 {
    Vec2::new(spot.x, spot.y)
}

/// The world's projection at `zoom` (clamped to the original's range), the [`Untinted`]
/// camera's too.
fn projection(zoom: f32) -> Projection {
    Projection::Orthographic(OrthographicProjection {
        // Everything drawn lies within a few thousand units of the point looked at (the
        // ground 5,000 behind it): a narrow range keeps the depth buffer's steps small, a
        // thousandth of a unit, against which the sprites' shader orders sprites at one depth.
        near: 0.5 * DISTANCE,
        far: 1.5 * DISTANCE,
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: SCREEN_HEIGHT / PIXELS_PER_UNIT,
        },
        scale: zoom.clamp(*ZOOM.start(), *ZOOM.end()),
        ..OrthographicProjection::default_3d()
    })
}

/// The samples of a pixel of the world's cameras, which share a frame and so take the same: four,
/// Bevy's own.
#[cfg(not(target_arch = "wasm32"))]
fn samples() -> Msaa {
    Msaa::default()
}

/// The part of a pipeline's key by which the world's camera, with its prepass of the models, is
/// told from the untinted one.
pub const MODELS_PREPASS: MeshPipelineKey = if cfg!(feature = "webgl") {
    MeshPipelineKey::NORMAL_PREPASS
} else {
    MeshPipelineKey::DEPTH_PREPASS
};

/// The samples of a pixel of the world's cameras, which share a frame and so take the same: four
/// where the page asks for smooth edges, else one. The frame's four samples of every pass go
/// through the memory that an integrated card shares with the processor. One always in the WebGL
/// build, whose shaders cannot read a texture of several samples.
#[cfg(target_arch = "wasm32")]
fn samples() -> Msaa {
    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = sacredSmooth)]
        fn smooth() -> bool;
    }
    if !cfg!(feature = "webgl") && smooth() {
        Msaa::Sample4
    } else {
        Msaa::Off
    }
}

/// The camera that looks at `target` at `zoom` (clamped to the original's range).
pub fn camera(target: Vec3, zoom: f32) -> impl Bundle {
    (
        Camera3d {
            // The WebGL build draws the shadows' copy of the depth from it (`shadow_depth.wesl`).
            #[cfg(feature = "webgl")]
            depth_texture_usages: (bevy::render::render_resource::TextureUsages::RENDER_ATTACHMENT
                | bevy::render::render_resource::TextureUsages::TEXTURE_BINDING)
                .into(),
            ..default()
        },
        // The art's texels reach the screen as they are, as in the original, which has no
        // display transform: Bevy's default tone mapping dulled the bright tones (#28).
        Tonemapping::None,
        DebandDither::Disabled,
        // What is drawn blends with the frame's sRGB values as they are, as in the original.
        crate::srgb::Frame,
        samples(),
        crate::scale::Share::asked(),
        // The models' true depths, by which they are ordered among themselves (`models`).
        ModelDepths,
        projection(zoom),
        view_of(target),
        // No light of Bevy's, the effects' being in the materials (`fx_lights`): one cluster.
        bevy::light::cluster::ClusterConfig::Single,
    )
}

/// The render layer of what the night leaves untinted (#1191), which the [`Untinted`] camera
/// alone draws.
pub const UNTINTED: usize = 8;

/// The camera of what the night leaves untinted (#1191, docs/re/effects.md): a child of the
/// world's camera ([`camera`]) that draws the layer [`UNTINTED`] after it and its night's pass
/// (`daynight::Night`) into the same frame, against the world's depth, which the cameras of one
/// target share, so that a fire
/// keeps its colours by night and the fireflies add theirs to the darkened frame, as the original
/// draws its effects without the tint; it has the world camera's
/// projection, whose zoom `daynight` keeps it, and the interface, drawn by the last camera, lies
/// over both. Its effects are dimmed by the faded sprites before them, which the veil's camera
/// draws before the world (`veil`, #3851): while a sprite fades, a second one of it
/// (`veil::Behind`) draws before it what lies behind the veil, which the frame's copy is laid
/// back over by what the faded sprites let through (#4080).
#[derive(Component, Clone, Copy, Default)]
pub struct Untinted;

/// A camera of a picture of its own, not of the world, left out of the world's cameras' queries
/// ([`Eye`]) and of their zoom: the items' pictures' (`item_pictures`), the choice of the hero's
/// stage's (`choice`), the menus' water's (`ripples`), the interface's layers' (`ui_layers`) and
/// the shadows' mask's (`shadows`).
#[derive(Component, Clone, Copy, Default)]
pub struct Apart;

/// A query's filter of the cameras that draw the world, `F`, the [`Untinted`] one and those
/// [`Apart`] left out.
pub type Eye<F = With<Camera3d>> = (F, Without<Untinted>, Without<Apart>);

/// The order of the [`Untinted`] camera: after the world's, 0, and the one that draws what lies
/// behind the veil (`veil::Behind`), 1.
pub const UNTINTED_ORDER: isize = 2;

/// The [`Untinted`] camera, a child of the world's, at zoom 1.
pub fn untinted() -> impl Bundle {
    (
        Untinted,
        Camera3d {
            depth_load_op: bevy::camera::Camera3dDepthLoadOp::Load,
            ..default()
        },
        Camera {
            order: UNTINTED_ORDER,
            clear_color: bevy::camera::ClearColorConfig::None,
            // The last of the world's cameras, which share one frame: that frame holds the whole
            // picture by then, and is laid onto the window whole. Bevy lays a later camera's
            // frame by its alpha, which a lit blended pass lowers for the night's pass
            // (`models`' `lit_blended`), so that every effect drawn here where one lay kept
            // only that share of its light (#4226; docs/re/drawing.md, "The models' light").
            output_mode: bevy::camera::CameraOutputMode::Write {
                blend_state: Some(bevy::render::render_resource::BlendState::REPLACE),
                clear_color: bevy::camera::ClearColorConfig::None,
            },
            ..default()
        },
        samples(),
        crate::scale::Share::asked(),
        Tonemapping::None,
        DebandDither::Disabled,
        crate::srgb::Frame,
        projection(1.0),
        bevy::camera::visibility::RenderLayers::layer(UNTINTED),
        // No light of Bevy's: one cluster (#2662, research #2637: some 0.2 ms a frame at
        // 3,840 × 2,160).
        bevy::light::cluster::ClusterConfig::Single,
    )
}

/// The original's zoom range. Its zoom scales its projection, `ortho(±267·zoom, ±200·zoom, …)`
/// (docs/02 §5.3), as it scales the camera's here: 2 shows twice the world, the widest view, and
/// 0.5 half of it.
pub const ZOOM: std::ops::RangeInclusive<f32> = 0.5..=2.0;

/// Zooms with the mouse wheel within the original's range, by a tenth a notch: the wheel turned
/// forward brings the world closer, kept between the original's steps
/// (docs/decisions/interface.md, "Zoom kept between its steps").
pub fn zoom(
    scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mut projections: Query<&mut Projection, (With<Camera>, Without<Apart>)>,
) {
    if scroll.delta.y == 0.0 {
        return;
    }
    for mut projection in &mut projections {
        if let Projection::Orthographic(ortho) = &mut *projection {
            // The scale is the zoom.
            ortho.scale = (ortho.scale * 1.1_f32.powf(-scroll.delta.y.signum()))
                .clamp(*ZOOM.start(), *ZOOM.end());
        }
    }
}

/// The keypad's zoom (`cEngine_handleZoomInput`, `0x60DD20`, and `cEngine_receiveEvent`,
/// `0x618090`; docs/re/window.md): its `+` held without Shift brings the world closer and its `-`
/// takes it farther, by 1.5 a second of the game's time, which stands still in a pause; its `*`
/// returns the zoom to 1 unless Control is held or a covering modal blocks. Both ignore the
/// pointer's place over the HUD or windows, while an open console or active cinema blocks all
/// three. The original's zoom then settles on 0.5, 1 or 2, which the game's does not, as its
/// wheel's does not (docs/decisions/interface.md, "Zoom kept between its steps").
pub fn zoom_keys(
    keys: crate::controls::Keys,
    time: Res<Time<Virtual>>,
    (console, cinema): (
        Option<Res<crate::console::Console>>,
        Option<Res<crate::cinema::Look>>,
    ),
    modals: crate::inventory::Modals,
    mut projections: Query<&mut Projection, (With<Camera>, Without<Apart>)>,
) {
    if console.is_some_and(|console| console.is_open()) || !crate::cinema::free(cinema) {
        return;
    }
    let back = !keys.modifiers().control
        && !modals.blocks()
        && keys.just_pressed(crate::controls::Action::ZoomBack);
    let shift = keys.modifiers().shift;
    let step = if shift {
        0.0
    } else if keys.pressed(crate::controls::Action::ZoomIn) {
        -KEYS_ZOOM * time.delta_secs()
    } else if keys.pressed(crate::controls::Action::ZoomOut) {
        KEYS_ZOOM * time.delta_secs()
    } else {
        0.0
    };
    if !back && step == 0.0 {
        return;
    }
    for mut projection in &mut projections {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scale = if back {
                1.0
            } else {
                (ortho.scale + step).clamp(*ZOOM.start(), *ZOOM.end())
            };
        }
    }
}

/// Registers the camera's wheel and keypad zoom (`zoom`, `zoom_keys`) in `frame::Step::Zoom`.
pub struct IsoPlugin;

impl Plugin for IsoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (zoom.in_set(crate::frame::Control), zoom_keys)
                .in_set(crate::frame::Step::Zoom)
                .in_set(crate::frame::Unpaused),
        );
    }
}

/// The keypad's zoom a second (`0x60DD20`).
const KEYS_ZOOM: f32 = 1.5;

/// The camera's transform when it looks at `target`.
pub fn view_of(target: Vec3) -> Transform {
    Transform::from_translation(target - forward() * DISTANCE).looking_to(forward(), Vec3::Y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Projects a world point to screen pixels at zoom 1, x right and y down, relative to the
    /// projection of the origin.
    fn screen(point: Vec3) -> Vec2 {
        Vec2::new(point.dot(right()), -point.dot(up())) * PIXELS_PER_UNIT
    }

    #[test]
    fn the_untinted_camera_lays_its_frame_onto_the_window_whole() {
        let mut world = World::new();
        let camera = world.spawn(untinted()).id();
        let camera = world.get::<Camera>(camera).expect("a camera");
        assert_eq!(camera.order, UNTINTED_ORDER);
        let bevy::camera::CameraOutputMode::Write { blend_state, .. } = camera.output_mode else {
            panic!("it writes its frame");
        };
        assert_eq!(
            blend_state,
            Some(bevy::render::render_resource::BlendState::REPLACE)
        );
    }

    #[test]
    fn the_effects_frames_height_is_the_models() {
        let v = flight_3d([3.0, -2.0, 5.0]);
        assert!((v.with_y(0.0) - flight([3.0, -2.0])).length() < 1e-4);
        assert!((v.y - 5.0 * MODEL_SCALE).abs() < 1e-4);
        let back = in_flight_3d(v);
        assert!((Vec3::from(back) - Vec3::new(3.0, -2.0, 5.0)).length() < 1e-4);
    }

    #[test]
    fn a_heights_pixels_are_its_world_units_inverse() {
        assert!((pixels_of(height(120.0)) - 120.0).abs() < 1e-3);
        assert!((screen(Vec3::Y * 10.0).y + pixels_of(10.0)).abs() < 1e-3);
    }

    #[test]
    fn the_effects_frame_lies_along_the_screens_horizontal_and_toward_the_viewer() {
        let (across, down) = fx_axes();
        assert!((across - right().with_y(0.0).normalize()).length() < 1e-6);
        assert!((down - across.cross(Vec3::Y)).length() < 1e-6);
        // Down the screen, as a step toward the viewer on the ground shows.
        assert!(screen(down).y > 0.0 && screen(down).x.abs() < 1e-3);
    }

    #[test]
    fn a_cell_is_a_diamond_of_96_by_48_pixels() {
        let close = |a: Vec2, b: Vec2| (a - b).length() < 1e-3;
        // One cell along X: half a diamond right and down.
        assert!(close(screen(ground(1.0, 0.0)), Vec2::new(48.0, 24.0)));
        // One cell along Z: half a diamond left and down.
        assert!(close(screen(ground(0.0, 1.0)), Vec2::new(-48.0, 24.0)));
        // A height of 10 pixels lifts a point 10 pixels.
        assert!(close(
            screen(Vec3::new(0.0, height(10.0), 0.0)),
            Vec2::new(0.0, -10.0)
        ));
        // The original's unit of the models' height: 400 units over 768 pixels, seen at
        // atan(1/2) from above.
        let unit = 768.0 / 400.0 * 2.0 / 5.0_f32.sqrt();
        assert!((PIXELS_PER_MODEL_HEIGHT - unit).abs() < 1e-5);
        // The ground pushed back stays where it was on screen.
        assert!(close(screen(forward() * GROUND_BEHIND), Vec2::ZERO));
        // A point raised along the line of sight stays where it was on screen, √(3/2) units
        // along X and Z for a unit of height.
        let point = Vec3::new(1000.0, 30.0, 2000.0);
        let raised = at_height(point, 130.0);
        assert!(close(screen(raised), screen(point)));
        assert!((raised.y - 130.0).abs() < 1e-3);
        let along = 100.0 * 1.5_f32.sqrt();
        assert!((raised.xz() - point.xz() - Vec2::splat(along)).length() < 1e-2);
    }

    #[test]
    fn the_effects_fly_foreshortened_down_the_screen() {
        // A unit across: MODEL_SCALE along the screen's horizontal; one down: 2/√5 of that.
        let across = flight([1.0, 0.0]);
        let down = flight([0.0, 1.0]);
        assert!((across.length() - MODEL_SCALE).abs() < 1e-5);
        assert!((down.length() - MODEL_SCALE * 2.0 / 5.0_f32.sqrt()).abs() < 1e-5);
        assert!(screen(across).y.abs() < 1e-4 && screen(across).x > 0.0);
        assert!(screen(down).x.abs() < 1e-4 && screen(down).y > 0.0);
        let back = in_flight(flight([3.0, -7.0]) + Vec3::Y * 5.0);
        assert!((back[0] - 3.0).abs() < 1e-4 && (back[1] + 7.0).abs() < 1e-4);
    }

    #[test]
    fn zoom_2_shows_twice_the_world() {
        use bevy::camera::CameraProjection;

        let area = |zoom: f32| {
            let mut world = World::new();
            let camera = world.spawn(camera(Vec3::ZERO, zoom)).id();
            let Some(Projection::Orthographic(mut ortho)) =
                world.get::<Projection>(camera).cloned()
            else {
                panic!("the camera is not orthographic");
            };
            ortho.update(1024.0, 768.0);
            ortho.area.size()
        };
        assert_eq!(area(2.0), area(1.0) * 2.0);
        assert_eq!(area(0.5), area(1.0) / 2.0);
        // At zoom 1 the view is the original's screen, 768 pixels down.
        assert!((area(1.0).y * PIXELS_PER_UNIT - SCREEN_HEIGHT).abs() < 1e-2);
        // Beyond the original's range the zoom stops at its ends.
        assert_eq!(area(3.0), area(2.0));
    }

    #[test]
    fn the_rules_frame_and_points_are_the_effects_flights() {
        let frame = super::fx_frame();
        for v in [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [3.0, -2.0, 5.0],
        ] {
            let world = super::from_point(frame.world(v));
            assert!((world - super::flight_3d(v)).length() < 1e-4, "{world}");
            let back = frame.frame(super::point(world));
            assert!(
                back.iter().zip(v).all(|(a, b)| (a - b).abs() < 1e-4),
                "{back:?}"
            );
        }
        let ground = Vec2::new(3.0, -7.0);
        assert_eq!(super::from_spot(super::spot(ground)), ground);
        let at = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(super::from_point(super::point(at)), at);
    }

    #[test]
    fn a_models_turn_is_0x653790s_in_the_effects_frame() {
        // `0x653790` of `a` (docs/re/effects.md, "The turns about the upright and the quads'
        // sides"): `(x, y)` to `(x·cos a + y·sin a, −x·sin a + y·cos a)`, its `x` toward its `−y`,
        // the height kept; the frame's `x` along the screen's right, its `y` toward the viewer
        // (docs/re/drawing.md, "The models' turn"). A model's point `(x, y, z)` of that frame
        // lies at `(x, z, y)` in its glTF: the converter's `(x, y, z) → (x, z, −y)` of the file
        // (docs/02 §4.5) and the original's mirror of its `y` (docs/02 §4.1).
        let turned = |[x, y, z]: [f32; 3], a: f32| {
            let (sin, cos) = a.sin_cos();
            [x * cos + y * sin, -x * sin + y * cos, z]
        };
        let (across, down) = fx_axes();
        let world = |[x, y, z]: [f32; 3]| across * x + down * y + Vec3::Y * z;
        for a in [0.0, 0.3, FRAC_PI_4, 1.0, 2.5, -1.2] {
            for point in [
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                [3.0, -2.0, 5.0],
            ] {
                let [x, y, z] = point;
                let ours = model_turn(a) * Vec3::new(x, z, y);
                let theirs = world(turned(point, a));
                assert!(
                    (ours - theirs).length() < 1e-5,
                    "{a}, {point:?}: {ours} {theirs}"
                );
            }
        }
        // A small turn takes the frame's `x`, the screen's right, away from the viewer.
        let x = model_turn(0.1) * Vec3::X;
        assert!(x.dot(across) > 0.99 && x.dot(down) < -0.09, "{x}");
    }

    #[test]
    fn zoom_keys_ignore_held_clicks_and_respect_shift_console_cinema_control_and_modals() {
        use std::time::Duration;

        use crate::frame::{FramePlugin, HoldsControl};
        use crate::game::AppState;
        use crate::pause::PausePlugin;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            FramePlugin,
            PausePlugin,
            IsoPlugin,
        ))
        .insert_state(AppState::InGame)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(100),
        ))
        .hold_clicks(|| false);
        let cam = app.world_mut().spawn(camera(Vec3::ZERO, 1.0)).id();
        app.update();

        let scale = |app: &App| {
            let Some(Projection::Orthographic(ortho)) = app.world().get::<Projection>(cam) else {
                panic!("camera is not orthographic");
            };
            ortho.scale
        };

        // Holding NumpadAdd zooms in at -1.5/s even while clicks are held back over HUD/windows.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::NumpadAdd);
        app.update();
        assert!((scale(&app) - 0.85).abs() < 1e-4, "scale={}", scale(&app));

        // Shift blocks NumpadAdd.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.update();
        assert!((scale(&app) - 0.85).abs() < 1e-4);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::ShiftLeft);
            keys.release(KeyCode::NumpadAdd);
            keys.clear();
        }

        // Holding NumpadSubtract zooms out at +1.5/s (0.85 + 0.15 = 1.0, then +0.15 = 1.15).
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::NumpadSubtract);
        app.update();
        app.update();
        assert!((scale(&app) - 1.15).abs() < 1e-4, "scale={}", scale(&app));

        // Open console blocks +/- and *.
        let mut console = crate::console::Console::default();
        console.set_open(true);
        app.insert_resource(console);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::NumpadMultiply);
        app.update();
        assert!((scale(&app) - 1.15).abs() < 1e-4);
        app.world_mut().remove_resource::<crate::console::Console>();

        // Active cinema blocks +/- and *.
        app.insert_resource(crate::cinema::Look::for_test_shown());
        app.update();
        assert!((scale(&app) - 1.15).abs() < 1e-4);
        app.world_mut().remove_resource::<crate::cinema::Look>();
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::NumpadSubtract);
            keys.release(KeyCode::NumpadMultiply);
            keys.clear();
        }

        // Control+NumpadMultiply does not reset zoom.
        let key_event = |app: &mut App, key_code: KeyCode, state: bevy::input::ButtonState| {
            app.world_mut()
                .write_message(bevy::input::keyboard::KeyboardInput {
                    key_code,
                    logical_key: bevy::input::keyboard::Key::Unidentified(
                        bevy::input::keyboard::NativeKey::Unidentified,
                    ),
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
        };
        key_event(
            &mut app,
            KeyCode::ControlLeft,
            bevy::input::ButtonState::Pressed,
        );
        key_event(
            &mut app,
            KeyCode::NumpadMultiply,
            bevy::input::ButtonState::Pressed,
        );
        app.update();
        assert!((scale(&app) - 1.15).abs() < 1e-4);
        key_event(
            &mut app,
            KeyCode::ControlLeft,
            bevy::input::ButtonState::Released,
        );
        key_event(
            &mut app,
            KeyCode::NumpadMultiply,
            bevy::input::ButtonState::Released,
        );
        app.update();

        // Covering modal blocks NumpadMultiply.
        app.insert_resource(crate::portals::Menu(Some(
            opensacred_rules::portals::Mode::Ancaria,
        )));
        key_event(
            &mut app,
            KeyCode::NumpadMultiply,
            bevy::input::ButtonState::Pressed,
        );
        app.update();
        assert!((scale(&app) - 1.15).abs() < 1e-4);
        app.world_mut().remove_resource::<crate::portals::Menu>();
        key_event(
            &mut app,
            KeyCode::NumpadMultiply,
            bevy::input::ButtonState::Released,
        );
        app.update();

        // Plain NumpadMultiply resets zoom to 1.0 even while clicks are held back.
        key_event(
            &mut app,
            KeyCode::NumpadMultiply,
            bevy::input::ButtonState::Pressed,
        );
        app.update();
        assert!((scale(&app) - 1.0).abs() < 1e-4);
    }
}
