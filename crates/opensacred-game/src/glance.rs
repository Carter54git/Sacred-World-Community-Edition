//! The Gladiator's 1016's effect (#755; docs/re/arts.md, "The Gladiator's"): while the effect 18
//! holds on the hero, each of its entries counts milliseconds from 1,000, and each time its count
//! passes 1,000 while the hero's list of hostiles holds any ([`crate::crowd::Nearest`]), one
//! creature of that list within `(l + 20)·10` of the hero is struck
//! (`opensacred_rules::arts::glance_due`, `glance_reach`): the first so near, each later one
//! taking its place by a roll of one in three, with the effect's whole value as the damage of one
//! of the four kinds by a roll. The strike is nobody's ([`fight::Burn`], the event 5 of
//! `0x562730` at `0x563310`): it always lands, and kills for nobody, with no experience and no foe
//! made (seen). The hero alone: the original runs it for the local player's creature.

use bevy::prelude::*;
use opensacred_rules::arts::{GLANCE, GLANCE_EVERY, glance_due, glance_reach};

use crate::crowd::Nearest;
use crate::effects::Effects;
use crate::fight::{self, Experience, Health};
use crate::frame::{Playing, Step};
use crate::hero::Body;
use crate::npcs::Dies;
use crate::spawning::Rng;

/// The counts of the hero's effects 18, each in the entry's first word (`+8`), in their order.
#[derive(Component, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the quests' counts (`opensacred_rules::quests::Counts`), which the saves'
// layouts trace by name (#4097); RON writes no names.
#[serde(rename = "GlanceCounts")]
pub(crate) struct Counts(Vec<u32>);

impl bevy::ecs::entity::MapEntities for Counts {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The counts of the hero's glances, which a save keeps (#3765).
impl crate::doings::Saves for Counts {
    type Saved = Counts;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(self.clone())
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// The dice of the strikes' targets and kinds (`0x562730`'s `rand`).
#[derive(Resource)]
struct Dice(Rng);

/// Counts each effect 18 of the hero on, and strikes as each count comes due.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn strike(
    mut commands: Commands,
    time: Res<Time>,
    (experience, nearest): (Res<Experience>, Res<Nearest>),
    mut dice: ResMut<Dice>,
    mut heroes: Query<
        (Entity, &Transform, &Effects, Option<&mut Counts>),
        (With<Body>, Without<Dies>),
    >,
    creatures: Query<(&Transform, &Health), (Without<Body>, Without<Dies>)>,
    mut burns: MessageWriter<fight::Burn>,
) {
    let seconds = time.delta_secs();
    for (hero, at, effects, counts) in &mut heroes {
        let wholes: Vec<i32> = effects
            .timed()
            .iter()
            .filter(|timed| timed.effect.id == GLANCE)
            .map(|timed| timed.effect.whole)
            .collect();
        let Some(mut counts) = counts else {
            if !wholes.is_empty() {
                commands.entity(hero).insert(Counts::default());
            }
            continue;
        };
        // A new effect's count starts at 1,000 (`0x582D50`); the first to go is the oldest.
        let counts = &mut counts.0;
        while counts.len() > wholes.len() {
            counts.remove(0);
        }
        counts.resize(wholes.len(), GLANCE_EVERY);
        if wholes.is_empty() {
            commands.entity(hero).remove::<Counts>();
            continue;
        }
        let here = at.translation.xz();
        let reach = glance_reach(experience.level);
        // The list's living ones, nearest first, each with its distance from the hero now.
        let hostile: Vec<(Entity, f32)> = nearest
            .hostiles
            .iter()
            .filter_map(|&creature| {
                let (at, health) = creatures.get(creature).ok()?;
                (health.current > 0).then(|| (creature, (at.translation.xz() - here).length()))
            })
            .collect();
        for (count, &whole) in counts.iter_mut().zip(&wholes) {
            if !glance_due(count, seconds, !nearest.hostiles.is_empty()) {
                continue;
            }
            // The first within the reach, each later one in its place by one in three.
            let mut target = None;
            for &(creature, distance) in &hostile {
                if distance < reach && (target.is_none() || dice.0.below(3) == 0) {
                    target = Some(creature);
                }
            }
            let Some(target) = target else {
                continue;
            };
            let mut damages = [0.0; 4];
            let kind = usize::try_from(dice.0.below(4)).unwrap_or(0);
            let whole = u16::try_from(whole.clamp(0, 65_534)).unwrap_or(0);
            damages[kind] = f32::from(whole);
            debug!("glance: {hero}'s glance strikes {target} for {damages:?}");
            burns.write(fight::Burn { target, damages });
        }
    }
}

/// The Gladiator's 1016's strikes.
pub struct GlancePlugin;

impl Plugin for GlancePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(crate::seed::dice(4)))
            .add_systems(Update, strike.after(Step::Npcs).in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opensacred_rules::fight::Effect;

    /// A world of the hero bearing a glance of the whole value 12, its count about to come due,
    /// and of creatures of `health` at the distances `at`, of which those of `listed` stand in the
    /// hero's list of hostiles, in its order.
    fn world_of(at: &[f32], listed: &[usize]) -> (App, Entity, Vec<Entity>) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<fight::Burn>()
            .insert_resource(Dice(Rng::of(0, 0, 0)))
            .init_resource::<Experience>()
            .init_resource::<Nearest>()
            .add_systems(Update, strike);
        let world = app.world_mut();
        let mut effects = Effects::default();
        effects.add(
            Effect {
                whole: 12,
                ..Effect::new(GLANCE, 0.0)
            },
            40.0,
        );
        let hero = world
            .spawn((
                Transform::default(),
                Body::standing(),
                effects,
                Counts(vec![GLANCE_EVERY + 1]),
            ))
            .id();
        let health = Health {
            current: 5,
            most: 5,
            level: 1,
        };
        let creatures: Vec<Entity> = at
            .iter()
            .map(|&x| world.spawn((Transform::from_xyz(x, 0.0, 0.0), health)).id())
            .collect();
        world.resource_mut::<Nearest>().hostiles = listed.iter().map(|&i| creatures[i]).collect();
        (app, hero, creatures)
    }

    fn burns(app: &App) -> Vec<fight::Burn> {
        app.world()
            .resource::<Messages<fight::Burn>>()
            .iter_current_update_messages()
            .copied()
            .collect()
    }

    #[test]
    fn a_glance_strikes_from_nobody_the_first_of_the_heros_list_within_its_reach() {
        // docs/re/arts.md, "The Gladiator's", 1016: the first of the hero's list within
        // `(l + 20)·10`; a nearer hostile out of the list is not struck, nor one beyond the reach.
        let reach = glance_reach(Experience::default().level);
        let (mut app, _, creatures) = world_of(&[reach + 50.0, reach - 10.0, 10.0], &[0, 1]);
        app.update();
        let burns = burns(&app);
        assert_eq!(burns.len(), 1, "{burns:?}");
        assert_eq!(burns[0].target, creatures[1]);
        assert_eq!(burns[0].damages.iter().sum::<f32>(), 12.0);
    }

    #[test]
    fn a_glance_waits_with_its_count_while_the_heros_list_is_empty() {
        // `0x563048`: the count starts again only where the list holds any.
        let (mut app, hero, _) = world_of(&[10.0], &[]);
        app.update();
        assert!(burns(&app).is_empty());
        let count = app.world().get::<Counts>(hero).unwrap().0[0];
        assert!(count > GLANCE_EVERY, "{count}");
    }
}
