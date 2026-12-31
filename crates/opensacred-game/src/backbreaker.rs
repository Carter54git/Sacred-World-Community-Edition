//! The Gladiator's backbreaker 1010 carries its target and throws it down (#3127; docs/re/arts.md,
//! "The Gladiator's"): as `making::order` takes the target up it hangs by its own `Bip01 Neck` from
//! his `Bip01 R Hand`, turned as the hand turns, as Granny's attachment joins the two (`0x44C670`,
//! #3965; `carried::root_for`), playing its first hit clip, the slot 175, once at the rate 1.0
//! (`0x502DF5`–`0x50317B`), standing in no cell's way, his right hand's weapon put away meanwhile;
//! a target without the neck, or a taker without the hand, is held not. As its art lets it go it is
//! put at his right hand's point, its heading back, plays its dying clip, the slot 173, once at the
//! rate 1.0, and flies the throw's flight (`arts::backbreaker_throw`, `0x5014C7`–`0x501769`) until
//! the ground takes it, neither walking nor striking meanwhile, his weapon in his hand again. A
//! taker who makes the art no more, or is gone, drops it where it hangs onto the ground.

use bevy::prelude::*;
use opensacred_rules::arts;

use crate::crowd::InTheWay;
use crate::frame::{Step, Unpaused};
use crate::game::AppState;
use crate::making::{Playing, Worn};
use crate::npcs::ScriptClip;
use crate::terrain::{Heights, Level};

/// The target's bone that hangs from its taker's hand, and the taker's bone that holds it
/// (`0x502E3F`, `0x502ED0`).
const HANGS_BY: [&str; 1] = [crate::making::NECK];
const CARRIED_AT: [&str; 1] = ["Bip01 R Hand"];
/// The bone whose point the target is let go at (`0x44CA30`).
pub(crate) const LET_GO_AT: [&str; 1] = ["Bip01 R Hand"];
/// The target's first hit clip (`HIT_A`), which it plays as it hangs (`0x50317B`).
const HANGS: u16 = 175;
/// The target's dying clip (`*_DYING_A`), which it plays as it is thrown (`0x5016D2`).
const THROWN: u16 = 173;

/// A creature that the backbreaker has taken up: its taker, and its heading as it was taken up,
/// which it takes back as it is let go.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TakenUp {
    #[serde(with = "crate::names::required")]
    by: Entity,
    rotation: Quat,
}

impl TakenUp {
    #[cfg(test)]
    pub(crate) fn for_test(by: Entity) -> Self {
        Self {
            by,
            rotation: Quat::IDENTITY,
        }
    }
}

impl bevy::ecs::entity::MapEntities for TakenUp {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.by = mapper.get_mapped(self.by);
    }
}

/// A creature taken up, which a save keeps with its taker by its name (#3765).
impl crate::doings::Saves for TakenUp {
    type Saved = TakenUp;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A creature that the backbreaker has let go, or a felled swooping flyer's hop (`ai`), in its
/// flight: it neither walks nor strikes nor pursues its foe meanwhile (`ai`, `npcs`), as one
/// thrown by the Dwarf's 1083 (`making::Knocked`). A flyer aloft hops over its height aloft
/// (`flight::Aloft`), which the two systems that set its height add.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Flung(arts::Flight);

impl Flung {
    /// A creature flung along `flight`.
    pub(crate) fn new(flight: arts::Flight) -> Self {
        Self(flight)
    }

