//! The spells' cast and their objects (docs/re/arts.md, "The spells' cast", "The objects'
//! systems", "The objects' actions", "The Mage's spells", "The Seraphim's spells"; #672, #872 to
//! #874): the clip that a spell plays, the share of it at which the spell acts, the fireball's
//! flight, the effects that an object's action 6 gives, the healing's health, and the objects
//! that strike about themselves once a second. A spell's damages are the bolts' of its
//! record ([`crate::arts::bolt_damages`]) by the caster's spells' multipliers
//! ([`crate::fight::Combat::spells`]), and its regeneration starts as it acts.
//!
//! Also the rest of the heroes' spells (docs/re/arts.md, "The Mage's other spells", "The Wood
//! Elf's spells", "The Dwarf's spells", "The Daemon's spells"): their objects' numbers, places,
//! reaches and times, the tests of what they take, the effects they give, the skins that the
//! spells draw over their bearers and the visions' looks, the spells that the game makes
//! ([`MADE`]), those that an effect of their own locks ([`locked_by`]) and those whose objects
//! ask their target's magic defence ([`warded`]).

use opensacred_data::tables::Spell;

use crate::fight::{Effect, Rank, to_f32};

/// The Mage's spells: the stone skin, `STEINHAUT`; the fireball, `FEUERBALL`, his first; the
/// healing, `HEILKRAFT`; and the regeneration, `REIKI`.
pub const STONE_SKIN: u16 = 2;
pub const FIREBALL: u16 = 5;
pub const HEALING: u16 = 7;
pub const REIKI: u16 = 32;

/// The Seraphim's striking spells: the lightning, `BLITZ_SERA`; the holy light,
/// `HIMMELSLEUCHTEN`; the blades of light, `LICHTKLINGEN`; and the light, `LICHT`.
pub const LIGHTNING: u16 = 13;
pub const HOLY_LIGHT: u16 = 15;
pub const BLADES_OF_LIGHT: u16 = 17;
pub const LIGHT: u16 = 20;

/// The Seraphim's strengthening spells: the crusader's strength, `GLAUBENSSTAERKE`, and the
/// holy shield, `LICHTSCHILD`.
pub const CRUSADERS_STRENGTH: u16 = 21;
pub const HOLY_SHIELD: u16 = 22;

/// The Seraphim's holding spells: the irritation, `IRRITATION`, and the conversion,
/// `BEKEHRUNG`.
pub const IRRITATION: u16 = 18;
pub const CONVERSION: u16 = 19;

/// The Mage's attacking spells: the fire spiral, `FEUERSPIRALE`, and the purgatory, `FEGEFEUER`;
/// the others stand below ([`METEORS`]).
pub const SPIRAL: u16 = 11;
pub const PURGATORY: u16 = 23;
/// The Mage's other spells: the teleport, `PHASEN`; the water form, `WASSERFORM`; the flesh to
/// stone, `FLEISCHSTEIN`; and the ring of frost, `FROSTRING`.
pub const TELEPORT: u16 = 1;
pub const WATER_FORM: u16 = 4;
pub const STONE: u16 = 25;
pub const FROST_RING: u16 = 35;
/// The Mage's banishing circle (`BANNKREIS`, `0x522DE3`).
pub const BANISHING: u16 = 16;

/// The Wood Elf's summoning of her unicorn (`SUMMONBEAR`, `0x523413`), its creature's level held
/// by the game's `followers::MOST_LEVEL`.
pub const SUMMON: u16 = 3;

/// The creature type that a summoning makes for a caster of type `kind` (`0x426F60`): the
/// unicorn 72 for the Wood Elf (5), the wolf 588 for the Vampiress (6 and 7), else 545.
pub fn summoned(kind: u32) -> u32 {
    match kind {
        5 => 72,
        6 | 7 => 588,
        _ => 545,
    }
}

/// The Wood Elf's changeling (`MOUSE`, `0x525C8C`): the creatures it changes stand within a
/// squared 32,000 of her (`0x600730`), the first 20; each turns into one of 14 animals at random
/// (`0x795E20`): a rabbit, three pigs, three deer, a sheep and six chickens.
pub const CHANGELING: u16 = 36;
pub const CHANGES_WITHIN: f32 = 178.885;
pub const CHANGES_MOST: usize = 20;
pub const ANIMALS: [u32; 14] = [
    516, 520, 521, 522, 531, 532, 533, 544, 560, 561, 562, 563, 565, 566,
];
/// A boss's level's factor in the changeling's test (`0x795E20`).
const CHANGES_BOSS: f32 = 1.3;

/// Whether the changeling at the level `level` of the Wood Elf of level `hero` changes a
/// creature of `Creature.pak` class `class`, of a big type or not, of the level `creature`, of
/// the rank `rank` (`0x525C8C`, `0x795E20`): of no big type nor the class 10, its level, a
/// boss's times 1.3 truncated (`0x525DCE`), below `0.4·l + 5·L`.
pub fn changes(class: u8, big: bool, creature: u32, rank: Rank, hero: u32, level: u32) -> bool {
    let creature = if rank == Rank::Boss {
        (to_f32(creature) * CHANGES_BOSS).trunc()
    } else {
        to_f32(creature)
    };
    class != 10 && !big && creature < 0.4 * to_f32(hero) + 5.0 * to_f32(level)
}

/// How long the changeling of `spell` at the level `level` keeps a creature of the rank `rank`
/// changed (`0x795E20`): `v₀` seconds, a third for a boss or a champion.
pub fn changed_seconds(spell: &Spell, level: u32, rank: Rank) -> f32 {
    let seconds = to_f32(value(spell, 0, level));
    if matches!(rank, Rank::Boss | Rank::Champion) {
        seconds / 3.0
    } else {
        seconds
    }
}

/// The Wood Elf's spells: the speed, the bubble, the thorns, the plant cage, the lost souls and
/// the plants' healing.
pub const SPEED: u16 = 37;
pub const BUBBLE: u16 = 38;
pub const THORNS: u16 = 39;
pub const CAGE: u16 = 40;
pub const SOULS: u16 = 41;
pub const PLANT_HEAL: u16 = 42;

/// The bubble (`0x798380`, `0x5AC138`): its speed, its time (its controlled animation's
/// length, **hypothesis**: its clip `FX_C_IDLE_BH`'s 7.35 s, #2128), how often and how near it
/// strikes, and its burst's reach and factor (906, `0x5AEE99`), which an arrow coming on it
/// makes (`0x5BD149`–`0x5BD180`), not a cell that stops it.
pub const BUBBLE_COURSE: (f32, f32, f32) = (100.0, 7.35, 25.0);
pub const BUBBLE_BEAT: f32 = 0.5;
pub const BURST: (f32, f32) = (300.0, 2.0);
/// The thorns about their centre along each axis, and their reach (`0x5260CB`, `0x5ADBCF`).
pub const THORNS_SCATTER: u32 = 75;
pub const THORNS_REACH: f32 = 50.0;
/// A thorn rises for a second before it stands and sinks for one after, striking the while
/// (`0x798E50`: its rise from −3 to 0 and back at 3 a second); a creature's stands 3 s whatever
/// its level (`0x799640`, its owner not a player).
pub const THORN_RISES: f32 = 1.0;
pub const CREATURE_THORNS: f32 = 3.0;
/// How long a creature's flesh to stone or plant cage holds its target, whatever its level: the
/// hold's action 7 gives a caster above the id 16 3 s (`0x5B5CC8`), as their sights live (822,
/// `0x786120`; 849, `0x79A610`).
pub const CREATURE_HOLDS: u32 = 3;
/// Every fifth thorn of a cast plays `HELF_PFLANZENKONTROLLE` at its place, from the first
/// (`0x52632A`, `0x4D309E`).
pub const THORNS_SOUNDED: u32 = 5;
pub const THORNS_SOUND: u32 = 2061;
/// The souls about the Wood Elf (`0x5268E5`, `0x79D310`, `0x5AEAC4`): their distance from her
/// along the world's sin and cos of their angles; their first angle, their speed and their reach
/// stand below ([`SOULS_ANGLE`]).
pub const SOULS_FROM: f32 = 50.0;
/// How fast a soul's heading turns toward its target, in radians a second (`+0xE0`, `0x5A8204`);
/// it heads straight up at its start (the FX event `0x4A`, `0x5A4D2D`).
pub const SOULS_TURN: f32 = 3.0;
/// The souls' first angle, their speed and their reach.
pub const SOULS_ANGLE: f32 = 2.6416;
pub const SOULS_SPEED: f32 = 150.0;
pub const SOULS_REACH: f32 = 20.0;

/// The effect that holds a creature, its time's factor 0 (`0x583485`, `0x537160`).
pub const HELD: u32 = 15;
/// The teleport's step along its line, in world units, and when it puts the caster at its end,
/// in seconds over the cast's rate (`0x522742`, the system `0x771410`).
pub const TELEPORT_STEP: f32 = 10.0;
pub const TELEPORT_TIME: f32 = 3.35;
/// The water form's overlay: the 2 s of its state 3 after its value 0 (`0x44A520`).
pub const WATER_AFTER: f32 = 2.0;
/// The ring of frost's eight objects about the caster: their distance along the world's sin and
/// cos of their angles, the first's angle off π and the steps between them, their reach with the
/// creature's size, and their life (`0x52555A`, `0x5ACA87`).
pub const FROST_FROM: f32 = 170.0;
pub const FROST_ANGLE: f32 = std::f32::consts::PI - 0.5;
pub const FROST_STEP: f32 = std::f32::consts::FRAC_PI_4;
pub const FROST_REACH: f32 = 60.0;
pub const FROST_LIFE: f32 = 25.0;

/// The place on the ground of the ring of frost's `k`th object about its caster's `here`
/// (`0x52555A`): [`FROST_FROM`] off along the world's sin and cos of its angle, the caster's place
/// and the offset summed and the sum truncated as `_ftol` truncates it, so floored at the world's
/// places, all positive (`0x52559F` to `0x5255B4`, #4077).
pub fn frost_place(here: [f32; 2], k: u8) -> [f32; 2] {
    let angle = FROST_ANGLE + FROST_STEP * f32::from(k);
    [
        (here[0] + FROST_FROM * angle.sin()).trunc(),
        (here[1] + FROST_FROM * angle.cos()).trunc(),
    ]
}

/// The place on the ground of the banishing circle's `index`th rune about its caster's `centre`
/// (`0x522DE3`; docs/re/effects.md, "The banishing circle's runes"): [`RUNES_FROM`] off along the
/// world's sin and cos of its angle (`crate::particles::RUNES_START`, `RUNES_APART`), the sum
/// truncated as `_ftol` truncates it, as [`frost_place`]'s.
pub fn rune_place(centre: [f32; 2], index: u8) -> [f32; 2] {
    let angle = crate::particles::RUNES_START + crate::particles::RUNES_APART * f32::from(index);
    [
        (centre[0] + RUNES_FROM * angle.sin()).trunc(),
        (centre[1] + RUNES_FROM * angle.cos()).trunc(),
    ]
}

/// How long the ring of frost's zone slows a creature that stands in it, given again while it
/// stays (`0x59F960`, `0x5941A0`).
pub const FROST_SLOWS_FOR: f32 = 1.0;

/// The time's factor that the ring of frost's zone at the level `level` gives a creature of the
/// level `creature`, a boss or not, of the class 10 or not (`0x59F960`, the effect 15):
/// `clamp(M/(15·L), 0.3, 0.8)`, `M` doubled for a boss and again for the class 10, before the
/// clamp.
pub fn frost_slow(level: u32, creature: u32, boss: bool, class10: bool) -> f32 {
    let mut m = to_f32(creature);
    if boss {
        m *= 2.0;
    }
    if class10 {
        m *= 2.0;
    }
    (m / (15.0 * to_f32(level.max(1)))).clamp(0.3, 0.8)
}
/// The Mage's other attacking spells: the hail of meteors, `METEORITENHAGEL`; the whirlwind,
/// `WIRBELWIND`; the chain lightning, `BLITZSCHLAG`; and the ice splinters, `EISSPLITTER`.
pub const METEORS: u16 = 26;
pub const WHIRLWIND: u16 = 29;
pub const CHAIN: u16 = 33;
pub const SPLINTERS: u16 = 34;

/// The fire spiral's five flames (`0x523EDA`, `0x5A6B1E`): their angle's speed in radians a
/// second, how fast their radius's growth `v` rises to its most, and their reach with the
/// creature's size.
pub const SPIRAL_FLAMES: u8 = 5;
pub const SPIRAL_TURNS: f32 = 3.054;
pub const SPIRAL_GROWS: f32 = 150.0;
pub const SPIRAL_MOST: f32 = 175.0;
pub const SPIRAL_REACH: f32 = 50.0;
/// The seconds a creature's fire spiral emits its flames, whatever its record's value
/// (`0x775DF0`, `+0xA9`); the hero's emits for its value 0 at its level. Each flame's object then
/// lives on while its last flames burn out ([`crate::particles::FIRE_CIRCLE_LIVES`]).
pub const SPIRAL_CREATURE_SECONDS: f32 = 3.0;
/// The purgatory's speed (`0x5A780B`), in the effects' frame, which its flight brings to the
/// ground (`0x5A79D0`; docs/re/effects.md, "The frames of the offsets about a point"); it looks
/// for a creature as far as the hell disk does and strikes one as near ([`DISK_LOOKS`],
/// [`DISK_REACH`]).
pub const PURGATORY_SPEED: f32 = 40.0;
/// The meteors (`0x524A83`, `0x7866C0`): how far from the point each lands along each axis, its
/// most wait in milliseconds, its fall's time, and its reach with the creature's size.
pub const METEOR_SCATTER: i32 = 120;
pub const METEOR_WAIT: u32 = 800;
pub const METEOR_FALLS: f32 = 0.625;
pub const METEOR_REACH: f32 = 65.0;
/// The whirlwinds' speed and time, and the splinters' (`0x78A170`, `0x78D640`), with their
/// reaches: the whirlwind's time is its puffs', and it flies on while the last of them lives
/// ([`crate::particles::WINDSTRIKE_LIVES`]); the splinters fly one update past theirs.
pub const WHIRLWIND_COURSE: (f32, f32, f32) = (200.0, 2.0, 50.0);
pub const SPLINTERS_COURSE: (f32, f32, f32) = (150.0, 3.0, 40.0);
/// The zones (`0xAD2530`): the reach of a zone's record, below which a cell's difference from
/// the zone's along each axis stands it in the zone ([`in_zone`]); and how far beyond its place a
/// creature that the banishing circle takes runs away from its centre (`0x539F60`), with its
/// runes' distance about the caster.
pub const ZONE_REACH: i32 = 5;
pub const BANISHED_RUNS: f32 = 700.0;
pub const RUNES_FROM: f32 = 200.0;

