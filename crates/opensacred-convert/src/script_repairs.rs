//! Repairs of the scripts' data (docs/02 §7.1) that `netscript` makes as it writes the trees.
//!
//! - A start script's cell cut short (#723, docs/decisions/netscript.md, "Chest 1339's cut patch
//!   given its cell"): a repair names its trees and its record by the names in the record and the
//!   one after it; a tree it names whose start script lacks such a record is left as it is, with a
//!   warning.
//! - The quests' defects that the community reports (#356; docs/re/netscript.md, "The community's
//!   quest defects"): an [`Edit`] changes the functions
//!   of one name in every tree that holds them, a [`Rename`] makes every record that names a
//!   function no tree defines name the one meant, and an [`Addition`] adds a function beside
//!   another. A function whose records are not what its repair expects is left as it is, with a
//!   warning.
//! - The old potions that the records make (#1634, docs/decisions/netscript.md, "Scripts' old
//!   potions made the new ones"): [`renew_potions`].
//! - The sounds that the records name wrongly, which the original never plays (#2652,
//!   docs/decisions/sound.md, "Scripts' misnamed sounds named right"): [`rename_sounds`], and
//!   with it the companions' location lines by the companion that their branch tests (#2684,
//!   docs/decisions/sound.md, "Companions' location lines named right"), heard whole before the
//!   hero's ([`companion_waits`], #2688), and the hero's line that the desert bridge's
//!   announcement calls with Vilya, an [`Edit`] (docs/decisions/sound.md, "Desert bridge's hero's
//!   line with Vilya").
//! - The underworld's statues of the power-up 1 (#5824, docs/decisions/netscript.md,
//!   "Underworld's statues of power-up 1 open their own dialogue"): an [`Edit`].

use opensacred_data::netscript::{Body, Function, Operand, Record, Tree, Value};

/// `TriggerPatch`, which puts cells under a trigger (docs/re/movement.md, "The chests' cells").
const TRIGGER_PATCH: u16 = 50;
/// `CreateObj`.
const CREATE_OBJ: u16 = 8;
/// `SetTimer`.
const SET_TIMER: u16 = 56;
/// `CreateNPC`, `SetNPCState`, `SetBaseTrigger`, `TriggerQuest`, `CallFunktion`, `Text`,
/// `QuestBook`, `LoseQuest`, `IF`, `ELSE`, `SetButton`, `NOP`, `QuestKompassPos`,
/// `QuestKompassObj`, `ELSEIF`, `SetGroupState` and `InfoPlayer`.
const CREATE_NPC: u16 = 1;
const SET_NPC_STATE: u16 = 3;
const SET_BASE_TRIGGER: u16 = 4;
const SET_TRIGGER_STATE: u16 = 49;
const DEL_NPC: u16 = 55;
const TRIGGER_QUEST: u16 = 20;
const CALL_FUNCTION: u16 = 22;
const TEXT: u16 = 26;
const QUEST_BOOK: u16 = 53;
const LOSE_QUEST: u16 = 54;
const IF: u16 = 58;
const ELSE: u16 = 59;
const SET_BUTTON: u16 = 60;
const NOP: u16 = 62;
const QUEST_COMPASS_POS: u16 = 63;
const QUEST_COMPASS_OBJ: u16 = 64;
const ELSEIF: u16 = 66;
const SET_GROUP_STATE: u16 = 73;
/// `SetVarBit`.
const SET_VAR_BIT: u16 = 68;
/// `ReplaceSpawn`.
const REPLACE_SPAWN: u16 = 96;
const INFO_PLAYER: u16 = 132;
/// `FillChest`.
const FILL_CHEST: u16 = 78;
/// `PlaySound` and `PlayMusic`, which name their sound by their first string (`0x01`).
const PLAY_SOUND: u16 = 104;
const PLAY_MUSIC: u16 = 127;
/// `Wait`, which holds the queue of the creature its first `0x01` names, under the anim mode, for
/// `0x5F` seconds of the real clock, hundredths where negative (docs/re/netscript.md, "The other
/// kinds, the waits and the cinema").
const WAIT: u16 = 90;
/// `Popup`, which gives the hero the dialogue that its first string (`0x01`) names
/// (docs/re/netscript.md, "Other records").
const POPUP: u16 = 95;

/// The old potions and the new ones that the original's object maker makes of them, of the same
/// kind and size (`0x43FC40`, which `sdk_OBJ_CREATE_NPOS` at `0x5FB530` calls on the type of
/// every object it makes; docs/re/netscript.md, #1630): the bottle 3999 and the red, blue and
/// yellow bottles of `BOTTLE01`–`03.GRN`, small to large.
pub const OLD_POTIONS: [(i32, i32); 10] = [
    (3999, 5171),
    (5056, 5171),
    (5057, 5145),
    (5058, 5140),
    (5059, 5169),
    (5060, 5143),
    (5061, 5138),
    (5062, 5172),
    (5063, 5146),
    (5064, 5141),
];

/// Makes every old potion that `tree`'s records name as a type (`0x02`) of an object they make,
/// a `CreateObj`'s, a `CreateNPC`'s or a `FillChest`'s, the new one of [`OLD_POTIONS`], as the
/// original's object maker makes every object, so that no old potion reaches the game (#1634);
/// the number made.
pub fn renew_potions(tree: &mut Tree) -> usize {
    let mut made = 0;
    let scripts = [&mut tree.start, &mut tree.quest]
        .into_iter()
        .chain(tree.functions.iter_mut().map(|f| &mut f.records));
    for records in scripts {
        for record in records {
            if ![CREATE_OBJ, CREATE_NPC, FILL_CHEST].contains(&record.kind) {
                continue;
            }
            let Body::Operands(ops) = &mut record.body else {
                continue;
            };
            for o in ops.iter_mut().filter(|o| o.tag == 0x02) {
                if let Value::I32(old) = o.value
                    && let Some(&(_, new)) = OLD_POTIONS.iter().find(|(from, _)| *from == old)
                {
                    o.value = Value::I32(new);
                    made += 1;
                }
            }
        }
    }
    made
}

