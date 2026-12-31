//! The signposts and bounty board that the hero reads when clicked (`items.pak` types
//! `4993..=4999`, category 15 `cSpecial3D`; docs/re/items.md, "The walk"; docs/re/cursor.md,
//! "The chooser's tests, in order"). A left click on a signpost (`under_cursor`, `npcs::Special`)
//! sends the hero walking to its point offset along both ground axes (`0x53B340`–`0x53B48B`,
//! without dismounting when mounted), stopping within [`STOP`] on the resolved floor
//! (`pickup::walk_level`), and once the walk ends runs its `Take:` script function with the hero
//! as the script object (`0x53C6B2`–`0x53C80F`; [`Reads`], [`SavedReads`], [`SignpostsPlugin`]).

use bevy::prelude::*;

use crate::attack::{self, Aim};
use crate::frame::{Control, Step, Unpaused};
use crate::hero::{self, Body};
use crate::hud::Pointer;
use crate::npcs::{Object, Special};
use crate::terrain::Heights;

/// Offset along both world X and Z from a signpost's position to its walk target (`0x53B340`–`0x53B48B`).
const BESIDE: f32 = 25.0;
/// Stop distance from the offset walk target (`0x53B340`–`0x53B48B`, `+0x176`).
const STOP: f32 = 50.0;

/// The signpost that the hero was sent to by a click (`0x53A170` sub-state 8), whose `Take:`
/// script function runs once the hero's walk ends.
#[derive(Component)]
pub struct Reads(Entity);

/// The hero's walk to read a signpost as a save keeps it (`doings`): the signpost by its name.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedReads {
    /// The signpost entity reference mapped through [`crate::names`].
    #[serde(with = "crate::names::required")]
    target: Entity,
}

impl bevy::ecs::entity::MapEntities for SavedReads {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

impl crate::doings::Saves for Reads {
    type Saved = SavedReads;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedReads> {
        Some(SavedReads { target: self.0 })
    }

    fn again(saved: SavedReads, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self(crate::names::found(Some(saved.target))?))
    }
}

/// On a press of the left button that went to no attack, a signpost (`4993..=4999`, `0x43F6C0`)
/// under the cursor becomes the hero's to read (`0x53B340`–`0x53B48B`): the hero walks to its
/// point offset by [`BESIDE`] along both ground axes on the resolved floor without dismounting, in
/// place of the click's ground (`hero::steer`); any other press ends the last such order, except a
/// Shift-click on a signpost which sends nothing (`0x6172C0`).
/// A [`crate::hero::Deaf`] hero loses the press, its last order kept.
pub(crate) fn pick(
    mut commands: Commands,
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, under): (Res<Pointer>, Res<crate::under_cursor::UnderCursor>),
    aim: Res<Aim>,
    (heights, buildings): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    specials: Query<(&GlobalTransform, &Special, Option<&Object>)>,
    mut heroes: Query<(Entity, &mut Body), Without<crate::hero::Deaf>>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    if pointer.0.is_some()
        && !aim.0
        && keys.pressed(crate::controls::Action::Walk)
        && under.0.is_some_and(|entity| {
            specials
                .get(entity)
                .is_ok_and(|(_, special, _)| special.is_signpost())
        })
    {
        return;
    }
    for (hero, _) in &heroes {
        commands.entity(hero).remove::<Reads>();
    }
    if pointer.0.is_none() || aim.0 {
        return;
    }
    let Some((entity, at, item_level)) = under.0.and_then(|entity| {
        let (transform, special, object) = specials.get(entity).ok()?;
        special.is_signpost().then(|| {
            (
                entity,
                transform.translation(),
                object.and_then(|object| object.level),
            )
        })
    }) else {
        return;
    };
    // `0x53A170` aborts to idle when the object's world X or Y coordinate is zero.
    if at.x == 0.0 || at.z == 0.0 {
        return;
    }
    let target_level =
        crate::pickup::walk_level(heights.as_deref(), buildings.as_deref(), at, item_level);
    for (hero, mut body) in &mut heroes {
        debug!("signposts: the hero goes to read {entity}");
        body.send_onto(at + Vec3::new(BESIDE, 0.0, BESIDE), target_level);
        commands
            .entity(hero)
            .remove::<crate::doors::Opens>()
            .insert(Reads(entity));
    }
}