    /// Its height over the ground in world units, its flight's.
    pub(crate) fn raised(&self) -> f32 {
        crate::iso::height(self.0.height.max(0.0) * crate::iso::PIXELS_PER_MODEL_HEIGHT)
    }
}

impl bevy::ecs::entity::MapEntities for Flung {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A creature flung in its flight, which a save keeps (#3765).
impl crate::doings::Saves for Flung {
    type Saved = Flung;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Whether the backbreaker may hold `target` in the hands of `by` (`0x502DF5`–`0x50317E`;
/// docs/re/arts.md, "The Gladiator's"): `target` holds its neck bone ([`HANGS_BY`], `0x502E3F`)
/// and `by` holds his right hand bone ([`CARRIED_AT`], `0x502ED0`).
pub(crate) fn can_hold(
    target: Entity,
    by: Entity,
    children: &Query<&Children>,
    (bones, worn): (&Query<(&Name, &GlobalTransform)>, &Worn),
) -> bool {
    crate::making::bone_entity(target, &HANGS_BY, children, (bones, worn)).is_some()
        && crate::making::bone_entity(by, &CARRIED_AT, children, (bones, worn)).is_some()
}

/// Takes the creature `target` up into the hands of `by`, its heading `rotation`: it hangs by
/// its own neck from his right hand, its hit clip playing.
pub(crate) fn take_up(commands: &mut Commands, target: Entity, by: Entity, rotation: Quat) {
    commands
        .entity(target)
        .insert((TakenUp { by, rotation }, ScriptClip::fall(HANGS)));
}

/// Lets the creature `target` go at the point `hand`, its heading back, along `flight`, its
/// dying clip playing.
pub(crate) fn throw(commands: &mut Commands, target: Entity, hand: Vec3, flight: arts::Flight) {
    commands.queue(move |world: &mut World| {
        let ground = world.get_entity(target).ok().and_then(|entity| {
            let level = entity
                .get::<InTheWay>()
                .map(|way| way.level)
                .or_else(|| entity.get::<crate::npcs::Stashed>().map(|s| s.way.level))
                .flatten();
            world
                .get_resource::<Heights>()
                .and_then(|heights| heights.standing(hand.x, hand.z, level))
        });
        let Ok(mut entity) = world.get_entity_mut(target) else {
            return;
        };
        let rotation = entity.take::<TakenUp>().map(|taken| taken.rotation);
        if let Some(mut transform) = entity.get_mut::<Transform>() {
            transform.translation = hand;
            if let Some(rotation) = rotation {
                transform.rotation = rotation;
            }
        }
        entity
            .remove::<(crate::npcs::Walk, crate::npcs::Strikes)>()
            .insert((Flung(flight), ScriptClip::fall(THROWN)));
        if let Some(ground) = ground {
            entity.insert(crate::shadows::Plane(ground));
        }
    });
}

/// Moves a thrown creature by its flight `flight` for `dt` seconds (`0x44DFE0`): on the ground
/// where it may stand on its level `level`, else its velocity on the ground is gone; over the
/// ground by the flight's height. The ground's height under it.
pub(crate) fn fly(
    transform: &mut Transform,
    flight: &mut arts::Flight,
    heights: &Heights,
    level: Level,
    dt: f32,
) -> f32 {
    let [dx, dz] = flight.step(dt);
    let to = transform.translation + Vec3::new(dx, 0.0, dz);
    if heights.walkable_on(crate::paths::cell_of(to.x, to.z), level) {
        transform.translation.x = to.x;
        transform.translation.z = to.z;
    } else {
        flight.velocity = [0.0, 0.0];
    }
    let ground = heights
        .standing(transform.translation.x, transform.translation.z, level)
        .unwrap_or(transform.translation.y);
    transform.translation.y =
        ground + crate::iso::height(flight.height.max(0.0) * crate::iso::PIXELS_PER_MODEL_HEIGHT);
    ground
}

/// The height of the point `at` over the ground `ground` in the models' units, a flight's.
pub(crate) fn model_height(at: f32, ground: f32) -> f32 {
    (at - ground).max(0.0) / crate::iso::height(crate::iso::PIXELS_PER_MODEL_HEIGHT)
}

/// Holds each creature taken up at its taker's hand at each frame: its neck on the hand, turned as
/// the hand turns, its own scale kept, by the bones' poses of the frame before (`0x44C670`,
/// `carried::root_for`). One whose model lacks the neck, or whose taker's lacks the hand, is held
/// not (`0x502F78`); one whose taker makes the art on it no more is dropped onto the ground where
/// it hangs, its heading back.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their optional components"
)]
fn carry(
    mut commands: Commands,
    mut taken: Query<(
        Entity,
        &mut Transform,
        &GlobalTransform,
        &TakenUp,
        Option<&InTheWay>,
        Option<&crate::npcs::Stashed>,
        Option<&mut crate::shadows::Plane>,
        Has<crate::flight::Aloft>,
    )>,
    makers: Query<&Playing>,
    children: Query<&Children>,
    (bones, worn): (Query<(&Name, &GlobalTransform)>, Worn),
    heights: Res<Heights>,
) {
    for (entity, mut transform, global, up, way, stashed, plane, aloft) in &mut taken {
        let level = way
            .map(|way| way.level)
            .or_else(|| stashed.map(|stashed| stashed.way.level))
            .flatten();
        let holds = makers
            .get(up.by)
            .is_ok_and(|playing| playing.target() == entity);
        if !holds {
            let at = transform.translation;
            transform.rotation = up.rotation;
            transform.translation.y = heights.standing(at.x, at.z, level).unwrap_or(at.y);
            commands.entity(entity).remove::<TakenUp>();
            if !aloft {
                commands.entity(entity).remove::<crate::shadows::Plane>();
            }
            debug!("backbreaker: {entity} dropped where it hung");
            continue;
        }
        let pose = |root: Entity, names: &[&str]| {
            crate::making::bone_entity(root, names, &children, (&bones, &worn))
                .and_then(|bone| bones.get(bone).ok())
                .map(|(_, at)| at.compute_transform())
        };
        let (Some(neck), Some(hand)) = (pose(entity, &HANGS_BY), pose(up.by, &CARRIED_AT)) else {
            debug!("backbreaker: {entity} has no neck or its taker no hand; held not");
            commands
                .entity(entity)
                .remove::<(TakenUp, crate::npcs::ScriptClip)>();
            if !aloft {
                commands.entity(entity).remove::<crate::shadows::Plane>();
            }
            continue;
        };
        *transform = crate::carried::root_for(global.compute_transform(), neck, hand);
        let at = transform.translation;
        let ground = heights.standing(at.x, at.z, level).unwrap_or(at.y);
        if let Some(mut plane) = plane {
            plane.0 = ground;
        } else {
            commands
                .entity(entity)
                .insert(crate::shadows::Plane(ground));
        }
    }
}

/// Puts away the right hand's weapon of a taker while it holds a creature, whose id its hand's slot
/// holds instead (`+0x1D8`, `0x50308D`), and shows it again once it holds none, as the original
/// equips it anew at the let-go (**seen**; docs/re/arts.md, "The Gladiator's").
fn put_away(
    taken: Query<&TakenUp>,
    mut wielded: Query<(
        &crate::npcs::Wielded,
        &crate::models::OrderedWith,
        &mut Visibility,
    )>,
) {
    for (wielded, holder, mut visibility) in &mut wielded {
        if wielded.half() != 1 {
            continue;
        }
        let holds = taken.iter().any(|up| up.by == holder.0);
        let wanted = if holds {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        visibility.set_if_neq(wanted);
    }
}

/// Flies each creature let go along its flight until it lands, put on the ground then, a flyer
/// aloft kept at its height over it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their optional components"
)]
fn fling(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut flung: Query<(
        Entity,
        &mut Transform,
        &mut Flung,
        Option<&InTheWay>,
        Option<&crate::npcs::Stashed>,
        Option<&crate::flight::Aloft>,
        Option<&mut crate::shadows::Plane>,
    )>,
) {
    for (entity, mut transform, mut flung, way, stashed, aloft, plane) in &mut flung {
        let level = way
            .map(|way| way.level)
            .or_else(|| stashed.map(|stashed| stashed.way.level))
            .flatten();
        let ground = fly(
            &mut transform,
            &mut flung.0,
            &heights,
            level,
            time.delta_secs(),
        );
        let raised = aloft.map_or(0.0, crate::flight::Aloft::raised);
        if flung.0.landed() {
            transform.translation.y = ground + raised;
            commands.entity(entity).remove::<Flung>();
            if aloft.is_none() {
                commands.entity(entity).remove::<crate::shadows::Plane>();
            } else if let Some(mut plane) = plane {
                plane.0 = ground;
            } else {
                commands
                    .entity(entity)
                    .insert(crate::shadows::Plane(ground));
            }
        } else {
            transform.translation.y += raised;
            if let Some(mut plane) = plane {
                plane.0 = ground;
            } else {
                commands
                    .entity(entity)
                    .insert(crate::shadows::Plane(ground));
            }
        }
    }
}

/// The backbreaker's carrying and throw.
pub struct BackbreakerPlugin;

impl Plugin for BackbreakerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (carry, fling, put_away)
                .chain()
                .after(crate::npcs::Updated)
                .in_set(Unpaused)
                .in_set(Step::Npcs)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sector (0, 0) all walkable on the ground, but for the cells' column 12 of the ground byte
    /// `0x41`, as the walls'.
    fn ground() -> Heights {
        use opensacred_data::world::{Cell, SIDE, Sector};
        let cell = |ground| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground,
        };
        let mut cells = vec![cell(0x40); SIDE * SIDE];
        for y in 0..SIDE {
            cells[y * SIDE + 12] = cell(0x41);
        }
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    /// Flies `flight` from `from` in frames of 1/60 s until it lands, at most 10 s: where it
    /// landed, and the highest it rose over the ground.
    fn flown(heights: &Heights, from: Vec3, mut flight: arts::Flight) -> (Vec3, f32) {
        let mut transform = Transform::from_translation(from);
        let mut highest: f32 = 0.0;
        for _ in 0..600 {
            let ground = fly(&mut transform, &mut flight, heights, None, 1.0 / 60.0);
            highest = highest.max(transform.translation.y - ground);
            if flight.landed() {
                return (transform.translation.with_y(ground), highest);
            }
        }
        panic!("the flight never landed");
    }