/// The sounds that the scripts name wrongly, and the names of the sounds they mean (#2652;
/// docs/decisions/sound.md, "Scripts' misnamed sounds named right"): the original finds a `PlaySound`'s or a `PlayMusic`'s
/// sound by its name, `SOUND_FX_` put before one that lacks it, compared without case with the
/// client's table (`0x85AA60`, `0x676170`), and these names match none of it, so that it never
/// plays their 127 sounds. Each right name is one sound's of `sound.ron`'s table, which no other
/// name of the scripts reaches; a wrong name that no sound would match is left out (the Gladiator's
/// lines of the locations 9 and 10, the Battle Mage's of 46, the Dwarf's and the Vampiress's of 55).
pub const SOUNDS: [(&str, &str); 127] = [
    // The locations' lines: the number without its leading zero.
    ("SFX_Loc1_SCdelf", "SOUND_FX_SFX_LOC01_SCDELF"),
    ("SFX_Loc1_SCdemon", "SOUND_FX_SFX_LOC01_SCDEMON"),
    ("SFX_Loc1_SCdwarf", "SOUND_FX_SFX_LOC01_SCDWARF"),
    ("SFX_Loc1_SCglad", "SOUND_FX_SFX_LOC01_SCGLAD"),
    ("SFX_Loc1_SCmage", "SOUND_FX_SFX_LOC01_SCMAGE"),
    ("SFX_Loc1_SCsera", "SOUND_FX_SFX_LOC01_SCSERA"),
    ("SFX_Loc1_SCvamp", "SOUND_FX_SFX_LOC01_SCVAMP"),
    ("SFX_Loc2_SCdelf", "SOUND_FX_SFX_LOC02_SCDELF"),
    ("SFX_Loc2_SCdemon", "SOUND_FX_SFX_LOC02_SCDEMON"),
    ("SFX_Loc2_SCdwarf", "SOUND_FX_SFX_LOC02_SCDWARF"),
    ("SFX_Loc2_SCglad", "SOUND_FX_SFX_LOC02_SCGLAD"),
    ("SFX_Loc2_SCmage", "SOUND_FX_SFX_LOC02_SCMAGE"),
    ("SFX_Loc2_SCsera", "SOUND_FX_SFX_LOC02_SCSERA"),
    ("SFX_Loc2_SCvamp", "SOUND_FX_SFX_LOC02_SCVAMP"),
    ("SFX_Loc3_SCdelf", "SOUND_FX_SFX_LOC03_SCDELF"),
    ("SFX_Loc3_SCdemon", "SOUND_FX_SFX_LOC03_SCDEMON"),
    ("SFX_Loc3_SCdwarf", "SOUND_FX_SFX_LOC03_SCDWARF"),
    ("SFX_Loc3_SCglad", "SOUND_FX_SFX_LOC03_SCGLAD"),
    ("SFX_Loc3_SCmage", "SOUND_FX_SFX_LOC03_SCMAGE"),
    ("SFX_Loc3_SCsera", "SOUND_FX_SFX_LOC03_SCSERA"),
    ("SFX_Loc3_SCvamp", "SOUND_FX_SFX_LOC03_SCVAMP"),
    ("SFX_Loc4_SCdelf", "SOUND_FX_SFX_LOC04_SCDELF"),
    ("SFX_Loc4_SCdemon", "SOUND_FX_SFX_LOC04_SCDEMON"),
    ("SFX_Loc4_SCdwarf", "SOUND_FX_SFX_LOC04_SCDWARF"),
    ("SFX_Loc4_SCglad", "SOUND_FX_SFX_LOC04_SCGLAD"),
    ("SFX_Loc4_SCmage", "SOUND_FX_SFX_LOC04_SCMAGE"),
    ("SFX_Loc4_SCsera", "SOUND_FX_SFX_LOC04_SCSERA"),
    ("SFX_Loc4_SCvamp", "SOUND_FX_SFX_LOC04_SCVAMP"),
    ("SFX_Loc5_SCdelf", "SOUND_FX_SFX_LOC05_SCDELF"),
    ("SFX_Loc5_SCdemon", "SOUND_FX_SFX_LOC05_SCDEMON"),
    ("SFX_Loc5_SCdwarf", "SOUND_FX_SFX_LOC05_SCDWARF"),
    ("SFX_Loc5_SCglad", "SOUND_FX_SFX_LOC05_SCGLAD"),
    ("SFX_Loc5_SCmage", "SOUND_FX_SFX_LOC05_SCMAGE"),
    ("SFX_Loc5_SCsera", "SOUND_FX_SFX_LOC05_SCSERA"),
    ("SFX_Loc5_SCvamp", "SOUND_FX_SFX_LOC05_SCVAMP"),
    ("SFX_Loc6_SCdelf", "SOUND_FX_SFX_LOC06_SCDELF"),
    ("SFX_Loc6_SCdemon", "SOUND_FX_SFX_LOC06_SCDEMON"),
    ("SFX_Loc6_SCdwarf", "SOUND_FX_SFX_LOC06_SCDWARF"),
    ("SFX_Loc6_SCglad", "SOUND_FX_SFX_LOC06_SCGLAD"),
    ("SFX_Loc6_SCmage", "SOUND_FX_SFX_LOC06_SCMAGE"),
    ("SFX_Loc6_SCsera", "SOUND_FX_SFX_LOC06_SCSERA"),
    ("SFX_Loc6_SCvamp", "SOUND_FX_SFX_LOC06_SCVAMP"),
    ("SFX_Loc7_SCdelf", "SOUND_FX_SFX_LOC07_SCDELF"),
    ("SFX_Loc7_SCdemon", "SOUND_FX_SFX_LOC07_SCDEMON"),
    ("SFX_Loc7_SCdwarf", "SOUND_FX_SFX_LOC07_SCDWARF"),
    ("SFX_Loc7_SCglad", "SOUND_FX_SFX_LOC07_SCGLAD"),
    ("SFX_Loc7_SCmage", "SOUND_FX_SFX_LOC07_SCMAGE"),
    ("SFX_Loc7_SCsera", "SOUND_FX_SFX_LOC07_SCSERA"),
    ("SFX_Loc7_SCvamp", "SOUND_FX_SFX_LOC07_SCVAMP"),
    ("SFX_Loc8_SCdelf", "SOUND_FX_SFX_LOC08_SCDELF"),
    ("SFX_Loc8_SCdemon", "SOUND_FX_SFX_LOC08_SCDEMON"),
    ("SFX_Loc8_SCdwarf", "SOUND_FX_SFX_LOC08_SCDWARF"),
    ("SFX_Loc8_SCglad", "SOUND_FX_SFX_LOC08_SCGLAD"),
    ("SFX_Loc8_SCmage", "SOUND_FX_SFX_LOC08_SCMAGE"),
    ("SFX_Loc8_SCsera", "SOUND_FX_SFX_LOC08_SCSERA"),
    ("SFX_Loc8_SCvamp", "SOUND_FX_SFX_LOC08_SCVAMP"),
    ("SFX_Loc9_SCdelf", "SOUND_FX_SFX_LOC09_SCDELF"),
    ("SFX_Loc9_SCdemon", "SOUND_FX_SFX_LOC09_SCDEMON"),
    ("SFX_Loc9_SCdwarf", "SOUND_FX_SFX_LOC09_SCDWARF"),
    ("SFX_Loc9_SCmage", "SOUND_FX_SFX_LOC09_SCMAGE"),
    ("SFX_Loc9_SCsera", "SOUND_FX_SFX_LOC09_SCSERA"),
    ("SFX_Loc9_SCvamp", "SOUND_FX_SFX_LOC09_SCVAMP"),
    // The Wood Elf's locations' lines: `SCelf` for the samples' `SCHELF`, the first nine without
    // the zero too.
    ("SFX_Loc10_SCelf", "SOUND_FX_SFX_LOC10_SCHELF"),
    ("SFX_Loc11_SCelf", "SOUND_FX_SFX_LOC11_SCHELF"),
    ("SFX_Loc12_SCelf", "SOUND_FX_SFX_LOC12_SCHELF"),
    ("SFX_Loc13_SCelf", "SOUND_FX_SFX_LOC13_SCHELF"),
    ("SFX_Loc14_SCelf", "SOUND_FX_SFX_LOC14_SCHELF"),
    ("SFX_Loc15_SCelf", "SOUND_FX_SFX_LOC15_SCHELF"),
    ("SFX_Loc16_SCelf", "SOUND_FX_SFX_LOC16_SCHELF"),
    ("SFX_Loc17_SCelf", "SOUND_FX_SFX_LOC17_SCHELF"),
    ("SFX_Loc18_SCelf", "SOUND_FX_SFX_LOC18_SCHELF"),
    ("SFX_Loc19_SCelf", "SOUND_FX_SFX_LOC19_SCHELF"),
    ("SFX_Loc1_SCelf", "SOUND_FX_SFX_LOC01_SCHELF"),
    ("SFX_Loc20_SCelf", "SOUND_FX_SFX_LOC20_SCHELF"),
    ("SFX_Loc21_SCelf", "SOUND_FX_SFX_LOC21_SCHELF"),
    ("SFX_Loc23_SCelf", "SOUND_FX_SFX_LOC23_SCHELF"),
    ("SFX_Loc24_SCelf", "SOUND_FX_SFX_LOC24_SCHELF"),
    ("SFX_Loc25_SCelf", "SOUND_FX_SFX_LOC25_SCHELF"),
    ("SFX_Loc26_SCelf", "SOUND_FX_SFX_LOC26_SCHELF"),
    ("SFX_Loc27_SCelf", "SOUND_FX_SFX_LOC27_SCHELF"),
    ("SFX_Loc28_SCelf", "SOUND_FX_SFX_LOC28_SCHELF"),
    ("SFX_Loc29_SCelf", "SOUND_FX_SFX_LOC29_SCHELF"),
    ("SFX_Loc2_SCelf", "SOUND_FX_SFX_LOC02_SCHELF"),
    ("SFX_Loc30_SCelf", "SOUND_FX_SFX_LOC30_SCHELF"),
    ("SFX_Loc31_SCelf", "SOUND_FX_SFX_LOC31_SCHELF"),
    ("SFX_Loc32_SCelf", "SOUND_FX_SFX_LOC32_SCHELF"),
    ("SFX_Loc33_SCelf", "SOUND_FX_SFX_LOC33_SCHELF"),
    ("SFX_Loc34_SCelf", "SOUND_FX_SFX_LOC34_SCHELF"),
    ("SFX_Loc35_SCelf", "SOUND_FX_SFX_LOC35_SCHELF"),
    ("SFX_Loc36_SCelf", "SOUND_FX_SFX_LOC36_SCHELF"),
    ("SFX_Loc37_SCelf", "SOUND_FX_SFX_LOC37_SCHELF"),
    ("SFX_Loc38_SCelf", "SOUND_FX_SFX_LOC38_SCHELF"),
    ("SFX_Loc39_SCelf", "SOUND_FX_SFX_LOC39_SCHELF"),
    ("SFX_Loc3_SCelf", "SOUND_FX_SFX_LOC03_SCHELF"),
    ("SFX_Loc40_SCelf", "SOUND_FX_SFX_LOC40_SCHELF"),
    ("SFX_Loc41_SCelf", "SOUND_FX_SFX_LOC41_SCHELF"),
    ("SFX_Loc42_SCelf", "SOUND_FX_SFX_LOC42_SCHELF"),
    ("SFX_Loc43_SCelf", "SOUND_FX_SFX_LOC43_SCHELF"),
    ("SFX_Loc44_SCelf", "SOUND_FX_SFX_LOC44_SCHELF"),
    ("SFX_Loc45_SCelf", "SOUND_FX_SFX_LOC45_SCHELF"),
    ("SFX_Loc46_SCelf", "SOUND_FX_SFX_LOC46_SCHELF"),
    ("SFX_Loc4_SCelf", "SOUND_FX_SFX_LOC04_SCHELF"),
    ("SFX_Loc55_SCelf", "SOUND_FX_SFX_LOC55_SCHELF"),
    ("SFX_Loc5_SCelf", "SOUND_FX_SFX_LOC05_SCHELF"),
    ("SFX_Loc64_SCelf", "SOUND_FX_SFX_LOC64_SCHELF"),
    ("SFX_Loc65_SCelf", "SOUND_FX_SFX_LOC65_SCHELF"),
    ("SFX_Loc66_SCelf", "SOUND_FX_SFX_LOC66_SCHELF"),
    ("SFX_Loc67_SCelf", "SOUND_FX_SFX_LOC67_SCHELF"),
    ("SFX_Loc6_SCelf", "SOUND_FX_SFX_LOC06_SCHELF"),
    ("SFX_Loc7_SCelf", "SOUND_FX_SFX_LOC07_SCHELF"),
    ("SFX_Loc8_SCelf", "SOUND_FX_SFX_LOC08_SCHELF"),
    ("SFX_Loc9_SCelf", "SOUND_FX_SFX_LOC09_SCHELF"),
    // The quests' voice-overs cut short.
    (
        "SOUND_FX_HQ_3_3_NPC_AUFTRAG1_QZIEL",
        "SOUND_FX_HQ_3_3_NPC_AUFTRAG1_QZIEL_QSTART",
    ),
    (
        "SOUND_FX_HQ_3_5_2_DELF_NPC_ZIEL_QOFF",
        "SOUND_FX_HQ_3_5_2_DELF_NPC_ZIEL_QOFFEN",
    ),
    (
        "SOUND_FX_HQ_3_5_2_DELF_NPC_ZIEL_QSIE",
        "SOUND_FX_HQ_3_5_2_DELF_NPC_ZIEL_QSIEG",
    ),
    (
        "SOUND_FX_HQ_3_5_2_GLAD_NPC_ZIEL_QOFF",
        "SOUND_FX_HQ_3_5_2_GLAD_NPC_ZIEL_QOFFEN",
    ),
    (
        "SOUND_FX_HQ_3_5_2_GLAD_NPC_ZIEL_QSIE",
        "SOUND_FX_HQ_3_5_2_GLAD_NPC_ZIEL_QSIEG",
    ),
    (
        "SOUND_FX_HQ_3_5_2_HELF_NPC_ZIEL_QOFF",
        "SOUND_FX_HQ_3_5_2_HELF_NPC_ZIEL_QOFFEN",
    ),
    (
        "SOUND_FX_HQ_3_5_2_HELF_NPC_ZIEL_QSIE",
        "SOUND_FX_HQ_3_5_2_HELF_NPC_ZIEL_QSIEG",
    ),
    (
        "SOUND_FX_HQ_3_5_2_MAGE_NPC_ZIEL_QOFF",
        "SOUND_FX_HQ_3_5_2_MAGE_NPC_ZIEL_QOFFEN",
    ),
    (
        "SOUND_FX_HQ_3_5_2_MAGE_NPC_ZIEL_QSIE",
        "SOUND_FX_HQ_3_5_2_MAGE_NPC_ZIEL_QSIEG",
    ),
    (
        "SOUND_FX_HQ_3_5_2_SERA_NPC_ZIEL_QOFF",
        "SOUND_FX_HQ_3_5_2_SERA_NPC_ZIEL_QOFFEN",
    ),
    (
        "SOUND_FX_HQ_3_5_2_SERA_NPC_ZIEL_QSIE",
        "SOUND_FX_HQ_3_5_2_SERA_NPC_ZIEL_QSIEG",
    ),
    (
        "SOUND_FX_HQ_3_5_2_VAMP_NPC_ZIEL_QOFF",
        "SOUND_FX_HQ_3_5_2_VAMP_NPC_ZIEL_QOFFEN",
    ),
    (
        "SOUND_FX_HQ_3_5_2_VAMP_NPC_ZIEL_QSIE",
        "SOUND_FX_HQ_3_5_2_VAMP_NPC_ZIEL_QSIEG",
    ),
    // The music cues without their underscores.
    ("MusicFightGiantSpider", "SOUND_FX_MUSIC_FIGHT_GIANTSPIDER"),
    (
        "SOUND_FX_MusicEnterKhoradnur",
        "SOUND_FX_MUSIC_ENTER_KHORADNUR",
    ),
];

/// The companions' keys that the announcements test with the hero (`IF`'s `0x40`): Baroness Vilya,
/// Wilbur, Shareefa, Prince Valor and Glubba.
const VILYA: &str = "res:18221";
const WILBUR: &str = "res:18103";
const SHAREEFA: &str = "res:18237";
const VALOR: &str = "res:18104";
const GLUBBA: &str = "res:18308";

/// The companions' location lines that the scripts name wrongly (#2684; docs/decisions/sound.md,
/// "Companions' location lines named right"): the announcements of the places (`*_audiomeldungen`), in the branch that tests a
/// companion with the hero, play `SFX_Loc<N>_SH`, which no sound matches, where the companion's
/// sample is `SFX_LOC<NN>_SH<COMPANION>`, so that the original never plays these 23. Each the wrong
/// name, the companion's key that the test before it names and the sound meant, each the same in
/// the 20 trees. One name lacks the location's number (`SFX_Loc_SH`, Glubba's 43 `sprich_2.13`)
/// and one places it after `_SH` (`SFX_Loc_SH3`, Vilya's 3 `sprich_3`), both given by the hero's
/// line that the same branch calls. Prince Valor's
/// `SFX_Loc36_SH` is left out, as no sample is his line of the location 36.
pub const COMPANION_SOUNDS: [CompanionLine; 23] = [
    line("SFX_Loc_SH3", VILYA, "SOUND_FX_SFX_LOC03_SHVILYA", 395),
    line("SFX_Loc4_SH", VILYA, "SOUND_FX_SFX_LOC04_SHVILYA", 403),
    line("SFX_Loc5_SH", VILYA, "SOUND_FX_SFX_LOC05_SHVILYA", 343),
    line("SFX_Loc6_SH", VILYA, "SOUND_FX_SFX_LOC06_SHVILYA", 481),
    line("SFX_Loc7_SH", VILYA, "SOUND_FX_SFX_LOC07_SHVILYA", 413),
    line("SFX_Loc8_SH", WILBUR, "SOUND_FX_SFX_LOC08_SHWILBUR", 489),
    line("SFX_Loc9_SH", WILBUR, "SOUND_FX_SFX_LOC09_SHWILBUR", 225),
    line("SFX_Loc10_SH", WILBUR, "SOUND_FX_SFX_LOC10_SHWILBUR", 382),
    line("SFX_Loc11_SH", WILBUR, "SOUND_FX_SFX_LOC11_SHWILBUR", 71),
    line("SFX_Loc12_SH", WILBUR, "SOUND_FX_SFX_LOC12_SHWILBUR", 176),
    line("SFX_Loc13_SH", WILBUR, "SOUND_FX_SFX_LOC13_SHWILBUR", 523),
    line("SFX_Loc15_SH", WILBUR, "SOUND_FX_SFX_LOC15_SHWILBUR", 322),
    line(
        "SFX_Loc16_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC16_SHSHAREEFA",
        638,
    ),
    line(
        "SFX_Loc17_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC17_SHSHAREEFA",
        468,
    ),
    line(
        "SFX_Loc18_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC18_SHSHAREEFA",
        596,
    ),
    line(
        "SFX_Loc19_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC19_SHSHAREEFA",
        309,
    ),
    line(
        "SFX_Loc21_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC21_SHSHAREEFA",
        215,
    ),
    line(
        "SFX_Loc23_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC23_SHSHAREEFA",
        505,
    ),
    line(
        "SFX_Loc24_SH",
        SHAREEFA,
        "SOUND_FX_SFX_LOC24_SHSHAREEFA",
        557,
    ),
    line("SFX_Loc35_SH", VALOR, "SOUND_FX_SFX_LOC35_SHVALOR", 196),
    line("SFX_Loc_SH", GLUBBA, "SOUND_FX_SFX_LOC43_SHGLUBBA", 136),
    line("SFX_Loc46_SH", VILYA, "SOUND_FX_SFX_LOC46_SHVILYA", 301),
    line("SFX_Loc67_SH", VILYA, "SOUND_FX_SFX_LOC67_SHVILYA", 460),
];