/// Whether the cell `cell` stands in the zone about the cell `zone`, the banishing circle's, the
/// ring of frost's or the fog's: its difference from it along each axis below the reach, so
/// within 4 cells, 9 by 9 cells (the unsigned tests `jae` of the cast `0x59FB43`, of a step
/// `0x597309`, and of the effects' remover `0x5876F6` and `0x586E49`).
pub fn in_zone((x, y): (i32, i32), (zx, zy): (i32, i32)) -> bool {
    (x - zx).abs() < ZONE_REACH && (y - zy).abs() < ZONE_REACH
}

/// Whether the banishing circle at the level `level` takes at its cast a creature of the level
/// `creature`, a boss or a champion (`proof`) or not (`0x522DE3`, `0x59F960`): neither, its level
/// at most `5·L + 3`; one that steps into it later it takes whatever its level (`0x5941A0`).
pub fn banishes(level: u32, creature: u32, proof: bool) -> bool {
    !proof && creature <= 5 * level + 3
}

/// Where a creature at `here` that the banishing circle about `centre` takes runs (`0x539F60`), at
/// its cast and at each cell it steps onto within it: 700 beyond its place away from the centre,
/// along the line (or along x from the centre itself), where the original's line, the cells'
/// difference, reads its negative parts as unsigned and is reversed at a step
/// (docs/decisions/arts.md, "Banished run away from the circle's centre").
pub fn banished_to([x, y]: [f32; 2], [cx, cy]: [f32; 2]) -> [f32; 2] {
    let (dx, dy) = (x - cx, y - cy);
    let d = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = if d > f32::EPSILON {
        (dx / d, dy / d)
    } else {
        (1.0, 0.0)
    };
    [x + ux * BANISHED_RUNS, y + uy * BANISHED_RUNS]
}

/// A boss's level's factor in the whirlwind's test of a creature it knocks back (`0x5AD135`)
/// and in the choir's slowing ([`choir_slows`]).
const BOSS_LEVEL: f32 = 1.3;

/// How far the whirlwind of `spell` at the level `level` knocks a creature back, and the level
/// below which it does, its caster of the level `caster` (`0x5AD135`): `⌊v₁·f⌋`, and
/// `5·L + 0.4·l`.
pub fn whirlwind_knocks(spell: &Spell, level: u32, caster: u32) -> (f32, f32) {
    let left = to_f32(value(spell, 1, level));
    (left, 5.0 * to_f32(level) + 0.4 * to_f32(caster))
}

/// Whether a whirlwind whose test's level is `below` knocks back a creature of the level
/// `level`, a boss or not, of a big type or not (`0x5AD135`): its level, a boss's times 1.3
/// truncated (#4076), below it, and no big type; the event of the kind 3 comes before the
/// strike's.
pub fn whirlwind_knocks_back(below: f32, level: u32, boss: bool, big: bool) -> bool {
    let level = if boss {
        narrow((f64::from(level) * f64::from(BOSS_LEVEL)).trunc())
    } else {
        to_f32(level)
    };
    !big && level < below
}
/// How long the chain lightning waits before it leaps on, and how far it looks (`0x77E2A0`,
/// `0x5B46CA`).
pub const CHAIN_LEAPS: f32 = 0.2;
pub const CHAIN_LOOKS: f32 = 316.2;

/// The chain lightning's next target as it leaps on, of `foes`, each a living foe of its caster
/// on its level with its distance on the ground from the last it struck, that one and its caster
/// left out: the nearest within [`CHAIN_LOOKS`], none once no strike is `left` (`0x526CAA`,
/// `0x5B46CA`).
pub fn chain_next<T>(left: u32, foes: impl IntoIterator<Item = (T, f32)>) -> Option<T> {
    if left == 0 {
        return None;
    }
    foes.into_iter()
        .filter(|&(_, distance)| distance < CHAIN_LOOKS)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(foe, _)| foe)
}

/// How far from the Dwarf a follower takes his war cry's sign too (`0x5165E4`).
pub const WAR_CRY_SIGN_WITHIN: f32 = 500.0;

/// The Dwarf's war cry's `effects` as a follower takes them anew: each at half the second's
/// value, for as long and keyed alike (`0x5163BC` to `0x5165E4`, the values `0x516582`–
/// `0x5165C7`; docs/re/arts.md, "The Dwarf's", #3431).
pub fn war_cry_shared(effects: &[(Effect, f32)]) -> Vec<(Effect, f32)> {
    let half = effects.get(1).map_or(0.0, |(second, _)| second.value * 0.5);
    effects
        .iter()
        .map(|&(effect, seconds)| {
            (
                Effect {
                    value: half,
                    ..effect
                },
                seconds,
            )
        })
        .collect()
}

/// Whether a follower `distance` from the Dwarf on the ground takes his war cry's sign as well
/// as its effects: within [`WAR_CRY_SIGN_WITHIN`] (`0x5165E4`).
pub fn war_cry_signed(distance: f32) -> bool {
    distance < WAR_CRY_SIGN_WITHIN
}

/// The fire spiral's flame's radius about its centre, `grown` its growth of [`SPIRAL_GROWS`] a
/// second and `angle` its angle (`0x5A6B1E`): `(v/175)·(80 + 40·cos a)`, `v` the growth taken
/// whole and held to [`SPIRAL_MOST`] (`0x775A70`), in the effects' frame, whose flight takes it
/// to the ground (docs/re/effects.md, "The fire spiral").
pub fn spiral_radius(grown: f32, angle: f32) -> f32 {
    grown.floor().min(SPIRAL_MOST) / SPIRAL_MOST * (80.0 + 40.0 * angle.cos())
}

/// How many objects of `spell` at the level `level` (`0x4D26E0`, the factor 1): the meteors' and
/// the splinters' ratio of their values 0 and 1, the whirlwind's value 0, each from 1 to 20.
pub fn count(spell: &Spell, level: u32) -> u32 {
    let n = match spell.id {
        METEORS | SPLINTERS => ratio(spell, 0, 1, level),
        // The thorns' and the souls' value 0 over their value 2, held at 10 and 8.
        THORNS | SOULS => ratio(spell, 0, 2, level),
        // A cage for five of the value 0's seconds (`0x52634B`).
        CAGE => value(spell, 0, level).min(20) / 5,
        _ => value(spell, 0, level),
    };
    n.clamp(1, 20)
}

/// The angles off the line to the aim of the `n` whirlwinds (`0x524EA2`): `−0.05·n + 0.1·i` for
/// `i` from 1 to `n`; and of the `n` splinters at the distance `d` to the aim, held from 50 to
/// 300 (`0x5259F4` to `0x525B62`): `(15/d)·(i + 1 − n/2)` for `i` from 0, one more toward the
/// turn's side than away from it where `n` is even. The original takes both in the models'
/// frame, `d` too (docs/re/effects.md, "The frames of the offsets about a point").
pub fn fan(spell: u16, n: u32, distance: f32) -> Vec<f32> {
    match spell {
        WHIRLWIND => (1..=n)
            .map(|i| -0.05 * to_f32(n) + 0.1 * to_f32(i))
            .collect(),
        _ => {
            let step = 15.0 / distance.clamp(50.0, 300.0);
            (0..n)
                .map(|i| step * (to_f32(i) + 1.0 - to_f32(n) / 2.0))
                .collect()
        }
    }
}

/// The point that the teleport takes its caster to (`0x5228F0` to `0x522A98`): along the line
/// from `from` to `to` in steps of [`TELEPORT_STEP`], at most `points` of them, while each point
/// may be passed (`passes`), the last on which it may stand (`stands`); a caster stopping before
/// it passes `to`. `from` itself where none is.
pub fn teleport(
    from: [f32; 2],
    to: [f32; 2],
    points: u32,
    passes: impl Fn([f32; 2]) -> bool,
    stands: impl Fn([f32; 2]) -> bool,
) -> [f32; 2] {
    teleport_steps(from, to, (points, true), passes, stands)
}

/// The point that the teleport takes a caster that is no player to, which the point `to` does
/// not stop (`0x522A7E`): as [`teleport`], on past `to` along its line as far as its `points`.
pub fn teleport_through(
    from: [f32; 2],
    to: [f32; 2],
    points: u32,
    passes: impl Fn([f32; 2]) -> bool,
    stands: impl Fn([f32; 2]) -> bool,
) -> [f32; 2] {
    teleport_steps(from, to, (points, false), passes, stands)
}

/// The teleport's steps from `from` toward `to`, at most `points`, stopped before passing `to`
/// where `stops`.
fn teleport_steps(
    from: [f32; 2],
    to: [f32; 2],
    (points, stops): (u32, bool),
    passes: impl Fn([f32; 2]) -> bool,
    stands: impl Fn([f32; 2]) -> bool,
) -> [f32; 2] {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy);
    if length < 1e-7 {
        return from;
    }
    let step = [
        (TELEPORT_STEP * dx / length).trunc(),
        (TELEPORT_STEP * dy / length).trunc(),
    ];
    let mut last = from;
    for i in 0..points {
        let k = to_f32(i);
        let point = [from[0] + step[0] * k, from[1] + step[1] * k];
        let along = (point[0] - from[0]).hypot(point[1] - from[1]);
        if (stops && along > length) || !passes(point) {
            break;
        }
        if stands(point) {
            last = point;
        }
    }
    last
}

/// The Mage's skins and shields: the fire skin, `FLAMMENHAUT`; the quickening, `KATARAKT`; and
/// the gust, `WINDBOE`; the others stand below ([`SHIELD_WALL`]).
pub const FIRE_SKIN: u16 = 24;
pub const QUICKENING: u16 = 27;
pub const GUST: u16 = 28;

/// Whether the gust's object of a spell of the level `spell` disarms a creature of the level
/// `level` that it strikes at a beat (`0x5ACFEF`–`0x5AD050`, the event `0x112`, `0x4E9900`):
/// surely where the spell's level is 0 or above the creature's by
/// more than 3, else where `R(0, n)` falls on 0, `n = 3·(M − L + 6)`.
pub fn gust_disarms(spell: u32, level: u32, dice: &mut impl crate::spawning::Dice) -> bool {
    if spell == 0 || spell > level + 3 {
        return true;
    }
    let n = 3 * (level + 6 - spell);
    dice.below(n + 1) == 0
}
/// The Mage's other shields: the shield wall, `SCHILDWALL`, and the mana's spring, `AUE`.
pub const SHIELD_WALL: u16 = 30;
pub const SPRING: u16 = 31;

/// The skin of lava that the fire skin's action 6 gives its bearer (`0x78BE10`: the data 10 and
/// the texture `A_LAVA00`), its overlay state (the event `0x109`, the creature's `+0x60`), which
/// runs for the action's seconds (`+0x68`, `0x44A520`).
pub const LAVA_SKIN_STATE: u8 = 10;
pub const LAVA_SKIN_TEXTURE: &str = "A_LAVA00";
/// The flesh to stone's overlay state (the stone's action 7, its event `0x109`) and its
/// texture, the stone's item type 5095's (`FREEZE_STONE01`); and its sight's model (822,
/// `cParticleSystem_stoned`, `freeze_stone.grn`), drawn in that texture about the held
/// creature's feet at its own size, turned about the upright at random.
pub const STONED_STATE: u8 = 9;
pub const STONED_TEXTURE: &str = "FREEZE_STONE01";
pub const STONED_MODEL: &str = "FREEZE_STONE.GRN";

/// The emerging glow's seconds of rising, at 0.3 a second to 1, and of falling, at 0.2 a second
/// to 0 (`0x44A520`'s case 13; docs/re/effects.md, "The emerging glow", #3074).
pub const EMERGING_RISES: f32 = 1.0 / 0.3;
pub const EMERGING_FALLS: f32 = 1.0 / 0.2;

/// The level of the emerging glow over a creature that `CreateNPC`'s `0x8D` made, `seconds` after
/// its making, and whether it is still in its first phase, in which its model is not drawn
/// (`0x44A520`, `0x44ADA7`): rising by 0.3 a second to 1 over [`EMERGING_RISES`], then falling by
/// 0.2 a second to 0 over [`EMERGING_FALLS`]; its grey `⌊255·level⌋` of 255. It takes any
/// seconds, a frame's (docs/decisions/drawing.md, "Emerging glow by the frame").
pub fn emerging_glow(seconds: f32) -> (f32, bool) {
    let rises = seconds < EMERGING_RISES;
    let level = if rises {
        0.3 * seconds
    } else {
        (1.0 - 0.2 * (seconds - EMERGING_RISES)).max(0.0)
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 0 to 255, truncated as `_ftol` does"
    )]
    let grey = (255.0 * level.clamp(0.0, 1.0)) as u8;
    (f32::from(grey) / 255.0, rises)
}

/// The grey by which the skin of lava's pass adds its texture over its bearer's model at `left`
/// seconds still to run (`0x44AD7B`): `128 + 64·sin(4·left)` truncated, of 255, so that it pulses
/// between a quarter and three quarters about every 1.6 s.
pub fn lava_skin_grey(left: f32) -> f32 {
    let grey = (left * 4.0).sin() * 64.0 + 128.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 64 to 192, truncated as `__ftol` does"
    )]
    let grey = grey as u8;
    f32::from(grey) / 255.0
}

