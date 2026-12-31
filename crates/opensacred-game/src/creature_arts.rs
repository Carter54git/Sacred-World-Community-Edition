//! The heroes' weapon arts that the fight's specials order creatures to make (#2564; docs/re/ai.md,
//! "The Underworld's bosses' specials"): the ice elf champion's `Attacke` and `Hardhit` of the
//! Dark Elf (1067, 1066), the hell golems' `Attacke` of the Gladiator (1059), the queens' of the
//! mark `0x217` (1067), and the ice druid's BFG and energy bolts of the Seraphim (1018, 1019).
//!
//! The ice druid's arts (#2899, [`give`], [`at_range`]): its own clip, the slot 154, at the rate
//! 1.0, the BFG's charge at its hand as it starts, and at the art's point the effect 16 or 17 of
//! its level in play on itself, the energy bolts' sights at its hands with 17's, and the art
//! ends; while either effect holds it fights at range as an archer, its shots its bolts
//! (`npcs::Strikes::bolts`).
//!
//! The order (the AI's state 11, `0x4FD0F0`) takes the action of the arts of the hero whose
//! executor the creature's type has (`opensacred_rules::casts::executor`, `0x5500D0`): its clip
//! is the slot of that class's art for what the creature holds (`opensacred_rules::arts::action`),
//! the hell golems' and the minimummies' `Attacke` their own (`casts::attacke_slot`, #3428),
//! of the creature's own model (its `*_SPECIAL_MULTI_*` and `*_SPECIAL_HHIT_*`), played once at
//! its attack speed, or at the rate 1.0 of the generic `Hardhit` 1001 and `Attacke` 1002 (#4601);
//! its level in play `⌊L/5⌋ + 1`, times the balance's factor for a boss or a
//! champion (`0x580A10`), and its strikes carry the art's factor at that level, halved for two
//! blades (`0x4EA3F0`). An `Attacke` strikes its target at each of its clip's hit points while
//! the target stands within the two creatures' reach and 45; a `Hardhit` once, at its clip's hit
//! point or its half, whatever the distance (docs/re/arts.md, "An art in a strike"). A kick
//! ([`kick`], #4600) strikes once at its clip's point and may knock a creature back, never the
//! player's hero (docs/re/arts.md, "The other classes' kicks").
//!
//! The minimummy bosses' daggers (#2575, the Gladiator's hurled blades 1013 of a creature): a
//! volley of the dagger in its hand and 2 to 4 more ([`Volley`]), each thrown a while after it
//! takes it, flying on the arc of a creature's throw, which strikes its target alone, a player,
//! and is gone; a fresh dagger in its hand as each strikes or ends, while the volley lasts
//! (`0x4D93C1`, the runner `0x4FE870`).
//!
//! The brain-footers' stare (#2567, [`stare`]): its beam and its sound, the hero's arts and combos
//! further from ready and their regeneration frozen, and its target's sight burning. A dryad's
//! leap by the art 1003 (#2566, [`Leaps`]): its clip, its flight to its point and its mark as its
//! art is over; it strikes nothing.

use bevy::prelude::*;
use opensacred_rules::arts::{self, ArtClip, Style};
use opensacred_rules::{casts, minds};

use crate::ai::Mind;
use crate::fight::{self, Health};
use crate::npcs::{self, ArtHit, ScriptClip};

/// A creature ordered to make the weapon art `art` at `target` (the AI's state 11), which
/// [`start`] takes up.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ordered {
    pub art: u16,
    #[serde(with = "crate::names::required")]
    pub target: Entity,
}

impl bevy::ecs::entity::MapEntities for Ordered {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// A creature's order to make an art, which a save keeps with its target by its name (#3766), a
/// target that the load finds not none's, as a target gone in play.
impl crate::doings::Saves for Ordered {
    type Saved = Ordered;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A creature making a weapon art: its target, its style, its level in play and the factor its
/// strikes carry, while its clip plays ([`ScriptClip::art`]), and what a boon gives it at its
/// point ([`ScriptClip::boon`]).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Makes {
    #[serde(with = "crate::names::required")]
    target: Entity,
    /// The art it makes, by which a kick knocks and sparks ([`kick`]); 0 in a save that kept
    /// none, whose kick strikes alone.
    #[serde(default)]
    art: u16,
    style: Style,
    level: u32,
    factor: f32,
    boon: Option<(u16, arts::Boon)>,
}

impl Makes {
    /// The art it makes, 0 in a save that kept none.
    pub(crate) fn art(&self) -> u16 {
        self.art
    }

    /// Whether an order to walk is lost and strike reactions are spared while it makes its art:
    /// the maker's `+0x200` bit `0x10` (`0x52EE6B`, `0x534FB2`, `arts::holds_bit`), which the ice
    /// druid's BFG and energy bolts hold to their end and the arts of strikes (1059, 1066, 1067)
    /// never set, whatever their acts (#4156).
    pub(crate) fn bars_walks(&self) -> bool {
        self.boon
            .as_ref()
            .is_some_and(|&(art, _)| arts::holds_bit(art, 0))
    }

