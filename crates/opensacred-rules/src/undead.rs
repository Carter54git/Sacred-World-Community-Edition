//! The undead that rise again (#1199; docs/re/fight.md, "The undead that rise again"): the magic
//! skeletons (48, 80, 81) and the undead goblins (142, 143), of the `Creature.pak` class 5, rise
//! once from a strike's death (`0x52E590`, at `0x532BD6`), 4 s after it, with a half, a third or a
//! quarter of their most health (`0x53ECA0`'s cases 3 and 5); the magic skeletons drain a lower
//! killer's health as they fall; at their last death they burn away. The skeleton warriors (32,
//! 112 to 117) change their type at a strike's death as they rise, an arm or the head lost each
//! time, until their last death bursts them; the other types of the class 5 burst or vanish at
//! their death (`0x532E3C`'s and `0x541653`'s switches, #1260). Any creature's body lies a time
//! by the options' detail and vanishes, and a hidden one is destroyed later (#2501); some end at
//! their first tick of lying ([`at_once`], #2514). With them: the bursts' body parts, blood and
//! puddles by the gib set, the head that a skeleton warrior throws off and its damages (#2730),
//! and the killer's exorcism ([`exorcised`]).

/// The flags word's bit of an undead that has risen once, by which its next death is its last
/// (`+0x1F4` bit `0x200`); a boss or a champion takes it at its first fight.
pub const RISEN: u32 = 0x200;

/// How long an undead lies before it rises, in seconds (`0x89098C`).
pub const LIES: f32 = 4.0;

/// How long after its death a hidden corpse is destroyed, in seconds, at the options' detail
/// `detail` (`DETAILLEVEL`, `0x553DC0`): 25 at 2, 10 at 1 and 7 at 0.
pub fn destroyed_after(detail: u8) -> f32 {
    match detail {
        0 => 7.0,
        1 => 10.0,
        _ => 25.0,
    }
}

/// How long after its death any creature's body lies before it vanishes, in seconds, at the
/// options' detail `detail` (`DETAILLEVEL`, the byte `0x182EE78` read at `0x53FB9A`; #2501): 20
/// at 2, 5 at 1 and 2 at 0; then, unless something holds it, it vanishes in its soul's sparks
/// and is destroyed at [`destroyed_after`].
pub fn vanishes_after(detail: u8) -> f32 {
    match detail {
        0 => 2.0,
        1 => 5.0,
        _ => 20.0,
    }
}

/// How many seconds a death's stamp is put back where the dying one lies beside the Dark Elf's
/// soulcatcher ([`beside_soulcatcher`]; `0x53E889`–`0x53E8F0`, docs/re/fight.md, "The bodies'
/// end", #3387), at the options' detail `detail`: 18 at 2, 3 at 1 and 1 at 0, so that every time
/// counted from the death comes that much sooner, the vanishing 2, 2 or 1 s after it, the
/// destruction 7, 7 or 6 s after it, and an undead's rise as its dying clip ends or 1 or 3 s
/// after the death.
pub fn soulcatcher_back(detail: u8) -> f32 {
    match detail {
        0 => 1.0,
        1 => 3.0,
        _ => 18.0,
    }
}

/// The size of the soulcatcher's object 869 (`items.pak +0x14` through `0x428CE0`).
pub const SOULCATCHER_SIZE: f32 = 500.0;

/// Whether a death at `distance` from a soulcatcher's object, of a creature of the size `size`
/// (`items.pak +0x14`, 50 for 0), is beside it: nearer than the sum of the two sizes, whatever
/// the dying one's side and whoever bears the soulcatcher (`0x5FF7C0`).
pub fn beside_soulcatcher(distance: f32, size: f32) -> bool {
    distance < SOULCATCHER_SIZE + size
}

/// The dying clips' slots: the two plain ones and the falls flat, 228 and its five others.
pub const DYING_A: u16 = 173;
pub const DYING_B: u16 = 174;
pub const DYING_FLAT: u16 = 228;
/// The flat falls' other slots, 229 to 233.
pub const DYING_FLAT_OTHERS: std::ops::RangeInclusive<u16> = 229..=233;
/// The types that take the flat fall once more in a roll of two (`0x53EF90`–`0x53F31D`).
const FALLING_FLAT: std::ops::RangeInclusive<u32> = 140..=146;

/// Whether `slot` is a dying clip's: a rider's death ([`crate::horses::DEATH`]), 173, 174 or a
/// flat fall, 228 to 233; a creature that dies while its clip in play is of one is asked no
/// dying clip, its clip playing on (`0x53EF2A`).
pub fn dying(slot: u16) -> bool {
    matches!(slot, crate::horses::DEATH | DYING_A | DYING_B | DYING_FLAT)
        || DYING_FLAT_OTHERS.contains(&slot)
}

/// The slot of the dying clip of a creature of the type `creature`, a rider where `rides`, whose
/// model has a clip in a slot where `has` holds it, rolled at each death on `dice`
/// (`0x53EF90`–`0x53F318`; docs/re/fight.md, "The bodies' end", "The dying clip"; #3400, #4518):
/// 174 where `rand() % 100 + 1` is at least 20, at least 50 for a model with no flat fall, else
/// 173; a rider in its place the rider's death [`crate::horses::DEATH`] where its model has it,
/// else 173; a 174 the model lacks 173. Then, but for that 173 and a rider's death, with a flat
/// fall five rolls of six give 228, and one of two of those one of 229 to 233 at random where the
/// model has it; a slot without a clip gives 173; and the types 140 to 146 take 228 by a roll of
/// two where they have it, whatever came before.
pub fn dying_slot(
    creature: u32,
    rides: bool,
    has: impl Fn(u16) -> bool,
    dice: &mut impl crate::spawning::Dice,
) -> u16 {
    let flat = has(DYING_FLAT);
    let threshold = if flat { 20 } else { 50 };
    let rolled = if dice.below(100) + 1 >= threshold {
        DYING_B
    } else {
        DYING_A
    };
    // A rider's death and a 174 the model lacks pass by the flat fall's rolls; a rider's 173 does
    // not (`0x53F1E9`–`0x53F211`).
    let (mut slot, passes) = if rides {
        if has(crate::horses::DEATH) {
            (crate::horses::DEATH, true)
        } else {
            (DYING_A, false)
        }
    } else if rolled == DYING_B && !has(DYING_B) {
        (DYING_A, true)
    } else {
        (rolled, false)
    };
    if !passes && flat && dice.below(6) != 0 {
        slot = DYING_FLAT;
        if dice.below(2) == 1 {
            let other = DYING_FLAT_OTHERS.start() + u16::try_from(dice.below(5)).unwrap_or(0);
            if has(other) {
                slot = other;
            }
        }
    }
    if !has(slot) {
        slot = DYING_A;
    }
    if FALLING_FLAT.contains(&creature) && dice.below(2) == 1 && flat {
        slot = DYING_FLAT;
    }
    slot
}

