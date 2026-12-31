//! The hero held: while the hero bears the effect 15 (`opensacred_rules::fight::TIME`), which a
//! creature's flesh to stone or plant cage gives it, the strike, art, cast or pick-up under way
//! plays to its end, and then it stands frozen, its clips paused; its orders are dropped as they
//! come, its walk, its attack, its art and its pick-up, so that it takes up none of them once
//! free (docs/re/ai.md, "The creatures' spells"; docs/re/arts.md, "The spells' lock and their
//! objects' tables"; docs/decisions/arts.md, "The held hero frozen").

use bevy::prelude::*;

use crate::frame::Step;
use crate::hero::{Body, Clips};
use crate::npcs::Dies;

/// The hero while it is held.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HeroHeld;

impl bevy::ecs::entity::MapEntities for HeroHeld {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for HeroHeld {
    type Saved = HeroHeld;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Whether `effects` hold the hero.
fn holds(effects: Option<&crate::effects::Effects>) -> bool {
    effects.is_some_and(|effects| effects.holds(opensacred_rules::fight::TIME))
}

/// Holds the hero while it bears the effect 15, and lets it go after: each frame its walk dropped,
/// and every order given under the hold, an action begun under it among them; the strike, art,
/// cast or pick-up under way as the hold came played to its end, its attack ending with its
/// strike (docs/re/arts.md, "The spells' lock and their objects' tables"); its clips paused once
/// none is under way (docs/decisions/arts.md, "The held hero frozen"), and resumed once the effect
/// ends.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn hold(
    mut commands: Commands,
    clips: Option<Res<Clips>>,
    mut heroes: Query<
        (
            Entity,
            &mut Body,
            Option<&crate::effects::Effects>,
            Has<HeroHeld>,
            (
                Option<&mut crate::attack::Attack>,
                Option<Ref<crate::attack::Striking>>,
                Option<Ref<crate::making::Playing>>,
                Option<Ref<crate::pickup::Picking>>,
            ),
        ),
        Without<Dies>,
    >,
    mut players: Query<&mut AnimationPlayer>,
) {
    let mut player = clips
        .as_ref()
        .and_then(|clips| clips.player)
        .and_then(|player| players.get_mut(player).ok());
    for (hero, mut body, effects, was, (attack, striking, playing, picking)) in &mut heroes {
        let held = holds(effects);
        if held {
            if !was {
                info!("hero_held: the hero is held");
                commands.entity(hero).insert(HeroHeld);
            }
            body.stop();
            // An action under way as the hold came plays on; one begun since is an order given
            // under it.
            let under_way = |added: bool| !(was && added);
            let striking = striking.is_some_and(|striking| under_way(striking.is_added()));
            let playing = playing.is_some_and(|playing| under_way(playing.is_added()));
            let picking = picking.is_some_and(|picking| under_way(picking.is_added()));
            let mut dropped = commands.entity(hero);
            dropped.remove::<(crate::pickup::Picks, crate::signposts::Reads)>();
            match attack {
                Some(mut attack) if striking => attack.ends_with_strike(),
                _ => {
                    dropped.remove::<(crate::attack::Attack, crate::attack::Striking)>();
                }
            }
            if !playing {
                dropped.remove::<(crate::making::Making, crate::making::Playing)>();
            }
            if !picking {
                dropped.remove::<crate::pickup::Picking>();
            }
            if !(striking || playing || picking)
                && let Some(player) = player.as_mut()
            {
                player.pause_all();
            }
        } else if was {
            info!("hero_held: the hero is free again");
            commands.entity(hero).remove::<HeroHeld>();
            if let Some(player) = player.as_mut() {
                player.resume_all();
            }
        }
    }
}

/// The hero held.
pub struct HeroHeldPlugin;

impl Plugin for HeroHeldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            hold.before(crate::hero::take_orders)
                .after(crate::hero::steer)
                .in_set(Step::HeroMove),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An order to make the Gladiator's jump 1003 at `target`.
    fn making(target: Entity) -> crate::making::Making {
        crate::making::Making {
            art: 1003,
            target,
            point: None,
            level: None,
        }
    }

    /// The stone's effect 15 for 17 s.
    fn stoned() -> crate::effects::Effects {
        let stone = opensacred_rules::fight::Effect {
            id: opensacred_rules::fight::TIME,
            whole: 0,
            value: 0.0,
            art: u32::from(opensacred_rules::spells::STONE),
            level: 0,
        };
        let mut effects = crate::effects::Effects::default();
        effects.add(stone, 17.0);
        effects
    }