    /// A creature making the art `art` at `target`, as a boon when `boon` is true, for other
    /// modules' tests.
    #[cfg(test)]
    pub(crate) fn for_test(art: u16, target: Entity, boon: bool) -> Self {
        Self {
            target,
            art,
            style: if boon { Style::Bolts } else { Style::Attacke },
            level: 1,
            factor: 1.0,
            boon: boon.then_some((
                art,
                arts::Boon {
                    point: 0.5,
                    effects: Vec::new(),
                    starts: Vec::new(),
                    replaces: Vec::new(),
                    clears: Vec::new(),
                    ends: true,
                },
            )),
        }
    }
}

impl bevy::ecs::entity::MapEntities for Makes {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// A creature's art in course, which a save keeps with its target by its name (#3766), a target
/// that the load finds not none's, as a target gone in play; its clip, the scripts' clip, plays
/// anew at a load ([`crate::npcs::SavedScriptClip`]).
impl crate::doings::Saves for Makes {
    type Saved = Makes;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(self.clone())
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Starts each order: the class's slot of the art for what the creature holds, played once; a
/// bow art with a ranged weapon in hand its shot of the art's own arrows ([`bow_shot`]); an art
/// the game cannot make so (another art with a bow, a type of no executor, a boon that takes
/// effects off or gives them as it starts) is dropped. A boon's clip plays at its action's rate
/// where that is fixed, the BFG's charge showing at the creature's hand as it starts.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query takes its components one by one"
)]
fn start(
    mut commands: Commands,
    mut ordered: Query<
        (
            Entity,
            &Ordered,
            &mut Mind,
            Option<&fight::Ranked>,
            Option<&npcs::Arms>,
            Option<&mut Transform>,
        ),
        Without<npcs::Dies>,
    >,
    places: Query<&GlobalTransform>,
    (arts_tables, rules, mut dice, mut lines, mut made): (
        Option<Res<crate::arts::HeroArts>>,
        Res<fight::Rules>,
        ResMut<ClipDice>,
        MessageWriter<crate::voices::Speak>,
        MessageWriter<crate::events::Made>,
    ),
) {
    for (entity, order, mut mind, rank, arms, transform) in &mut ordered {
        commands.entity(entity).remove::<Ordered>();
        let (Some(kind), Some(style)) = (casts::executor(mind.creature), arts::style(order.art))
        else {
            continue;
        };
        // With a ranged weapon in hand a bow art is a shot of the art's own arrows, the
        // action 5 with the projectile `+0x18E` (`0x4DCB80`): a dryad's far art
        // (docs/re/fight.md, "The shots' chain", #4930).
        if arms.is_some_and(npcs::Arms::ranged)
            && let Some(record) = arts_tables.as_deref().and_then(|tables| {
                tables
                    .tables
                    .weapon_arts
                    .iter()
                    .find(|record| record.id == order.art)
            })
        {
            let rank = rank.map_or(fight::Rank::Common, |rank| rank.0);
            let level = rules.creature_spell_level(mind.level, rank);
            if let Some(special) = bow_shot(record, level) {
                let (here, there) = (places.get(entity), places.get(order.target));
                let d = match (here, there) {
                    (Ok(here), Ok(there)) => {
                        (there.translation() - here.translation()).xz().length()
                    }
                    _ => 0.0,
                };
                if let (Some(mut transform), Ok(here), Ok(there)) = (transform, here, there) {
                    transform.rotation =
                        crate::hero::facing(there.translation() - here.translation());
                }
                // Its clip's rate is its chain's as it starts; a start far from its target
                // raises the next shot's.
                let chain = mind.chain();
                let raised = mind.starts_shot(d);
                debug!(
                    "creature_arts: {entity} shoots {} at {} from {d:.0} (the level {level}), its \
                     chain {chain:.1}{}",
                    order.art,
                    order.target,
                    if raised { ", raised" } else { "" }
                );
                // A shot speaks (`0x4DF06C`, #711).
                lines.write(crate::voices::Speak {
                    speaker: entity,
                    group: crate::voices::ATTACK,
                });
                made.write(crate::events::Made {
                    maker: entity,
                    art: order.art,
                    level,
                });
                commands
                    .entity(entity)
                    .remove::<(npcs::Walk, npcs::Strikes)>()
                    .insert(
                        npcs::Strikes::shot(order.target, dice.0.below(SHOT_CLIPS), chain)
                            .special(special),
                    );
                continue;
            }
        }
        let class = arms.map_or(0, npcs::Arms::class);
        let Some(action) = arts::action(kind, style, class) else {
            continue;
        };
        let slot = match action.clip {
            ArtClip::Slot(slot) => slot,
            ArtClip::Attack => crate::motions::Slots::attack_slot(class),
        };
        // The ice druid's own clip of the Seraphim's arts (`0x506017`, `0x506137`), and the hell
        // golems' and the minimummies' of the Gladiator's `Attacke` (`0x502667`, #3428).
        let slot = casts::ice_druids_slot(mind.creature, order.art)
            .or_else(|| casts::attacke_slot(mind.creature, class, order.art, &mut dice.0))
            .unwrap_or(slot);
        let rank = rank.map_or(fight::Rank::Common, |rank| rank.0);
        let level = rules.creature_spell_level(mind.level, rank);
        let record = arts_tables.as_deref().and_then(|tables| {
            tables
                .tables
                .weapon_arts
                .iter()
                .find(|record| record.id == order.art)
        });
        let factor = record.map_or(1.0, |record| {
            arts::held_factor(arts::factor(record, level), class == 8)
        });
        // The Seraphim's 1018 and 1019 give their effects at their point (`0x5038F0`), as the
        // hero's boons do.
        let boon = match style {
            Style::Boon | Style::Bolts => {
                let Some(boon) = record
                    .and_then(|record| arts::boon(record, level, 1.0))
                    .filter(|b| {
                        b.clears.is_empty() && b.starts.is_empty() && b.replaces.is_empty()
                    })
                else {
                    continue;
                };
                Some((order.art, boon))
            }
            _ => None,
        };
        debug!(
            "creature_arts: {entity} makes {} at {} (the slot {slot}, the level {level})",
            order.art, order.target
        );
        let clip = match &boon {
            Some((_, boon)) => {
                ScriptClip::boon(slot, action.fixed.then_some(action.rate), boon.point)
            }
            // A kick strikes once at its point, where its class's executor has one (#4600).
            None => match (style, arts::kick_point(kind, class)) {
                (Style::Kick, Some(point)) => {
                    ScriptClip::kick(slot, action.fixed.then_some(action.rate), point)
                }
                _ => ScriptClip::art(
                    slot,
                    style == Style::Hardhit,
                    action.fixed.then_some(action.rate),
                ),
            },
        };
        // Its executor turns it to its target at once as the art starts, on foot, the type 701's
        // `Attacke` off it (docs/re/arts.md, "The maker's turn"), one made on itself to its
        // order's target (docs/decisions/arts.md, "Self-made arts keep the maker's facing").
        if let (Some(mut transform), Ok(here), Ok(there)) =
            (transform, places.get(entity), places.get(order.target))
            && let Some(rotation) = turned(
                here.translation(),
                there.translation(),
                casts::art_turn(mind.creature, order.art),
            )
        {
            transform.rotation = rotation;
        }
        if order.art == casts::ICE_DRUIDS_BFG {
            crate::sera_sights::charge_on(&mut commands, entity);
        }
        made.write(crate::events::Made {
            maker: entity,
            art: order.art,
            level,
        });
        commands
            .entity(entity)
            .remove::<(npcs::Walk, npcs::Strikes)>()
            .insert((
                Makes {
                    target: order.target,
                    art: order.art,
                    style,
                    level,
                    factor,
                    boon,
                },
                clip,
            ));
        // The weapons' streaks of the arts that its class's executor streaks, while it makes the
        // art (#3454; docs/decisions/drawing.md, "A creature's streak ends with its art").
        crate::weapon_streaks::lay(
            &mut commands,
            entity,
            (order.art, kind, false),
            crate::weapon_streaks::Lasts::WhileMaking,
        );
    }
}

/// How many of its attack's clips a creature's shot chooses among, as its plain shot does
/// (`minds::Pursues::Shoots`).
const SHOT_CLIPS: u32 = 5;

/// The shot of the bow art `record` at the level in play `level`, with a ranged weapon in hand
/// (`0x50AC00`; docs/re/arts.md, "The Wood Elf's"): the `Hardhit`'s ray 1062 or a special arrow
/// of the art's factor at that level, the blades 1008 of their own factor and flying their time
/// (`0x5BD2D0`), one arrow each; none for another art.
fn bow_shot(
    record: &opensacred_data::tables::WeaponArt,
    level: u32,
) -> Option<crate::arrows::Special> {
    let (seconds, factor) = match (record.id, arts::style(record.id)?) {
        (BLADES, Style::Arrow) => {
            let (seconds, factor) = arts::blades(record, level);
            (Some(seconds), factor)
        }
        (arts::BOW_HARDHIT, _) | (_, Style::Arrow) => (None, arts::factor(record, level)),
        _ => return None,
    };
    Some(crate::arrows::Special {
        art: record.id,
        level,
        factor,
        seconds,
        count: 1,
    })
}

/// The Wood Elf's blades (1008), which fly for a time.
const BLADES: u16 = 1008;

/// Gives each creature whose boon's clip has passed its point the boon's effects, on itself
/// (`0x582D50`), the energy bolts' sights at its hands with 1019's; the art ends with them where
/// it does so, the others' clips playing on to their ends (the Seraphim's 1018 and 1019,
/// `0x503B52`, #4065).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn give(
    mut commands: Commands,
    mut makers: Query<
        (Entity, &Makes, Option<&mut Mind>),
        (With<npcs::ClipActs>, Without<npcs::Dies>),
    >,
) {
    for (entity, makes, mind) in &mut makers {
        let Some((art, boon)) = &makes.boon else {
            continue;
        };
        debug!("creature_arts: {entity} takes {:?} of {art}", boon.effects);
        let effects = boon.effects.clone();
        commands
            .entity(entity)
            .remove::<npcs::ClipActs>()
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut list| {
                for (effect, seconds) in effects {
                    list.add(effect, seconds);
                }
            });
        if *art == casts::ICE_DRUIDS_BOLTS
            && let Some(&(_, seconds)) = boon.effects.first()
        {
            crate::sera_sights::bolts(&mut commands, entity, seconds);
        }
        if boon.ends {
            commands.entity(entity).remove::<(Makes, ScriptClip)>();
            if let Some(mut mind) = mind {
                mind.cast_ends();
            }
        }
    }
}

/// Makes each creature that holds the Seraphim's effect 16 or 17 fight at range as one with a
/// ranged weapon does, its shots its bolts (`ai`, `npcs::Strikes::bolts`), and once neither
/// holds, as its weapons have it (the AI's states 4 and 8 by `+0x200`'s bits `0x600000`,
/// `0x4E03C1` and `0x4DC146`, #2899).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query takes its components one by one"
)]
fn at_range(
    mut commands: Commands,
    mut creatures: Query<(
        Entity,
        &mut Mind,
        Option<&crate::effects::Effects>,
        Option<&npcs::Arms>,
        Has<Bolted>,
    )>,
) {
    for (entity, mut mind, effects, arms, bolted) in &mut creatures {
        let bolts =
            effects.is_some_and(|effects| effects.holds(arts::BFG) || effects.holds(arts::RAILGUN));
        if bolts {
            if !bolted {
                commands.entity(entity).insert(Bolted);
            }
            if !mind.ranged {
                mind.ranged = true;
            }
        } else if bolted {
            commands.entity(entity).remove::<Bolted>();
            mind.ranged = arms.is_some_and(npcs::Arms::ranged);
        }
    }
}

/// A creature that fights at range by the Seraphim's effect 16 or 17 ([`at_range`]).
#[derive(Component, Debug)]
pub(crate) struct Bolted;

/// The facing of a maker at `here` turned to its target at `there`, the line turned by `angle`
/// in radians, a positive one clockwise on the screen (`opensacred_rules::casts::art_turn`); none
/// for a line of no length, which leaves its facing.
fn turned(here: Vec3, there: Vec3, angle: f32) -> Option<Quat> {
    let direction = (there - here).with_y(0.0);
    (direction.length_squared() >= f32::EPSILON)
        .then(|| Quat::from_rotation_y(-angle) * crate::hero::facing(direction))
}

/// Each hit point of a creature's art's clip ([`ArtHit`]): an `Attacke` strikes its target
/// while it lives within the two creatures' reach and 45, whatever it is, else the first of the
/// local hero's list of hostiles alive and hostile to it within them, which becomes its target
/// and to which it turns, never the hero nor his followers (`arts::attacke_target`;
/// docs/re/arts.md, "An art in a strike"); none, or its target gone from the world, strikes
/// nothing (docs/re/arts.md, "Which arts end at their act"). A `Hardhit` strikes its target at
/// its first, whatever the distance.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries take their components one by one"
)]
fn strike(
    mut points: MessageReader<ArtHit>,
    mut makers: Query<
        (&mut Makes, Option<&mut Transform>, &GlobalTransform, &Mind),
        Without<npcs::Dies>,
    >,
    targets: Query<(
        Entity,
        &GlobalTransform,
        &Health,
        Option<&Mind>,
        Option<&crate::hero::Size>,
    )>,
    nearest: Res<crate::crowd::Nearest>,
    (mut hits, mut blows): (MessageWriter<fight::Hit>, MessageWriter<crate::sfx::Blow>),
) {
    for point in points.read() {
        let Ok((mut makes, transform, at, mind)) = makers.get_mut(point.creature) else {
            continue;
        };
        let here = at.translation();
        let strikes = match makes.style {
            Style::Attacke => {
                // A creature by its id: its whole distance, the two's reach, whether it lives,
                // and whether it lives and the maker may strike it by their sides.
                let candidate = |entity: Entity| {
                    let (_, there, health, other, hero) = targets.get(entity).ok()?;
                    let size = other
                        .map(|other| other.size())
                        .or(hero.map(|size| size.0))
                        .unwrap_or(minds::SIZE);
                    let alive = health.current > 0;
                    Some(arts::Candidate {
                        id: 0,
                        distance: crate::making::whole_distance(there.translation(), here),
                        reach: minds::reach(mind.size(), size),
                        hostile: alive && other.is_some_and(|other| mind.hostile_to(other)),
                        alive,
                    })
                };
                let listed: Vec<(Entity, arts::Candidate)> = nearest
                    .hostiles
                    .iter()
                    .filter(|&&e| e != point.creature)
                    .filter_map(|&entity| Some((entity, candidate(entity)?)))
                    .collect();
                let found = candidate(makes.target);
                let chosen =
                    found.and_then(|_| crate::making::attacke_next(makes.target, found, &listed));
                match chosen {
                    Some(entity) => {
                        if entity != makes.target {
                            debug!(
                                "creature_arts: {} takes {entity} for its art's target",
                                point.creature
                            );
                            makes.target = entity;
                            if let Some(mut transform) = transform
                                && let Ok((_, there, ..)) = targets.get(entity)
                                && let Some(rotation) = turned(here, there.translation(), 0.0)
                            {
                                transform.rotation = rotation;
                            }
                        }
                        true
                    }
                    None => false,
                }
            }
            Style::Hardhit => {
                point.n == 0
                    && targets
                        .get(makes.target)
                        .is_ok_and(|(_, _, health, ..)| health.current > 0)
            }
            _ => false,
        };
        if strikes {
            debug!(
                "creature_arts: {} strikes {} at its art's hit point {}",
                point.creature, makes.target, point.n
            );
            blows.write(crate::sfx::Blow::Swing {
                striker: point.creature,
                air: None,
            });
            hits.write(fight::Hit {
                attacker: point.creature,
                target: makes.target,
                share: makes.factor,
                ranged: false,
                art: Some(makes.level),
                fixed: None,
                kind: fight::Kind::Art,
                word: fight::Word::None,
                ward: false,
                object: false,
                weapon: None,
            });
        }
    }
}