/// The medium spider, whose body vanishes at its first tick of lying, with no effect, held or not
/// (`0x540037`–`0x540485`, #2504): it would split into small spiders 71 only on the machine of the
/// player who controls it (`+0x2B5`), which no creature of a game of one player names (**seen**:
/// 0 for the world's creatures, the local player's 1).
pub const MEDIUM_SPIDER: u32 = 75;

/// How long after its death a body's first tick of lying comes, in seconds: the dying action's
/// sub-mode 1 turns into 2 at the next tick of the world (`0x53FB11`; **seen** 0.23 s for a crow).
pub const FIRST_LYING_TICK: f32 = 0.25;

/// The flags word's bit of a creature whose body lies on (`+0x1F4` bit `0x2000`, the tag `0x45`
/// of `CreateNPC` and `SetNPCState`), which neither vanishes nor is destroyed (`0x53ECA0`'s
/// lying step, #2501).
pub const LIES_ON: u32 = 0x2000;

/// The flags word's bit of a dead creature that the Vampiress raised (`+0x1F4` bit `0x2000000`,
/// `0x511088`).
pub const RAISED_DEAD: u32 = 0x200_0000;
/// `Creature.pak`'s flag of the ghosts (`0x43AD80`, its byte `+6` bit `0x20`).
pub const GHOST_FLAG: u8 = 0x20;
/// The dummy, whose body is hidden at once with no effect (`0x540799`).
pub const DUMMY: u32 = 1249;
/// The crow.
pub const CROW: u32 = 513;
/// The type whose body on water or lava lies its time (`0x55002F`).
const KEPT_ON_LIQUIDS: u32 = 700;
/// The natures of the ground on which a body vanishes at once (`0x54FFC0`, the cell's `+0x1F`
/// high nibble): `LAVA`, `WATERA` and `WATERB`.
const LIQUIDS: [u8; 3] = [6, 9, 10];

/// What a body is, for its end at its first tick of lying (`0x5404A8`–`0x540D52`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lying {
    /// Its type.
    pub creature: u32,
    /// Its flags word (`+0x1F4`).
    pub flags: u32,
    /// Its type's `Creature.pak` flags.
    pub table: u8,
    /// Whether it was a vision (`+0x14` bit `0x200000`: the types 223 and 707, `0x52E2E2`).
    pub vision: bool,
    /// Whether its model has a clip in the slot 173 (`0x426250(type, 0xAD)`, `0x4117B0`).
    pub falls: bool,
    /// The nature of the ground's cell it lies on (its high nibble).
    pub nature: Option<u8>,
    /// Whether it is kept from the liquids' end: a player's follower (`+0x251` from 1 to 16), one
    /// that rises again (`+0x2B7` bit 8), one that talks below 100,000 (`0x549920`) or one for
    /// which a script's entry stands (`0x4A71F0`).
    pub kept: bool,
    /// Whether an effect keyed by the flesh to stone holds on it (`0x582B00(25)`).
    pub stoned: bool,
}

/// How a body ends at its first tick of lying rather than lying its time (`0x5404A8`–
/// `0x540D52`, #2514), each but [`AtOnce::Hidden`] by a 781 at its place (`TYPE_FX_PUZZLE_
/// SOLVED_V`) of a variant ([`crate::particles::BodyEnd`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtOnce {
    /// The Vampiress's raised dead: black smoke at its vertices (the variant 1, `0x5404A8`).
    Smoke,
    /// The dummy: hidden, with no effect (`0x540799`).
    Hidden,
    /// Blue-white sparks at its vertices (the variant 0, `0x540971`): a ghost, a vision, the
    /// crow, a type without a dying clip in the slot 173, a body on water or
    /// lava that nothing keeps (`0x54FFC0`).
    Sparks,
    /// A body turned to stone: pale green dust at its vertices (the variant 5, `0x540CEE`).
    Stone,
}

/// How the body `body` ends at its first tick of lying, the original's order of tests, if it does
/// not lie its time; then a hold still keeps it lying ([`crate::undead::LIES_ON`], a script's
/// entry, a dialogue below 60,000), tested again at each tick. The medium spider's goes before
/// these ([`MEDIUM_SPIDER`]), and the class 5's and the fire ghoul's end their own ways.
pub fn at_once(body: &Lying) -> Option<AtOnce> {
    if body.flags & RAISED_DEAD != 0 {
        return Some(AtOnce::Smoke);
    }
    if body.creature == DUMMY {
        return Some(AtOnce::Hidden);
    }
    let on_liquid = body.nature.is_some_and(|nature| LIQUIDS.contains(&nature))
        && !body.kept
        && body.flags & LIES_ON == 0
        && body.creature != KEPT_ON_LIQUIDS;
    if body.table & GHOST_FLAG != 0
        || body.vision
        || body.creature == CROW
        || !body.falls
        || on_liquid
    {
        return Some(AtOnce::Sparks);
    }
    body.stoned.then_some(AtOnce::Stone)
}

/// The magic skeletons, which drain their killer.
const SKELETONS: [u32; 3] = [48, 80, 81];
/// The undead goblins.
const GOBLINS: [u32; 2] = [142, 143];

/// The `Creature.pak` class of the undead, whose deaths these are (`0x52E590`'s switch).
pub const CLASS: u8 = 5;

/// The skeleton warrior, whole (`SKEL_WARRIOR.GRN`), and its types without a part: the head
/// (112), the right arm (113), the right arm and the head (114), both arms and the head (115),
/// the left arm (116), the left arm and the head (117).
const WARRIOR: u32 = 32;
const HEADLESS: u32 = 112;

/// The types that burst at their last death (`0x541653`'s cases 0 to 2) beside the skeleton
/// warriors ([`warrior`]): the zombies 33 and 34, and the ghouls 36 and 50.
const BURSTING: [u32; 4] = [33, 34, 36, 50];

