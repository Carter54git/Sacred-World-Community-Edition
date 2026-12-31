//! Sweep and inventory helper commands (`pack`, `socket`, `use`) and their JSON outputs for
//! [`super::Command`] (#7214).

use bevy::prelude::*;
use opensacred_rules::equipment::{LEFT_HAND, RIGHT_HAND, may_use};
use opensacred_rules::smith;
use serde_json::{Value, json};

use crate::arts::HeroArts;
use crate::belt::{self, Potions};
use crate::combos::HeroCombos;
use crate::drops::Tables;
use crate::equipment::{refit_now, wearer};
use crate::fight::{Combat, Experience, Health, Rules};
use crate::followers::Follower;
use crate::hero::{Body, Hero};
use crate::npcs::Dies;
use crate::pickup::{Pack, Spent};
use crate::riding::Seat;
use crate::sets::WeaponSets;
use crate::sfx;

/// Book category (`items.pak +0x2E`).
const BOOK: u8 = 16;
/// Rune category (`items.pak +0x2E`).
const RUNE: u8 = 28;

/// Sub-action of `pack`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PackOp {
    /// Lists the backpack items, gold, books and quest items.
    List,
    /// Empties the backpack grid and held cursor item.
    Clear,
    /// Adds a generated or plain item directly into the backpack grid.
    Give {
        /// Item type in `items.ron`.
        item: u32,
        /// Level passed to the item maker (hero level when `None`).
        level: Option<u32>,
        /// Quality key (`0..=17`, 16 plain roll).
        key: u8,
        /// Plain table record without item maker rolls.
        plain: bool,
    },
}

/// Runs `pack`, `pack clear` or `pack give` and returns text lines plus JSON.
pub(super) fn pack_command(world: &mut World, op: PackOp) -> Result<(Vec<String>, Value), String> {
    let mut did = Vec::new();
    match op {
        PackOp::List => {}
        PackOp::Clear => {
            let mut pack = world
                .get_resource_mut::<Pack>()
                .ok_or("no game is played")?;
            let removed = pack.clear_grid();
            did.push(format!("cleared {removed} items from the backpack"));
        }
        PackOp::Give {
            item,
            level,
            key,
            plain,
        } => {
            let dropped = crate::drops::make_item(world, item, level, key, plain)?;
            let size = world
                .get_resource::<Tables>()
                .ok_or("the items' tables are not read yet")?
                .size(dropped.item);
            let mut pack = world
                .get_resource_mut::<Pack>()
                .ok_or("no game is played")?;
            if !pack.take(dropped.clone(), size) {
                return Err(format!("no room in the backpack for item {}", dropped.item));
            }
            did.push(format!("put type {} into the backpack", dropped.item));
        }
    }
    let pack = world.get_resource::<Pack>().ok_or("no game is played")?;
    let items_json: Vec<Value> = pack
        .items
        .iter()
        .map(|(key, dropped)| {
            let placed = pack.grid.items.iter().find(|p| p.key == *key);
            json!({
                "key": key,
                "type": dropped.item,
                "level": dropped.level,
                "amount": dropped.amount,
                "sockets": dropped.socketed.len(),
                "at": placed.map(|p| [p.at.0, p.at.1]),
                "size": placed.map(|p| [p.size.0, p.size.1]),
            })
        })
        .collect();
    let mut lines = did.clone();
    lines.push(format!(
        "pack: {} items, gold {}, {} books, {} quest items",
        pack.items.len(),
        pack.gold,
        pack.books.len(),
        pack.quest.len()
    ));
    for (key, dropped) in &pack.items {
        lines.push(format!(
            "  key {key}: type {} level {} sockets {}",
            dropped.item,
            dropped.level,
            dropped.socketed.len()
        ));
    }
    let json = json!({
        "did": did,
        "gold": pack.gold,
        "held": pack.held.as_ref().map(|h| json!({"key": h.key, "type": h.dropped.item})),
        "items": items_json,
        "books": pack.books,
        "quest": pack.quest.iter().map(|q| q.item).collect::<Vec<_>>(),
    });
    Ok((lines, json))
}

