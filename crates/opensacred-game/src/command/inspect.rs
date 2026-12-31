//! Programmatic tooltip and bonus-list inspection commands (`tooltip`, `bonus-list`) and their
//! JSON outputs for [`super::Command`] (#7215).

use bevy::prelude::*;
use opensacred_rules::equipment::{LEFT_HAND, RIGHT_HAND};
use serde_json::{Value, json};

use crate::pickup::Pack;
use crate::sets::WeaponSets;
use crate::tooltip::{Line, Piece};

/// Target of the `tooltip` command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TooltipQuery {
    /// Generate or read an item by type and build its tooltip lines.
    Item {
        /// Item type in `items.ron`.
        item: u32,
        /// Level passed to the item maker (hero level when `None`).
        level: Option<u32>,
        /// Quality key (`0..=17`, 16 plain roll).
        key: u8,
        /// Use plain table record without item maker rolls.
        plain: bool,
        /// Format price as bought from a merchant rather than sold.
        buying: bool,
    },
    /// Build the tooltip lines of the item worn in equipment `slot` (`0..=18`).
    Worn {
        /// Equipment slot (`0..=18`, including weapon-set hands 12 and 13).
        slot: u8,
    },
    /// Build the tooltip lines of combat art or combo `art`.
    Art {
        /// Art or combo id.
        art: u16,
        /// Include the spells-page next-level block when held.
        next: bool,
    },
    /// Build the statistics window's description and level effects for `skill`.
    Skill {
        /// Skill id (`1..=33`).
        skill: u8,
        /// Skill level to evaluate (hero's current level when `None`, or 1 if unheld).
        level: Option<u32>,
    },
    /// Build the worn item-sets tooltip list.
    Sets,
}

/// Converts a tooltip [`Line`] into plain text (skipping inline image glyphs) and structured JSON.
fn line_to_json(line: &Line) -> (String, Value) {
    let mut text = String::new();
    let mut pieces = Vec::with_capacity(line.0.len());
    for piece in &line.0 {
        match piece {
            Piece::Text(chunk, colour) => {
                text.push_str(chunk);
                pieces.push(json!({
                    "text": chunk,
                    "colour": format!("{colour:08X}"),
                }));
            }
            Piece::Image(image, colour) => {
                pieces.push(json!({
                    "image": image,
                    "colour": format!("{colour:08X}"),
                }));
            }
        }
    }
    let obj = json!({
        "text": text,
        "pieces": pieces,
    });
    (text, obj)
}

/// Formats a list of tooltip [`Line`]s into plain text lines and JSON arrays.
fn lines_payload(lines: &[Line]) -> (Vec<String>, Vec<Value>) {
    let mut plain = Vec::with_capacity(lines.len());
    let mut structured = Vec::with_capacity(lines.len());
    for line in lines {
        let (text, obj) = line_to_json(line);
        plain.push(text);
        structured.push(obj);
    }
    (plain, structured)
}

