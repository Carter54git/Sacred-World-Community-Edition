//! The arms that the heroes' arts change. The Seraphim's 1018 and 1019 (#754, #2211;
//! docs/re/arts.md, "The Seraphim's", "The hands as the effects come and go"): as her effect
//! [`arts::BFG`] comes her hands take the item [`arts::BFG_ITEM`] alone, with its values, its model
//! and the clips of its class (the adder `0x582D50`), and as [`arts::RAILGUN`] comes they hold
//! nothing, each weapon in them, that staff too, bursting into sparks of its shape (its case 17's
//! objects 856, `0x556A30`); as either ends, the weapon set's change inside the taker's call puts
//! her set's items back (`0x586D80`, `0x6E1923`–`0x6E19E9`), whatever the other. The hero's own arms are made anew as the items in its hands change, a weapon set chosen or
//! a weapon hurled out of its hand ([`Maker`], [`Rearm`], #1348, #4029).

use bevy::prelude::*;
use opensacred_rules::arts;
use opensacred_rules::fight::{combat_with, regeneration_with};

use crate::effects::Effects;
use crate::equipment::Worn;
use crate::fight::{self, Base, Combat, Experience, Holding, Regenerates, Rules};
use crate::forms::Form;
use crate::game::AppState;
use crate::hero::{self, Body, GameSpeed, Hero};

/// What the hero holds: its form for the class of the items in its hands (their clips, its
/// size), their models, their values for its fight, its weapons' sounds and its blade.
#[derive(Clone, Debug)]
pub struct Arms {
    pub form: Form,
    pub held: Vec<crate::npcs::Held>,
    pub holds: fight::Holds,
    pub armed: crate::sfx::Armed,
    pub blade: Option<crate::making::Blade>,
}

/// The hero's own arms, those of the Seraphim's effects [`arts::BFG`] and [`arts::RAILGUN`], the
/// effect whose arms it bears, none for its own, and how many of the two effects its arms were last
/// made for ([`bear`]).
#[derive(Resource)]
pub struct Arsenal {
    own: Arms,
    bfg: Option<Arms>,
    bolts: Option<Arms>,
    borne: Option<u32>,
    seen: [usize; 2],
}

impl Arsenal {
    pub fn new(own: Arms) -> Self {
        Self {
            own,
            bfg: None,
            bolts: None,
            borne: None,
            seen: [0; 2],
        }
    }

    /// Whether the effect [`arts::BFG`]'s staff is in the hero's right hand, by which its shots
    /// loose that effect's bolt (`0x556F50(13)` at `0x4DE38C`, `opensacred_rules::arts::Bolt::fired`).
    pub fn staff(&self) -> bool {
        self.borne == Some(arts::BFG)
    }

    /// The effect whose arms the hero currently bears ([`arts::BFG`] or [`arts::RAILGUN`]), or
    /// `None` when holding the selected weapon set (`0x555E00`, `0x556A30`).
    pub fn borne(&self) -> Option<u32> {
        self.borne
    }

    /// Creates a minimal arsenal bearing `borne`, for tests of systems that inspect [`Self::borne`].
    #[cfg(test)]
    pub(crate) fn test_borne(borne: Option<u32>) -> Self {
        let own = Arms {
            form: Form {
                creature: 0,
                model: String::new(),
                clips: crate::forms::Clips::default(),
                base: Base(opensacred_rules::fight::Base::default()),
                speeds: [0, 0],
                size: 0,
                armed: true,
            },
            held: Vec::new(),
            holds: fight::Holds::default(),
            armed: crate::sfx::Armed {
                class: 0,
                weapon: None,
                kind: None,
                gun: false,
            },
            blade: None,
        };
        Self {
            borne,
            ..Self::new(own)
        }
    }

    /// Switches which effect's arms this test arsenal bears.
    #[cfg(test)]
    pub(crate) fn set_borne(&mut self, borne: Option<u32>) {
        self.borne = borne;
    }

    /// The Seraphim's, with the arms of her effect [`arts::BFG`].
    pub fn with_bfg(self, bfg: Arms) -> Self {
        Self {
            bfg: Some(bfg),
            ..self
        }
    }

    /// The Seraphim's, with her arms of empty hands, those of her effect [`arts::RAILGUN`].
    pub fn with_bolts(self, bolts: Arms) -> Self {
        Self {
            bolts: Some(bolts),
            ..self
        }
    }
}