/// The fire ghoul, which burns away once its dying clip has played (`0x541653`'s case 4); not of
/// the class 5.
pub const FIRE_GHOUL: u32 = 73;

/// What becomes of a creature of the class 5 at its last death (`0x541653`'s cases, #1260): it
/// plays no dying clip, its most health set to 0 (`0x53F31D`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// It bursts at once (`0x4E8DA0`), with `CHAR_SPLASH`.
    Bursts,
    /// It burns away a moment later (the cases 3 and 5).
    Burns,
    /// It vanishes at once (the case 6, a 781 of the variant 4).
    Vanishes,
}

/// What becomes of a creature of the class 5 and the type `kind` at its last death.
pub fn end(kind: u32) -> End {
    if rises(kind) {
        End::Burns
    } else if warrior(kind) || BURSTING.contains(&kind) {
        End::Bursts
    } else {
        End::Vanishes
    }
}

/// Whether the type `kind` is a skeleton warrior, whole or without a part.
pub fn warrior(kind: u32) -> bool {
    kind == WARRIOR || (HEADLESS..=117).contains(&kind)
}

/// Whether a creature of the type `kind` whose rise's roll at a strike's death fails bursts at
/// once with its head's and its arms' parts beside its bones (`0x4E8DA0(1, 2)` at its type's
/// switch, `0x53305B`): the whole skeleton warrior 32 alone; the others burst with their bones
/// alone as they lie (`0x4E8DA0(1, 1)`, `0x54233F`).
pub fn bursts_whole(kind: u32) -> bool {
    kind == WARRIOR
}

/// The type that a skeleton warrior of the type `kind` changes into as it rises from a strike's
/// death (`0x532E3C`'s cases 0 and 2 to 5), by two draws `draws` of [`change_faces`]' faces:
/// the whole warrior loses its right arm (113) at a first draw of 0, else its left (116) at a
/// second of 0, else its head (112), a third, two ninths and four ninths of the time; the
/// headless its right arm (114) at a first draw of 0, else its left (117), at even odds; one
/// armless its head (114, 117); one of an arm and no head its other arm (115); none for the last,
/// 115, whose death is its last (**hypothesis** for how the original draws: the shares are read,
/// `0x53305B`, `0x53317B`).
pub fn changes(kind: u32, draws: [u32; 2]) -> Option<u32> {
    match kind {
        WARRIOR if draws[0] == 0 => Some(113),
        WARRIOR if draws[1] == 0 => Some(116),
        WARRIOR => Some(HEADLESS),
        HEADLESS if draws[0] == 0 => Some(114),
        HEADLESS => Some(117),
        113 => Some(114),
        116 => Some(117),
        114 | 117 => Some(115),
        _ => None,
    }
}

/// The faces of the two draws by which a skeleton warrior of the type `kind` changes
/// ([`changes`]): three each for the whole warrior's part, two for the headless's arm.
pub fn change_faces(kind: u32) -> [u32; 2] {
    if kind == HEADLESS { [2, 1] } else { [3, 3] }
}

/// The skeleton warrior's head (`Skeleton_warrior_Head.GRN`), an item that goes into a socket,
/// which a warrior throws off as it loses its head (`0x426DF0` of the types 32 and 112 to 117).
pub const HEAD: u32 = 5100;

/// The damages that a skeleton warrior of the level `level` gives the head it throws off
/// (`0x550580`, `0x55070A`…`0x550929`, #2730), as `[least, most]` of the four kinds, by the
/// balance's `SpawnWeaponMin` and `SpawnWeaponMax` (`spawn_weapon`): a budget of half of
/// `min + (max − min) · n / 100` truncated, `n` the level less one and at most 5 (12 to 18); each
/// kind in turn, physical, fire, magic and poison, taken by a roll `rand() % 3` of 0 (the last
/// three while the budget is not 0) at a most of the game's roll between 2 and the budget
/// ([`crate::drops::between`]), which the budget loses; the physical most 2 where no kind was
/// taken; each least half its most, truncated. Every kind rolls its `% 3`, taken or not.
pub fn head_damage(
    level: u32,
    spawn_weapon: [f32; 2],
    dice: &mut impl crate::spawning::Dice,
) -> [[f32; 2]; crate::fight::KINDS] {
    let n = (i64::from(level) - 1).min(5);
    let n = f64::from(i32::try_from(n).unwrap_or(5));
    let [least, most] = spawn_weapon.map(f64::from);
    // `n · 0.01f` at the x87's double precision (#589).
    let budget = (least + (most - least) * n * crate::fight::HUNDREDTH) * 0.5;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the budget truncated as `_ftol` does, a few tens at most"
    )]
    let mut budget = budget.trunc() as i64;
    let mut mosts = [0_i64; crate::fight::KINDS];
    for (kind, most) in mosts.iter_mut().enumerate() {
        let taken = dice.below(3) == 0;
        if taken && (kind == 0 || budget != 0) {
            *most = crate::drops::between(2, budget, dice);
            budget -= *most;
        }
    }
    if mosts.iter().all(|&most| most == 0) {
        mosts[0] = 2;
    }
    // Whole numbers of a few tens, exact as floats.
    let whole = |value: i64| i16::try_from(value).map_or(f32::from(i16::MAX), f32::from);
    mosts.map(|most| [whole(most / 2), whole(most)])
}

/// The equipment's slot of the hand whose item a skeleton warrior lets go as it changes from the
/// type `from` into `to`, losing an arm (`0x550580` calling `0x4E9900` before its items are put
/// back, `0x53305B`–`0x533440`; docs/re/fight.md, "The other deaths of class 5", #3402): the
/// right's, 13, from 32 to 113 and from 112 to 114, the left's, 12, from 32 to 116 and from 112
/// to 117, and from 114 or 117 to 115 the left's where `coin` (`R(0, 1)`, `0x53342E`) is 0, else
/// the right's, whatever arm the type still has (`0x533436`–`0x533440`); none where it loses its
/// head.
pub fn arm_lost(from: u32, to: u32, coin: u32) -> Option<u8> {
    use crate::equipment::{LEFT_HAND, RIGHT_HAND};
    match (from, to) {
        (WARRIOR, 113) | (HEADLESS, 114) => Some(RIGHT_HAND),
        (WARRIOR, 116) | (HEADLESS, 117) => Some(LEFT_HAND),
        (114 | 117, 115) => Some(if coin == 0 { LEFT_HAND } else { RIGHT_HAND }),
        _ => None,
    }
}