/// The dice of the creatures' kicks' knock-backs.
#[derive(Resource)]
struct KickDice(crate::spawning::Rng);

/// Each creature whose kick's clip has passed its point ([`ScriptClip::kick`]), as its class's
/// executor kicks (the Dark Elf's 1068, `0x506770` at `0x507A6A`; docs/re/arts.md, "The other
/// classes' kicks", #4600): a roll of 0 to 99 below the kick's chance knocks a creature it kicks
/// back by the kick's distance, and ends the slide of a player's hero, whom no creature's kick
/// knocks (the bit `0x40` of `+0x200`, `0x507B57`–`0x507B71`); then its sparks at any creature
/// ([`crate::making::kicked`]) and the strike of the art's factor at a target that lives. The art
/// ends at its point, its clip playing on.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn kick(
    mut commands: Commands,
    makers: Query<(Entity, &Makes), (With<npcs::ClipActs>, Without<npcs::Dies>)>,
    mut targets: Query<(
        Option<&Health>,
        Option<&Mind>,
        Has<crate::fight::Pushed>,
        Option<&mut crate::fight::Downed>,
        Has<crate::npcs::Dies>,
    )>,
    ranks: Query<&fight::Ranked>,
    (arts_tables, hero, npcs, rules): (
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::hero::Hero>>,
        Option<Res<npcs::Npcs>>,
        Res<fight::Rules>,
    ),
    mut dice: ResMut<KickDice>,
    (mut hits, mut sparks, mut blows): (
        MessageWriter<fight::Hit>,
        MessageWriter<crate::hit_sparks::Spark>,
        MessageWriter<crate::sfx::Blow>,
    ),
) {
    for (entity, makes) in &makers {
        if makes.style != Style::Kick {
            continue;
        }
        commands.entity(entity).remove::<(npcs::ClipActs, Makes)>();
        let Ok((health, mind, pushed, downed, dying)) = targets.get_mut(makes.target) else {
            continue;
        };
        let (bursts, strikes) = crate::making::kicked(health, dying);
        if !bursts {
            continue;
        }
        sparks.write(crate::hit_sparks::Spark {
            art: makes.art,
            by: entity,
            on: makes.target,
        });
        if !strikes {
            continue;
        }
        let Some(health) = health else {
            continue;
        };
        // The chance by the target's level, a player's scaled by the difficulty
        // (`0x552230(L, 0)`), and the target's alone but for the kick's level in play.
        let chance = match mind {
            Some(mind) => arts::knockback_chance(
                makes.level,
                (mind.creature, mind.level),
                crate::making::is_boss(&ranks, makes.target),
                mind.big,
            ),
            None => {
                let creature = hero.as_deref().map_or(0, |hero| hero.creature);
                let level = opensacred_rules::fight::scaled_level(health.level, &rules);
                let big = npcs.as_deref().is_some_and(|npcs| npcs.big(creature));
                arts::knockback_chance(makes.level, (creature, level), false, big)
            }
        };
        let knocked = u16::try_from(dice.0.below(100)).is_ok_and(|roll| f32::from(roll) < chance);
        match mind {
            Some(mind) if knocked => {
                let left = arts_tables
                    .as_deref()
                    .and_then(|tables| {
                        tables
                            .tables
                            .weapon_arts
                            .iter()
                            .find(|record| record.id == makes.art)
                    })
                    .and_then(|record| arts::knockback(record, makes.level, mind.level))
                    .map(|left| f32::from(u16::try_from(left).unwrap_or(u16::MAX)));
                if let Some(left) = left {
                    debug!(
                        "creature_arts: {entity}'s kick knocks {} back {left}",
                        makes.target
                    );
                    crate::making::hit_clip(&mut commands, makes.target, left);
                    commands
                        .entity(makes.target)
                        .queue(crate::making::stop)
                        .insert(crate::making::Knocked {
                            by: entity,
                            left,
                            held: 0.0,
                            throw: None,
                            unheld: false,
                        });
                }
            }
            // Its distance −1 (`0x507C49`) ends a slide the hero is in (`0x594D59`, `0x594EFC`),
            // whether from a push or a knock-down's throw.
            None if knocked => {
                if pushed {
                    debug!(
                        "creature_arts: {entity}'s kick ends {}'s slide",
                        makes.target
                    );
                    commands
                        .entity(makes.target)
                        .remove::<crate::fight::Pushed>();
                }
                if let Some(mut downed) = downed
                    && downed.thrown < opensacred_rules::fight::KNOCKED_BACK
                {
                    debug!(
                        "creature_arts: {entity}'s kick ends {}'s knock-down slide",
                        makes.target
                    );
                    downed.thrown = opensacred_rules::fight::KNOCKED_BACK;
                }
            }
            _ => {}
        }
        debug!("creature_arts: {entity} kicks {}", makes.target);
        blows.write(crate::sfx::Blow::Swing {
            striker: entity,
            air: None,
        });
        hits.write(fight::Hit {
            attacker: entity,
            target: makes.target,
            share: makes.factor,
            ranged: false,
            art: Some(makes.level),
            fixed: None,
            kind: fight::Kind::Art,
            word: fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
}

/// An art whose clip is over, or gone, is over, taking its melee up again from its start
/// (`0x4FE80A`).
fn end(
    mut commands: Commands,
    ended: Query<Entity, (With<Makes>, Without<ScriptClip>)>,
    mut minds: Query<&mut Mind>,
) {
    for entity in &ended {
        commands.entity(entity).remove::<Makes>();
        if let Ok(mut mind) = minds.get_mut(entity) {
            mind.cast_ends();
        }
    }
}

/// How long the stare burns its target's sight (816, `FX_BURNINGLIGHT`): the whole seconds of
/// its starer's AI timer, at least 0.5 (`0x4DA3A0`; **estimate** of 2 for the timer's).
const STARE_BURNS: f32 = 2.0;

/// A brain-footer's stare at `target` of the strength `strength` (`0x4D9C2F`, #2567): its beam
/// of its type's variant from its bone 24 to its target's bone of `bone_roll` (the bones' table,
/// else their places), the brain-footer 203's sound, every art of its kinds of the hero's and
/// its combos `10·w` seconds further from ready (`0x562470`), the effect 57 for as long, which
/// freezes their regeneration, and its target's sight burning.
pub(crate) fn stare(
    world: &mut World,
    (starer, target): (Entity, Entity),
    (creature, strength): (u32, f32),
    bone_roll: u32,
) {
    let Some(kind) = casts::stare(creature) else {
        return;
    };
    let seconds = casts::STARE_SECONDS * strength;
    let bones = &crate::beams::BONES;
    let from = std::slice::from_ref(&bones[casts::STARE_BONE]);
    let to_bone = usize::try_from(bone_roll).unwrap_or(0).min(bones.len() - 1);
    let to = std::slice::from_ref(&bones[to_bone]);
    let at = world
        .get::<GlobalTransform>(starer)
        .map(GlobalTransform::translation);
    {
        let mut commands = world.commands();
        crate::beams::lay(
            &mut commands,
            (
                crate::beams::End::Bone(starer, from, 0.0),
                crate::beams::End::Bone(target, to, 0.0),
            ),
            // On past a cell that does not pass (`0x4D4E50`).
            kind.variant | crate::beams::THROUGH,
        );
        crate::holding_sights::burn(&mut commands, target, STARE_BURNS);
        let effect = opensacred_rules::fight::Effect {
            id: casts::FREEZES_REGENERATION,
            whole: kind.whole,
            value: 0.0,
            art: 0,
            level: 0,
        };
        commands
            .entity(target)
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| effects.add(effect, seconds));
    }
    if creature == 203
        && let Some(at) = at
    {
        world.write_message(crate::sfx::PlayAt {
            sound: crate::sfx::Of::Id(casts::STARE_SOUND),
            point: at,
            rate: (0.5, crate::sfx::Roll::None),
            factor: 1.0,
        });
    }
    // The drain is the hero's alone, its arts' and its combos' regeneration.
    if world.get::<crate::hero::Body>(target).is_none() {
        return;
    }
    if let Some(mut arts) = world.get_resource_mut::<crate::arts::HeroArts>() {
        use opensacred_rules::arts::Table;
        for (drains, table) in [
            (kind.spells, Table::Spells),
            (kind.weapon_arts, Table::WeaponArts),
        ] {
            if drains {
                arts.arts.start(seconds, table, None);
            }
        }
    }
    if kind.combos
        && let Some(mut combos) = world.get_resource_mut::<crate::combos::HeroCombos>()
    {
        opensacred_rules::combos::used(&mut combos.0, None, seconds);
    }
}

/// The seconds of a dryad's leap's clip where its model has none (`DRF1_ATTACK_1H_A`'s, an
/// **estimate** for another).
const LEAP_CLIP: f32 = 1.22;

/// A dryad's leap by the art 1003 (`0x50AC00`, #2566): its clip of the slot 84 at the jumps' rate
/// by the distance (`arts::jump_rate`); once less than 0.8 of it is left, its flight from where
/// it stands to the point as a hero's jump flies (`making::Leap`: a quarter of the clip's time,
/// `d/12` high at its middle, `0x44DED0`, `0x44DFE0`), where it lands; once less than 0.6 is
/// left, its art over and its mark `0x210`, whose bow it takes (`0x50B52F`). It strikes nothing.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Leaps {
    to: Vec3,
    rate: f32,
    /// Once it flies, the seconds until its art is over.
    over: Option<f32>,
}

impl bevy::ecs::entity::MapEntities for Leaps {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A creature's leap of an art, which a save keeps (#3766).
impl crate::doings::Saves for Leaps {
    type Saved = Leaps;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl Leaps {
    /// The leap from `here` to `to`, and its clip, at a rate of at least 1
    /// (docs/decisions/arts.md, "Seraphim's jump rate at least 1").
    pub fn start(here: Vec3, to: Vec3) -> (Self, ScriptClip) {
        let rate = arts::jump_rate(crate::making::whole_distance(here, to));
        (
            Self {
                to,
                rate,
                over: None,
            },
            ScriptClip::leap(casts::LEAP_SLOT, rate, casts::LEAP_FLIES),
        )
    }
}

/// Each leap a frame on: its flight begun as its clip passes its share, its mark `0x210` as its
/// art is over, and the leap done once it has landed.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn leaps(
    mut commands: Commands,
    (time, speed, clips): (
        Res<Time>,
        Res<crate::hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
    ),
    mut leapers: Query<
        (
            Entity,
            &mut Leaps,
            &Transform,
            &mut Mind,
            Option<&ScriptClip>,
            Has<npcs::ClipActs>,
            Has<crate::making::Leap>,
        ),
        (Without<crate::sectors::OffTimer>, Without<npcs::Dies>),
    >,
) {
    for (entity, mut leap, transform, mut mind, clip, acts, flying) in &mut leapers {
        let Some(over) = leap.over else {
            if !acts {
                continue;
            }
            commands.entity(entity).remove::<npcs::ClipActs>();
            let played = clip
                .and_then(|clip| clip.length(&clips))
                .unwrap_or(LEAP_CLIP)
                / (speed.0 * leap.rate).max(f32::EPSILON);
            let here = transform.translation;
            let to = Vec3::new(leap.to.x, here.y, leap.to.z);
            let time = played * arts::JUMP_FLIGHT;
            commands.entity(entity).insert(crate::making::Leap {
                from: here,
                to,
                time,
                flown: 0.0,
                peak: arts::jump_height((to - here).xz().length(), 0.5),
                stops: arts::flight_stops(mind.thinks.creature),
            });
            leap.over = Some(played * (casts::LEAP_ENDS - casts::LEAP_FLIES));
            debug!("creature_arts: {entity} leaps off for {time:.2} s");
            continue;
        };
        let over = over - time.delta_secs();
        leap.over = Some(over);
        if over <= 0.0 {
            mind.phase = Some(casts::DRYAD_LANDED);
            if !flying {
                commands.entity(entity).remove::<Leaps>();
                mind.cast_ends();
                debug!("creature_arts: {entity} lands at {}", transform.translation);
            }
        }
    }
}

/// A minimummy's volley of daggers at `target` (#2575): the throws left after the one in its hand,
/// the seconds until it throws that one, and whether a dagger it threw still flies.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Volley {
    #[serde(with = "crate::names::required")]
    target: Entity,
    more: u8,
    wait: f32,
    flying: bool,
}

impl bevy::ecs::entity::MapEntities for Volley {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// A creature's volley in course, which a save keeps with its target by its name (#3766), a
/// target that the load finds not none's, as a target gone in play.
impl crate::doings::Saves for Volley {
    type Saved = Volley;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl Volley {
    /// The volley of the dagger in its hand at `target`, and `more` after it.
    pub fn new(target: Entity, more: u8) -> Self {
        Self {
            target,
            more,
            wait: casts::DAGGER_THROWN_AFTER,
            flying: false,
        }
    }
}

/// A creature's thrown dagger in flight: its arc's ends on the ground, its height, its time and
/// the time flown, the level it flies on, its thrower and the one it strikes, the art's level and
/// factor, its damages' terms (the dagger's values, its thrower's attributes and type, and the
/// factor) and its size.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "ThrownDagger")]
pub struct Thrown {
    from: Vec2,
    to: Vec2,
    height: f32,
    time: f32,
    flown: f32,
    level: crate::terrain::Level,
    #[serde(with = "crate::names::required")]
    thrower: Entity,
    #[serde(with = "crate::names::required")]
    target: Entity,
    art: (u32, f32),
    values: Option<fight::ItemValues>,
    attributes: [f32; 6],
    thrower_type: u32,
    times: f64,
    size: f32,
    /// Its model and its texture, relative to the asset directory.
    look: Option<(String, Option<String>)>,
}

impl bevy::ecs::entity::MapEntities for Thrown {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.thrower = mapper.get_mapped(self.thrower);
        self.target = mapper.get_mapped(self.target);
    }
}

/// A thrown dagger as a save keeps it (#3769): its flight, its thrower and its target by their
/// names, and where it is; a load makes it again there in its look, flying on.
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, bevy::ecs::entity::MapEntities,
)]
pub struct SavedDagger {
    #[entities]
    thrown: Thrown,
    at: Vec3,
}