/// What makes the hero's arms anew as the items in its hands change, a weapon set chosen (#1348;
/// `0x6E1690`): its model, its motions' presets, its type and record, the clips' hit fractions and
/// points, the items its template wears besides those in its hands, and the items' records'
/// words, of which an item in its hands takes its values.
#[derive(Resource, Clone)]
pub struct Maker {
    pub assets: std::path::PathBuf,
    pub model: String,
    pub presets: [&'static str; 3],
    pub kind: u32,
    pub record: opensacred_data::tables::Creature,
    pub hits: std::collections::HashMap<String, [f32; 2]>,
    pub points: std::collections::HashMap<String, Vec<f32>>,
    pub worn: Vec<opensacred_data::heroes::Worn>,
    pub words: std::collections::HashMap<u32, Vec<u16>>,
}

impl Maker {
    /// The hero's arms with the items of `hands` in its hands, each of its type and of the item
    /// maker's values where it has some, else of its record's (#1349), in the hand of its weapon
    /// set's half, the half 0 the left and the half 1 the right (`0x6E1690`, #3964), its
    /// template's other items worn as ever; and the class of what it holds, by which it picks its
    /// clips (`0x546F80`).
    pub fn arms(
        &self,
        npcs: &crate::npcs::Npcs,
        hands: &[(u8, u32, Option<fight::ItemValues>)],
    ) -> (u8, Arms) {
        let worn: Vec<opensacred_data::heroes::Worn> = self
            .worn
            .iter()
            .cloned()
            .chain(
                hands
                    .iter()
                    .map(|&(half, item, _)| opensacred_data::heroes::Worn {
                        id: 0,
                        item,
                        words: self.words.get(&item).cloned().unwrap_or_default(),
                        socketed: Vec::new(),
                        name: 0,
                        half: Some(half),
                    }),
            )
            .collect();
        let valued: Vec<Option<fight::ItemValues>> = self
            .worn
            .iter()
            .map(|_| None)
            .chain(hands.iter().map(|&(_, _, values)| values))
            .collect();
        let (class, held) = npcs.hero_gear(&worn);
        let holds = npcs.hero_holds_valued(&worn, &valued);
        let clips = crate::game::clips_of(
            &self.assets,
            &self.model,
            self.presets,
            (self.kind, class, holds.gun),
            &self.hits,
            &self.points,
        );
        let arms = Arms {
            form: Form {
                creature: self.kind,
                model: self.model.clone(),
                clips,
                base: Base::of(&self.record),
                speeds: self.record.speed,
                size: opensacred_rules::minds::size(self.kind, class != 0),
                armed: true,
            },
            held,
            holds,
            armed: npcs.hero_armed(&worn),
            blade: npcs.hero_blade(&worn),
        };
        (class, arms)
    }
}

/// The hero's arms by the items now in its hands, a weapon set chosen (#1348).
#[derive(Message, Clone, Debug)]
pub struct Rearm(pub Arms);

/// What of the hero its arms change.
type Wearer<'a> = (
    Entity,
    &'a Base,
    &'a Effects,
    Mut<'a, Combat>,
    Mut<'a, Regenerates>,
    Option<Mut<'a, hero::Size>>,
    Option<&'a Worn>,
    Option<&'a Holding>,
);

/// Gives the hero `arms`: its items' models and clips, the values of what it holds and of what
/// it wears in the equipment window (#1290), its size, and its values made anew with them, its
/// pace and speeds with them.
fn wear(
    arms: Arms,
    commands: &mut Commands,
    hero: &mut Hero,
    assets: &AssetServer,
    (experience, rules, speed): (&Experience, &Rules, &GameSpeed),
    (body, base, effects, mut combat, mut regenerates, size, worn, held): Wearer,
) {
    let mut holds = arms.holds;
    holds
        .items
        .extend(worn.into_iter().flat_map(|worn| worn.0.iter().cloned()));
    // The sets' bonuses kept, which `equipment::refit` makes anew as the hands' items change, and
    // the seat on a mount, which it sets as the hero mounts and gets off.
    holds.sets = held.map(|held| held.0.sets.clone()).unwrap_or_default();
    holds.mounted = held.is_some_and(|held| held.0.mounted);
    // And the art of the bar's right selected slot, which `effects::refit_hero` sets.
    holds.art = held.and_then(|held| held.0.art);
    debug!("arsenal: the hero holds {:?}", arms.held);
    hero.held = arms.held;
    hero.armed = arms.armed;
    hero.blade = arms.blade;
    // The blade of the hurled blades, which the hero's body carries (`hero::spawn`).
    match arms.blade {
        Some(blade) => {
            commands.entity(body).insert(blade);
        }
        None => {
            commands.entity(body).remove::<crate::making::Blade>();
        }
    }
    hero.wear(&arms.form, assets);
    match size {
        Some(mut size) => size.0 = arms.form.size,
        None => {
            commands.entity(body).insert(hero::Size(arms.form.size));
        }
    }
    let level = experience.level;
    let skills = fight::hero_skills(base, level, &holds);
    let list = effects.list();
    *combat = Combat(combat_with(
        base,
        level,
        holds.clone(),
        &skills,
        &list,
        rules,
    ));
    regenerates.value = regeneration_with(base, level, &skills, &list, rules);
    commands.entity(body).insert(Holding(holds));
    hero.set_speeds(
        arms.form.speeds,
        speed.0,
        combat.pace_factor_for(base.id, &list, rules),
    );
}