/// The skins that the buffs' strikes of light ask as they give their effects (their action 6's
/// event `0x109`; docs/re/effects.md, "The light strikes"), for the seconds of their value 0: the
/// crusader's strength's state 6, its bearer's model drawn again in `FX_CROSS` by its coordinates
/// times 3 (`0x44AD29`, `0x40CD30`); the stone skin's state 7, drawn again in `FX_MULTITEXGLOW01`
/// by its coordinates scrolled by 0.05 a second of the real clock along both (`0x44ACAA`,
/// `0x40CA20`), then its state 8 for 2 s more; and the quickening's state 10, the skin of lava's
/// draw in `FX_SPEEDUP`.
pub const CROSS_SKIN_STATE: u8 = 6;
pub const CROSS_SKIN_TEXTURE: &str = "FX_CROSS";
pub const CROSS_SKIN_SCALE: f32 = 3.0;
pub const GLOW_SKIN_STATE: u8 = 7;
pub const GLOW_SKIN_TEXTURE: &str = "FX_MULTITEXGLOW01";
pub const GLOW_SKIN_SCROLL: f32 = 0.05;
pub const SPEED_SKIN_TEXTURE: &str = "FX_SPEEDUP";
pub const SKIN_BLINK: f32 = 2.0;

/// The water form's state 1 and its texture (`0x44AB44`, `0x40BD70`): its bearer's model drawn
/// instead, lit, its depth written, blended by its alpha with the alpha test on, in
/// `GRN_SHADETEXTURE02` (64 × 1, white, its alpha from 0 at its ends to 136 in its middle) taken
/// by its vertices' normals in the model's frame as its texture's coordinates; then the state 3
/// for 2 s, that look and the plain model in turns ([`skin_shows`]).
pub const WATER_SKIN_STATE: u8 = 1;
pub const WATER_SKIN_TEXTURE: &str = "GRN_SHADETEXTURE02";

/// The types that the creature maker marks as visions (the object's `+0x14` bit `0x200000`,
/// `0x52E2E2`–`0x52E2F0`; #2519): Valor's ghost 223 and the Daemon's vision 707
/// (`TYPE_NPC_DAEMONIN_VISION`), whose model the draw shows only as a vision's look ([`vision`]),
/// never plain.
pub const VISIONS: [u32; 2] = [223, 707];

/// The vision's texture of a creature of the type `creature` (`0x44A9D0`, its table `0x44B1B8`):
/// the types 223, 322, 224 and 707 take the state 22, its style 7 in a game of one player (the
/// modes' bit 8, which every start script's `InfoPlayer` 23 sets, `0x4AEA16`), the gold
/// `fx_multiTexBase06`; any other the state 23, the style 8, the red `fx_multiTexBase03`.
pub fn vision(creature: u32) -> &'static str {
    if [223, 322, 224, 707].contains(&creature) {
        "fx_multiTexBase06"
    } else {
        "fx_multiTexBase03"
    }
}

/// The vision's textures in which the items fastened to the Daemon are drawn while one of the
/// Daemon's forms holds, by the form's art, in the order of the answers 1 to 4 to the query `0x4D`
/// (`0x55D260`): the state 15 (`0x44AEC9`), the visions' draw `0x40C320` of the styles 3, 2, 5 and
/// 4 (`cGranny +0xEC`, `+0xE8`, `+0xF8` and `+0xF0`); docs/re/effects.md, "The overlay on what a
/// creature holds".
pub const FORM_ITEM_LOOKS: [(u16, &str); 4] = [
    (1098, "GRN_SHADETEXTURE07"),
    (1099, "GRN_SHADETEXTURE06"),
    (1097, "GRN_SHADETEXTURE09"),
    (1100, "GRN_SHADETEXTURE08"),
];

/// The grey of a vision's model at `ms` milliseconds of the real clock, every vision's alike
/// (`0x40C320`, the floats `0x8907BC`–`0x8907C8`): `⌊127.9·(1.75 − 0.25·sin(0.004·ms))⌋`, of 255,
/// so that it pulses between 191 and 255 about every 1.57 s.
pub fn vision_grey(ms: f64) -> f32 {
    let grey = 127.9 * (1.75 - 0.25 * (0.004 * ms).sin());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 191 to 255, truncated as `__ftol` does"
    )]
    let grey = grey as u8;
    f32::from(grey) / 255.0
}

/// The grey by which the crusader's crosses are added over their bearer's model at `ms`
/// milliseconds of the real clock (`0x44AD29`): `50·(1 + sin(0.007·ms))` truncated, of 255, so
/// that it pulses between none and 100 about every 0.9 s.
pub fn cross_skin_grey(ms: f64) -> f32 {
    let grey = (ms * 0.007).sin().mul_add(50.0, 50.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 0 to 100, truncated as `__ftol` does"
    )]
    let grey = grey as u8;
    f32::from(grey) / 255.0
}

/// Whether a skin that blinks out (the stone skin's state 8, the water form's 3) shows at `left`
/// seconds still to run of its 2 s: `⌊5·left⌋` odd, so that it comes and goes every 0.2 s
/// (`0x44A9D0`).
pub fn skin_shows(left: f32) -> bool {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a count of fifths of a second below 10, truncated as `__ftol` does"
    )]
    let fifths = (left * 5.0) as u8;
    fifths % 2 == 1
}

/// The Dwarf's spells: the greed, the mines, the burrowing, the dwarven armour and the dwarven
/// steel.
pub const GREED: u16 = 55;
pub const MINES: u16 = 56;
pub const BURROWING: u16 = 57;
pub const ARMOUR: u16 = 58;
pub const STEEL: u16 = 59;

/// The Daemon's spells: the hell disk, the call of death, the force of hell, the hellfire, the
/// tentacles, the choir and the fear.
pub const DISK: u16 = 60;
pub const DOOM: u16 = 62;
pub const FORCE: u16 = 63;
pub const HELLFIRE: u16 = 64;
pub const TENTACLES: u16 = 65;
pub const CHOIR: u16 = 66;
pub const FEAR: u16 = 67;

/// Whether the objects of the spell or the art `key` ask their target's magic defence before they
/// strike it (`0x561860`, the sets' M17, #2277; docs/re/fight.md, "The rare effects"): the
/// objects' strikes of `0x5ABD80` whose cases call it, of the types 778, 790, 792, 794, 801, 804,
/// 814, 817, 820, 821, 823, 826, 831, 838, 839, 840, 847, 848, 850, 855, 867, 875, 906, 1005,
/// 1012, 1013, 1015 and 1020, and the action 2 of the objects 798, 872 and 909 (`0x5B52EE`), by
/// the spell or the art that makes them: the fireball (5, 778), the lightning (8 and 13, 798),
/// the fire spiral (11, 790), the acid (12, 792), the holy light (15, 804), the blades of light
/// (17, 814), the light (20, 817), the purgatory (23, 820), the fire skin (24, 821), the meteors
/// (26, 823), the twister (28, 826), the whirlwind (29, 831), the chain lightning (33, 872), the
/// ice splinters (34, 839), the frost ring (35, 840), the bubble (38, 847 and its burst 906), the
/// thorns (39, 848), the lost souls (41, 850), the big demons' lasers (49, 909), the goblin mages'
/// ball (53, 867), the Dwarf's mines (56, the blast 794), the hell disk (60, 1005), the demon fire
/// (64, 1015), the tentacles (65, 1013), the fear (67, 1012), the Dark Elf's bomb and poison traps
/// (1049, 794; 1052, 792) and the Dwarf's mortar (1086, the impact 1020).
/// Not the others': the pentagram (6, 782), the plant cage (40, 849), the big demons' fire (50,
/// 910 and 878), the fire bolt (52, 922), the songs from hell (66, 1011), the flames of 69 to 72,
/// the dragons' fire (923), the spit (880), the Daemon's walls of fire (1006 to 1008) and blast
/// (1168), the Dwarf's cannon's impact (1151) and the fires and smokes of the world.
pub fn warded(key: u16) -> bool {
    // The objects 838 and 855, whose cases would ask it too, strike nothing in play
    // (docs/re/arts.md, "The flash 838 and the spider arrow's smoke 855").
    matches!(
        key,
        FIREBALL
            | 8
            | LIGHTNING
            | SPIRAL
            | 12
            | HOLY_LIGHT
            | BLADES_OF_LIGHT
            | LIGHT
            | PURGATORY
            | 24
            | METEORS
            | 28
            | WHIRLWIND
            | CHAIN
            | SPLINTERS
            | FROST_RING
            | BUBBLE
            | THORNS
            | SOULS
            | 49
            | 53
            | MINES
            | DISK
            | HELLFIRE
            | TENTACLES
            | FEAR
            | 1049
            | 1052
            | 1086
    )
}

/// The hell disk (`0x7AE040`, `0x5A7DEC`, `0x5AF93F`): its speed, how far it looks for a
/// creature to home on (a squared 100,000), and how near it strikes one, with the creature's
/// size.
pub const DISK_SPEED: f32 = 250.0;
pub const DISK_LOOKS: f32 = 316.2;
pub const DISK_REACH: f32 = 50.0;
/// The hell disk's flight in three dimensions (`0x5A55F8`, `0x5A7F4B`, #2115): the angle off its
/// aim past which its heading turns, in radians (`+0xDC`), its turn a second (`+0xE0`), and how
/// high over its caster's neck it hovers with no target, in the models' frame.
pub const DISK_SLACK: f32 = 0.5;
pub const DISK_TURN: f32 = 25.0;
pub const DISK_HOVERS: f32 = 50.0;

/// How far the hell disk's heading turns toward its aim `angle` radians off it in `dt` seconds:
/// not while within [`DISK_SLACK`], else by its turn, at most the angle (`0x5A7F4B`).
pub fn disk_turns(angle: f32, dt: f32) -> f32 {
    if angle > DISK_SLACK {
        angle.min(DISK_TURN * dt)
    } else {
        0.0
    }
}

/// The share of its speed that the hell disk keeps at `distance` from the point it hovers at,
/// in the models' frame: all beyond 10, `1/(11 − d)` within, and none within 6 (`0x5A7F4B`).
pub fn disk_slows(distance: f32) -> f32 {
    if distance < 6.0 {
        0.0
    } else if distance < 10.0 {
        1.0 / (11.0 - distance)
    } else {
        1.0
    }
}
/// The hellfire's choice of a target (`0x5AFF86`): within 800 of the hero and 1,300 of it along
/// each axis, of its weight ([`hellfire_weight`]); else within 300 and the creature's size of it.
pub const HELLFIRE_HERO: f32 = 800.0;
pub const HELLFIRE_BOX: f32 = 1300.0;
pub const HELLFIRE_NEAR: f32 = 300.0;
/// The marks' bits that `0x5B7BC0` admits, a caster's (the low byte of `+0x25F`).
const HELLFIRE_MARKS: u16 = 0x25;

/// A creature's weight among the hellfire's targets (`0x5AFF86`; docs/re/arts.md, "The Daemon's
/// spells", 64, #3432): 1, 3 more with a ranged weapon in a hand (`ranged`), and 6 more where
/// `0x5B7BC0` admits it, its mark `mark` holding a bit of `0x25` or a script's spell (`spell`,
/// `+0x2B6`) not 0.
pub fn hellfire_weight(ranged: bool, mark: u16, spell: u8) -> u32 {
    let caster = mark & HELLFIRE_MARKS != 0 || spell != 0;
    1 + if ranged { 3 } else { 0 } + if caster { 6 } else { 0 }
}

/// How long the hellfire grows before its first strike and shrinks after its last (`0x7B2CA0`:
/// its growth by 0.5 a second, its flag `0x2000`, which lets it strike, set at its full growth
/// and cleared past its seconds, #2114).
pub const HELLFIRE_GROWS: f32 = 2.0;

/// Until when the hellfire of `seconds` strikes, from its cast, and how long it lives: its
/// seconds, at least its growth's, and its shrinking after (`0x7B2CA0`).
pub fn hellfire_times(seconds: f32) -> (f32, f32) {
    let strikes = seconds.max(HELLFIRE_GROWS);
    (strikes, strikes + HELLFIRE_GROWS)
}
/// The choir's reach about the Daemon (a squared 32,000) and the most creatures it takes
/// (`0x527DA9`).
pub const CHOIR_REACH: f32 = 178.9;
pub const CHOIR_MOST: usize = 20;

/// The call of death's effect, whose value multiplies the Daemon's strikes' damage while above
/// 1 (`0x56D1EC`), rising by her kills (`0x5339F3`) and falling with the time (`0x56373E`); its
/// word, which the adder keeps, is here its `level`.
pub const DOOMED: u32 = 46;
/// The tentacles' effect, under which each of her kills raises a tentacle at its corpse
/// (`0x533818`).
pub const TENTACLED: u32 = 41;
/// The fear's five objects about the Daemon: their distance from her, the first's angle, the
/// steps between them, their reach with the creature's size, their life, how long their look
/// then fades out from whole, striking the while, and how long the effects they give hold
/// (`0x528024`, `0x7B0AF0`, `0x7B07B0`, `0x5AFD26`).
pub const FEAR_FROM: f32 = 160.0;
pub const FEAR_ANGLE: f32 = 0.733;
pub const FEAR_STEP: f32 = std::f32::consts::TAU / 5.0;
pub const FEAR_REACH: f32 = 150.0;
pub const FEAR_LIFE: f32 = 25.0;
pub const FEAR_FADES: f32 = 1.0 / crate::particles::FEAR_FADE_OUT;
pub const FEAR_HOLDS: f32 = 1.0;
/// A tentacle's reach with the creature's size (`0x5AFE9C`), and how long it sinks after its
/// seconds, striking the while (`0x7B1480`: its sink from 0 to −3 at 3 a second).
pub const TENTACLE_REACH: f32 = 120.0;
pub const TENTACLE_SINKS: f32 = 1.0;