/// Whether a skeleton warrior that changes from the type `from` into `to` loses its head, which
/// it throws off (`0x550580`'s part 0): the whole one into the headless, and those of one arm
/// into 114 and 117; an arm lost is a bone (`0x427650`'s part 4 of the gib set 3, the types 926
/// to 936) that does not stay in the world (**seen**, #1202).
pub fn loses_head(from: u32, to: u32) -> bool {
    matches!((from, to), (WARRIOR, HEADLESS) | (113, 114) | (116, 117))
}

/// The gib set of an undead of the type `kind` (`items.pak +0x6F`, `0x427630`), which colours its
/// burst (`particles::burst_colour`): 3 the bones of the skeleton warriors, 1 green the zombies
/// and the ghouls (33, 34, 36, 50), 2 black the mummy 44, 0 red the others (read with #1202 off
/// the table; the byte is not converted).
pub fn gib_set(kind: u32) -> u8 {
    if warrior(kind) {
        3
    } else if BURSTING.contains(&kind) {
        1
    } else if kind == 44 {
        2
    } else {
        0
    }
}

/// The `items.pak` type of the body part `part` (0 to 5) of a burst of the gib set `set`
/// (`0x427650`; #1264, #1935): the set 0's 5094, 5093, 5089 to 5093, 5086 to 5089, 5083 to 5086
/// and 5065 to 5083; the set 1's 999, 998, 994 to 998, 991 to 994, 988 to 991 and 970 to 988;
/// the set 2's 969, 968, 964 to 968, 961 to 964, 958 to 961 and 940 to 958; the set 3's 937,
/// 936, 935, 925 and, for the parts 4 and 5, 926 to 936; none for another set.
pub fn part_type(set: u8, part: u8, dice: &mut impl crate::spawning::Dice) -> Option<u32> {
    let mut roll = |count: u32| dice.below(count);
    let (first, second, rolled): (u32, u32, [(u32, u32); 4]) = match set {
        0 => (5094, 5093, [(5089, 5), (5086, 4), (5083, 4), (5065, 19)]),
        1 => (999, 998, [(994, 5), (991, 4), (988, 4), (970, 19)]),
        2 => (969, 968, [(964, 5), (961, 4), (958, 4), (940, 19)]),
        3 => match part {
            0 => return Some(937),
            1 => return Some(936),
            2 => return Some(935),
            3 => return Some(925),
            4 | 5 => return Some(926 + roll(11)),
            _ => return None,
        },
        _ => return None,
    };
    match part {
        0 => Some(first),
        1 => Some(second),
        2..=5 => {
            let (base, count) = rolled[usize::from(part - 2)];
            Some(base + roll(count))
        }
        _ => None,
    }
}

/// One of the six blood textures of the gib set `set` at random (`0x4271E0`): `FX_BLOOD01` to
/// `06` for the set 0, with `_G` for the set 1 and `_B` for the set 2; none for the sets 3 and 4.
pub fn blood_texture(set: u8, dice: &mut impl crate::spawning::Dice) -> Option<&'static str> {
    const RED: [&str; 6] = [
        "FX_BLOOD01",
        "FX_BLOOD02",
        "FX_BLOOD03",
        "FX_BLOOD04",
        "FX_BLOOD05",
        "FX_BLOOD06",
    ];
    const GREEN: [&str; 6] = [
        "FX_BLOOD01_G",
        "FX_BLOOD02_G",
        "FX_BLOOD03_G",
        "FX_BLOOD04_G",
        "FX_BLOOD05_G",
        "FX_BLOOD06_G",
    ];
    const BLACK: [&str; 6] = [
        "FX_BLOOD01_B",
        "FX_BLOOD02_B",
        "FX_BLOOD03_B",
        "FX_BLOOD04_B",
        "FX_BLOOD05_B",
        "FX_BLOOD06_B",
    ];
    let set = match set {
        0 => RED,
        1 => GREEN,
        2 => BLACK,
        _ => return None,
    };
    set.get(usize::try_from(dice.below(6)).unwrap_or(0))
        .copied()
}

/// One of the eight textures of the blood puddle under a body of the gib set `set` at random
/// (`0x4273C0`, `rand() & 7`): `FX_BLOOD2_1_R` to `FX_BLOOD2_8_R` for the set 0, `_G` for the set
/// 1 and `_B` for the set 2; none for another.
pub fn puddle_texture(set: u8, dice: &mut impl crate::spawning::Dice) -> Option<&'static str> {
    const RED: [&str; 8] = [
        "FX_BLOOD2_1_R",
        "FX_BLOOD2_2_R",
        "FX_BLOOD2_3_R",
        "FX_BLOOD2_4_R",
        "FX_BLOOD2_5_R",
        "FX_BLOOD2_6_R",
        "FX_BLOOD2_7_R",
        "FX_BLOOD2_8_R",
    ];
    const GREEN: [&str; 8] = [
        "FX_BLOOD2_1_G",
        "FX_BLOOD2_2_G",
        "FX_BLOOD2_3_G",
        "FX_BLOOD2_4_G",
        "FX_BLOOD2_5_G",
        "FX_BLOOD2_6_G",
        "FX_BLOOD2_7_G",
        "FX_BLOOD2_8_G",
    ];
    const BLACK: [&str; 8] = [
        "FX_BLOOD2_1_B",
        "FX_BLOOD2_2_B",
        "FX_BLOOD2_3_B",
        "FX_BLOOD2_4_B",
        "FX_BLOOD2_5_B",
        "FX_BLOOD2_6_B",
        "FX_BLOOD2_7_B",
        "FX_BLOOD2_8_B",
    ];
    let set = match set {
        0 => RED,
        1 => GREEN,
        2 => BLACK,
        _ => return None,
    };
    set.get(usize::try_from(dice.below(8)).unwrap_or(0))
        .copied()
}

/// The big demons, whose bodies make the effect 919 rather than a blood puddle (`0x53FC5C`,
/// #2537).
pub const BIG_DEMONS: [u32; 2] = [53, 94];

/// Whether the body of a creature of the type `creature` and the gib set `set` lays a blood puddle
/// at its first tick of lying with the violence on (`0x53FC5C`–`0x53FCB5`), the class 5 and one
/// that rises again apart: none for the big demons, none for the sets without blood (3 and 4,
/// `0x4271E0`).
pub fn puddles(creature: u32, set: u8) -> bool {
    !BIG_DEMONS.contains(&creature) && set <= 2
}