/// How many effects [`arts::BFG`] and [`arts::RAILGUN`] `effects` holds, a second of one added as
/// it comes again.
fn counts(effects: &Effects) -> [usize; 2] {
    [arts::BFG, arts::RAILGUN].map(|id| {
        effects
            .timed()
            .iter()
            .filter(|timed| timed.effect.id == id)
            .count()
    })
}

/// The arms that the hero bears after its effects change from the counts `seen` to `now`
/// ([`counts`]), the effect whose arms they are, none for its own, `borne` before: the effect
/// [`arts::RAILGUN`]'s empty hands as one comes, else [`arts::BFG`]'s staff as one comes, else
/// its own as the last of either goes, else as they were (`0x582D50`, `0x586D80`).
fn borne_after(seen: [usize; 2], now: [usize; 2], borne: Option<u32>) -> Option<u32> {
    let came = |at: usize| now[at] > seen[at];
    let went = |at: usize| now[at] == 0 && seen[at] > 0;
    if came(1) {
        Some(arts::RAILGUN)
    } else if came(0) {
        Some(arts::BFG)
    } else if went(0) || went(1) {
        None
    } else {
        borne
    }
}

/// The dice of the weapons' sparks (`rand()`).
#[derive(Resource)]
struct Sparks(crate::spawning::Rng);

impl Default for Sparks {
    fn default() -> Self {
        Self(crate::seed::dice(0x856))
    }
}

/// Bursts each weapon in the hero's hands into sparks of its shape as its effect
/// [`arts::RAILGUN`] comes, before [`bear`] takes the weapons out of its hands: the adder's case
/// 17 (`0x582D50`) makes an object 856 of the variant 2 at each, whose start takes every
/// `⌊V/500⌋`th vertex of the item's model as last drawn (`0x767FB0`,
/// `opensacred_rules::particles::{vertex_picks_at_most, vertex_sparks}`), drawn over the hero's model and
/// depth tested against it, as the original tests them at the weapon's vertices
/// ([`crate::puffs::spawn_over`]; docs/re/effects.md, "The level-up's sparks" and
/// "The bolts' bursts over her figure").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn shatter(
    mut commands: Commands,
    arsenal: Option<Res<Arsenal>>,
    bodies: Query<(Entity, &Effects, &GlobalTransform), (With<Body>, Changed<Effects>)>,
    weapons: Query<(Entity, &crate::models::OrderedWith), With<crate::npcs::Wielded>>,
    (shapes, meshes): (crate::vertices::ModelPoints, Res<Assets<Mesh>>),
    mut dice: ResMut<Sparks>,
) {
    let Some(arsenal) = arsenal else {
        return;
    };
    if arsenal.bolts.is_none() {
        return;
    }
    for (body, effects, at) in &bodies {
        if counts(effects)[1] <= arsenal.seen[1] {
            continue;
        }
        let origin = at.translation();
        for (weapon, _) in weapons.iter().filter(|(_, with)| with.0 == body) {
            let points: Vec<[f32; 3]> = shapes
                .picked(weapon, &meshes)
                .into_iter()
                .map(|point| crate::puffs::local(point, origin))
                .collect();
            if points.is_empty() {
                continue;
            }
            debug!(
                "arsenal: the weapon {weapon} bursts into {} sparks",
                points.len()
            );
            crate::puffs::spawn_over(
                &mut commands,
                opensacred_rules::particles::vertex_sparks(
                    &points,
                    opensacred_rules::particles::WEAPON_SPARKS,
                    &mut dice.0,
                ),
                origin,
                body,
            );
        }
    }
}