/// The greed's effect (`crate::fight::effects::SHIELDS`): `D`'s multiplier times 100 over its
/// value, and its whole value the level at which the record's value 1 is the drops' `s`
/// (`0x53464E`; docs/re/items.md).
pub const GREEDY: u32 = 42;
/// The burrowing's effect, under which the Dwarf's pace is 0 (`0x56377E`).
pub const BURROWED: u32 = 58;
/// The steel's effect, which divides the physical resistance of what he strikes by its value
/// over 100 (`0x56C723`).
pub const PIERCES: u32 = 56;

/// The effect by which spells are turned aside (`0x1A`; docs/re/fight.md).
pub const TURNS_SPELLS: u32 = 0x1A;

/// The Dark Elf's spellproof, whose effect [`TURNS_SPELLS`] shares a spell it turns aside among
/// the creatures hostile to its bearer ([`spellproof_share`]); any other key's only flashes.
pub const SPELLPROOF: u32 = 1046;

/// How near its bearer the creatures stand that a spellproof's spell turned aside strikes:
/// within √30,000 (`0x561860`).
pub const SHARED_WITHIN: f32 = 173.205_08;

/// What each of `count` creatures takes of a spell of the damages `damages` that a spellproof of
/// the value `value` turned aside (`0x561860` at `0x561BB5`–`0x5622DB`, #2945): the spell's
/// damages times the value shared out among them, truncated, of the kind of the largest, the
/// first of two alike (**hypothesis**: the kinds summed); none for none.
pub fn spellproof_share(damages: [f32; 4], value: f32, count: usize) -> Option<[f32; 4]> {
    let count = u16::try_from(count).ok().filter(|&n| n > 0)?;
    let kind = (0..4).fold(0, |best, kind| {
        if damages[kind] > damages[best] {
            kind
        } else {
            best
        }
    });
    let share = (damages.iter().sum::<f32>() * value / f32::from(count)).trunc();
    let mut each = [0.0; 4];
    each[kind] = share;
    Some(each)
}

/// How long the shield wall's object runs before it gives its effects, in seconds (at the
/// world's time).
pub const WALL_TIME: f32 = 1.0;

/// The effects by which the irritation and the conversion hold their target (the action 7,
/// `0x5B5BB3`): 13, under which a creature leaves the hero alone (`+0x1F4` bit `0x20000`;
/// `crate::arts::DOMINATED`), and 14, which turns its sides over (`+0x1F4` bit `0x40000`,
/// `crate::minds::Mind::turned`).
pub const IRRITATED: u32 = 13;
pub const CONVERTED: u32 = 14;

/// The spells that the game makes.
pub const MADE: [u16; 48] = [
    STONE_SKIN,
    FIREBALL,
    HEALING,
    REIKI,
    SPIRAL,
    PURGATORY,
    TELEPORT,
    WATER_FORM,
    STONE,
    FROST_RING,
    BANISHING,
    SUMMON,
    CHANGELING,
    SPEED,
    BUBBLE,
    THORNS,
    CAGE,
    SOULS,
    PLANT_HEAL,
    METEORS,
    WHIRLWIND,
    CHAIN,
    SPLINTERS,
    LIGHTNING,
    HOLY_LIGHT,
    BLADES_OF_LIGHT,
    LIGHT,
    CRUSADERS_STRENGTH,
    HOLY_SHIELD,
    IRRITATION,
    CONVERSION,
    FIRE_SKIN,
    QUICKENING,
    GUST,
    SHIELD_WALL,
    SPRING,
    GREED,
    MINES,
    BURROWING,
    ARMOUR,
    STEEL,
    DISK,
    DOOM,
    FORCE,
    HELLFIRE,
    TENTACLES,
    CHOIR,
    FEAR,
];

/// The Dwarf's mines (`0x7BA8D0`, `0x7BB0B0`, `0x5B0719`, `0x5B094A`): how near another mine keeps
/// the sign from laying one, how near a hostile creature sets one off (its size and the
/// creature's), how far from it he stands for that, and how long it lies before it goes off by
/// itself; its explosion is the bomb trap's (the object 794, [`crate::arts::EXPLOSION_REACH`]).
pub const MINES_APART: f32 = 50.0;
pub const MINE_REACH: f32 = 90.0;
pub const MINE_SAFE: f32 = 100.0;
pub const MINE_LIFE: f32 = 30.0;

/// The spells that a cast refuses while an effect keyed by the spell holds on its target, the
/// caster for the launch types 0 and 5 or without a creature for its target (`0x51D840` at
/// `0x51DA76`, `0x582B00`), a hero's or a creature's alike: their effect `0x22` among them (the
/// spells 2 to 37 by the byte table `0x51E040`, 47 to 63 by `0x51E06C`, 40, 41, 65 and 72 by
/// their own tests; #3237).
const LOCKED: [u16; 28] = [
    2, 3, 17, 18, 19, 20, 21, 22, 24, 25, 27, 28, 30, 31, 32, 37, 40, 41, 47, 55, 56, 57, 58, 59,
    62, 63, 65, 72,
];

/// The arts whose launch test asks their target's level, at the order's own target of the
/// launch type 1 (`0x51D840` at `0x51D90D`): the spells 19, the flesh to stone 25, 36 and the
/// plant cage 40, and the Vampiress's master's bite 1031.
const LEVEL_TESTED: [u16; 5] = [19, STONE, 36, CAGE, 1031];
/// That test's factor of a boss's level (`0x8910C8`) and of the caster's (`0x890E94`).
const LEVEL_TEST_BOSS: f32 = 1.3;
const LEVEL_TEST_CASTER: f32 = 0.4;

/// Whether the launch test admits the art `spell` of the level `level`, made by a caster of the
/// level `caster`, at a target of the level `target`, a boss or not (`0x51D840` at
/// `0x51D90D`–`0x51D9DD`, #3239): for the arts [`LEVEL_TESTED`], the target's level, a boss's
/// times 1.3 and truncated, at most `0.4·caster + 5·level`; any other art always.
pub fn level_admits(spell: u16, (target, boss): (u32, bool), (caster, level): (u32, u32)) -> bool {
    if !LEVEL_TESTED.contains(&spell) {
        return true;
    }
    let target = if boss {
        (f64::from(target) * f64::from(LEVEL_TEST_BOSS)).trunc()
    } else {
        f64::from(target)
    };
    target <= f64::from(caster).mul_add(f64::from(LEVEL_TEST_CASTER), f64::from(5 * level))
}

/// The keys whose effects refuse a cast of `spell` while one holds on its target: the spell
/// itself, for the spells that last; none for another.
pub fn locked_by(spell: u16) -> &'static [u16] {
    match LOCKED.iter().position(|&locked| locked == spell) {
        Some(at) => &LOCKED[at..=at],
        None => &[],
    }
}

/// How long the crusader's strength's object runs before it gives its effects, in seconds
/// (its update `0x7853E0`, then the action 6): the stone skin's float ([`SHIELD_TIME`]), at the
/// world's time, as its clock takes no cast's rate.
pub const STRENGTH_TIME: f32 = SHIELD_TIME;

/// The effect that the objects of 17 and 20 give their bearer for their time, the Dwarf's
/// armour 58 its target and the mines' sign 56 its caster for the sign's life ([`MINES_LOCK`]),
/// keyed by the spell (`0x784C90`, `0x7850D0`, `0x5A5848`): a lock that the order's test reads
/// (docs/re/arts.md, "The effects", 35).
pub const BORNE: u32 = 35;

/// How long the mines' sign gives its caster [`BORNE`] keyed by [`MINES`], in seconds
/// (`0x5A5848`): longer than any sign lives, its going taking it off (`sdk_DESTROY`, `0x5FBDB0`
/// at `0x5FBE91`).
pub const MINES_LOCK: f32 = 10_000.0;

/// How often an object that strikes about itself strikes, in seconds: the cooldown its case of
/// the hits sets (`+0x11C`, counted down by the update).
pub const BEAT: f32 = 1.0;

/// An object that strikes about itself once a [`BEAT`] while it lives: the creatures hostile to
/// its caster, alive, nearer it than its reach and their size, and of the `Creature.pak` classes
/// `classes` where it names some.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub reach: f32,
    pub classes: &'static [u8],
    /// Whether it follows its bearer, else stands where it was made.
    pub follows: bool,
}

/// The object of `spell` that strikes about itself (`0x5ABD80`): the holy light's 804 at its
/// point within 150 (`0x5AC972`), the blades of light's 814 about its bearer within 110
/// (`0x5ACCB1`), the light's 817 about its bearer within 200, of the classes 5, 9 and 11 alone,
/// the undead, the demons and the ghosts by their models' names (`0x5ADA5F`).
pub fn area(spell: u16) -> Option<Area> {
    match spell {
        HOLY_LIGHT => Some(Area {
            reach: 150.0,
            classes: &[],
            follows: false,
        }),
        BLADES_OF_LIGHT => Some(Area {
            reach: 110.0,
            classes: &[],
            follows: true,
        }),
        LIGHT => Some(Area {
            reach: 200.0,
            classes: &[5, 9, 11],
            follows: true,
        }),
        // The fire skin's 821 about its bearer within its size, 120 (`0x5AD3E1`), and the
        // gust's 826 within 125 (`0x5ACEBA`).
        FIRE_SKIN => Some(Area {
            reach: 120.0,
            classes: &[],
            follows: true,
        }),
        GUST => Some(Area {
            reach: 125.0,
            classes: &[],
            follows: true,
        }),
        _ => None,
    }
}

/// The effects that turn arrows and spells aside, which the objects of the fire skin, the gust
/// and the shield wall give their bearer as they start, keyed by the spell, of the level `level`,
/// for the value 0 at its level ([`crate::arrows::DEFLECTION`] for the three, and
/// [`TURNS_SPELLS`] for the shield wall; `0x78BE10`, `0x788D90`, `0x78B040`); none for another
/// spell. Their whole value, the system's `+0xAC`, is left out (**hypothesis**: the object's id).
pub fn turning(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let ids: &[u32] = match spell.id {
        FIRE_SKIN | GUST => &[crate::arrows::DEFLECTION],
        SHIELD_WALL => &[crate::arrows::DEFLECTION, TURNS_SPELLS],
        _ => &[],
    };
    let seconds = to_f32(value(spell, 0, level));
    ids.iter()
        .map(|&id| {
            let effect = Effect {
                id,
                whole: 0,
                value: 0.0,
                art: u32::from(spell.id),
                level: u16::try_from(level).unwrap_or(u16::MAX),
            };
            (effect, seconds)
        })
        .collect()
}

/// Whether the object of `spell` gives its bearer the effect [`BORNE`].
pub fn borne(spell: u16) -> bool {
    matches!(spell, BLADES_OF_LIGHT | LIGHT)
}

/// How long the lightning's sight lasts, in seconds (its particles, **estimate**).
pub const LIGHTNING_SHOWS: f32 = 0.25;

/// The effect by which the executor marks a spell that lasts on its bearer (`0x22`,
/// `0x539E70`), of no value, keyed by the spell, for its value 0 at its level; no code reads it
/// by its id: it acts by its key alone.
pub const LASTS: u32 = 0x22;

/// How long the stone skin's shield runs before it gives its effects, in seconds of its clock,
/// which runs at the frame's time times the cast's rate (its system's update, the action 6), and
/// the water form's and the quickening's (`0x8912CC`; their strikes of light,
/// `particles::LightStrike`).
pub const SHIELD_TIME: f32 = 1.6;

/// Whether the game makes the spell `spell`.
pub fn made(spell: u16) -> bool {
    MADE.contains(&spell)
}

/// The slot of the clip that a hero on foot plays for the spell `spell` (`0x522030`): its list's,
/// 154 to 164, as a creature's of no type of its own casts it ([`crate::casts::clip`], #2324).
pub fn slot(spell: u16) -> u16 {
    crate::casts::clip(spell, 0, false)
}

/// The slot of the clip that a rider plays for the spell `spell` (`0x522030`, a creature of
/// `+0x14` bit 2 with a mount): 199 for the spells 1, 2, 4, 7, 21, 22, 24, 27, 30 to 32, 37 and
/// 42, 197 for every other (#2302).
pub fn riding_slot(spell: u16) -> u16 {
    match spell {
        1 | 2 | 4 | 7 | 21 | 22 | 24 | 27 | 30..=32 | 37 | 42 => 199,
        _ => 197,
    }
}

/// The share of its clip still to play below which the spell `spell` acts (`0x521D60`, its
/// doubles by the spell): 0.66 for the fireball, 0.56 for the stone skin (2), 0.5 for the
/// healing (7), 0.35 for the regeneration (32); none for 9 and 10, whose case acts otherwise
/// (not read), nor for the spells it does not know (44 to 48, 51, 54 and 68).
pub fn share(spell: u16) -> Option<f32> {
    Some(match spell {
        1 => 1.0,
        3 | 42 | 43 | 57 => 0.9,
        14 | 35 | 37 | 39 | 40 => 0.8,
        50 => 0.78,
        34 => 0.73,
        11 | 24 | 38 => 0.7,
        5 | 29 | 52 | 53 => 0.66,
        15 | 33 => 0.65,
        49 => 0.64,
        6 | 23 => 0.6,
        2 | 4 | 16 | 18 | 19 | 27 => 0.56,
        7 | 8 | 12 | 13 | 26 | 28 | 41 | 55 | 56 | 58 | 61 | 63..=67 | 72 => 0.5,
        69 => 0.44,
        17 | 20 | 21 | 22 | 25 | 30 | 31 | 32 | 36 => 0.35,
        59 | 60 | 71 => 0.2,
        62 => 0.1,
        70 => 0.95,
        _ => return None,
    })
}

/// How much of its clip still to play at which a cast that has acted goes back to standing, in
/// seconds (`0x521D60`'s sub-state 4).
pub const STANDS_WITHIN: f32 = 0.3;

/// What a spell's cast turns its caster to as it starts, at once and before its clip
/// ([`turn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// The order's target where it has one, at its place of that tick, else the order's point.
    Target,
    /// The order's point, whatever the target.
    Point,
}