    #[test]
    fn a_thrown_creature_flies_on_along_its_line_and_lands() {
        let heights = ground();
        let from = crate::iso::ground(5.5, 5.5);
        let hand = crate::iso::height(120.0 * crate::iso::PIXELS_PER_MODEL_HEIGHT);
        let flight = arts::Flight {
            height: model_height(from.y + hand, from.y),
            ..arts::Flight::new([750.0, 0.0], arts::BACKBREAKER_RISE)
        };
        assert!((flight.height - 120.0).abs() < 1e-3, "{}", flight.height);
        let (at, highest) = flown(&heights, from, flight);
        // About a second in the air from the hand's height, some 70 units on along +x.
        let gone = at - from;
        assert!(gone.z.abs() < 1e-3, "{gone}");
        assert!((60.0..80.0).contains(&gone.x), "{gone}");
        assert!(highest >= hand, "{highest} {hand}");
    }

    #[test]
    fn a_cell_it_may_not_enter_stops_a_thrown_creature() {
        let heights = ground();
        let from = crate::iso::ground(11.5, 5.5);
        let wall = crate::iso::ground(12.0, 5.5);
        let along = (wall - from).xz().normalize() * 3_000.0;
        let flight = arts::Flight::new(along.into(), arts::BACKBREAKER_RISE);
        let (at, _) = flown(&heights, from, flight);
        assert_eq!(
            crate::paths::cell_of(at.x, at.z),
            crate::paths::cell_of(from.x, from.z)
        );
    }