/// A companion's location line of [`COMPANION_SOUNDS`].
#[derive(Debug, Clone, Copy)]
pub struct CompanionLine {
    /// The name that its `PlaySound` writes.
    pub wrong: &'static str,
    /// The companion's key that the test before it names (`0x40`).
    pub companion: &'static str,
    /// The sound meant.
    pub right: &'static str,
    /// The sample's length in hundredths of a second, rounded up: its MPEG-1 Layer III frames in
    /// `sound.pak`, of 1,152 samples each at 44.1 kHz.
    pub hundredths: i32,
}

const fn line(
    wrong: &'static str,
    companion: &'static str,
    right: &'static str,
    hundredths: i32,
) -> CompanionLine {
    CompanionLine {
        wrong,
        companion,
        right,
        hundredths,
    }
}

/// Makes every `PlaySound` and `PlayMusic` of `tree` that names a sound of [`SOUNDS`] wrongly, and
/// every `PlaySound` of a companion's location line of [`COMPANION_SOUNDS`] after a test of that
/// companion, name the sound it means, its case aside, so that the game plays it; the number
/// renamed.
pub fn rename_sounds(tree: &mut Tree) -> usize {
    let mut renamed = 0;
    let scripts = [&mut tree.start, &mut tree.quest]
        .into_iter()
        .chain(tree.functions.iter_mut().map(|f| &mut f.records));
    for records in scripts {
        // The companion that the last test names, if any.
        let mut tested = None;
        for record in records {
            let kind = record.kind;
            if [IF, ELSEIF, ELSE].contains(&kind) {
                tested = operands(record)
                    .iter()
                    .find_map(|o| match (o.tag, &o.value) {
                        (0x40, Value::Str(key)) => Some(key.clone()),
                        _ => None,
                    });
                continue;
            }
            if ![PLAY_SOUND, PLAY_MUSIC].contains(&kind) {
                continue;
            }
            let Body::Operands(ops) = &mut record.body else {
                continue;
            };
            let Some(Value::Str(name)) =
                ops.iter_mut().find(|o| o.tag == 0x01).map(|o| &mut o.value)
            else {
                continue;
            };
            let named = SOUNDS
                .iter()
                .find(|(wrong, _)| wrong.eq_ignore_ascii_case(name))
                .map(|&(_, right)| right);
            let companions = COMPANION_SOUNDS
                .iter()
                .find(|line| {
                    kind == PLAY_SOUND
                        && line.wrong.eq_ignore_ascii_case(name)
                        && tested.as_deref() == Some(line.companion)
                })
                .map(|line| line.right);
            if let Some(right) = named.or(companions) {
                *name = right.to_owned();
                renamed += 1;
            }
        }
    }
    renamed
}

/// Puts a `Wait` of its line's length in the companion's queue after every companion's location
/// line of [`COMPANION_SOUNDS`] that [`rename_sounds`] named right, before the `CallFunktion` of
/// the hero's line that its branch queues there (#2688): the queue's step would run the call at
/// the creature's next tick, waiting for nothing (`0x59CE5B`), and the hero's line, the line by
/// name, would stop the companion's as it starts (`0x693FE0`); the number put.
pub fn companion_waits(tree: &mut Tree) -> usize {
    let mut put = 0;
    let scripts = [&mut tree.start, &mut tree.quest]
        .into_iter()
        .chain(tree.functions.iter_mut().map(|f| &mut f.records));
    for records in scripts {
        let mut i = 0;
        while i + 1 < records.len() {
            let played = (records[i].kind == PLAY_SOUND)
                .then(|| {
                    COMPANION_SOUNDS
                        .iter()
                        .find(|line| has(&records[i], 0x01, &text(line.right)))
                })
                .flatten();
            let called = played.filter(|line| {
                records[i + 1].kind == CALL_FUNCTION
                    && matches!(
                        operands(&records[i + 1]),
                        [_, companion] if companion.value == text(line.companion)
                    )
            });
            if let Some(line) = called {
                let wait = new(
                    WAIT,
                    vec![
                        op(0x01, text(line.companion)),
                        op(0x5F, Value::I32(-line.hundredths)),
                    ],
                );
                records.insert(i + 1, wait);
                put += 1;
            }
            i += 1;
        }
    }
    put
}

/// A start script's `TriggerPatch` whose last cell (`0x2A`) runs past its record's end, so that the
/// client reads it from whatever follows the record (docs/re/netscript.md, "Truncated operands"),
/// given the cell (`0x04`) of the `CreateObj` after it: the cell of the object that it closes, as
/// the patch before every other object of its kind names.
#[derive(Debug, Clone, Copy)]
pub struct Cell {
    /// What the cell is, for the summary and the warnings.
    pub what: &'static str,
    /// The trees whose start scripts hold the record.
    pub trees: &'static [&'static str],
    /// The trigger that the patch names (`0x01`).
    pub trigger: &'static str,
    /// The name (`0x29`) of the object after it.
    pub object: &'static str,
}

/// The repairs that `netscript` makes.
pub const CELLS: [Cell; 1] = [CHEST];

/// A chest of the Underworld's and the multiplayer's start scripts, the one of their 22 chests of
/// its object (1339) whose patch names no cell; each of the other 21 has one patch, on its own
/// cell. Its cell is closed to every creature, as the other chests' are.
const CHEST: Cell = Cell {
    what: "a chest's cell",
    trees: &[
        "bin/Addon/NetScript",
        "bin/Addon/NetScriptCamp",
        "bin/Addon/TYPE_NPC_DAEMONIN",
        "bin/Addon/TYPE_NPC_DARKELVE",
        "bin/Addon/TYPE_NPC_ELVE",
        "bin/Addon/TYPE_NPC_GLADIATOR",
        "bin/Addon/TYPE_NPC_MAGICIAN",
        "bin/Addon/TYPE_NPC_SERAPHIM",
        "bin/Addon/TYPE_NPC_VAMPIRELADY",
        "bin/Addon/TYPE_NPC_ZWERG",
        "bin/NetScript",
    ],
    trigger: "chestTrigger",
    object: "chest_Pilzwald_14",
};

/// What [`apply`] did to a tree's start script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// No repair names the tree.
    None,
    /// Repaired: the number of cells given.
    Repaired(usize),
    /// A tree that a repair names whose start script lacks its record: left as it is.
    Mismatch(String),
}

/// Applies the repairs of `cells` that name the tree `source` to its start script `start`.
pub fn apply(cells: &[Cell], source: &str, start: &mut [Record]) -> Outcome {
    let mut repaired = 0;
    let mut named = false;
    for cell in cells.iter().filter(|c| c.trees.contains(&source)) {
        named = true;
        let found = (1..start.len()).find_map(|i| {
            let at = object_cell(&start[i], cell.object)?;
            truncated_patch(&start[i - 1], cell.trigger).then_some((i - 1, at))
        });
        let Some((i, at)) = found else {
            return Outcome::Mismatch(format!(
                "{source}'s start script has no patch of {} with a truncated cell before {}, \
                 which its repair gives {}; left as it is",
                cell.trigger, cell.object, cell.what
            ));
        };
        if let Body::Operands(ops) = &mut start[i].body
            && let Some(last) = ops.last_mut()
        {
            last.value = Value::I32x3(at);
            repaired += 1;
        }
    }
    if named {
        Outcome::Repaired(repaired)
    } else {
        Outcome::None
    }
}

/// Whether `record` is a `TriggerPatch` of `trigger` whose last operand is a truncated cell.
fn truncated_patch(record: &Record, trigger: &str) -> bool {
    let Body::Operands(ops) = &record.body else {
        return false;
    };
    record.kind == TRIGGER_PATCH
        && ops
            .first()
            .is_some_and(|o| o.tag == 0x01 && matches!(&o.value, Value::Str(s) if s == trigger))
        && ops
            .last()
            .is_some_and(|o| o.tag == 0x2A && o.value == Value::Truncated)
}

/// The cell of `record` if it is a `CreateObj` of the object `name`.
fn object_cell(record: &Record, name: &str) -> Option<[i32; 3]> {
    let Body::Operands(ops) = &record.body else {
        return None;
    };
    if record.kind != CREATE_OBJ
        || !ops
            .iter()
            .any(|o| o.tag == 0x29 && matches!(&o.value, Value::Str(s) if s == name))
    {
        return None;
    }
    ops.iter().find_map(|o| match (o.tag, &o.value) {
        (0x04, Value::I32x3(at)) => Some(*at),
        _ => None,
    })
}

/// A repair of the functions of one name, in every tree that holds them: `edit` changes a copy of
/// a function's records and answers what it did not find where they are not what it expects.
#[derive(Debug, Clone, Copy)]
pub struct Edit {
    /// What the repair mends, with its issue, for the summary and the warnings.
    pub what: &'static str,
    /// The functions' name.
    pub function: &'static str,
    pub edit: fn(&mut Vec<Record>) -> Result<(), String>,
}

/// A repair of the records that name a function no tree defines (`from`) where the one meant
/// (`to`) is defined: in a tree whose records name `from` and that defines `to` and not `from`,
/// every string operand `from` of its scripts and functions becomes `to`.
#[derive(Debug, Clone, Copy)]
pub struct Rename {
    /// What the repair mends, with its issue, for the summary and the warnings.
    pub what: &'static str,
    pub from: &'static str,
    pub to: &'static str,
}

/// A function that a repair adds, with `records`, to every tree that holds the function `beside`
/// and lacks one of its name, with `beside`'s quest and region.
#[derive(Debug, Clone, Copy)]
pub struct Addition {
    /// What the repair mends, with its issue, for the summary and the warnings.
    pub what: &'static str,
    pub name: &'static str,
    pub beside: &'static str,
    pub records: fn() -> Vec<Record>,
}