/// What the spell `spell`'s cast turns its caster to as it starts, each in its own case of the
/// cast before its clip (`0x51E110`, its jump table `0x521C34`; docs/re/arts.md, "The spells'
/// cast"): the fireball, 8, the whirlwind 29 and 52 to the target, else the point; 3, 6, 12, 13,
/// 15, 18, 19, 23, 25, 26, 33, 34, 38 to 40, 42, 43, 49, 50, 53 and 69 to 71 to the point, 13 and
/// 33 only with a target, which their launch type 1 asks; every other none, its caster left
/// facing as it faced.
pub fn turn(spell: u16) -> Option<Turn> {
    match spell {
        5 | 8 | 29 | 52 => Some(Turn::Target),
        3
        | 6
        | 12
        | 13
        | 15
        | 18
        | 19
        | 23
        | 25
        | 26
        | 33
        | 34
        | 38..=40
        | 42
        | 43
        | 49
        | 50
        | 53
        | 69..=71 => Some(Turn::Point),
        _ => None,
    }
}

/// Whether the spell `spell` turns its caster again as it acts, to its target's place of that
/// tick where the order has a target (`0x522480`, its case at `0x5235D1`): the fireball alone.
pub fn turns_at_act(spell: u16) -> bool {
    spell == FIREBALL
}

/// The most objects' ids that a spell reserves, the count of an id that no case of `0x4D2350`
/// names, and the size of the list that holds them (`+0x263`).
pub const MOST_OBJECTS: u32 = 20;

/// The count of objects' ids that the spell or art `id` reserves as it starts, by its id alone
/// (`0x4D2350`, its jump table `0x4D239C`; docs/re/arts.md, "The spells' cast"), which a creature
/// keeps as its dodge's word ([`crate::minds::Mind::counts`]): of the arts of 1000 or more, 1 for
/// the Seraphim's 1018 and 0 for the others; [`MOST_OBJECTS`] for 0, 73 to 999 and the spells
/// that make many.
pub fn objects(id: u16) -> u32 {
    match id {
        1018 => 1,
        4 | 25 | 27 | 28 | 1000.. => 0,
        2 | 3 | 6..=8 | 12 | 13 | 15 | 17..=24 | 30..=32 | 38 | 42 | 52 | 53 | 55..=60 | 64 => 1,
        1 | 37 | 63 => 2,
        5 => 3,
        11 => 5,
        16 | 35 => 9,
        _ => MOST_OBJECTS,
    }
}

/// The fireball's speed in units a second at its level `level` (its particle system's start,
/// `0x76BE80`): 150 + 10·L for a `hero`'s cast (`+0xA9` 0, `0x76BEF0`), 130 + 8·L for any other
/// caster's (`0x76BF05`, #3259), at most 500.
pub fn fireball_speed(level: u32, hero: bool) -> f32 {
    let level = to_f32(level);
    let speed = if hero {
        150.0 + 10.0 * level
    } else {
        130.0 + 8.0 * level
    };
    speed.min(500.0)
}

/// The fireball's most time in seconds at its level `level` (`0x76BE80`): 2 + 0.5·L.
pub fn fireball_life(level: u32) -> f32 {
    2.0 + 0.5 * to_f32(level)
}

/// Whether the executor gives the bearer of the spell `spell` the effect [`LASTS`] (`0x522480`;
/// docs/re/arts.md, "The spells' executor").
pub fn lasts(spell: u16) -> bool {
    matches!(
        spell,
        2 | 17 | 21 | 22 | 24 | 27 | 28 | 30 | 31 | 32 | 37 | 41
    )
}

/// The record's value `a` at the level `level` over its value `b`, truncated and held at the cap
/// of `a`, or the value `a` alone where `b` is 0 (`0x4D26E0`): how many objects some spells make.
pub fn ratio(spell: &Spell, a: usize, b: usize, level: u32) -> u32 {
    let raw = |j: usize| {
        let [base, step] = spell.values[j].map(u32::from);
        base + step * level
    };
    let whole = match raw(b) {
        0 => raw(a),
        b => raw(a) / b,
    };
    match spell.caps[a] {
        0 => whole,
        cap => whole.min(u32::from(cap)),
    }
}

/// The record's value `j` at the level `level`, `base + step·L`, held at its cap where it has
/// one (`0x4D26B0`).
pub fn value(spell: &Spell, j: usize, level: u32) -> u32 {
    let ([base, step], cap) = (spell.values[j], spell.caps[j]);
    let value = u32::from(base) + u32::from(step) * level;
    if cap > 0 {
        value.min(u32::from(cap))
    } else {
        value
    }
}

/// How long a thorn of the spell `spell` at the level `level` stands after its rise, a hero's or
/// a creature's: the record's value 1 at the level, or [`CREATURE_THORNS`] (`0x799640`).
pub fn thorn_stands(spell: &Spell, level: u32, hero: bool) -> f32 {
    if hero {
        to_f32(value(spell, 1, level))
    } else {
        CREATURE_THORNS
    }
}

/// How long the flesh to stone or the plant cage of the record `spell` at the level `level`
/// holds its target in whole seconds, a hero's or a creature's: the record's value 0 at the
/// level, or [`CREATURE_HOLDS`] (the action 7, `0x5B5CC8`).
pub fn holds(spell: &Spell, level: u32, hero: bool) -> u32 {
    if hero {
        value(spell, 0, level)
    } else {
        CREATURE_HOLDS
    }
}

/// How long a thorn of the spell `spell` at the level `level` strikes, a hero's or a creature's:
/// its rise, its seconds ([`thorn_stands`]) and its sink (`0x798E50`).
pub fn thorn_seconds(spell: &Spell, level: u32, hero: bool) -> f32 {
    thorn_stands(spell, level, hero) + 2.0 * THORN_RISES
}

/// How long a tentacle of the spell `spell` at the level `level` strikes: the record's value 1 at
/// the level, then its sink (`0x7B1990`, `0x7B1480`).
pub fn tentacle_seconds(spell: &Spell, level: u32) -> f32 {
    to_f32(value(spell, 1, level)) + TENTACLE_SINKS
}

/// The effect [`LASTS`] of the spell `spell` at the level `level`, with its seconds.
pub fn lasting(spell: &Spell, level: u32) -> (Effect, f32) {
    let effect = Effect {
        id: LASTS,
        whole: 0,
        value: 0.0,
        art: u32::from(spell.id),
        level: 0,
    };
    (effect, to_f32(value(spell, 0, level)))
}

/// What an object's action 6 gives its target (`0x5B2600`; docs/re/arts.md, "The objects'
/// actions"): each of the record's pairs from the attack's on whose `base + step·L` is not 0, an
/// effect for the value 0 at the level in seconds, keyed by the spell: the attack's and the
/// defence's multipliers (the effects 1 and 2) of a hundredth of it, the four resistances (7 to
/// 10) of it, the speeds (28) of 1 plus a hundredth, the arts' regeneration speeds (11) and the
/// regeneration (12) of a hundredth.
pub fn effects(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let seconds = to_f32(value(spell, 0, level));
    (4..13)
        .filter_map(|pair| {
            let [base, step] = spell.effects[pair].map(u32::from);
            let of = to_f32(base + step * level);
            if of == 0.0 {
                return None;
            }
            let (id, value) = match pair {
                4 => (1, of / 100.0),
                5 => (2, of / 100.0),
                6..=9 => (u32::try_from(pair).ok()? + 1, of),
                10 => (28, 1.0 + of / 100.0),
                11 => (11, of / 100.0),
                _ => (12, of / 100.0),
            };
            let effect = Effect {
                id,
                whole: 0,
                value,
                art: u32::from(spell.id),
                level: 0,
            };
            Some((effect, seconds))
        })
        .collect()
}

/// The holy shield's effect on its bearer (its system's start `0x785DE0`, at `0x785EB8`): the
/// arrows turned aside ([`crate::arrows::DEFLECTION`]) of the level `level`, keyed by the spell,
/// for its value 0 at its level, 43 + 2·L at most 120; its whole value, the system's `+0xAC`, is
/// left out (**hypothesis**: the object's id).
pub fn holy_shield(spell: &Spell, level: u32) -> (Effect, f32) {
    let effect = Effect {
        id: crate::arrows::DEFLECTION,
        whole: 0,
        value: 0.0,
        art: u32::from(spell.id),
        level: u16::try_from(level).unwrap_or(u16::MAX),
    };
    (effect, to_f32(value(spell, 0, level)))
}

/// How long the sight of the holding spell `spell` shows on its target of the level `target`, cast
/// at the level `level` by a caster of the level `caster`: the value 0 at its level times the
/// irritation's factor of [`holding`], untruncated and not scaled by `5L/M` (816's and 806's
/// starts, `0x77FA60`, `0x782EF0`).
pub fn holding_sight(spell: &Spell, level: u32, caster: u32, target: u32) -> f32 {
    let factor = if spell.id == IRRITATION && caster < target {
        1.0 / to_f32(target - caster)
    } else {
        1.0
    };
    to_f32(value(spell, 0, level)) * factor
}

/// What the holding spell `spell` gives its target of the level `target`, cast at the level `level`
/// by a caster of the level `caster` (the action 7, `0x5B5BB3` and `0x5B5EE2`): the effect
/// [`IRRITATED`] for the irritation, [`CONVERTED`] for the conversion, of the whole value the
/// caster's level, keyed by the spell, for `trunc(v₀·f)·min(1, 5L/M)` seconds, `v₀` the value 0
/// at its level, `M` the target's level and `f` the irritation's factor `1/(t − c)` where the
/// caster's level `c` is below the target's `t` (`0x524196`; **hypothesis**: `t` the target's
/// level), else 1; none for another spell.
pub fn holding(spell: &Spell, level: u32, caster: u32, target: u32) -> Option<(Effect, f32)> {
    let id = match spell.id {
        IRRITATION => IRRITATED,
        CONVERSION => CONVERTED,
        _ => return None,
    };
    let factor = if spell.id == IRRITATION && caster < target {
        1.0 / f64::from(target - caster)
    } else {
        1.0
    };
    let whole = (f64::from(value(spell, 0, level)) * factor).trunc();
    let share = (5.0 * f64::from(level) / f64::from(target.max(1))).min(1.0);
    let effect = Effect {
        id,
        whole: i32::try_from(caster).unwrap_or(i32::MAX),
        value: 0.0,
        art: u32::from(spell.id),
        level: 0,
    };
    Some((effect, narrow(whole * share)))
}

/// A number of seconds as the float the effects keep.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an effect's seconds, a few hundred at most"
)]
fn narrow(seconds: f64) -> f32 {
    seconds as f32
}

/// The Dwarf's own effects of `spell` at the level `level`, keyed by the spell, for its value 0
/// at its level (`0x7BB8D0`, `0x7B9C80`, `0x7BA240`): the greed's [`GREEDY`] of the whole value
/// `L` and the value of its defence's pair, 100 + 10·L; the burrowing's [`BURROWED`]; the steel's
/// [`PIERCES`] of its physical resistance's pair, 100 + 15·L, the effect 1 of its attack's pair
/// over 100 and the effect 2 of 0; none for another spell.
pub fn dwarfs(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let pair = |at: usize| {
        let [base, step] = spell.effects[at].map(u32::from);
        to_f32(base + step * level)
    };
    let effect = |id: u32, whole: u32, value: f32| Effect {
        id,
        whole: i32::try_from(whole).unwrap_or(i32::MAX),
        value,
        art: u32::from(spell.id),
        level: 0,
    };
    let effects = match spell.id {
        GREED => vec![effect(GREEDY, level, pair(5))],
        BURROWING => vec![effect(BURROWED, 0, 0.0)],
        STEEL => vec![
            effect(PIERCES, 0, pair(6)),
            effect(1, 0, pair(4) / 100.0),
            effect(2, 0, 0.0),
        ],
        _ => Vec::new(),
    };
    let seconds = to_f32(value(spell, 0, level));
    effects.into_iter().map(|e| (e, seconds)).collect()
}

/// The Daemon's own effects of `spell` at the level `level`, keyed by the spell, for its value 0
/// at its level: the call of death's [`DOOMED`] of the whole value `v₂`, the value 1 and the word
/// `v₁` (`0x527CFC`); the force of hell's effect 4 of `v₁/100`, 59 of its fire's pair and 1 of its
/// attack's pair over 100, from each of its two objects (`0x7C40E0`); the tentacles'
/// [`TENTACLED`] of the whole value `L` (`0x52829F`); none for another spell.
pub fn daemons(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let pair = |at: usize| {
        let [base, step] = spell.effects[at].map(u32::from);
        base + step * level
    };
    let effect = |id: u32, whole: u32, value: f32, word: u32| Effect {
        id,
        whole: i32::try_from(whole).unwrap_or(i32::MAX),
        value,
        art: u32::from(spell.id),
        level: u16::try_from(word).unwrap_or(u16::MAX),
    };
    let effects = match spell.id {
        DOOM => vec![effect(
            DOOMED,
            value(spell, 2, level),
            1.0,
            value(spell, 1, level),
        )],
        FORCE => {
            let one = [
                effect(4, level, to_f32(value(spell, 1, level)) / 100.0, 0),
                effect(59, pair(1), 0.0, 0),
                effect(1, 0, to_f32(pair(4)) / 100.0, 0),
            ];
            one.iter().chain(&one).copied().collect()
        }
        TENTACLES => vec![effect(TENTACLED, level, 0.0, 0)],
        _ => Vec::new(),
    };
    let seconds = to_f32(value(spell, 0, level));
    effects.into_iter().map(|e| (e, seconds)).collect()
}

/// The call of death's value after a kill of its holder, its word `word` (`0x5339F3`): a third
/// of the way from `value` to `1 + word/1000`.
pub fn doom_kills(value: f32, word: u16) -> f32 {
    value + (f32::from(word) - 1000.0 * (value - 1.0)) / 3000.0
}

/// The most that the call of death's value of the word `word` rises to by kills, `1 + w/1000`,
/// where [`doom_kills`] stands still (+90 % at the level 1, the word 900); the spell's tooltip
/// tells it.
pub fn doom_most(word: u16) -> f32 {
    1.0 + f32::from(word) / 1000.0
}