    #[test]
    fn a_point_under_the_ground_is_no_height() {
        assert_eq!(model_height(1.0, 3.0), 0.0);
    }

    #[test]
    fn a_felled_flyer_hops_about_4_units_over_its_height_aloft_and_lands_back_on_it() {
        use std::time::Duration;

        use bevy::time::TimeUpdateStrategy;
        use opensacred_rules::minds::{SWOOP_FALL_HOP, SWOOP_FALL_RISE};

        // Some 4 units high and a third of a second long (docs/re/ai.md, "Foes among the
        // creatures").
        let hop = arts::Flight::new(SWOOP_FALL_HOP, SWOOP_FALL_RISE);
        let (mut flight, mut seconds, mut highest) = (hop, 0.0_f32, 0.0_f32);
        while !flight.landed() {
            flight.step(1.0 / 600.0);
            seconds += 1.0 / 600.0;
            highest = highest.max(flight.height);
        }
        assert!((4.0..4.5).contains(&highest), "{highest}");
        assert!((0.33..0.36).contains(&seconds), "{seconds}");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(ground())
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_systems(Update, fling);
        let from = crate::iso::ground(5.5, 5.5);
        let aloft = crate::flight::Aloft { height: 50.0 };
        let bat = app
            .world_mut()
            .spawn((
                Transform::from_translation(from),
                Flung::new(hop),
                InTheWay::of(0, 0, None),
                aloft,
            ))
            .id();
        let y = |app: &App| app.world().get::<Transform>(bat).unwrap().translation.y;
        app.update();
        app.update();
        app.update();
        assert!(y(&app) > from.y + aloft.raised() + 1e-3, "{}", y(&app));
        for _ in 0..20 {
            app.update();
        }
        assert!(app.world().get::<Flung>(bat).is_none());
        assert!((y(&app) - from.y - aloft.raised()).abs() < 1e-3);
        // Aloft flyer keeps its ground shadow plane after the hop lands.
        assert_eq!(
            app.world().get::<crate::shadows::Plane>(bat).map(|p| p.0),
            Some(from.y)
        );
    }

