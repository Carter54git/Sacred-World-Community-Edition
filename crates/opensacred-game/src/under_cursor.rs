//! What lies under the cursor (docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)"):
//! at each frame every object that the last frame drew, shown and in view, leaves its rectangle on
//! the screen, in the original's pixels ([`View`]): a living creature its type's box about its
//! feet (`opensacred_rules::pick::creature_rect`), a ridden horse's halved; dryad ghosts' dummies
//! (`dryad_ghosts::Dummy`); the dead, the containers, the doors and the specials their models'
//! bounds (`vertices::ModelPoints::bounds_points`), a container whose model is not drawn yet a
//! chest's; active stargates (`stargates::Gate`) their scaled `100 × 200` box; an item the least
//! square about its point; and a scripts' event of a box its box. Of them
//! `opensacred_rules::pick::choose` takes one ([`UnderCursor`]): of the first class that holds the
//! cursor, the hostile creatures, then the items, the specials and the events, then the rest, or
//! the items, specials and events first while Alt is held, the one whose middle lies nearest the
//! cursor, none where it lies 100 pixels away; with none taken and Alt held, the last label under
//! the cursor (`labels::Shown`, `0x6270A0`). The modules that take a click or show a look on the
//! world read it: the hero's attacks, its arts, its talks, its pick-ups, the doors, the
//! containers, the horses, the signposts, the stargates, the events and the cursor's look.

use bevy::prelude::*;
use opensacred_rules::pick::{self, Class, Rect};

use crate::game::AppState;

/// The object under the cursor that the pick took in this frame, if any.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnderCursor(pub Option<Entity>);

/// The screen pick rectangle of [`UnderCursor`] in [`View`] pixels (`0x626C50`), or `None` when
/// nothing is picked or the pick came from an Alt label (`0x6270A0`; docs/re/cursor.md,
/// "The horses' looks").
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct UnderCursorRect(pub Option<Rect>);

/// How far beyond the screen an object's rectangle still goes into the list (the push's margin,
/// `0x62FAD5`).
pub(crate) const BEYOND: f32 = 200.0;
/// The bounds of a model that the original takes for wrong and replaces by a box of 10 about its
/// point (`0x44D19x`): wider than 1,500 across, or both its ends of an axis on the ground farther
/// than 400 from the point to one side.
const WIDEST: f32 = 1500.0;
const FARTHEST: f32 = 400.0;
const FALLBACK: f32 = 10.0;
/// A container's box about its point on the screen at the zoom 1, which the original takes of its
/// model's bounds (`+0xD8` to `+0xEC`): half its width and its height above its point
/// (**estimate**, measured 2026-11-02 beside the original at the Seraphim's start's chest), until
/// its model is drawn.
const CONTAINER_BOX: Vec2 = Vec2::new(35.0, 57.0);
/// An active stargate's pick box about its base on the screen at zoom 1 (`0x5B6680`: `x ± 50`,
/// `y - 200..y`; docs/re/cursor.md, "The stargates").
const STARGATE_BOX: Vec2 = Vec2::new(50.0, 200.0);

/// The world box of a model of the points `points` about its place `at` (`0x44CF20`, the bounds
/// that its draw grows from its meshes' vertices, `vertices::ModelPoints::bounds_points`): their
/// least and most, unless the original takes them for wrong ([`WIDEST`], [`FARTHEST`]); none
/// for a model of no points, not drawn yet.
pub(crate) fn model_box(points: &[Vec3], at: Vec3) -> Option<(Vec3, Vec3)> {
    let first = *points.first()?;
    let (low, high) = points
        .iter()
        .fold((first, first), |(low, high), &p| (low.min(p), high.max(p)));
    let off = |low: f32, high: f32, at: f32| low - at > FARTHEST || at - high > FARTHEST;
    if high.x - low.x > WIDEST || off(low.x, high.x, at.x) || off(low.z, high.z, at.z) {
        return Some((at - Vec3::splat(FALLBACK), at + Vec3::splat(FALLBACK)));
    }
    Some((low, high))
}

/// The screen as the rectangles take it: the eye's camera and its place, the world's scale on it
/// (2 shows twice the world, `iso::zoom`), the interface's scale of the original's pixels, and the
/// viewport's size.
pub(crate) struct View<'a> {
    camera: &'a Camera,
    eye: &'a GlobalTransform,
    zoom: f32,
    scale: f32,
    size: Vec2,
}