/// The time's factor (the effect 15) that the choir's objects give a creature of the level
/// `target`, a boss or not, the spell at the level `level` (`0x527DA9`, its object's action 9),
/// for the spell's seconds: `clamp(2M/(15·L), 0.5, 1)`, `M` a boss's level times 1.3; the
/// spell's tooltip tells it against the hero's own level.
pub fn choir_slows(target: u32, boss: bool, level: u32) -> f32 {
    let m = if boss {
        f64::from(target) * f64::from(BOSS_LEVEL)
    } else {
        f64::from(target)
    };
    let l = f64::from(level.max(1));
    narrow((2.0 * m / (15.0 * l)).clamp(0.5, 1.0))
}

/// The call of death's value after `seconds`, falling by its whole value over 1000 a second to
/// no less than 1 (`0x56373E`).
pub fn doom_fades(value: f32, whole: i32, seconds: f32) -> f32 {
    let whole = i16::try_from(whole).map_or(f32::MAX, f32::from);
    (value - whole / 1000.0 * seconds).max(1.0)
}

/// What the fear's objects give a creature they strike, keyed by the spell, for
/// [`FEAR_HOLDS`] (`0x5AFD26`): the effects 1 and 2 of `−(1 − 100/p)`, `p` the record's attack's
/// and defence's pairs at the level `level`, 110 + 10·L.
pub fn fear(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    [(1, 4), (2, 5)]
        .into_iter()
        .map(|(id, at)| {
            let [base, step] = spell.effects[at].map(u32::from);
            let p = to_f32(base + step * level).max(1.0);
            let effect = Effect {
                id,
                whole: 0,
                value: -(1.0 - 100.0 / p),
                art: u32::from(spell.id),
                level: 0,
            };
            (effect, FEAR_HOLDS)
        })
        .collect()
}

/// The drops' `s` of a killer that holds the greed's effect of the whole value `level`: the record
/// 55's value 1 at that level, 15 + 5·L (`0x53464E`).
pub fn treasure(greed: &Spell, level: u32) -> u32 {
    value(greed, 1, level)
}