/// The hero walking to or arriving at a signpost it was sent to (`0x53C6B2`–`0x53C80F`): stops
/// the walk once on the resolved floor within [`STOP`] of the offset target; once standing,
/// wherever its walk ended, runs the signpost's `Take:` script function with the hero as the
/// script object (`0x4A71F0`, `0x46BF40`) without a distance, line-of-sight, turn, or pick-up
/// animation check.
pub(crate) fn read(
    mut commands: Commands,
    (heights, buildings): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    specials: Query<(&GlobalTransform, &Special, Option<&Object>)>,
    mut heroes: Query<(Entity, &Transform, &mut Body, &Reads)>,
) {
    for (hero, transform, mut body, reads) in &mut heroes {
        let signpost = reads.0;
        let Ok((at, special, object)) = specials.get(signpost) else {
            commands.entity(hero).remove::<Reads>();
            continue;
        };
        let at = at.translation();
        let aim = at + Vec3::new(BESIDE, 0.0, BESIDE);
        let target_level = crate::pickup::walk_level(
            heights.as_deref(),
            buildings.as_deref(),
            at,
            object.and_then(|object| object.level),
        );
        let walking = body.target().is_some() || body.ordered();
        if walking
            && body.level() == target_level
            && (aim - transform.translation).xz().length() <= STOP
        {
            body.stop();
        } else if walking {
            continue;
        }
        commands.entity(hero).remove::<Reads>();
        if let Some(function) = special.take.clone() {
            commands.queue(move |world: &mut World| {
                info!("signposts: the hero reads {signpost}, running {function}");
                match crate::scripts::run_function(world, &function) {
                    Ok(lines) => {
                        for line in lines {
                            debug!("signposts: {line}");
                        }
                    }
                    Err(e) => warn!("signposts: {e}"),
                }
            });
        }
    }
}

/// Interactive signposts and the bounty board (`4993..=4999`, `cSpecial3D`).
pub struct SignpostsPlugin;