impl<'a> View<'a> {
    /// The view of the eye `camera` at `eye` of the projection `projection`, the interface's scale
    /// `scale`.
    pub(crate) fn new(
        (camera, eye, projection): (&'a Camera, &'a GlobalTransform, &Projection),
        scale: f32,
    ) -> Self {
        let zoom = match projection {
            Projection::Orthographic(ortho) => ortho.scale.max(0.01),
            _ => 1.0,
        };
        Self {
            camera,
            eye,
            zoom,
            scale: scale.max(0.01),
            size: camera.logical_viewport_size().unwrap_or(Vec2::ZERO),
        }
    }

    /// The window's logical point `at` in the original's pixels.
    pub(crate) fn pixels(&self, at: Vec2) -> Vec2 {
        at / self.scale
    }

    /// The place of the world's `at` on the screen in the original's pixels, none beyond the
    /// screen by more than [`BEYOND`].
    pub(crate) fn point(&self, at: Vec3) -> Option<Vec2> {
        let point = self.camera.world_to_viewport(self.eye, at).ok()?;
        let near = point.cmpge(Vec2::splat(-BEYOND)).all() && point.cmplt(self.size + BEYOND).all();
        near.then(|| point / self.scale)
    }

    /// A living creature's rectangle, of the type `kind` standing at `at`, a ridden horse's where
    /// `ridden` (`opensacred_rules::pick::creature_rect`).
    pub(crate) fn creature(&self, at: Vec3, kind: u32, ridden: bool) -> Option<Rect> {
        let feet = self.point(at)?;
        Some(pick::creature_rect(
            feet.to_array(),
            kind,
            self.zoom,
            ridden,
        ))
    }

    /// An item's rectangle: the least square about its point.
    pub(crate) fn item(&self, at: Vec3) -> Option<Rect> {
        let point = self.point(at)?.to_array();
        Some(Rect::between(point, point).held())
    }

    /// A model's rectangle, of the bounds of the points `points` about its place `at`: the
    /// screen's box of its bounds' eight corners (`0x44CF20`, `0x623B60`), its sides held at the
    /// least; none for a model not drawn yet.
    #[cfg(test)]
    pub(crate) fn model(&self, points: &[Vec3], at: Vec3) -> Option<Rect> {
        self.point(at)?;
        self.project_box(points, at)
    }

    /// A model's rectangle, computing `points` only when `at` lies within the screen and its
    /// [`BEYOND`] margin so off-screen models skip CPU vertex skinning (#6112).
    pub(crate) fn model_with(&self, at: Vec3, points: impl FnOnce() -> Vec<Vec3>) -> Option<Rect> {
        self.point(at)?;
        self.project_box(&points(), at)
    }