/// The health that the healing's action 3 gives its target (`0x5B2600`): its value 0, 10 + 50·L,
/// times `1 + v/100`, `v` the caster's magic lore's per cent ([`crate::fight::magic_lore`]),
/// taken whole (**hypothesis**: the health added, as the record's label says).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a health, whole and not negative, far below the integers' range"
)]
pub fn healing(spell: &Spell, level: u32, lore: f32) -> u32 {
    let health = f64::from(value(spell, 0, level)) * (1.0 + f64::from(lore) / 100.0);
    health.max(0.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cast_turns_its_caster_by_its_spell() {
        // The fireball, 8, the whirlwind and 52 to the target, else the point.
        for spell in [5, 8, 29, 52] {
            assert_eq!(turn(spell), Some(Turn::Target), "{spell}");
        }
        // The Mage's lightning strike 33, the Seraphim's 13, 15, 18, 19, the Wood Elf's 3, 38 to
        // 40 and 42, and the Mage's 23, 25, 26 and 34 to the point.
        for spell in [
            3, 6, 12, 13, 15, 18, 19, 23, 25, 26, 33, 34, 38, 39, 40, 42, 43, 49, 50, 53, 69, 70,
            71,
        ] {
            assert_eq!(turn(spell), Some(Turn::Point), "{spell}");
        }
        // None of the others: the stone skin 2, the healing 7, the regeneration 32, the
        // Dwarf's 55 to 59 and the Daemon's 60 to 67, and those that fall to the default.
        for spell in [
            1, 2, 4, 7, 9, 10, 11, 14, 16, 17, 20, 21, 22, 24, 27, 28, 30, 31, 32, 35, 36, 37, 41,
            44, 48, 51, 54, 55, 59, 60, 64, 67, 68, 72,
        ] {
            assert_eq!(turn(spell), None, "{spell}");
        }
        assert!(turns_at_act(FIREBALL));
        assert!(!turns_at_act(29));
        assert!(!turns_at_act(33));
    }

    #[test]
    fn a_spells_objects_count_follows_its_id_alone() {
        let counts: [(&[u16], u32); 7] = [
            (&[4, 25, 27, 28, 1000, 1017, 1019, 1059, 1067, 1999], 0),
            (
                &[
                    2, 3, 6, 7, 8, 12, 13, 15, 17, 24, 30, 32, 38, 42, 52, 53, 55, 60, 64, 1018,
                ],
                1,
            ),
            (&[1, 37, 63], 2),
            (&[5], 3),
            (&[11], 5),
            (&[16, 35], 9),
            (
                &[
                    0, 9, 10, 14, 26, 29, 33, 34, 36, 39, 41, 43, 51, 54, 61, 62, 65, 70, 72, 73,
                    999,
                ],
                MOST_OBJECTS,
            ),
        ];
        for (ids, count) in counts {
            for &id in ids {
                assert_eq!(objects(id), count, "{id}");
            }
        }
    }

    #[test]
    fn the_hellfire_weighs_the_archers_and_the_casters() {
        // 1, 3 more with a bow, 6 more of a caster's mark's bits 0x25 or a script's spell.
        assert_eq!(hellfire_weight(false, 0, 0), 1);
        assert_eq!(hellfire_weight(true, 0, 0), 4);
        assert_eq!(hellfire_weight(false, 0x201, 0), 7);
        assert_eq!(hellfire_weight(false, 0x4, 0), 7);
        assert_eq!(hellfire_weight(false, 0x20, 0), 7);
        assert_eq!(hellfire_weight(true, 0x8, 0), 4);
        assert_eq!(hellfire_weight(false, 0, 12), 7);
        assert_eq!(hellfire_weight(true, 0x21, 3), 10);
    }

    #[test]
    fn a_spells_clip_is_its_lists_slot() {
        assert_eq!(slot(FIREBALL), 155);
        assert_eq!((slot(7), slot(32), slot(2), slot(18)), (161, 157, 163, 163));
        // The lists beyond those four (#2324): the lightning's 158, the holy shield's and the
        // blades of light's 157, the spiral's 156, the conversion's 159, the summoning's 160, the
        // fire skin's 162; a spell of no list 154.
        assert_eq!(slot(LIGHTNING), 158);
        assert_eq!((slot(HOLY_SHIELD), slot(BLADES_OF_LIGHT)), (157, 157));
        assert_eq!(
            (slot(SPIRAL), slot(CONVERSION), slot(SUMMON)),
            (156, 159, 160)
        );
        assert_eq!((slot(FIRE_SKIN), slot(6)), (162, 164));
        assert_eq!(slot(PURGATORY), 154);
        // From the saddle, 199 for its list, else 197 (#2302).
        assert_eq!((riding_slot(HEALING), riding_slot(HOLY_SHIELD)), (199, 199));
        assert_eq!((riding_slot(FIREBALL), riding_slot(LIGHTNING)), (197, 197));
    }

    #[test]
    fn the_magic_defence_turns_aside_the_spells_objects_whose_strikes_ask_it() {
        assert!(
            [
                FIREBALL, LIGHTNING, METEORS, SPLINTERS, BUBBLE, 49, 53, 1049, 1086
            ]
            .iter()
            .all(|&key| warded(key))
        );
        // The pentagram, the plant cage, the big demons' fire, the fire bolt and the songs.
        assert!(!warded(6) && !warded(CAGE) && !warded(50) && !warded(52) && !warded(CHOIR));
        assert!(!warded(1050) && !warded(1087));
    }

    fn record(id: u16, effects: &[(usize, [u16; 2])], value: [u16; 2], cap: u16) -> Spell {
        let mut spell = Spell {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            launch: 2,
            regeneration: [0; 2],
            effects: [[0; 2]; 13],
            values: [[0; 2]; 3],
            caps: [0; 3],
            element: 0,
            classes: 4,
            flags: 0,
        };
        for &(pair, of) in effects {
            spell.effects[pair] = of;
        }
        spell.values[0] = value;
        spell.caps[0] = cap;
        spell
    }

    #[test]
    fn the_stone_skin_and_the_regeneration_give_their_records_effects_for_their_value() {
        // GOG 2.28's 2: the defence 15 + 5·L, the physical resistance 25 + 40·L, the poison's
        // 10 + 15·L, for 44 + L seconds at most 120; 32: the regeneration 135 + 15·L for 70 + 2·L
        // at most 180.
        let skin = record(
            2,
            &[(5, [15, 5]), (6, [25, 40]), (9, [10, 15])],
            [44, 1],
            120,
        );
        let given: Vec<_> = effects(&skin, 1)
            .into_iter()
            .map(|(e, s)| (e.id, e.value, e.art, s))
            .collect();
        assert_eq!(
            given,
            [(2, 0.2, 2, 45.0), (7, 65.0, 2, 45.0), (10, 25.0, 2, 45.0)]
        );
        assert_eq!(effects(&skin, 90)[0].1, 120.0);
        let reiki = record(32, &[(12, [135, 15])], [70, 2], 180);
        let [(regeneration, seconds)] = effects(&reiki, 1)[..] else {
            panic!("one effect");
        };
        assert_eq!(
            (regeneration.id, regeneration.value, seconds),
            (12, 1.5, 72.0)
        );
        assert_eq!(
            lasting(&reiki, 1),
            (
                Effect {
                    id: LASTS,
                    whole: 0,
                    value: 0.0,
                    art: 32,
                    level: 0
                },
                72.0
            )
        );
        assert!(lasts(STONE_SKIN) && lasts(REIKI) && !lasts(HEALING) && !lasts(FIREBALL));
    }

    #[test]
    fn the_seraphims_lights_strike_about_them_once_a_second() {
        assert_eq!(
            [HOLY_LIGHT, BLADES_OF_LIGHT, LIGHT].map(|s| area(s).map(|a| (a.reach, a.follows))),
            [
                Some((150.0, false)),
                Some((110.0, true)),
                Some((200.0, true))
            ]
        );
        assert_eq!(area(LIGHT).unwrap().classes, [5, 9, 11]);
        assert!(area(LIGHTNING).is_none() && borne(LIGHT) && !borne(HOLY_LIGHT));
        // GOG 2.28's 15 lives 24 + L seconds, at most 60; 17 and 20 44 + L, at most 120.
        let light = record(HOLY_LIGHT, &[(2, [6, 9])], [24, 1], 60);
        assert_eq!((value(&light, 0, 1), value(&light, 0, 50)), (25, 60));
        assert_eq!(
            [LIGHTNING, HOLY_LIGHT, BLADES_OF_LIGHT, LIGHT].map(share),
            [Some(0.5), Some(0.65), Some(0.35), Some(0.35)]
        );
        assert_eq!((share(9), share(44), share(70)), (None, None, Some(0.95)));
    }

    #[test]
    fn the_crusaders_strength_raises_the_attack_and_the_shield_turns_arrows() {
        // GOG 2.28's 21: the attack 50 + 25·L for 44 + L at most 120; 22: 43 + 2·L at most 120.
        let strength = record(CRUSADERS_STRENGTH, &[(4, [50, 25])], [44, 1], 120);
        let [(attack, seconds)] = effects(&strength, 1)[..] else {
            panic!("one effect");
        };
        assert_eq!((attack.id, attack.value, seconds), (1, 0.75, 45.0));
        let shield = record(HOLY_SHIELD, &[], [43, 2], 120);
        let (deflection, seconds) = holy_shield(&shield, 3);
        assert_eq!(
            (deflection.id, deflection.art, deflection.level, seconds),
            (0x19, 22, 3, 49.0)
        );
        assert_eq!(holy_shield(&shield, 60).1, 120.0);
        assert!(lasts(CRUSADERS_STRENGTH) && lasts(HOLY_SHIELD));
    }

    #[test]
    fn the_irritation_and_the_conversion_hold_their_target_by_the_levels() {
        // GOG 2.28's 18 and 19: the value 0 14 + L, at most 30 and 25.
        let irritation = record(IRRITATION, &[], [14, 1], 30);
        // Seen: the Seraphim of level 1 on a goblin of level 5, the effect 13 of the whole
        // value 1 for 3 s, trunc(15/4).
        let (effect, seconds) = holding(&irritation, 1, 1, 5).unwrap();
        assert_eq!(
            (effect.id, effect.whole, effect.art, seconds),
            (13, 1, 18, 3.0)
        );
        // A caster of the target's level or above takes the whole value 0, by 5L/M at most 1.
        assert_eq!(holding(&irritation, 1, 10, 10).unwrap().1, 7.5);
        assert_eq!(holding(&irritation, 2, 10, 5).unwrap().1, 16.0);
        let conversion = record(CONVERSION, &[], [14, 1], 25);
        let (effect, seconds) = holding(&conversion, 1, 1, 5).unwrap();
        assert_eq!((effect.id, seconds), (14, 15.0));
        assert!(holding(&record(HOLY_SHIELD, &[], [43, 2], 120), 1, 1, 1).is_none());
    }

    #[test]
    fn the_mages_skins_and_shields_turn_arrows_and_strike_about_him() {
        // GOG 2.28's 24: the defence 15 + 5·L, the fire resistance 25 + 40·L, for 44 + L at most
        // 120; 30: the four resistances; 27: the attack and the speed, for 19 + L at most 60.
        let skin = record(
            FIRE_SKIN,
            &[(1, [2, 3]), (5, [15, 5]), (7, [25, 40])],
            [44, 1],
            120,
        );
        let given: Vec<_> = effects(&skin, 1)
            .iter()
            .map(|(e, _)| (e.id, e.value))
            .collect();
        assert_eq!(given, [(2, 0.2), (8, 65.0)]);
        let turns: Vec<_> = turning(&skin, 2)
            .iter()
            .map(|(e, s)| (e.id, e.level, *s))
            .collect();
        assert_eq!(turns, [(0x19, 2, 46.0)]);
        let wall = record(
            SHIELD_WALL,
            &[(6, [4, 6]), (7, [4, 6]), (8, [25, 40]), (9, [4, 6])],
            [44, 1],
            120,
        );
        let ids: Vec<_> = turning(&wall, 1).iter().map(|(e, _)| e.id).collect();
        assert_eq!(ids, [0x19, 0x1A]);
        assert_eq!(effects(&wall, 1).len(), 4);
        let quickening = record(QUICKENING, &[(4, [10, 7]), (10, [13, 2])], [19, 1], 60);
        let given: Vec<_> = effects(&quickening, 1)
            .iter()
            .map(|(e, s)| (e.id, e.value, *s))
            .collect();
        assert_eq!(given, [(1, 0.17, 20.0), (28, 1.15, 20.0)]);
        assert_eq!(area(FIRE_SKIN).map(|a| a.reach), Some(120.0));
        assert_eq!(area(GUST).map(|a| a.reach), Some(125.0));
        // The gust disarms surely a creature more than 3 levels below the spell's, and one of its
        // own level in one case of 19 (#2298).
        let mut dice = crate::spawning::Rng::of(3, 4, 5);
        assert!(gust_disarms(10, 6, &mut dice) && gust_disarms(0, 50, &mut dice));
        let disarmed = (0..19_000)
            .filter(|_| gust_disarms(10, 10, &mut dice))
            .count();
        assert!((800..1200).contains(&disarmed), "{disarmed}");
        assert!(turning(&record(SPRING, &[], [70, 2], 180), 1).is_empty());
        // The stone, the cage, 19, 36 and 1031 test their target's level, a boss's times 1.3:
        // at the caster's level 1 and the spell's 1, a target of 5 passes, of 6 not; a boss of 4
        // (5.2, truncated 5) passes, of 5 (6.5) not; another spell always.
        assert!(level_admits(CAGE, (5, false), (1, 1)) && !level_admits(CAGE, (6, false), (1, 1)));
        assert!(level_admits(STONE, (4, true), (1, 1)) && !level_admits(STONE, (5, true), (1, 1)));
        // A boss of 20 is 25 (25.999…, the float 1.3 a little short of it), above 2 + 20.
        assert!(
            !level_admits(STONE, (20, true), (5, 4)) && level_admits(STONE, (20, false), (5, 4))
        );
        assert!(level_admits(19, (14, false), (10, 2)) && !level_admits(36, (15, false), (10, 2)));
        // The master's bite 1031 so too: at the Vampiress's level 10 and the art's 2, a target
        // of 14 passes, of 15 not; a boss of 11 (14.3, truncated 14) passes, of 12 (15.6) not.
        assert!(
            level_admits(1031, (14, false), (10, 2)) && !level_admits(1031, (15, false), (10, 2))
        );
        assert!(
            level_admits(1031, (11, true), (10, 2)) && !level_admits(1031, (12, true), (10, 2))
        );
        assert!(
            level_admits(FIREBALL, (99, true), (1, 1)) && level_admits(1030, (99, true), (1, 1))
        );
        // The spells that last refuse a cast while their effects hold.
        assert_eq!(
            (locked_by(FIRE_SKIN), locked_by(FIREBALL)),
            (&[24][..], &[][..])
        );
    }

    #[test]
    fn the_dwarfs_greed_burrowing_and_steel_give_their_effects() {
        // GOG 2.28's 55: the defence's pair (100, 10), the value 0 19 + L at most 60, the value 1
        // 15 + 5·L; 59: the attack (15, 10), the physical resistance (100, 15), 29 + L at most 90.
        let mut greed = record(GREED, &[(5, [100, 10])], [19, 1], 60);
        greed.values[1] = [15, 5];
        let [(effect, seconds)] = dwarfs(&greed, 2)[..] else {
            panic!("one effect");
        };
        assert_eq!(
            (effect.id, effect.whole, effect.value, seconds),
            (42, 2, 120.0, 21.0)
        );
        assert_eq!(treasure(&greed, 2), 25);
        let steel = record(STEEL, &[(4, [15, 10]), (6, [100, 15])], [29, 1], 90);
        let given: Vec<_> = dwarfs(&steel, 1)
            .iter()
            .map(|(e, s)| (e.id, e.value, *s))
            .collect();
        assert_eq!(given, [(56, 115.0, 30.0), (1, 0.25, 30.0), (2, 0.0, 30.0)]);
        let burrowing = record(BURROWING, &[(5, [30, 20])], [7, 1], 15);
        assert_eq!(dwarfs(&burrowing, 1)[0].0.id, 58);
        assert_eq!(effects(&burrowing, 1)[0].0.id, 2);
        assert!(dwarfs(&record(ARMOUR, &[], [44, 1], 120), 1).is_empty());
    }

    #[test]
    fn the_dwarfs_sign_carries_mines_by_the_ratio_of_its_values() {
        // GOG 2.28's 56: the value 0 400 + 224·L at most 11, the value 1 101 + 20·L: 5 mines at
        // level 1, 8 at level 10, 11 from level 178.
        let mut mines = record(MINES, &[(0, [8, 8]), (1, [7, 7])], [400, 224], 11);
        mines.values[1] = [101, 20];
        assert_eq!(
            [1, 10, 200].map(|level| ratio(&mines, 0, 1, level)),
            [5, 8, 11]
        );
        mines.values[1] = [0, 0];
        assert_eq!(ratio(&mines, 0, 1, 1), 11);
    }

    #[test]
    fn the_daemons_doom_rises_with_his_kills_and_falls_with_the_time() {
        // GOG 2.28's 62: the value 0 24 + L at most 60, 1 840 + 60·L, 2 56 + 4·L.
        let mut doom = record(DOOM, &[], [24, 1], 60);
        doom.values[1] = [840, 60];
        doom.values[2] = [56, 4];
        let [(effect, seconds)] = daemons(&doom, 1)[..] else {
            panic!("one effect");
        };
        assert_eq!(
            (effect.id, effect.whole, effect.value, effect.level, seconds),
            (46, 60, 1.0, 900, 25.0)
        );
        // Each kill a third of the way to 1.9, then the fall of 0.06 a second.
        let once = doom_kills(1.0, 900);
        assert!((once - 1.3).abs() < 1e-6);
        assert!((doom_kills(once, 900) - 1.5).abs() < 1e-6);
        assert!((doom_fades(1.3, 60, 2.0) - 1.18).abs() < 1e-6);
        assert_eq!(doom_fades(1.03, 60, 1.0), 1.0);
        // The most the kills raise it to: where a kill adds nothing, 1.9 (#1741).
        assert!((doom_most(900) - 1.9).abs() < 1e-6);
        assert!((doom_kills(doom_most(900), 900) - doom_most(900)).abs() < 1e-6);
        // The spellproof's share: 40 + 20 times 1.25 among three, all magic.
        assert_eq!(
            spellproof_share([0.0, 20.0, 40.0, 0.0], 1.25, 3),
            Some([0.0, 0.0, 25.0, 0.0])
        );
        assert_eq!(spellproof_share([10.0, 0.0, 0.0, 0.0], 1.0, 0), None);
        // Of two kinds alike the first.
        assert_eq!(
            spellproof_share([10.0, 10.0, 0.0, 0.0], 1.0, 1),
            Some([20.0, 0.0, 0.0, 0.0])
        );
        // The choir's slowing: 2M/(15·L) held to 0.5 to 1, a boss's level times 1.3.
        assert!((choir_slows(30, false, 4) - 1.0).abs() < 1e-6);
        assert!((choir_slows(15, false, 2) - 1.0).abs() < 1e-6);
        assert!((choir_slows(12, false, 2) - 0.8).abs() < 1e-6);
        assert!((choir_slows(1, false, 5) - 0.5).abs() < 1e-6);
        assert!((choir_slows(10, true, 2) - 13.0 / 15.0).abs() < 1e-6);
        // 63: the fire (4, 1), the attack (20, 20), the value 1 25 + 5·L, twice.
        let mut force = record(FORCE, &[(1, [4, 1]), (4, [20, 20])], [29, 1], 90);
        force.values[1] = [25, 5];
        let given: Vec<_> = daemons(&force, 1)
            .iter()
            .map(|(e, _)| (e.id, e.whole, e.value))
            .collect();
        assert_eq!(
            given,
            [
                (4, 1, 0.3),
                (59, 5, 0.0),
                (1, 0, 0.4),
                (4, 1, 0.3),
                (59, 5, 0.0),
                (1, 0, 0.4)
            ]
        );
        // 67: the attack and the defence (110, 10): −1/6 at level 1, for 1 s.
        let terror = record(FEAR, &[(4, [110, 10]), (5, [110, 10])], [25, 0], 0);
        let given = fear(&terror, 1);
        assert_eq!(given.len(), 2);
        assert!((given[0].0.value + 1.0 / 6.0).abs() < 1e-6 && given[1].1 == 1.0);
    }

    #[test]
    fn the_mages_meteors_splinters_and_whirlwinds_come_by_their_values() {
        // GOG 2.28's 26: 201 + 100·L over 93 + 7·L, at most 16; 34: 325 + 108·L over 103 + 5·L,
        // at most 21; 29: 6 + L at most 20.
        let mut meteors = record(METEORS, &[(0, [15, 9]), (1, [3, 2])], [201, 100], 16);
        meteors.values[1] = [93, 7];
        assert_eq!([1, 10, 20].map(|l| count(&meteors, l)), [3, 7, 9]);
        let mut splinters = record(SPLINTERS, &[(0, [2, 3]), (2, [2, 3])], [325, 108], 21);
        splinters.values[1] = [103, 5];
        assert_eq!([1, 10, 20].map(|l| count(&splinters, l)), [4, 9, 12]);
        let whirlwind = record(WHIRLWIND, &[(3, [6, 4])], [6, 1], 20);
        assert_eq!(count(&whirlwind, 1), 7);
        let winds = fan(WHIRLWIND, 7, 0.0);
        assert!((winds[0] + 0.25).abs() < 1e-6 && (winds[6] - 0.35).abs() < 1e-6);
        // Four splinters at 100: 0.15 apart, from −0.15 to 0.3, as the original's at 82.09 (#4224).
        let shards = fan(SPLINTERS, 4, 100.0);
        assert!((shards[0] + 0.15).abs() < 1e-6 && (shards[3] - 0.3).abs() < 1e-6);
        let seen = fan(SPLINTERS, 4, 82.09);
        assert!((seen[0] + 15.0 / 82.09).abs() < 1e-6 && (seen[3] - 30.0 / 82.09).abs() < 1e-6);
        assert_eq!(fan(SPLINTERS, 2, 20.0), [0.0, 0.3]);
        assert!((fan(SPLINTERS, 3, 300.0)[0] + 0.025).abs() < 1e-6);
        // The spiral's flame at its full growth, 40 to 120.
        assert!((spiral_radius(175.0, 0.0) - 120.0).abs() < 1e-4);
        assert!((spiral_radius(175.0, std::f32::consts::PI) - 40.0).abs() < 1e-4);
        assert!((spiral_radius(175.0, std::f32::consts::FRAC_PI_3) - 100.0).abs() < 1e-4);
        // Its growth taken whole and held to 175: after 0.0105 s, 1.575 grown is 1.
        let grown = SPIRAL_GROWS * 0.0105;
        assert!((spiral_radius(grown, 0.0) - 120.0 / 175.0).abs() < 1e-6);
        assert!((spiral_radius(175.9, 0.0) - 120.0).abs() < 1e-4);
        assert!((spiral_radius(180.0, 0.0) - 120.0).abs() < 1e-4);
    }

    #[test]
    fn the_teleport_goes_along_its_line_to_the_last_point_he_may_stand_on() {
        let open = |_: [f32; 2]| true;
        // Toward a point 300 off, 90 points: it stops before passing it.
        assert_eq!(
            teleport([0.0, 0.0], [300.0, 0.0], 90, open, open),
            [300.0, 0.0]
        );
        // Only 10 points: 90 at most.
        assert_eq!(
            teleport([0.0, 0.0], [300.0, 0.0], 10, open, open),
            [90.0, 0.0]
        );
        // A wall at 150 stops it; a stretch he may not stand on before is passed over.
        let wall = |p: [f32; 2]| p[0] < 150.0;
        let ground = |p: [f32; 2]| !(100.0..130.0).contains(&p[0]);
        assert_eq!(
            teleport([0.0, 0.0], [300.0, 0.0], 90, wall, ground),
            [140.0, 0.0]
        );
        assert_eq!(teleport([5.0, 5.0], [5.0, 5.0], 90, open, open), [5.0, 5.0]);
        // From elsewhere than the origin, the point stops it alike.
        assert_eq!(
            teleport([100.0, 100.0], [400.0, 100.0], 90, open, open),
            [400.0, 100.0]
        );
        // A caster that is no player passes the point, as far as its points.
        assert_eq!(
            teleport_through([0.0, 0.0], [300.0, 0.0], 90, open, open),
            [890.0, 0.0]
        );
        assert_eq!(
            teleport_through([0.0, 0.0], [300.0, 0.0], 90, wall, ground),
            [140.0, 0.0]
        );
    }

    #[test]
    fn the_changeling_changes_the_weaker_creatures_for_its_seconds() {
        // GOG 2.28's 36: v₀ 14 + L at most 30.
        let changeling = record(CHANGELING, &[], [14, 1], 30);
        assert_eq!(changed_seconds(&changeling, 1, Rank::Common), 15.0);
        assert_eq!(changed_seconds(&changeling, 1, Rank::Levelled), 15.0);
        // A boss and a champion stay a third.
        assert_eq!(changed_seconds(&changeling, 1, Rank::Boss), 5.0);
        assert_eq!(changed_seconds(&changeling, 1, Rank::Champion), 5.0);
        assert_eq!(changed_seconds(&changeling, 10, Rank::Champion), 8.0);
        assert_eq!(changed_seconds(&changeling, 40, Rank::Common), 30.0);
        assert!(changes(2, false, 5, Rank::Common, 1, 1));
        assert!(!changes(2, false, 6, Rank::Common, 1, 1));
        assert!(!changes(2, false, 5, Rank::Boss, 1, 1));
        // A boss's level times 1.3 truncated: 6.5 is 6, below 6.2; a champion's is its own.
        assert!(changes(2, false, 5, Rank::Boss, 3, 1));
        assert!(!changes(2, false, 7, Rank::Boss, 3, 1));
        assert!(!changes(2, false, 7, Rank::Champion, 3, 1));
        assert!(changes(2, false, 6, Rank::Champion, 3, 1));
        // 8 times 1.3 is 10, not below 9.4, where a champion's 8 is.
        assert!(!changes(2, false, 8, Rank::Boss, 11, 1));
        assert!(changes(2, false, 8, Rank::Champion, 11, 1));
        assert!(!changes(2, true, 1, Rank::Common, 1, 1));
        assert!(!changes(10, false, 1, Rank::Common, 1, 1));
        assert_eq!(ANIMALS.len(), 14);
    }

    #[test]
    fn the_banishing_circles_runes_lie_at_whole_places_200_about_the_caster() {
        // docs/re/effects.md, "The banishing circle's runes" (#4712).
        let places: Vec<[f32; 2]> = (0..8).map(|i| rune_place([1_000.5, 2_000.5], i)).collect();
        assert_eq!(
            places,
            [
                [1_096.0, 1_824.0],
                [944.0, 1_808.0],
                [824.0, 1_904.0],
                [808.0, 2_056.0],
                [904.0, 2_176.0],
                [1_056.0, 2_192.0],
                [1_176.0, 2_096.0],
                [1_192.0, 1_944.0],
            ]
        );
    }

    #[test]
    fn the_ring_of_frosts_objects_lie_at_whole_places_170_about_the_caster() {
        // Seen 2026-12-04 in the original (#4077): the caster at (221826, 142616).
        let here = [221_826.0, 142_616.0];
        let offsets: Vec<[f32; 2]> = (0..8)
            .map(|k| {
                let at = frost_place(here, k);
                [at[0] - here[0], at[1] - here[1]]
            })
            .collect();
        assert_eq!(
            offsets,
            [
                [81.0, -150.0],
                [-48.0, -164.0],
                [-150.0, -82.0],
                [-164.0, 47.0],
                [-82.0, 149.0],
                [47.0, 163.0],
                [149.0, 81.0],
                [163.0, -48.0],
            ]
        );
    }

    #[test]
    fn the_ring_of_frost_slows_a_creature_by_its_level_over_the_rings() {
        assert_eq!(frost_slow(1, 1, false, false), 0.3);
        assert_eq!(frost_slow(1, 9, false, false), 0.6);
        assert_eq!(frost_slow(1, 30, false, false), 0.8);
        assert_eq!(frost_slow(2, 9, true, false), 0.6);
        assert_eq!(frost_slow(3, 9, true, true), 0.8);
        let held = |value| Effect::new(15, value);
        assert_eq!(crate::fight::time_factor(&[]), 1.0);
        assert_eq!(crate::fight::time_factor(&[held(0.5), held(0.3)]), 0.3);
        assert_eq!(crate::fight::time_factor(&[held(0.0)]), 1e-4);
    }

    #[test]
    fn the_banishing_circle_sends_the_weaker_creatures_700_away() {
        assert!(banishes(1, 8, false));
        assert!(!banishes(1, 9, false));
        assert!(banishes(2, 13, false) && !banishes(2, 14, false));
        assert!(!banishes(10, 1, true));
        assert_eq!(banished_to([300.0, 400.0], [0.0, 0.0]), [720.0, 960.0]);
        assert_eq!(banished_to([5.0, 5.0], [5.0, 5.0]), [705.0, 5.0]);
    }

    #[test]
    fn a_zone_holds_the_cells_within_4_along_each_axis() {
        assert!(in_zone((10, 10), (10, 10)));
        assert!(in_zone((14, 6), (10, 10)));
        assert!(in_zone((6, 14), (10, 10)));
        assert!(!in_zone((15, 10), (10, 10)));
        assert!(!in_zone((5, 10), (10, 10)));
        assert!(!in_zone((10, 15), (10, 10)));
        assert!(!in_zone((10, 5), (10, 10)));
    }

    #[test]
    fn the_whirlwind_knocks_back_a_creature_below_its_level() {
        // GOG 2.28's 29: v₁ 60 + 10·L at most 200.
        let mut whirlwind = record(WHIRLWIND, &[], [6, 1], 20);
        whirlwind.values[1] = [60, 10];
        whirlwind.caps[1] = 200;
        assert_eq!(whirlwind_knocks(&whirlwind, 1, 1), (70.0, 5.4));
        assert_eq!(whirlwind_knocks(&whirlwind, 20, 10).0, 200.0);
        assert!(whirlwind_knocks_back(5.4, 5, false, false));
        assert!(!whirlwind_knocks_back(5.4, 6, false, false));
        assert!(!whirlwind_knocks_back(5.4, 5, true, false));
        assert!(!whirlwind_knocks_back(5.4, 1, false, true));
        // A boss's level times the float 1.3 truncated (#4076): 5 for 4, and 12 for 10, its
        // product 12.9999995.
        assert!(whirlwind_knocks_back(5.1, 4, true, false));
        assert!(whirlwind_knocks_back(12.5, 10, true, false));
        assert!(!whirlwind_knocks_back(12.0, 10, true, false));
    }

    #[test]
    fn the_wood_elfs_thorns_souls_and_cages_come_by_their_values() {
        // GOG 2.28's 39: 10 + 130·L at most 10 over 49 + 21·L; 41 the same at most 8; 40: 14 + L
        // at most 30.
        let mut thorns = record(THORNS, &[(2, [2, 1]), (3, [4, 3])], [10, 130], 10);
        thorns.values[2] = [49, 21];
        assert_eq!([1, 5, 10].map(|l| count(&thorns, l)), [2, 4, 5]);
        let mut souls = record(SOULS, &[(0, [9, 5]), (2, [5, 2])], [10, 130], 8);
        souls.values[2] = [49, 21];
        assert_eq!([1, 10, 100].map(|l| count(&souls, l)), [2, 5, 6]);
        let cage = record(CAGE, &[], [14, 1], 30);
        assert_eq!([1, 5, 6, 20].map(|l| count(&cage, l)), [3, 3, 4, 4]);
    }

    #[test]
    fn the_hellfire_strikes_from_its_growth_to_its_seconds_and_shrinks_two_more() {
        assert_eq!(hellfire_times(30.0), (30.0, 32.0));
        assert_eq!(hellfire_times(1.0), (2.0, 4.0));
    }

    #[test]
    fn the_hell_disk_turns_past_its_slack_and_slows_to_hover() {
        assert_eq!(disk_turns(0.4, 0.1), 0.0);
        assert_eq!(disk_turns(1.0, 0.01), 0.25);
        assert_eq!(disk_turns(1.0, 0.1), 1.0);
        assert_eq!(disk_slows(12.0), 1.0);
        assert_eq!(disk_slows(9.0), 0.5);
        assert_eq!(disk_slows(5.0), 0.0);
    }

    #[test]
    fn a_thorn_strikes_through_its_rise_and_sink_and_a_creatures_stands_three_seconds() {
        // GOG 2.28's 39 lives 19 + L at most 50, the 65's tentacle 10 s.
        let mut thorns = record(THORNS, &[], [0, 0], 0);
        thorns.values[1] = [19, 1];
        thorns.caps[1] = 50;
        assert_eq!(thorn_seconds(&thorns, 1, true), 22.0);
        assert_eq!(thorn_seconds(&thorns, 40, true), 52.0);
        assert_eq!(thorn_seconds(&thorns, 40, false), 5.0);
        let mut tentacles = record(TENTACLES, &[], [44, 1], 90);
        tentacles.values[1] = [10, 0];
        assert_eq!(tentacle_seconds(&tentacles, 7), 11.0);
    }

    #[test]
    fn a_creatures_stone_or_cage_holds_three_seconds_and_a_heros_its_value() {
        // GOG 2.28's 25 and 40 hold 14 + L at most 30.
        let mut stone = record(STONE, &[], [0, 0], 0);
        stone.values[0] = [14, 1];
        stone.caps[0] = 30;
        assert_eq!(holds(&stone, 3, true), 17);
        assert_eq!(holds(&stone, 40, true), 30);
        assert_eq!(holds(&stone, 40, false), 3);
        let mut cage = record(CAGE, &[], [0, 0], 0);
        cage.values[0] = [14, 1];
        assert_eq!(holds(&cage, 10, false), 3);
    }

    #[test]
    fn the_healing_heals_its_value_raised_by_the_magic_lore() {
        // 10 + 50·L, times 1.12 by the magic lore at level 1.
        let healing_record = record(7, &[], [10, 50], 0);
        assert_eq!(healing(&healing_record, 1, 12.0), 67);
        assert_eq!(healing(&healing_record, 2, 0.0), 110);
    }

    #[test]
    fn the_fireball_acts_at_two_thirds_of_its_clip_left_and_flies_faster_by_its_level() {
        assert_eq!(share(FIREBALL), Some(0.66));
        assert_eq!(share(10), None);
        // At level 1, 160 a second for 2.5 s, some 400; held at 500 from level 35.
        assert_eq!((fireball_speed(1, true), fireball_life(1)), (160.0, 2.5));
        assert_eq!(
            (fireball_speed(35, true), fireball_speed(60, true)),
            (500.0, 500.0)
        );
        // A creature's: the magic skeletons of level 10 cast it at 3, so at 154 (seen, #3259).
        assert_eq!(fireball_speed(3, false), 154.0);
        assert_eq!(
            (fireball_speed(46, false), fireball_speed(47, false)),
            (498.0, 500.0)
        );
        assert!(made(FIREBALL) && made(REIKI) && !made(6));
    }

    #[test]
    fn the_emerging_glow_rises_over_a_third_of_ten_seconds_and_falls_over_five() {
        // Unseen at its making, a grey of 76 after 1 s, in its first phase.
        assert_eq!(emerging_glow(0.0), (0.0, true));
        assert_eq!(emerging_glow(1.0), (76.0 / 255.0, true));
        assert_eq!(emerging_glow(3.3), (252.0 / 255.0, true));
        // Its second phase at full, then a fifth of it a second down, the grey truncated.
        assert_eq!(emerging_glow(EMERGING_RISES), (1.0, false));
        assert_eq!(emerging_glow(EMERGING_RISES + 2.5), (127.0 / 255.0, false));
        assert_eq!(
            emerging_glow(EMERGING_RISES + EMERGING_FALLS + 1.0),
            (0.0, false)
        );
        assert!((EMERGING_RISES + EMERGING_FALLS - 8.333_333).abs() < 1e-4);
    }

    #[test]
    fn the_skin_of_lava_pulses_between_a_quarter_and_three_quarters() {
        assert_eq!(lava_skin_grey(0.0), 128.0 / 255.0);
        let peak = std::f32::consts::FRAC_PI_8;
        assert_eq!(lava_skin_grey(peak), 192.0 / 255.0);
        assert_eq!(lava_skin_grey(3.0 * peak), 64.0 / 255.0);
    }

    #[test]
    fn a_vision_is_gold_or_red_by_its_type_and_pulses_by_the_real_clock() {
        // The Daemon's vision and Valor's ghost, and the state 22's other types, gold; any other
        // vision red.
        assert_eq!(VISIONS.map(vision), ["fx_multiTexBase06"; 2]);
        assert_eq!(vision(322), "fx_multiTexBase06");
        assert_eq!(vision(76), "fx_multiTexBase03");
        // 1.75·127.9 at 0, the sine's trough 191 and its crest 255 a quarter turn either way.
        assert_eq!(vision_grey(0.0), 223.0 / 255.0);
        let quarter = std::f64::consts::FRAC_PI_2 / 0.004;
        assert_eq!(vision_grey(quarter), 191.0 / 255.0);
        assert_eq!(vision_grey(3.0 * quarter), 255.0 / 255.0);
    }

    #[test]
    fn the_crosses_pulse_by_the_real_clock_and_a_skin_blinks_out_every_fifth() {
        assert_eq!(cross_skin_grey(0.0), 50.0 / 255.0);
        let peak = std::f64::consts::FRAC_PI_2 / 0.007;
        assert_eq!(cross_skin_grey(peak), 100.0 / 255.0);
        assert_eq!(cross_skin_grey(3.0 * peak), 0.0);
        assert!(skin_shows(1.9));
        assert!(!skin_shows(1.7));
        assert!(skin_shows(0.3));
        assert!(!skin_shows(0.1));
    }

    #[test]
    fn the_chain_lightning_leaps_to_the_nearest_foe_within_its_look_while_strikes_are_left() {
        let foes = [("far", 300.0), ("near", 120.0), ("beyond", CHAIN_LOOKS)];
        assert_eq!(chain_next(3, foes), Some("near"));
        assert_eq!(chain_next(1, [("far", 300.0)]), Some("far"));
        // None beyond its look, or once no strike is left.
        assert_eq!(chain_next(3, [("beyond", CHAIN_LOOKS)]), None);
        assert_eq!(chain_next(0, foes), None);
        assert_eq!(chain_next::<&str>(3, []), None);
    }

    #[test]
    fn a_follower_shares_the_war_cry_at_half_its_second_value_and_its_sign_within_500() {
        let cry = [
            (Effect::new(1, 0.5), 30.0),
            (
                Effect {
                    art: 1089,
                    ..Effect::new(2, 0.6)
                },
                20.0,
            ),
        ];
        let shared = war_cry_shared(&cry);
        let values: Vec<_> = shared
            .iter()
            .map(|(effect, seconds)| (effect.id, effect.art, effect.value, *seconds))
            .collect();
        assert_eq!(values, [(1, 0, 0.3, 30.0), (2, 1089, 0.3, 20.0)]);
        // A cry of one effect: no second value to halve.
        assert_eq!(war_cry_shared(&cry[..1])[0].0.value, 0.0);
        assert!(war_cry_signed(499.9) && !war_cry_signed(WAR_CRY_SIGN_WITHIN));
    }
}
