use std::collections::BTreeMap;

use opensacred_data::luau::Entry;
use opensacred_data::netscript::Body;

use super::*;

/// A runtime of the Luau files `sources` (name, source), each function indexed by its key.
fn runtime(sources: &[(&str, &str)]) -> Runtime {
    runtime_of(sources, Index::default())
}

/// The runtime of `sources`, their functions added to `index`.
fn runtime_of(sources: &[(&str, &str)], mut index: Index) -> Runtime {
    let mut bytecode = BTreeMap::new();
    for &(file, source) in sources {
        bytecode.insert(
            file.to_owned(),
            opensacred_scripts::compile(source).expect("the test's source compiles"),
        );
        for line in source.lines() {
            if let Some(key) = line
                .trim()
                .strip_prefix("F[\"")
                .and_then(|rest| rest.split_once('"'))
                .map(|(key, _)| key)
            {
                index
                    .functions
                    .entry(key.to_owned())
                    .or_default()
                    .push(Entry {
                        file: file.to_owned(),
                        key: key.to_owned(),
                    });
            }
        }
    }
    Runtime::new("TEST", index, move |file| bytecode.get(file).cloned())
        .expect("the runtime starts")
}

#[test]
fn the_rewards_are_the_calls_of_their_records() {
    // `AddExp`, `AddGold` and `Gewinn`, the last by its English call (#1388).
    let kinds = REWARDS.map(opensacred_data::luau::kind_of);
    assert_eq!(kinds, [Some(17), Some(18), Some(125)]);
}

/// The records' types.
fn kinds(records: &[Record]) -> Vec<u16> {
    records.iter().map(|r| r.kind).collect()
}

#[test]
fn the_start_runs_the_quests_sections_in_the_middle_of_their_transitions() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 def_pos { _01 = \"POS_AUFTRAG_15004\", _0B = { 3370, 2524 } }\n\
                 set_up_quest { _0B = 15004 }\n\
                 set_up_quest { _0B = 7 }\n\
                 set_up_quest { _0B = 15004 }\n\
                 set_up_quest { _0B = 1 }\n\
                 trigger_quest { _0B = 1 }\n\
                 trigger_quest { _0B = 2 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests.luau",
            "local F = {}\n\
                 F[\"QIS_OnSetUp15004\"] = function()\n\
                 create_npc { _02 = 288, _04 = \"POS_AUFTRAG_15004\", _0E = true }\n\
                 return true\n\
                 end\n\
                 F[\"QIS_Trigger1\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnEnter1\"] = function()\n\
                 create_npc { _02 = 679, _04 = \"novizin1\" }\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnEnter2\"] = function()\n\
                 create_npc { _02 = 679, _04 = \"novizin2\" }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    let records = records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    // Quest 15004's giver after its first set-up alone; quest 1, set up and triggered, its
    // trigger through, entered with its novice; quest 2, never set up, not.
    assert_eq!(kinds(&records), [23, 21, 1, 21, 21, 21, 20, 1, 20]);
    let Body::Operands(novice) = &records[7].body else {
        panic!("the novice has operands");
    };
    assert!(
        novice
            .iter()
            .any(|o| o.tag == 0x02 && o.value == opensacred_data::netscript::Value::I32(679))
    );
    assert!(state.quests.in_log(1) && !state.quests.in_log(2));
}

/// The compasses' records (#1462): a position by its `DefPos` and a quest's number, waiting
/// for a quest not yet entered; an object by its name, and a position by its numbers, for
/// the running function's quest; `rad:N` the radius.
#[test]
fn the_compasses_records_point_the_quests_markers() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 def_pos { _01 = \"ziel\", _0B = { 3370, 2524 } }\n\
                 quest_compass_pos { _01 = \"ziel\", _0B = 1 }\n\
                 set_up_quest { _0B = 1 }\n\
                 trigger_quest { _0B = 1 }\n\
                 set_up_quest { _0B = 120 }\n\
                 trigger_quest { _0B = 120 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/1.luau",
            "local F = {}\n\
                 F[\"QIS_Trigger1\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnEnter1\"] = function()\n\
                 quest_compass_obj { _01 = \"res:17095\" }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/120.luau",
            "local F = {}\n\
                 F[\"QIS_Trigger120\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnEnter120\"] = function()\n\
                 quest_compass_pos { _01 = \"rad:500\", _0B = { 30, 40 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    // The position waited for quest 1, whose `OnEnter` then pointed it at its novice.
    assert_eq!(
        state.quests.marker(quests::Marker::Main),
        Some(&quests::Compass {
            target: quests::Target::Named("res:17095".into()),
            radius: quests::COMPASS_RADIUS,
        })
    );
    assert_eq!(
        state.quests.marker(quests::Marker::Side),
        Some(&quests::Compass {
            target: quests::Target::Cell(30, 40),
            radius: 500,
        })
    );
    assert!(state.quests.take_fresh());
}

/// The quest book's records (#1560): `QuestBook`'s title and lines into the quest's entry by
/// their resources' names, `SetQuestInfo`'s chapter into the running function's quest's.
#[test]
fn the_quest_books_records_write_the_logs_entries() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 set_up_quest { _0B = 1 }\n\
                 trigger_quest { _0B = 1 }\n\
                 quest_book { _01 = \"Res:NQ_Log_Qend\", _0B = { 1, 1 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/1.luau",
            "local F = {}\n\
                 F[\"QIS_Trigger1\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnEnter1\"] = function()\n\
                 quest_book { _01 = \"Res:R10NQ01_Log_Title\", _0B = { 1, 0 } }\n\
                 quest_book { _01 = \"res:17095\", _0B = { 1, 1 } }\n\
                 set_quest_info { _0B = 2 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    let hash = |name: &str| opensacred_data::text::sacred_hash(name.as_bytes());
    let entry = &state.quests.book()[0];
    assert_eq!(entry.title, Some(hash("R10NQ01_Log_Title")));
    assert_eq!(entry.lines, [hash("17095"), hash("NQ_LOG_QEND")]);
    assert_eq!(entry.chapter, 2);
}

#[test]
fn the_variables_hold_what_the_scripts_set_and_the_tests_read_them() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             set_var { _01 = \"SoldatCnt\", _0B = 565943 }\n\
             set_var_bit { _01 = \"bits\", _0B = { 0, 3 } }\n\
             unset_var_bit { _01 = \"bits\", _0B = 0 }\n\
             inc_var { _01 = \"count\", _0B = 2 }\n\
             inc_var { _01 = \"count\", _0B = -5 }\n\
             rnd_var { _01 = \"pool\", _0B = { 0, 3 } }\n\
             if test { _6D = { 0, \"SoldatCnt\" } } then def_pos { _01 = \"a\", _0B = { 1, 1 } } end\n\
             if test { _49 = { 3, \"bits\" } } then def_pos { _01 = \"b\", _0B = { 1, 1 } } end\n\
             if test { _49 = { 0, \"bits\" } } then def_pos { _01 = \"c\", _0B = { 1, 1 } } end\n\
             if test { _48 = { 2, \"count\" } } then def_pos { _01 = \"d\", _0B = { 1, 1 } } end\n\
             if test { _48 = { 0, \"missing\" } } then def_pos { _01 = \"e\", _0B = { 1, 1 } } end\n\
             if test { _A0 = true } then def_pos { _01 = \"f\", _0B = { 1, 1 } } end\n\
             if test { _91 = true } then def_pos { _01 = \"i\", _0B = { 1, 1 } } end\n\
             if test { _52 = \"TYPE_NPC_GLADIATOR\" } then def_pos { _01 = \"g\", _0B = { 1, 1 } } end\n\
             if test { _52 = \"TYPE_NPC_SERAPHIM\" } then def_pos { _01 = \"h\", _0B = { 1, 1 } } end\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    let records = records(
        &runtime,
        ("TYPE_NPC_GLADIATOR", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    let variables = &state.variables;
    assert_eq!(variables.get("bits"), Some(8));
    // A negative step that would lower it keeps the old value (`0x49C930`).
    assert_eq!(variables.get("count"), Some(2));
    assert!((0..=3).contains(&variables.value("pool")));
    // `a`, `b` and `d` held, `f` a game of one player and `g` the hero's tree; `c` a bit
    // cleared, `e` a missing variable, `h` another tree, `i` a network game.
    let named: Vec<String> = records
        .iter()
        .filter(|r| r.kind == 23)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => ops.iter().find_map(|o| match &o.value {
                opensacred_data::netscript::Value::Str(name) => Some(name.clone()),
                _ => None,
            }),
            _ => None,
        })
        .collect();
    assert_eq!(named, ["a", "b", "d", "f", "g"]);
    // Every tag of these tests is known now, `0xA0` and `0x91` too.
    assert!(runtime.unknown().is_empty(), "{:?}", runtime.unknown());
}

#[test]
fn underworld_tree_prefix_matches_hero_type_test_52() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             if test { _52 = \"TYPE_NPC_ZWERG\" } then def_pos { _01 = \"dwarf\", _0B = { 1, 1 } } end\n\
             if test { _52 = \"TYPE_NPC_SERAPHIM\" } then def_pos { _01 = \"seraphim\", _0B = { 1, 1 } } end\n\
             if test { _52 = \"TYPE_NPC_DAEMONIN\" } then def_pos { _01 = \"daemon\", _0B = { 1, 1 } } end\n\
             if test { _52 = \"TYPE_NPC_GLADIATOR\" } then def_pos { _01 = \"gladiator\", _0B = { 1, 1 } } end\n\
             return true\n\
             end\n\
             return F",
    )]);
    let names_for = |tree: &str| -> Vec<String> {
        let mut state = quests::Scripts::default();
        let mut rng = Rng::of(0, 0, SEED);
        records(
            &runtime,
            (tree, &HashSet::new()),
            (START, 0),
            &mut state,
            &mut rng,
            &mut Vec::new(),
        )
        .iter()
        .filter(|r| r.kind == 23)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => ops.iter().find_map(|o| match &o.value {
                opensacred_data::netscript::Value::Str(name) => Some(name.clone()),
                _ => None,
            }),
            _ => None,
        })
        .collect()
    };
    assert_eq!(names_for("addon-type_npc_zwerg"), ["dwarf"]);
    assert_eq!(names_for("ADDON-TYPE_NPC_DAEMONIN"), ["daemon"]);
    assert_eq!(names_for("type_npc_gladiator"), ["gladiator"]);
}

#[test]
fn the_tests_read_the_difficulty_and_the_heros_quest_bits() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             set_var_bit { _01 = \"HeroQBit\", _0B = 4 }\n\
             set_var_bit { _01 = \"heroqbit\", _0B = 102 }\n\
             set_var_bit { _01 = \"HEROQBIT\", _0B = 103 }\n\
             unset_var_bit { _01 = \"HeroQBit\", _0B = 103 }\n\
             if test { _96 = true } then def_pos { _01 = \"bronze\", _0B = { 1, 1 } } end\n\
             if test { _97 = true } then def_pos { _01 = \"silver\", _0B = { 1, 1 } } end\n\
             if test { _9B = 4 } then def_pos { _01 = \"won\", _0B = { 1, 1 } } end\n\
             if test { _9C = 4 } then def_pos { _01 = \"not_won\", _0B = { 1, 1 } } end\n\
             if test { _9C = 5 } then def_pos { _01 = \"open\", _0B = { 1, 1 } } end\n\
             if test { _9C = 6 } then def_pos { _01 = \"apart\", _0B = { 1, 1 } } end\n\
             if test { _9B = 102 } then def_pos { _01 = \"later\", _0B = { 1, 1 } } end\n\
             if test { _9B = 103 } then def_pos { _01 = \"cleared\", _0B = { 1, 1 } } end\n\
             if test { _9B = { 4, 102 } } then def_pos { _01 = \"both_set\", _0B = { 1, 1 } } end\n\
             if test { _9B = { 4, 103 } } then def_pos { _01 = \"one_unset\", _0B = { 1, 1 } } end\n\
             if test { _9C = { 5, 6 } } then def_pos { _01 = \"both_clear\", _0B = { 1, 1 } } end\n\
             if test { _9C = { 5, 4 } } then def_pos { _01 = \"one_set\", _0B = { 1, 1 } } end\n\
             return true\n\
             end\n\
             return F",
    )]);
    // On silver: `_97` holds, `_96` not; the bits 4 and 102 set, whatever the name's case, the
    // bit 103 set and cleared, and the bits 5 and 6 clear, 102 no alias of 6.
    let mut state = quests::Scripts {
        difficulty: 1,
        ..quests::Scripts::default()
    };
    let mut rng = Rng::of(0, 0, SEED);
    let records = records(
        &runtime,
        ("TYPE_NPC_GLADIATOR", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    let named: Vec<String> = records
        .iter()
        .filter(|r| r.kind == 23)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => ops.iter().find_map(|o| match &o.value {
                opensacred_data::netscript::Value::Str(name) => Some(name.clone()),
                _ => None,
            }),
            _ => None,
        })
        .collect();
    assert_eq!(
        named,
        [
            "silver",
            "won",
            "open",
            "apart",
            "later",
            "both_set",
            "both_clear"
        ]
    );
    assert!(runtime.unknown().is_empty());
    // Silver's bits alone, in the quest bits and not in a variable.
    let mut bits = quests::QuestBits::default();
    bits.set(1, 4, true);
    bits.set(1, 102, true);
    assert_eq!(state.quest_bits, bits);
    assert_eq!(state.variables.get(QUEST_BITS), None);
}

#[test]
fn the_follower_test_holds_for_the_heros_followers_and_its_horse() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"follows\"] = function()\n\
             if test { _40 = \"Res:18103\" } then\n\
             set_hp { _01 = \"res:1\", _0B = 10 }\n\
             else\n\
             set_hp { _01 = \"res:2\", _0B = 20 }\n\
             end\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let healed = |effects: Effects| -> Vec<Option<String>> {
        effects.healths.into_iter().map(|h| h.name).collect()
    };
    // Nobody follows the hero: the `else`.
    assert_eq!(healed(live.run_named("follows")), [Some("res:2".into())]);
    // Wilbur among its followers, named in another case: the `then`.
    live.party = HashSet::from(["res:18103".to_owned()]);
    assert_eq!(healed(live.run_named("follows")), [Some("res:1".into())]);
    assert!(
        live.vm.runtime.unknown().is_empty(),
        "{:?}",
        live.vm.runtime.unknown()
    );

    // The party: the hero's followers, not another's, and its own horse.
    let (hero, other) = (
        Entity::from_raw_u32(1).unwrap(),
        Entity::from_raw_u32(2).unwrap(),
    );
    let party = party_of(
        hero,
        [
            (hero, "Res:18103"),
            (other, "res:17437"),
            (hero, "res:17459"),
        ]
        .into_iter(),
        Some("RES:900"),
    );
    assert_eq!(
        party,
        HashSet::from(["res:18103", "res:17459", "res:900"].map(str::to_owned))
    );
}

#[test]
fn a_death_runs_its_function_by_its_name_once_its_group_is_dead() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"tot1201\"] = function()\n\
             if not group_is_dead { _0B = 1201 } then\n\
             return false\n\
             end\n\
             set_hp { _01 = \"res:17631\", _0B = 50 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    // Another of the group lives, somewhere: the function stops at its guard.
    live.living = HashSet::from([npcs::SCRIPT_GROUP | 1201]);
    assert!(live.run_named("TOT1201").healths.is_empty());
    // The last of it dies: the function runs on, found by its name case aside.
    live.living = HashSet::new();
    let effects = live.run_named("TOT1201");
    assert_eq!(
        effects.healths,
        [SetHealth {
            name: Some("res:17631".into()),
            share: 50
        }]
    );
    assert!(live.run_named("no_such_function").healths.is_empty());
}

#[test]
fn a_dialogue_gives_its_window_its_texts_buttons_and_sounds() {
    let runtime = runtime(&[
        (
            "quests/22.luau",
            "local F = {}\n\
             F[\"Dialog:auftrag22\"] = function()\n\
             text { _1E = \"first\" }\n\
             text { _1E = \"replaced\" }\n\
             text { _1E = \"added\", _7C = true }\n\
             play_sound { _01 = \"replaced\" }\n\
             set_button { _01 = { \"Res:1024\", \"trigger22\" } }\n\
             set_button { _01 = { \"x\", \"nothing\" } }\n\
             return true\n\
             end\n\
             F[\"Dialog:notmage\"] = function()\n\
             if not del_dlg {} then\n\
             return false\n\
             end\n\
             text { _1E = \"never\" }\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "start.luau",
            "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             return F",
        ),
    ]);
    let mut live = live(runtime);
    // A quest's dialogue waits for its quest.
    assert!(
        live.talk("auftrag22")
            .is_some_and(|e| e.window.texts.is_empty())
    );
    live.state.quests.set_up(22, &mut |_| true);
    let window = live.talk("AUFTRAG22").expect("the dialogue runs").window;
    assert_eq!(window.texts, ["replaced", "added"]);
    assert_eq!(window.sounds, ["replaced"]);
    assert_eq!(window.buttons, [("Res:1024".into(), "trigger22".into())]);
    assert!(!window.untalks);
    // `DelDlg` takes the dialogue away and stops the function.
    let window = live.talk("notmage").expect("the dialogue runs").window;
    assert!(window.untalks && window.texts.is_empty());
    assert!(live.talk("no_such").is_none());
}