/// The bone over which a body's puddle lies (`0x53FCBB`–`0x53FCF6`, by its `+0xB0` bits that the
/// blood fountain set, `crate::particles::BLOOD_BONES`): the fountain's bone, else `Bip01 Spine2`
/// (the bone 24).
pub const PUDDLE_BONE: &str = "Bip01 Spine2";

/// The blood decal of a burst, and of each bounce of its body parts: its seconds before it fades
/// and its half side (`0x4E8DA0`'s `0x3C002D`; docs/re/effects.md, "A soul's mark").
pub const BURST_BLOOD: (f32, f32) = (60.0, 45.0);
pub const PART_BLOOD: (f32, f32) = (30.0, 25.0);

/// Whether a creature of the type `kind` may rise from its death.
pub fn rises(kind: u32) -> bool {
    SKELETONS.contains(&kind) || GOBLINS.contains(&kind)
}

/// Whether a creature of the type `kind` burns away at its last death (`0x53ECA0`'s cases 3, 4
/// and 5): the undead that rise and the fire ghoul.
pub fn burns_away(kind: u32) -> bool {
    rises(kind) || kind == 73
}

/// The chance in per cent that an undead rises from a strike's death (`0x52E590`): 90, or 45 for
/// a hit whose record's kind (`+0x14`) is not 0 (docs/re/fight.md, "The strikes' kinds"), not
/// `plain`; 0 where the killer is `banished`, under a purple potion's effect
/// (the effect 33 of the whole value 4, its `+0xB0` bit `0x80000`, at `0x532C48`;
/// `potions::banishes`). It is [`halved`] then, and the killer's set pieces cut it after
/// (`set_bonuses::Stats::rising`, #1727).
pub fn chance(plain: bool, banished: bool) -> u32 {
    match (banished, plain) {
        (true, _) => 0,
        (false, true) => 90,
        (false, false) => 45,
    }
}

/// The divisor applied to an undead's resurrection chance when struck by fire or by a holder
/// with an anti-undead bonus ([`halved`], `0x532BFC`).
pub const RISE_HALVING_DIVISOR: u32 = 2;

/// The percentage cut [`halved`] applies to an undead's resurrection chance (`50%`,
/// `100 / RISE_HALVING_DIVISOR`).
pub const RISE_HALVING_PERCENT: u32 = 100 / RISE_HALVING_DIVISOR;

/// The chance `chance` halved, each halving whole (90, 45, 22; or 45, 22, 11), where the fire's
/// share of the killing blow won its roll ([`fire_halves`], `0x532BFC`), and again where the dead
/// bears the mark of a bonus against the undead (`+0x2B7` bit `0x80`,
/// `crate::fight::marks_undead`); docs/re/fight.md, "The undead that rise again" (#3385).
pub fn halved(chance: u32, (fire, marked): (bool, bool)) -> u32 {
    let chance = if fire {
        chance / RISE_HALVING_DIVISOR
    } else {
        chance
    };
    if marked {
        chance / RISE_HALVING_DIVISOR
    } else {
        chance
    }
}

/// Whether the fire's share of the killing blow halves the chance (`0x532BFC`): a roll of
/// `R(0, d)` ([`crate::drops::between`]), `d` the blow's whole damage as it took it off the dead's
/// health, below `fire`, the blow's fire part as it came through the resistance and the damping,
/// truncated, before the sum's factors, which the resolution wrote back over the record's
/// `+0x0E` (`0x56DF78`–`0x56DFAF`).
pub fn fire_halves(d: u32, fire: u32, dice: &mut impl crate::spawning::Dice) -> bool {
    crate::drops::between(0, i64::from(d), dice) < i64::from(fire)
}

/// Whether the roll `roll` of `R(0, 100)` (`0..=100`) makes an undead rise at the chance `chance`.
pub fn rolls(roll: u32, chance: u32) -> bool {
    roll < chance
}

/// The health that a magic skeleton of the level `level` dying at the hand of a killer of the
/// level `killer` and the health `health` takes from it (`0x52E590` at `0x532E8D`): none for a
/// killer of its level or above or of 10 health or less, else `⌊health · g⌋` with
/// `g = min((level + 20) / (killer + 20) − 1, 0.5)`; none for the other undead.
pub fn drained(kind: u32, level: u32, killer: u32, health: u32) -> u32 {
    if !SKELETONS.contains(&kind) || killer >= level || health <= 10 {
        return 0;
    }
    let share = ((f64::from(level) + 20.0) / (f64::from(killer) + 20.0) - 1.0).min(0.5);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of a health, whole and not negative, below the health"
    )]
    let drained = (f64::from(health) * share).floor() as u32;
    drained
}

/// The health an undead of the most health `most` rises with, the roll `roll` of `rand() % 3`:
/// its most over 2, 3 or 4.
pub fn risen_health(most: u32, roll: u32) -> u32 {
    most / (roll % 3 + 2)
}

/// The effect of the exorcism (`0x35F`), whose value the killer's items and sets give.
pub const EXORCISM: u32 = 863;
/// The faces of the exorcism's roll, `R(0, 99)` ([`exorcised`]).
pub const EXORCISM_FACES: u32 = 100;

