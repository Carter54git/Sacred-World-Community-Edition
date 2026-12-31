//! The commands for testing that read the world (docs/10 §6, #521): the creatures about the hero
//! and a creature's fight values, as the original's driver prints them (`creatures`, `stats`,
//! docs/03 §3.8), so that a check reads the same lines from both games. And those that change a
//! creature (`effect`, `heal`, `hire`, `hold`), the cells that `spawn` and a summons stand their
//! creatures on ([`rings`], [`cells_about`]), and the creature of an id as the lines print it
//! ([`creature`]).

use bevy::prelude::*;
use serde_json::{Value, json};

use crate::effects::{Effects, Timed};
use crate::fight::{Combat, Health, Ranked};
use crate::hero::Body;
use crate::npcs::Dies;
use crate::terrain::{Heights, Level};
use crate::{ai, crowd, fight, paths};

/// The kinds of damage, as the lines name them (docs/re/fight.md).
const KINDS: [&str; 4] = ["physical", "fire", "magic", "poison"];

/// A creature as `creatures` lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub id: Entity,
    pub creature: u32,
    pub cell: (i32, i32),
    /// The building's floor it stands on, else its inside layer, if it stands inside.
    pub inside: Option<String>,
    pub health: Option<(u32, u32)>,
    pub level: u32,
    pub hostile: bool,
    pub awake: bool,
    pub fighting: bool,
    pub rank: fight::Rank,
    pub dying: bool,
    /// Whether it has a dialogue, which holds it (`+0x245`, `minds::Mind::dialogue`).
    pub dialogue: bool,
    /// The creature it fights, its target, as the original's driver names it (#630).
    pub target: Option<Entity>,
}

impl Listed {
    /// Its line: as the original's driver prints a creature, then what the game adds.
    pub fn line(&self) -> String {
        let (x, y) = self.cell;
        let mut line = format!("{} type {} cell {x},{y}", self.id, self.creature);
        if let Some(inside) = &self.inside {
            line.push_str(&format!(" {inside}"));
        }
        if let Some((current, most)) = self.health {
            line.push_str(&format!(" health {current}/{most}"));
        }
        line.push_str(&format!(" level {}", self.level));
        line.push_str(if self.hostile {
            " hostile"
        } else {
            " peaceful"
        });
        for (holds, what) in [
            (self.awake, " awake"),
            (self.fighting, " fighting"),
            (self.rank == fight::Rank::Champion, " champion"),
            (self.rank == fight::Rank::Boss, " boss"),
            (self.dying, " dying"),
            (self.dialogue, " dialogue"),
        ] {
            if holds {
                line.push_str(what);
            }
        }
        if let Some(target) = self.target {
            line.push_str(&format!(" target {target}"));
        }
        line
    }

    /// Its JSON object, of the values of its line ([`Self::line`]), its ids as the line prints
    /// them.
    pub fn json(&self) -> Value {
        json!({
            "id": self.id.to_string(),
            "type": self.creature,
            "cell": [self.cell.0, self.cell.1],
            "inside": self.inside,
            "health": self.health.map(|(current, most)| [current, most]),
            "level": self.level,
            "hostile": self.hostile,
            "awake": self.awake,
            "fighting": self.fighting,
            "rank": rank_name(self.rank),
            "dying": self.dying,
            "dialogue": self.dialogue,
            "target": self.target.map(|target| target.to_string()),
        })
    }
}

/// The name of the rank `rank` in the JSON of `creatures` and `stats`.
fn rank_name(rank: fight::Rank) -> &'static str {
    match rank {
        fight::Rank::Common => "common",
        fight::Rank::Champion => "champion",
        fight::Rank::Boss => "boss",
        fight::Rank::Levelled => "levelled",
    }
}

/// The creatures that `creatures` lists: those within `radius` cells of the hero, the nearest
/// first.
#[derive(Clone, Debug, PartialEq)]
pub struct Creatures {
    /// The radius in cells, along each axis.
    pub radius: i32,
    /// The creatures, the nearest first.
    pub listed: Vec<Listed>,
}