/// Request parameters for the `socket` command.
#[derive(Clone, Copy, Debug)]
pub(super) struct SocketRequest {
    /// Worn slot (`0..=18`, including weapon-set hands 12 and 13) when not targeting a pack key.
    pub slot: Option<u8>,
    /// Backpack item key when targeting a backpack item.
    pub pack_key: Option<u32>,
    /// Socketable item type to insert (`None` when `clear` is true).
    pub item: Option<u32>,
    /// Level for item maker generation.
    pub level: Option<u32>,
    /// Quality key for item maker generation.
    pub key: u8,
    /// Use plain table record for the socketable item.
    pub plain: bool,
    /// Blacksmith tier (`0..=5`).
    pub tier: u8,
    /// Empty all sockets on the target item instead of inserting.
    pub clear: bool,
}

/// Inserts a socketable item into a worn or backpack item's next free socket (or empties all
/// sockets when `clear` is true), recomputing hero combat stats when worn.
pub(super) fn socket_command(
    world: &mut World,
    req: SocketRequest,
) -> Result<(Vec<String>, Value), String> {
    if !req.clear && req.item.is_none() {
        return Err("give ITEM to socket, or --clear to empty sockets".into());
    }
    let socket_item = match req.item {
        Some(item) if !req.clear => Some(crate::drops::make_item(
            world, item, req.level, req.key, req.plain,
        )?),
        _ => None,
    };
    let tables = world
        .get_resource::<Tables>()
        .ok_or("the items' tables are not read yet")?;
    let socket_payload = socket_item.map(|dropped| {
        let category = tables.category(dropped.item);
        let values = dropped.values.unwrap_or_else(|| tables.values(&dropped));
        (dropped, values, category)
    });
    let target_info = world.resource_scope(|world, tables_ref: Mut<Tables>| {
        let (target_type, kinds, filled_count, action_line) = if let Some(pack_key) = req.pack_key {
            let mut pack = world
                .get_resource_mut::<Pack>()
                .ok_or("no game is played")?;
            let (_, target) = pack
                .items
                .iter_mut()
                .find(|(k, _)| *k == pack_key)
                .ok_or_else(|| format!("no item with key {pack_key} in the backpack"))?;
            let kinds = target
                .values
                .map_or_else(|| tables_ref.values(target).sockets, |v| v.sockets);
            let line = apply_socket(target, &kinds, socket_payload, req.tier, req.clear)?;
            (target.item, kinds, target.socketed.len(), line)
        } else {
            let slot = req
                .slot
                .ok_or("give SLOT (0..18) or --pack KEY to choose the item")?;
            if matches!(slot, LEFT_HAND | RIGHT_HAND) {
                let mut sets = world
                    .get_resource_mut::<WeaponSets>()
                    .ok_or("no weapon sets")?;
                let selected = sets.selected;
                let half = usize::from(slot - LEFT_HAND);
                let target = sets
                    .halves
                    .get_mut(selected)
                    .and_then(|halves| halves.get_mut(half))
                    .and_then(Option::as_mut)
                    .ok_or_else(|| format!("slot {slot} holds nothing"))?;
                let kinds = target
                    .values
                    .map_or_else(|| tables_ref.values(target).sockets, |v| v.sockets);
                let line = apply_socket(target, &kinds, socket_payload, req.tier, req.clear)?;
                (target.item, kinds, target.socketed.len(), line)
            } else {
                let mut pack = world
                    .get_resource_mut::<Pack>()
                    .ok_or("no game is played")?;
                let (_, target) = pack
                    .worn
                    .get_mut(usize::from(slot))
                    .and_then(Option::as_mut)
                    .ok_or_else(|| format!("slot {slot} holds nothing"))?;
                let kinds = target
                    .values
                    .map_or_else(|| tables_ref.values(target).sockets, |v| v.sockets);
                let line = apply_socket(target, &kinds, socket_payload, req.tier, req.clear)?;
                (target.item, kinds, target.socketed.len(), line)
            }
        };
        Ok::<_, String>((target_type, kinds, filled_count, action_line))
    })?;
    let (target_type, kinds, filled, action_line) = target_info;
    let stats = if req.pack_key.is_none() {
        refit_now(world)?;
        Some(crate::debug::stats(world, None)?)
    } else {
        None
    };
    let total_sockets = kinds.iter().filter(|&&k| k != 0).count();
    let mut lines = vec![action_line.clone()];
    if let Some(stats) = &stats {
        lines.extend(stats.lines());
    }
    let json = json!({
        "did": action_line,
        "slot": req.slot,
        "pack_key": req.pack_key,
        "item": target_type,
        "sockets_filled": filled,
        "sockets_total": total_sockets,
        "stats": stats.as_ref().map_or(Value::Null, crate::debug::Stats::json),
    });
    Ok((lines, json))
}