#[test]
fn a_creature_or_object_made_of_a_colour_and_variant_starts_its_sparks() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"grab\"] = function()\n\
             create_npc { _02 = 32, _04 = \"CPOS:HERO\", _79 = { 16711680, 1 } }\n\
             create_obj { _04 = \"CPOS:HERO\", _54 = 3, _79 = { 16777215, 4 } }\n\
             create_obj { _04 = { 3236, 2511, 2 }, _54 = 0, _79 = { 16777215, 4 } }\n\
             create_obj { _02 = 5171, _04 = { 3236, 2511, 0 }, _79 = { 16777215, 4 } }\n\
             create_obj { _02 = 5171, _04 = { 3236, 2511, 0 }, _79 = { 16777215, 0 } }\n\
             create_obj { _02 = 5171, _04 = { 3236, 2511, 0 } }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run_named("grab");
    // A grave's monster in a red ring at the hero, its random items in white sparks, at the
    // hero and at a cell on its floor; none for an object of a type (`BRUNNEN`'s potion), of the
    // variant 0 or without a colour.
    let at = |at: Option<&str>, cell, floor, colour, variant| Partikel {
        at: at.map(str::to_owned),
        cell,
        floor,
        colour,
        variant,
        power_up: None,
    };
    assert_eq!(
        effects.particles,
        [
            at(Some("hero"), None, 0, 0xFFFF_0000, 1),
            at(Some("hero"), None, 0, 0xFFFF_FFFF, 4),
            at(None, Some((3236, 2511)), 2, 0xFFFF_FFFF, 4),
        ]
    );
}

#[test]
fn a_play_sound_plays_at_once_but_a_creatures_under_the_anim_mode() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"audio\"] = function()\n\
             play_sound { _01 = \"SOUND_FX_SCSERA_AUDIO_6_3_2\" }\n\
             play_sound { _01 = { \"SOUND_FX_THUNDER01\", \"res:18800\" } }\n\
             set_anim_mode {}\n\
             play_sound { _01 = { \"SOUND_FX_THUNDER01\", \"res:18801\" } }\n\
             play_sound { _01 = { \"line\", \"\" } }\n\
             set_play_mode {}\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run_named("audio");
    // Outside the mode a creature's plays at once too; under it, a creature's waits in its
    // queue (`npcs`), one of an empty name plays at once.
    assert_eq!(
        effects.window.sounds,
        ["SOUND_FX_SCSERA_AUDIO_6_3_2", "SOUND_FX_THUNDER01", "line"]
    );
    assert_eq!(
        effects
            .records
            .iter()
            .filter(|record| record.kind == 104)
            .count(),
        4
    );
}

#[test]
fn a_partikel_of_a_second_name_waits_its_turn_under_the_anim_mode() {
    // As the add-on's ritual, whose `Partikel`s name the caster twice (#1890).
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"ritual\"] = function()\n\
             particles { _01 = { \"res:17791\", \"res:17791\" }, _0B = { -2, -1, 16711680, 1 } }\n\
             set_anim_mode {}\n\
             particles { _01 = { \"res:17791\", \"res:17791\" }, _0B = { -2, -5, 16711680, 1 } }\n\
             particles { _01 = \"res:17791\", _0B = { 10, 10, 16711680, 1 } }\n\
             set_play_mode {}\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run_named("ritual");
    // At once outside the mode and of one name; under it, the second name's waits in its
    // queue (`npcs`), its record handed on.
    let at_once: Vec<Option<&str>> = effects
        .particles
        .iter()
        .map(|partikel| partikel.at.as_deref())
        .collect();
    assert_eq!(at_once, [Some("res:17791"), Some("res:17791")]);
    assert_eq!(effects.particles[1].cell, Some((10, 10)));
    assert_eq!(
        effects
            .records
            .iter()
            .filter(|record| record.kind == 99)
            .count(),
        3
    );
}

#[test]
fn a_function_shows_the_player_its_texts_and_begins_the_heros_own_talks() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"exit01\"] = function()\n\
             info_player { _01 = \"res:17631\", _0B = 1 }\n\
             info_player { _0B = 5 }\n\
             info_player { _0B = 101 }\n\
             game_end { _0B = 0 }\n\
             popup { _01 = \"Dialog_Stein\" }\n\
             npc_talk_to { _01 = { \"res:17240\", \"HERO\" }, _09 = \"auftrag2002\" }\n\
             npc_talk_to { _01 = \"res:17267\", _09 = \"ziel2303\" }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run_named("exit01");
    // The modes without a text, a movie's among them, and `GameEnd`'s extro.
    assert_eq!(
        effects.infos,
        [
            (1, "res:17631".to_owned()),
            (5, String::new()),
            (101, String::new()),
            (GAME_END, String::new())
        ]
    );
    // An `NPC_TalkTo` of one name begins nothing.
    assert_eq!(
        effects.popups,
        [
            Begins::Own("Dialog_Stein".into()),
            Begins::With {
                creature: "res:17240".into(),
                dialogue: "auftrag2002".into()
            }
        ]
    );
}

#[test]
fn the_kills_and_the_items_collected_run_their_functions_once_counted() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"bounty\"] = function()\n\
             set_on_kill { _02 = 691, _05 = \"ok_10252\", _0B = 2 }\n\
             set_drop { _02 = { 38, 6005 }, _0B = 75 }\n\
             set_drop { _02 = { 38, 6006 }, _0B = 50 }\n\
             set_on_collect { _02 = 38, _0B = 2, _41 = \"oc_10250\" }\n\
             return true\n\
             end\n\
             F[\"OK_10252\"] = function()\n\
             set_hp { _0B = 100 }\n\
             return true\n\
             end\n\
             F[\"oc_10250\"] = function()\n\
             set_hp { _0B = 50 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.creatures = HashSet::from([38, 691]);
    live.run_named("bounty");
    // The first kill counts, the second runs the function by its name case aside; each
    // count tells its line, the last the text 17631 before the function's own.
    let first = live.kill(691);
    assert!(first.healths.is_empty());
    assert_eq!(first.infos, [(COUNT_MODE, "count:691:1:2".to_owned())]);
    assert!(live.kill(190).infos.is_empty());
    let last = live.kill(691);
    assert_eq!(last.healths.len(), 1);
    assert_eq!(
        last.infos.first(),
        Some(&(COUNT_MODE, "res:17631".to_owned()))
    );
    assert!(live.kill(691).healths.is_empty());
    // Both `SetDrop` items of creature 38 satisfy creature-typed `SetOnCollect`; another item
    // does not.
    assert_eq!(live.wanted_collect(), [(vec![6005, 6006], 2)]);
    assert!(live.collect(1).is_none());
    let first_item = live.collect(6005).expect("6005 is counted");
    assert!(first_item.healths.is_empty());
    assert_eq!(
        first_item.infos,
        [(COUNT_MODE, "count:6005:1:2".to_owned())]
    );
    let collected = live.collect(6006).expect("6006 is counted");
    assert_eq!(collected.healths.len(), 1);
    assert_eq!(
        collected.infos.first(),
        Some(&(COUNT_MODE, "res:17643".to_owned()))
    );
    assert!(live.collect(6005).is_none());
    assert!(live.collect(6006).is_none());
}

/// `scripts::collect` counts `TakenForCollect`, records it in `state.state.items` (using `"-1"`
/// when unnamed so `QuestItems` does not lock up), runs `SetOnCollect` before `Take:`, and leaves
/// `wanted_collect()` empty; `take_for_quest` likewise uses `"-1"` for unnamed `0x8E` items.
#[test]
fn collect_and_take_for_quest_record_items_and_order_take_after_collect() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"gather\"] = function()\n\
             set_on_collect { _02 = 6005, _0B = 1, _41 = \"oc_1\" }\n\
             return true\n\
             end\n\
             F[\"oc_1\"] = function()\n\
             set_var { _01 = \"order\", _0B = 1 }\n\
             return true\n\
             end\n\
             F[\"take_1\"] = function()\n\
             if test { _48 = { 1, \"order\" } } then set_var { _01 = \"order\", _0B = 2 } end\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.run_named("gather");
    assert!(live.wants_collect(6005));
    let mut app = bevy::app::App::new();
    live.insert_into(app.world_mut());
    app.init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<crate::rewards::QuestWon>()
        .add_message::<crate::pickup::TakenForCollect>()
        .add_message::<crate::pickup::TakenForQuest>()
        .add_systems(Update, (collect, take_for_quest).chain());
    app.world_mut()
        .write_message(crate::pickup::TakenForCollect {
            item: 6005,
            name: None,
            take: Some("take_1".into()),
        });
    app.world_mut().write_message(crate::pickup::TakenForQuest {
        item: 6048,
        take: None,
        index: Some(0),
        name: None,
    });
    app.world_mut().write_message(crate::pickup::TakenForQuest {
        item: 6049,
        take: None,
        index: Some(1),
        name: Some("res:6049".into()),
    });
    app.update();
    let live = app.world().resource::<ScriptState>();
    // `oc_1` ran before `take_1` (setting `order` 1 -> 2), and `wanted_collect` is now empty.
    assert_eq!(live.variable("order"), 2);
    assert!(live.wanted_collect().is_empty());
    assert!(!live.wants_collect(6005));
    // Unnamed items use `"-1"` (no key-0 lockup, so subsequent items still enter the list).
    assert_eq!(
        live.quests_items(),
        [
            (6005, "-1".to_owned()),
            (6048, "-1".to_owned()),
            (6049, "res:6049".to_owned()),
        ]
    );
}

#[test]
fn taken_for_quest_does_not_trigger_set_on_collect_and_chains_after_collect() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"gather\"] = function()\n\
             set_on_collect { _02 = 6048, _0B = 1, _41 = \"oc_6048\" }\n\
             set_var { _01 = \"oc_ran\", _0B = 0 }\n\
             return true\n\
             end\n\
             F[\"oc_6048\"] = function()\n\
             set_var { _01 = \"oc_ran\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.run_named("gather");
    assert!(live.wants_collect(6048));
    let mut app = bevy::app::App::new();
    live.insert_into(app.world_mut());
    app.init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<crate::rewards::QuestWon>()
        .add_message::<crate::pickup::TakenForCollect>()
        .add_message::<crate::pickup::TakenForQuest>()
        .add_systems(Update, (collect, take_for_quest).chain());
    // Branch 2 (`TakenForQuest`) adds the item to `state.items` without running `SetOnCollect`.
    app.world_mut().write_message(crate::pickup::TakenForQuest {
        item: 6048,
        take: None,
        index: Some(0),
        name: Some("res:6048".into()),
    });
    app.update();
    let live = app.world().resource::<ScriptState>();
    assert_eq!(live.variable("oc_ran"), 0);
    assert_eq!(live.quests_items(), [(6048, "res:6048".to_owned())]);
    assert!(!live.wanted_collect().is_empty());
    assert!(live.wants_collect(6048));
}

#[test]
fn a_counts_line_is_the_types_name_the_count_done_the_middle_and_the_count_asked() {
    use opensacred_data::text::message;
    let texts = crate::lines::Texts::of(&format!(
        "{} = Bandit
{} = of
",
        message("691"),
        message("COUNT_MIDDLE")
    ));
    assert_eq!(
        count_line(&count_key(691, 1, 5), &texts).as_deref(),
        Some("Bandit:1 of 5")
    );
    assert_eq!(count_line(&count_key(692, 1, 5), &texts), None);
    assert_eq!(count_line("res:17631", &texts), None);
}

#[test]
fn a_creature_that_its_deaths_function_heals_rises() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             set_on_kill { _02 = 691, _05 = \"ok_done\", _0B = 2 }\n\
             return true\n\
             end\n\
             F[\"tot2203\"] = function()\n\
             set_hp { _01 = \"res:17260\", _0B = 0 }\n\
             set_hp { _01 = \"res:17260\", _0B = 50 }\n\
             set_hp { _01 = \"res:99999\", _0B = 25 }\n\
             return true\n\
             end\n\
             F[\"tot_low\"] = function()\n\
             set_hp { _01 = \"res:17261\", _0B = 1 }\n\
             return true\n\
             end\n\
             F[\"tot_undead\"] = function()\n\
             set_var { _01 = \"undead_ran\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.run_named(START);
    let mut app = bevy::app::App::new();
    live.insert_into(app.world_mut());
    app.init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .init_resource::<Due>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<crate::rewards::QuestWon>()
        .add_systems(Update, (deaths, npcs::script_healths).chain());
    let mut effects_with_bleed = crate::effects::Effects::default();
    effects_with_bleed.add(opensacred_rules::fight::Effect::new(23, 10.0), 5.0);
    effects_with_bleed.add(opensacred_rules::fight::Effect::new(7, 10.0), 5.0);
    let mut target_fns = quests::DeathFunctions::default();
    target_fns.add("tot2203");
    let mut target_mind = Mind::new(
        bevy::math::Vec3::ZERO,
        0,
        (false, true),
        None,
        [70.0, 180.0],
        (691, 2),
    );
    assert!(target_mind.send_at_hero());
    let target = app
        .world_mut()
        .spawn((
            OnDeath(target_fns),
            ScriptName("res:17260".into()),
            Health {
                current: 0,
                most: 300,
                level: 10,
            },
            Dies::default(),
            target_mind,
            effects_with_bleed,
            npcs::Walk::run(bevy::math::Vec3::X * 100.0, None, 180.0),
            npcs::Strikes::for_test(bevy::ecs::entity::Entity::PLACEHOLDER),
            npcs::ShotEnded::default(),
            npcs::StrikeEnded,
            crate::creature_casts::Casting::new(
                5,
                0,
                bevy::ecs::entity::Entity::PLACEHOLDER,
                bevy::math::Vec3::ZERO,
            ),
        ))
        .id();
    let mut low_fns = quests::DeathFunctions::default();
    low_fns.add("tot_low");
    let low = app
        .world_mut()
        .spawn((
            OnDeath(low_fns),
            ScriptName("res:17261".into()),
            Health {
                current: 0,
                most: 50,
                level: 1,
            },
            Dies::default(),
        ))
        .id();
    let mut undead_fns = quests::DeathFunctions::default();
    undead_fns.add("tot_undead");
    let mut rising_dies = Dies::default();
    rising_dies.rises = true;
    let undead = app
        .world_mut()
        .spawn((
            OnDeath(undead_fns),
            ScriptName("res:17262".into()),
            Health {
                current: 0,
                most: 200,
                level: 5,
            },
            rising_dies,
            Mind::new(
                bevy::math::Vec3::ZERO,
                0,
                (false, true),
                None,
                [70.0, 180.0],
                (691, 2),
            ),
        ))
        .id();
    let bystander = app
        .world_mut()
        .spawn((
            ScriptName("res:99999".into()),
            Health {
                current: 200,
                most: 200,
                level: 10,
            },
        ))
        .id();
    app.update();
    let world = app.world();
    // `target` rose through `0x53E460(1)`: 100% HP (300, not 150), `Dies` gone, effect 23 cleared
    // while effect 7 stays, AI and actions reset to idle, `SetOnKill` still counted 1 of 2, and
    // its `SetHP` entries consumed.
    assert!(!world.entity(target).contains::<Dies>());
    assert_eq!(world.get::<Health>(target).map(|h| h.current), Some(300));
    assert!(world.get::<OnDeath>(target).is_some_and(|d| d.0.is_empty()));
    let kept_effects = world.get::<crate::effects::Effects>(target).unwrap();
    assert!(!kept_effects.holds(23) && kept_effects.holds(7));
    let target_mind = world.get::<Mind>(target).unwrap();
    assert!(!target_mind.fighting() && target_mind.foe().is_none());
    assert!(!world.entity(target).contains::<npcs::Walk>());
    assert!(!world.entity(target).contains::<npcs::Strikes>());
    assert!(!world.entity(target).contains::<npcs::ShotEnded>());
    assert!(!world.entity(target).contains::<npcs::StrikeEnded>());
    assert!(
        !world
            .entity(target)
            .contains::<crate::creature_casts::Casting>()
    );
    // `low` has `50 * 1 / 100 == 0`: stays dead and does not rise-then-die in `script_healths`.
    assert!(world.entity(low).contains::<Dies>());
    assert_eq!(world.get::<Health>(low).map(|h| h.current), Some(0));
    // Class-5 rising undead skipped `SetOnKill`, yet still ran its `0x05` death function.
    assert!(world.entity(undead).contains::<Dies>());
    assert_eq!(world.resource::<ScriptState>().variable("undead_ran"), 1);
    assert_eq!(
        world.resource::<Infos>().0,
        [(COUNT_MODE, "count:691:1:2".to_owned())]
    );
    // `SetHP` for another creature (`res:99999`) was not consumed and ran in `script_healths`.
    assert_eq!(world.get::<Health>(bystander).map(|h| h.current), Some(50));
    assert!(world.resource::<Healths>().0.is_empty());
}

#[test]
fn a_call_whose_turn_came_runs_its_function_into_the_world() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"sprich_15\"] = function()\n\
             set_hp { _01 = \"res:18103\", _0B = 50 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut app = bevy::app::App::new();
    live(runtime).insert_into(app.world_mut());
    app.init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .insert_resource(Due(vec!["sprich_15".into()]))
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<crate::rewards::QuestWon>()
        .add_systems(Update, run_due);
    app.update();
    let world = app.world();
    assert!(world.resource::<Due>().0.is_empty());
    assert_eq!(world.resource::<Healths>().0.len(), 1);
    assert_eq!(world.resource::<WorldRecords>().0.len(), 1);
}

#[test]
fn the_scripts_move_the_heros_home() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"OMO-1leave_rg1\"] = function()\n\
             set_npc_state { _01 = \"res:17459\", _39 = true, _4D = { 3230, 2766, 0 } }\n\
             set_npc_state { _01 = \"HERO\", _4D = { 3230, 2769, 0 } }\n\
             return true\n\
             end\n\
             F[\"start_again\"] = function()\n\
             start_position { _0B = { 3236, 2511, 1 } }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    // Another creature's home is not the hero's.
    assert_eq!(
        live.run("OMO-1leave_rg1", 0).home,
        Some(Teleport {
            cell: (3230, 2769),
            layer: 0,
            heading: None,
        })
    );
    // A `StartPosition` puts the hero there and makes it its home.
    let start = Teleport {
        cell: (3236, 2511),
        layer: 1,
        heading: None,
    };
    let effects = live.run("start_again", 0);
    assert_eq!(
        (effects.teleports, effects.home),
        (vec![start], Some(start))
    );
}

