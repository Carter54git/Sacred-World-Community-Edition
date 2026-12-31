//! The points that the trees and the walls fade about (#2942; docs/re/drawing.md, "The trees about
//! the heroes"): as `0x62FF60` passes the creatures in its lists it adds a point for the local
//! hero, the horse it rides, its followers, a creature hostile to it with a ranged weapon in hand
//! while the hero lives, and any creature that fights, each the middle of its rectangle on the
//! screen (`0x44CF20`), up to 99; a sprite of a fading type drawn after a point fades about it
//! (`statics::Fade`, `sprites.wesl`). The game takes those whose rectangle meets the view, as the
//! lists hold the creatures drawn (#4174), and keeps the 99 nearest the hero, in the order the
//! lists draw them, each with the first sprite of a fading type drawn after it whose rectangle
//! meets its box, after which the sprites fade deeper about it (`statics::first_fading`, #3292).

use bevy::prelude::*;
#[cfg(test)]
use bevy::render::storage::ShaderBuffer;
use opensacred_rules::pick;

use crate::frame::Step;
use crate::iso;
use crate::slots::Records;
use crate::statics::{FADE_POINTS, Fade, Fading, TreeFade, first_fading};

/// Where world point `at` shows on the original's screen in its pixels at zoom 1, right and down.
fn on_screen(at: Vec3) -> Vec2 {
    Vec2::new(at.dot(iso::right()), -at.dot(iso::up())) * iso::PIXELS_PER_UNIT
}

/// The rectangle of a creature of the type `kind` standing at `at`, on the original's screen in
/// its pixels at zoom 1 (`0x44CF20`, [`pick::creature_rect`]), a ridden horse's halved about its
/// middle.
fn rect(at: Vec3, kind: u32, ridden: bool) -> pick::Rect {
    pick::creature_rect(on_screen(at).to_array(), kind, 1.0, ridden)
}

/// The point that a creature of the type `kind` standing at `at` fades the sprites about: the
/// middle of its [`rect`].
fn point(at: Vec3, kind: u32, ridden: bool) -> Vec2 {
    Vec2::from(rect(at, kind, ridden).middle())
}

/// What the screen shows about the hero standing at `hero`, on the original's screen in its
/// pixels at zoom 1 (docs/decisions/drawing.md, "Fade points of the creatures in view"): the
/// camera looks at the hero's place at every frame (`hero::follow`) and shows `768 × zoom` of
/// those pixels upright, `aspect` times as many across.
fn view(hero: Vec3, zoom: f32, aspect: f32) -> pick::Rect {
    let half = Vec2::new(aspect, 1.0) * (iso::SCREEN_HEIGHT / 2.0 * zoom);
    let middle = on_screen(hero);
    pick::Rect::between((middle - half).to_array(), (middle + half).to_array())
}

/// Whether two rectangles share a point, their edges in.
fn meets(a: pick::Rect, b: pick::Rect) -> bool {
    (0..2).all(|axis| {
        a.at[axis] <= b.at[axis] + b.size[axis] && b.at[axis] <= a.at[axis] + a.size[axis]
    })
}

/// The creatures that may fade the sprites: their place, their mind, their health, the master
/// they follow, the rider they carry, what they hold, whether they are shown, and whether they
/// are currently in a combat action or cast (`0x631485`–`0x6315EA`).
type Creatures<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static crate::ai::Mind,
        &'static crate::fight::Health,
        Option<&'static crate::followers::Follower>,
        Option<&'static crate::riding::Ridden>,
        Option<&'static crate::npcs::Arms>,
        Option<&'static InheritedVisibility>,
        (
            Has<crate::npcs::Strikes>,
            Has<crate::creature_casts::Casting>,
            Has<crate::creature_arts::Ordered>,
            Has<crate::creature_arts::Makes>,
        ),
    ),
    Without<crate::hero::Body>,
>;