/// The repairs of functions that `netscript` makes.
pub const EDITS: [Edit; 31] = [
    Edit {
        what: "quest 10260's item named (#957)",
        function: "fillchest_chestQJ_03",
        edit: |records| riddle_item(records),
    },
    Edit {
        what: "quest 1202's four days (#931)",
        function: "QIS_OnEnter1202",
        edit: |records| timer(records, "zeit1202", 4_320, 5_760),
    },
    Edit {
        what: "quest 1803's three days (#932)",
        function: "QIS_OnEnter1803",
        edit: |records| timer(records, "zeitum1803", 10_080, 4_320),
    },
    Edit {
        what: "quest 602's knight's id (#949)",
        function: "ok1_602",
        edit: |records| knight(records, 5),
    },
    Edit {
        what: "quest 602's knight's id, removed (#949)",
        function: "ritterweg_602",
        edit: |records| knight(records, 1),
    },
    Edit {
        what: "quest 2203's win entering it (#936)",
        function: "tot2203",
        edit: pure_water,
    },
    Edit {
        what: "quest 1303's goods after the failure (#937)",
        function: "zeit1303",
        edit: goods_late,
    },
    Edit {
        what: "quest 7619's follower after the win (#938)",
        function: "od_7619",
        edit: |records| follower_won(records),
    },
    Edit {
        what: "quest 5005's loss on its last leg (#939)",
        function: "losepe",
        edit: pony_lost,
    },
    Edit {
        what: "quest 10255's restart (#940)",
        function: "btn_accept_10255_REstart",
        edit: spiders_again,
    },
    Edit {
        what: "quest 1401's day (#941)",
        function: "zeit1401",
        edit: snow_day,
    },
    Edit {
        what: "quest 1001's start (#942)",
        function: "QIS_OnEnter1001",
        edit: |records| pigface(records),
    },
    Edit {
        what: "quest 670's Glubba dying (#950)",
        function: "lose670",
        edit: glubba_dies,
    },
    Edit {
        what: "quest 670's loss (#950)",
        function: "QIS_OnLose670",
        edit: |records| glubba_lost(records),
    },
    Edit {
        what: "quest 9009's win before 2203's barrel (#935)",
        function: "Dialog:rg22_goodie1_ziel",
        edit: whisky,
    },
    Edit {
        what: "quests 301 and 302 lost at 55's start (#946)",
        function: "Init55",
        edit: chapter_two,
    },
    Edit {
        what: "quest 501 lost at 55's end (#947)",
        function: "NimmtDaemonenhorn",
        edit: horn,
    },
    Edit {
        what: "quest 1702's target hostile again (#948)",
        function: "ScriptAnimShareef",
        edit: baron,
    },
    Edit {
        what: "quest 2002's monsters once it is entered (#953)",
        function: "OMO-1tpraus20.2c",
        edit: |records| arena(records),
    },
    Edit {
        what: "quest 61's compass in the 5.7 dungeon (#958)",
        function: "OMO-1tpreinHQ_5.7.4",
        edit: dungeon_way,
    },
    Edit {
        what: "quest 61's compass after the four elements (#958)",
        function: "NimmtElementLuft_2",
        edit: air_last,
    },
    Edit {
        what: "Jacquaire made at 9006's end (#959)",
        function: "rg6_goodie1_start2",
        edit: jacquaire_made,
    },
    Edit {
        what: "Jacquaire not made by the box (#959)",
        function: "OMO9006rg6_goodie1_waldrand",
        edit: jacquaire_not_again,
    },
    Edit {
        what: "quest 2203's count its own (#943)",
        function: "Dialog:ziel2303",
        edit: count_apart,
    },
    Edit {
        what: "quest 501's ghosts in a group of their own (#951)",
        function: "QIS_OnEnter501",
        edit: |records| ghosts_apart(records),
    },
    Edit {
        what: "area 2's fills turned back by quest 72 (#1068)",
        function: "BadToGood",
        edit: area_two_back,
    },
    Edit {
        what: "quest 50's undead of area 8 hostile (#1068)",
        function: "Dialog:DlgHologram50",
        edit: |records| sided(records, [35, 48], "8"),
    },
    Edit {
        what: "quest 61's skeleton warriors of area 9 hostile (#1068)",
        function: "ElementAbfrage",
        edit: |records| sided(records, [257, 32], "9"),
    },
    Edit {
        what: "the desert bridge's hero's line with Vilya (#2684)",
        function: "OMO-1Wüstenbrücke_audiomeldungen",
        edit: |records| desert_bridge(records),
    },
    Edit {
        what: "the Mage's test's field gone at the troll's release (#3867)",
        function: "OMO1prüfung_beginnen",
        edit: test_field_gone,
    },
    Edit {
        what: "the underworld's statues of the power-up 1 (#5824)",
        function: "PowerupUW1",
        edit: |records| underworld_statue(records),
    },
];

/// The functions that `netscript` adds.
pub const ADDITIONS: [Addition; 2] = [
    Addition {
        what: "quest 7619's follower's death after the win (#938)",
        name: FOLLOWER_WON,
        beside: "od_7619",
        records: Vec::new,
    },
    Addition {
        what: "quest 501's loss (#947)",
        name: NOBLES_LOST,
        beside: "QIS_OnEnter501",
        records: nobles_lost,
    },
];

/// The repairs of names that `netscript` makes (docs/decisions/netscript.md, "Misspelt function
/// names and a swapped id").
pub const RENAMES: [Rename; 3] = [
    Rename {
        what: "quest 1401's soldier's death function (#944)",
        from: "attack1401",
        to: "attacke1401",
    },
    Rename {
        what: "quest 1402's smugglers' function (#944)",
        from: "schmugler1402",
        to: "schmuggler1402",
    },
    Rename {
        what: "quest 5003's seeker's decline (#955)",
        from: "ablehnen5000",
        to: "ablehnen5003",
    },
];

/// The repairs of a tree's functions that were made, and the warnings of those that were not.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// What each repair made mends ([`Edit::what`], [`Rename::what`], [`Addition::what`]), once
    /// a tree.
    pub made: Vec<&'static str>,
    pub warnings: Vec<String>,
}

/// Applies the repairs `edits`, `renames` and `additions` to the tree `source`.
pub fn repair(
    edits: &[Edit],
    renames: &[Rename],
    additions: &[Addition],
    source: &str,
    tree: &mut Tree,
) -> Report {
    let mut report = Report::default();
    for edit in edits {
        let mut made = false;
        for function in tree
            .functions
            .iter_mut()
            .filter(|f| f.name == edit.function)
        {
            let mut records = function.records.clone();
            match (edit.edit)(&mut records) {
                Ok(()) => {
                    function.records = records;
                    made = true;
                }
                Err(missing) => report.warnings.push(format!(
                    "{source}'s function {} lacks {missing}, which the repair of {} needs; \
                     left as it is",
                    edit.function, edit.what
                )),
            }
        }
        if made {
            report.made.push(edit.what);
        }
    }
    for rename in renames {
        let defined = |name: &str| tree.functions.iter().any(|f| f.name == name);
        let named = scripts(tree)
            .flatten()
            .any(|r| names(r, rename.from).next().is_some());
        if !named {
            continue;
        }
        if !defined(rename.to) || defined(rename.from) {
            report.warnings.push(format!(
                "{source} names {} but defines {}, which the repair of {} needs; left as it is",
                rename.from,
                if defined(rename.from) {
                    format!("{} itself", rename.from)
                } else {
                    format!("no {}", rename.to)
                },
                rename.what
            ));
            continue;
        }
        let Tree {
            start,
            quest,
            functions,
            ..
        } = tree;
        for records in [start, quest]
            .into_iter()
            .chain(functions.iter_mut().map(|f| &mut f.records))
        {
            rename_in(records, rename.from, rename.to);
        }
        report.made.push(rename.what);
    }
    for addition in additions {
        let Some(beside) = tree.functions.iter().find(|f| f.name == addition.beside) else {
            continue;
        };
        if tree.functions.iter().any(|f| f.name == addition.name) {
            report.warnings.push(format!(
                "{source} defines {} already, which the repair of {} adds; left as it is",
                addition.name, addition.what
            ));
            continue;
        }
        let function = Function {
            name: addition.name.to_owned(),
            quest: beside.quest,
            region: beside.region,
            records: (addition.records)(),
        };
        tree.functions.push(function);
        report.made.push(addition.what);
    }
    report
}

/// A tree's start script, its quests' flags and its functions' records.
fn scripts(tree: &Tree) -> impl Iterator<Item = &Vec<Record>> {
    [&tree.start, &tree.quest]
        .into_iter()
        .chain(tree.functions.iter().map(|f: &Function| &f.records))
}

/// The operands of `record`.
fn operands(record: &Record) -> &[Operand] {
    match &record.body {
        Body::Operands(ops) => ops,
        _ => &[],
    }
}

/// The string operands of `record` that are `name`.
fn names<'a>(record: &'a Record, name: &'a str) -> impl Iterator<Item = &'a Operand> {
    operands(record)
        .iter()
        .filter(move |o| matches!(&o.value, Value::Str(s) if s == name))
}

/// Makes every string operand `from` of `records` `to`; the number made.
fn rename_in(records: &mut [Record], from: &str, to: &str) -> usize {
    let mut made = 0;
    for record in records {
        if let Body::Operands(ops) = &mut record.body {
            for o in ops {
                if matches!(&o.value, Value::Str(s) if s == from) {
                    o.value = Value::Str(to.to_owned());
                    made += 1;
                }
            }
        }
    }
    made
}

/// Whether `record` has the operand of `tag` and `value`.
fn has(record: &Record, tag: u8, value: &Value) -> bool {
    operands(record)
        .iter()
        .any(|o| o.tag == tag && o.value == *value)
}

fn text(s: &str) -> Value {
    Value::Str(s.to_owned())
}

/// The `IF` operand of the bit `n` of the variable `variable`.
fn bit(n: i32, variable: &str) -> Value {
    Value::NumStr {
        number: n,
        text: variable.to_owned(),
        expression: None,
    }
}

fn op(tag: u8, value: Value) -> Operand {
    Operand { tag, value }
}

fn new(kind: u16, operands: Vec<Operand>) -> Record {
    Record {
        kind,
        body: Body::Operands(operands),
    }
}

/// The `QuestBook` record of a line `line` in the quest `quest`'s log.
fn log_line(quest: i32, line: &str) -> Record {
    new(
        QUEST_BOOK,
        vec![
            op(0x0B, Value::I32(quest)),
            op(0x0B, Value::I32(1)),
            op(0x01, text(line)),
        ],
    )
}

/// The index of the one `QuestBook` of `records` that writes `line`.
fn the_line(records: &[Record], line: &str) -> Result<usize, String> {
    the(records, &format!("QuestBook of {line}"), QUEST_BOOK, |r| {
        has(r, 0x01, &text(line))
    })
}

/// The index of the one record of `records` of `kind` that `test` takes; `what` names it.
fn the(
    records: &[Record],
    what: &str,
    kind: u16,
    test: impl Fn(&Record) -> bool,
) -> Result<usize, String> {
    let mut found = (0..records.len()).filter(|&i| records[i].kind == kind && test(&records[i]));
    match (found.next(), found.next()) {
        (Some(i), None) => Ok(i),
        _ => Err(format!("one {what}")),
    }
}

/// 10260's right vase gives the item 4609 without a name, so the hero's list of main quest items
/// gets its entry of the key 0, which refuses every later quest item (`0x5D8280`): the record
/// names it `res:4609`, as 402 and 601 name theirs (docs/decisions/netscript.md, "Quest 10260's
/// vase item named").
fn riddle_item(records: &mut [Record]) -> Result<(), String> {
    let i = the(records, "CreateObj of the item 4609", CREATE_OBJ, |r| {
        has(r, 0x02, &Value::I32(4609))
            && has(r, 0x61, &Value::Marker)
            && !operands(r).iter().any(|o| o.tag == 0x01)
    })?;
    if let Body::Operands(ops) = &mut records[i].body {
        ops.insert(
            0,
            Operand {
                tag: 0x01,
                value: text("res:4609"),
            },
        );
    }
    Ok(())
}

/// The `SetTimer` of the function `function` for `from` minutes runs for `to`
/// (docs/decisions/netscript.md, "Quests 1202 and 1803 timed as stated").
fn timer(records: &mut [Record], function: &str, from: i32, to: i32) -> Result<(), String> {
    let i = the(
        records,
        &format!("SetTimer of {function} for {from} minutes"),
        SET_TIMER,
        |r| has(r, 0x01, &text(function)) && has(r, 0x38, &Value::I32(from)),
    )?;
    if let Body::Operands(ops) = &mut records[i].body {
        for o in ops.iter_mut().filter(|o| o.tag == 0x38) {
            o.value = Value::I32(to);
        }
    }
    Ok(())
}

/// 2203's six objects count whatever the quest's state, and `tot2203`'s first branch offers the
/// win with the quest never entered: the branch enters it first (docs/decisions/netscript.md,
/// "Quests 2203, 7619 and 5005 end once").
fn pure_water(records: &mut Vec<Record>) -> Result<(), String> {
    if the(records, "IF of bit 3 of 2203a", IF, |r| {
        has(r, 0x49, &bit(3, "2203a"))
    })? != 0
    {
        return Err("its IF of bit 3 of 2203a first".to_owned());
    }
    records.insert(1, new(TRIGGER_QUEST, vec![op(0x0B, Value::I32(2203))]));
    Ok(())
}

/// 1303's timer writes the failure, then the generic completion line, and its target's dialogue,
/// which tests nothing, still takes the goods: the completion line goes, and the target's
/// dialogue is taken away, as `Dialog:ziel1303` takes it at the delivery
/// (docs/decisions/netscript.md, "Five quests' log records mended").
fn goods_late(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the_line(records, "res:NQ_Log_Qend")?;
    records.remove(i);
    records.push(new(
        SET_NPC_STATE,
        vec![
            op(0x01, text("res:17177")),
            op(0x0A, Value::U16(0)),
            op(0x6B, Value::U16(0)),
            op(0x0E, Value::Marker),
        ],
    ));
    Ok(())
}

/// The function with no records that 7619's follower dies with once the quest is won.
const FOLLOWER_WON: &str = "od_threepwood_7619_sieg";