#[test]
fn a_set_hp_names_its_creature_or_the_hero() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"tot1202\"] = function()\n\
             set_hp { _01 = \"Res:17163\", _0B = 0 }\n\
             set_hp { _01 = \"HERO\", _0B = 150 }\n\
             set_hp { _0B = 25 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let set = |name: Option<&str>, share| SetHealth {
        name: name.map(str::to_owned),
        share,
    };
    assert_eq!(
        live.run("tot1202", 0).healths,
        [set(Some("res:17163"), 0), set(None, 100), set(None, 25)]
    );
}

#[test]
fn a_call_naming_a_creature_under_the_anim_mode_waits_its_turn() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"OMO-1lines\"] = function()\n\
             set_anim_mode {}\n\
             npc_goto { _01 = \"res:18103\", _04 = { 10, 10, 0 } }\n\
             call(\"sprich_15\", { _01 = \"res:18103\" })\n\
             set_play_mode {}\n\
             call(\"sprich_15\", { _01 = \"res:18103\" })\n\
             return true\n\
             end\n\
             F[\"sprich_15\"] = function()\n\
             set_hp { _0B = 25 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run("OMO-1lines", 0);
    // Under the mode the call is handed to the world after the walk, its function not run;
    // after it the call runs at once.
    let kinds: Vec<u16> = effects.records.iter().map(|record| record.kind).collect();
    assert_eq!(kinds, [88, 72, CALL_FUNCTION, 89, 52]);
    assert_eq!(effects.healths.len(), 1);
    let netscript::Body::Operands(ops) = &effects.records[2].body else {
        panic!("a call's operands");
    };
    let names: Vec<&Value> = ops.iter().map(|op| &op.value).collect();
    assert_eq!(
        names,
        [
            &Value::Str("sprich_15".into()),
            &Value::Str("res:18103".into())
        ]
    );
}

#[test]
fn a_cinema_that_a_function_leaves_on_holds_through_the_runs_after_it() {
    // As the add-on's `hq15_close_gate`, whose timer's function ends the mode (#1892).
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"close_gate\"] = function()\n\
             set_cinema_mode {}\n\
             return true\n\
             end\n\
             F[\"walk_on\"] = function()\n\
             npc_goto { _01 = \"res:18103\", _04 = { 10, 10, 0 } }\n\
             call(\"open_gate\", { _01 = \"res:18103\" })\n\
             return true\n\
             end\n\
             F[\"open_gate\"] = function()\n\
             set_play_mode {}\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    assert_eq!(live.mode(), Mode::default());
    live.run("close_gate", 0);
    let cinema = Mode {
        anim: true,
        cinema: true,
    };
    assert_eq!(live.mode(), cinema);
    // A run under the mode another left on queues its walk and defers its call, its records
    // led by the mode's own.
    let effects = live.run("walk_on", 0);
    let kinds: Vec<u16> = effects.records.iter().map(|record| record.kind).collect();
    assert_eq!(kinds, [npcs::SET_ANIM_MODE, 72, CALL_FUNCTION]);
    assert_eq!(live.mode(), cinema);
    // `SetPlayMode` ends both, and the runs after it are no longer led by the mode.
    live.run("open_gate", 0);
    assert_eq!(live.mode(), Mode::default());
    let kinds: Vec<u16> = live
        .run("walk_on", 0)
        .records
        .iter()
        .map(|record| record.kind)
        .collect();
    assert_eq!(kinds, [72, 89]);
    // Each `SetAnimMode`, `SetCinemaMode` and `SetPlayMode` that ends the modes posted its flag
    // to the interface, the last whatever the modes were (#2393).
    assert_eq!(live.flags, [true, false, false]);
    // `SetAnimMode`..`SetPlayMode` emits `[true, false]` (not an unpaired `[false]`).
    let anim_runtime = self::runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"span\"] = function()\n\
             set_anim_mode {}\n\
             set_play_mode {}\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut anim_live = self::live(anim_runtime);
    anim_live.run("span", 0);
    assert_eq!(anim_live.flags, [true, false]);
    // `SetAnimMode` turns the anim mode on alone.
    let tags = Tags(None);
    assert_eq!(
        Mode::default().after("set_anim_mode", &tags),
        Mode {
            anim: true,
            cinema: false
        }
    );
    assert_eq!(cinema.after("set_anim_mode", &tags), cinema);
}