/// Runs `tooltip` and returns plain console lines plus structured JSON.
pub(super) fn tooltip_command(
    world: &mut World,
    query: TooltipQuery,
) -> Result<(Vec<String>, Value), String> {
    match query {
        TooltipQuery::Item {
            item,
            level,
            key,
            plain,
            buying,
        } => {
            let dropped = crate::drops::make_item(world, item, level, key, plain)?;
            let lines = crate::tooltip::item_lines_for_world(world, &dropped, buying)?;
            let (plain_lines, structured) = lines_payload(&lines);
            let out_lines = if plain_lines.is_empty() {
                vec![format!("tooltip item {item}: none")]
            } else {
                plain_lines.clone()
            };
            let json = json!({
                "kind": "item",
                "item": dropped.item,
                "level": dropped.level,
                "buying": buying,
                "lines": structured,
                "plain": plain_lines,
            });
            Ok((out_lines, json))
        }
        TooltipQuery::Worn { slot } => {
            let dropped = if matches!(slot, LEFT_HAND | RIGHT_HAND) {
                let sets = world.get_resource::<WeaponSets>().ok_or("no weapon sets")?;
                let half = usize::from(slot - LEFT_HAND);
                sets.halves
                    .get(sets.selected)
                    .and_then(|halves| halves.get(half))
                    .and_then(Option::as_ref)
                    .cloned()
                    .ok_or_else(|| format!("slot {slot} holds nothing"))?
            } else {
                let pack = world.get_resource::<Pack>().ok_or("no game is played")?;
                pack.worn
                    .get(usize::from(slot))
                    .and_then(Option::as_ref)
                    .map(|(_, dropped)| dropped.clone())
                    .ok_or_else(|| format!("slot {slot} holds nothing"))?
            };
            let lines = crate::tooltip::item_lines_for_world(world, &dropped, false)?;
            let (plain_lines, structured) = lines_payload(&lines);
            let out_lines = if plain_lines.is_empty() {
                vec![format!("tooltip worn {slot}: none")]
            } else {
                plain_lines.clone()
            };
            let json = json!({
                "kind": "worn",
                "slot": slot,
                "item": dropped.item,
                "level": dropped.level,
                "lines": structured,
                "plain": plain_lines,
            });
            Ok((out_lines, json))
        }
        TooltipQuery::Art { art, next } => {
            let lines = crate::tooltip::art_lines_for_world(world, art, next)?;
            let (plain_lines, structured) = lines_payload(&lines);
            let out_lines = if plain_lines.is_empty() {
                vec![format!("tooltip art {art}: none")]
            } else {
                plain_lines.clone()
            };
            let json = json!({
                "kind": "art",
                "art": art,
                "next": next,
                "lines": structured,
                "plain": plain_lines,
            });
            Ok((out_lines, json))
        }
        TooltipQuery::Skill { skill, level } => {
            let tip = crate::statistics::skill_tooltip_for_world(world, skill, level)?;
            let mut plain_lines = Vec::new();
            if !tip.name.is_empty() {
                plain_lines.push(tip.name.clone());
            }
            if !tip.description.is_empty() {
                plain_lines.push(tip.description.clone());
            }
            plain_lines.push(tip.heading.clone());
            plain_lines.extend(tip.current.iter().cloned());
            if let Some(next_heading) = &tip.next_heading {
                plain_lines.push(next_heading.clone());
                plain_lines.extend(tip.next.iter().cloned());
            }
            let json = json!({
                "kind": "skill",
                "skill": tip.skill,
                "name": tip.name,
                "description": tip.description,
                "level": tip.level,
                "heading": tip.heading,
                "current": tip.current,
                "next_heading": tip.next_heading,
                "next": tip.next,
                "plain": plain_lines,
            });
            Ok((plain_lines, json))
        }
        TooltipQuery::Sets => {
            let lines = crate::tooltip::set_lines_for_world(world)?;
            let (plain_lines, structured) = lines_payload(&lines);
            let out_lines = if plain_lines.is_empty() {
                vec!["tooltip sets: none".to_owned()]
            } else {
                plain_lines.clone()
            };
            let json = json!({
                "kind": "sets",
                "lines": structured,
                "plain": plain_lines,
            });
            Ok((out_lines, json))
        }
    }
}

/// Splits a raw `<n>`-separated, `<colorl=XXXXXXXX>`-prefixed bonus list string into structured
/// entries and plain text lines.
fn parse_bonus_list(raw: &str) -> (Vec<String>, Vec<Value>) {
    if raw.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut plain = Vec::new();
    let mut entries = Vec::new();
    for segment in raw.split("<n>") {
        let (colour, text) = segment
            .strip_prefix("<colorl=")
            .and_then(|rest| rest.split_once('>'))
            .map_or((None, segment), |(colour, text)| (Some(colour), text));
        plain.push(text.to_owned());
        entries.push(json!({
            "text": text,
            "colour": colour,
        }));
    }
    (plain, entries)
}