/// Whether the killer's exorcism of the value `value` (its items' effect 863 and its sets',
/// `set_bonuses::Stats::exorcist`) lays an undead to rest for good at its death, of the balance's
/// parameters `params` (`0x532DEE`): `R(0, 99)`, `roll`, below its chance
/// (`fight::rare_chance`, `0x590570`); then it neither rises nor changes its type.
pub fn exorcised(value: f32, params: [f32; 3], roll: u32) -> bool {
    f64::from(roll) < crate::fight::rare_chance(value, params)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawning::Script;

    /// The balance's `SpawnWeaponMin` and `SpawnWeaponMax`.
    const SPAWN_WEAPON: [f32; 2] = [25.0, 275.0];

    #[test]
    fn the_rising_chance_halves_whole_by_the_fire_and_by_the_mark() {
        // 90, 45, 22; or 45, 22, 11 (#3385).
        assert_eq!(RISE_HALVING_PERCENT, 50);
        assert_eq!(halved(90, (false, false)), 90);
        assert_eq!(halved(90, (true, false)), 45);
        assert_eq!(halved(90, (false, true)), 45);
        assert_eq!(halved(90, (true, true)), 22);
        assert_eq!(halved(45, (true, true)), 11);
        assert_eq!(halved(0, (true, true)), 0);
    }

    #[test]
    fn the_fire_halves_where_its_roll_of_the_blow_falls_below_its_part() {
        // A blow of 63 of which 55 fire: `R(0, 63)` below 55 halves; 54 does, 55 not.
        let mut dice = Script::new(vec![54]);
        assert!(fire_halves(63, 55, &mut dice));
        assert_eq!(dice.taken(), 1);
        assert!(!fire_halves(63, 55, &mut Script::new(vec![55])));
        // A blow of no fire never halves, its roll drawn all the same.
        let mut dice = Script::new(vec![0]);
        assert!(!fire_halves(40, 0, &mut dice));
        assert_eq!(dice.taken(), 1);
        // No blow (the console's kill): nothing to roll, no fire.
        let mut dice = Script::new(vec![]);
        assert!(!fire_halves(0, 0, &mut dice));
        assert_eq!(dice.taken(), 0);
    }

    #[test]
    fn a_warriors_head_takes_the_damages_of_the_maintainers_frame() {
        // A warrior of the level 4: physical taken at 3, fire not, magic at 5, poison not (#2730).
        let mut dice = Script::new(vec![0, 1, 1, 0, 3, 1]);
        let damage = head_damage(4, SPAWN_WEAPON, &mut dice);
        assert_eq!(damage, [[1.0, 3.0], [0.0, 0.0], [2.0, 5.0], [0.0, 0.0]]);
        assert_eq!(dice.taken(), 6);
        // Its level by the estimate at its template's scale 16, as the original's frame shows,
        // and the level it asks.
        let values = crate::fight::ItemValues {
            damage,
            scale: 16,
            ..crate::fight::ItemValues::default()
        };
        let level = crate::fight::item_level(&values, &crate::fight::Rules::default());
        assert_eq!(level, 4);
        assert_eq!(
            crate::equipment::asked_level(level, crate::equipment::MIN_LEVEL_FACTOR),
            1
        );
    }

    #[test]
    fn a_heads_budget_grows_with_its_warriors_level_to_the_sixth() {
        for (level, budget) in (1..=7).zip([12_u32, 13, 14, 16, 17, 18, 18]) {
            // The physical kind takes the budget whole; the others, taken, find none left and
            // roll nothing more, where a larger budget would roll the fire's.
            let mut dice = Script::new(vec![0, budget - 2, 0, 0, 0, 0]);
            let most = f32::from(u16::try_from(budget).unwrap());
            assert_eq!(
                head_damage(level, SPAWN_WEAPON, &mut dice),
                [[(most / 2.0).floor(), most], [0.0; 2], [0.0; 2], [0.0; 2]],
                "the level {level}"
            );
            assert_eq!(dice.taken(), 5, "the level {level}");
        }
        // The balance's own bounds, through the rules.
        let mut dice = Script::new(vec![0, 1, 1, 0, 3, 1]);
        assert_eq!(
            crate::fight::Rules::default().head_damage(4, &mut dice),
            [[1.0, 3.0], [0.0, 0.0], [2.0, 5.0], [0.0, 0.0]]
        );
    }

    #[test]
    fn a_head_of_no_kind_taken_has_a_physical_two() {
        let mut dice = Script::new(vec![1, 2, 1, 1]);
        assert_eq!(
            head_damage(1, SPAWN_WEAPON, &mut dice),
            [[1.0, 2.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]]
        );
        assert_eq!(dice.taken(), 4);
    }

    #[test]
    fn a_heads_spent_budget_rolls_no_more_but_each_kind_its_three() {
        // The physical takes the budget whole: the others taken roll nothing.
        let mut dice = Script::new(vec![0, 10, 0, 0, 0]);
        assert_eq!(
            head_damage(1, SPAWN_WEAPON, &mut dice),
            [[6.0, 12.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]]
        );
        assert_eq!(dice.taken(), 5);
        // A budget of 2 left: the fire takes it with no roll.
        let mut dice = Script::new(vec![0, 8, 0, 1, 1]);
        assert_eq!(
            head_damage(1, SPAWN_WEAPON, &mut dice),
            [[5.0, 10.0], [1.0, 2.0], [0.0, 0.0], [0.0, 0.0]]
        );
        assert_eq!(dice.taken(), 5);
        // A budget of 1 left: the fire rolls between 1 and 2, the budget below 0 after.
        let mut dice = Script::new(vec![0, 9, 0, 1, 1, 1]);
        assert_eq!(
            head_damage(1, SPAWN_WEAPON, &mut dice),
            [[5.0, 11.0], [1.0, 2.0], [0.0, 0.0], [0.0, 0.0]]
        );
        assert_eq!(dice.taken(), 6);
    }

    #[test]
    fn a_body_lays_a_puddle_of_its_sets_blood_but_a_big_demons() {
        let mut dice = crate::spawning::Rng::of(0, 0, 9);
        assert!(puddle_texture(0, &mut dice).is_some_and(|t| t.ends_with("_R")));
        assert!(puddle_texture(1, &mut dice).is_some_and(|t| t.ends_with("_G")));
        assert!(puddle_texture(2, &mut dice).is_some_and(|t| t.ends_with("_B")));
        assert_eq!(puddle_texture(3, &mut dice), None);
        assert!(puddles(588, 0) && puddles(76, 2));
        assert!(!puddles(53, 0) && !puddles(94, 0) && !puddles(76, 3) && !puddles(76, 4));
        // It grows from a half side of 7.2 to 32 over 3.17 s, holds until 20 s, and fades in 1 s.
        let mut puddle = crate::particles::Puddle::default();
        assert!((puddle.half() - 7.155).abs() < 0.01);
        for _ in 0..31 {
            puddle.update(0.1);
        }
        assert!(puddle.half() < 32.0);
        puddle.update(0.1);
        assert_eq!((puddle.half(), puddle.alpha()), (32.0, 1.0));
        for _ in 0..166 {
            puddle.update(0.1);
        }
        assert_eq!(puddle.alpha(), 1.0);
        for _ in 0..6 {
            puddle.update(0.1);
        }
        assert!(puddle.alpha() < 1.0 && !puddle.done());
        for _ in 0..6 {
            puddle.update(0.1);
        }
        assert!(puddle.done());
    }

    #[test]
    fn a_body_ends_at_once_by_the_originals_order_of_tests() {
        let goblin = Lying {
            creature: 76,
            falls: true,
            nature: Some(4),
            ..Lying::default()
        };
        assert_eq!(at_once(&goblin), None);
        // A raised dead creature smokes whatever else it is; the dummy is a ghost, but hidden.
        let raised = Lying {
            flags: RAISED_DEAD,
            table: GHOST_FLAG,
            ..goblin
        };
        assert_eq!(at_once(&raised), Some(AtOnce::Smoke));
        let dummy = Lying {
            creature: DUMMY,
            table: GHOST_FLAG,
            ..goblin
        };
        assert_eq!(at_once(&dummy), Some(AtOnce::Hidden));
        for sparks in [
            Lying {
                table: GHOST_FLAG,
                ..goblin
            },
            Lying {
                vision: true,
                ..goblin
            },
            Lying {
                creature: CROW,
                ..goblin
            },
            Lying {
                falls: false,
                ..goblin
            },
            Lying {
                nature: Some(9),
                stoned: true,
                ..goblin
            },
        ] {
            assert_eq!(at_once(&sparks), Some(AtOnce::Sparks), "{sparks:?}");
        }
        // On lava or water, unless something keeps it.
        for kept in [
            Lying {
                kept: true,
                ..goblin
            },
            Lying {
                flags: LIES_ON,
                ..goblin
            },
            Lying {
                creature: KEPT_ON_LIQUIDS,
                ..goblin
            },
        ] {
            let on_lava = Lying {
                nature: Some(6),
                ..kept
            };
            assert_eq!(at_once(&on_lava), None, "{on_lava:?}");
        }
        assert_eq!(
            at_once(&Lying {
                stoned: true,
                ..goblin
            }),
            Some(AtOnce::Stone)
        );
    }

    #[test]
    fn an_exorcism_lays_the_undead_to_rest_below_its_chance() {
        // A value of 10 of (100, 100, 98): 100·10/110 + 0.5, the rolls 0 to 9.
        let params = [100.0, 100.0, 98.0];
        assert!(exorcised(10.0, params, 9) && !exorcised(10.0, params, 10));
        assert!(!exorcised(0.0, params, 0));
    }

    #[test]
    fn the_undead_rise_once_at_their_chance() {
        assert!(rises(48) && rises(143) && !rises(73) && !rises(32));
        assert!(burns_away(73) && burns_away(80));
        assert_eq!((chance(true, false), chance(false, false)), (90, 45));
        assert!(rolls(89, 90) && !rolls(90, 90));
        // A killer under a purple potion: none rises, whatever the roll.
        assert_eq!((chance(true, true), chance(false, true)), (0, 0));
        assert!(!rolls(0, chance(true, true)));
        // Seen: 139 of most health rose with 34, 69 and 46.
        assert_eq!([0, 1, 2].map(|roll| risen_health(139, roll)), [69, 46, 34]);
    }

    #[test]
    fn a_skeleton_warrior_loses_a_part_at_each_death_until_its_last() {
        // The whole warrior: its right arm, its left, or its head.
        assert_eq!(changes(32, [0, 2]), Some(113));
        assert_eq!(changes(32, [1, 0]), Some(116));
        assert_eq!(changes(32, [2, 1]), Some(112));
        // The headless an arm, an armless its head, then the other arm, and 115's is the last.
        assert_eq!(changes(112, [0, 0]), Some(114));
        assert_eq!(changes(112, [1, 0]), Some(117));
        // The headless's arm by a draw of two faces, the whole warrior's part by two of three.
        assert_eq!(change_faces(112), [2, 1]);
        assert_eq!(change_faces(32), [3, 3]);
        assert_eq!(changes(113, [2, 2]), Some(114));
        assert_eq!(changes(116, [2, 2]), Some(117));
        assert_eq!(changes(114, [0, 0]), Some(115));
        assert_eq!(changes(117, [0, 0]), Some(115));
        assert_eq!(changes(115, [0, 0]), None);
        assert_eq!(changes(48, [0, 0]), None);
        assert!(warrior(32) && warrior(115) && !warrior(131) && !warrior(118));
        // The changes that take the head throw it off; the arms' do not.
        assert!(loses_head(32, 112) && loses_head(113, 114) && loses_head(116, 117));
        assert!(!loses_head(32, 113) && !loses_head(112, 114) && !loses_head(114, 115));
        // An arm lost lets its hand's item go: the right's 13, the left's 12 (#3402).
        assert_eq!(
            (arm_lost(32, 113, 1), arm_lost(112, 114, 1)),
            (Some(13), Some(13))
        );
        assert_eq!(
            (arm_lost(32, 116, 0), arm_lost(112, 117, 0)),
            (Some(12), Some(12))
        );
        assert_eq!(
            (arm_lost(114, 115, 0), arm_lost(117, 115, 0)),
            (Some(12), Some(12))
        );
        assert_eq!(
            (arm_lost(114, 115, 1), arm_lost(117, 115, 1)),
            (Some(13), Some(13))
        );
        assert_eq!((arm_lost(32, 112, 0), arm_lost(113, 114, 0)), (None, None));
        assert_eq!(arm_lost(116, 117, 1), None);
    }

    #[test]
    fn the_class_5_bursts_burns_or_vanishes_at_its_last_death() {
        // The burst's colour by the gib set: the warriors' bones, the zombies' green.
        assert_eq!([32, 115, 36, 44, 48].map(gib_set), [3, 3, 1, 2, 0]);
        assert_eq!(end(32), End::Bursts);
        assert_eq!(end(115), End::Bursts);
        // The whole warrior alone bursts at its strike's switch with its head and its arms.
        assert!(bursts_whole(32));
        assert!(![112, 115, 117, 36, 48].into_iter().any(bursts_whole));
        assert_eq!(end(36), End::Bursts);
        assert_eq!(end(33), End::Bursts);
        assert_eq!(end(80), End::Burns);
        assert_eq!(end(143), End::Burns);
        // A mummy, a pirate and the skeleton warrior 131 of another model vanish.
        assert_eq!(end(44), End::Vanishes);
        assert_eq!(end(178), End::Vanishes);
        assert_eq!(end(131), End::Vanishes);
    }

    #[test]
    fn a_body_lies_and_is_destroyed_by_the_detail() {
        // Seen at the detail 2: the goblins', the thieves' and the wolves' bodies vanished at
        // 20.1 s and were destroyed at 25.0 s (#2501).
        assert_eq!([0, 1, 2].map(vanishes_after), [2.0, 5.0, 20.0]);
        assert_eq!([0, 1, 2].map(destroyed_after), [7.0, 10.0, 25.0]);
        assert!((0..=2).all(|detail| vanishes_after(detail) < destroyed_after(detail)));
    }

    /// Dice that answer `rolls` in turn, each below its `n`.
    struct Rolls(Vec<u32>);

    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = if self.0.is_empty() {
                0
            } else {
                self.0.remove(0)
            };
            roll.min(n.saturating_sub(1))
        }
    }

    /// Dice that count the numbers drawn of them.
    struct Counted(Rolls, u32);

    impl crate::spawning::Dice for Counted {
        fn below(&mut self, n: u32) -> u32 {
            self.1 += 1;
            self.0.below(n)
        }
    }

    #[test]
    fn the_dying_clip_is_rolled_as_the_originals() {
        // The slot and the count of the numbers drawn, the rolls given answering them in turn.
        let roll = |creature, rides, slots: &[u16], rolls: &[u32]| {
            let mut dice = Counted(Rolls(rolls.to_vec()), 0);
            let slot = dying_slot(creature, rides, |s| slots.contains(&s), &mut dice);
            (slot, dice.1)
        };
        let plain = [DYING_A, DYING_B];
        let flat = [DYING_A, DYING_B, DYING_FLAT];
        let others = [DYING_A, DYING_FLAT, 231];
        let death = crate::horses::DEATH;
        // Without a flat fall: 174 from a roll of 50 (`rand() % 100` of 49) up, else 173.
        assert_eq!(roll(76, false, &plain, &[49]), (DYING_B, 1));
        assert_eq!(roll(76, false, &plain, &[48]), (DYING_A, 1));
        // With one: 174 from 20 up, then five rolls of six fall flat, and on a coin's 1 one of
        // 229 to 233 where the model has it.
        assert_eq!(roll(1, false, &flat, &[19, 0]), (DYING_B, 2));
        assert_eq!(roll(1, false, &flat, &[18, 0]), (DYING_A, 2));
        assert_eq!(roll(1, false, &flat, &[19, 3, 0]), (DYING_FLAT, 3));
        assert_eq!(roll(1, false, &flat, &[0, 5, 1, 2]), (DYING_FLAT, 4));
        assert_eq!(roll(1, false, &others, &[0, 5, 1, 2]), (231, 4));
        assert_eq!(roll(1, false, &others, &[0, 5, 0, 2]), (DYING_FLAT, 3));
        // A 174 the model lacks is 173 and passes by the flat fall.
        assert_eq!(
            roll(1, false, &[DYING_A, DYING_FLAT], &[99, 5]),
            (DYING_A, 1)
        );
        // A rider takes its death where its model has it, which passes by the flat fall, else
        // 173, which does not.
        let mounted = [death, DYING_A, DYING_B, DYING_FLAT];
        assert_eq!(roll(76, true, &mounted, &[99, 5]), (death, 1));
        assert_eq!(roll(76, true, &flat, &[99, 5, 0]), (DYING_FLAT, 3));
        assert_eq!(roll(76, true, &flat, &[99, 0]), (DYING_A, 2));
        assert_eq!(roll(76, true, &plain, &[99]), (DYING_A, 1));
        // The types 140 to 146 draw a coin whatever came before, and on 1 fall flat where they
        // have it.
        assert_eq!(roll(140, false, &flat, &[0, 0, 1]), (DYING_FLAT, 3));
        assert_eq!(roll(140, false, &flat, &[0, 0, 0]), (DYING_A, 3));
        assert_eq!(
            roll(146, false, &[DYING_A, DYING_FLAT], &[99, 1]),
            (DYING_FLAT, 2)
        );
        assert_eq!(
            roll(143, true, &[death, DYING_FLAT], &[0, 1]),
            (DYING_FLAT, 2)
        );
        assert_eq!(roll(140, false, &plain, &[99, 1]), (DYING_B, 2));
        assert_eq!(roll(139, false, &flat, &[0, 0, 1]), (DYING_A, 2));
        assert_eq!(roll(147, false, &flat, &[0, 0, 1]), (DYING_A, 2));
        // A model with no 173 still gives 173, which plays nothing.
        assert_eq!(roll(76, false, &[], &[99]), (DYING_A, 1));
    }

    #[test]
    fn a_death_in_a_dying_clip_is_asked_none() {
        // A rider's death, 173, 174 and the flat falls 228 to 233 (`0x53EF2A`).
        for slot in [168, 173, 174, 228, 229, 233] {
            assert!(dying(slot), "{slot}");
        }
        for slot in [0, 167, 169, 172, 175, 227, 234] {
            assert!(!dying(slot), "{slot}");
        }
    }

    #[test]
    fn a_death_beside_a_soulcatcher_has_its_stamp_put_back() {
        // Seen at the detail 2: the goblin warriors killed beside it vanished 2.12 s after their
        // deaths (#3076).
        assert_eq!([0, 1, 2].map(soulcatcher_back), [1.0, 3.0, 18.0]);
        let vanish = [0, 1, 2].map(|detail| vanishes_after(detail) - soulcatcher_back(detail));
        let destroy = [0, 1, 2].map(|detail| destroyed_after(detail) - soulcatcher_back(detail));
        assert_eq!((vanish, destroy), ([1.0, 2.0, 2.0], [6.0, 7.0, 7.0]));
        // A goblin warrior of the size 50 within 550, not at it.
        assert!(beside_soulcatcher(549.9, 50.0));
        assert!(!beside_soulcatcher(550.0, 50.0));
        assert!(beside_soulcatcher(560.0, 80.0));
    }

    #[test]
    fn a_magic_skeleton_drains_a_lower_killer() {
        // A hero of level 1 at 119 health, a skeleton of level 5: (25/21 − 1) of it.
        assert_eq!(drained(48, 5, 1, 119), 22);
        assert_eq!(drained(48, 5, 5, 119), 0);
        assert_eq!(drained(142, 5, 1, 119), 0);
        assert_eq!(drained(48, 100, 1, 119), 59);
        assert_eq!(drained(48, 5, 1, 10), 0);
    }
}
