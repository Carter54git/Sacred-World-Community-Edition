//! The hover's highlight (docs/re/cursor.md, "The point, the size, the tint and the buttons"):
//! pulses the ambient light share of the entity named by [`Highlit`] (following `+0x14` bit
//! `0x20000000`, `0x62FE03`) from 1.0 down to 0.2 and back every 0.4 s (`0x642FD0`), while other
//! models keep 0.8 (or 0.3 for creatures). Every model's share is kept in its slot
//! (`models::Anchors::light`), by which `standard.wesl` sums the fixed function's light of it.

use bevy::prelude::*;

use crate::ai::Mind;
use crate::cursors::Highlit;
use crate::frame::Playing;
use crate::models::{Anchors, Ordered};

/// The pulse (`0x62FE0C`): the share is `|0.8 − (t mod 400)·0.004| + 0.2` at the time `t` in
/// milliseconds.
const PERIOD_MS: u128 = 400;
const STEP: f32 = 0.004;
const HIGH: f32 = 0.8;
const LOW: f32 = 0.2;

/// The ambient share of a model's light not under the cursor, and of a type of the creatures'
/// category (`items.pak +0x2E` 3, docs/02 §6.1), by `0x631B59`–`0x631C51` (and `0x62FDE9` in
/// `0x62E410`; docs/re/drawing.md, "The models' light").
const PLAIN: f32 = 0.8;
const CREATURES_PLAIN: f32 = 0.3;
const CREATURES: u8 = 3;

/// The ambient share of a highlighted model's light at `ms` milliseconds.
fn share(ms: u128) -> f32 {
    let into = f32::from(u16::try_from(ms % PERIOD_MS).unwrap_or(0));
    (HIGH - into * STEP).abs() + LOW
}

/// The ambient share of a model's light not under the cursor, by its type's category (none for
/// an object that is no creature, a container's).
fn plain(category: Option<u8>) -> f32 {
    if category == Some(CREATURES) {
        CREATURES_PLAIN
    } else {
        PLAIN
    }
}

/// The slot of the model of `entity`: its own root's, else the first of its descendants'.
fn slot_of(entity: Entity, roots: &Query<&Ordered>, children: &Query<&Children>) -> Option<u32> {
    roots.get(entity).ok().and_then(Ordered::slot).or_else(|| {
        children
            .iter_descendants(entity)
            .find_map(|child| roots.get(child).ok().and_then(Ordered::slot))
    })
}

/// Gives each model its light's ambient share: the pulse for the one under the cursor, else its
/// plain share by its type's category (`0x631B59`–`0x631C51`, mirrored at `0x62FDE9`), reading
/// `ai::Mind`, dead corpses' `npcs::Stashed`, or `fliers::Flier`, and none for a non-creature
/// object; the hero's 0.3, since heroes 1..=9 have category 3 (`items.pak +0x2E`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn shares(
    mut anchors: ResMut<Anchors>,
    (time, tables): (Res<Time>, Option<Res<crate::drops::Tables>>),
    highlit: Res<Highlit>,
    (models, roots, children): (
        Query<(
            &Ordered,
            Option<&Mind>,
            Option<&crate::npcs::Stashed>,
            Option<&crate::fliers::Flier>,
            Has<crate::hero::Body>,
        )>,
        Query<&Ordered>,
        Query<&Children>,
    ),
) {
    let lit = highlit
        .0
        .map(|entity| entity.and_then(|entity| slot_of(entity, &roots, &children)));
    let pulse = share(time.elapsed().as_millis());
    for (ordered, mind, stashed, flier, is_hero) in &models {
        let Some(slot) = ordered.slot() else {
            continue;
        };
        if lit.contains(&Some(slot)) {
            anchors.light(slot, pulse);
            continue;
        }
        if is_hero {
            anchors.light(slot, CREATURES_PLAIN);
            continue;
        }
        let creature = mind
            .map(|mind| mind.thinks.creature)
            .or_else(|| stashed.map(|stashed| stashed.mind.thinks.creature))
            .or_else(|| flier.map(|flier| flier.kind));
        let category = creature
            .zip(tables.as_deref())
            .map(|(creature, tables)| tables.category(creature));
        anchors.light(slot, plain(category));
    }
}

/// The hover's highlight.
pub struct HoverPlugin;