/// Runs `bonus-list` and returns the hero's formatted bonus list as plain lines plus JSON.
pub(super) fn bonus_list_command(world: &mut World) -> Result<(Vec<String>, Value), String> {
    let raw = crate::bar_tips::hero_bonus_list(world)?;
    let (plain, entries) = parse_bonus_list(&raw);
    let out_lines = if plain.is_empty() {
        vec!["bonus-list: none".to_owned()]
    } else {
        plain.clone()
    };
    let json = json!({
        "raw": raw,
        "entries": entries,
        "plain": plain,
    });
    Ok((out_lines, json))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arts::HeroArts;
    use crate::command::{self, Outcome};
    use crate::drops::Tables;
    use crate::effects::Effects;
    use crate::fight::{Base, Combat, Experience, Health, Holding, Regenerates, Rules};
    use crate::game::AppState;
    use crate::hero::{Body, Hero};
    use opensacred_rules::drops::{Dropped, Kind};
    use opensacred_rules::fight::{Bonus, ItemValues};

    fn playing_app() -> App {
        let mut app = App::new();
        let mut hero = Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = 1;
        let mut base = Base::default();
        base.0.id = 1;
        let combat = Combat(opensacred_rules::fight::combat(
            &base,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &Rules::default(),
        ));
        app.insert_resource(State::new(AppState::InGame))
            .insert_resource(Pack::default())
            .insert_resource(Experience::default())
            .insert_resource(Rules::default())
            .insert_resource(hero)
            .insert_resource(WeaponSets::default())
            .insert_resource(HeroArts {
                arts: opensacred_rules::arts::Arts::default(),
                kind: 1,
                tables: std::sync::Arc::new(opensacred_data::tables::Arts::default()),
                skills: vec![(2, 5)],
                shortening: opensacred_rules::arts::Shortening::default(),
                combo_uses: None,
                speeds: opensacred_rules::arts::Speeds::default(),
            })
            .insert_resource(Tables::of_items(&[(100, 6, 0)]));
        app.world_mut().spawn((
            Body::standing(),
            base,
            Holding::default(),
            combat,
            Regenerates::new(0.0),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            Effects::default(),
        ));
        app
    }

    fn run(app: &mut App, line: &str) -> Outcome {
        command::run(app.world_mut(), line).unwrap_or_else(|e| panic!("{line}: {e}"))
    }

    #[test]
    fn tooltip_item_worn_skill_art_sets_return_structured_json() {
        let mut app = playing_app();

        let item = run(&mut app, "tooltip item 100 --plain");
        let ijson = item.json.expect("tooltip item JSON");
        assert_eq!(ijson["kind"], "item");
        assert_eq!(ijson["item"], 100);
        assert!(ijson["lines"].is_array());

        let armor = Dropped {
            kind: Kind::Armour,
            item: 100,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: Some(ItemValues::default()),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        assert!(app.world_mut().resource_mut::<Pack>().wear_picked(armor, 1));
        let worn = run(&mut app, "tooltip worn 1");
        let wjson = worn.json.expect("tooltip worn JSON");
        assert_eq!(wjson["kind"], "worn");
        assert_eq!(wjson["slot"], 1);
        assert_eq!(wjson["item"], 100);

        let skill = run(&mut app, "tooltip skill 2");
        let sjson = skill.json.expect("tooltip skill JSON");
        assert_eq!(sjson["kind"], "skill");
        assert_eq!(sjson["skill"], 2);
        assert_eq!(sjson["level"], 5);
        assert!(!sjson["current"].as_array().unwrap().is_empty());
        assert!(!sjson["next"].as_array().unwrap().is_empty());

        let art = run(&mut app, "tooltip art 1070");
        let ajson = art.json.expect("tooltip art JSON");
        assert_eq!(ajson["kind"], "art");
        assert_eq!(ajson["art"], 1070);

        let sets = run(&mut app, "tooltip sets");
        let set_json = sets.json.expect("tooltip sets JSON");
        assert_eq!(set_json["kind"], "sets");
        assert!(set_json["lines"].is_array());
    }

    #[test]
    fn bonus_list_returns_active_bonuses_and_parses_colour_tags() {
        let mut app = playing_app();
        let empty = run(&mut app, "bonus-list");
        assert_eq!(empty.lines, ["bonus-list: none"]);
        assert_eq!(empty.json.unwrap()["entries"].as_array().unwrap().len(), 0);

        let mut item = ItemValues::default();
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: 840,
            value: 15,
        };
        app.world_mut()
            .query_filtered::<&mut Holding, With<Body>>()
            .single_mut(app.world_mut())
            .unwrap()
            .0
            .items
            .push(item);

        let listed = run(&mut app, "bonus-list");
        let bjson = listed.json.expect("bonus-list JSON");
        let entries = bjson["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert!(entries[0]["colour"].as_str().is_some());
        assert!(entries[0]["text"].as_str().unwrap().contains("+15"));
    }
}