/// Applies a socket insertion or clear to `target` using `opensacred_rules::smith`.
fn apply_socket(
    target: &mut opensacred_rules::drops::Dropped,
    kinds: &[u8; opensacred_rules::fight::SOCKETS],
    payload: Option<(
        opensacred_rules::drops::Dropped,
        opensacred_rules::fight::ItemValues,
        u8,
    )>,
    tier: u8,
    clear: bool,
) -> Result<String, String> {
    if clear {
        let had = target.socketed.len();
        let _ = smith::take_out(target, 0);
        return Ok(format!("cleared {had} sockets on type {}", target.item));
    }
    let Some((socket_item, values, category)) = payload else {
        return Err("missing socket item".into());
    };
    let socket_type = socket_item.item;
    if smith::fill(target, kinds, (socket_item, values, category), tier).is_some() {
        let total = kinds.iter().filter(|&&k| k != 0).count();
        return Err(format!(
            "item {socket_type} (category {category}) refused for type {} ({}/{total} sockets filled)",
            target.item,
            target.socketed.len()
        ));
    }
    Ok(format!(
        "socketed type {socket_type} into type {} (tier {tier}, {}/{} sockets filled)",
        target.item,
        target.socketed.len(),
        kinds.iter().filter(|&&k| k != 0).count()
    ))
}