    #[test]
    fn taken_up_and_flung_keep_shadow_plane_on_ground_until_landing() {
        use std::time::Duration;

        use bevy::time::TimeUpdateStrategy;

        // docs/re/drawing.md, "The models' shadows" (`0x406FF0`, `0x44D56A`): airborne `TakenUp`
        // and `Flung` creatures keep `shadows::Plane(ground_y)` while off the ground and clear it
        // when dropped or landed.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(ground())
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_systems(Update, (carry, fling));

        let from = crate::iso::ground(5.5, 5.5);
        let taker = app.world_mut().spawn_empty().id();
        let target = app
            .world_mut()
            .spawn((
                Transform::from_translation(from),
                GlobalTransform::from_translation(from),
                InTheWay::of(0, 0, None),
                TakenUp {
                    by: taker,
                    rotation: Quat::IDENTITY,
                },
            ))
            .id();
        app.world_mut()
            .entity_mut(taker)
            .insert(Playing::stand_in(target));
        let hand_pos = from + Vec3::Y * 50.0;
        app.world_mut().spawn((
            ChildOf(taker),
            Name::new("Bip01 R Hand"),
            GlobalTransform::from_translation(hand_pos),
        ));
        app.world_mut().spawn((
            ChildOf(target),
            Name::new(crate::making::NECK),
            GlobalTransform::from_translation(from + Vec3::Y * 10.0),
        ));

        app.update();
        assert!(
            app.world().get::<Transform>(target).unwrap().translation.y > from.y + 10.0,
            "carried target should be lifted off ground"
        );
        assert_eq!(
            app.world()
                .get::<crate::shadows::Plane>(target)
                .map(|p| p.0),
            Some(from.y)
        );

        // Taker stops making the art: target drops to ground and clears `shadows::Plane`.
        app.world_mut().entity_mut(taker).remove::<Playing>();
        app.update();
        assert!(app.world().get::<TakenUp>(target).is_none());
        assert!(app.world().get::<crate::shadows::Plane>(target).is_none());

        // Non-aloft creature flung in the air gets `shadows::Plane(from.y)` and clears on landing.
        let flung = app
            .world_mut()
            .spawn((
                Transform::from_translation(from + Vec3::Y * 50.0),
                Flung::new(arts::Flight {
                    height: 120.0,
                    ..arts::Flight::new([100.0, 0.0], arts::BACKBREAKER_RISE)
                }),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        assert!(app.world().get::<Transform>(flung).unwrap().translation.y > from.y + 1.0);
        assert_eq!(
            app.world().get::<crate::shadows::Plane>(flung).map(|p| p.0),
            Some(from.y)
        );
        for _ in 0..40 {
            app.update();
            if app.world().get::<Flung>(flung).is_none() {
                break;
            }
        }
        assert!(app.world().get::<Flung>(flung).is_none());
        assert!(app.world().get::<crate::shadows::Plane>(flung).is_none());
    }
}