impl Creatures {
    /// Its lines: a head that counts them, then a line each ([`Listed::line`]).
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "{} creatures within {} cells of the hero",
            self.listed.len(),
            self.radius
        )];
        lines.extend(self.listed.iter().map(Listed::line));
        lines
    }

    /// Its JSON object: the radius and the creatures, an object each ([`Listed::json`]).
    pub fn json(&self) -> Value {
        json!({
            "radius": self.radius,
            "creatures": self.listed.iter().map(Listed::json).collect::<Vec<_>>(),
        })
    }
}

/// Where a creature on `level` stands, as the lines name it: `floor F` of a building, else its
/// inside layer; `None` on the ground.
fn inside(heights: Option<&Heights>, level: Level) -> Option<String> {
    level?;
    Some(match heights.and_then(|heights| heights.floor(level)) {
        Some((_, floor)) => format!("floor {floor}"),
        None => crate::overlay::place(level),
    })
}

/// The hero's world point.
fn hero(world: &mut World) -> Result<Vec3, String> {
    world
        .query_filtered::<&Transform, With<Body>>()
        .iter(world)
        .next()
        .map(|transform| transform.translation)
        .ok_or_else(|| "the hero is not in the world yet".into())
}

/// The creatures within `radius` cells of the hero along each axis, the nearest first, ties by
/// their ids.
pub fn creatures(world: &mut World, radius: u32) -> Result<Creatures, String> {
    let at = hero(world)?;
    let home = paths::cell_of(at.x, at.z);
    let radius = i32::try_from(radius).unwrap_or(i32::MAX);
    let mut query = world.query_filtered::<(
        Entity,
        &Transform,
        &ai::Mind,
        Option<&Health>,
        Option<&Ranked>,
        Option<&crowd::InTheWay>,
        Has<Dies>,
    ), Without<Body>>();
    let heights = world.get_resource::<Heights>();
    let mut found: Vec<(f32, Listed)> = query
        .iter(world)
        .filter_map(|(id, transform, mind, health, rank, way, dying)| {
            let here = transform.translation;
            let cell = paths::cell_of(here.x, here.z);
            if (cell.0 - home.0).abs() > radius || (cell.1 - home.1).abs() > radius {
                return None;
            }
            let listed = Listed {
                id,
                creature: mind.creature,
                cell,
                inside: inside(heights, way.and_then(|way| way.level)),
                health: health.map(|health| (health.current, health.most)),
                level: health.map_or(mind.level, |health| health.level),
                hostile: mind.hostile(),
                awake: mind.awake(),
                fighting: mind.fighting(),
                rank: rank.map_or_else(fight::Rank::default, |rank| rank.0),
                dying,
                dialogue: mind.dialogue,
                target: mind.foe(),
            };
            Some((here.distance(at), listed))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
    Ok(Creatures {
        radius,
        listed: found.into_iter().map(|(_, listed)| listed).collect(),
    })
}

/// A creature's fight values as `stats` prints them.
#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    /// Its id, `None` for the hero.
    pub id: Option<Entity>,
    pub creature: Option<u32>,
    pub health: Option<Health>,
    /// Its type's attributes (`Creature.pak`), where it keeps them: the hero's.
    pub attributes: Option<[u8; 6]>,
    pub combat: Option<Combat>,
    pub rank: fight::Rank,
    /// Its effects and their seconds still to hold (#763).
    pub effects: Vec<Timed>,
}

impl Stats {
    /// Its lines: as the original's driver prints them where the game has the values, already
    /// multiplied by the attack record (docs/re/fight.md).
    pub fn lines(&self) -> Vec<String> {
        let numbers = |values: &[f32]| {
            values
                .iter()
                .map(|v| format!("{v:.1}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut head = match self.id {
            Some(id) => format!("{id}"),
            None => "the hero".into(),
        };
        if let Some(creature) = self.creature {
            head.push_str(&format!(" type {creature}"));
        }
        if let Some(health) = self.health {
            head.push_str(&format!(
                " level {} health {}/{}",
                health.level, health.current, health.most
            ));
        }
        match self.rank {
            fight::Rank::Common => {}
            fight::Rank::Champion => head.push_str(" champion"),
            fight::Rank::Boss => head.push_str(" boss"),
            // A champion's levelling alone, which the original's lists show as nothing (#621).
            fight::Rank::Levelled => head.push_str(" levelled"),
        }
        let mut lines = vec![head];
        if let Some(attributes) = self.attributes {
            let attributes: Vec<String> = attributes.iter().map(u8::to_string).collect();
            lines.push(format!("attributes (base) {}", attributes.join(", ")));
        }
        match &self.combat {
            Some(combat) => {
                lines.push(format!("A {:.1}, D {:.1}", combat.attack, combat.defence));
                let least: Vec<f32> = combat.damage.iter().map(|[least, _]| *least).collect();
                let most: Vec<f32> = combat.damage.iter().map(|[_, most]| *most).collect();
                lines.push(format!(
                    "damage ({}) least {}, most {}",
                    KINDS.join(", "),
                    numbers(&least),
                    numbers(&most)
                ));
                lines.push(format!("resistances {}", numbers(&combat.resistance)));
                // The multipliers that the products above took, as the original's driver prints
                // its own, so that the raw values of the two can be compared (#2370).
                let exact = |values: &[f32]| {
                    values
                        .iter()
                        .map(f32::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                lines.push(format!(
                    "multipliers: damage {}, resistances {}, spells {}",
                    exact(&combat.multipliers),
                    exact(&combat.resistance_factors),
                    exact(&combat.spells)
                ));
                lines.push(format!("attack speed {:.0}", combat.speed));
            }
            None => lines.push("no fight values".into()),
        }
        lines.extend(self.effects.iter().map(|timed| {
            format!(
                "effect {} of {} (whole {}, art {}), {:.1} s left",
                timed.effect.id,
                timed.effect.value,
                timed.effect.whole,
                timed.effect.art,
                timed.left
            )
        }));
        lines
    }

    /// Its JSON object, of the values of its lines ([`Self::lines`]) as the game holds them,
    /// unrounded.
    pub fn json(&self) -> Value {
        let combat = self.combat.as_ref().map(|combat| {
            json!({
                "attack": combat.attack,
                "defence": combat.defence,
                "damage": combat.damage,
                "resistances": combat.resistance,
                "multipliers": {
                    "damage": combat.multipliers,
                    "resistances": combat.resistance_factors,
                    "spells": combat.spells,
                },
                "speed": combat.speed,
            })
        });
        let effects: Vec<Value> = self
            .effects
            .iter()
            .map(|timed| {
                json!({
                    "id": timed.effect.id,
                    "value": timed.effect.value,
                    "whole": timed.effect.whole,
                    "art": timed.effect.art,
                    "left": timed.left,
                })
            })
            .collect();
        json!({
            "id": self.id.map(|id| id.to_string()),
            "type": self.creature,
            "level": self.health.map(|health| health.level),
            "health": self.health.map(|health| [health.current, health.most]),
            "rank": rank_name(self.rank),
            "attributes": self.attributes,
            "combat": combat,
            "effects": effects,
        })
    }
}

/// The fight values of creature `id`, the hero's by default.
pub fn stats(world: &mut World, id: Option<Entity>) -> Result<Stats, String> {
    let stats = match id {
        None => {
            let mut query = world.query_filtered::<(
                Option<&Health>,
                Option<&Combat>,
                Option<&fight::Base>,
                Option<&Effects>,
            ), With<Body>>();
            let (health, combat, base, effects) = query
                .iter(world)
                .next()
                .ok_or("the hero is not in the world yet")?;
            // Its type, the night's form's by night (`forms`); its stats keep their record's.
            let kind = world
                .get_resource::<crate::arts::HeroArts>()
                .map(|arts| arts.kind);
            Stats {
                id: None,
                creature: kind.or(base.map(|base| base.id)),
                health: health.copied(),
                attributes: base.map(|base| base.attributes),
                combat: combat.copied(),
                rank: fight::Rank::Common,
                effects: effects
                    .map(|effects| effects.timed().to_vec())
                    .unwrap_or_default(),
            }
        }
        Some(id) => {
            let mut query = world.query::<(
                &ai::Mind,
                Option<&Health>,
                Option<&Combat>,
                Option<&Ranked>,
                Option<&Effects>,
            )>();
            let (mind, health, combat, rank, effects) = query
                .get(world, id)
                .map_err(|_| format!("{id} is no creature"))?;
            Stats {
                id: Some(id),
                creature: Some(mind.creature),
                health: health.copied(),
                attributes: None,
                combat: combat.copied(),
                rank: rank.map_or_else(fight::Rank::default, |rank| rank.0),
                effects: effects
                    .map(|effects| effects.timed().to_vec())
                    .unwrap_or_default(),
            }
        }
    };
    Ok(stats)
}

/// Gives creature `id`, the hero by default, `effect` for `seconds` (`effect`, #763).
pub fn effect(
    world: &mut World,
    id: Option<Entity>,
    effect: opensacred_rules::fight::Effect,
    seconds: f32,
) -> Result<String, String> {
    if seconds <= 0.0 {
        return Err("--seconds takes a time above 0".into());
    }
    let entity = match id {
        None => {
            let mut heroes = world.query_filtered::<Entity, With<Body>>();
            heroes
                .iter(world)
                .next()
                .ok_or("the hero is not in the world yet")?
        }
        Some(id) => {
            let mut creatures = world.query_filtered::<Entity, (With<ai::Mind>, Without<Dies>)>();
            creatures
                .get(world, id)
                .map_err(|_| format!("{id} is no living creature"))?
        }
    };
    let mut entity = world.entity_mut(entity);
    match entity.get_mut::<Effects>() {
        Some(mut effects) => effects.add(effect, seconds),
        None => {
            let mut effects = Effects::default();
            effects.add(effect, seconds);
            entity.insert(effects);
        }
    }
    let line = format!(
        "effect {} of {} (whole {}, art {}) for {seconds} s",
        effect.id, effect.value, effect.whole, effect.art
    );
    Ok(match id {
        Some(id) => format!("{id} {line}"),
        None => line,
    })
}

/// Clears every active effect on creature `id`, the hero by default (`effect --clear`).
pub fn clear_effects(world: &mut World, id: Option<Entity>) -> Result<String, String> {
    let entity = match id {
        None => {
            let mut heroes = world.query_filtered::<Entity, With<Body>>();
            heroes
                .iter(world)
                .next()
                .ok_or("the hero is not in the world yet")?
        }
        Some(id) => {
            let mut creatures = world.query_filtered::<Entity, (With<ai::Mind>, Without<Dies>)>();
            creatures
                .get(world, id)
                .map_err(|_| format!("{id} is no living creature"))?
        }
    };
    let removed = world
        .entity_mut(entity)
        .get_mut::<Effects>()
        .map_or(0, |mut effects| effects.clear());
    if id.is_none() {
        let _ = crate::equipment::refit_now(world);
    }
    Ok(match id {
        Some(id) => format!("{id}: cleared {removed} effects"),
        None => format!("cleared {removed} effects"),
    })
}

/// Creature `id`'s health, the hero's by default, to its most or to `to` (`heal`), at most its
/// most.
pub fn heal(world: &mut World, id: Option<Entity>, to: Option<u32>) -> Result<String, String> {
    if to == Some(0) {
        return Err("--to takes 1 to the most health".into());
    }
    let target = match id {
        None => {
            let mut heroes = world.query_filtered::<Entity, (With<Health>, With<Body>)>();
            heroes
                .iter(world)
                .next()
                .ok_or("the hero is not in the world yet")?
        }
        Some(id) => {
            let mut creatures = world.query_filtered::<Entity, (With<Health>, Without<Dies>)>();
            creatures
                .get(world, id)
                .map_err(|_| format!("{id} is no living creature"))?
        }
    };
    let line = {
        let mut health = world
            .get_mut::<Health>(target)
            .ok_or("the creature has no health")?;
        health.current = to.map_or(health.most, |to| to.min(health.most));
        format!("health {}/{}", health.current, health.most)
    };
    world.trigger(crate::blood_stains::Wash(target));
    Ok(match id {
        Some(id) => format!("{id} {line}"),
        None => line,
    })
}

/// Holds the creature `id` still for `seconds` (`hold`, #4116), as the original's driver holds
/// one from outside (docs/re/ai.md, "A hold set from outside"): its walk and its strikes taken
/// off as the plant cage takes them, then held for `seconds` without clamping to the stun minimum
/// ([`ai::Mind`]'s `held_for`), out of its fight, its timer's count set back by the seconds; or,
/// with `on` false, let go at its next frame, its count put to its period (`let_go`).
pub fn hold(world: &mut World, id: Entity, on: bool, seconds: f32) -> Result<String, String> {
    if on && (seconds.is_nan() || seconds <= 0.0) {
        return Err("--seconds takes more than 0".into());
    }
    let mut creature = world
        .get_entity_mut(id)
        .map_err(|_| format!("{id} is no creature"))?;
    if creature.contains::<Dies>() {
        return Err(format!("{id} is dying"));
    }
    if on {
        creature.remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
    }
    let mut mind = creature
        .get_mut::<ai::Mind>()
        .ok_or_else(|| format!("{id} is no creature"))?;
    if on {
        mind.held_for(seconds);
        Ok(format!("{id} held for {seconds} s"))
    } else {
        mind.let_go(0.0);
        Ok(format!("{id} let go"))
    }
}

/// Hires the creature `id` as the hero's follower, as a script's `0x4B` hires it
/// (`followers::Hired`, carried out at the next frame).
pub fn hire(world: &mut World, id: Entity) -> Result<String, String> {
    let mut creature = world
        .get_entity_mut(id)
        .map_err(|_| format!("{id} is no creature"))?;
    if creature.contains::<Dies>() {
        return Err(format!("{id} is dying"));
    }
    creature.insert(crate::followers::Hired(crate::followers::Hire::Fights));
    Ok(format!("{id} is hired"))
}

/// How far about a cell, in cells along each axis, a summons looks for cells to stand its
/// creatures on.
const SPAWN_REACH: i32 = 16;

/// `count` cells for the console's `spawn` about `centre`, as the original's driver takes them
/// (`cellsAbout`, `tools/original/agent.js`), so that both games make a type on the same cells:
/// `centre` first, then ring by ring, each row by row, whatever the cells are, a liquid's or a
/// wall's too; but never the hero's cell `hero`.
pub fn rings(centre: (i32, i32), count: usize, hero: (i32, i32)) -> Vec<(i32, i32)> {
    (0..)
        .flat_map(|ring: i32| {
            (-ring..=ring).flat_map(move |dy| {
                (-ring..=ring)
                    .filter(move |dx: &i32| dx.abs().max(dy.abs()) == ring)
                    .map(move |dx| (centre.0 + dx, centre.1 + dy))
            })
        })
        .filter(|&cell| cell != hero)
        .take(count)
        .collect()
}

/// Up to `count` cells for creatures about `centre` on `level` (a summons): `centre` first where
/// a creature may step into it, then the nearest others ring by ring within [`SPAWN_REACH`],
/// never the hero's cell `hero`; `centre` alone where none may be stepped into.
pub fn cells_about(
    heights: &Heights,
    centre: (i32, i32),
    level: Level,
    count: usize,
    hero: (i32, i32),
) -> Vec<(i32, i32)> {
    let mut cells = Vec::new();
    'rings: for ring in 0..=SPAWN_REACH {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if dx.abs().max(dy.abs()) != ring {
                    continue;
                }
                let cell = (centre.0 + dx, centre.1 + dy);
                if cell != hero && heights.walkable_on(cell, level) {
                    cells.push(cell);
                    if cells.len() == count {
                        break 'rings;
                    }
                }
            }
        }
    }
    if cells.is_empty() && count > 0 {
        cells.push(centre);
    }
    cells
}

/// The creature whose id the lines print as `text` (`5450v1`), or whose index it is (`5450`).
pub fn creature(world: &mut World, text: &str) -> Result<Entity, String> {
    let mut minds = world.query_filtered::<Entity, With<ai::Mind>>();
    minds
        .iter(world)
        .find(|id| {
            let shown = id.to_string();
            shown == text
                || shown
                    .split_once('v')
                    .is_some_and(|(index, _)| index == text)
        })
        .ok_or_else(|| format!("{text} is no creature"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn combat() -> Combat {
        Combat(opensacred_rules::fight::Combat {
            attack: 31.0,
            defence: 25.5,
            damage: [[4.0, 9.0], [0.0, 0.0], [1.0, 2.5], [0.0, 0.0]],
            resistance: [3.0, 0.0, 0.0, 10.0],
            damping: [0; 4],
            speed: 140.0,
            pace: 130.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: opensacred_rules::fight::CAST_SPEED,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 31.0,
            defence_base: 25.5,
        })
    }

    #[test]
    fn a_creature_lists_as_the_originals_driver_prints_it() {
        let listed = Listed {
            id: Entity::from_raw_u32(5450).unwrap(),
            creature: 688,
            cell: (3253, 2867),
            inside: None,
            health: Some((83, 83)),
            level: 1,
            hostile: false,
            awake: false,
            fighting: false,
            rank: fight::Rank::Common,
            dying: false,
            dialogue: false,
            target: None,
        };
        assert_eq!(
            listed.line(),
            format!(
                "{} type 688 cell 3253,2867 health 83/83 level 1 peaceful",
                listed.id
            )
        );
        let fighter = Listed {
            inside: Some("floor 2".into()),
            hostile: true,
            awake: true,
            fighting: true,
            rank: fight::Rank::Champion,
            dialogue: true,
            target: Some(Entity::from_raw_u32(471).unwrap()),
            ..listed.clone()
        };
        assert!(
            fighter.line().ends_with(&format!(
                "floor 2 health 83/83 level 1 hostile awake fighting champion dialogue target {}",
                Entity::from_raw_u32(471).unwrap()
            )),
            "{}",
            fighter.line()
        );
        // The JSON of the same values; the head and the lines of the list made of them.
        assert_eq!(
            fighter.json(),
            json!({
                "id": fighter.id.to_string(),
                "type": 688,
                "cell": [3253, 2867],
                "inside": "floor 2",
                "health": [83, 83],
                "level": 1,
                "hostile": true,
                "awake": true,
                "fighting": true,
                "rank": "champion",
                "dying": false,
                "dialogue": true,
                "target": Entity::from_raw_u32(471).unwrap().to_string(),
            })
        );
        assert_eq!(listed.json()["inside"], Value::Null);
        assert_eq!(listed.json()["target"], Value::Null);
        assert_eq!(listed.json()["rank"], "common");
        let list = Creatures {
            radius: 20,
            listed: vec![listed.clone(), fighter.clone()],
        };
        assert_eq!(
            list.lines(),
            [
                "2 creatures within 20 cells of the hero".to_string(),
                listed.line(),
                fighter.line()
            ]
        );
        assert_eq!(
            list.json(),
            json!({ "radius": 20, "creatures": [listed.json(), fighter.json()] })
        );
    }

    #[test]
    fn stats_print_the_fight_values() {
        let stats = Stats {
            id: None,
            creature: Some(1),
            health: Some(Health {
                current: 100,
                most: 119,
                level: 1,
            }),
            attributes: Some([20, 12, 18, 10, 14, 9]),
            combat: Some(combat()),
            rank: fight::Rank::Common,
            effects: Vec::new(),
        };
        assert_eq!(
            stats.lines(),
            [
                "the hero type 1 level 1 health 100/119",
                "attributes (base) 20, 12, 18, 10, 14, 9",
                "A 31.0, D 25.5",
                "damage (physical, fire, magic, poison) least 4.0, 0.0, 1.0, 0.0, most 9.0, 0.0, \
                 2.5, 0.0",
                "resistances 3.0, 0.0, 0.0, 10.0",
                "multipliers: damage 1, 1, 1, 1, resistances 1, 1, 1, 1, spells 1, 1, 1, 1",
                "attack speed 140",
            ]
        );
        // The JSON of the same values, unrounded.
        assert_eq!(
            stats.json(),
            json!({
                "id": null,
                "type": 1,
                "level": 1,
                "health": [100, 119],
                "rank": "common",
                "attributes": [20, 12, 18, 10, 14, 9],
                "combat": {
                    "attack": 31.0,
                    "defence": 25.5,
                    "damage": [[4.0, 9.0], [0.0, 0.0], [1.0, 2.5], [0.0, 0.0]],
                    "resistances": [3.0, 0.0, 0.0, 10.0],
                    "multipliers": {
                        "damage": [1.0, 1.0, 1.0, 1.0],
                        "resistances": [1.0, 1.0, 1.0, 1.0],
                        "spells": [1.0, 1.0, 1.0, 1.0],
                    },
                    "speed": 140.0,
                },
                "effects": [],
            })
        );
        // A creature's, a boss of no fight values, with an effect.
        let boss = Stats {
            id: Some(Entity::from_raw_u32(7).unwrap()),
            creature: Some(689),
            health: None,
            attributes: None,
            combat: None,
            rank: fight::Rank::Boss,
            effects: vec![Timed {
                effect: opensacred_rules::fight::Effect::new(
                    opensacred_rules::arts::DOMINATED,
                    0.5,
                ),
                left: 2.0,
                source: None,
            }],
        };
        let json = boss.json();
        assert_eq!(json["id"], Entity::from_raw_u32(7).unwrap().to_string());
        assert_eq!(
            (&json["rank"], &json["combat"]),
            (&json!("boss"), &Value::Null)
        );
        assert_eq!(
            (&json["health"], &json["level"]),
            (&Value::Null, &Value::Null)
        );
        assert_eq!(json["effects"][0]["id"], 13);
        assert_eq!(json["effects"][0]["value"], 0.5);
        assert_eq!(json["effects"][0]["left"], 2.0);
    }

    #[test]
    fn spawn_stands_creatures_about_a_cell_off_the_heros() {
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
        let sector = |cells| Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        // Grass, water at (5, 5).
        let mut cells = vec![cell(0x40); SIDE * SIDE];
        cells[5 * SIDE + 5] = cell(0x92);
        let mut heights = Heights::default();
        heights.add(&sector(cells));
        // A walkable centre first, then its ring, row by row.
        assert_eq!(
            cells_about(&heights, (10, 10), None, 3, (0, 0)),
            [(10, 10), (9, 9), (10, 9)]
        );
        // About the water: its ring, but the hero's cell (4, 4).
        assert_eq!(
            cells_about(&heights, (5, 5), None, 3, (4, 4)),
            [(5, 4), (6, 4), (4, 5)]
        );
        // Nothing to stand on: the centre alone.
        let mut heights = Heights::default();
        heights.add(&sector(vec![cell(0x92); SIDE * SIDE]));
        assert_eq!(cells_about(&heights, (5, 5), None, 4, (0, 0)), [(5, 5)]);
    }

    #[test]
    fn the_consoles_spawn_takes_the_drivers_cells() {
        // The centre, then its ring row by row, whatever the cells are.
        assert_eq!(rings((5, 5), 4, (0, 0)), [(5, 5), (4, 4), (5, 4), (6, 4)]);
        // Never the hero's cell, the centre by default.
        assert_eq!(rings((5, 5), 2, (5, 5)), [(4, 4), (5, 4)]);
        assert_eq!(rings((5, 5), 9, (5, 5)).len(), 8 + 1);
        assert!(rings((5, 5), 0, (0, 0)).is_empty());
    }

    #[test]
    fn an_id_finds_its_creature() {
        let mut world = World::new();
        world.spawn_empty();
        let mind = ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [1.0, 2.0], (76, 0));
        let goblin = world.spawn(mind).id();
        assert_eq!(creature(&mut world, &goblin.to_string()), Ok(goblin));
        let index = goblin.to_string();
        let index = index.split_once('v').unwrap().0;
        assert_eq!(creature(&mut world, index), Ok(goblin));
        assert!(creature(&mut world, "999").is_err());
    }

    #[test]
    fn hold_holds_for_the_exact_seconds_without_clamping_to_two() {
        use opensacred_rules::minds::{Senses, Settled, Spot};
        let mut world = World::new();
        let mut mind = ai::Mind::new(Vec3::ZERO, 1, (false, true), None, [70.0, 180.0], (76, 8));
        mind.send_at_hero();
        let id = world.spawn(mind).id();
        assert_eq!(
            hold(&mut world, id, true, 1.0),
            Ok(format!("{id} held for 1 s"))
        );
        let mut rng = crate::spawning::Rng::of(1, 2, 3);
        let senses = |dt| Senses {
            dt,
            seen: false,
            here: Spot::default(),
            hero: Spot::new(50.0, 0.0),
            hero_moves: false,
            hero_held: false,
            looked_held: false,
            hero_idle: true,
            takes_on: true,
            walking: false,
            striking: false,
            hero_down: false,
            sliding: false,
            flight: false,
            hero_size: 20,
            foes: &[],
            listed: &[],
            own: 1.0,
            ranked: false,
            fellow_fights: false,
            followed: false,
            settled: Settled::default(),
        };
        let mut mind = world.get_mut::<ai::Mind>(id).unwrap();
        assert!(mind.held() && !mind.fighting());
        for _ in 0..9 {
            mind.thinks
                .think(&senses(0.1), |_| true, || false, |_| true, &mut rng);
        }
        assert!(mind.held());
        mind.thinks
            .think(&senses(0.11), |_| true, || false, |_| true, &mut rng);
        assert!(!mind.held());
    }
}