/// 7619's follower keeps the death function that loses the quest after the win: as the group's
/// death gives him his last dialogue, it gives him [`FOLLOWER_WON`] to die with.
fn follower_won(records: &mut [Record]) -> Result<(), String> {
    let i = the(
        records,
        "SetNPCState of the follower's last dialogue",
        SET_NPC_STATE,
        |r| {
            has(r, 0x01, &text("res:19545"))
                && has(r, 0x09, &text("dlg_threepwood_7619_c"))
                && !operands(r).iter().any(|o| o.tag == 0x05)
        },
    )?;
    if let Body::Operands(ops) = &mut records[i].body {
        ops.push(op(0x05, text(FOLLOWER_WON)));
    }
    Ok(())
}

/// 5005's loss on its last leg leaves the mage the dialogue of the win: he gets his own back
/// before the quest is lost, as `exitpe` gives it.
fn pony_lost(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(records, "LoseQuest", LOSE_QUEST, |_| true)?;
    records.insert(
        i,
        new(
            SET_NPC_STATE,
            vec![
                op(0x01, text("res:17277")),
                op(0x09, text("NPC_Dialog_Magician")),
            ],
        ),
    );
    Ok(())
}

/// 10255's restart writes no line, so its log ends on the failure's: it writes the task again.
fn spiders_again(records: &mut Vec<Record>) -> Result<(), String> {
    if records.iter().any(|r| r.kind == QUEST_BOOK) {
        return Err("a body without a QuestBook".to_owned());
    }
    records.push(log_line(10255, "res:DQ_10255_LOG_HEADER"));
    Ok(())
}

/// 1401's one-day timer writes the generic completion line alone, while the quest stays open: the
/// line goes, and the timer runs nothing.
fn snow_day(records: &mut Vec<Record>) -> Result<(), String> {
    the_line(records, "res:NQ_Log_Qend")?;
    if records.len() != 1 {
        return Err("a body of that line alone".to_owned());
    }
    records.clear();
    Ok(())
}

/// 1001's start writes the line of the kill in its `THEN`, the usual way while the target lives:
/// the line takes the place of the `ELSE`'s `NOP`, the branch where the target's item was taken
/// first, and the `NOP` its place.
fn pigface(records: &mut [Record]) -> Result<(), String> {
    let i = the(records, "IF of bit 20 of 1001 clear", IF, |r| {
        has(r, 0x4A, &bit(20, "1001"))
    })?;
    let kinds: Option<Vec<u16>> = records
        .get(i + 1..i + 5)
        .map(|after| after.iter().map(|r| r.kind).collect());
    if kinds.as_deref() != Some(&[QUEST_BOOK, QUEST_COMPASS_OBJ, ELSE, NOP]) {
        return Err("a QuestBook, a QuestKompassObj, an ELSE and a NOP after its IF".to_owned());
    }
    records.swap(i + 1, i + 4);
    Ok(())
}

/// Glubba's death function is empty, so his death leaves 670 open with no way to finish it: it
/// loses its quest, as `tot301` loses 301.
fn glubba_dies(records: &mut Vec<Record>) -> Result<(), String> {
    if !records.is_empty() {
        return Err("an empty body".to_owned());
    }
    records.push(new(LOSE_QUEST, Vec::new()));
    Ok(())
}

/// 670's loss writes the generic completion line: it writes the failure line, as 301's death does.
fn glubba_lost(records: &mut [Record]) -> Result<(), String> {
    let i = the_line(records, "Res:NQ_Log_Qend")?;
    rename_in(&mut records[i..=i], "Res:NQ_Log_Qend", "Res:NQ_Log_QFAIL");
    Ok(())
}

/// The underworld's statues of the power-up 1 (`PowerupUW1`) set the underworld's
/// `statue_powerupUW` but open the surface's dialogue `Powerup_Statue`, whose button reads the
/// surface's `statue_powerup`, so that they gave the last surface statue's power-up, or none.
/// Their `Popup` names the underworld's `Powerup_StatueUW`, as those of `PowerupUW2` to
/// `PowerupUW5` do (docs/decisions/netscript.md, "Underworld's statues of power-up 1 open their own dialogue").
fn underworld_statue(records: &mut [Record]) -> Result<(), String> {
    let i = the(records, "Popup of Powerup_Statue", POPUP, |r| {
        has(r, 0x01, &text("Powerup_Statue"))
    })?;
    if let Body::Operands(ops) = &mut records[i].body {
        for o in ops.iter_mut().filter(|o| o.tag == 0x01) {
            o.value = text("Powerup_StatueUW");
        }
    }
    Ok(())
}

/// Quest 1's release of the Mage's test (`OMO1prüfung_beginnen`) opens the cage of closed cells
/// about the troll and wakes it, but leaves its bubble prison `buble2`, the cage's look, which
/// only the troll's death deletes (`tot10`): its field stood empty beside the fight
/// (docs/re/netscript.md, "The Mage's test in the stone circle (quests 1 and 10)";
/// docs/decisions/netscript.md, "Mage's test's field gone at the troll's release"). The
/// release deletes it as it opens the cage, at the trigger's opening.
fn test_field_gone(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(
        records,
        "SetTriggerState of trigger2_10",
        SET_TRIGGER_STATE,
        |r| has(r, 0x01, &text("trigger2_10")),
    )?;
    records.insert(i + 1, new(DEL_NPC, vec![op(0x01, text("buble2"))]));
    Ok(())
}

/// 9009's target first tests whether the hero carries the barrel 17713, 2203's reward, and offers
/// to buy it, so that 9009's win (bit 25 of `goodies`) is never reached while the hero carries it:
/// the dialogue tests the win first (bit 25 set, bit 26 clear), with the win's line and button
/// (docs/decisions/netscript.md, "Crossing quests left able to end").
fn whisky(records: &mut Vec<Record>) -> Result<(), String> {
    let barrel = records
        .first()
        .is_some_and(|r| r.kind == IF && operands(r).iter().any(|o| o.tag == 0x3A));
    if !barrel {
        return Err("an IF of the barrel (0x3A) first".to_owned());
    }
    let win = the(records, "ELSEIF of bit 25 of goodies", ELSEIF, |r| {
        has(r, 0x49, &bit(25, "goodies"))
    })?;
    let (Some(line), Some(button)) = (records.get(win + 1), records.get(win + 2)) else {
        return Err("the win's Text and SetButton".to_owned());
    };
    if line.kind != TEXT || button.kind != SET_BUTTON {
        return Err("the win's Text and SetButton".to_owned());
    }
    let (line, button) = (line.clone(), button.clone());
    records[0].kind = ELSEIF;
    let test = new(
        IF,
        vec![op(0x49, bit(25, "goodies")), op(0x4A, bit(26, "goodies"))],
    );
    records.splice(0..0, [test, line, button]);
    Ok(())
}

/// The `LoseQuest` of the quest `quest`, which does nothing to a quest not entered or finished
/// (it needs the flag 4 and not 2, `0x46CBE0`).
fn lose(quest: i32) -> Record {
    new(LOSE_QUEST, vec![op(0x0B, Value::I32(quest))])
}

/// The index of the one `SetGroupState` of `records` of the group `group`.
fn group_state(records: &[Record], group: i32) -> Result<usize, String> {
    the(
        records,
        &format!("SetGroupState of the group {group}"),
        SET_GROUP_STATE,
        |r| has(r, 0x11, &Value::I32(group)),
    )
}

/// 55's start removes the people of 301 and 302, who hold their wins, testing neither: it loses
/// the two quests first.
fn chapter_two(records: &mut Vec<Record>) -> Result<(), String> {
    let i = group_state(records, 3012)?;
    records.splice(i..i, [lose(301), lose(302)]);
    Ok(())
}

/// The loss of quest 501, which has none: the failure's notice and line, as 301's loss and death
/// write them.
const NOBLES_LOST: &str = "QIS_OnLose501";

fn nobles_lost() -> Vec<Record> {
    vec![
        new(
            INFO_PLAYER,
            vec![op(0x0B, Value::I32(1)), op(0x01, text("res:17656"))],
        ),
        log_line(501, "Res:NQ_Log_QFAIL"),
    ]
}

/// 55's end removes the group 501, the nobles through whom both of 501's wins go, testing nothing
/// of it: it loses 501 first, whose loss [`NOBLES_LOST`] writes in its log.
fn horn(records: &mut Vec<Record>) -> Result<(), String> {
    let i = group_state(records, 501)?;
    records.insert(i, lose(501));
    Ok(())
}

/// 72's `BadToGood` makes the creatures 296 of area 31 the peaceful 297 (`RegionChange`), 1702's
/// target 17215 among them, whose death 1702's win needs: after it, the target takes back the
/// hostile side (`0x08`), the mode word (`0x12`) and the boss level (`0x1F`, 1000) that his
/// `CreateNPC` gives him (docs/decisions/netscript.md, "Crossing quests left able to end").
fn baron(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(records, "CallFunktion of BadToGood", CALL_FUNCTION, |r| {
        has(r, 0x01, &text("BadToGood"))
    })?;
    records.insert(
        i + 1,
        new(
            SET_NPC_STATE,
            vec![
                op(0x01, text("res:17215")),
                op(0x08, Value::Marker),
                op(0x12, Value::Marker),
                op(0x1F, Value::I32(1000)),
            ],
        ),
    );
    Ok(())
}

/// Whether `record` is a `ReplaceSpawn` of the area `area` (`0x69`).
fn spawn_of(record: &Record, area: &str) -> bool {
    record.kind == REPLACE_SPAWN && has(record, 0x69, &text(area))
}

/// 45's `GoodToBad` swaps the soldiers for the hostile ones in the fills of the areas 2, 4, 5, 7,
/// 11 and 24, and 72's `BadToGood` swaps them back in the areas 4 to 7, 11 and 24, not in 2, so
/// that area 2's fills keep the hostile soldiers for good: `BadToGood` swaps area 2's back as it
/// does area 4's, its five `ReplaceSpawn`s of area 4 written again for area 2 before them
/// (docs/decisions/netscript.md, "Area 2's fills turned back after quest 72").
fn area_two_back(records: &mut Vec<Record>) -> Result<(), String> {
    if records.iter().any(|r| spawn_of(r, "2")) {
        return Err("no ReplaceSpawn of area 2".to_owned());
    }
    let first = records
        .iter()
        .position(|r| spawn_of(r, "4"))
        .ok_or_else(|| "the ReplaceSpawns of area 4".to_owned())?;
    let twos: Vec<Record> = records
        .iter()
        .filter(|r| spawn_of(r, "4"))
        .cloned()
        .map(|mut record| {
            if let Body::Operands(ops) = &mut record.body {
                for o in ops.iter_mut().filter(|o| o.tag == 0x69) {
                    o.value = text("2");
                }
            }
            record
        })
        .collect();
    if twos.len() != 5 {
        return Err(format!("five ReplaceSpawns of area 4, not {}", twos.len()));
    }
    records.splice(first..first, twos);
    Ok(())
}

/// A `ReplaceSpawn` of the pair `pair` in the area `area` that carries neither a side (`0x08`,
/// `0x0E`) nor the guards' mode (`0x46`), which every other `ReplaceSpawn` of its function
/// carries, so that the run it changes takes the side 0 (peaceful, `0x4A7A38`) and the flags word
/// 0: it takes its siblings' `0x08` and `0x46` (docs/decisions/netscript.md, "Area 2's fills
/// turned back after quest 72").
fn sided(records: &mut [Record], pair: [i32; 2], area: &str) -> Result<(), String> {
    let i = the(
        records,
        &format!(
            "ReplaceSpawn of {} to {} in area {area} without a side",
            pair[0], pair[1]
        ),
        REPLACE_SPAWN,
        |r| {
            let types: Vec<&Value> = operands(r)
                .iter()
                .filter(|o| o.tag == 0x02)
                .map(|o| &o.value)
                .collect();
            types == [&Value::I32(pair[0]), &Value::I32(pair[1])]
                && spawn_of(r, area)
                && ![0x08, 0x0E, 0x46]
                    .iter()
                    .any(|&tag| has(r, tag, &Value::Marker))
        },
    )?;
    if let Body::Operands(ops) = &mut records[i].body {
        ops.push(op(0x08, Value::Marker));
        ops.push(op(0x46, Value::Marker));
    }
    Ok(())
}