/// The daggers in flight in `world` as a save keeps them (#3769).
pub(crate) fn saved_daggers(world: &mut World) -> Vec<SavedDagger> {
    let mut thrown = world.query::<(&Thrown, &Transform)>();
    thrown
        .iter(world)
        .map(|(thrown, at)| SavedDagger {
            thrown: thrown.clone(),
            at: at.translation,
        })
        .collect()
}

/// Sends a loaded save's daggers on their flights again (#3769).
pub(crate) fn daggers_again(world: &mut World, daggers: Vec<SavedDagger>) {
    let assets = world.resource::<AssetServer>().clone();
    for saved in daggers {
        let look = saved.thrown.look.clone();
        let mut flight = world.spawn((
            Transform::from_translation(saved.at).with_scale(Vec3::splat(crate::iso::MODEL_SCALE)),
            saved.thrown,
            DespawnOnExit(crate::game::AppState::InGame),
        ));
        if let Some((model, texture)) = look {
            flight.insert((
                crate::models::scene(&assets, &model),
                crate::models::Ordered::default(),
            ));
            if let Some(texture) = texture {
                flight.insert(npcs::Retexture::load(&assets, &texture));
            }
        }
    }
}

/// The dice of the thrown daggers' damages.
#[derive(Resource)]
struct DaggerDice(crate::spawning::Rng);

/// The dice of the clips that some types play for an art in place of their class's
/// (`casts::attacke_slot`).
#[derive(Resource)]
struct ClipDice(crate::spawning::Rng);

/// Each volley a frame on: its dagger thrown once its wait is over and its hand holds one, the
/// creature turned to its target; a volley whose target or hand is gone ends.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn volleys(
    mut commands: Commands,
    time: Res<Time>,
    (npcs, rules, arts_tables): (
        Res<npcs::Npcs>,
        Res<fight::Rules>,
        Option<Res<crate::arts::HeroArts>>,
    ),
    assets: Res<AssetServer>,
    mut throwers: Query<
        (
            Entity,
            &mut Volley,
            &mut Transform,
            &mut Mind,
            &npcs::Arms,
            &fight::Combat,
            Option<&fight::Ranked>,
            Option<&crate::crowd::InTheWay>,
        ),
        (Without<crate::sectors::OffTimer>, Without<npcs::Dies>),
    >,
    targets: Query<&GlobalTransform, With<crate::hero::Body>>,
) {
    for (entity, mut volley, mut transform, mut mind, arms, combat, rank, way) in &mut throwers {
        if volley.flying {
            continue;
        }
        volley.wait -= time.delta_secs();
        if volley.wait > 0.0 {
            continue;
        }
        let (Ok(target_at), Some((dagger, values))) = (targets.get(volley.target), arms.right())
        else {
            commands.entity(entity).remove::<Volley>();
            mind.cast_ends();
            continue;
        };
        let here = transform.translation;
        let at = target_at.translation();
        transform.rotation = crate::hero::facing(at - here);
        // The art's level in play and its factor at it, halved for two blades (`0x4EA3F0`).
        let class = arms.class();
        let rank = rank.map_or(fight::Rank::Common, |rank| rank.0);
        let level = rules.creature_spell_level(mind.level, rank);
        let factor = arts_tables
            .as_deref()
            .and_then(|tables| {
                tables
                    .tables
                    .weapon_arts
                    .iter()
                    .find(|record| record.id == casts::HURLED_BLADES)
            })
            .map_or(1.0, |record| {
                arts::held_factor(arts::factor(record, level), class == 8)
            });
        let (to, d) = arts::throw_end(here.xz().into(), at.xz().into(), false);
        let (model, texture, size) = npcs.held_model(dagger).map_or(
            (None, None, crate::arrows::size(0)),
            |(model, texture, size)| (Some(model.to_owned()), texture.map(str::to_owned), size),
        );
        debug!(
            "creature_arts: {entity} throws its dagger at {}, {} more",
            volley.target, volley.more
        );
        // Its own damages and its slots', weighed by its skills and its strength (`0x56ACD0`, as
        // the hero's).
        let times = rules.glance_factor(&arms.skills(mind.level), combat.attributes[0]);
        let look = model.clone().map(|model| (model, texture.clone()));
        let mut flight = commands.spawn((
            Transform::from_translation(here).with_scale(Vec3::splat(crate::iso::MODEL_SCALE)),
            Thrown {
                from: here.xz(),
                to: to.into(),
                height: arts::throw_height(false),
                time: arts::throw_time(d),
                flown: 0.0,
                level: way.and_then(|way| way.level),
                thrower: entity,
                target: volley.target,
                art: (level, factor),
                values,
                attributes: combat.attributes,
                thrower_type: mind.creature,
                times,
                size,
                look,
            },
            DespawnOnExit(crate::game::AppState::InGame),
        ));
        if let Some(model) = model {
            flight.insert((
                crate::models::scene(&assets, &model),
                crate::model_effects::ItemType(dagger),
                crate::models::Ordered::default(),
            ));
        }
        if let Some(texture) = texture {
            flight.insert(npcs::Retexture::load(&assets, &texture));
        }
        commands.entity(entity).insert(npcs::Rearms::throws());
        volley.flying = true;
    }
}