/// Keeps the points in the fade's buffer (`0x62FF60`'s tests, `0x6314A4` to `0x6315EA`): the
/// hero; a horse whose rider is the hero (`0x4266F0`, `+0x1EC`); a creature that follows the hero
/// (`+0x251`, the flags `0x104` of `+0x1F4`, in the hero's list of followers); a creature hostile
/// to the hero holding a ranged weapon (`0x549000`, `0x54A2A0`), while the hero lives; and a
/// creature that fights (the AI's state 4 or 8, `+0x104`, or its other states of a fight with a
/// target, `+0x158`); each only while its rectangle meets the view, as the original's lists hold
/// the creatures it draws. Of them the 99 nearest the hero, in the order of drawing of their
/// places, each with its first fading sprite among the sprites shown (`0x6307BB`, `0x6309B5`): a
/// building's parts hidden by its state are not drawn. Logs the count of the points at debug
/// level as it changes.
fn gather(
    heroes: Query<(Entity, &Transform, &crate::fight::Health), With<crate::hero::Body>>,
    creatures: Creatures,
    fading: Query<(&Fading, Option<&InheritedVisibility>)>,
    (cameras, windows): (Query<&Projection, iso::Eye>, Query<&Window>),
    (arts, size): (Option<Res<crate::arts::HeroArts>>, Option<Res<TreeFade>>),
    (mut fade, mut buffers): (ResMut<Fade>, ResMut<Assets<Records>>),
    mut logged: Local<usize>,
) {
    let Some(size) = size else {
        return;
    };
    let Some((hero, at, health)) = heroes.iter().next() else {
        fade.keep(*size, &[], &mut buffers);
        return;
    };
    let here = at.translation;
    let alive = health.current > 0;
    // The world camera's zoom, its scale, on the window's proportions.
    let zoom = cameras
        .iter()
        .find_map(|projection| match projection {
            Projection::Orthographic(ortho) => Some(ortho.scale),
            _ => None,
        })
        .unwrap_or(1.0);
    let aspect = windows.iter().next().map_or(16.0 / 9.0, |window| {
        window.width() / window.height().max(1.0)
    });
    let screen = view(here, zoom, aspect);
    let kind = arts.as_deref().map_or(1, |arts| arts.kind);
    let mut points = vec![(0.0, here, point(here, kind, false))];
    for (
        at,
        mind,
        health,
        follower,
        ridden,
        arms,
        visibility,
        (strikes, casting, art_ordered, art_makes),
    ) in &creatures
    {
        if health.current == 0 || visibility.is_some_and(|visibility| !visibility.get()) {
            continue;
        }
        let ridden_by_hero = ridden.is_some_and(|ridden| ridden.rider == hero);
        let fighting = mind.fighting() || strikes || casting || art_ordered || art_makes;
        let fades = ridden_by_hero
            || follower.is_some_and(|follower| follower.master == hero)
            || (alive && mind.hostile() && arms.is_some_and(crate::npcs::Arms::ranged))
            || fighting;
        let at = at.translation;
        if fades && meets(rect(at, mind.creature, ridden.is_some()), screen) {
            points.push((
                at.distance_squared(here),
                at,
                point(at, mind.creature, ridden.is_some()),
            ));
        }
    }
    // Keep the 99 nearest fade points (docs/decisions/drawing.md, "Fade points the nearest 99").
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    points.truncate(FADE_POINTS);
    if points.len() != *logged {
        *logged = points.len();
        debug!(
            "fade points: {} (the hero's and those of {} creatures in view)",
            points.len(),
            points.len() - 1
        );
    }
    let mut placed: Vec<(f64, Vec2, Vec4)> = points
        .into_iter()
        .map(|(_, at, point)| {
            let place = crate::models::place_of(at);
            (crate::statics::nearness(place.to_array()), point, place)
        })
        .collect();
    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let shown: Vec<&Fading> = fading
        .iter()
        .filter(|(_, shown)| shown.is_none_or(|shown| shown.get()))
        .map(|(fading, _)| fading)
        .collect();
    let placed: Vec<(Vec2, Vec4, Option<[f32; 4]>)> = placed
        .into_iter()
        .map(|(after, point, place)| {
            let first = first_fading(after, point, size.radius, shown.iter().copied());
            (point, place, first)
        })
        .collect();
    fade.keep(*size, &placed, &mut buffers);
}

/// The points that the sprites fade about.
pub struct FadePointsPlugin;