/// The arena's exit runs `monster2002` where bit 0 of `2002` is set, which the start script sets,
/// and clears it, testing nothing of the quest, so that leaving before the quest is taken leaves
/// it never offered: the branch needs the quest entered too (bit 1).
fn arena(records: &mut [Record]) -> Result<(), String> {
    let i = the(records, "ELSEIF of bit 0 of 2002 alone", ELSEIF, |r| {
        has(r, 0x49, &bit(0, "2002")) && !has(r, 0x49, &bit(1, "2002"))
    })?;
    if let Body::Operands(ops) = &mut records[i].body {
        ops.push(op(0x49, bit(1, "2002")));
    }
    Ok(())
}

/// A `QuestKompassPos` of quest 61 at the cell `(x, y)`.
fn compass(x: i32, y: i32) -> Record {
    new(
        QUEST_COMPASS_POS,
        vec![
            op(0x0B, Value::I32(x)),
            op(0x0B, Value::I32(y)),
            op(0x0B, Value::I32(61)),
        ],
    )
}

/// The 5.7 dungeon's entrance by Frostgard (5.7.4) points 61's compass for no branch where the
/// elements of the air and of the fire (bits 6 and 9 of `61`) are both held, so that it keeps
/// pointing back at Frostgard's side: a branch of them points it at the way on, where the hero
/// comes in by the entrance 5.7.1 (`tpreinzHQ_5.7.1`, (5536, 2291)), whose exit leads on
/// (docs/decisions/netscript.md, "Quest 61's compass and quest 9006's spawn").
fn dungeon_way(records: &mut Vec<Record>) -> Result<(), String> {
    let both = |r: &Record| has(r, 0x49, &bit(6, "61")) && has(r, 0x49, &bit(9, "61"));
    if records.iter().any(both) {
        return Err("a chain without a branch of bits 6 and 9".to_owned());
    }
    let e = the(records, "ELSE", ELSE, |_| true)?;
    let test = new(ELSEIF, vec![op(0x49, bit(6, "61")), op(0x49, bit(9, "61"))]);
    records.splice(e..e, [test, compass(5536, 2291)]);
    Ok(())
}

/// Taking the element of the air ends by pointing 61's compass at the 5.7.4 mouth by Frostgard,
/// over the one that `ElementAbfrage` points at the mage once the four elements are held (bit 12
/// of `61`): it points so only where bit 12 is clear.
fn air_last(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(
        records,
        "QuestKompassPos of the 5.7.4 mouth",
        QUEST_COMPASS_POS,
        |r| *r == compass(1093, 1750),
    )?;
    if i == 0 || records[i - 1].kind == IF {
        return Err("a QuestKompassPos of the 5.7.4 mouth outside a test".to_owned());
    }
    records.splice(i + 1..i + 1, [new(ELSE, Vec::new()), new(NOP, Vec::new())]);
    records.insert(i, new(IF, vec![op(0x4A, bit(12, "61"))]));
    Ok(())
}

/// Jacquaire 17523, as the box of `OMO9006rg6_goodie1_waldrand` makes him in Braverock once 9006's
/// step is done (bit 11 of `goodies`).
fn jacquaire() -> Record {
    new(
        CREATE_NPC,
        vec![
            op(0x01, text("res:17523")),
            op(0x02, Value::I32(689)),
            op(0x04, Value::Name("auftrag_goodie5".to_owned())),
            op(0x09, text("rghs_goodie1_auftrag")),
            op(0x0E, Value::Marker),
            op(0x46, Value::Marker),
            op(0x1F, Value::I32(20)),
            op(0x6B, Value::U16(1)),
            op(0x45, Value::Marker),
        ],
    )
}

/// 9006's step ends with `rg6_goodie1_start2`, which places the trigger whose 6 × 6 box alone
/// makes Jacquaire, so that a hero who leaves another way never makes him, and 9007 and 9011
/// wait on him: the step's end makes him, before it places the box.
fn jacquaire_made(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(
        records,
        "SetBaseTrigger of rg6_goodie1_waldrand",
        SET_BASE_TRIGGER,
        |r| has(r, 0x01, &text("rg6_goodie1_waldrand")),
    )?;
    records.insert(i, jacquaire());
    Ok(())
}

/// The box no longer makes Jacquaire, made at the step's end, so that it does not teleport him
/// back from where 9011 takes him (`CreateNPC` on a name held teleports its creature).
fn jacquaire_not_again(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(records, "CreateNPC of Jacquaire", CREATE_NPC, |r| {
        *r == jacquaire()
    })?;
    records.remove(i);
    Ok(())
}

/// 2303's dialogue of its win sets bit 2 of `2303a`, which nothing reads, while 2203's objects
/// count in that variable (`obj2203`): ORed into a count below 4 (`0x49B840`), it makes 2203's
/// count of six hold early or never. The write goes (docs/decisions/netscript.md, "Quests 2203
/// and 501 kept apart").
fn count_apart(records: &mut Vec<Record>) -> Result<(), String> {
    let i = the(records, "SetVarBit of bit 2 of 2303a", SET_VAR_BIT, |r| {
        has(r, 0x01, &text("2303a")) && has(r, 0x0B, &Value::I32(2))
    })?;
    records.remove(i);
    Ok(())
}

/// The group that 501's 13 ghosts take, which no record of any tree names, beside 501's other
/// groups 50012 and 50013.
const GHOSTS: i32 = 50_014;

/// 501's start makes 13 ghosts in the group 5001, which is 5002's camp too, the groups being
/// global by their number (`0x4A9EF0`): 5002's test waits for them, its attacks go at them and
/// its removal destroys them. They take a group of their own ([`GHOSTS`]), which nothing tests.
fn ghosts_apart(records: &mut [Record]) -> Result<(), String> {
    let camp = Value::I32(5001);
    let ghosts: Vec<usize> = (0..records.len())
        .filter(|&i| records[i].kind == CREATE_NPC && has(&records[i], 0x11, &camp))
        .collect();
    if ghosts.len() != 13 {
        return Err("13 CreateNPCs of the group 5001".to_owned());
    }
    for i in ghosts {
        if let Body::Operands(ops) = &mut records[i].body {
            for o in ops.iter_mut().filter(|o| o.tag == 0x11 && o.value == camp) {
                o.value = Value::I32(GHOSTS);
            }
        }
    }
    Ok(())
}

/// The desert bridge's announcement (the location 67, the bit 21 of `audiomeldungen_2`) calls the
/// hero's line of the location 2 (`sprich_2`) in its branch that tests Vilya with the hero, after
/// her line of the location 67, where its other branch, and both branches of every other
/// announcement, call the location's own (`sprich_2.21`): the branch calls it too (#2684;
/// docs/decisions/sound.md, "Desert bridge's hero's line with Vilya").
fn desert_bridge(records: &mut [Record]) -> Result<(), String> {
    the(
        records,
        "CallFunktion of sprich_2.21",
        CALL_FUNCTION,
        |r| matches!(operands(r), [only] if only.value == text("sprich_2.21")),
    )?;
    let i = the(
        records,
        "CallFunktion of sprich_2 for Vilya",
        CALL_FUNCTION,
        |r| {
            matches!(
                operands(r),
                [first, second] if first.value == text("sprich_2") && second.value == text(VILYA)
            )
        },
    )?;
    rename_in(&mut records[i..=i], "sprich_2", "sprich_2.21");
    Ok(())
}