    /// Projects the world AABB of `points` about `at` onto the screen's rectangle.
    fn project_box(&self, points: &[Vec3], at: Vec3) -> Option<Rect> {
        let (low, high) = model_box(points, at)?;
        let corners = (0..8).filter_map(|k: u8| {
            let pick = |bit: u8, low: f32, high: f32| if k & bit == 0 { low } else { high };
            let corner = Vec3::new(
                pick(1, low.x, high.x),
                pick(2, low.y, high.y),
                pick(4, low.z, high.z),
            );
            self.camera.world_to_viewport(self.eye, corner).ok()
        });
        let (min, max) = corners.fold(
            (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
            |(min, max), p| (min.min(p), max.max(p)),
        );
        (min.x <= max.x).then(|| {
            Rect::between((min / self.scale).to_array(), (max / self.scale).to_array()).held()
        })
    }

    /// A container's rectangle before its model is drawn: a chest's about its point.
    pub(crate) fn chest(&self, at: Vec3) -> Option<Rect> {
        let point = self.point(at)?;
        let low = point - CONTAINER_BOX / self.zoom;
        let high = point + Vec2::new(CONTAINER_BOX.x, 0.0) / self.zoom;
        Some(Rect::between(low.to_array(), high.to_array()).held())
    }

    /// An active stargate's screen pick rectangle projected at terrain height `at` and scaled by
    /// `1 / zoom` (`0x5B6680`; docs/re/cursor.md, "The stargates"; docs/decisions/interface.md,
    /// "Clicking an active stargate walks to its portal cell").
    pub(crate) fn stargate(&self, at: Vec3) -> Option<Rect> {
        let point = self.point(at)?;
        let low = point - STARGATE_BOX / self.zoom;
        let high = point + Vec2::new(STARGATE_BOX.x, 0.0) / self.zoom;
        Some(Rect::between(low.to_array(), high.to_array()).held())
    }

    /// A scripts' event's rectangle, its box `boxed` about its cell's point `at`, at the zoom
    /// 1 in pixels (`0x62CF20`): emits a pick box only when `x0 != 0 || x1 != 0` (`0x62CF8D`),
    /// whereas any non-zero corner still marks the event boxed for walk-stop and unboxed cell
    /// searches (`0x4A6560`).
    pub(crate) fn event(&self, at: Vec3, boxed: [i16; 4]) -> Option<Rect> {
        if boxed[0] == 0 && boxed[2] == 0 {
            return None;
        }
        let point = self.point(at)?;
        Some(crate::stashes::box_rect(point, boxed, self.zoom))
    }
}

/// Whether an object is shown: not hidden, as a floor that its building does not show hides its
/// objects (`buildings`).
fn shown(visibility: Option<&InheritedVisibility>) -> bool {
    visibility.is_none_or(|visibility| visibility.get())
}

/// An object's place and whether it is shown.
type Place = (
    Entity,
    &'static GlobalTransform,
    Option<&'static InheritedVisibility>,
);

/// The creatures as the pick takes them: their place, their mind, their health, whether they
/// die and whether they carry a rider.
type Creatures<'w, 's> = Query<
    'w,
    's,
    (
        Place,
        &'static crate::ai::Mind,
        &'static crate::fight::Health,
        Has<crate::npcs::Dies>,
        Has<crate::riding::Ridden>,
        Has<crate::dryad_ghosts::Dummy>,
        Option<&'static crate::riding::Seat>,
    ),
    Without<crate::hero::Body>,
>;

/// The other objects drawn: the hero, the items lying, the containers, the doors, the active
/// stargates, the dead lying, the specials and the scripts' events.
type Objects<'w, 's> = (
    Query<'w, 's, (Place, Option<&'static crate::riding::Seat>), With<crate::hero::Body>>,
    Query<'w, 's, Place, With<crate::drops::Lying>>,
    Query<'w, 's, Place, With<crate::containers::Container>>,
    Query<'w, 's, Place, With<crate::npcs::Door>>,
    Query<'w, 's, Place, With<crate::stargates::Gate>>,
    Query<'w, 's, (Place, &'static crate::npcs::Corpse), Without<crate::ai::Mind>>,
    Query<'w, 's, Place, (With<crate::npcs::Special>, Without<crate::drops::Lying>)>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static GlobalTransform,
            &'static crate::stashes::Stash,
        ),
    >,
);

/// Takes the object under the cursor ([`UnderCursor`]) from the rectangles of the objects in view.
fn choose(
    (mut picked, mut picked_rect): (ResMut<UnderCursor>, Option<ResMut<UnderCursorRect>>),
    held: Option<Res<crate::frame::HeldBack>>,
    (pointer, keys, ui_scale, labels): (
        Res<crate::hud::Pointer>,
        crate::controls::Keys,
        Res<UiScale>,
        Res<crate::labels::Shown>,
    ),
    camera: Single<(&Camera, &GlobalTransform, &Projection), crate::iso::Eye<With<Camera>>>,
    (points, meshes, arts): (
        crate::vertices::ModelPoints,
        Res<Assets<Mesh>>,
        Option<Res<crate::arts::HeroArts>>,
    ),
    creatures: Creatures,
    (heroes, items, containers, doors, gates, corpses, specials, events): Objects,
) {
    let Some(cursor) = pointer.0 else {
        picked.set_if_neq(UnderCursor(None));
        if let Some(ref mut rect) = picked_rect {
            rect.set_if_neq(UnderCursorRect(None));
        }
        return;
    };
    if held.as_deref().is_some_and(crate::frame::HeldBack::held) {
        picked.set_if_neq(UnderCursor(None));
        if let Some(ref mut rect) = picked_rect {
            rect.set_if_neq(UnderCursorRect(None));
        }
        return;
    }
    let view = View::new(*camera, ui_scale.0);
    let model =
        |entity: Entity, at: Vec3| view.model_with(at, || points.bounds_points(entity, &meshes));
    let mut drawn: Vec<(Entity, Class, Rect)> = Vec::new();
    for ((entity, at, visibility), mind, health, dies, ridden, dummy, seat) in &creatures {
        // A mounted rider has no pick box of its own: only its halved horse is picked (`0x44CF20`,
        // `0x44D3FF`; docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)").
        if seat.is_some_and(|seat| seat.ridden().is_some()) {
            continue;
        }
        let alive = !dies && health.current > 0;
        // A dryad ghost's dummy draws nothing and is picked while it lives (`0x44CF20`).
        if !shown(visibility) && !(dummy && alive) {
            continue;
        }
        let at = at.translation();
        let class = if alive && mind.hostile() {
            Class::Foe
        } else {
            Class::Other
        };
        // A dying creature's box of its model as it falls (`+0xB0` bit 2, `0x44D08A`).
        let rect = if alive {
            view.creature(at, mind.creature, ridden)
        } else {
            model(entity, at).or_else(|| view.creature(at, mind.creature, false))
        };
        drawn.extend(rect.map(|rect| (entity, class, rect)));
    }
    let class = arts.as_deref().map_or(1, |arts| arts.kind);
    for ((entity, at, _), _) in heroes.iter().filter(|&((.., visibility), seat)| {
        shown(visibility) && seat.is_none_or(|seat| seat.ridden().is_none())
    }) {
        drawn.extend(
            view.creature(at.translation(), class, false)
                .map(|rect| (entity, Class::Other, rect)),
        );
    }
    for (entity, at, _) in items.iter().filter(|&(.., visibility)| shown(visibility)) {
        drawn.extend(
            view.item(at.translation())
                .map(|rect| (entity, Class::Item, rect)),
        );
    }
    for (entity, at, _) in containers
        .iter()
        .filter(|&(.., visibility)| shown(visibility))
    {
        let at = at.translation();
        let rect = model(entity, at).or_else(|| view.chest(at));
        drawn.extend(rect.map(|rect| (entity, Class::Other, rect)));
    }
    for (entity, at, _) in doors.iter().filter(|&(.., visibility)| shown(visibility)) {
        drawn.extend(model(entity, at.translation()).map(|rect| (entity, Class::Other, rect)));
    }
    // Specials (`cSpecial3D`, category 15) inherit `cItemBase::0x5C70C0` (`query(1) == 2`), so
    // they pick in `Class::Item` alongside ground items (`0x626C50`; docs/re/cursor.md,
    // "The chooser's tests, in order (`0x611E70`)").
    for (entity, at, _) in specials
        .iter()
        .filter(|&(.., visibility)| shown(visibility))
    {
        drawn.extend(model(entity, at.translation()).map(|rect| (entity, Class::Item, rect)));
    }
    // Active stargates (`802`, `1180`; `0x5B6680`) sit in `Class::Other` below foes and items
    // (docs/decisions/interface.md, "Clicking an active stargate walks to its portal cell").
    for (entity, at, _) in gates.iter().filter(|&(.., visibility)| shown(visibility)) {
        drawn.extend(
            view.stargate(at.translation())
                .map(|rect| (entity, Class::Other, rect)),
        );
    }
    for ((entity, at, visibility), corpse) in &corpses {
        if !shown(visibility) {
            continue;
        }
        let at = at.translation();
        let rect = model(entity, at).or_else(|| view.creature(at, corpse.creature, false));
        drawn.extend(rect.map(|rect| (entity, Class::Other, rect)));
    }
    // An event on a floor lays no box (`0x62CF4C`, the floor 0's lookup).
    for (entity, at, stash) in events.iter().filter(|(.., stash)| stash.floor == 0) {
        let rect = stash
            .boxed
            .and_then(|boxed| view.event(at.translation(), boxed));
        drawn.extend(rect.map(|rect| (entity, Class::Item, rect)));
    }
    let alt = crate::labels::held(&keys);
    let mut under = pick::choose(&drawn, view.pixels(cursor).to_array(), alt);
    let rect = under.and_then(|entity| {
        drawn
            .iter()
            .find(|&&(e, ..)| e == entity)
            .map(|&(_, _, rect)| rect)
    });
    if under.is_none() && alt {
        under = labels.last_under(cursor);
    }
    picked.set_if_neq(UnderCursor(under));
    if let Some(ref mut picked_rect) = picked_rect {
        picked_rect.set_if_neq(UnderCursorRect(rect));
    }
}

/// Clears the pick outside a game.
fn clear(mut picked: ResMut<UnderCursor>, picked_rect: Option<ResMut<UnderCursorRect>>) {
    picked.set_if_neq(UnderCursor(None));
    if let Some(mut picked_rect) = picked_rect {
        picked_rect.set_if_neq(UnderCursorRect(None));
    }
}

/// The step of `PreUpdate` that takes the pick, after the pointer's place and the frame's hold
/// (`frame::Hold`), on the places that the last frame drew.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Picking;

/// Takes the object under the cursor at each frame of a game.
pub struct UnderCursorPlugin;

impl Plugin for UnderCursorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UnderCursor>()
            .init_resource::<UnderCursorRect>()
            .configure_sets(PreUpdate, Picking.after(crate::frame::Hold))
            .add_systems(
                PreUpdate,
                (
                    choose.run_if(in_state(AppState::InGame)),
                    clear.run_if(not(in_state(AppState::InGame))),
                )
                    .in_set(Picking),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_models_box_is_its_points_bounds_unless_they_lie_wrong() {
        let at = Vec3::new(1000.0, 0.0, 2000.0);
        let points = [
            Vec3::new(990.0, 0.0, 1980.0),
            Vec3::new(1030.0, 90.0, 2010.0),
        ];
        assert_eq!(
            model_box(&points, at),
            Some((
                Vec3::new(990.0, 0.0, 1980.0),
                Vec3::new(1030.0, 90.0, 2010.0)
            ))
        );
        // Both ends 400 off to one side: a box of 10 about the point.
        let off = [
            Vec3::new(1401.0, 0.0, 2000.0),
            Vec3::new(1500.0, 50.0, 2000.0),
        ];
        assert_eq!(
            model_box(&off, at),
            Some((at - Vec3::splat(10.0), at + Vec3::splat(10.0)))
        );
        assert_eq!(model_box(&[], at), None);
    }

    #[test]
    fn model_with_skips_closure_for_off_screen_points() {
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        let projection = Projection::Orthographic(OrthographicProjection::default_3d());
        camera.computed.clip_from_view = projection.get_clip_from_view();
        let eye = GlobalTransform::from(
            Transform::from_xyz(0.0, 0.0, 100.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        let view = View::new((&camera, &eye, &projection), 1.0);

        let mut called = false;
        let off_screen = Vec3::new(10_000.0, 0.0, 0.0);
        assert_eq!(
            view.model_with(off_screen, || {
                called = true;
                vec![off_screen]
            }),
            None
        );
        assert!(!called, "off-screen entity must not evaluate bounds_points");

        let on_screen = Vec3::ZERO;
        let rect = view.model_with(on_screen, || {
            called = true;
            vec![Vec3::new(-10.0, 0.0, 0.0), Vec3::new(10.0, 20.0, 0.0)]
        });
        assert!(called, "on-screen entity must evaluate bounds_points");
        assert_eq!(
            rect,
            view.model(
                &[Vec3::new(-10.0, 0.0, 0.0), Vec3::new(10.0, 20.0, 0.0)],
                on_screen
            )
        );
    }

    #[test]
    fn event_emits_pick_box_only_when_x0_or_x1_is_nonzero() {
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        let projection = Projection::Orthographic(OrthographicProjection::default_3d());
        camera.computed.clip_from_view = projection.get_clip_from_view();
        let eye = GlobalTransform::from(
            Transform::from_xyz(0.0, 0.0, 100.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        let view = View::new((&camera, &eye, &projection), 1.0);

        // `y0`/`y1`-only non-zero still marks the event boxed (`0x4A6560`), while `0x62CF8D`
        // skips emitting a screen pick box when both `x0` and `x1` are zero.
        assert_eq!(view.event(Vec3::ZERO, [0, -10, 0, 20]), None);
        assert_eq!(view.event(Vec3::ZERO, [0, 0, 0, 20]), None);
        assert!(view.event(Vec3::ZERO, [-10, 0, 0, 0]).is_some());
        assert!(view.event(Vec3::ZERO, [0, 0, 10, 0]).is_some());
    }

    #[test]
    fn mounted_riders_emit_no_pick_box_beside_their_halved_horses() {
        use bevy::camera::CameraProjection as _;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<UnderCursor>()
            .init_resource::<UnderCursorRect>()
            .init_resource::<crate::hud::Pointer>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<UiScale>()
            .init_resource::<crate::labels::Shown>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
            .add_systems(Update, choose);

        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(1024.0, 768.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1024, 768),
            scale_factor: 1.0,
        });
        let eye = GlobalTransform::from(
            Transform::from_xyz(0.0, 0.0, 500.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        world.spawn((
            camera.clone(),
            eye,
            Projection::Orthographic(projection.clone()),
        ));

        let view = View::new((&camera, &eye, &Projection::Orthographic(projection)), 1.0);
        let horse_rect = view.creature(Vec3::ZERO, 551, true).expect("horse rect");
        let hero_rect = view.creature(Vec3::ZERO, 1, false).expect("hero rect");
        assert!(hero_rect.at[1] < horse_rect.at[1]);

        let horse = world
            .spawn((
                GlobalTransform::default(),
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4)),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let hero = world
            .spawn((
                GlobalTransform::default(),
                crate::hero::Body::standing(),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [70.0, 180.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world
            .entity_mut(horse)
            .insert(crate::riding::Ridden::by(hero, None));

        // Inside the halved horse box picks the horse, not the hero.
        let inside_horse = Vec2::new(
            horse_rect.at[0] + horse_rect.size[0] * 0.5,
            horse_rect.at[1] + 2.0,
        );
        app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(inside_horse);
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, Some(horse));

        // Above the halved horse box (still inside the unhalved rider box) picks nothing.
        let above_horse = Vec2::new(
            hero_rect.at[0] + hero_rect.size[0] * 0.5,
            hero_rect.at[1] + 1.0,
        );
        app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(above_horse);
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, None);

        // Repeat with a mounted hostile NPC rider and its ridden horse.
        let world = app.world_mut();
        world.entity_mut(hero).despawn();
        world.entity_mut(horse).despawn();
        let foe_horse = world
            .spawn((
                GlobalTransform::default(),
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (56, 4)),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let mut foe_mind =
            crate::ai::Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
        foe_mind.provoked = true;
        let rider = world
            .spawn((
                GlobalTransform::default(),
                foe_mind,
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                crate::riding::Seat::Riding {
                    horse: foe_horse,
                    speeds: [70.0, 180.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world
            .entity_mut(foe_horse)
            .insert(crate::riding::Ridden::by(rider, None));

        let foe_horse_rect = view.creature(Vec3::ZERO, 56, true).expect("foe horse rect");
        let rider_rect = view.creature(Vec3::ZERO, 279, false).expect("rider rect");
        assert!(rider_rect.at[1] < foe_horse_rect.at[1]);

        app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::new(
            foe_horse_rect.at[0] + foe_horse_rect.size[0] * 0.5,
            foe_horse_rect.at[1] + 2.0,
        ));
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, Some(foe_horse));

        app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::new(
            rider_rect.at[0] + rider_rect.size[0] * 0.5,
            rider_rect.at[1] + 1.0,
        ));
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, None);
    }

    #[test]
    fn special_picks_in_item_class_over_peaceful_creature_and_under_foe_unless_alt() {
        use bevy::camera::CameraProjection as _;
        use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<UnderCursor>()
            .init_resource::<UnderCursorRect>()
            .init_resource::<crate::hud::Pointer>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<UiScale>()
            .init_resource::<crate::labels::Shown>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
            .add_systems(Update, choose);

        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default());
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            VertexAttributeValues::Float32x3(vec![[-20.0, 0.0, -20.0], [20.0, 80.0, 20.0]]),
        );
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(mesh);

        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(1024.0, 768.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1024, 768),
            scale_factor: 1.0,
        });
        let eye = GlobalTransform::from(
            Transform::from_xyz(0.0, 0.0, 500.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        world.spawn((camera, eye, Projection::Orthographic(projection)));

        let sign = world
            .spawn((
                GlobalTransform::default(),
                Mesh3d(mesh),
                crate::npcs::Special {
                    kind: 4998,
                    take: Some("Kopfgeldquest".into()),
                },
            ))
            .id();
        let peaceful = world
            .spawn((
                GlobalTransform::default(),
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (323, 0)),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        // `Class::Item` (signpost, `query(1) == 2`) wins over `Class::Other` (peaceful NPC).
        app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::new(512.0, 384.0));
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, Some(sign));

        // Against a hostile creature (`Class::Foe`), the foe wins without Alt and the signpost
        // wins when Alt is held (`0x95F934`, `0x95F944`).
        app.world_mut().entity_mut(peaceful).despawn();
        let mut foe_mind =
            crate::ai::Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 0));
        foe_mind.provoked = true;
        let foe = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                foe_mind,
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, Some(foe));

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::AltLeft);
        app.update();
        assert_eq!(app.world().resource::<UnderCursor>().0, Some(sign));
    }
}