/// Gives the hero the arms of its effect [`arts::BFG`] or [`arts::RAILGUN`] as the effect comes,
/// and its own back as either goes ([`borne_after`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn bear(
    mut commands: Commands,
    arsenal: Option<ResMut<Arsenal>>,
    mut hero: ResMut<Hero>,
    assets: Res<AssetServer>,
    (experience, rules, speed): (Res<Experience>, Res<Rules>, Res<GameSpeed>),
    mut bodies: Query<
        (
            Entity,
            &Base,
            &Effects,
            &mut Combat,
            &mut Regenerates,
            Option<&mut hero::Size>,
            Option<&Worn>,
            Option<&Holding>,
        ),
        (With<Body>, Changed<Effects>),
    >,
) {
    let Some(mut arsenal) = arsenal else {
        return;
    };
    if arsenal.bfg.is_none() && arsenal.bolts.is_none() {
        return;
    }
    for wearer in &mut bodies {
        let now = counts(wearer.2);
        let wanted = borne_after(arsenal.seen, now, arsenal.borne).filter(|&effect| match effect {
            arts::BFG => arsenal.bfg.is_some(),
            _ => arsenal.bolts.is_some(),
        });
        arsenal.seen = now;
        if wanted == arsenal.borne {
            continue;
        }
        let arms = match wanted {
            Some(arts::BFG) => arsenal.bfg.clone(),
            Some(_) => arsenal.bolts.clone(),
            None => None,
        }
        .unwrap_or_else(|| arsenal.own.clone());
        arsenal.borne = wanted;
        info!("arsenal: the hero bears the arms of the effect {wanted:?}");
        wear(
            arms,
            &mut commands,
            &mut hero,
            &assets,
            (&experience, &rules, &speed),
            wearer,
        );
    }
}

/// Gives the hero the arms of the items now in its hands (#1348), its own from then on; the arms
/// of its effect [`arts::BFG`] or [`arts::RAILGUN`] hold on until it ends, the new arms coming
/// then. A hero that has had no effect yet has none.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn rearm(
    mut commands: Commands,
    mut rearms: MessageReader<Rearm>,
    mut arsenal: Option<ResMut<Arsenal>>,
    (mut hero, mut forms): (ResMut<Hero>, Option<ResMut<crate::forms::Forms>>),
    assets: Res<AssetServer>,
    (experience, rules, speed): (Res<Experience>, Res<Rules>, Res<GameSpeed>),
    mut bodies: Query<
        (
            Entity,
            &Base,
            Option<&Effects>,
            &mut Combat,
            &mut Regenerates,
            Option<&mut hero::Size>,
            Option<&Worn>,
            Option<&Holding>,
        ),
        With<Body>,
    >,
) {
    let none = Effects::default();
    for Rearm(arms) in rearms.read() {
        debug!(
            "arsenal: the hero's arms made anew, {} items shown",
            arms.held.len()
        );
        if let Some(arsenal) = arsenal.as_deref_mut() {
            arsenal.own = arms.clone();
            if arsenal.borne.is_some() {
                continue;
            }
        }
        // The Vampiress's day's form takes the new arms, and by night she keeps her night's
        // model and claws (#2532).
        let put_on = match forms.as_deref_mut() {
            Some(forms) => Arms {
                form: forms.rearmed(arms.form.clone()),
                ..arms.clone()
            },
            None => arms.clone(),
        };
        for (body, base, effects, combat, regenerates, size, worn, holding) in &mut bodies {
            wear(
                put_on.clone(),
                &mut commands,
                &mut hero,
                &assets,
                (&experience, &rules, &speed),
                (
                    body,
                    base,
                    effects.unwrap_or(&none),
                    combat,
                    regenerates,
                    size,
                    worn,
                    holding,
                ),
            );
        }
    }
}

/// Takes the arsenal back with the game.
fn leave(mut commands: Commands) {
    commands.remove_resource::<Arsenal>();
    commands.remove_resource::<Maker>();
}

pub struct ArsenalPlugin;

impl Plugin for ArsenalPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Rearm>()
            .init_resource::<Sparks>()
            .add_systems(
                Update,
                (shatter, bear, rearm)
                    .chain()
                    .in_set(crate::frame::Step::HeroSpawn),
            )
            .add_systems(OnExit(AppState::InGame), leave);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_hands_take_the_arms_of_the_effect_that_came_last_and_her_own_as_either_goes() {
        // docs/re/arts.md, "The hands as the effects come and go" (#5373).
        let (bfg, bolts) = (Some(arts::BFG), Some(arts::RAILGUN));
        assert_eq!(borne_after([0, 0], [1, 0], None), bfg);
        // The effect 17 coming while 16 holds takes the staff out of her hands.
        assert_eq!(borne_after([1, 0], [1, 1], bfg), bolts);
        // Its end gives her her own, the staff staying out while 16 holds on.
        assert_eq!(borne_after([1, 1], [1, 0], bolts), None);
        // The effect 16 coming again puts the staff in her hand; its end gives her her own.
        assert_eq!(borne_after([0, 1], [1, 1], bolts), bfg);
        assert_eq!(borne_after([1, 1], [0, 1], bfg), None);
        // A second 17 while one holds empties her hands again; nothing coming or going keeps
        // them, nor one of two going.
        assert_eq!(borne_after([0, 1], [0, 2], None), bolts);
        assert_eq!(borne_after([1, 1], [1, 1], bfg), bfg);
        assert_eq!(borne_after([2, 0], [1, 0], None), None);
        assert_eq!(borne_after([2, 0], [1, 0], bfg), bfg);
    }
}