/// 602's knight 17136, whom `ok1_602` walks once, is named 17163 after, the two digits swapped:
/// quest 1202's target, whom `ritterweg_602` would delete. The `count` operands become his
/// (docs/decisions/netscript.md, "Misspelt function names and a swapped id").
fn knight(records: &mut [Record], count: usize) -> Result<(), String> {
    let found = records
        .iter()
        .map(|r| names(r, "res:17163").count())
        .sum::<usize>();
    if found != count {
        return Err(format!("{count} operands res:17163"));
    }
    rename_in(records, "res:17163", "res:17136");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: u16, ops: Vec<(u8, Value)>) -> Record {
        Record {
            kind,
            body: Body::Operands(
                ops.into_iter()
                    .map(|(tag, value)| Operand { tag, value })
                    .collect(),
            ),
        }
    }

    fn patch(last: Value) -> Record {
        record(
            TRIGGER_PATCH,
            vec![(0x01, Value::Str("chestTrigger".into())), (0x2A, last)],
        )
    }

    fn chest(name: &str) -> Record {
        record(
            CREATE_OBJ,
            vec![
                (0x02, Value::I32(1339)),
                (0x04, Value::I32x3([1641, 911, 0])),
                (0x29, Value::Str(name.into())),
            ],
        )
    }

    #[test]
    fn the_old_potions_that_records_make_are_made_the_new_ones() {
        let made = |kind, ops: Vec<(u8, Value)>| record(kind, ops);
        let well = made(
            CREATE_OBJ,
            vec![
                (0x02, Value::I32(5057)),
                (0x04, Value::Str("CPOS:HERO".into())),
            ],
        );
        let chest = made(FILL_CHEST, vec![(0x02, Value::I32(5062))]);
        let bottle = made(CREATE_OBJ, vec![(0x02, Value::I32(3999))]);
        // A cell that happens to hold an old potion's number, and a record that makes nothing.
        let at = made(
            CREATE_OBJ,
            vec![
                (0x02, Value::I32(5214)),
                (0x04, Value::I32x3([5059, 349, 0])),
            ],
        );
        let counted = made(SET_VAR_BIT, vec![(0x02, Value::I32(5056))]);
        let mut tree = Tree {
            start: vec![at.clone(), bottle],
            quest: Vec::new(),
            functions: vec![Function {
                name: "BRUNNEN".into(),
                quest: -1,
                region: 0,
                records: vec![well, chest, counted.clone()],
            }],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        assert_eq!(renew_potions(&mut tree), 3);
        let types = |records: &[Record]| -> Vec<Option<i32>> {
            records
                .iter()
                .map(|r| {
                    operands(r).iter().find_map(|o| match (o.tag, &o.value) {
                        (0x02, Value::I32(t)) => Some(*t),
                        _ => None,
                    })
                })
                .collect()
        };
        assert_eq!(types(&tree.start), [Some(5214), Some(5171)]);
        assert_eq!(tree.start[0], at);
        assert_eq!(
            types(&tree.functions[0].records),
            [Some(5145), Some(5172), Some(5056)]
        );
        assert_eq!(tree.functions[0].records[2], counted);
    }

    #[test]
    fn the_sounds_that_records_name_wrongly_are_named_right() {
        // #2652: a location's line without its zero, in another case, a music cue without its
        // underscores, a name no sound matches and a string of another record.
        let named = |kind, name: &str| record(kind, vec![(0x01, Value::Str(name.into()))]);
        let line = named(PLAY_SOUND, "sfx_loc5_SCsera");
        let cue = named(PLAY_MUSIC, "MusicFightGiantSpider");
        let silent = named(PLAY_SOUND, "SFX_Loc9_SCglad");
        let text = named(TEXT, "SFX_Loc5_SCsera");
        let mut tree = Tree {
            start: Vec::new(),
            quest: Vec::new(),
            functions: vec![Function {
                name: "sprich_5".into(),
                quest: -1,
                region: 0,
                records: vec![line, cue, silent.clone(), text.clone()],
            }],
            quests: Vec::new(),
            regions: Vec::new(),
        };
        assert_eq!(rename_sounds(&mut tree), 2);
        let names: Vec<_> = tree.functions[0]
            .records
            .iter()
            .map(|r| match &operands(r)[0].value {
                Value::Str(name) => name.clone(),
                _ => String::new(),
            })
            .collect();
        assert_eq!(
            names,
            [
                "SOUND_FX_SFX_LOC05_SCSERA",
                "SOUND_FX_MUSIC_FIGHT_GIANTSPIDER",
                "SFX_Loc9_SCglad",
                "SFX_Loc5_SCsera",
            ]
        );
        assert_eq!(tree.functions[0].records[2], silent);
        assert_eq!(tree.functions[0].records[3], text);
        // Each wrong name once, each right name of another sound.
        let wrong: std::collections::HashSet<_> =
            SOUNDS.iter().map(|(w, _)| w.to_ascii_lowercase()).collect();
        let right: std::collections::HashSet<_> = SOUNDS.iter().map(|(_, r)| *r).collect();
        assert_eq!((wrong.len(), right.len()), (SOUNDS.len(), SOUNDS.len()));
        let companions: std::collections::HashSet<_> =
            COMPANION_SOUNDS.iter().map(|line| line.right).collect();
        assert_eq!(companions.len(), COMPANION_SOUNDS.len());
        assert!(companions.is_disjoint(&right));
    }

    #[test]
    fn a_companions_location_line_is_named_right_after_a_test_of_that_companion() {
        // #2684: Vilya's branch, the branch without her after it, and Wilbur's, whose test names
        // another companion than Vilya's line, then the branch of none.
        let test = |kind, key: Option<&str>| {
            record(
                kind,
                key.map(|key| (0x40, Value::Str(key.into())))
                    .into_iter()
                    .collect(),
            )
        };
        let line = |name: &str| record(PLAY_SOUND, vec![(0x01, Value::Str(name.into()))]);
        let mut tree = tree(vec![function(
            "OMO-1Feenbach_audiomeldungen",
            vec![
                test(IF, Some(VILYA)),
                line("sfx_loc5_sh"),
                test(ELSEIF, None),
                line("SFX_Loc5_SH"),
                test(IF, Some(WILBUR)),
                line("SFX_Loc5_SH"),
                line("SFX_Loc8_SH"),
                test(ELSE, None),
                line("SFX_Loc8_SH"),
            ],
        )]);
        assert_eq!(rename_sounds(&mut tree), 2);
        let lines: Vec<_> = tree.functions[0]
            .records
            .iter()
            .filter(|r| r.kind == PLAY_SOUND)
            .map(|r| match &operands(r)[0].value {
                Value::Str(name) => name.clone(),
                _ => String::new(),
            })
            .collect();
        assert_eq!(
            lines,
            [
                "SOUND_FX_SFX_LOC05_SHVILYA",
                "SFX_Loc5_SH",
                "SFX_Loc5_SH",
                "SOUND_FX_SFX_LOC08_SHWILBUR",
                "SFX_Loc8_SH",
            ]
        );
    }

    #[test]
    fn a_companions_line_is_waited_for_in_its_queue_before_the_heros() {
        // #2688: Vilya's branch as `rename_sounds` leaves it, then a line of hers that calls the
        // hero's line in no queue, and one of another name.
        let line = |name: &str| record(PLAY_SOUND, vec![(0x01, Value::Str(name.into()))]);
        let call = |names: &[&str]| {
            record(
                CALL_FUNCTION,
                names
                    .iter()
                    .map(|&name| (0x01, Value::Str(name.into())))
                    .collect(),
            )
        };
        let hers = "SOUND_FX_SFX_LOC05_SHVILYA";
        let mut tree = tree(vec![function(
            "OMO-1Feenbach_audiomeldungen",
            vec![
                line(hers),
                call(&["sprich_5", VILYA]),
                line(hers),
                call(&["sprich_5"]),
                line("SOUND_FX_SFX_LOC05_SCSERA"),
                call(&["sprich_5", VILYA]),
            ],
        )]);
        assert_eq!(companion_waits(&mut tree), 1);
        let waited = record(
            WAIT,
            vec![(0x01, Value::Str(VILYA.into())), (0x5F, Value::I32(-343))],
        );
        assert_eq!(tree.functions[0].records[1], waited);
        assert_eq!(tree.functions[0].records[2], call(&["sprich_5", VILYA]));
        assert_eq!(tree.functions[0].records.len(), 7);
        // Once put, the wait is not put again.
        assert_eq!(companion_waits(&mut tree), 0);
    }

    /// Each companion's line's length, in hundredths rounded up, is its sample's in `sound.pak`.
    #[test]
    #[ignore = "needs the game files in OriginalGame/"]
    fn each_companions_line_lasts_its_samples_frames() {
        use opensacred_formats::sound::{Sample, SoundPak, mp3_frames, names};

        let game = opensacred_locate::original();
        let exe = crate::verify::read_game_file(&game.join("Sacred.exe")).unwrap();
        let names = names(&exe).unwrap();
        let sound = crate::verify::read_game_file(&game.join("PAK/sound.pak")).unwrap();
        let pak = SoundPak::parse(&sound).unwrap();
        for line in COMPANION_SOUNDS {
            let id = names.iter().find(|n| n.name == line.right).unwrap().id;
            let sample = pak.get(usize::try_from(id).unwrap()).unwrap();
            let Some(Sample::Mp3 { data, .. }) = sample else {
                panic!("{} is no MP3", line.right);
            };
            let (frames, rate) = mp3_frames(data).unwrap();
            assert_eq!(
                usize::try_from(line.hundredths).unwrap(),
                (frames * 1152 * 100).div_ceil(rate),
                "{}",
                line.right
            );
        }
    }

    #[test]
    fn the_desert_bridges_branch_of_vilya_calls_the_locations_hero_line() {
        // #2684.
        let call = |names: &[&str]| {
            record(
                CALL_FUNCTION,
                names
                    .iter()
                    .map(|&name| (0x01, Value::Str(name.into())))
                    .collect(),
            )
        };
        let records = vec![
            record(IF, vec![(0x40, Value::Str(VILYA.into()))]),
            call(&["sprich_2", VILYA]),
            record(ELSEIF, Vec::new()),
            call(&["sprich_2.21"]),
        ];
        let mut tree = tree(vec![function(
            "OMO-1Wüstenbrücke_audiomeldungen",
            records.clone(),
        )]);
        let report = repair(&EDITS, &[], &[], "bin/NetScript", &mut tree);
        assert_eq!(
            report.made,
            ["the desert bridge's hero's line with Vilya (#2684)"]
        );
        assert!(report.warnings.is_empty());
        let mut repaired = records;
        repaired[1] = call(&["sprich_2.21", VILYA]);
        assert_eq!(tree.functions[0].records, repaired);
        // Once repaired, the call is not what the repair expects: left as it is, with a warning.
        let report = repair(&EDITS, &[], &[], "bin/NetScript", &mut tree);
        assert!(report.made.is_empty());
        assert_eq!(report.warnings.len(), 1);
        assert_eq!(tree.functions[0].records, repaired);
    }

    #[test]
    fn the_mages_test_deletes_its_field_as_it_opens_the_cage() {
        // #3867.
        let state = record(
            SET_TRIGGER_STATE,
            vec![
                (0x01, Value::Str("trigger2_10".into())),
                (0x26, Value::Marker),
            ],
        );
        let after = record(NOP, Vec::new());
        let records = vec![state.clone(), after.clone()];
        let mut tree = tree(vec![function("OMO1prüfung_beginnen", records)]);
        let report = repair(&EDITS, &[], &[], "bin/NetScript", &mut tree);
        assert_eq!(
            report.made,
            ["the Mage's test's field gone at the troll's release (#3867)"]
        );
        assert!(report.warnings.is_empty());
        let deleted = record(DEL_NPC, vec![(0x01, Value::Str("buble2".into()))]);
        assert_eq!(tree.functions[0].records, [state, deleted, after]);
    }

    #[test]
    fn the_truncated_cell_takes_the_chests_cell() {
        let mut start = vec![patch(Value::Truncated), chest("chest_Pilzwald_14")];
        assert_eq!(
            apply(&CELLS, "bin/NetScript", &mut start),
            Outcome::Repaired(1)
        );
        assert_eq!(start[0], patch(Value::I32x3([1641, 911, 0])));
        assert_eq!(start[1], chest("chest_Pilzwald_14"));
    }

    #[test]
    fn only_the_named_trees_and_records_are_repaired() {
        let mut start = vec![patch(Value::Truncated), chest("chest_Pilzwald_14")];
        assert_eq!(
            apply(&CELLS, "bin/TYPE_NPC_ELVE", &mut start),
            Outcome::None
        );
        assert_eq!(start[0], patch(Value::Truncated));
        for mut start in [
            vec![patch(Value::Truncated), chest("chest_Pilzwald_13")],
            vec![patch(Value::I32x3([1, 2, 0])), chest("chest_Pilzwald_14")],
            vec![chest("chest_Pilzwald_14"), patch(Value::Truncated)],
        ] {
            let before = start.clone();
            assert!(matches!(
                apply(&CELLS, "bin/NetScript", &mut start),
                Outcome::Mismatch(_)
            ));
            assert_eq!(start, before);
        }
    }

    fn function(name: &str, records: Vec<Record>) -> Function {
        Function {
            name: name.to_owned(),
            quest: -1,
            region: 0,
            records,
        }
    }

    fn tree(functions: Vec<Function>) -> Tree {
        Tree {
            start: Vec::new(),
            quest: Vec::new(),
            functions,
            quests: Vec::new(),
            regions: Vec::new(),
        }
    }

    fn vase(name: Option<&str>) -> Record {
        let mut ops = vec![
            (0x02, Value::I32(4609)),
            (0x3C, Value::Name("cpos:hero".into())),
            (0x61, Value::Marker),
        ];
        if let Some(name) = name {
            ops.insert(0, (0x01, text(name)));
        }
        record(CREATE_OBJ, ops)
    }

    #[test]
    fn an_edit_changes_every_function_of_its_name_that_holds_its_records() {
        let mut tree = tree(vec![
            function("fillchest_chestQJ_03", vec![vase(None)]),
            function("fillchest_chestQJ_02", vec![vase(None)]),
        ]);
        let report = repair(&EDITS, &[], &[], "bin/NetScript", &mut tree);
        assert_eq!(report.made, ["quest 10260's item named (#957)"]);
        assert!(report.warnings.is_empty());
        assert_eq!(tree.functions[0].records, [vase(Some("res:4609"))]);
        assert_eq!(tree.functions[1].records, [vase(None)]);
        // Once named, the record is not what the repair expects: left as it is, with a warning.
        let report = repair(&EDITS, &[], &[], "bin/NetScript", &mut tree);
        assert!(report.made.is_empty());
        assert_eq!(report.warnings.len(), 1);
        assert_eq!(tree.functions[0].records, [vase(Some("res:4609"))]);
    }

    fn set_timer(function: &str, minutes: i32) -> Record {
        record(
            SET_TIMER,
            vec![
                (0x0B, Value::I32(1803)),
                (0x38, Value::I32(minutes)),
                (0x01, text(function)),
            ],
        )
    }

    #[test]
    fn a_timer_takes_its_stated_days() {
        let mut records = vec![
            set_timer("zeitum1803", 4_320),
            set_timer("zeitum1803", 10_080),
        ];
        timer(&mut records, "zeitum1803", 10_080, 4_320).unwrap();
        assert_eq!(records, vec![set_timer("zeitum1803", 4_320); 2]);
        assert!(timer(&mut records, "zeitum1803", 10_080, 4_320).is_err());
    }

    fn goto(name: &str) -> Record {
        record(72, vec![(0x01, text(name))])
    }

    #[test]
    fn the_knight_is_named_where_his_digits_are_swapped() {
        let mut records = vec![goto("res:17136"), goto("res:17163"), goto("res:17163")];
        assert!(knight(&mut records.clone(), 3).is_err());
        knight(&mut records, 2).unwrap();
        assert_eq!(records, vec![goto("res:17136"); 3]);
    }

    fn death(name: &str) -> Record {
        record(1, vec![(0x01, text("res:17181")), (0x05, text(name))])
    }

    #[test]
    fn a_misspelt_function_takes_the_defined_name_where_the_tree_defines_it() {
        let rename = [Rename {
            what: "a test",
            from: "attack1401",
            to: "attacke1401",
        }];
        let mut good = tree(vec![
            function("Region13Init", vec![death("attack1401")]),
            function("attacke1401", Vec::new()),
        ]);
        good.start = vec![death("attack1401")];
        let report = repair(&[], &rename, &[], "bin/NetScript", &mut good);
        assert_eq!(report.made, ["a test"]);
        assert_eq!(good.start, [death("attacke1401")]);
        assert_eq!(good.functions[0].records, [death("attacke1401")]);
        // Nothing named: nothing made, no warning.
        assert_eq!(
            repair(&[], &rename, &[], "bin/NetScript", &mut good),
            Report::default()
        );
        // The function meant not defined, or the misspelt one defined: a warning.
        for defined in ["attack1401", "attacke1402"] {
            let mut bad = tree(vec![
                function("Region13Init", vec![death("attack1401")]),
                function(defined, Vec::new()),
            ]);
            let report = repair(&[], &rename, &[], "bin/NetScript", &mut bad);
            assert!(report.made.is_empty());
            assert_eq!(report.warnings.len(), 1, "{defined}");
            assert_eq!(bad.functions[0].records, [death("attack1401")]);
        }
    }

    #[test]
    fn an_addition_joins_the_trees_that_hold_its_neighbour() {
        let mut tree = tree(vec![Function {
            quest: 7619,
            ..function("od_7619", Vec::new())
        }]);
        let report = repair(&[], &[], &ADDITIONS, "bin/NetScript", &mut tree);
        assert_eq!(
            report.made,
            ["quest 7619's follower's death after the win (#938)"]
        );
        assert_eq!(
            tree.functions[1],
            Function {
                quest: 7619,
                ..function(FOLLOWER_WON, Vec::new())
            }
        );
        // Defined already: a warning, nothing added.
        let report = repair(&[], &[], &ADDITIONS, "bin/NetScript", &mut tree);
        assert_eq!(report.warnings.len(), 1);
        assert_eq!(tree.functions.len(), 2);
    }

    #[test]
    fn an_addition_skips_a_tree_without_its_neighbour() {
        let mut other = tree(Vec::new());
        assert_eq!(
            repair(&[], &[], &ADDITIONS, "bin/NetScript", &mut other),
            Report::default()
        );
    }

    fn line(quest: i32, line: &str) -> Record {
        log_line(quest, line)
    }

    #[test]
    fn the_logs_lose_the_lines_that_contradict_them() {
        // 1303's timer: the completion line goes, the target's dialogue goes away.
        let mut records = vec![
            line(1303, "res:R13NQ03_Log_Qfail01"),
            line(1303, "res:NQ_Log_Qend"),
        ];
        goods_late(&mut records).unwrap();
        assert_eq!(records[0], line(1303, "res:R13NQ03_Log_Qfail01"));
        assert_eq!(records[1].kind, SET_NPC_STATE);
        assert_eq!(records.len(), 2);
        // 1401's timer: nothing left.
        let mut records = vec![line(1401, "res:NQ_Log_Qend")];
        snow_day(&mut records).unwrap();
        assert!(records.is_empty());
        assert!(snow_day(&mut records).is_err());
        // 10255's restart: the task again, once.
        let mut records = Vec::new();
        spiders_again(&mut records).unwrap();
        assert_eq!(records, [line(10255, "res:DQ_10255_LOG_HEADER")]);
        assert!(spiders_again(&mut records).is_err());
        // 670's loss: the failure line.
        let mut records = vec![line(670, "Res:NQ_Log_Qend")];
        glubba_lost(&mut records).unwrap();
        assert_eq!(records, [line(670, "Res:NQ_Log_QFAIL")]);
    }

    #[test]
    fn pigfaces_kill_line_takes_the_else() {
        let start = |first: Record, last: Record| {
            vec![
                new(IF, vec![op(0x4A, bit(20, "1001"))]),
                first,
                new(QUEST_COMPASS_OBJ, vec![op(0x01, text("Res:17041"))]),
                new(ELSE, Vec::new()),
                last,
            ]
        };
        let kill = line(1001, "Res:R10NQ01_Log_Qziel01");
        let nop = new(NOP, Vec::new());
        let mut records = start(kill.clone(), nop.clone());
        pigface(&mut records).unwrap();
        assert_eq!(records, start(nop, kill));
        assert!(pigface(&mut records).is_err());
    }

    #[test]
    fn whiskys_win_comes_before_the_barrel() {
        let text_of = |s: &str| new(TEXT, vec![op(0x1E, text(s))]);
        let button = |s: &str| {
            new(
                SET_BUTTON,
                vec![op(0x01, text("res:1024")), op(0x01, text(s))],
            )
        };
        let barrel = |kind| {
            new(
                kind,
                vec![op(0x3A, Value::Strs("HERO".into(), "res:17713".into()))],
            )
        };
        let win = new(ELSEIF, vec![op(0x49, bit(25, "goodies"))]);
        let mut records = vec![
            barrel(IF),
            text_of("Wirt_07_1000"),
            win.clone(),
            text_of("GQ_RG22_ZIEL_SIEG"),
            button("rg22_goodie1_sieg"),
            new(ELSE, Vec::new()),
            new(NOP, Vec::new()),
        ];
        whisky(&mut records).unwrap();
        assert_eq!(
            records[..5],
            [
                new(
                    IF,
                    vec![op(0x49, bit(25, "goodies")), op(0x4A, bit(26, "goodies"))]
                ),
                text_of("GQ_RG22_ZIEL_SIEG"),
                button("rg22_goodie1_sieg"),
                barrel(ELSEIF),
                text_of("Wirt_07_1000"),
            ]
        );
        assert_eq!(records[5], win);
        assert!(whisky(&mut records).is_err());
    }

    #[test]
    fn the_quests_that_take_others_people_lose_them_first() {
        let removal = |group| {
            new(
                SET_GROUP_STATE,
                vec![op(0x11, Value::I32(group)), op(0x51, Value::Marker)],
            )
        };
        let mut records = vec![removal(3012), removal(301)];
        chapter_two(&mut records).unwrap();
        assert_eq!(records, [lose(301), lose(302), removal(3012), removal(301)]);
        let mut records = vec![removal(501), removal(551)];
        horn(&mut records).unwrap();
        assert_eq!(records, [lose(501), removal(501), removal(551)]);
        assert_eq!(nobles_lost()[1], log_line(501, "Res:NQ_Log_QFAIL"));
        let call = new(CALL_FUNCTION, vec![op(0x01, text("BadToGood"))]);
        let mut records = vec![call.clone(), new(NOP, Vec::new())];
        baron(&mut records).unwrap();
        assert_eq!(records[0], call);
        assert!(
            has(&records[1], 0x01, &text("res:17215")) && has(&records[1], 0x08, &Value::Marker)
        );
    }

    #[test]
    fn the_fills_of_area_2_turn_back_and_the_undead_take_their_side() {
        let spawn = |from, to, area: &str, marks: &[u8]| {
            let mut ops = vec![op(0x02, Value::I32(from)), op(0x02, Value::I32(to))];
            ops.extend(marks.iter().map(|&tag| op(tag, Value::Marker)));
            ops.push(op(0x69, text(area)));
            new(REPLACE_SPAWN, ops)
        };
        // `BadToGood`'s fills of area 4 and 5, area 2 left out.
        let back = |area| {
            [(276, 279), (277, 286), (278, 288), (287, 295), (296, 297)]
                .map(|(from, to)| spawn(from, to, area, &[0x0E, 0x46]))
        };
        let mut records: Vec<Record> = back("4").into_iter().chain(back("5")).collect();
        area_two_back(&mut records).unwrap();
        let expected: Vec<Record> = back("2")
            .into_iter()
            .chain(back("4"))
            .chain(back("5"))
            .collect();
        assert_eq!(records, expected);
        assert!(area_two_back(&mut records).is_err());
        // `ElementAbfrage`'s pair without a side takes its siblings' tags.
        let mut records = vec![spawn(256, 32, "9", &[0x08, 0x46]), spawn(257, 32, "9", &[])];
        sided(&mut records, [257, 32], "9").unwrap();
        assert_eq!(records[1], {
            let mut sided = spawn(257, 32, "9", &[]);
            if let Body::Operands(ops) = &mut sided.body {
                ops.push(op(0x08, Value::Marker));
                ops.push(op(0x46, Value::Marker));
            }
            sided
        });
        assert!(sided(&mut records, [257, 32], "9").is_err());
    }

    #[test]
    fn the_arena_and_the_dungeon_test_their_quests() {
        let mut records = vec![new(ELSEIF, vec![op(0x49, bit(0, "2002"))])];
        arena(&mut records).unwrap();
        assert_eq!(
            records,
            [new(
                ELSEIF,
                vec![op(0x49, bit(0, "2002")), op(0x49, bit(1, "2002"))]
            )]
        );
        assert!(arena(&mut records).is_err());
        let mut records = vec![
            new(IF, vec![op(0x49, bit(6, "61")), op(0x4A, bit(9, "61"))]),
            compass(5537, 2279),
            new(ELSE, Vec::new()),
            new(NOP, Vec::new()),
        ];
        dungeon_way(&mut records).unwrap();
        assert_eq!(records[2].kind, ELSEIF);
        assert_eq!(records[3], compass(5536, 2291));
        assert_eq!(records[4].kind, ELSE);
        assert!(dungeon_way(&mut records).is_err());
        let mut records = vec![
            new(NOP, Vec::new()),
            compass(1093, 1750),
            new(NOP, Vec::new()),
        ];
        air_last(&mut records).unwrap();
        assert_eq!(
            records,
            [
                new(NOP, Vec::new()),
                new(IF, vec![op(0x4A, bit(12, "61"))]),
                compass(1093, 1750),
                new(ELSE, Vec::new()),
                new(NOP, Vec::new()),
                new(NOP, Vec::new()),
            ]
        );
        assert!(air_last(&mut records).is_err());
    }

    #[test]
    fn the_underworlds_statues_of_the_power_up_1_open_their_own_dialogue() {
        let popup = |name| new(POPUP, vec![op(0x01, text(name))]);
        let set = new(
            67,
            vec![op(0x01, text("statue_powerupUW")), op(0x0B, Value::I32(1))],
        );
        let mut records = vec![set.clone(), popup("Powerup_Statue")];
        underworld_statue(&mut records).unwrap();
        assert_eq!(records, [set, popup("Powerup_StatueUW")]);
        // Repaired, it finds no surface dialogue to rename.
        assert!(underworld_statue(&mut records).is_err());
    }

    #[test]
    fn quests_2203_and_501_keep_their_count_and_their_group() {
        let set = |variable: &str, n| {
            new(
                SET_VAR_BIT,
                vec![op(0x01, text(variable)), op(0x0B, Value::I32(n))],
            )
        };
        let mut records = vec![set("2303", 2), set("2303a", 2), new(NOP, Vec::new())];
        count_apart(&mut records).unwrap();
        assert_eq!(records, [set("2303", 2), new(NOP, Vec::new())]);
        assert!(count_apart(&mut records).is_err());
        let ghost = |group| {
            new(
                CREATE_NPC,
                vec![
                    op(0x02, Value::I32(46)),
                    op(0x04, Value::Name("pos_geist9-501".into())),
                    op(0x11, Value::I32(group)),
                    op(0x08, Value::Marker),
                ],
            )
        };
        let mut records = vec![ghost(551); 4];
        records.extend(vec![ghost(5001); 13]);
        records.push(ghost(50012));
        ghosts_apart(&mut records).unwrap();
        assert_eq!(records[..4], vec![ghost(551); 4]);
        assert_eq!(records[4..17], vec![ghost(GHOSTS); 13]);
        assert_eq!(records[17], ghost(50012));
        assert!(ghosts_apart(&mut records).is_err());
    }

    #[test]
    fn jacquaire_comes_with_the_steps_end_not_the_box() {
        let trigger = new(
            SET_BASE_TRIGGER,
            vec![op(0x01, text("rg6_goodie1_waldrand"))],
        );
        let mut start = vec![trigger.clone()];
        jacquaire_made(&mut start).unwrap();
        assert_eq!(start, [jacquaire(), trigger]);
        let mut the_box = vec![new(NOP, Vec::new()), jacquaire()];
        jacquaire_not_again(&mut the_box).unwrap();
        assert_eq!(the_box, [new(NOP, Vec::new())]);
        assert!(jacquaire_not_again(&mut the_box).is_err());
    }

    #[test]
    fn the_quests_states_follow_their_ends() {
        // 2203's win enters the quest first.
        let test = new(IF, vec![op(0x49, bit(3, "2203a"))]);
        let mut records = vec![test.clone(), new(NOP, Vec::new())];
        pure_water(&mut records).unwrap();
        assert_eq!(
            records[1],
            new(TRIGGER_QUEST, vec![op(0x0B, Value::I32(2203))])
        );
        // 7619's follower dies with the empty function once the group is dead.
        let dialogue = |extra: Option<&str>| {
            let mut ops = vec![
                op(0x01, text("res:19545")),
                op(0x09, text("dlg_threepwood_7619_c")),
                op(0x39, Value::Marker),
            ];
            ops.extend(extra.map(|f| op(0x05, text(f))));
            new(SET_NPC_STATE, ops)
        };
        let mut records = vec![dialogue(None)];
        follower_won(&mut records).unwrap();
        assert_eq!(records, [dialogue(Some(FOLLOWER_WON))]);
        assert!(follower_won(&mut records).is_err());
        // 5005's mage gets his dialogue back before the loss.
        let mut records = vec![new(LOSE_QUEST, Vec::new())];
        pony_lost(&mut records).unwrap();
        assert_eq!(records[0].kind, SET_NPC_STATE);
        assert!(has(&records[0], 0x09, &text("NPC_Dialog_Magician")));
        assert_eq!(records[1].kind, LOSE_QUEST);
        // Glubba's death loses 670.
        let mut records = Vec::new();
        glubba_dies(&mut records).unwrap();
        assert_eq!(records, [new(LOSE_QUEST, Vec::new())]);
        assert!(glubba_dies(&mut records).is_err());
    }
}