/// Uses an item (potion, book, rune or scripted `Use:` item) by type or backpack key, through
/// the game's own potion/rune/book handlers.
pub(super) fn use_command(
    world: &mut World,
    item: Option<u32>,
    pack_key: Option<u32>,
    follower: bool,
) -> Result<(Vec<String>, Value), String> {
    // 1. Resolve target item and optional pack key.
    let (resolved_item, key, scripted_fn) = match (pack_key, item) {
        (Some(key), _) => {
            let pack = world.get_resource::<Pack>().ok_or("no game is played")?;
            let dropped = pack
                .items
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, d)| d.clone())
                .ok_or_else(|| format!("no item with key {key} in the backpack"))?;
            let scripted = pack.use_of(key).map(str::to_owned);
            (dropped, Some(key), scripted)
        }
        (None, Some(item_type)) => {
            let dropped = crate::drops::make_item(world, item_type, None, 16, true)?;
            (dropped, None, None)
        }
        (None, None) => return Err("give ITEM or --key KEY to use".into()),
    };

    // 2. Scripted `Use:` binding takes priority (`Pack::use_of`).
    if let Some(function) = scripted_fn {
        if let Some(key) = key {
            if let Some(mut pack) = world.get_resource_mut::<Pack>() {
                pack.use_up(key);
            }
            world.write_message(Spent(resolved_item.item));
        }
        let outcome = crate::scripts::run_function_json(world, &function)?;
        let json = json!({
            "item": resolved_item.item,
            "kind": "script",
            "consumed": true,
            "function": function,
            "script": outcome.json,
        });
        return Ok((outcome.lines, json));
    }

    let category = world
        .get_resource::<Tables>()
        .ok_or("the items' tables are not read yet")?
        .category(resolved_item.item);

    // 3. Book / scroll (category 16).
    if category == BOOK {
        let new = {
            let mut pack = world
                .get_resource_mut::<Pack>()
                .ok_or("no game is played")?;
            let new = pack.read(resolved_item.item);
            if let Some(key) = key {
                pack.use_up(key);
            }
            new
        };
        world.write_message(Spent(resolved_item.item));
        let line = format!(
            "read book {}{}",
            resolved_item.item,
            if new { "" } else { " (already read)" }
        );
        let json = json!({
            "item": resolved_item.item,
            "kind": "book",
            "consumed": true,
            "new": new,
            "detail": line,
        });
        return Ok((vec![line], json));
    }

    // 4. Combat art rune (category 28).
    if category == RUNE {
        let (art, asks) = {
            let tables = world
                .get_resource::<Tables>()
                .ok_or("the items' tables are not read yet")?;
            let rules = world.get_resource::<Rules>().ok_or("no game is played")?;
            let art = tables
                .rune_art(resolved_item.item)
                .ok_or_else(|| format!("rune {} has no combat art", resolved_item.item))?;
            (art, tables.asks(&resolved_item, rules))
        };
        let hero_creature = world.get_resource::<Hero>().ok_or("no hero")?.creature;
        let hero_level = world.get_resource::<Experience>().map_or(1, |e| e.level);
        let combat = {
            let mut combats = world.query_filtered::<&Combat, With<Body>>();
            combats.iter(world).next().cloned()
        };
        let allowed = {
            let arts = world.get_resource::<HeroArts>();
            let w = wearer(hero_creature, hero_level, combat.as_ref(), arts);
            may_use(&w, &asks)
        };
        if !allowed {
            return Err(format!("the hero may not read rune {}", resolved_item.item));
        }
        let read_result = world
            .get_resource_mut::<HeroArts>()
            .ok_or("no hero arts")?
            .read_rune(art);
        match read_result {
            Ok(()) => {
                if let Some(key) = key
                    && let Some(mut pack) = world.get_resource_mut::<Pack>()
                {
                    pack.use_up(key);
                }
                world.write_message(Spent(resolved_item.item));
                let line = format!("read rune {}: art {art}", resolved_item.item);
                let json = json!({
                    "item": resolved_item.item,
                    "kind": "rune",
                    "art": art,
                    "consumed": true,
                    "detail": line,
                });
                return Ok((vec![line], json));
            }
            Err(err) => {
                return Err(format!(
                    "rune {} (art {art}) refused: {err:?}",
                    resolved_item.item
                ));
            }
        }
    }

    // 5. Potion (hero, mounted horse, or weakest hurt follower when `follower` is true).
    let is_potion = world
        .get_resource::<Potions>()
        .is_some_and(|potions| potions.0.drink(resolved_item.item).is_some());
    if is_potion {
        let consumed = world
            .run_system_cached_with(drink_by_command, (resolved_item.item, key, follower))
            .map_err(|e| e.to_string())??;
        let line = if consumed {
            format!("used potion {}", resolved_item.item)
        } else {
            format!("potion {} had no effect", resolved_item.item)
        };
        let json = json!({
            "item": resolved_item.item,
            "kind": "potion",
            "follower": follower,
            "consumed": consumed,
            "detail": line,
        });
        return Ok((vec![line], json));
    }

    Err(format!(
        "item {} (category {category}) is not a potion, rune, book or scripted item",
        resolved_item.item
    ))
}