impl Plugin for FadePointsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, gather.in_set(Step::Models));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heros_point_is_the_middle_of_its_rectangle() {
        // The heroes' size (20, 170, 0): its box from 146 pixels above its feet to 24 below.
        let feet = iso::ground(30.5, 20.5);
        let at = point(feet, 1, false);
        let on_screen =
            Vec2::new(feet.dot(iso::right()), -feet.dot(iso::up())) * iso::PIXELS_PER_UNIT;
        assert!((at.x - on_screen.x).abs() < 1e-3, "{at} {on_screen}");
        assert!((on_screen.y - at.y - 60.8).abs() < 0.1, "{at} {on_screen}");
        // A ridden horse's box halved about its middle keeps the middle.
        assert!(point(feet, 1, true).distance(at) < 1e-3);
    }

    #[test]
    fn the_view_shows_the_screen_about_the_hero() {
        let hero = iso::ground(30.5, 20.5);
        let shown = view(hero, 1.0, 4.0 / 3.0);
        assert!(Vec2::from(shown.middle()).distance(on_screen(hero)) < 1e-3);
        assert!((shown.size[0] - 1024.0).abs() < 1e-2, "{shown:?}");
        assert!((shown.size[1] - 768.0).abs() < 1e-2, "{shown:?}");
        // Twice the zoom shows twice the pixels of zoom 1 each way.
        let wide = view(hero, 2.0, 16.0 / 9.0);
        assert!((wide.size[1] - 1536.0).abs() < 1e-2, "{wide:?}");
        assert!(
            (wide.size[0] - 1536.0 * 16.0 / 9.0).abs() < 1e-1,
            "{wide:?}"
        );
    }

    #[test]
    fn a_creature_fades_only_while_its_rectangle_meets_the_view() {
        let hero = iso::ground(30.5, 20.5);
        let shown = view(hero, 1.0, 4.0 / 3.0);
        // The hero, and a creature a few cells off, meet it.
        assert!(meets(rect(hero, 1, false), shown));
        assert!(meets(rect(iso::ground(33.5, 20.5), 1, false), shown));
        // A creature some 6,800 pixels away, as at the spruces of #4174, does not.
        assert!(!meets(rect(iso::ground(130.5, 20.5), 1, false), shown));
        // A rectangle whose edge lies on the view's meets it; one a pixel past does not.
        let (right, top) = (shown.at[0] + shown.size[0], shown.at[1]);
        let edge = pick::Rect::between([right, top], [right + 50.0, top + 10.0]);
        assert!(meets(edge, shown) && meets(shown, edge));
        let past = pick::Rect::between([right + 1.0, top], [right + 50.0, top + 10.0]);
        assert!(!meets(past, shown) && !meets(shown, past));
        let below = shown.at[1] + shown.size[1];
        let under = pick::Rect::between([shown.at[0], below + 1.0], [right, below + 50.0]);
        assert!(!meets(under, shown) && !meets(shown, under));
    }

    #[test]
    fn gather_includes_fighting_creatures_in_strikes_casting_ordered_and_makes() {
        // docs/re/drawing.md, "The trees about the heroes" (`0x631485`–`0x6315EA`): a creature
        // whose `mind.fighting()` is false still adds a fade point while carrying `npcs::Strikes`,
        // `creature_casts::Casting`, `creature_arts::Ordered`, or `creature_arts::Makes`.
        let count_with = |insert: fn(&mut EntityWorldMut)| -> usize {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<ShaderBuffer>()
                .init_resource::<Fade>()
                .insert_resource(TreeFade {
                    radius: 100.0,
                    alpha: 50.0,
                })
                .add_systems(Update, gather);
            let here = iso::ground(30.5, 20.5);
            app.world_mut().spawn((
                crate::hero::Body::standing(),
                Transform::from_translation(here),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ));
            let mind = crate::ai::Mind::new(here, 1, (false, false), None, [70.0, 180.0], (76, 2));
            assert!(!mind.fighting());
            let mut entity = app.world_mut().spawn((
                Transform::from_translation(iso::ground(32.5, 20.5)),
                mind,
                crate::fight::Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ));
            insert(&mut entity);
            app.update();
            app.world().resource::<Fade>().point_count()
        };

        assert_eq!(count_with(|_| {}), 1, "idle non-fighting creature excluded");
        assert_eq!(
            count_with(|e| {
                let target = e.id();
                e.insert(crate::npcs::Strikes::for_test(target));
            }),
            2,
            "npcs::Strikes adds fade point"
        );
        assert_eq!(
            count_with(|e| {
                let target = e.id();
                e.insert(crate::creature_casts::Casting::new(
                    1,
                    0,
                    target,
                    Vec3::ZERO,
                ));
            }),
            2,
            "creature_casts::Casting adds fade point"
        );
        assert_eq!(
            count_with(|e| {
                let target = e.id();
                e.insert(crate::creature_arts::Ordered { art: 1, target });
            }),
            2,
            "creature_arts::Ordered adds fade point"
        );
        assert_eq!(
            count_with(|e| {
                let target = e.id();
                e.insert(crate::creature_arts::Makes::for_test(1, target, false));
            }),
            2,
            "creature_arts::Makes adds fade point"
        );
    }
}