    #[test]
    fn the_stone_lets_the_strike_under_way_end_then_stills_the_hero() {
        // docs/re/arts.md, "The spells' lock and their objects' tables" (#5453): the strike under
        // way plays to its end, its hit landing, no strike after it; then the hero stands still
        // (docs/decisions/arts.md, "The held hero frozen").
        let mut app = App::new();
        app.add_systems(Update, hold);
        let world = app.world_mut();
        let player = world.spawn(AnimationPlayer::default()).id();
        world.insert_resource(Clips::played_by(player));
        if let Some(mut player) = world.get_mut::<AnimationPlayer>(player) {
            player.start(AnimationNodeIndex::new(5));
        }
        let foe = world.spawn_empty().id();
        let hero = world
            .spawn((
                Body::standing(),
                stoned(),
                crate::attack::Attack::ordered(foe),
                crate::attack::Striking::stand_in(),
                crate::pickup::Picks::of(foe),
            ))
            .id();
        app.update();
        let world = app.world();
        assert!(world.get::<HeroHeld>(hero).is_some());
        assert!(world.get::<crate::attack::Striking>(hero).is_some());
        let attack = world.get::<crate::attack::Attack>(hero);
        assert!(attack.is_some_and(crate::attack::Attack::ends));
        // The walk to an item is an order dropped.
        assert!(world.get::<crate::pickup::Picks>(hero).is_none());
        let paused = |app: &App| {
            app.world()
                .get::<AnimationPlayer>(player)
                .is_some_and(AnimationPlayer::all_paused)
        };
        assert!(!paused(&app));
        // An art begun under the hold is an order given under it: dropped.
        app.world_mut()
            .entity_mut(hero)
            .insert((making(foe), crate::making::Playing::stand_in(foe)));
        app.update();
        assert!(app.world().get::<crate::making::Playing>(hero).is_none());
        assert!(app.world().get::<crate::making::Making>(hero).is_none());
        assert!(app.world().get::<crate::attack::Striking>(hero).is_some());
        // The strike over, its attack with it (`attack::engage`), the hero stands still.
        app.world_mut()
            .entity_mut(hero)
            .remove::<(crate::attack::Attack, crate::attack::Striking)>();
        app.update();
        assert!(paused(&app));
    }

    #[test]
    fn a_hold_lets_the_art_under_way_end_and_drops_one_not_begun() {
        let mut app = App::new();
        app.add_systems(Update, hold);
        let foe = app.world_mut().spawn_empty().id();
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                stoned(),
                making(foe),
                crate::making::Playing::stand_in(foe),
            ))
            .id();
        app.update();
        app.update();
        let world = app.world();
        assert!(world.get::<crate::making::Making>(hero).is_some());
        assert!(world.get::<crate::making::Playing>(hero).is_some());
        // An order to make an art not yet under way is dropped.
        let ordered = app
            .world_mut()
            .spawn((Body::standing(), stoned(), making(foe)))
            .id();
        app.update();
        assert!(app.world().get::<crate::making::Making>(ordered).is_none());
    }

    #[test]
    fn the_stone_holds_the_hero_dropping_its_orders_until_it_ends() {
        let mut app = App::new();
        app.add_systems(Update, hold);
        let mut body = Body::standing();
        body.send(Vec3::X);
        let hero = app.world_mut().spawn((body, stoned())).id();
        app.update();
        let world = app.world();
        assert!(world.get::<HeroHeld>(hero).is_some());
        assert!(!world.get::<Body>(hero).is_some_and(Body::ordered));
        // An order given while held is dropped as it comes.
        let send = |app: &mut App| {
            if let Some(mut body) = app.world_mut().get_mut::<Body>(hero) {
                body.send(Vec3::Z);
            }
        };
        send(&mut app);
        app.update();
        assert!(!app.world().get::<Body>(hero).is_some_and(Body::ordered));
        // The effect over, it is free, and an order stands.
        if let Some(mut effects) = app.world_mut().get_mut::<crate::effects::Effects>(hero) {
            effects.remove(opensacred_rules::fight::TIME);
        }
        app.update();
        send(&mut app);
        app.update();
        let world = app.world();
        assert!(world.get::<HeroHeld>(hero).is_none());
        assert!(world.get::<Body>(hero).is_some_and(Body::ordered));
    }
}