/// Whether a thrown dagger's hit takes the arts' roll: while its thrower, alive and not knocked,
/// still makes its volley, the Gladiator's action 8 of the types that make 1013 (`0x56BF8E`..
/// `0x56BFCB`; the tick of the action 0 after each throw, `0x4FE870`, which no hit some 0.2 s
/// later meets, left out); none once it is out of the art.
fn dagger_in_art(volley: bool, alive: bool, knocked: bool) -> bool {
    volley && alive && !knocked
}

/// Flies each thrown dagger on its arc a frame on: it strikes its target, the hero, once it
/// touches it by the sum of their sizes (`0x600340`; the item's `+0xB0` bit 8, players alone),
/// and is gone there or at its arc's end; its thrower then takes a fresh dagger while its volley
/// lasts (`0x4FE870`), else its volley ends.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn daggers(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<crate::terrain::Heights>,
    mut dice: ResMut<DaggerDice>,
    mut hits: MessageWriter<fight::Hit>,
    mut flying: Query<(Entity, &mut Transform, &mut Thrown)>,
    mut volleys: Query<(&mut Volley, Option<&mut Mind>)>,
    throwers: Query<(Option<&Health>, Has<crate::making::Knocked>), Without<crate::hero::Body>>,
    targets: Query<
        (
            &GlobalTransform,
            &Health,
            Option<&crate::hero::Size>,
            Option<&fight::Holding>,
            Option<&crate::riding::Seat>,
        ),
        (With<crate::hero::Body>, Without<Thrown>),
    >,
) {
    for (entity, mut transform, mut flight) in &mut flying {
        flight.flown += time.delta_secs();
        let share = flight.flown / flight.time.max(f32::EPSILON);
        let (at, rise) =
            arts::throw_point(flight.from.into(), flight.to.into(), share, flight.height);
        let at = Vec2::from(at);
        let ground = heights
            .standing(at.x, at.y, flight.level)
            .unwrap_or(transform.translation.y);
        transform.translation = Vec3::new(
            at.x,
            ground + crate::iso::height(rise * crate::iso::PIXELS_PER_MODEL_HEIGHT),
            at.y,
        );
        let struck = targets
            .get(flight.target)
            .ok()
            .filter(|(place, health, size, ..)| {
                let size = size.map_or(minds::SIZE, |size| size.0);
                health.current > 0
                    && arts::blade_touches(
                        (place.translation().xz() - at).length(),
                        crate::arrows::size(size),
                        flight.size,
                    )
            });
        if let Some((.., holding, seat)) = struck {
            // Its slots against the hero's class count in the hit (`0x56ACD0`, #3383): the
            // heroes' side, a hero with a ranged weapon in hand, one on a horse.
            let at = opensacred_rules::fight::HurledAt {
                thrower: flight.thrower_type,
                side: minds::HEROES,
                ranged: holding.is_some_and(|holding| holding.0.ranged),
                mounted: seat.and_then(crate::riding::Seat::ridden).is_some(),
            };
            let damage = flight
                .values
                .map_or([[0.0; 2]; opensacred_rules::fight::KINDS], |values| {
                    values.hurled_damage(flight.attributes, Some(at))
                });
            let fixed = arts::thrown_damage(&damage, flight.times, &mut dice.0);
            let in_art = throwers.get(flight.thrower).is_ok_and(|(health, knocked)| {
                dagger_in_art(
                    volleys.contains(flight.thrower),
                    health.is_none_or(|health| health.current > 0),
                    knocked,
                )
            });
            debug!(
                "creature_arts: {}'s dagger strikes {}, {:?}, {}",
                flight.thrower,
                flight.target,
                fixed.map(|d| d.round()),
                if in_art { "the arts' roll" } else { "no roll" }
            );
            hits.write(fight::Hit {
                // The thrower, where the original's event names the first of the local hero's
                // hostiles (`0x55D260`'s query `0x47` at `0x44E487`), a repair
                // (docs/decisions/fight.md, "A creature's thrown dagger struck by its thrower").
                attacker: flight.thrower,
                target: flight.target,
                share: flight.art.1,
                ranged: false,
                // The arts' roll by the thrower's `A` while it makes its volley, none after
                // (`0x56BF8E`..`0x56BFCB`, #3416).
                art: in_art.then_some(flight.art.0),
                fixed: None,
                kind: fight::Kind::Hurled(fixed),
                word: fight::Word::None,
                ward: false,
                object: false,
                weapon: None,
            });
        } else if share < 1.0 {
            continue;
        }
        commands.entity(entity).despawn();
        if let Ok((mut volley, mind)) = volleys.get_mut(flight.thrower) {
            if volley.more == 0 {
                commands.entity(flight.thrower).remove::<Volley>();
                if let Some(mut mind) = mind {
                    mind.cast_ends();
                }
            } else {
                volley.more -= 1;
                volley.wait = casts::DAGGER_THROWN_AFTER;
                volley.flying = false;
                // Minimummy volley dagger ninth argument `rand() % 4 + 1` (`0x4FEEC8`).
                let kind = u8::try_from(dice.0.below(4) + 1).unwrap_or(1);
                commands
                    .entity(flight.thrower)
                    .insert(npcs::Rearms::dagger(kind));
            }
        }
    }
}

/// The creatures' weapon arts.
pub struct CreatureArtsPlugin;