/// Runs [`belt::drunk`] from `use` for the hero (healing a ridden horse too) or a follower.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn drink_by_command(
    In((item, key, for_follower)): In<(u32, Option<u32>, bool)>,
    mut commands: Commands,
    mut pack: ResMut<Pack>,
    healing: Option<Res<Potions>>,
    mut combos: Option<ResMut<HeroCombos>>,
    mut heroes: Query<
        (Entity, &mut Health, Option<&Seat>),
        (With<Body>, Without<Dies>, Without<Follower>),
    >,
    mut followers: Query<(Entity, &mut Health), (With<Follower>, Without<Body>, Without<Dies>)>,
    mut horses: Query<&mut Health, (Without<Body>, Without<Follower>, Without<Dies>)>,
    mut sounds: MessageWriter<sfx::Play>,
    mut spent: MessageWriter<Spent>,
) -> Result<bool, String> {
    let healing = healing.ok_or("potions are not initialised")?;
    let (hero, mut hero_health, seat) = heroes.iter_mut().next().ok_or("no living hero")?;
    let mut dice = crate::seed::dice(1311);
    let consumed = if for_follower {
        let Some((follower_entity, mut follower_health)) = followers
            .iter_mut()
            .filter(|(_, h)| h.most > 0 && h.current < h.most)
            .min_by_key(|(_, h)| h.most)
        else {
            return Err("no hurt follower to drink the potion".into());
        };
        belt::drunk(
            &mut commands,
            (follower_entity, false),
            (&mut follower_health, None),
            (item, &healing.0),
            (combos.as_deref_mut(), &mut sounds, &mut dice),
        )
    } else {
        let ridden_horse = seat.and_then(Seat::ridden);
        let mut horse = ridden_horse.and_then(|horse| horses.get_mut(horse).ok());
        let ok = belt::drunk(
            &mut commands,
            (hero, true),
            (&mut hero_health, horse.as_deref_mut()),
            (item, &healing.0),
            (combos.as_deref_mut(), &mut sounds, &mut dice),
        );
        if ok
            && let Some(horse_entity) = ridden_horse
            && matches!(
                healing.0.drink(item),
                Some(opensacred_rules::potions::Drink::Heals(_))
            )
        {
            commands.trigger(crate::blood_stains::Wash(horse_entity));
        }
        ok
    };
    if consumed {
        if let Some(key) = key {
            pack.use_up(key);
        }
        spent.write(Spent(item));
        belt::used_up(&mut sounds);
    }
    Ok(consumed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{self, Outcome};
    use crate::effects::Effects;
    use crate::fight::{Base, Combat, Health, Holding, Regenerates};
    use crate::game::AppState;
    use opensacred_rules::drops::{Dropped, Kind};
    use opensacred_rules::fight::ItemValues;

    fn playing_app() -> App {
        let mut app = App::new();
        let mut hero = Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = 1;
        app.insert_resource(State::new(AppState::InGame))
            .insert_resource(Pack::default())
            .insert_resource(Experience::default())
            .insert_resource(Rules::default())
            .insert_resource(hero)
            .insert_resource(WeaponSets::default())
            .insert_resource(crate::making::Selected::default())
            .insert_resource(HeroArts {
                arts: opensacred_rules::arts::Arts::default(),
                kind: 1,
                tables: std::sync::Arc::new(opensacred_data::tables::Arts::default()),
                skills: Vec::new(),
                shortening: opensacred_rules::arts::Shortening::default(),
                combo_uses: None,
                speeds: opensacred_rules::arts::Speeds::default(),
            })
            .insert_resource(HeroCombos::default())
            .insert_resource(Potions::default())
            .insert_resource(Tables::of_items(&[
                (100, 6, 0),  // armor (torso)
                (101, 6, 0),  // second armor
                (200, 8, 0),  // ring (socketable)
                (300, 16, 0), // book
                (5171, 9, 0), // healing potion
            ]))
            .add_message::<sfx::Play>()
            .add_message::<Spent>();
        let mut base = Base::default();
        base.0.id = 1;
        let combat = Combat(opensacred_rules::fight::combat(
            &base,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &Rules::default(),
        ));
        app.world_mut().spawn((
            Body::standing(),
            base,
            Holding::default(),
            combat,
            Regenerates::new(0.0),
            Health {
                current: 50,
                most: 100,
                level: 1,
            },
            Effects::default(),
            Transform::default(),
            GlobalTransform::default(),
        ));
        app
    }

    fn run(app: &mut App, line: &str) -> Outcome {
        command::run(app.world_mut(), line).unwrap_or_else(|e| panic!("{line}: {e}"))
    }

    #[test]
    fn pack_give_list_and_clear_work_with_json() {
        let mut app = playing_app();
        let given = run(&mut app, "pack give 100 --plain");
        let json = given.json.expect("pack JSON");
        assert_eq!(json["items"].as_array().unwrap().len(), 1);
        assert_eq!(json["items"][0]["type"], 100);
        let cleared = run(&mut app, "pack clear");
        let cjson = cleared.json.expect("pack clear JSON");
        assert_eq!(cjson["items"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn wear_discard_replaces_and_removes_without_filling_backpack() {
        let mut app = playing_app();
        run(&mut app, "wear 100 --discard");
        run(&mut app, "wear 101 --discard");
        assert!(app.world().resource::<Pack>().items.is_empty());
        run(&mut app, "wear --off 1 --discard");
        assert!(app.world().resource::<Pack>().items.is_empty());
        assert!(app.world().resource::<Pack>().worn[1].is_none());
    }

    #[test]
    fn skills_clear_and_effect_clear_and_arts_clear_reset_state() {
        let mut app = playing_app();
        let learned = run(&mut app, "skills learn 1 5");
        assert_eq!(learned.json.unwrap()["skills"].as_array().unwrap().len(), 1);
        let cleared = run(&mut app, "skills clear");
        assert_eq!(cleared.json.unwrap()["skills"].as_array().unwrap().len(), 0);
        let held = app
            .world_mut()
            .query_filtered::<&Base, With<Body>>()
            .iter(app.world())
            .next()
            .unwrap()
            .held();
        assert_eq!(held, 0);

        run(&mut app, "effect 33 10 --seconds 30");
        assert_eq!(
            app.world_mut()
                .query_filtered::<&Effects, With<Body>>()
                .iter(app.world())
                .next()
                .unwrap()
                .timed()
                .len(),
            1
        );
        let ec = run(&mut app, "effect --clear");
        assert!(ec.lines[0].contains("cleared 1"));
        assert_eq!(
            app.world_mut()
                .query_filtered::<&Effects, With<Body>>()
                .iter(app.world())
                .next()
                .unwrap()
                .timed()
                .len(),
            0
        );

        let cleared_arts = run(&mut app, "arts clear");
        assert_eq!(
            cleared_arts.json.unwrap()["arts"].as_array().unwrap().len(),
            0
        );
    }

    #[test]
    fn socket_and_clear_modify_worn_item_sockets() {
        let mut app = playing_app();
        let mut values = ItemValues::default();
        values.sockets[0] = 1;
        let armor = Dropped {
            kind: Kind::Armour,
            item: 100,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: Some(values),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        assert!(app.world_mut().resource_mut::<Pack>().wear_picked(armor, 1));
        let sock = run(&mut app, "socket 1 200 --plain --tier 1");
        let sjson = sock.json.expect("socket JSON");
        assert_eq!(sjson["sockets_filled"], 1);
        assert_eq!(sjson["sockets_total"], 1);
        let cleared = run(&mut app, "socket 1 --clear");
        assert_eq!(cleared.json.unwrap()["sockets_filled"], 0);
    }

    #[test]
    fn use_command_reads_books_and_drinks_potions() {
        let mut app = playing_app();
        let book = run(&mut app, "use 300");
        let bjson = book.json.expect("book JSON");
        assert_eq!(bjson["kind"], "book");
        assert_eq!(bjson["consumed"], true);
        assert_eq!(bjson["new"], true);

        let potion = run(&mut app, "use 5171");
        let pjson = potion.json.expect("potion JSON");
        assert_eq!(pjson["kind"], "potion");
        assert_eq!(pjson["consumed"], true);
        let hp = app
            .world_mut()
            .query_filtered::<&Health, With<Body>>()
            .iter(app.world())
            .next()
            .unwrap()
            .current;
        assert!(hp > 50);
    }

    #[test]
    fn unsaved_and_answer_return_structured_json() {
        let mut app = playing_app();
        let unsaved = run(&mut app, "unsaved 20");
        let ujson = unsaved.json.expect("unsaved JSON");
        assert_eq!(ujson["radius"], 20);
        assert!(ujson["creatures"].is_array());

        app.insert_resource(crate::talk::Shown::for_test(
            "Hello",
            &[("Accept", "q_accept")],
        ));
        let ans = run(&mut app, "answer");
        let ajson = ans.json.expect("answer JSON");
        assert_eq!(ajson["text"], "Hello");
        assert_eq!(ajson["buttons"][0]["function"], "q_accept");
        assert!(ajson["chosen"].is_null());
    }
}