impl Plugin for HoverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, shares.in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_pulses_from_full_down_to_a_fifth_and_back_every_0_4_s() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        assert!(near(share(0), 1.0));
        assert!(near(share(100), 0.6));
        assert!(near(share(200), 0.2));
        assert!(near(share(300), 0.6));
        assert!(near(share(400), 1.0));
    }

    #[test]
    fn a_creature_is_lit_plainly_at_0_3_and_any_other_model_at_0_8() {
        assert_eq!(plain(Some(3)), 0.3);
        // The dummy (2), the waters' crab and fish (0x20), the chests (4).
        for other in [None, Some(2), Some(0x20), Some(4)] {
            assert_eq!(plain(other), 0.8);
        }
    }

    #[test]
    fn corpses_and_fliers_keep_creature_ambient_share_without_mind() {
        // docs/re/drawing.md, "The models' light" (`0x631B59`–`0x631C51`, `0x62FDE9`): ambient
        // share `0.3` depends on `items.pak +0x2E == 3` regardless of alive/dead state, so dead
        // corpses (`npcs::Stashed`) and weather crows/bats (`fliers::Flier`) stay at `0.3`.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<Anchors>()
            .init_resource::<Highlit>()
            .insert_resource(crate::drops::Tables::of_items(&[
                (76, CREATURES, 0),
                (513, CREATURES, 0),
                (900, 4, 0),
            ]))
            .add_systems(Update, shares);

        let (creature_slot, flier_slot, chest_slot) = {
            let mut anchors = app.world_mut().resource_mut::<Anchors>();
            (
                anchors.claim_slot(),
                anchors.claim_slot(),
                anchors.claim_slot(),
            )
        };
        let mind = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
        let creature = app
            .world_mut()
            .spawn((Ordered::with_slot(creature_slot), mind.clone()))
            .id();
        app.world_mut().spawn((
            Ordered::with_slot(flier_slot),
            crate::fliers::Flier::for_test(513),
        ));
        app.world_mut().spawn(Ordered::with_slot(chest_slot));

        app.update();
        let anchors = app.world().resource::<Anchors>();
        assert_eq!(anchors.light_of(creature_slot), CREATURES_PLAIN);
        assert_eq!(anchors.light_of(flier_slot), CREATURES_PLAIN);
        assert_eq!(anchors.light_of(chest_slot), PLAIN);

        // Creature dies: `Mind` is removed and moved into `npcs::Stashed`; share stays 0.3.
        app.world_mut()
            .entity_mut(creature)
            .remove::<Mind>()
            .insert(crate::npcs::Stashed {
                mind,
                way: crate::crowd::InTheWay::object(None),
                lain: 0.0,
            });
        app.update();
        assert_eq!(
            app.world().resource::<Anchors>().light_of(creature_slot),
            CREATURES_PLAIN
        );
    }

    #[test]
    fn highlit_pulses_both_mounted_foe_and_ridden_horse_and_doors() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ))
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<Anchors>()
            .init_resource::<Highlit>()
            .add_systems(Update, shares);

        let (rider_slot, horse_slot, door_slot) = {
            let mut anchors = app.world_mut().resource_mut::<Anchors>();
            (
                anchors.claim_slot(),
                anchors.claim_slot(),
                anchors.claim_slot(),
            )
        };
        let rider = app.world_mut().spawn(Ordered::with_slot(rider_slot)).id();
        let horse = app.world_mut().spawn(Ordered::with_slot(horse_slot)).id();
        let door = app.world_mut().spawn(Ordered::with_slot(door_slot)).id();

        app.world_mut().resource_mut::<Highlit>().0 = [Some(rider), Some(horse)];
        app.update();
        let anchors = app.world().resource::<Anchors>();
        assert!((anchors.light_of(rider_slot) - 1.0).abs() < 1e-5);
        assert!((anchors.light_of(horse_slot) - 1.0).abs() < 1e-5);
        assert_eq!(anchors.light_of(door_slot), PLAIN);

        app.world_mut().resource_mut::<Highlit>().0 = [Some(door), None];
        app.update();
        let anchors = app.world().resource::<Anchors>();
        assert!((anchors.light_of(door_slot) - 1.0).abs() < 1e-5);
        assert_eq!(anchors.light_of(rider_slot), PLAIN);
        assert_eq!(anchors.light_of(horse_slot), PLAIN);
    }
}