impl Plugin for CreatureArtsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<crate::events::Made>()
            .insert_resource(DaggerDice(crate::seed::dice(2575)))
            .insert_resource(ClipDice(crate::seed::dice(3428)))
            .insert_resource(KickDice(crate::seed::dice(4600)))
            .add_systems(
                Update,
                (at_range, start, strike, kick, give, end)
                    .chain()
                    .after(crate::frame::Step::Models)
                    .run_if(in_state(crate::game::AppState::InGame)),
            )
            .add_systems(
                Update,
                (volleys, daggers, leaps)
                    .chain()
                    .after(crate::frame::Step::Models)
                    .in_set(crate::frame::Playing)
                    .in_set(crate::frame::Unpaused),
            );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[derive(Resource, Default)]
    struct Struck(Vec<fight::Hit>);

    fn collect(mut hits: MessageReader<fight::Hit>, mut struck: ResMut<Struck>) {
        struck.0.extend(hits.read().cloned());
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(crate::terrain::Heights::default())
            .insert_resource(DaggerDice(crate::spawning::Rng::of(1, 2, 3)))
            .init_resource::<Struck>()
            .add_message::<fight::Hit>()
            .add_systems(Update, (daggers, collect).chain());
        app
    }

    fn thrown(thrower: Entity, target: Entity) -> Thrown {
        Thrown {
            from: Vec2::ZERO,
            to: Vec2::new(750.0, 0.0),
            height: 55.0,
            time: 0.3,
            flown: 0.0,
            level: None,
            thrower,
            target,
            art: (3, 1.5),
            values: Some(fight::ItemValues {
                damage: [[2.0, 4.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                ..fight::ItemValues::default()
            }),
            attributes: [0.0; 6],
            thrower_type: 0,
            times: 1.0,
            size: 50.0,
            look: None,
        }
    }

    #[test]
    fn a_dryad_leaps_off_flies_high_and_lands_on_its_point_of_the_mark_0x210() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(crate::hero::GameSpeed(1.0))
            .insert_resource(crate::terrain::Heights::default())
            .insert_resource(Assets::<AnimationClip>::default())
            .add_message::<crate::hit_sparks::Spark>()
            .add_systems(Update, (leaps, crate::making::leap).chain());
        let mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (218, 2),
        );
        let to = Vec3::new(400.0, 0.0, 0.0);
        let (leap, _) = Leaps::start(Vec3::ZERO, to);
        // 400 off: the rate 1; 98.4 off is 98, rounded to the nearest, the rate 5.
        assert_eq!(leap.rate, 1.0);
        let near = Leaps::start(Vec3::ZERO, Vec3::new(98.4, 0.0, 0.0)).0;
        assert_eq!(near.rate, 5.0);
        let dryad = app
            .world_mut()
            .spawn((Transform::default(), mind, leap))
            .id();
        // Nothing before its clip passes its share.
        app.update();
        app.update();
        assert_eq!(
            app.world().get::<Transform>(dryad).unwrap().translation,
            Vec3::ZERO
        );
        app.world_mut().entity_mut(dryad).insert(npcs::ClipActs);
        app.update();
        // Its flight a quarter of its clip's 1.22 s, `d/12` high at its middle.
        let flight = *app.world().get::<crate::making::Leap>(dryad).unwrap();
        assert!((flight.time - 0.305).abs() < 1e-4, "{flight:?}");
        assert!((flight.peak - 400.0 / 12.0).abs() < 1e-3, "{flight:?}");
        // Aloft, its mark still `0x20E`.
        app.update();
        app.update();
        let at = app.world().get::<Transform>(dryad).unwrap().translation;
        assert!(at.x > 0.0 && at.x < 400.0 && at.y > 0.0, "{at}");
        assert_eq!(app.world().get::<Mind>(dryad).unwrap().mark(), 0x20E);
        // 0.244 s after its flight began, 0.2 of its clip: its art over, its mark `0x210`, still
        // flying.
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().get::<crate::making::Leap>(dryad).is_some());
        assert_eq!(
            app.world().get::<Mind>(dryad).unwrap().mark(),
            casts::DRYAD_LANDED
        );
        // Landed on its point, on the ground, its leap done.
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().get::<Leaps>(dryad).is_none());
        assert_eq!(app.world().get::<Transform>(dryad).unwrap().translation, to);
    }

    #[test]
    fn a_thrown_dagger_strikes_its_target_and_its_thrower_takes_another_while_its_volley_lasts() {
        let mut app = app();
        let hero = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                GlobalTransform::from_translation(Vec3::new(300.0, 0.0, 0.0)),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let thrower = app.world_mut().spawn(Volley::new(hero, 1)).id();
        app.world_mut().get_mut::<Volley>(thrower).unwrap().flying = true;
        let dagger = app
            .world_mut()
            .spawn((Transform::default(), thrown(thrower, hero)))
            .id();
        // The first update's time is none; then 50 ms a frame along an arc of 0.3 s, which
        // reaches the hero 300 off by the sum of the sizes, 100, at a fifth of it.
        for _ in 0..4 {
            app.update();
        }
        let struck = &app.world().resource::<Struck>().0;
        assert_eq!(struck.len(), 1, "{struck:?}");
        assert_eq!((struck[0].attacker, struck[0].target), (thrower, hero));
        assert_eq!((struck[0].art, struck[0].share), (Some(3), 1.5));
        // Its thrower makes its volley still: the arts' roll.
        assert_eq!(struck[0].landing(), crate::fight::Landing::Art(3));
        let fixed = struck[0].hurled().unwrap();
        assert!((2.0..=4.0).contains(&fixed[0]), "{fixed:?}");
        assert!(app.world().get_entity(dagger).is_err());
        // A fresh dagger in its hand, and one more to throw after it.
        let volley = app.world().get::<Volley>(thrower).unwrap();
        assert!(!volley.flying && volley.more == 0);
        assert!((volley.wait - casts::DAGGER_THROWN_AFTER).abs() < 1e-6);
        let rearms = app.world().get::<npcs::Rearms>(thrower).unwrap();
        let kind = rearms.damage_kind();
        assert!((1..=4).contains(&kind), "{rearms:?}");
        assert_eq!(rearms, &npcs::Rearms::dagger(kind));
        // The last flies off past a hero that is gone, and the volley ends at its arc's end.
        app.world_mut().entity_mut(thrower).remove::<npcs::Rearms>();
        app.world_mut().get_mut::<Volley>(thrower).unwrap().flying = true;
        app.world_mut().entity_mut(hero).despawn();
        let last = app
            .world_mut()
            .spawn((Transform::default(), thrown(thrower, hero)))
            .id();
        for _ in 0..6 {
            app.update();
        }
        assert!(app.world().get_entity(last).is_err());
        assert!(app.world().get::<Volley>(thrower).is_none());
        assert!(app.world().get::<npcs::Rearms>(thrower).is_none());
        assert_eq!(app.world().resource::<Struck>().0.len(), 1);
    }

    #[test]
    fn a_dagger_takes_the_arts_roll_while_its_thrower_makes_its_volley_and_none_after() {
        assert!(dagger_in_art(true, true, false));
        assert!(!dagger_in_art(false, true, false));
        assert!(!dagger_in_art(true, false, false));
        assert!(!dagger_in_art(true, true, true));
        // A thrower whose volley is over: the dagger lands without a roll.
        let mut app = app();
        let hero = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                GlobalTransform::from_translation(Vec3::new(300.0, 0.0, 0.0)),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let thrower = app.world_mut().spawn_empty().id();
        app.world_mut()
            .spawn((Transform::default(), thrown(thrower, hero)));
        for _ in 0..4 {
            app.update();
        }
        let struck = &app.world().resource::<Struck>().0;
        assert_eq!(struck.len(), 1, "{struck:?}");
        assert_eq!(struck[0].attacker, thrower);
        assert_eq!(struck[0].landing(), crate::fight::Landing::Sure);
    }

    #[test]
    fn the_druids_energy_bolts_give_it_their_effect_at_their_point_and_take_it_to_range() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, (at_range, give).chain());
        let effect = opensacred_rules::fight::Effect {
            id: arts::RAILGUN,
            whole: 3,
            value: 0.0,
            art: u32::from(casts::ICE_DRUIDS_BOLTS),
            level: 0,
        };
        let boon = arts::Boon {
            point: 0.65,
            effects: vec![(effect, 31.0)],
            clears: Vec::new(),
            starts: Vec::new(),
            replaces: Vec::new(),
            ends: true,
        };
        let mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (141, 10),
        );
        let druid = app
            .world_mut()
            .spawn((
                mind,
                Makes {
                    target: Entity::PLACEHOLDER,
                    art: casts::ICE_DRUIDS_BOLTS,
                    style: Style::Bolts,
                    level: 3,
                    factor: 1.0,
                    boon: Some((casts::ICE_DRUIDS_BOLTS, boon)),
                },
                ScriptClip::boon(152, Some(1.0), 0.65),
            ))
            .id();
        // Nothing before its clip passes its point.
        app.update();
        assert!(app.world().get::<crate::effects::Effects>(druid).is_none());
        // Then the effect 17 on itself, and the art ends.
        app.world_mut().entity_mut(druid).insert(npcs::ClipActs);
        app.update();
        let effects = app.world().get::<crate::effects::Effects>(druid).unwrap();
        assert!(effects.holds(arts::RAILGUN));
        assert!(app.world().get::<Makes>(druid).is_none());
        assert!(app.world().get::<ScriptClip>(druid).is_none());
        // While it holds, the druid fights at range, whatever turns it to melee.
        app.update();
        assert!(app.world().get::<Mind>(druid).unwrap().ranged);
        app.world_mut().get_mut::<Mind>(druid).unwrap().ranged = false;
        app.update();
        assert!(app.world().get::<Mind>(druid).unwrap().ranged);
        // Once it is gone, as its weapons have it: none in hand.
        app.world_mut()
            .entity_mut(druid)
            .insert(crate::effects::Effects::default());
        app.update();
        assert!(!app.world().get::<Mind>(druid).unwrap().ranged);
    }

    #[test]
    fn a_creatures_art_saved_strikes_the_creature_of_its_targets_name() {
        use crate::doings::Doing;
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut saved = App::new();
        saved.add_plugins(NamesPlugin);
        let hero = saved.world_mut().spawn(Named(Id::Hero)).id();
        let gone = saved.world_mut().spawn_empty().id();
        let boon = arts::Boon {
            point: 0.65,
            effects: vec![(opensacred_rules::fight::Effect::new(17, 1.0), 31.0)],
            clears: Vec::new(),
            starts: Vec::new(),
            replaces: vec![3],
            ends: true,
        };
        let makes = Makes {
            target: hero,
            art: casts::ICE_DRUIDS_BOLTS,
            style: Style::Bolts,
            level: 3,
            factor: 1.5,
            boon: Some((casts::ICE_DRUIDS_BOLTS, boon)),
        };
        let volley = Volley {
            target: gone,
            more: 2,
            wait: 0.4,
            flying: true,
        };
        let druid = saved
            .world_mut()
            .spawn((Named(Id::Born(7)), makes.clone(), volley))
            .id();
        let mut refs = Refs::default();
        let doing = mapped(
            Doing::of(saved.world(), druid).unwrap(),
            &mut Saving {
                world: saved.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &doing)).unwrap();
        let (refs, doing): (Refs, Doing) = ron::from_str(&text).unwrap();
        // The loaded world makes the hero at another slot; the unnamed one a save names not.
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..5).map(|_| ()));
        let again = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let druid = loaded.world_mut().spawn(Named(Id::Born(7))).id();
        let doing = mapped(
            doing,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        doing.give(loaded.world_mut(), druid);
        let world = loaded.world();
        assert_eq!(
            world.get::<Makes>(druid),
            Some(&Makes {
                target: again,
                ..makes
            })
        );
        // The volley at none, as at a target gone in play.
        assert_eq!(
            world.get::<Volley>(druid),
            Some(&Volley {
                target: Entity::PLACEHOLDER,
                ..volley
            })
        );
    }

    #[test]
    fn a_701_makes_the_generic_attacke_and_hardhit_at_the_rate_1_and_strikes_by_their_styles() {
        let record = |id| opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [0.75, 0.05],
            value_58: [0.0, 0.0],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 4,
            flags: 0,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::arts::HeroArts {
                tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                    spells: Vec::new(),
                    weapon_arts: vec![record(1001), record(1002)],
                }),
                ..default()
            })
            .init_resource::<fight::Rules>()
            .insert_resource(ClipDice(crate::spawning::Rng::of(1, 2, 3)))
            .init_resource::<Struck>()
            .add_message::<fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<ArtHit>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::events::Made>()
            .init_resource::<crate::crowd::Nearest>()
            .add_systems(Update, (start, strike, collect).chain());
        let target = |x| {
            (
                GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0)),
                Health {
                    current: 50,
                    most: 50,
                    level: 2,
                },
            )
        };
        let near = app.world_mut().spawn(target(20.0)).id();
        let far = app.world_mut().spawn(target(5_000.0)).id();
        let maker = |art, target| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (701, 2),
            );
            mind.level = 12;
            (Ordered { art, target }, mind, GlobalTransform::default())
        };
        let attacke = [near, far].map(|target| app.world_mut().spawn(maker(1002, target)).id());
        let hardhit = app.world_mut().spawn(maker(1001, far)).id();
        app.update();
        // Each its executor's clip at the rate 1.0: 1002 holding nothing 210, 1001 the action
        // 4's.
        let level = app
            .world()
            .resource::<fight::Rules>()
            .creature_spell_level(12, fight::Rank::Common);
        let factor = arts::factor(&record(1002), level);
        for (maker, art, style, slot) in [
            (attacke[0], 1002, Style::Attacke, 210),
            (attacke[1], 1002, Style::Attacke, 210),
            (
                hardhit,
                1001,
                Style::Hardhit,
                crate::motions::Slots::attack_slot(0),
            ),
        ] {
            let makes = app.world().get::<Makes>(maker).unwrap();
            assert_eq!((makes.art, makes.style, makes.level), (art, style, level));
            assert_eq!(makes.factor, factor);
            let clip = app.world().get::<ScriptClip>(maker).unwrap();
            assert_eq!((clip.slot(), clip.rate()), (slot, Some(1.0)));
        }
        for n in 0..3 {
            for creature in [attacke[0], attacke[1], hardhit] {
                app.world_mut().write_message(ArtHit { creature, n });
            }
        }
        app.update();
        // 1002 strikes its target within the reach and 45 at each hit point, the far one never;
        // 1001 once, at its first, whatever the distance.
        let struck: Vec<_> = app
            .world()
            .resource::<Struck>()
            .0
            .iter()
            .map(|hit| (hit.attacker, hit.target, hit.share, hit.art, hit.kind))
            .collect();
        let hit = |by, on| (by, on, factor, Some(level), fight::Kind::Art);
        assert_eq!(
            struck,
            [
                hit(attacke[0], near),
                hit(hardhit, far),
                hit(attacke[0], near),
                hit(attacke[0], near)
            ]
        );
    }

    /// A dryad with a bow makes its far art as its shot of the art's own arrows at its chain,
    /// a start beyond 1,000 raising the next shot's (#4930).
    #[test]
    fn a_dryad_with_a_bow_shoots_its_far_art_and_a_start_beyond_1000_raises_its_chain() {
        let record = |id| opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [0.75, 0.05],
            value_58: [0.7, 0.05],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 16,
            flags: 0,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::arts::HeroArts {
                tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                    spells: Vec::new(),
                    weapon_arts: [1004, 1008, 1062].map(record).to_vec(),
                }),
                ..default()
            })
            .init_resource::<fight::Rules>()
            .insert_resource(ClipDice(crate::spawning::Rng::of(1, 2, 3)))
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::events::Made>()
            .add_systems(Update, start);
        let mut target = |x| {
            app.world_mut()
                .spawn(GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0)))
                .id()
        };
        let (near, far) = (target(700.0), target(1_200.0));
        let mut dryad = |art, target, bow: bool| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (218, 2),
            );
            mind.level = 12;
            let mut dryad = app.world_mut().spawn((
                Ordered { art, target },
                mind,
                GlobalTransform::default(),
                Transform::default(),
            ));
            if bow {
                dryad.insert(npcs::Arms::holding_bow(1732));
            }
            dryad.id()
        };
        let explosive = dryad(1004, near, true);
        let hardhit = dryad(1062, near, true);
        let blades = dryad(1008, far, true);
        let bare = dryad(1004, near, false);
        app.update();
        let level = app
            .world()
            .resource::<fight::Rules>()
            .creature_spell_level(12, fight::Rank::Common);
        let special = |art, seconds, factor| crate::arrows::Special {
            art,
            level,
            factor,
            seconds,
            count: 1,
        };
        let (seconds, factor) = arts::blades(&record(1008), level);
        let factor_of = |art| arts::factor(&record(art), level);
        for (maker, shot, chain) in [
            (explosive, special(1004, None, factor_of(1004)), 1.0),
            (hardhit, special(1062, None, factor_of(1062)), 1.0),
            (blades, special(1008, Some(seconds), factor), 1.1),
        ] {
            let strikes = app.world().get::<npcs::Strikes>(maker).unwrap();
            assert_eq!(strikes.shot_of(), Some((1.0, Some(shot))), "{}", shot.art);
            assert_eq!(strikes.target(), if maker == blades { far } else { near });
            let mind = app.world().get::<Mind>(maker).unwrap();
            assert!((mind.chain() - chain).abs() < 1e-6, "{}", shot.art);
        }
        // Turned to its target as it shoots; without a bow it makes no such shot.
        let turned = app.world().get::<Transform>(blades).unwrap().rotation;
        assert_eq!(turned, crate::hero::facing(Vec3::X * 1_200.0));
        assert!(app.world().get::<npcs::Strikes>(bare).is_none());
        let spoken = app
            .world()
            .resource::<Messages<crate::voices::Speak>>()
            .len();
        assert_eq!(spoken, 3);
    }

    #[test]
    fn a_creatures_art_turns_it_to_its_target_and_its_attacke_to_a_new_one() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<fight::Rules>()
            .insert_resource(ClipDice(crate::spawning::Rng::of(1, 2, 3)))
            .init_resource::<Struck>()
            .add_message::<fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<ArtHit>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::events::Made>()
            .init_resource::<crate::crowd::Nearest>()
            .add_systems(Update, (start, strike, collect).chain());
        let health = Health {
            current: 50,
            most: 50,
            level: 2,
        };
        let at = |x, z| GlobalTransform::from_translation(Vec3::new(x, 0.0, z));
        // Its target 20 along z, the hero 30 along x, of a size and no mind.
        let target = app.world_mut().spawn((at(0.0, 20.0), health)).id();
        app.world_mut()
            .spawn((at(30.0, 0.0), health, crate::hero::Size(minds::SIZE)));
        let maker = |art| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (701, 2),
            );
            mind.level = 12;
            (
                Ordered { art, target },
                mind,
                Transform::from_rotation(Quat::from_rotation_y(2.0)),
                GlobalTransform::default(),
            )
        };
        let hardhit = app.world_mut().spawn(maker(1001)).id();
        let attacke = app.world_mut().spawn(maker(1002)).id();
        app.update();
        // The `Hardhit` faces its target; the type 701's `Attacke` turned by 0.79 rad off it.
        let facing = crate::hero::facing(Vec3::new(0.0, 0.0, 20.0));
        let rotation = |app: &App, maker| app.world().get::<Transform>(maker).unwrap().rotation;
        // The same turn, `angle_between`'s approximate arc too coarse near 0.
        let same = |a: Quat, b: Quat| a.dot(b).abs() > 1.0 - 1e-6;
        assert!(same(rotation(&app, hardhit), facing));
        let off = Quat::from_rotation_y(-casts::ATTACKE_TURN) * facing;
        assert!(same(rotation(&app, attacke), off));
        // Its target dead, the hero hostile within the reach and 45 but on no list of his own
        // hostiles: the `Attacke` takes none and strikes nothing; the `Hardhit` strikes no dead
        // target.
        app.world_mut().get_mut::<Health>(target).unwrap().current = 0;
        app.world_mut()
            .resource_mut::<crate::crowd::Nearest>()
            .hostiles = vec![target];
        for creature in [hardhit, attacke] {
            app.world_mut().write_message(ArtHit { creature, n: 0 });
        }
        app.update();
        assert_eq!(app.world().get::<Makes>(attacke).unwrap().target, target);
        let struck = |app: &App| -> Vec<(Entity, Entity)> {
            app.world()
                .resource::<Struck>()
                .0
                .iter()
                .map(|hit| (hit.attacker, hit.target))
                .collect()
        };
        assert!(struck(&app).is_empty());
        // Of the hero's list, the first alive and hostile to it within them, the side 13
        // hostile to its side 2: taken, turned to and struck.
        let rival = |app: &mut App, x| {
            let mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (76, 13),
            );
            app.world_mut().spawn((at(x, 0.0), health, mind)).id()
        };
        let first = rival(&mut app, -30.0);
        let second = rival(&mut app, -35.0);
        app.world_mut()
            .resource_mut::<crate::crowd::Nearest>()
            .hostiles = vec![target, first, second];
        app.world_mut().write_message(ArtHit {
            creature: attacke,
            n: 1,
        });
        app.update();
        assert_eq!(app.world().get::<Makes>(attacke).unwrap().target, first);
        let to_first = crate::hero::facing(Vec3::new(-30.0, 0.0, 0.0));
        assert!(same(rotation(&app, attacke), to_first));
        assert_eq!(struck(&app), [(attacke, first)]);
        // Its target gone from the world, its id naming nothing: no other taken, nothing
        // struck.
        app.world_mut().despawn(first);
        app.world_mut().write_message(ArtHit {
            creature: attacke,
            n: 2,
        });
        app.update();
        assert_eq!(app.world().get::<Makes>(attacke).unwrap().target, first);
        assert_eq!(struck(&app), [(attacke, first)]);
    }

    #[test]
    fn a_creature_knocked_out_of_its_attacke_strikes_no_more_at_its_clips_points() {
        // docs/re/arts.md, "The kicks" (#5370): the knock's stop ends the art.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<fight::Rules>()
            .insert_resource(ClipDice(crate::spawning::Rng::of(1, 2, 3)))
            .init_resource::<Struck>()
            .add_message::<fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<ArtHit>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::events::Made>()
            .init_resource::<crate::crowd::Nearest>()
            .add_systems(Update, (start, strike, collect).chain());
        let health = Health {
            current: 50,
            most: 50,
            level: 2,
        };
        let mind = |kind| Mind::new(Vec3::ZERO, 0x1, (false, false), None, [10.0, 20.0], kind);
        let at = |x| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
        let target = app
            .world_mut()
            .spawn((at(-30.0), health, mind((76, 13))))
            .id();
        let maker = app
            .world_mut()
            .spawn((
                Ordered { art: 1002, target },
                mind((701, 2)),
                health,
                Transform::default(),
                GlobalTransform::default(),
            ))
            .id();
        app.update();
        app.world_mut().write_message(ArtHit {
            creature: maker,
            n: 0,
        });
        app.update();
        assert_eq!(app.world().resource::<Struck>().0.len(), 1);
        // Knocked: its art and its clip gone, its next point strikes nothing.
        app.world_mut()
            .commands()
            .entity(maker)
            .queue(crate::making::stop)
            .insert(crate::making::Knocked {
                by: target,
                left: 200.0,
                held: 0.0,
                throw: None,
                unheld: false,
            });
        app.world_mut().flush();
        assert!(app.world().get::<Makes>(maker).is_none());
        assert!(app.world().get::<ScriptClip>(maker).is_none());
        app.world_mut().write_message(ArtHit {
            creature: maker,
            n: 1,
        });
        app.update();
        assert_eq!(app.world().resource::<Struck>().0.len(), 1);
    }

    #[derive(Resource, Default)]
    struct Sparked(Vec<crate::hit_sparks::Spark>);

    fn sparked(mut sparks: MessageReader<crate::hit_sparks::Spark>, mut sparked: ResMut<Sparked>) {
        sparked.0.extend(sparks.read().copied());
    }

    #[test]
    fn a_creatures_kick_strikes_at_its_point_knocks_a_creature_back_and_never_the_hero() {
        let kick_art = opensacred_data::tables::WeaponArt {
            id: 1068,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [0.8, 0.1],
            value_58: [0.0, 0.0],
            value_60: [110, 10],
            value_68: [0, 0],
            classes: 4,
            flags: 0,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::arts::HeroArts {
                tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                    spells: Vec::new(),
                    weapon_arts: vec![kick_art],
                }),
                ..default()
            })
            .init_resource::<fight::Rules>()
            .insert_resource(KickDice(crate::spawning::Rng::of(1, 2, 3)))
            .init_resource::<Struck>()
            .init_resource::<Sparked>()
            .add_message::<fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::hit_sparks::Spark>()
            .add_systems(Update, (kick, collect, sparked).chain());
        let creature = |creature, level| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (creature, 2),
            );
            mind.level = level;
            (
                mind,
                Health {
                    current: 50,
                    most: 50,
                    level,
                },
            )
        };
        let goblin = app.world_mut().spawn(creature(76, 2)).id();
        // A type that no kick moves.
        let unmoved = app.world_mut().spawn(creature(52, 2)).id();
        let hero = app
            .world_mut()
            .spawn((
                Health {
                    current: 80,
                    most: 80,
                    level: 1,
                },
                crate::fight::Pushed {
                    by: Entity::PLACEHOLDER,
                    left: 200.0,
                },
            ))
            .id();
        let dead = app
            .world_mut()
            .spawn(Health {
                current: 0,
                most: 50,
                level: 2,
            })
            .id();
        let kicker = |target| {
            (
                Makes {
                    target,
                    art: 1068,
                    style: Style::Kick,
                    level: 5,
                    factor: 1.3,
                    boon: None,
                },
                GlobalTransform::default(),
                npcs::ClipActs,
            )
        };
        let kickers =
            [goblin, unmoved, hero, dead].map(|target| app.world_mut().spawn(kicker(target)).id());
        // An art not a kick keeps its mark for its own system.
        let other = app
            .world_mut()
            .spawn((
                Makes {
                    style: Style::Attacke,
                    ..kicker(goblin).0
                },
                npcs::ClipActs,
                GlobalTransform::default(),
            ))
            .id();
        app.update();
        // Each kick's art ends at its point; the other's goes on.
        for kicker in kickers {
            assert!(app.world().get::<Makes>(kicker).is_none());
            assert!(app.world().get::<npcs::ClipActs>(kicker).is_none());
        }
        assert!(app.world().get::<Makes>(other).is_some());
        // The living targets struck once each with the art's factor at its level, the dead not.
        let struck: Vec<_> = app
            .world()
            .resource::<Struck>()
            .0
            .iter()
            .map(|hit| (hit.attacker, hit.target, hit.share, hit.art, hit.kind))
            .collect();
        assert_eq!(
            struck,
            [
                (kickers[0], goblin),
                (kickers[1], unmoved),
                (kickers[2], hero)
            ]
            .map(|(by, target)| (by, target, 1.3, Some(5), fight::Kind::Art))
        );
        let sparked: Vec<_> = app
            .world()
            .resource::<Sparked>()
            .0
            .iter()
            .map(|spark| (spark.art, spark.on))
            .collect();
        assert_eq!(
            sparked,
            [(1068, goblin), (1068, unmoved), (1068, hero), (1068, dead)]
        );
        // The goblin of level 2, its chance `100·25/2` past any roll, slides 110 off.
        let knocked = app.world().get::<crate::making::Knocked>(goblin).unwrap();
        assert_eq!((knocked.by, knocked.left), (kickers[0], 110.0));
        assert!(app.world().get::<crate::making::Knocked>(unmoved).is_none());
        assert!(app.world().get::<crate::making::Knocked>(dead).is_none());
        // The hero is knocked by no creature's kick; the roll passed ends its slide.
        assert!(app.world().get::<crate::making::Knocked>(hero).is_none());
        assert!(app.world().get::<crate::fight::Pushed>(hero).is_none());
    }

    #[test]
    fn a_creatures_passed_kick_ends_the_heros_knock_down_slide_and_leaves_him_down() {
        // docs/re/arts.md, "The other classes' kicks" (`0x507C49`, `0x594D59`): a passed roll ends
        // the hero's knock-down's throw slide while keeping him down for his 5 s; a missed roll
        // leaves the slide running.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<fight::Rules>()
            .insert_resource(KickDice(crate::spawning::Rng::of(1, 2, 3)))
            .add_message::<fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::hit_sparks::Spark>()
            .add_systems(Update, kick);
        let hero_hit = app
            .world_mut()
            .spawn((
                Health {
                    current: 80,
                    most: 80,
                    level: 1,
                },
                crate::fight::Downed {
                    left: 5.0,
                    from: Vec3::new(-50.0, 0.0, 0.0),
                    thrown: 0.0,
                },
            ))
            .id();
        let hero_missed = app
            .world_mut()
            .spawn((
                Health {
                    current: 80,
                    most: 80,
                    level: 1,
                },
                crate::fight::Downed {
                    left: 5.0,
                    from: Vec3::new(-50.0, 0.0, 0.0),
                    thrown: 0.0,
                },
            ))
            .id();
        // Level 5 kick against level 1 hero has chance > 100 (always passes); level 0 has chance 0.
        for (target, level) in [(hero_hit, 5), (hero_missed, 0)] {
            app.world_mut().spawn((
                Makes {
                    target,
                    art: 1068,
                    style: Style::Kick,
                    level,
                    factor: 1.0,
                    boon: None,
                },
                GlobalTransform::default(),
                npcs::ClipActs,
            ));
        }
        app.update();
        let swings: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Blow>>()
            .drain()
            .collect();
        assert_eq!(swings.len(), 2);
        assert!(
            swings
                .iter()
                .all(|b| matches!(*b, crate::sfx::Blow::Swing { air: None, .. }))
        );
        let stopped = app.world().get::<crate::fight::Downed>(hero_hit).unwrap();
        assert_eq!(stopped.thrown, opensacred_rules::fight::KNOCKED_BACK);
        assert_eq!(stopped.left, 5.0);
        let sliding = app
            .world()
            .get::<crate::fight::Downed>(hero_missed)
            .unwrap();
        assert_eq!(sliding.thrown, 0.0);
        assert_eq!(sliding.left, 5.0);
    }

    #[test]
    fn a_creatures_thrown_dagger_uses_strict_less_than_for_touch_distance() {
        // docs/re/arts.md, "The Gladiator's" (`0x600340`, #5884): exact equality `distance ==
        // size + blade` does not touch, whereas strictly smaller distance hits.
        let hero_size = crate::arrows::size(minds::SIZE);
        let blade_size = 5.0;
        let run = |hero_x: f32| -> usize {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(crate::terrain::Heights::row(&[0x40; 4]))
                .insert_resource(DaggerDice(crate::spawning::Rng::of(1, 2, 3)))
                .add_message::<fight::Hit>()
                .add_systems(Update, daggers);
            let world = app.world_mut();
            let thrower = world.spawn_empty().id();
            let target = world
                .spawn((
                    crate::hero::Body::standing(),
                    GlobalTransform::from_translation(Vec3::new(hero_x, 0.0, 0.0)),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            world.spawn((
                Transform::default(),
                Thrown {
                    from: Vec2::ZERO,
                    to: Vec2::new(100.0, 0.0),
                    height: 10.0,
                    time: 10.0,
                    flown: 0.0,
                    level: None,
                    thrower,
                    target,
                    art: (1, 1.0),
                    values: None,
                    attributes: [0.0; 6],
                    thrower_type: 1,
                    times: 1.0,
                    size: blade_size,
                    look: None,
                },
            ));
            app.update();
            app.world()
                .resource::<Messages<fight::Hit>>()
                .iter_current_update_messages()
                .count()
        };
        assert_eq!(run(hero_size + blade_size), 0);
        assert_eq!(run(hero_size + blade_size - 0.1), 1);
    }

    #[test]
    fn brain_footer_stare_plays_laser_at_unity_rate_factor() {
        let mut world = World::new();
        world.init_resource::<Messages<crate::sfx::PlayAt>>();
        let starer = world
            .spawn(GlobalTransform::from_translation(Vec3::new(
                10.0, 0.0, 20.0,
            )))
            .id();
        let target = world.spawn_empty().id();
        stare(&mut world, (starer, target), (203, 5.0), 0);
        let plays: Vec<_> = world
            .resource_mut::<Messages<crate::sfx::PlayAt>>()
            .drain()
            .collect();
        assert_eq!(plays.len(), 1);
        assert_eq!(plays[0].sound, crate::sfx::Of::Id(casts::STARE_SOUND));
        assert_eq!(plays[0].rate, (0.5, crate::sfx::Roll::None));
    }
}