#[test]
fn a_quests_transitions_run_its_sections_and_their_objects_states() {
    let runtime = runtime(&[(
        "quests/2411.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"QIS_Trigger2411\"] = function()\n\
             return true\n\
             end\n\
             F[\"QIS_OnEnter2411\"] = function()\n\
             set_obj_state { _01 = \"R24NQ11_Tür\", _07 = true }\n\
             set_obj_state { _01 = \"gate\", _06 = true, _10 = true, marks = { 0x06, 0x10 } }\n\
             set_obj_state { _01 = \"well\", _41 = \"take\", _75 = 1 }\n\
             set_obj_state { _01 = \"Res:18301\", _3C = { 0, 0, 0 } }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    // Not set up, a trigger enters nothing.
    assert_eq!(
        live.transition(Transition::Trigger, 2411),
        Effects::default()
    );
    assert_eq!(live.transition(Transition::SetUp, 2411), Effects::default());
    let entered = live.transition(Transition::Trigger, 2411);
    assert!(live.state.quests.in_log(2411));
    let state = |name: &str, barred, open| ObjState {
        name: name.into(),
        barred,
        open,
        signal: false,
        trigger: false,
    };
    // The bar and the open bit alone; a record of neither sets nothing of them; one of
    // `0x3C` signals its FX object.
    assert_eq!(
        entered.states,
        [
            state("r24nq11_tür", Some(false), None),
            state("gate", Some(true), Some(false)),
            ObjState {
                signal: true,
                ..state("res:18301", None, None)
            }
        ]
    );
}

#[test]
fn a_set_trigger_state_gives_its_trigger_a_whole_state() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"doors\"] = function()\n\
             set_trigger_state { _01 = \"KanalisationTür\", _07 = true, _26 = true }\n\
             set_trigger_state { _01 = \"Gate\", _06 = true, _27 = true }\n\
             set_trigger_state { _01 = \"Lit\", _0F = true }\n\
             set_trigger_state { _01 = \"Word\", _0B = 32769 }\n\
             set_trigger_state { _04 = { 1, 2, 0 }, _0B = 2 }\n\
             set_trigger_state { _04 = { 3, 4, 1 }, _0B = 1 }\n\
             set_trigger_state { _04 = { 5, 6, 0 } }\n\
             set_trigger_state { _01 = \"none\" }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run_named("doors");
    let state = |name: &str, barred, open| ObjState {
        name: name.into(),
        barred: Some(barred),
        open: Some(open),
        signal: false,
        trigger: true,
    };
    // Unbarred and opened (`Init57`'s sewer door), barred and closed, a lone open bit taking
    // the bar away with the rest of the word, a whole word; a record of no state sets
    // nothing.
    assert_eq!(
        effects.states,
        [
            state("kanalisationtür", false, true),
            state("gate", true, false),
            state("lit", false, true),
            state("word", true, true),
        ]
    );
    // The buildings' by their cells, whatever the layer, with their words (#2888).
    assert_eq!(effects.buildings, [((1, 2), 2), ((3, 4), 1)]);
    assert!(
        live.vm.runtime.unknown().is_empty(),
        "{:?}",
        live.vm.runtime.unknown()
    );
}

#[test]
fn an_exit_or_a_loss_ends_its_quest_or_else_that_of_its_function() {
    let runtime = runtime(&[
        (
            "quests/5.luau",
            "local F = {}\n\
                 F[\"QIS_Trigger5\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnExit5\"] = function()\n\
                 set_hp { _0B = 5 }\n\
                 return true\n\
                 end\n\
                 F[\"done5\"] = function()\n\
                 exit_quest {}\n\
                 set_hp { _0B = 50 }\n\
                 return true\n\
                 end\n\
                 F[\"lost6\"] = function()\n\
                 lose_quest { _0B = 6 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/7.luau",
            "local F = {}\n\
                 F[\"QIS_Trigger7\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnExit7\"] = function()\n\
                 set_hp { _0B = 7 }\n\
                 return true\n\
                 end\n\
                 F[\"unknown\"] = function()\n\
                 exit_quest { _0B = 404 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/6.luau",
            "local F = {}\n\
                 F[\"QIS_Trigger6\"] = function()\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnLose6\"] = function()\n\
                 set_hp { _0B = 6 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut live = live(runtime);
    let shares =
        |effects: Effects| -> Vec<u32> { effects.healths.iter().map(|set| set.share).collect() };
    for quest in [5, 6, 7] {
        live.transition(Transition::SetUp, quest);
        live.transition(Transition::Trigger, quest);
    }
    // A loss of its number, the quest's `OnLose` in the record's middle.
    assert_eq!(shares(live.run("lost6", 0)), [6]);
    assert_eq!(
        live.state.quests.flags(6),
        quests::SET_UP | quests::ENTERED | quests::FINISHED
    );
    // An exit of no number, and of a number the tree has not, ends the function's quest,
    // once.
    assert_eq!(shares(live.run("done5", 0)), [5, 50]);
    assert_eq!(
        live.state.quests.flags(5),
        quests::SET_UP | quests::ENTERED | quests::FINISHED
    );
    assert_eq!(live.transition(Transition::Exit, 5), Effects::default());
    assert_eq!(shares(live.run("unknown", 0)), [7]);
    assert_eq!(shares(live.run("unknown", 0)), Vec::<u32>::new());
}

#[test]
fn a_create_obj_of_0x61_gives_its_item_and_runs_its_function() {
    let runtime = runtime(&[(
            "functions/items.luau",
            "local F = {}
             F[\"gives\"] = function()
             create_obj { _01 = \"res:6048\", _02 = 6048, _04 = \"CPOS:hero\", _61 = true }
             create_obj { _01 = \"Res:6049\", _02 = 6049, _04 = \"CPOS:hero\", _41 = \"go11a2\", _61 = true }
             return true
             end
             F[\"go11a2\"] = function()
             set_hp { _0B = 11 }
             create_obj { _01 = \"Res:6050\", _02 = 6050, _04 = \"CPOS:hero\", _41 = \"go11a2\", _62 = true }
             return true
             end
             F[\"noop\"] = function()
             return true
             end
             F[\"go11a2_between\"] = function()
             if test { _48 = { 1, \"done_between\" } } then return true end
             set_var { _01 = \"done_between\", _0B = 1 }
             call(\"noop\")
             create_obj { _01 = \"Res:6051\", _02 = 6051, _04 = \"CPOS:hero\", _41 = \"go11a2_between\", _62 = true }
             return true
             end
             F[\"lays\"] = function()
             create_obj { _01 = \"Res:6046\", _02 = 6046, _04 = \"CPOS:hero\", _41 = \"take1001\", _61 = true, _8E = true }
             create_obj { _02 = 5218, _04 = { 3421, 3162, 1 }, _29 = \"chest\" }
             return true
             end
             return F",
        )]);
    let mut live = live(runtime);
    // The records of the kind 8, `CreateObj`.
    let objects = |effects: &Effects| {
        effects
            .records
            .iter()
            .filter(|record| record.kind == 8)
            .count()
    };
    // Both given with no object, the second's function run in its record's middle, whose
    // own `CreateObj` of that same `Take:` function skips `addMainQuestItem` (`0x48680B`) and
    // lays its object instead (#1256).
    let effects = live.run_named("gives");
    assert_eq!(effects.given, [6048, 6049]);
    let shares: Vec<u32> = effects.healths.iter().map(|set| set.share).collect();
    assert_eq!(shares, [11]);
    assert_eq!(objects(&effects), 1);
    assert!(!live.state.items.holds("RES:6050"));
    // After a nested call returns (`self.between == true`, `0x94E07C == -1`), the self-`Take:`
    // check is bypassed and the item is given.
    let between = live.run_named("go11a2_between");
    assert_eq!(between.given, [6051]);
    assert_eq!(objects(&between), 0);
    assert!(live.state.items.holds("RES:6051"));
    // A quest's item to lie in the world, and a chest, give nothing and go to `npcs`.
    let effects = live.run_named("lays");
    assert!(effects.given.is_empty());
    assert_eq!(objects(&effects), 2);
    // The items given are in the hero's list by their names' keys (#1257).
    assert!(live.state.items.holds("RES:6049"));
    assert!(!live.state.items.holds("res:6046"));
}

/// The hidden stashes (#1518): `MachVersteck` lays the count of its variable from its pool,
/// a search takes one away, and the stash's `CreateObj` of `0x54` and no type makes a random
/// item rather than an object.
#[test]
fn the_stashes_take_their_places_from_the_pools_and_make_random_items() {
    let runtime = runtime(&[(
            "functions/stashes.luau",
            "local F = {}
             F[\"lay\"] = function()
             set_var { _01 = \"MaxVerstecke_r1\", _0B = 2 }
             add_pool_pos { _01 = \"Versteck_1\", _0B = { 10, 20 } }
             add_pool_pos { _01 = \"Versteck_1\", _0B = { 11, 21 } }
             add_pool_pos { _01 = \"Versteck_1\", _0B = { 12, 22 } }
             make_hiding_place { _01 = { \"res:VERSTECKMOUSEOVER\", \"Versteck_1\", \"VERSTECK\", \"MaxVerstecke_r1\" } }
             return true
             end
             F[\"VERSTECK\"] = function()
             create_obj { _04 = \"CPOS:HERO\", _54 = 3, _79 = { 16777215, 4 } }
             return true
             end
             return F",
        )]);
    let mut live = live(runtime);
    live.run_named("lay");
    let stashes = live.stashes().to_vec();
    assert_eq!(stashes.len(), 2);
    assert!(
        stashes
            .iter()
            .all(|stash| stash.function == "VERSTECK" && stash.text == "VERSTECKMOUSEOVER")
    );
    let cell = stashes[0].cell;
    let floor = stashes[0].floor;
    assert!(live.search_stash(cell, floor).is_some());
    assert_eq!(live.stashes().len(), 1);
    let effects = live.run_named("VERSTECK");
    assert_eq!(effects.random_items, 1);
    assert!(effects.records.iter().all(|record| record.kind != 8));
}

/// The scripts' mouse events (#1584): the well of one use, the gravestone's endless, both
/// without a blink, the cursed gold's with the sparks.
#[test]
fn the_mouse_events_lay_the_well_and_the_gravestones() {
    let runtime = runtime(&[(
            "functions/events.luau",
            "local F = {}
             F[\"lay\"] = function()
             mouse_event { _04 = { 3252, 2524, 0 }, _0C = { -53, -47, 0 }, _0D = { 52, 50, 0 }, _10 = true, _1E = \"BRUNNENMOUSEOVER\", _41 = \"BRUNNEN\", _66 = true }
             mouse_event { _04 = { 3217, 2593, 0 }, _10 = true, _1E = \"GRABSTEINMOUSEOVER\", _41 = \"setvar_009\" }
             mouse_event { _04 = { 392, 1111, 0 }, _1E = \"CURSED_GOLD\", _41 = \"F_GoldUW\", _66 = true }
             return true
             end
             return F",
        )]);
    let mut live = live(runtime);
    live.run_named("lay");
    let events: Vec<_> = live
        .stashes()
        .iter()
        .map(|event| (event.function.as_str(), event.uses, event.look))
        .collect();
    assert_eq!(
        events,
        [
            ("BRUNNEN", 1, quests::Look::Hidden),
            ("setvar_009", quests::ENDLESS, quests::Look::Hidden),
            ("F_GoldUW", 1, quests::Look::Sparks)
        ]
    );
    assert_eq!(live.stashes()[0].text, "BRUNNENMOUSEOVER");
    assert!(live.search_stash((3252, 2524), 0).is_some());
    assert!(live.search_stash((3252, 2524), 0).is_none());
    assert!(live.search_stash((3217, 2593), 0).is_some());
    assert!(live.search_stash((3217, 2593), 0).is_some());
}

#[test]
fn a_mouse_event_lies_at_its_named_place() {
    let runtime = runtime(&[(
            "functions/events.luau",
            "local F = {}
             F[\"lay\"] = function()
             def_pos { _01 = \"posElementLuft1\", _0B = { 857, 1755, 0, 2 } }
             mouse_event { _04 = \"posElementLuft1\", _1D = 18301, _41 = \"NimmtElementLuft\", _66 = true }
             mouse_event { _04 = \"nowhere\", _41 = \"never\" }
             return true
             end
             return F",
        )]);
    let mut live = live(runtime);
    live.run_named("lay");
    // Quest 61's air element, at its place's cell and its fourth number's floor (#2455); a
    // name of no place lays nothing.
    let events: Vec<_> = live
        .stashes()
        .iter()
        .map(|event| (event.function.as_str(), event.cell, event.floor))
        .collect();
    assert_eq!(events, [("NimmtElementLuft", (857, 1755), 2)]);
}

#[test]
fn the_test_0x3a_finds_an_item_in_the_heros_list() {
    let runtime = runtime(&[(
        "functions/items.luau",
        "local F = {}
             F[\"ask\"] = function()
             if test { _3A = { \"HERO\", \"res:17640\" } } then
             set_hp { _0B = 1 }
             elseif test { _3A = { \"res:17000\", \"res:17640\" } } then
             set_hp { _0B = 2 }
             else
             set_hp { _0B = 3 }
             end
             return true
             end
             F[\"give\"] = function()
             create_obj { _01 = \"Res:17640\", _02 = 1741, _04 = \"CPOS:hero\", _61 = true }
             return true
             end
             return F",
    )]);
    let mut live = live(runtime);
    let share = |effects: Effects| effects.healths.first().map(|set| set.share);
    // Not held, then held by the hero alone.
    assert_eq!(share(live.run_named("ask")), Some(3));
    live.run_named("give");
    assert_eq!(share(live.run_named("ask")), Some(1));
}

#[test]
fn a_side_quest_entered_in_a_talk_and_a_rejection_give_the_hero_its_remarks() {
    let runtime = runtime(&[
        (
            "functions/giver.luau",
            "local F = {}
                 F[\"Dialog:giver\"] = function()
                 trigger_quest { _0B = 1001 }
                 trigger_quest { _0B = 2 }
                 reject_quest { _0B = 0 }
                 return true
                 end
                 F[\"btn_take\"] = function()
                 trigger_quest { _0B = 1002 }
                 return true
                 end
                 F[\"btn_other\"] = function()
                 trigger_quest { _0B = 1003 }
                 return true
                 end
                 return F",
        ),
        (
            "quests/1003.luau",
            "local F = {}
                 F[\"QIS_Trigger1003\"] = function()
                 return true
                 end
                 return F",
        ),
        (
            "quests/1001.luau",
            "local F = {}
                 F[\"QIS_Trigger1001\"] = function()
                 return true
                 end
                 return F",
        ),
        (
            "quests/1002.luau",
            "local F = {}
                 F[\"QIS_Trigger1002\"] = function()
                 return true
                 end
                 return F",
        ),
        (
            "quests/2.luau",
            "local F = {}
                 F[\"QIS_Trigger2\"] = function()
                 return true
                 end
                 return F",
        ),
    ]);
    let mut live = live(runtime);
    for quest in [1001, 1002, 1003, 2] {
        live.transition(Transition::SetUp, quest);
    }
    // The side quest speaks, the main quest not; a second talk enters nothing again.
    let talk = live.talk("giver").expect("the dialogue runs");
    assert_eq!(talk.remarks, [Remark::TakesQuest, Remark::RejectsQuest]);
    let again = live.talk("giver").expect("the dialogue runs");
    assert_eq!(again.remarks, [Remark::RejectsQuest]);
    // A button's function runs in the talk too; a function outside a talk speaks of nothing.
    assert_eq!(live.answer("btn_take").remarks, [Remark::TakesQuest]);
    assert!(live.state.quests.in_log(1002));
    assert!(live.run_named("btn_other").remarks.is_empty());
    assert!(live.state.quests.in_log(1003));
}

#[test]
fn a_free_region_pacifies_its_areas_entry_and_gives_the_hero_its_remark() {
    let runtime = runtime(&[(
        "functions/befriedet_rg.luau",
        "local F = {}
             F[\"befriedet_rg2\"] = function()
             free_region { _0B = 2 }
             free_region { _0B = 300 }
             return true
             end
             return F",
    )]);
    let mut live = live(runtime);
    assert!(!live.pacified(2));
    assert_eq!(
        live.run_named("befriedet_rg2").remarks,
        [Remark::Pacified { forced: true }; 2]
    );
    // The number held to 255.
    assert!(live.pacified(2) && live.pacified(255) && !live.pacified(3));
}

#[test]
fn an_autosave_gives_its_number_where_not_zero() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"Saving\"] = function()\n\
             auto_save { _1D = 30000 }\n\
             auto_save { _1D = 0 }\n\
             auto_save { _16 = 30001 }\n\
             auto_save { _1E = 30001, _16 = 30002, order = { 0x1E, 0x16 } }\n\
             auto_save { _16 = 30003, _1E = 30004 }\n\
             auto_save { _1E = 30005, _1D = 30006, order = { 0x1E, 0x1D } }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    let effects = live.run("Saving", 0);
    assert_eq!(effects.autosaves, [30000, 30001, 30002, 30004, 30006]);
    // No record of the world.
    assert!(effects.records.is_empty(), "{:?}", effects.records);
}

#[test]
fn game_active_asks_the_game_to_stand_or_to_run_by_its_last() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"Dialog:Hilfetext\"] = function()\n\
             game_active { _0B = 0 }\n\
             return true\n\
             end\n\
             F[\"TT_OK\"] = function()\n\
             game_active { _0B = 0 }\n\
             game_active { _0B = 1 }\n\
             return true\n\
             end\n\
             F[\"Plain\"] = function()\n\
             game_active {}\n\
             return true\n\
             end\n\
             F[\"None\"] = function()\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    // 0 stands the game, any other value or none lets it run, the last one counting (#2425).
    assert_eq!(live.run("Dialog:Hilfetext", 0).active, Some(false));
    assert_eq!(live.run("TT_OK", 0).active, Some(true));
    assert_eq!(live.run("Plain", 0).active, Some(true));
    assert_eq!(live.run("None", 0).active, None);
}

#[test]
fn the_scripts_music_and_a_side_quests_fanfare_go_to_the_music_in_order() {
    let runtime = runtime(&[(
        "quests/150.luau",
        "local F = {}\n\
             F[\"QIS_Trigger150\"] = function()\n\
             return true\n\
             end\n\
             F[\"scene150\"] = function()\n\
             set_script_sound_controle { _0B = 1 }\n\
             play_music { _01 = \"ATMO_DUNGEON\", _0B = 1 }\n\
             play_jingle { _01 = \"MeetValor\" }\n\
             set_script_sound_controle { _0B = 65536 }\n\
             exit_quest {}\n\
             exit_quest {}\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.transition(Transition::SetUp, 150);
    live.transition(Transition::Trigger, 150);
    // The fanfare sounds at each exit of the side quest, finished or not (`0x46CC4D`); the
    // control's number by its low 16 bits.
    let effects = live.run("scene150", 0);
    assert_eq!(
        effects.sounds,
        [
            ScriptSound::Control(true),
            ScriptSound::Music("ATMO_DUNGEON".to_owned()),
            ScriptSound::Jingle("MeetValor".to_owned()),
            ScriptSound::Control(false),
            ScriptSound::Fanfare,
            ScriptSound::Fanfare,
        ]
    );
    // It is won once, by the exit that finishes it, which may give a rune (#1386).
    assert_eq!(effects.won, [150]);
}

#[test]
fn the_hero_on_a_base_trigger_runs_its_functions_and_is_teleported() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 def_pos { _01 = \"tpreinz2.3\", _0B = { 4083, 83 } }\n\
                 set_base_trigger { _01 = \"tprein2.3\", _0C = { 3046, 2892, 0 }, _0D = { 3047, 2893, 0 } }\n\
                 set_base_trigger { _01 = \"Wolfattack\", _0C = { 3205, 2902, 0 }, _0D = { 3205, 2916, 0 } }\n\
                 set_base_trigger { _01 = \"gone\", _0C = \"tpreinz2.3\" }\n\
                 def_pos { _01 = \"dun2_x\", _0B = { 4824, 387 } }\n\
                 def_pos { _01 = \"dun2_y\", _0B = { 4825, 387 } }\n\
                 set_base_trigger { _01 = \"teleportTrigger12\", _0C = { \"dun2_x\", \"dun2_y\" } }\n\
                 del_base_trigger { _01 = \"GONE\" }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "triggers.luau",
            "local F = {}\n\
                 F[\"OMO-1tprein2.3\"] = function()\n\
                 teleport { _03 = 45, _04 = \"tpreinz2.3\" }\n\
                 return true\n\
                 end\n\
                 F[\"OMO-1teleportTrigger12\"] = function()\n\
                 teleport { _04 = { 3180, 2673, 0 } }\n\
                 return true\n\
                 end\n\
                 F[\"OMO-1gone\"] = function()\n\
                 teleport { _04 = { 1, 1, 0 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/201.luau",
            "local F = {}\n\
                 F[\"OMO201Wolfattack\"] = function()\n\
                 set_var { _01 = \"wolves\", _0B = 1 }\n\
                 teleport { _01 = \"res:18008\", _04 = { 3205, 2910, 0 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    let started = Started {
        assets: PathBuf::new(),
        tree: "TEST".into(),
        index: runtime.index().clone(),
        state,
        rng,
        creatures: HashSet::new(),
        begins: Vec::new(),
        infos: Vec::new(),
        mode: Mode::default(),
        resumed: false,
        ran: Vec::new(),
    };
    let mut live = TestLive::new(runtime, started);
    // The cave's entrance puts the hero at its target, on the ground.
    assert_eq!(
        live.step_on((3047, 2893), 1).teleports,
        [Teleport {
            cell: (4083, 83),
            layer: 0,
            // The record's heading, to which the hero is turned as it lands (#1372).
            heading: Some(45),
        }]
    );
    // Quest 201's function waits for its quest; another creature's teleport is not the hero's.
    assert!(live.step_on((3205, 2910), 0).teleports.is_empty());
    assert_eq!(live.state.variables.get("wolves"), None);
    live.state.quests.set_up(201, &mut |_| true);
    assert!(live.step_on((3205, 2910), 0).teleports.is_empty());
    assert_eq!(live.state.variables.get("wolves"), Some(1));
    // A trigger taken out runs nothing, and a cell of none neither.
    assert!(live.step_on((4083, 83), 0).teleports.is_empty());
    assert!(live.step_on((3048, 2893), 0).teleports.is_empty());
    // The triggers of functions are keyed, whether their quests are set up or not, to refuse a
    // first step after a placement (docs/re/movement.md, "The first step after a placement"),
    // looked up in `from`'s sector (`+0x18`, `0x6230C0`).
    assert!(live.keyed((3047, 2893), (3047, 2893), 1));
    assert!(live.keyed((3205, 2910), (3205, 2910), 0));
    assert!(!live.keyed((4083, 83), (4083, 83), 0));
    assert!(!live.keyed((3048, 2893), (3048, 2893), 0));
    // Stepping across a sector boundary from (63, 10) into a box in sector (1, 0) at (64, 10)
    // checks sector (0, 0) and returns false; stepping within sector (1, 0) returns true.
    live.state
        .triggers
        .set("Wolfattack", (64, 10, 0), Some((65, 10)));
    assert!(!live.keyed((63, 10), (64, 10), 0));
    assert!(live.keyed((64, 10), (65, 10), 0));
    // Two places under one corner's tag, its box from one to the other (#2588).
    for cell in [(4824, 387), (4825, 387)] {
        assert_eq!(
            live.step_on(cell, 0).teleports,
            [Teleport {
                cell: (3180, 2673),
                layer: 0,
                heading: None,
            }],
            "{cell:?}"
        );
    }
    assert!(live.step_on((4826, 387), 0).teleports.is_empty());
}

/// The scripts of a tree whose regions 1 and 21 have an `Enter` and an `Exit`, the region 21's
/// `Enter` written twice, taken on by the play as a new game's, or a loaded save's.
fn regions_live(resumed: bool) -> TestLive {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "regions.luau",
            "local F = {}\n\
                 F[\"Region1Enter\"] = function()\n\
                 inc_var { _01 = \"entered1\", _0B = 1 }\n\
                 return true\n\
                 end\n\
                 F[\"Region1Exit\"] = function()\n\
                 inc_var { _01 = \"left1\", _0B = 1 }\n\
                 return true\n\
                 end\n\
                 F[\"Region21Enter\"] = function()\n\
                 set_var { _01 = \"order\", _0B = 1 }\n\
                 create_npc { _02 = 690, _04 = { 3554, 2001, 0 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "regions2.luau",
            "local F = {}\n\
                 F[\"Region21Enter\"] = function()\n\
                 set_var { _01 = \"order\", _0B = 2 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let started = Started {
        assets: PathBuf::new(),
        tree: "TEST".into(),
        index: runtime.index().clone(),
        state: quests::Scripts::default(),
        rng: Rng::of(0, 0, SEED),
        creatures: HashSet::new(),
        begins: Vec::new(),
        infos: Vec::new(),
        mode: Mode::default(),
        resumed,
        ran: Vec::new(),
    };
    TestLive::new(runtime, started)
}

#[test]
fn the_regions_enter_and_exit_run_as_the_heros_sector_changes() {
    let mut live = regions_live(false);
    // The new game's first sight enters the hero's region; a step within it runs nothing.
    live.walk((50, 39), 1);
    assert_eq!(live.state.variables.get("entered1"), Some(1));
    live.walk((51, 39), 1);
    live.walk((51, 39), 1);
    assert_eq!(live.state.variables.get("entered1"), Some(1));
    // The teleport to the camp enters the region 21, its last `Enter` and then its first, and
    // leaves the region 1; what the `Enter` makes reaches the world.
    let effects = live.walk((55, 31), 21);
    // `CreateNPC` is the record type 1.
    assert!(kinds(&effects.records).contains(&1));
    assert_eq!(live.state.variables.get("order"), Some(1));
    assert_eq!(live.state.variables.get("left1"), Some(1));
    // Back in the region 1 by a step that leaves first: its `Enter` runs again.
    live.walk((50, 39), 1);
    assert_eq!(live.state.variables.get("entered1"), Some(2));
    assert!(live.state.entered.entered(1) && !live.state.entered.entered(21));
}

#[test]
fn a_loaded_saves_first_sight_runs_no_regions_enter() {
    let mut live = regions_live(true);
    assert!(live.walk((50, 39), 1).records.is_empty());
    assert_eq!(live.state.variables.get("entered1"), None);
    // The next walk enters as ever.
    live.walk((55, 31), 21);
    assert_eq!(live.state.variables.get("order"), Some(1));
}

#[test]
fn a_base_triggers_popup_and_notice_reach_the_play() {
    // The tutorial's chest trigger: its function gives the hero its tip's talk (#2421).
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 set_base_trigger { _01 = \"TT_Kiste\", _0C = { 10, 10, 0 }, _0D = { 11, 10, 0 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "triggers.luau",
            "local F = {}\n\
                 F[\"OMO-1TT_Kiste\"] = function()\n\
                 popup { _01 = \"Hilfetext\" }\n\
                 info_player { _0B = 1, _01 = \"res:1\" }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut live = live(runtime);
    live.at = Some((9, 10));
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(Heights::default())
        .init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<crate::rewards::QuestWon>()
        .add_systems(Update, step_on);
    live.insert_into(app.world_mut());
    let at = crate::paths::centre((10, 10));
    app.world_mut().spawn((
        crate::hero::Body::standing(),
        Transform::from_xyz(at.x, 0.0, at.y),
    ));
    app.update();
    assert_eq!(
        app.world().resource::<Popups>().0,
        [Begins::Own("Hilfetext".into())]
    );
    assert_eq!(app.world().resource::<Infos>().0, [(1, "res:1".into())]);
}

#[test]
fn a_loaded_start_takes_the_saves_scripts_and_none_of_its_windows() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             set_var { _01 = \"started\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    let mut started = Started {
        assets: PathBuf::new(),
        tree: "TEST".into(),
        index: runtime.index().clone(),
        state,
        rng,
        creatures: HashSet::new(),
        // The new game's first window and a text, as the start leaves them.
        begins: vec![Begins::Own("Pre_Tutorial".into())],
        infos: vec![(1, "a tip".into())],
        mode: Mode::default(),
        resumed: false,
        ran: Vec::new(),
    };
    // The save's: a variable and a quest of its play, a function done (in legacy `Saved::done`),
    // its `rand()` on.
    let mut played = quests::Scripts::default();
    played.variables.set("played", 3);
    played.quests.set_up(1202, &mut |_| true);
    played.timers.set(7, "zeit1202", 4320);
    let legacy_done = ("start.luau".into(), "Region3Init".into());
    let saved = Saved {
        state: played.clone(),
        done: vec![legacy_done.clone()],
        rng: Rng::of(1, 2, 3),
        mode: Mode {
            anim: true,
            cinema: false,
        },
    };
    started.resume(saved);
    assert!(started.begins.is_empty());
    // The modes that a run left on come back with it (#2890).
    assert!(started.mode.anim && !started.mode.cinema);
    assert!(started.infos.is_empty());
    // The play takes it on whole, migrating legacy `Saved::done` into `quests::Scripts::done`.
    let live = TestLive::new(runtime, started);
    assert_eq!(live.variable("started"), 0);
    assert_eq!(live.variable("played"), 3);
    let mut expected_state = played;
    expected_state.done.insert(legacy_done);
    assert_eq!(
        live.saved(),
        Saved {
            state: expected_state,
            done: Vec::new(),
            rng: Rng::of(1, 2, 3),
            mode: Mode {
                anim: true,
                cinema: false,
            },
        }
    );
}

#[test]
fn a_place_that_a_function_not_run_defines_is_known_from_the_start() {
    // docs/re/netscript.md, "The tree's load and its tables": `Region20Init` defines the arena's
    // place, and quest 2002's function sends the hero there before it runs.
    let index = Index {
        places: BTreeMap::from([("pos_arena2002_1".into(), vec![3205, 2910, 0, 1])]),
        ..Index::default()
    };
    let runtime = runtime_of(
        &[(
            "functions.luau",
            "local F = {}\n\
                 F[\"Region20Init\"] = function()\n\
                 def_pos { _01 = \"pos_arena2002_1\", _0B = { 3205, 2910, 0, 1 } }\n\
                 return true\n\
                 end\n\
                 F[\"monster2_2002\"] = function()\n\
                 teleport { _04 = \"pos_arena2002_1\" }\n\
                 return true\n\
                 end\n\
                 F[\"QIS_OnEnter2600\"] = function()\n\
                 def_pos { _01 = { \"LOC_RG1_DUNGEONZIEL1\", \"pos_arena2002_1\" } }\n\
                 teleport { _04 = \"loc_rg1_dungeonziel1\" }\n\
                 return true\n\
                 end\n\
                 return F",
        )],
        index,
    );
    let state = new_state(0, runtime.index());
    let started = Started {
        assets: PathBuf::new(),
        tree: "TEST".into(),
        index: runtime.index().clone(),
        state,
        rng: Rng::of(0, 0, SEED),
        creatures: HashSet::new(),
        begins: Vec::new(),
        infos: Vec::new(),
        mode: Mode::default(),
        resumed: false,
        ran: Vec::new(),
    };
    let mut live = TestLive::new(runtime, started);
    assert_eq!(
        live.run_named("monster2_2002").teleports,
        [Teleport {
            cell: (3205, 2910),
            layer: 1,
            heading: None,
        }]
    );
    // A place of a second name takes its cell and radius, not its level (`0x478780`).
    assert_eq!(
        live.run_named("QIS_OnEnter2600").teleports,
        [Teleport {
            cell: (3205, 2910),
            layer: 0,
            heading: None,
        }]
    );
}

#[test]
fn a_saves_places_lie_over_those_that_the_trees_load_knows() {
    // docs/re/netscript.md, "The tree's load and its tables": the load fills its places as a
    // save loads too, and a save of an older game named none of them.
    let index = Index {
        places: BTreeMap::from([("moved".into(), vec![1, 2]), ("unrun".into(), vec![3, 4])]),
        ..Index::default()
    };
    let runtime = runtime_of(&[], index);
    let mut started = Started {
        assets: PathBuf::new(),
        tree: "TEST".into(),
        index: runtime.index().clone(),
        state: quests::Scripts::default(),
        rng: Rng::of(0, 0, SEED),
        creatures: HashSet::new(),
        begins: Vec::new(),
        infos: Vec::new(),
        mode: Mode::default(),
        resumed: false,
        ran: Vec::new(),
    };
    let mut played = quests::Scripts::default();
    played.positions.define("moved", &[5, 6]);
    started.resume(Saved {
        state: played,
        done: Vec::new(),
        rng: Rng::of(1, 2, 3),
        mode: Mode::default(),
    });
    assert_eq!(started.state.positions.get("moved"), Some(&[5, 6][..]));
    assert_eq!(started.state.positions.get("unrun"), Some(&[3, 4][..]));
    let loaded = started.loaded_places();
    assert_eq!(loaded.get("moved"), Some(&[1, 2][..]));
}

/// Test pair bundling [`ScriptState`] and [`ScriptVm`] with forwarding helpers for unit tests in
/// `scripts::tests`.
struct TestLive {
    inner: ScriptState,
    vm: ScriptVm,
}

impl std::ops::Deref for TestLive {
    type Target = ScriptState;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl std::ops::DerefMut for TestLive {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl TestLive {
    fn new(runtime: Runtime, started: Started) -> Self {
        Self {
            inner: ScriptState::new(started),
            vm: ScriptVm::new(runtime),
        }
    }

    fn insert_into(self, world: &mut World) {
        world.insert_resource(self.inner);
        world.insert_non_send(self.vm);
    }

    fn run(&mut self, function: &str, entry: usize) -> Effects {
        self.inner.run(&self.vm, function, entry)
    }

    fn run_named(&mut self, function: &str) -> Effects {
        self.inner.run_named(&self.vm, function)
    }

    fn talk(&mut self, dialogue: &str) -> Option<Effects> {
        self.inner.talk(&self.vm, dialogue)
    }

    fn talk_as(&mut self, dialogue: &str, speaker: Option<&str>) -> Option<Effects> {
        self.inner.talk_as(&self.vm, dialogue, speaker)
    }

    fn answer(&mut self, function: &str) -> Effects {
        self.inner.answer(&self.vm, function)
    }

    fn kill(&mut self, creature: u32) -> Effects {
        self.inner.kill(&self.vm, creature)
    }

    fn collect(&mut self, item: u32) -> Option<Effects> {
        self.inner.collect(&self.vm, item)
    }

    fn transition(&mut self, transition: Transition, quest: u32) -> Effects {
        self.inner.transition(&self.vm, transition, quest)
    }

    fn clock(&mut self, now: u16) -> Effects {
        self.inner.clock(&self.vm, now)
    }

    fn step_on(&mut self, cell: (i32, i32), layer: u8) -> Effects {
        self.inner.step_on(&self.vm, cell, layer)
    }

    fn walk(&mut self, sector: (u32, u32), region: u16) -> Effects {
        self.inner.walk(&self.vm, sector, region)
    }
}

/// The scripts of `sources` after their start script ran, for tests in sibling modules.
pub(crate) fn scripts_of(sources: &[(&str, &str)]) -> (ScriptState, ScriptVm) {
    let pair = live(runtime(sources));
    (pair.inner, pair.vm)
}

/// The scripts of `sources` with a pre-populated `index`, for tests in sibling modules.
pub(crate) fn scripts_of_index(sources: &[(&str, &str)], index: Index) -> (ScriptState, ScriptVm) {
    let pair = live(runtime_of(sources, index));
    (pair.inner, pair.vm)
}

/// Inserts [`ScriptState`] and [`ScriptVm`] built from `sources` into `world`, for tests in
/// sibling modules.
pub(crate) fn insert_test_scripts(world: &mut World, sources: &[(&str, &str)]) {
    live(runtime(sources)).insert_into(world);
}

/// The scripts of `sources` after their start script ran, for local unit tests.
fn live_of(sources: &[(&str, &str)]) -> TestLive {
    live(runtime(sources))
}

/// The scripts of `runtime` as they go on after its start script ran.
fn live(runtime: Runtime) -> TestLive {
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    let started = Started {
        assets: PathBuf::new(),
        tree: "TEST".into(),
        index: runtime.index().clone(),
        state,
        rng,
        creatures: HashSet::new(),
        begins: Vec::new(),
        infos: Vec::new(),
        mode: Mode::default(),
        resumed: false,
        ran: Vec::new(),
    };
    TestLive::new(runtime, started)
}

#[test]
fn the_timers_run_their_functions_as_the_clocks_minutes_pass() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                 set_up_quest { _0B = 1202 }\n\
                 set_timer { _01 = \"zeit1202\", _0B = 1202, _38 = 4320 }\n\
                 set_timer { _01 = \"tick\", _0B = 1, _38 = 1 }\n\
                 set_timer { _01 = \"gone\", _0B = 2, _38 = 1 }\n\
                 del_timer { _0B = 2 }\n\
                 set_timer { _01 = \"no time\", _0B = { 1401, 4320 } }\n\
                 return true\n\
                 end\n\
                 F[\"tick\"] = function()\n\
                 inc_var { _01 = \"ticks\", _0B = 1 }\n\
                 set_timer { _01 = \"tick\", _0B = 1, _38 = 1 }\n\
                 return true\n\
                 end\n\
                 F[\"gone\"] = function()\n\
                 set_var { _01 = \"gone\", _0B = 1 }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
        (
            "quests/1202.luau",
            "local F = {}\n\
                 F[\"zeit1202\"] = function()\n\
                 set_var { _01 = \"late\", _0B = 1 }\n\
                 teleport { _04 = { 3236, 2511, 1 } }\n\
                 return true\n\
                 end\n\
                 return F",
        ),
    ]);
    let mut live = live(runtime);
    assert_eq!(live.state.timers.list().len(), 2);
    // The first sight of the clock counts nothing.
    assert!(live.clock(23 * 60 + 58).teleports.is_empty());
    // 23:59: the timer of one minute runs its function, which sets it again, and then every
    // timer of its id is taken out, the one set again with them (`0x4171B0`).
    live.clock(23 * 60 + 59);
    assert_eq!(live.state.variables.get("ticks"), Some(1));
    assert_eq!(live.state.timers.list().len(), 1);
    // 00:00 ends a day and runs nothing; 00:01 neither, nothing being due.
    live.state.timers.set(1, "tick", 1);
    live.clock(0);
    assert_eq!(live.state.variables.get("ticks"), Some(1));
    live.clock(1);
    assert_eq!(live.state.variables.get("ticks"), Some(2));
    assert_eq!(live.state.timers.minutes(), 3);
    assert_eq!(live.state.variables.get("gone"), None);
    // Three days on, quest 1202's timer runs its function, which teleports the hero: 4,320
    // minutes after the start, at 23:58 again, the hour by hour of the clock between.
    let mut now = 1;
    while live.state.timers.minutes() + 60 < 4_320 {
        now = (now + 60) % DAY;
        assert!(live.clock(now).teleports.is_empty());
    }
    let left = u16::try_from(4_320 - 1 - live.state.timers.minutes()).expect("an hour");
    assert!(live.clock((now + left) % DAY).teleports.is_empty());
    assert_eq!(
        live.clock((now + left + 1) % DAY).teleports,
        [Teleport {
            cell: (3236, 2511),
            layer: 1,
            heading: None,
        }]
    );
    assert_eq!(live.state.variables.get("late"), Some(1));
    assert!(live.state.timers.list().is_empty());
}

#[test]
fn a_timer_of_a_finished_quest_runs_nothing() {
    let runtime = runtime(&[(
        "quests/7.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             return true\n\
             end\n\
             F[\"late7\"] = function()\n\
             set_var { _01 = \"late\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.state.quests.set_up(7, &mut |_| true);
    live.state.quests.trigger(7, &mut |_| true);
    live.state.timers.set(7, "late7", 1);
    live.state.quests.exit(7, &mut |_| true);
    live.clock(600);
    live.clock(601);
    assert_eq!(live.state.variables.get("late"), None);
    assert!(live.state.timers.list().is_empty());
}

#[test]
fn the_scripts_drops_take_their_creature_by_its_category() {
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}
             F[\"StartCode\"] = function()
             set_drop { _02 = { 38, 6005 }, _0B = 75 }
             set_drop { _02 = { 38, 4931 }, _0B = 65 }
             set_drop { _02 = { 1355, 99 }, _0B = 75 }
             set_drop { _02 = { 38, 4931 }, _0B = 0 }
             return true
             end
             return F",
    )]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    // Quest 15067's antidote names its item first (docs/re/netscript.md).
    let creatures = HashSet::from([38, 99]);
    records(
        &runtime,
        ("TEST", &creatures),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    assert_eq!(state.drops.of(38).collect::<Vec<_>>(), [(6005, 75)]);
    assert_eq!(state.drops.of(99).collect::<Vec<_>>(), [(1355, 75)]);
}

#[test]
fn a_region_change_keeps_its_areas_pairs_for_the_create_npcs_after_it() {
    // `WillbursTot45`: soldiers made, `GoodToBad` called, a record of area 5 that adds to
    // its list, and soldiers made again.
    let runtime = runtime(&[(
            "quests/45.luau",
            "local F = {}
             F[\"StartCode\"] = function()
             create_npc { _02 = { 297, 1729 }, _04 = \"Scharmuetzel\", _0E = true, marks = { 0x0E } }
             call(\"GoodToBad\")
             region_change { _02 = { 281, 274 }, _69 = \"5\" }
             create_npc { _02 = { 297, 1729 }, _04 = \"Scharmuetzel\", _0E = true, marks = { 0x0E } }
             create_npc { _02 = { 281, 1210 }, _04 = \"Scharmuetzel\", _0E = true, marks = { 0x0E } }
             return true
             end
             F[\"GoodToBad\"] = function()
             region_change { _02 = { 297, 296 }, _08 = true, _12 = true, _69 = \"4\", marks = { 0x08, 0x12 } }
             region_change { _02 = { 279, 276, 297, 296 }, _08 = true, _12 = true, _69 = \"5\", marks = { 0x08, 0x12 } }
             region_change { _02 = { 1211, 1209 }, _69 = \"5\" }
             return true
             end
             return F",
        )]);
    let mut state = quests::Scripts::default();
    state.quests.set_up(45, &mut |_| true);
    let mut rng = Rng::of(0, 0, SEED);
    let made = records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    // `GoodToBad`'s second record of area 5 replaced its first; the one after the call added.
    let lists = &state.area_types;
    assert_eq!(lists.turn(5, 279), None);
    assert_eq!(lists.turn(5, 1211).map(|turn| turn.to), Some(1209));
    assert_eq!(
        lists.turn(5, 281).map(|turn| (turn.to, turn.flags)),
        Some((274, 0))
    );
    assert_eq!(
        lists.turn(4, 297).map(|turn| (turn.to, turn.flags)),
        Some((296, 1))
    );
    // Each `CreateNPC` carries the pairs of its type as the lists stood when it ran.
    let turns = |record: &Record| match &record.body {
        netscript::Body::Operands(ops) => ops
            .iter()
            .filter(|op| op.tag == npcs::AREA_TURN)
            .map(|op| op.value.clone())
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let created: Vec<&Record> = made.iter().filter(|r| r.kind == 1).collect();
    assert_eq!(created.len(), 3);
    assert!(turns(created[0]).is_empty());
    assert_eq!(turns(created[1]), [Value::I32x3([4, 296, 1])]);
    assert_eq!(turns(created[2]), [Value::I32x3([5, 274, 0])]);
}

#[test]
fn a_loop_of_the_start_runs_through_its_names_built_as_it_runs() {
    // `grabsteindialogvars` of the start scripts: 194 variables, each named by the loop's.
    let runtime = runtime(&[(
        "start.luau",
        "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             set_var { _01 = \"grvarNr\", _0B = 0 }\n\
             call(\"grabsteindialogvars\", {})\n\
             return true\n\
             end\n\
             F[\"grabsteindialogvars\"] = function()\n\
             if test { _6E = { 194, \"grvarNr\" } } then\n\
             set_var { _01 = \"grabstein_dialog_+Var(grvarNr)\", _0B = 7 }\n\
             inc_var { _01 = \"grvarNr\", _0B = 1 }\n\
             return \"again\"\n\
             else\n\
             return true\n\
             end\n\
             end\n\
             return F",
    )]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    assert_eq!(state.variables.get("grvarNr"), Some(194));
    assert_eq!(state.variables.get("grabstein_dialog_0"), Some(7));
    assert_eq!(state.variables.get("grabstein_dialog_193"), Some(7));
    assert_eq!(state.variables.get("grabstein_dialog_194"), None);
}

#[test]
fn a_records_texts_and_names_built_as_it_runs_are_expanded() {
    // A gravestone's dialogue's text and its `grab_ok`'s popup (#2468).
    let mut variables = quests::Variables::default();
    variables.set("GNr", 11);
    let text = |value: &str| Operand::Text(value.to_owned());
    let tags = std::collections::BTreeMap::from([
        ("_1E".to_owned(), text("GRAB_+Var(GNr)")),
        (
            "_01".to_owned(),
            Operand::List(vec![text("res:B_OEFFNEN"), text("grab_+VAR(GNr)")]),
        ),
        ("_48".to_owned(), text("grabstein_dialog_+Var(GNr)")),
    ]);
    let expanded = expanded_tags(&tags, &variables).expect("expanded");
    assert_eq!(expanded["_1E"], text("GRAB_11"));
    assert_eq!(
        expanded["_01"],
        Operand::List(vec![text("res:B_OEFFNEN"), text("grab_11")])
    );
    // A tag of its own reader keeps its string, which that reader expands itself.
    assert_eq!(expanded["_48"], text("grabstein_dialog_+Var(GNr)"));
    let plain = std::collections::BTreeMap::from([("_1E".to_owned(), text("GRAB_OFFEN"))]);
    assert!(expanded_tags(&plain, &variables).is_none());
    // An unset variable expands to empty, a variable set to 0 expands to "0", and bare `+` is
    // stripped (`ConstructVar`, `0x460720`, #5867).
    let mut vars = quests::Variables::default();
    assert_eq!(expand("STATUE_POWERUP_0+Var(s)", &vars), "STATUE_POWERUP_0");
    vars.set("s", 0);
    assert_eq!(
        expand("STATUE_POWERUP_0+Var(s)", &vars),
        "STATUE_POWERUP_00"
    );
    assert_eq!(
        expand("POOL1_HQ_+Var(PoolDLG)+_+Var(s)", &vars),
        "POOL1_HQ__0"
    );
}

#[test]
fn scripts_of_other_calls_than_the_games_are_refused() {
    let assets = std::env::temp_dir().join(format!("opensacred-game-calls-{}", std::process::id()));
    let dir = assets.join("netscript");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |calls: &BTreeMap<u16, String>| {
        let text = ron::ser::to_string(calls).unwrap();
        std::fs::write(dir.join(CALLS), text).unwrap();
    };
    let missing = check_calls(&assets).unwrap_err();
    assert!(format!("{missing:#}").contains("#1399"), "{missing:#}");
    write(&calls());
    check_calls(&assets).unwrap();
    // The scripts of a converter before #1393, which called the type 125 by its keyword.
    let mut older = calls();
    older.insert(125, "gewinn".to_owned());
    write(&older);
    let refused = format!("{:#}", check_calls(&assets).unwrap_err());
    assert!(
        refused.contains("1 of them (type 125: prize here, gewinn there)"),
        "{refused}"
    );
    assert!(
        refused.contains("opensacred-convert netscript"),
        "{refused}"
    );
    std::fs::remove_dir_all(&assets).unwrap();
}

/// A host that answers every record and variable as done and 0.
struct Quiet;

impl opensacred_scripts::Host for Quiet {
    fn record(&mut self, _: &str, _: &[Operand], _: &[bool]) -> Handled {
        Handled::Done
    }

    fn var(&mut self, _: &str) -> Option<i32> {
        None
    }
}

/// A file that the index names as shared loads from the tree that holds it, the others from
/// the tree's own directory (#2648).
#[test]
fn a_shared_file_loads_from_the_tree_that_holds_it() {
    let assets =
        std::env::temp_dir().join(format!("opensacred-game-shared-{}", std::process::id()));
    let dir = assets.join("netscript");
    let source = |key: &str| {
        format!("local F = {{}}\nF[\"{key}\"] = function()\nreturn true\nend\nreturn F")
    };
    for (tree, file, key) in [
        ("type_npc_a", "quests/1", "Quest"),
        ("type_npc_b", "start", "StartCode"),
    ] {
        let path = dir.join(tree).join(format!("{file}.{BYTECODE}"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, opensacred_scripts::compile(&source(key)).unwrap()).unwrap();
    }
    std::fs::write(dir.join(CALLS), ron::ser::to_string(&calls()).unwrap()).unwrap();
    let mut index = Index::default();
    for (file, key) in [("quests/1.luau", "Quest"), ("start.luau", "StartCode")] {
        index
            .functions
            .entry(key.to_owned())
            .or_default()
            .push(Entry {
                file: file.to_owned(),
                key: key.to_owned(),
            });
    }
    index
        .shared
        .insert("quests/1.luau".to_owned(), "type_npc_a".to_owned());
    let live = super::runtime(&assets, "type_npc_b", index).unwrap();
    for function in ["StartCode", "Quest"] {
        assert!(live.call(function, &mut Quiet).unwrap().ran(), "{function}");
    }
    assert_eq!(live.files(), 2);
    std::fs::remove_dir_all(&assets).unwrap();
}

#[test]
fn a_bare_games_scripts_run_nothing_as_the_hero_walks_and_the_clock_turns() {
    let Ran { tree, started } = bare(
        Path::new(""),
        ("TEST", 0),
        HashSet::new(),
        crate::seed::Game(0),
    );
    assert!(tree.start.is_empty() && tree.functions.is_empty());
    assert!(started.begins.is_empty() && started.infos.is_empty());
    // Its runtime asks for no file.
    let runtime = Runtime::new("TEST", started.index.clone(), |file| {
        panic!("{file} read");
    })
    .expect("a runtime over an empty index");
    let mut live = TestLive::new(runtime, started);
    assert_eq!(live.walk((50, 50), 0), Effects::default());
    assert_eq!(live.walk((51, 50), 3), Effects::default());
    assert_eq!(live.clock(720), Effects::default());
    assert_eq!(live.clock(780), Effects::default());
    assert_eq!(live.step_on((3232, 3232), 0), Effects::default());
    assert_eq!(live.run_named("StartCode"), Effects::default());
}

#[test]
fn the_functions_begun_are_taken_in_their_order_the_loads_apart() {
    let runtime = runtime(&[(
        "a.luau",
        "local F = {}\n\
             F[\"First\"] = function()\n\
             return true\n\
             end\n\
             F[\"DQTrgRegion1\"] = function()\n\
             return true\n\
             end\n\
             return F",
    )]);
    let mut live = live(runtime);
    live.loaded = vec![START.to_owned()];
    live.run_named("First");
    // A function that the runner refuses begins not.
    live.run_named("DQTrgRegion1");
    assert_eq!(live.take_loaded(), [START]);
    assert!(live.take_loaded().is_empty());
    assert_eq!(live.take_ran(), ["First"]);
    assert!(live.take_ran().is_empty());
    // The coverage's functions: the tree's, but those refused.
    assert_eq!(live.functions().collect::<Vec<_>>(), ["First"]);
}

#[test]
fn the_trees_quests_are_its_quests_files_each_with_whether_it_can_be_lost() {
    let runtime = runtime(&[
        (
            "quests/12.luau",
            "local F = {}\n\
             F[\"QIS_Trigger12\"] = function()\n\
             return true\n\
             end\n\
             F[\"QIS_OnLose12\"] = function()\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "quests/150.luau",
            "local F = {}\n\
             F[\"QIS_Trigger150\"] = function()\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "sectors.luau",
            "local F = {}\n\
             F[\"Sector1Init\"] = function()\n\
             return true\n\
             end\n\
             return F",
        ),
        // A quest's file of no trigger is no quest's.
        (
            "quests/0.luau",
            "local F = {}\n\
             F[\"stray\"] = function()\n\
             return true\n\
             end\n\
             return F",
        ),
    ]);
    let live = live(runtime);
    assert_eq!(
        live.quests_held(),
        BTreeMap::from([(12, true), (150, false)])
    );
}

#[test]
fn step_on_runs_base_triggers_queued_by_cell_trigger_while_hero_stands() {
    use bevy::prelude::{App, MinimalPlugins, Transform, Update, Vec3};
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
             F[\"StartCode\"] = function()\n\
             set_base_trigger { _01 = \"line_trip\", _0C = { 3, 0, 0 }, _0D = { 3, 0, 0 } }\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "triggers.luau",
            "local F = {}\n\
             F[\"OMO-1line_trip\"] = function()\n\
             set_var { _01 = \"tripped\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
        ),
    ]);
    let mut live = live(runtime);
    live.run_named(START);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<crate::rewards::QuestWon>()
        .add_message::<CellTrigger>()
        .insert_resource(Heights::row(&[0x40; 8]))
        .add_systems(Update, step_on);
    live.insert_into(app.world_mut());
    let here = paths::centre((1, 0));
    app.world_mut().spawn((
        Transform::from_translation(Vec3::new(here.x, 0.0, here.y)),
        crate::hero::Body::standing(),
    ));
    // First update records the hero's starting cell (1, 0); hero stays standing there.
    app.update();
    assert_eq!(
        app.world()
            .resource::<ScriptState>()
            .state
            .variables
            .get("tripped"),
        None
    );
    // Queueing CellTrigger for (3, 0) runs its base trigger without moving the hero.
    app.world_mut().write_message(CellTrigger {
        cell: (3, 0),
        layer: 0,
    });
    app.update();
    assert_eq!(
        app.world()
            .resource::<ScriptState>()
            .state
            .variables
            .get("tripped"),
        Some(1)
    );
}

#[test]
fn case_mismatched_and_nested_calls_obey_quest_guards_and_timer_limits() {
    let long_name = "a".repeat(64);
    let long_source = format!(
        "local F = {{}}\n\
         F[\"{long_name}\"] = function()\n\
         set_var {{ _01 = \"long_ran\", _0B = 1 }}\n\
         return true\n\
         end\n\
         return F"
    );
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
             F[\"caller\"] = function()\n\
             call(\"auftrag22\")\n\
             call(\"AUFTRAG22\")\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "quests/22.luau",
            "local F = {}\n\
             F[\"auftrag22\"] = function()\n\
             set_var { _01 = \"q22\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "quests/7.luau",
            "local F = {}\n\
             F[\"QIS_Trigger7\"] = function()\n\
             return true\n\
             end\n\
             F[\"late7\"] = function()\n\
             set_var { _01 = \"q7\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "quests/0.luau",
            "local F = {}\n\
             F[\"stray\"] = function()\n\
             set_var { _01 = \"q0\", _0B = 1 }\n\
             return true\n\
             end\n\
             return F",
        ),
        ("long.luau", &long_source),
    ]);
    let mut live = live(runtime);
    // Case-mismatched top-level and nested calls into unset-up quest 22 do not run.
    live.run_named("AUFTRAG22");
    live.run_named("caller");
    assert_eq!(live.variable("q22"), 0);
    // `quests/0.luau` (`+0x48 == 0`) is not gated on quest 0.
    live.run_named("STRAY");
    assert_eq!(live.variable("q0"), 1);
    // Case-mismatched timer for finished quest 7 and `>= 64`-byte timer name do not run.
    live.transition(Transition::SetUp, 7);
    live.transition(Transition::Trigger, 7);
    live.transition(Transition::Exit, 7);
    live.state.timers.set(1, "LATE7", 5);
    live.state.timers.set(2, &long_name, 5);
    live.clock(0);
    live.clock(10);
    assert_eq!(live.variable("q7"), 0);
    assert_eq!(live.variable("long_ran"), 0);
    // `run_function` canonicalizes before checking `SET_UP`.
    let mut world = World::new();
    world.init_resource::<ObjStates>();
    world.init_resource::<BuildingStates>();
    world.init_resource::<Healths>();
    world.init_resource::<WorldRecords>();
    world.init_resource::<HeroHome>();
    world.init_resource::<Infos>();
    world.init_resource::<Popups>();
    live.insert_into(&mut world);
    let lines = run_function(&mut world, "AUFTRAG22").expect("canonicalizes");
    assert!(lines[0].contains("waits for its quest 22"), "{lines:?}");
    assert_eq!(world.resource::<ScriptState>().variable("q22"), 0);
}

#[test]
fn finished_quest_gates_nested_rewards_and_create_obj_unless_between_calls() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\n\
             F[\"caller\"] = function()\n\
             call(\"done7\")\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "quests/7.luau",
            "local F = {}\n\
             F[\"QIS_Trigger7\"] = function()\n\
             return true\n\
             end\n\
             F[\"done7\"] = function()\n\
             add_gold { _0B = 100 }\n\
             add_exp { _0B = 200 }\n\
             prize { _0B = 1 }\n\
             create_obj { _01 = \"res:6048\", _02 = 6048, _04 = \"CPOS:hero\", _61 = true }\n\
             create_obj { _02 = 5218, _04 = { 1, 2, 0 } }\n\
             return true\n\
             end\n\
             return F",
        ),
        (
            "quests/65.luau",
            "local F = {}\n\
             F[\"QIS_Trigger65\"] = function()\n\
             return true\n\
             end\n\
             F[\"QIS_OnExit65\"] = function()\n\
             return true\n\
             end\n\
             F[\"Exit65\"] = function()\n\
             exit_quest { _0B = 65 }\n\
             add_gold { _0B = 100 }\n\
             add_exp { _0B = 200 }\n\
             prize { _0B = 1 }\n\
             create_obj { _02 = 5218, _04 = { 1, 2, 0 } }\n\
             return true\n\
             end\n\
             return F",
        ),
    ]);
    let mut live = live(runtime);
    for q in [7, 65] {
        live.transition(Transition::SetUp, q);
        live.transition(Transition::Trigger, q);
    }
    live.transition(Transition::Exit, 7);
    // Nested call from a non-quest caller into finished quest 7 blocks rewards and `CreateObj`.
    let blocked = live.run_named("caller");
    assert!(blocked.given.is_empty());
    assert!(
        blocked.records.is_empty(),
        "expected no reward or create_obj records, got {:?}",
        kinds(&blocked.records)
    );
    // `Exit65` calls `exit_quest` whose `QIS_OnExit65` returns (`0x94E07C == -1`, `between == true`),
    // so subsequent rewards and `CreateObj` still emit.
    let post_exit = live.run_named("Exit65");
    let record_kinds = kinds(&post_exit.records);
    for expected in [18_u16, 17, 125, 8] {
        assert!(
            record_kinds.contains(&expected),
            "expected record kind {expected} in {record_kinds:?}"
        );
    }
}

#[test]
fn recorder_record_and_defer_expand_plus_var_operands() {
    let runtime = runtime(&[
        (
            "start.luau",
            "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
        ),
        (
            "expand.luau",
            "local F = {}\n\
             F[\"go\"] = function()\n\
             set_var { _01 = \"GNr\", _0B = 11 }\n\
             create_npc { _01 = \"npc_+Var(GNr)\", _02 = 76, _04 = { 10, 20, 0 } }\n\
             region_change { _69 = \"+Var(GNr)\", _02 = { 100, 200 } }\n\
             set_anim_mode { _0B = 1 }\n\
             call(\"fn\", { _01 = \"npc_+Var(GNr)\" })\n\
             set_anim_mode { _0B = 0 }\n\
             return true\n\
             end\n\
             F[\"fn\"] = function() return true end\n\
             return F",
        ),
    ]);
    let mut live = live(runtime);
    let effects = live.run_named("go");
    assert_eq!(live.state.area_types.turn(11, 100).map(|t| t.to), Some(200));
    assert_eq!(live.state.area_types.turn(0, 100), None);
    let npc_name = effects.records.iter().find_map(|r| {
        if r.kind != 1 {
            return None;
        }
        let Body::Operands(ops) = &r.body else {
            return None;
        };
        ops.iter().find_map(|o| match (o.tag, &o.value) {
            (0x01, Value::Str(s)) => Some(s.as_str()),
            _ => None,
        })
    });
    assert_eq!(npc_name, Some("npc_11"));
    let deferred_target = effects.records.iter().find_map(|r| {
        if r.kind != CALL_FUNCTION {
            return None;
        }
        let Body::Operands(ops) = &r.body else {
            return None;
        };
        match ops.as_slice() {
            [_, op] => match &op.value {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            },
            _ => None,
        }
    });
    assert_eq!(deferred_target, Some("npc_11"));
}

#[test]
fn exit_and_lose_quest_ignore_quest_zero_and_scan_all_operands() {
    let make_live = || {
        let mut index = Index::default();
        index.quest_names.insert("main_five".into(), 5);
        index.quest_names.insert("side_six".into(), 6);
        live(runtime_of(
            &[
                (
                    "start.luau",
                    "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
                ),
                (
                    "quests/0.luau",
                    "local F = {}\nF[\"Stray\"] = function() return true end\nreturn F",
                ),
                (
                    "quests/5.luau",
                    "local F = {}\n\
                     F[\"QIS_Trigger5\"] = function() return true end\n\
                     F[\"QIS_OnEnter5\"] = function() return true end\n\
                     F[\"QIS_OnExit5\"] = function() return true end\n\
                     F[\"QIS_OnLose5\"] = function() return true end\n\
                     F[\"end_zero\"] = function()\n\
                     exit_quest { _0B = 0 }\n\
                     return true\n\
                     end\n\
                     return F",
                ),
                (
                    "quests/6.luau",
                    "local F = {}\n\
                     F[\"QIS_Trigger6\"] = function() return true end\n\
                     F[\"QIS_OnEnter6\"] = function() return true end\n\
                     F[\"QIS_OnExit6\"] = function() return true end\n\
                     F[\"QIS_OnLose6\"] = function() return true end\n\
                     return F",
                ),
                (
                    "ops.luau",
                    "local F = {}\n\
                     F[\"end_second_num\"] = function()\n\
                     exit_quest { _0B = { 9999, 6 } }\n\
                     return true\n\
                     end\n\
                     F[\"lose_by_name\"] = function()\n\
                     lose_quest { _01 = { \"unknown\", \"Main_Five\" } }\n\
                     return true\n\
                     end\n\
                     F[\"end_bad_name_good_num\"] = function()\n\
                     exit_quest { _01 = \"unknown\", _0B = 6 }\n\
                     return true\n\
                     end\n\
                     return F",
                ),
            ],
            index,
        ))
    };
    // 1. With `quests/0.luau` present, `exit_quest { _0B = 0 }` in quest 5 falls back to quest 5.
    let mut live1 = make_live();
    live1.transition(Transition::SetUp, 5);
    live1.transition(Transition::Trigger, 5);
    live1.run_named("end_zero");
    assert_ne!(live1.state.quests.flags(5) & quests::FINISHED, 0);
    assert_eq!(live1.state.quests.flags(0) & quests::FINISHED, 0);

    // 2. Second `_0B` finishes quest 6, and second `_01` loses quest 5.
    let mut live2 = make_live();
    for q in [5, 6] {
        live2.transition(Transition::SetUp, q);
        live2.transition(Transition::Trigger, q);
    }
    live2.run_named("end_second_num");
    assert_ne!(live2.state.quests.flags(6) & quests::FINISHED, 0);
    live2.run_named("lose_by_name");
    assert_ne!(live2.state.quests.flags(5) & quests::FINISHED, 0);

    // 3. Invalid `_01` with valid `_0B` finishes quest 6.
    let mut live3 = make_live();
    live3.transition(Transition::SetUp, 6);
    live3.transition(Transition::Trigger, 6);
    live3.run_named("end_bad_name_good_num");
    assert_ne!(live3.state.quests.flags(6) & quests::FINISHED, 0);
}

#[test]
fn num_str_variable_expression_deletes_unset_inner_and_keeps_negative_default() {
    let matched = |vars: &[(&str, i32)], func: &str| -> bool {
        let mut live = live(runtime(&[
            (
                "start.luau",
                "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
            ),
            (
                "cmp.luau",
                "local F = {}\n\
                 F[\"check_expr\"] = function()\n\
                 if test { _48 = { var(\"A+Var(B)\", -1), \"X\" } } then\n\
                 set_var { _01 = \"matched\", _0B = 1 }\n\
                 end\n\
                 return true\n\
                 end\n\
                 F[\"check_lit\"] = function()\n\
                 if test { _48 = { var(\"OUTER\", -1), \"X\" } } then\n\
                 set_var { _01 = \"matched\", _0B = 1 }\n\
                 end\n\
                 return true\n\
                 end\n\
                 return F",
            ),
        ]));
        for &(k, v) in vars {
            live.state.variables.set(k, v);
        }
        live.run_named(func);
        live.state.variables.get("matched") == Some(1)
    };
    // 1. B unset, A = 5 -> RHS is A (5), not A0.
    assert!(matched(&[("A", 5), ("A0", 99), ("X", 5)], "check_expr"));
    assert!(!matched(&[("A", 5), ("A0", 99), ("X", 99)], "check_expr"));
    // 2. B = 1, A1 unset -> RHS stays -1 (not 0).
    assert!(!matched(&[("B", 1), ("X", 0)], "check_expr"));
    assert!(matched(&[("B", 1), ("X", -1)], "check_expr"));
    // 3. Literal-only second string (no `+`) keeps -1 when unset, uses value when set.
    assert!(!matched(&[("X", 0)], "check_lit"));
    assert!(matched(&[("X", -1)], "check_lit"));
    assert!(matched(&[("OUTER", 9), ("X", 9)], "check_lit"));
}

#[test]
fn set_base_trigger_supports_repeated_numeric_corners_and_mixed_order() {
    let mut live = live(runtime(&[
        (
            "start.luau",
            "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
        ),
        (
            "trig.luau",
            "local F = {}\n\
             F[\"repeated_0c\"] = function()\n\
             set_base_trigger { _01 = \"t_0c\", _0C = { { 10, 20, 0 }, { 12, 22, 0 } } }\n\
             return true\n\
             end\n\
             F[\"repeated_04\"] = function()\n\
             set_base_trigger { _01 = \"t_04\", _04 = { { 30, 40, 0 }, { 32, 42, 0 } } }\n\
             return true\n\
             end\n\
             F[\"mixed_ordered\"] = function()\n\
             set_base_trigger { _01 = \"t_mix\", _04 = { 52, 62, 2 }, _0C = { 50, 60, 1 }, order = { 0x01, 0x0C, 0x04 } }\n\
             return true\n\
             end\n\
             return F",
        ),
    ]));
    live.run_named("repeated_0c");
    assert_eq!(live.state.triggers.at((11, 21), 0), Some("t_0c"));
    assert!(live.state.triggers.at((9, 21), 0).is_none());

    live.run_named("repeated_04");
    assert_eq!(live.state.triggers.at((31, 41), 0), Some("t_04"));

    live.run_named("mixed_ordered");
    // `_04` was last in `order`, so its layer (2) sets the trigger's floor.
    assert_eq!(live.state.triggers.at((51, 61), 2), Some("t_mix"));
    assert!(live.state.triggers.at((51, 61), 1).is_none());
}

#[test]
fn set_trigger_state_evaluates_tags_in_record_order() {
    let mut live = live(runtime(&[
        (
            "start.luau",
            "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
        ),
        (
            "trig.luau",
            "local F = {}\n\
             F[\"open_then_bar_marks\"] = function()\n\
             set_trigger_state { _01 = \"a\", _06 = true, _0F = true, marks = { 0x0F, 0x06 } }\n\
             return true\n\
             end\n\
             F[\"bar_then_open\"] = function()\n\
             set_trigger_state { _01 = \"b\", _06 = true, _0F = true, marks = { 0x06, 0x0F } }\n\
             return true\n\
             end\n\
             F[\"open_then_word_zero\"] = function()\n\
             set_trigger_state { _01 = \"c\", _0B = 0, _0F = true, order = { 0x01, 0x0F, 0x0B } }\n\
             return true\n\
             end\n\
             F[\"word_one_then_bar\"] = function()\n\
             set_trigger_state { _01 = \"d\", _06 = true, _0B = 1, order = { 0x01, 0x0B, 0x06 } }\n\
             return true\n\
             end\n\
             F[\"sorted_bar_word_open\"] = function()\n\
             set_trigger_state { _01 = \"e\", _06 = true, _0B = 1, _0F = true, marks = { 0x06, 0x0F } }\n\
             return true\n\
             end\n\
             return F",
        ),
    ]));
    // [0x0F, 0x06] -> 0x8000 (barred=true, open=false).
    let eff = live.run_named("open_then_bar_marks");
    assert_eq!(
        eff.states,
        vec![ObjState {
            name: "a".into(),
            barred: Some(true),
            open: Some(false),
            signal: false,
            trigger: true,
        }]
    );
    // [0x06, 0x0F] -> 0x8001 (barred=true, open=true).
    let eff = live.run_named("bar_then_open");
    assert_eq!(
        eff.states,
        vec![ObjState {
            name: "b".into(),
            barred: Some(true),
            open: Some(true),
            signal: false,
            trigger: true,
        }]
    );
    // [0x0F, 0x0B(0)] -> 0x0000 (barred=false, open=false).
    let eff = live.run_named("open_then_word_zero");
    assert_eq!(
        eff.states,
        vec![ObjState {
            name: "c".into(),
            barred: Some(false),
            open: Some(false),
            signal: false,
            trigger: true,
        }]
    );
    // [0x0B(1), 0x06] -> 0x8000 (barred=true, open=false).
    let eff = live.run_named("word_one_then_bar");
    assert_eq!(
        eff.states,
        vec![ObjState {
            name: "d".into(),
            barred: Some(true),
            open: Some(false),
            signal: false,
            trigger: true,
        }]
    );
    // [0x06, 0x0B(1), 0x0F] (sorted tags, no `order`, sorted `marks`) -> 0x0001 (barred=false, open=true).
    let eff = live.run_named("sorted_bar_word_open");
    assert_eq!(
        eff.states,
        vec![ObjState {
            name: "e".into(),
            barred: Some(false),
            open: Some(true),
            signal: false,
            trigger: true,
        }]
    );
}

#[test]
fn set_npc_state_uses_last_tag_for_name_knockout_bleeding_and_home_and_defers_anim_create_obj_sparks()
 {
    let mut live = live(runtime(&[
        (
            "start.luau",
            "local F = {}\nF[\"StartCode\"] = function() return true end\nreturn F",
        ),
        (
            "m4.luau",
            "local F = {}\n\
             F[\"last_wins\"] = function()\n\
             set_npc_state {\n\
               _01 = { \"npc_first\", \"HERO\" },\n\
               _8C = { 100, 500 },\n\
               _84 = { { 10, 60 }, { 25, 120 } },\n\
               _4D = { { 10, 20, 0 }, { 30, 40, 2 } },\n\
             }\n\
             return true\n\
             end\n\
             F[\"last_not_hero\"] = function()\n\
             set_npc_state {\n\
               _01 = { \"HERO\", \"other_npc\" },\n\
               _8C = 500,\n\
               _4D = { 10, 20, 0 },\n\
             }\n\
             return true\n\
             end\n\
             F[\"deferred_obj_sparks\"] = function()\n\
             set_anim_mode {}\n\
             create_obj {\n\
               _01 = { \"obj_a\", \"actor_b\" },\n\
               _02 = 6001,\n\
               _04 = { 100, 200, 0 },\n\
               _54 = 0,\n\
               _79 = { 0x00FF00, 1 },\n\
             }\n\
             set_play_mode {}\n\
             return true\n\
             end\n\
             return F",
        ),
    ]));
    // #6020: last `_01` ("HERO"), last `_8C` (500), last repeated `_84` (25, 120), last `_4D` (30, 40, 2).
    let eff = live.run_named("last_wins");
    assert_eq!(eff.knock_outs.len(), 1);
    assert_eq!(eff.knock_outs[0].art, 500);
    assert_eq!(
        eff.bleedings,
        vec![crate::effects::ScriptBleeding(Some((25.0, 120.0)))]
    );
    assert_eq!(
        eff.home,
        Some(Teleport {
            cell: (30, 40),
            layer: 2,
            heading: None,
        })
    );

    // Last `_01` is not HERO -> hero branches skipped.
    let eff = live.run_named("last_not_hero");
    assert!(eff.knock_outs.is_empty());
    assert!(eff.home.is_none());

    // #6021: deferred `CreateObj` with `_79` + `_54 >= 0` under anim mode does NOT emit `Partikel`
    // immediately during script execution (left for kind-13 queuing in `npcs`).
    let eff = live.run_named("deferred_obj_sparks");
    assert!(eff.particles.is_empty());
}

#[test]
fn dec_var_subtracts_literal_or_var_defaults_to_one_clamps_zero_and_creates_missing() {
    let mut live = live_of(&[(
        "decvar.luau",
        "local F = {}\n\
         F[\"run\"] = function()\n\
           set_var { _01 = \"hp\", _0B = 10 }\n\
           dec_var { _01 = \"hp\", _0B = 3 }\n\
           set_var { _01 = \"after_lit\", _01_copy = true }\n\
           return true\n\
         end\n\
         F[\"step_default\"] = function()\n\
           dec_var { _01 = \"hp\" }\n\
           return true\n\
         end\n\
         F[\"step_var\"] = function()\n\
           set_var { _01 = \"step\", _0B = 4 }\n\
           dec_var { _01 = { \"hp\", \"step\" } }\n\
           return true\n\
         end\n\
         F[\"clamp\"] = function()\n\
           dec_var { _01 = \"hp\", _0B = 99 }\n\
           dec_var { _01 = \"missing_var\", _0B = 5 }\n\
           return true\n\
         end\n\
         return F",
    )]);
    live.run_named("run");
    assert_eq!(live.state.variables.get("hp"), Some(7));
    live.run_named("step_default");
    assert_eq!(live.state.variables.get("hp"), Some(6));
    live.run_named("step_var");
    assert_eq!(live.state.variables.get("hp"), Some(2));
    live.run_named("clamp");
    assert_eq!(live.state.variables.get("hp"), Some(0));
    assert_eq!(live.state.variables.get("missing_var"), Some(0));
}

#[test]
fn if_0x48_loc_rg_checks_def_pos_x_or_missing_true_and_0x3a_ands_repeated_pairs() {
    let mut live = live_of(&[(
        "if_gaps.luau",
        "local F = {}\n\
         F[\"check_loc\"] = function()\n\
           if test { _48 = { 0, \"LOC_RG1_ZIEL1\" } } then\n\
             set_var { _01 = \"missing_zero\", _0B = 1 }\n\
           end\n\
           if test { _48 = { 99, \"loc_rg1_ziel1\" } } then\n\
             set_var { _01 = \"missing_99\", _0B = 1 }\n\
           end\n\
           def_pos { _01 = \"LOC_RG1_ZIEL1\", _0B = { 3205, 2910 } }\n\
           if test { _48 = { 0, \"LOC_RG1_ZIEL1\" } } then\n\
             set_var { _01 = \"set_zero\", _0B = 1 }\n\
           end\n\
           if test { _48 = { 3205, \"LOC_RG1_ZIEL1\" } } then\n\
             set_var { _01 = \"set_x\", _0B = 1 }\n\
           end\n\
           if test { _48 = { 2910, \"LOC_RG1_ZIEL1\" } } then\n\
             set_var { _01 = \"set_y\", _0B = 1 }\n\
           end\n\
           if test { _6D = { 0, \"LOC_RG1_ZIEL1\" } } then\n\
             set_var { _01 = \"gt_loc\", _0B = 1 }\n\
           end\n\
           return true\n\
         end\n\
         F[\"check_3a\"] = function()\n\
           if test { _3A = { { \"HERO\", \"res:17527\" }, { \"HERO\", \"res:17526\" } } } then\n\
             set_var { _01 = \"both_held\", _0B = 1 }\n\
           else\n\
             set_var { _01 = \"both_held\", _0B = 0 }\n\
           end\n\
           return true\n\
         end\n\
         return F",
    )]);
    live.run_named("check_loc");
    assert_eq!(live.state.variables.get("missing_zero"), Some(1));
    assert_eq!(live.state.variables.get("missing_99"), Some(1));
    assert_eq!(live.state.variables.get("set_zero"), None);
    assert_eq!(live.state.variables.get("set_x"), Some(1));
    assert_eq!(live.state.variables.get("set_y"), None);
    assert_eq!(live.state.variables.get("gt_loc"), None);

    // Repeated `_3A` requires both items to be held (logical AND).
    live.run_named("check_3a");
    assert_eq!(live.state.variables.get("both_held"), Some(0));

    live.state.items.add(6001, "res:17527");
    live.run_named("check_3a");
    assert_eq!(live.state.variables.get("both_held"), Some(0));

    live.carried.insert("res:17526".into());
    live.run_named("check_3a");
    assert_eq!(live.state.variables.get("both_held"), Some(1));
}

#[test]
fn tags_spot_resolves_cpos_for_hero_creatures_and_non_creature_objects() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<crate::rewards::QuestWon>();
    insert_test_scripts(
        app.world_mut(),
        &[(
            "cpos.luau",
            "local F = {}\n\
             F[\"use_cpos\"] = function()\n\
               set_base_trigger { _01 = \"tr_cpos\", _0C = \"CPOS:crate_obj\", _0D = \"CPOS:npc_one\" }\n\
               teleport { _01 = \"HERO\", _04 = \"CPOS:crate_obj\" }\n\
               return true\n\
             end\n\
             return F",
        )],
    );
    let hero = app
        .world_mut()
        .spawn((
            crate::hero::Body::standing(),
            Transform::from_translation(iso::ground(10.5, 10.5)),
        ))
        .id();
    app.world_mut().spawn((
        ScriptName("npc_one".into()),
        Transform::from_translation(iso::ground(25.5, 35.5)),
    ));
    app.world_mut().spawn((
        npcs::ObjectName("crate_obj".into()),
        Transform::from_translation(iso::ground(20.5, 30.5)),
        crate::buildings::Layered {
            building: None,
            layer: 2,
            open: false,
        },
    ));
    run_function(app.world_mut(), "use_cpos").unwrap();
    let live = app.world().get_resource::<ScriptState>().unwrap();
    assert_eq!(live.state.triggers.at((22, 32), 2), Some("tr_cpos"));
    let hero_pos = app.world().get::<Transform>(hero).unwrap().translation;
    assert_eq!(paths::cell_of(hero_pos.x, hero_pos.z), (20, 30));
}

#[test]
fn replace_spawn_keeps_tag_0x74_in_word() {
    let mut live = live_of(&[(
        "rs74.luau",
        "local F = {}\n\
         F[\"rs74\"] = function()\n\
           replace_spawn { _02 = { 10, 20 }, _69 = \"1\", _74 = true }\n\
           return true\n\
         end\n\
         return F",
    )]);
    live.run_named("rs74");
    let fill = opensacred_rules::spawning::Fill {
        per_area: (1, 1, 1),
        entries: vec![opensacred_rules::spawning::Entry {
            creature: 10,
            weight: 1,
            hostile: true,
        }],
        hostile: true,
        word: 0,
    };
    let out = live.state.replacements.fill(1, &fill);
    assert_eq!(out.entries[0].creature, 20);
    assert_eq!(out.word, 0x800_0000);
}

#[test]
fn teleport_0x20_play_sound_0x16_info_player_alt_tags_and_set_play_mode_with_name() {
    let mut live = live_of(&[(
        "lf1.luau",
        "local F = {}\n\
         F[\"run_all\"] = function()\n\
           teleport { _01 = \"HERO\", _20 = { 5367, 10733, 2 } }\n\
           play_sound { _01 = \"IGNORED\", _16 = \"SOUND_FX_VERRUECKTER_SFX\" }\n\
           info_player { _0B = 1, _1E = \"KEY_1E\" }\n\
           info_player { _0B = 2, _1D = 17643 }\n\
           info_player { _0B = 10, _16 = \"witz1.bmp\" }\n\
           set_cinema_mode {}\n\
           set_play_mode { _01 = \"npc_one\" }\n\
           return true\n\
         end\n\
         return F",
    )]);
    let eff = live.run_named("run_all");
    assert_eq!(
        eff.teleports,
        vec![Teleport {
            cell: (100, 200),
            layer: 2,
            heading: None,
        }]
    );
    assert_eq!(eff.window.sounds, vec!["SOUND_FX_VERRUECKTER_SFX"]);
    assert_eq!(
        eff.infos,
        vec![
            (1, "KEY_1E".into()),
            (2, "17643".into()),
            (10, "witz1.bmp".into()),
        ]
    );
    assert!(!live.mode.anim && !live.mode.cinema);
}

#[test]
fn dlgnpc_speaker_persists_across_talk_and_answer_and_resolves_morph() {
    let mut live = live_of(&[(
        "dlgnpc.luau",
        "local F = {}\n\
         F[\"Dialog:dlg_morph\"] = function()\n\
           morph { _01 = \"DLGNPC\", _02 = 183 }\n\
           set_button { _01 = { \"ok\", \"btn_morph\" } }\n\
           return true\n\
         end\n\
         F[\"btn_morph\"] = function()\n\
           set_anim_mode {}\n\
           morph { _01 = \"dlgnpc\", _02 = 184 }\n\
           set_play_mode {}\n\
           return true\n\
         end\n\
         return F",
    )]);
    let morph_name = |records: &[Record]| -> Option<String> {
        records.iter().find_map(|r| {
            (r.kind == MORPH).then(|| match &r.body {
                netscript::Body::Operands(ops) => {
                    ops.iter().find_map(|o| match (o.tag, &o.value) {
                        (0x01, Value::Str(s)) => Some(s.clone()),
                        _ => None,
                    })
                }
                _ => None,
            })?
        })
    };
    let eff = live.talk_as("dlg_morph", Some("Res:17100")).unwrap();
    assert_eq!(morph_name(&eff.records).as_deref(), Some("res:17100"));
    // Speaker stays DLGNPC through the button's `answer` function too (`0x499DA0`).
    let ans = live.answer("btn_morph");
    assert_eq!(morph_name(&ans.records).as_deref(), Some("res:17100"));
    // Talking without a speaker clears DLGNPC so `Morph` resolves to an empty name.
    let no_speaker = live.talk_as("dlg_morph", None).unwrap();
    assert_eq!(morph_name(&no_speaker.records).as_deref(), Some(""));
}

#[test]
fn has_trigger_and_has_due_timer_gate_quiet_ticks() {
    let mut live = live_of(&[(
        "gate.luau",
        "local F = {}\n\
         F[\"setup\"] = function()\n\
           set_base_trigger { _01 = \"tr_a\", _0C = { 10, 20, 0 }, _0D = { 11, 21, 0 } }\n\
           set_timer { _01 = \"later\", _0B = 1, _38 = 5 }\n\
           return true\n\
         end\n\
         F[\"OMO-1tr_a\"] = function()\n\
           return true\n\
         end\n\
         F[\"later\"] = function()\n\
           return true\n\
         end\n\
         return F",
    )]);
    assert!(!live.has_trigger((10, 20), 0));
    assert!(!live.has_due_timer(100));

    live.clock(10);
    live.run_named("setup");
    assert!(live.has_trigger((10, 20), 0));
    assert!(live.has_trigger((11, 21), 0));
    assert!(!live.has_trigger((12, 20), 0));
    assert!(!live.has_trigger((10, 20), 2));
    assert!(!live.has_due_timer(10));
    assert!(!live.has_due_timer(14));
    assert!(live.has_due_timer(15));
}

#[test]
fn trigger_bindings_follow_startcode_order_and_runtime_move_over() {
    let mut index = Index {
        triggers: vec![
            ("tr_door".into(), "OMO-1z_first".into()),
            ("tr_door".into(), "OMO-1a_second".into()),
        ],
        ..Index::default()
    };
    index
        .leads
        .insert("OMO-1z_first".into(), Lead::Cell(100, 200, 0));
    index
        .leads
        .insert("OMO-1a_second".into(), Lead::Cell(300, 400, 0));
    index
        .leads
        .insert("SelfTriggerQuest42".into(), Lead::Cell(500, 600, 0));
    let runtime = runtime_of(
        &[
            (
                "start.luau",
                "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                   set_up_quest { _0B = 42 }\n\
                   return true\n\
                 end\n\
                 F[\"OMO-1z_first\"] = function()\n\
                   return true\n\
                 end\n\
                 F[\"OMO-1a_second\"] = function()\n\
                   return true\n\
                 end\n\
                 return F",
            ),
            (
                "quests/42.luau",
                "local F = {}\n\
                 F[\"QIS_Trigger42\"] = function()\n\
                   return true\n\
                 end\n\
                 F[\"QIS_OnEnter42\"] = function()\n\
                   move_over { _01 = \"TR_Runtime\" }\n\
                   return true\n\
                 end\n\
                 F[\"SelfTriggerQuest42\"] = function()\n\
                   return true\n\
                 end\n\
                 return F",
            ),
        ],
        index,
    );
    let mut live = live(runtime);
    // `Index::triggers` keeps `StartCode` order (`z_first` before `a_second`).
    assert_eq!(live.lead("tr_door"), Some((100, 200)));
    assert_eq!(live.lead("tr_runtime"), None);
    // Runtime `MoveOver` (type 39) binds the trigger to `SelfTriggerQuest<quest>`.
    live.run_named("QIS_OnEnter42");
    assert_eq!(live.lead("tr_runtime"), Some((500, 600)));
}

#[test]
fn teleporter_record_unlocks_bits_and_picks_dialog_mode() {
    use crate::portals::Triggered;
    use opensacred_rules::portals::Mode;

    let mut live = live_of(&[(
        "portals.luau",
        "local F = {}\n\
         F[\"tp_ancaria\"] = function()\n\
           teleporter { _0B = 0 }\n\
           return true\n\
         end\n\
         F[\"tp_underworld\"] = function()\n\
           teleporter { _0B = 14 }\n\
           return true\n\
         end\n\
         F[\"tp_multi\"] = function()\n\
           teleporter { _0B = { 2, 18 } }\n\
           return true\n\
         end\n\
         F[\"tp_negative\"] = function()\n\
           teleporter { _0B = -1 }\n\
           return true\n\
         end\n\
         F[\"tp_empty\"] = function()\n\
           teleporter {}\n\
           return true\n\
         end\n\
         return F",
    )]);
    assert_eq!(
        live.run_named("tp_ancaria").portals,
        vec![Triggered {
            bits: 1 << 0,
            mode: Some(Mode::Ancaria),
        }]
    );
    assert_eq!(
        live.run_named("tp_underworld").portals,
        vec![Triggered {
            bits: 1 << 14,
            mode: Some(Mode::Underworld),
        }]
    );
    assert_eq!(
        live.run_named("tp_multi").portals,
        vec![Triggered {
            bits: (1 << 2) | (1 << 18),
            mode: Some(Mode::Underworld),
        }]
    );
    assert_eq!(
        live.run_named("tp_negative").portals,
        vec![Triggered {
            bits: 1 << 31,
            mode: None,
        }]
    );
    assert_eq!(
        live.run_named("tp_empty").portals,
        vec![Triggered {
            bits: 0,
            mode: None,
        }]
    );
}

#[test]
fn if_test_0x81_checks_locked_objects_and_ands_repeated_operands() {
    let mut live = live_of(&[(
        "locks.luau",
        "local F = {}\n\
         F[\"check_single\"] = function()\n\
           if test { _81 = \"Gate_A\" } then\n\
             set_var { _01 = \"a_locked\", _0B = 1 }\n\
           end\n\
           if test { _81 = \"Gate_B\" } then\n\
             set_var { _01 = \"b_locked\", _0B = 1 }\n\
           end\n\
           if test { _81 = \"Missing\" } then\n\
             set_var { _01 = \"missing_locked\", _0B = 1 }\n\
           end\n\
           if test { _81 = { \"Gate_A\", \"BareObj\" } } then\n\
             set_var { _01 = \"both_locked\", _0B = 1 }\n\
           end\n\
           if test { _81 = { \"Gate_A\", \"Gate_B\" } } then\n\
             set_var { _01 = \"mixed_locked\", _0B = 1 }\n\
           end\n\
           return true\n\
         end\n\
         return F",
    )]);
    live.locked_objects = ["gate_a".to_owned(), "bareobj".to_owned()].into();
    live.run_named("check_single");
    assert_eq!(live.state.variables.get("a_locked"), Some(1));
    assert_eq!(live.state.variables.get("b_locked"), None);
    assert_eq!(live.state.variables.get("missing_locked"), None);
    assert_eq!(live.state.variables.get("both_locked"), Some(1));
    assert_eq!(live.state.variables.get("mixed_locked"), None);
}

#[test]
fn make_hiding_place_accepts_1d_1e_slots_and_var_fallback_count() {
    let mut live = live_of(&[(
        "stashes.luau",
        "local F = {}\n\
         F[\"setup\"] = function()\n\
           add_pool_pos { _01 = \"Pool_A\", _0B = { 10, 20 } }\n\
           add_pool_pos { _01 = \"Pool_B\", _0B = { 30, 40 } }\n\
           set_var { _01 = \"VCount\", _0B = 1 }\n\
           -- 3 names across `_1E`, `_01`, `_1D` in `order` (`[text, pool, fn]`), explicit `_0B = 1`:\n\
           make_hiding_place { _1E = \"res:label_one\", _01 = \"Pool_A\", _1D = \"Fn_One\", _0B = 1, order = { 30, 1, 29, 11 } }\n\
           -- 4 names with missing `_0B` (`-1`): reads 4th name as variable `VCount` (= 1):\n\
           make_hiding_place { _1E = \"res:label_two\", _01 = { \"Pool_B\", \"VCount\" }, _1D = \"Fn_Two\", order = { 30, 1, 29, 1 } }\n\
           -- 4 names with explicit positive `_0B` fails `0x4B0C00`'s `name_count == 3` guard:\n\
           make_hiding_place { _01 = { \"res:bad\", \"Pool_A\", \"Fn_Bad\", \"Extra\" }, _0B = 1, order = { 1, 1, 1, 1, 11 } }\n\
           return true\n\
         end\n\
         return F",
    )]);
    live.run_named("setup");
    let fns: Vec<&str> = live
        .state
        .stashes
        .0
        .iter()
        .map(|s| s.function.as_str())
        .collect();
    assert_eq!(fns, vec!["Fn_One", "Fn_Two"]);
    assert_eq!(live.state.stashes.0[0].text, "label_one");
    assert_eq!(live.state.stashes.0[1].text, "label_two");
}

#[test]
fn balance_spawn_item_updates_live_weights_and_survives_save_round_trip() {
    let mut live = live_of(&[(
        "balance.luau",
        "local F = {}\n\
         F[\"set\"] = function()\n\
           balance_spawn_item { _0B = { 15, 82, 20, 1, 40, 40, 1, 1 } }\n\
           return true\n\
         end\n\
         return F",
    )]);
    assert_eq!(
        live.spawn_item(),
        opensacred_rules::containers::DEFAULT_SPAWN_ITEM
    );
    live.run_named("set");
    assert_eq!(live.spawn_item(), [15, 82, 20, 1, 40, 40, 1, 1]);

    let saved = live.saved();
    let text = crate::saves::text_of(&saved).expect("serialize Saved");
    let loaded: Saved = ron::from_str(&text).expect("deserialize Saved");
    assert_eq!(loaded.state.spawn_item.0, [15, 82, 20, 1, 40, 40, 1, 1]);
}

#[test]
fn end_clears_all_queued_script_command_resources() {
    let mut world = World::new();
    world.insert_resource(Mode {
        anim: true,
        cinema: true,
    });
    world.insert_resource(ScriptState::for_test_collect(&[(1, 2)]));
    world.insert_resource(ObjStates(vec![ObjState {
        name: "chest".into(),
        barred: Some(true),
        open: None,
        signal: false,
        trigger: false,
    }]));
    world.insert_resource(BuildingStates(vec![((1, 2), 3)]));
    world.insert_resource(Healths(vec![SetHealth {
        name: Some("hero".into()),
        share: 50,
    }]));
    world.insert_resource(WorldRecords(vec![Record {
        kind: 1,
        body: opensacred_data::netscript::Body::Operands(Vec::new()),
    }]));
    world.insert_resource(HeroHome(Some(Teleport {
        cell: (10, 20),
        layer: 0,
        heading: None,
    })));
    world.insert_resource(Infos(vec![(1, "hello".into())]));
    world.insert_resource(Popups(vec![Begins::Own("hi".into())]));
    world.insert_resource(Due(vec!["fn_a".into()]));

    end(&mut world);

    assert!(!world.resource::<Mode>().anim);
    assert!(!world.resource::<Mode>().cinema);
    assert!(world.get_resource::<ScriptState>().is_none());
    assert!(world.get_non_send::<ScriptVm>().is_none());
    assert!(world.resource::<ObjStates>().0.is_empty());
    assert!(world.resource::<BuildingStates>().0.is_empty());
    assert!(world.resource::<Healths>().0.is_empty());
    assert!(world.resource::<WorldRecords>().0.is_empty());
    assert_eq!(world.resource::<HeroHome>().0, None);
    assert!(world.resource::<Infos>().0.is_empty());
    assert!(world.resource::<Popups>().0.is_empty());
    assert!(world.resource::<Due>().0.is_empty());
}

#[test]
fn script_state_serves_read_consumers_without_vm_and_tracks_collect_claims_and_done() {
    let sources = [(
        "split.luau",
        "local F = {}\n\
         F[\"setup\"] = function()\n\
           set_drop { _02 = { 38, 6005 }, _0B = 75 }\n\
           set_on_collect { _02 = 38, _0B = 2, _41 = \"finished\" }\n\
           replace_spawn { _02 = { 10, 20 }, _69 = \"1\" }\n\
           region_change { _02 = { 10, 21 }, _69 = \"2\" }\n\
           return true\n\
         end\n\
         F[\"once\"] = function()\n\
           inc_var { _01 = \"once_count\", _0B = 1 }\n\
           return \"done\"\n\
         end\n\
         F[\"finished\"] = function()\n\
           set_var { _01 = \"all_collected\", _0B = 1 }\n\
           return true\n\
         end\n\
         return F",
    )];
    let (mut state, vm) = scripts_of(&sources);
    state.creatures.insert(38);
    state.run_named(&vm, "setup");
    state.run_named(&vm, "once");
    assert_eq!(state.variable("once_count"), 1);

    // `DeleteFunktionBlock` state lives in `quests::Scripts::done`, so a brand-new `ScriptVm`
    // skips `once` without copying state out of the previous VM.
    let fresh_vm = ScriptVm::new(runtime(&sources));
    state.run_named(&fresh_vm, "once");
    assert_eq!(state.variable("once_count"), 1);
    assert!(
        state
            .state
            .done
            .contains(&("split.luau".to_owned(), "once".to_owned()))
    );

    // Multi-claim within one frame stops at the active count, and `collect` brings state in sync.
    assert!(state.wants_collect(6005));
    assert!(!state.wants_collect(9999));
    assert!(state.claim_collect(6005));
    assert!(state.wants_collect(6005));
    assert!(state.claim_collect(6005));
    assert!(!state.wants_collect(6005));
    assert!(!state.claim_collect(6005));
    assert!(state.collect(&fresh_vm, 6005).is_some());
    assert!(state.wants_collect(6005));
    assert!(state.collect(&fresh_vm, 6005).is_some());
    assert!(!state.wants_collect(6005));
    assert_eq!(state.variable("all_collected"), 1);

    // Read-only consumers read `ScriptState` as a normal `Res` without `ScriptVm` in the World.
    use bevy::ecs::system::RunSystemOnce as _;
    let mut world = World::new();
    world.insert_resource(state);
    let (drops, replacements, area_turn) = world
        .run_system_once(|scripts: Res<ScriptState>| {
            (
                scripts.drops().of(38).collect::<Vec<_>>(),
                !scripts.replacements().is_empty(),
                scripts.area_types().turn(2, 10).map(|t| t.to),
            )
        })
        .unwrap();
    assert_eq!(drops, [(6005, 75)]);
    assert!(replacements);
    assert_eq!(area_turn, Some(21));
}

#[test]
fn has_gold_gates_dialogue_reward_and_resolves_named_add_gold() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<ObjStates>()
        .init_resource::<BuildingStates>()
        .init_resource::<Healths>()
        .init_resource::<WorldRecords>()
        .init_resource::<HeroHome>()
        .init_resource::<Infos>()
        .init_resource::<Popups>()
        .init_resource::<crate::pickup::Pack>()
        .init_resource::<crate::rewards::Owed>()
        .add_message::<ScriptSound>()
        .add_message::<ScriptLine>()
        .add_message::<Partikel>()
        .add_message::<crate::knockouts::KnockOut>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::compass::GroupAsked>()
        .add_message::<Remark>()
        .add_message::<crate::pickup::Given>()
        .add_message::<crate::stashes::RandomItem>()
        .add_message::<crate::rewards::QuestWon>()
        .add_systems(PreUpdate, carried);
    insert_test_scripts(
        app.world_mut(),
        &[(
            "quest203.luau",
            "local F = {}\n\
             F[\"StartCode\"] = function()\n\
               set_var { _01 = \"RG0203aGold\", _0B = -500 }\n\
               set_var { _01 = \"203\", _0B = 0 }\n\
               set_var_bit { _01 = \"203\", _0B = 3 }\n\
               return true\n\
             end\n\
             F[\"Dialog:Auftrag203\"] = function()\n\
               if test { _49 = { 2, \"203\" } } then\n\
                 text { _1E = \"Qpostsieg\" }\n\
                 set_button { _01 = { \"Res:1024\", \"ok200\" } }\n\
               elseif test { _49 = { 3, \"203\" } } then\n\
                 text { _1E = \"Qsieg\" }\n\
                 set_button { _01 = { \"Res:1024\", \"belohnung203\" } }\n\
               end\n\
               return true\n\
             end\n\
             F[\"belohnung203\"] = function()\n\
               if test { _93 = 500 } then\n\
                 add_gold { _01 = \"HERO\", _0B = \"RG0203aGold\" }\n\
                 prize { _0B = { 2, 10, 3 } }\n\
                 set_var_bit { _01 = \"203\", _0B = 2 }\n\
               else\n\
                 info_player { _01 = \"res:17751\", _0B = 0 }\n\
               end\n\
               return true\n\
             end\n\
             F[\"check_cached\"] = function()\n\
               if test { _93 = 500 } then\n\
                 set_var { _01 = \"rich\", _0B = 1 }\n\
               end\n\
               return true\n\
             end\n\
             return F",
        )],
    );

    // Below 500 gold: `HasGold` fails, showing `res:17751` and leaving bit 2 clear.
    app.world_mut().resource_mut::<crate::pickup::Pack>().gold = 499;
    let first = speak(app.world_mut(), "Auftrag203", None).unwrap();
    assert_eq!(first.texts, ["Qsieg"]);
    assert_eq!(
        first.buttons,
        [("Res:1024".to_owned(), "belohnung203".to_owned())]
    );
    answer(app.world_mut(), "belohnung203");
    assert_eq!(
        app.world().resource::<Infos>().0,
        [(0, "res:17751".to_owned())]
    );
    assert!(app.world().resource::<crate::rewards::Owed>().0.is_empty());
    let repeat = speak(app.world_mut(), "Auftrag203", None).unwrap();
    assert_eq!(repeat.texts, ["Qsieg"]);

    // At 500 gold: `HasGold` passes, `AddGold` resolves `RG0203aGold` to `-500`, and bit 2 locks
    // `Dialog:Auftrag203` onto the post-reward branch.
    app.world_mut().resource_mut::<Infos>().0.clear();
    app.world_mut().resource_mut::<crate::pickup::Pack>().gold = 500;
    answer(app.world_mut(), "belohnung203");
    assert!(app.world().resource::<Infos>().0.is_empty());
    let owed = &app.world().resource::<crate::rewards::Owed>().0;
    assert_eq!(kinds(owed), [18, 125]);
    assert_eq!(
        owed[0].body,
        Body::Operands(vec![
            opensacred_data::netscript::Operand {
                tag: 0x01,
                value: Value::Str("HERO".into()),
            },
            opensacred_data::netscript::Operand {
                tag: 0x0B,
                value: Value::I32(-500),
            },
        ])
    );
    let after = speak(app.world_mut(), "Auftrag203", None).unwrap();
    assert_eq!(after.texts, ["Qpostsieg"]);
    assert_eq!(after.buttons, [("Res:1024".to_owned(), "ok200".to_owned())]);

    // `PreUpdate`'s `carried` also keeps `ScriptState.gold` in sync for non-`World` runs.
    app.world_mut().resource_mut::<crate::pickup::Pack>().gold = 600;
    app.update();
    app.world_mut()
        .resource_scope(|world, mut state: Mut<ScriptState>| {
            let vm = world.non_send::<ScriptVm>();
            state.run_named(vm, "check_cached");
            assert_eq!(state.variable("rich"), 1);
        });
}

#[test]
fn add_gold_resolves_named_0b_variables_and_load_time_has_gold_is_false() {
    let runtime = runtime(&[(
        "gold_vars.luau",
        "local F = {}\n\
         F[\"StartCode\"] = function()\n\
           set_var { _01 = \"Belohnung_Whiskey\", _0B = 800 }\n\
           set_var { _01 = \"k\", _0B = 1 }\n\
           set_var { _01 = \"a1\", _0B = 999 }\n\
           if test { _93 = 0 } then\n\
             set_var { _01 = \"load_gold_passed\", _0B = 1 }\n\
           end\n\
           add_gold { _01 = \"hero\", _0B = \"belohnung_whiskey\" }\n\
           add_gold { _01 = \"HERO\", _0B = \"missing_gold\" }\n\
           add_gold { _01 = \"HERO\", _0B = \"a+Var(k)\" }\n\
           return true\n\
         end\n\
         return F",
    )]);
    let mut state = quests::Scripts::default();
    let mut rng = Rng::of(0, 0, SEED);
    let ran = records(
        &runtime,
        ("TEST", &HashSet::new()),
        (START, 0),
        &mut state,
        &mut rng,
        &mut Vec::new(),
    );
    // Load-time `IF 0x93` fails without a hero (`WorldFacts.gold == None`).
    assert_eq!(state.variables.value("load_gold_passed"), 0);
    // `AddGold` `0x0B` `Value::Name` resolves case-insensitively without `+Var(...)` expansion
    // (`0x47487C`–`0x4749A7`), yielding 0 when unset.
    let amounts: Vec<Value> = ran
        .iter()
        .filter(|r| r.kind == 18)
        .filter_map(|r| match &r.body {
            Body::Operands(ops) => ops
                .iter()
                .find(|op| op.tag == 0x0B)
                .map(|op| op.value.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(amounts, [Value::I32(800), Value::I32(0), Value::I32(0)]);
}