impl Plugin for SignpostsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                pick.in_set(Control)
                    .in_set(crate::frame::OnWorld)
                    .after(attack::aim)
                    .after(hero::steer)
                    .after(crate::doors::pick),
                read.after(hero::run),
            )
                .in_set(Unpaused)
                .in_set(Step::HeroMove),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick_app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Pointer>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .init_resource::<Aim>()
            .add_systems(Update, pick);
        app
    }

    #[test]
    fn clicking_a_signpost_walks_to_offset_target_without_dismounting() {
        let mut app = pick_app();
        let sign_pos = Vec3::new(1000.0, 0.0, 2000.0);
        let sign = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(sign_pos),
                Special {
                    kind: 4998,
                    take: Some("Kopfgeldquest".into()),
                },
            ))
            .id();
        let horse = app.world_mut().spawn_empty().id();
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [70.0, 180.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();

        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(643.0, 320.0));
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(sign);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);

        app.update();

        let reads = app.world().get::<Reads>(hero).expect("hero reads signpost");
        assert_eq!(reads.0, sign);
        assert!(
            app.world().get::<crate::riding::Seat>(hero).is_some(),
            "clicking a signpost must not dismount a mounted hero"
        );
        let body = app.world().get::<Body>(hero).expect("hero body");
        assert!(body.ordered(), "hero receives a walk order to the signpost");

        // Taking the order via `hero::take_orders` moves `order` into `target`.
        let expected = sign_pos + Vec3::new(BESIDE, 0.0, BESIDE);
        app.add_systems(Update, hero::take_orders);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        app.update();
        let body = app.world().get::<Body>(hero).expect("hero body");
        assert_eq!(body.target(), Some(expected));
    }

    #[test]
    fn shift_click_non_signpost_and_zero_coords_do_not_read() {
        let mut app = pick_app();
        let sign = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(1000.0, 0.0, 2000.0)),
                Special {
                    kind: 4998,
                    take: Some("Kopfgeldquest".into()),
                },
            ))
            .id();
        let shrub = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(1000.0, 0.0, 2000.0)),
                Special {
                    kind: 3211,
                    take: Some("Never".into()),
                },
            ))
            .id();
        let zero = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(0.0, 0.0, 2000.0)),
                Special {
                    kind: 4993,
                    take: Some("Never".into()),
                },
            ))
            .id();
        let hero = app.world_mut().spawn(Body::standing()).id();

        // Shift-click on signpost sends nothing (`0x6172C0`).
        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(643.0, 320.0));
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(sign);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Reads>(hero).is_none());
        assert!(!app.world().get::<Body>(hero).expect("body").ordered());

        // Non-signpost category-15 special (`3211`, `windstrauch.grn`) is ignored.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(shrub);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Reads>(hero).is_none());

        // Zero X or Z coordinate aborts (`0x53A170`).
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(zero);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Reads>(hero).is_none());
    }

    fn read_app(live: crate::scripts::ScriptState, vm: crate::scripts::ScriptVm) -> App {
        let mut app = App::new();
        app.init_resource::<crate::scripts::Infos>()
            .init_resource::<crate::scripts::Popups>()
            .init_resource::<crate::scripts::ObjStates>()
            .init_resource::<crate::scripts::BuildingStates>()
            .init_resource::<crate::scripts::Healths>()
            .init_resource::<crate::scripts::WorldRecords>()
            .insert_resource(live)
            .insert_non_send(vm)
            .add_systems(Update, read);
        app
    }

    #[test]
    fn arriving_or_stopping_runs_take_function_without_distance_check() {
        let (live, vm) = crate::scripts::scripts_of(&[(
            "functions/sign.luau",
            "local F = {}\n\
             F[\"Kopfgeldquest\"] = function()\n\
             set_var { _01 = \"ran_sign\", _0B = 1 }\n\
             end\n\
             return F\n",
        )]);
        let mut app = read_app(live, vm);

        let sign_pos = Vec3::new(1000.0, 0.0, 2000.0);
        let sign = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(sign_pos),
                Special {
                    kind: 4998,
                    take: Some("Kopfgeldquest".into()),
                },
            ))
            .id();

        // Still walking and farther than `STOP` (50): waits and keeps `Reads`.
        let mut walking = Body::standing();
        walking.send_onto(sign_pos + Vec3::new(BESIDE, 0.0, BESIDE), None);
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(sign_pos + Vec3::new(200.0, 0.0, 0.0)),
                walking,
                Reads(sign),
            ))
            .id();
        app.update();
        assert!(app.world().get::<Reads>(hero).is_some());
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("ran_sign"),
            0
        );

        // Once the walk stops even far away (`0x53C6B2`–`0x53C80F` has no distance/LOS check),
        // `Take:` runs immediately and clears `Reads`.
        app.world_mut()
            .get_mut::<Body>(hero)
            .expect("hero body")
            .stop();
        app.update();
        assert!(app.world().get::<Reads>(hero).is_none());
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("ran_sign"),
            1
        );
    }

    #[test]
    fn walking_within_stop_distance_stops_on_matching_floor_and_waits_on_other_floor() {
        let (live, vm) = crate::scripts::scripts_of(&[(
            "functions/sign.luau",
            "local F = {}\n\
             F[\"ReadSign\"] = function()\n\
             set_var { _01 = \"opened\", _0B = 1 }\n\
             end\n\
             return F\n",
        )]);
        let heights = Heights::built_house();
        let floor1 = heights.on_floor((5, 5), 1).expect("floor 1");
        let sign_pos = crate::iso::ground(5.5, 5.5);

        let mut app = read_app(live, vm);
        app.insert_resource(heights);

        let sign = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(sign_pos),
                Special {
                    kind: 4998,
                    take: Some("ReadSign".into()),
                },
            ))
            .id();

        // Hero walking on floor 1 directly above the floor-0 sign: must NOT stop early on floor 1.
        let mut on_floor1 = Body::standing_on(Some(floor1));
        on_floor1.send_onto(sign_pos + Vec3::new(BESIDE, 0.0, BESIDE), None);
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(sign_pos + Vec3::new(BESIDE, 0.0, BESIDE)),
                on_floor1,
                Reads(sign),
            ))
            .id();
        app.update();
        assert!(app.world().get::<Reads>(hero).is_some());
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("opened"),
            0
        );

        // Once on ground floor 0 within `STOP` (50) of `sign + (25, 25)`, stops and runs `Take:`.
        let mut on_ground = Body::standing();
        on_ground.send_onto(sign_pos + Vec3::new(BESIDE, 0.0, BESIDE), None);
        app.world_mut().entity_mut(hero).insert(on_ground);
        app.update();
        assert!(app.world().get::<Reads>(hero).is_none());
        assert!(!app.world().get::<Body>(hero).expect("body").ordered());
        assert_eq!(
            app.world()
                .resource::<crate::scripts::ScriptState>()
                .variable("opened"),
            1
        );
    }

    #[test]
    fn missing_signpost_clears_reads_and_saved_reads_round_trips() {
        use crate::doings::{Moment, Saves as _};
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};

        // Missing target clears `Reads` (`0x53C6B2`).
        let mut app = App::new();
        app.add_systems(Update, read);
        let gone = app.world_mut().spawn_empty().id();
        app.world_mut().entity_mut(gone).despawn();
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing(), Reads(gone)))
            .id();
        app.update();
        assert!(app.world().get::<Reads>(hero).is_none());

        // Save/load round-trip through `Id::Placed`.
        let mut saved = App::new();
        saved.add_plugins(NamesPlugin);
        let sign = saved.world_mut().spawn(Named(Id::Placed(42))).id();
        let mut refs = Refs::default();
        let kept = mapped(
            Reads(sign).saved(&Moment::default()).expect("saved reads"),
            &mut Saving {
                world: saved.world(),
                refs: &mut refs,
            },
        );
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        let restored_sign = loaded.world_mut().spawn(Named(Id::Placed(42))).id();
        loaded.update();
        let restored = {
            let names = loaded.world().resource::<Names>();
            let mut loading = Loading {
                names,
                refs: &refs,
                lost: 0,
            };
            let mapped = mapped(kept, &mut loading);
            assert_eq!(loading.lost, 0);
            Reads::again(mapped, &Moment::default()).expect("restored reads")
        };
        assert_eq!(restored.0, restored_sign);
    }
}
