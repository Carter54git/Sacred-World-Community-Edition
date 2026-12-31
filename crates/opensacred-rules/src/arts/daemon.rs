//! The Daemon's arts (docs/re/arts.md, "The Daemon's"): her forms and their ends on the ground
//! ([`FORM`], [`formed_slots`], [`landing`], [`drowning`], [`form`]), her charge's flight
//! ([`charge_flight`]), the burns ([`Burn`]), her ring of poison and the emperor's fan of bolts
//! ([`ring_poison`], [`fan`]) and her blast ([`Blast`]).

use super::*;

/// The Daemon's art of her form, 1094, and its effect, keyed by it (`0x584B16`, docs/re/arts.md,
/// "The effects", 50).
pub const FORM: u16 = 1094;
pub const FORMED: u32 = 50;
/// The most seconds that the Daemon's form and her forms of fire, poison and energy last (the
/// float `0x8910E0`).
pub const FORM_SECONDS_MOST: f32 = 180.0;
/// The effect that each of her forms of fire, poison and energy gives, keyed by her form, its
/// values not taken (docs/re/arts.md, "The Daemon's").
pub const FORM_MARK: u32 = 60;

/// The Daemon's clips while an effect [`FORMED`] lies in her list, whatever its key and its
/// seconds, and she does not ride (`0x5467A0` at `0x5469F2`–`0x546A69`, docs/re/motions.md, "The
/// Daemon's form"): standing and in her stance, moving at either gait, and every plain strike and
/// shot. Their top bone raises her off the ground: she soars by her clips alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormedSlots {
    pub stand: u16,
    pub moving: u16,
    pub strike: u16,
}

/// The [`FormedSlots`] of the Daemon holding what is of `class`: 145 standing, 148 moving and 147
/// striking, and holding the class 2 alone 146 and 149, the other two-handed classes taking the
/// first two.
pub fn formed_slots(class: u8) -> FormedSlots {
    let two = class == 2;
    FormedSlots {
        stand: if two { 146 } else { 145 },
        moving: if two { 149 } else { 148 },
        strike: 147,
    }
}

/// Whether the order's test refuses `art` where its maker stands (`0x51D840`; docs/re/arts.md, "The
/// Daemon's"), `town` where its cell is a building's footprint (the ground's bit 0,
/// `0x635240`; seen: a settlement's ground alone refuses nothing), `walkable` where it may be
/// walked on (`0x636890`), `wading` while an effect keyed by [`FORM`] holds: her 1094 on a town's
/// cell (its case `0x446`), which would take the form off her at once; and her forms 1097 to 1100
/// wading where she may not walk (its cases `0x449` to `0x44C`, `0x51DAC7`–`0x51DAFF`), over the
/// water or the fence that 1094's form lets her onto.
pub fn refused_where(art: u16, (town, walkable): (bool, bool), wading: bool) -> bool {
    match art {
        FORM => town,
        1097..=1100 => wading && !walkable,
        _ => false,
    }
}

/// Whether `art` is one of the Daemon's forms, 1094 and 1097 to 1100, which the launch's test
/// passes for a maker of the type 9 (`0x51D840`) and which change her own form alone, never a
/// friend's (docs/re/arts.md, "The special weapon arts").
pub fn forms(art: u16) -> bool {
    art == FORM || (1097..=1100).contains(&art)
}

/// The effect that strikes the Daemon whose form ends where she may not stand, keyed by
/// [`DAEMON_FORM`] (`0x5881A0`): 55.
pub const DROWNS: u32 = 55;

/// Whether the Daemon in her form of 1094 may step onto a cell of the ground that the client's test
/// of a cell refuses, by its ground byte (`+0x1F`) and its first corner heights (`+0x10` to
/// `+0x13`), as `0x4EBCA0` lets a creature of an effect keyed by 1094 (at `0x4EBD62`) or a flyer
/// aloft (`+0x1F4` `0x200000`): a cell of the low nibble 2, those an arrow flies over, the ponds,
/// the fences and the walls, with a corner below 2, signed (**hypothesis**: the shallow water and
/// the low fences).
pub fn wades(ground: u8, heights: [i8; 4]) -> bool {
    ground & 0xF == 2 && heights.iter().any(|&height| height < 2)
}

/// The seconds of her form within which a number counts them down over the Daemon (`0x5635BB`).
pub const COUNTS_DOWN: f32 = 5.5;

/// The number that counts the Daemon's form down over her at a tick that took its seconds from
/// `before` to `after`, and its colour (ARGB), where she stands on a cell she may walk on or not
/// (`walkable`): at each whole second crossed below 5.5 s, the seconds rounded (`0x5635BB`, the
/// engine's event 6, as the townsfolk's lines), in [`countdown_colour`].
pub fn countdown(before: f32, after: f32, walkable: bool) -> Option<(u32, u32)> {
    let crossed = f64::from(before).trunc() > f64::from(after);
    if !crossed || after >= COUNTS_DOWN || after < 0.0 {
        return None;
    }
    let shown = u32::try_from(crate::fight::truncated(f64::from(after) + 0.5)).ok()?;
    Some((shown, countdown_colour(after, walkable)))
}

/// The countdown's colour at `left` seconds of the form (ARGB, `0x5635BB`): yellow, `0xFFF2FF00`,
/// where he may walk on his cell; else red, `0xFFFF0000`, from 1 s, and above it orange, its red
/// `0xF2` and `⌊13/s⌋`, its green `0xFF` less `⌊255/s⌋`, toward red as the seconds go.
pub fn countdown_colour(left: f32, walkable: bool) -> u32 {
    if walkable {
        return 0xFFF2_FF00;
    }
    if left <= 1.0 {
        return 0xFFFF_0000;
    }
    let left = f64::from(left);
    let red = crate::fight::truncated(-13.0 / left);
    let green = crate::fight::truncated(-255.0 / left);
    let rgb = 0xFF_F2FF + green - (red << 8);
    u32::try_from((rgb << 8) & 0xFFFF_FFFF).unwrap_or(0xFFFF_0000)
}

/// How far about the Daemon, in cells, her form's end on a cell she may not stand on looks for one
/// she may (`0x5881A0`).
pub const LANDS_WITHIN: i32 = 5;

/// The cell the Daemon is put on as her form ends on `at`, a cell she may not stand on: one at
/// random of the first ring about her, 1 to 5 cells off, that holds one she may (`walkable`,
/// `0x636C10`, `0x5FC8B0` in `0x5881A0`; the rings square, `0x58813B`–`0x588223`);
/// none where none does, and she drowns ([`drowning`]).
pub fn landing(
    (x, y): (i32, i32),
    walkable: impl Fn((i32, i32)) -> bool,
    dice: &mut impl crate::spawning::Dice,
) -> Option<(i32, i32)> {
    (1..=LANDS_WITHIN).find_map(|ring| {
        let cells: Vec<(i32, i32)> = (-ring..=ring)
            .flat_map(|dy| (-ring..=ring).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| dx.abs().max(dy.abs()) == ring)
            .map(|(dx, dy)| (x + dx, y + dy))
            .filter(|&cell| walkable(cell))
            .collect();
        let count = u32::try_from(cells.len()).ok().filter(|&n| n > 0)?;
        cells.get(usize::try_from(dice.below(count)).ok()?).copied()
    })
}

/// How long the drowning's effect 55 holds, renewed while the Daemon lives, and how often it
/// strikes her (`0x5881A0`).
pub const DROWNING_SECONDS: f32 = 5.0;
pub const DROWNING_EVERY: f32 = 0.5;

/// The strike of the drowning's effect 55 that the Daemon's form gives her as it ends where she
/// may not stand and none can take her, by her health: a tenth of it and 1, its whole value, which
/// strikes her from herself every 0.5 s (`0x5881A0`, the hit's kind `0x11`).
pub fn drowning(health: u32) -> u32 {
    health / 10 + 1
}

/// What a form of the Daemon's `record` gives at the level in play `level` ([`Style::Form`],
/// `0x5192E0`), as a [`Boon`]: as it starts, the effects keyed by 1094, 1097 to 1100 and
/// [`DAEMON_FORM`] taken off her (`0x51C5F0`, `0x5888F0`), and again below 0.3 left of its clip on
/// its target of a hero's class (`0x51A3D8`), a form made on herself passing that over; then
/// for `[+0x50] + [+0x54]·L` seconds (44 + L) at most 180:
///
/// - 1097: the effects 3 (the physical damage's multiplier) of `([+0x60] + [+0x64]·L) / 100`
///   and 1 (`A`'s) of `([+0x68] + [+0x6C]·L) / 100`, 0.15 + 0.05·L each, keyed by
///   [`DAEMON_FORM`], and 7 (the first resistance) of `[+0x58] + [+0x5C]·L` (10 + 20·L), keyed by
///   the art (`0x51A6C9`);
/// - 1098, 1099 and 1100: the effect 53 (`fight::effects::TURNS`) of the whole value `L`, the
///   value `[+0x6C] / 1000` (0.871) and the level `0x100`, `0x300` or `0x200`, keyed by
///   [`DAEMON_FORM`], turning `1 − 0.871^L` of the physical damage into fire, poison or magic
///   ([`crate::fight::turned`]); and the effect 8, 10 or 9 (that kind's resistance) of 10 + 20·L,
///   keyed by the art (`0x51A77E`), its whole value `L`: while it holds, the recompute raises a
///   kind's second multiplier by `0.02·L` ([`crate::fight::form_rise`]);
///
/// each with the effect 60 keyed by [`DAEMON_FORM`] (its whole value, an id, not kept).
pub fn form(record: &WeaponArt, level: u32) -> Option<Boon> {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    let whole = |[base, step]: [i32; 2]| l.mul_add(f64::from(step), f64::from(base));
    let art = u32::from(record.id);
    let keyed = |id, whole, value, art| Effect {
        id,
        whole,
        value,
        art,
        level: 0,
    };
    let seconds = by_level(record.factor).min(FORM_SECONDS_MOST);
    let resistance = by_level(record.value_58);
    let aura = narrow(f64::from(record.value_68[1]) / 1000.0);
    // The damage's turning of the whole value `L` and the kinds from the physical to the
    // form's.
    let turns = |kinds| Effect {
        level: kinds,
        ..keyed(
            crate::fight::effects::TURNS,
            i32::try_from(level).unwrap_or(i32::MAX),
            aura,
            DAEMON_FORM,
        )
    };
    // The form's resistance, its whole value its level, which its rise takes.
    let resists = |id| {
        keyed(
            id,
            i32::try_from(level).unwrap_or(i32::MAX),
            resistance,
            art,
        )
    };
    let mut effects = match record.id {
        1097 => vec![
            keyed(
                crate::fight::effects::DAMAGE,
                0,
                narrow(whole(record.value_60) * 0.01),
                DAEMON_FORM,
            ),
            keyed(
                crate::fight::effects::ATTACK,
                0,
                narrow(whole(record.value_68) * 0.01),
                DAEMON_FORM,
            ),
            keyed(crate::fight::effects::RESISTANCE, 0, resistance, art),
        ],
        1098 => vec![turns(0x100), resists(8)],
        1099 => vec![turns(0x300), resists(10)],
        1100 => vec![turns(0x200), resists(9)],
        _ => return None,
    };
    effects.push(keyed(FORM_MARK, 0, 0.0, DAEMON_FORM));
    let off = vec![1094, 1097, 1098, 1099, 1100, DAEMON_FORM];
    Some(Boon {
        point: 0.7,
        effects: effects
            .into_iter()
            .map(|effect| (effect, seconds))
            .collect(),
        clears: off.clone(),
        starts: Vec::new(),
        replaces: off,
        ends: false,
    })
}

/// Whether the flight of a creature of the type `creature` ends at the first cell of its way that
/// it may not pass (`0x636A60`), where the last it passed put it (`0x44DFE0` at `0x44E3E6`): the
/// types up to 8, the heroes' but the Daemon's (9), whose flights and every other creature's go
/// over whatever lies under them.
pub fn flight_stops(creature: u32) -> bool {
    creature <= 8
}

/// The flight of the Daemon's charge to a target `distance` away (`0x5192E0` at `0x519CA6`): its
/// time in seconds, the distance times [`CHARGE_TIME`], and how high its middle flies ([`arc`]),
/// the distance times [`CHARGE_PEAK`] (seen: 0.096 s and 13.4 for 134).
pub fn charge_flight(distance: f32) -> (f32, f32) {
    (distance * CHARGE_TIME, distance * CHARGE_PEAK)
}

/// The seconds of the Daemon's charge's flight a unit of its distance (the float 1/1400 at
/// `0x8910DC`), and the part of its distance that its middle flies high (`0x890D9C`).
const CHARGE_TIME: f32 = f32::from_bits(0x3A3B_3EE7);
const CHARGE_PEAK: f32 = 0.1;

/// A burn of the effect 62, which the caster keeps keyed by its target (the adder `0x584DDB`;
/// docs/re/arts.md, "The Daemon's"): its damage in its kind for its seconds, a blow whenever its
/// count of seconds passes 1.0, at once at its first update ([`Burn::step`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burn {
    pub damage: f32,
    pub kind: usize,
    pub left: f32,
    count: f32,
}

impl Burn {
    /// A burn of `damage` in the damage kind `kind` (1 fire, 3 poison) for `seconds`.
    pub fn new(damage: f32, kind: usize, seconds: f32) -> Self {
        Self {
            damage,
            kind,
            left: seconds,
            count: 1.0,
        }
    }

    /// Steps it by `dt` seconds (`0x562730` at `0x563786`): its count takes them, and above 1.0 it
    /// strikes and starts again from 0; whether it strikes now.
    pub fn step(&mut self, dt: f32) -> bool {
        self.left -= dt;
        self.count += dt;
        let due = self.count > 1.0;
        if due {
            self.count = 0.0;
        }
        due
    }

    /// Whether its seconds are out.
    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    /// Its damages by kind, for the blow it strikes (held at 65,534).
    pub fn damages(&self) -> [f32; 4] {
        let mut damages = [0.0; 4];
        if let Some(damage) = damages.get_mut(self.kind) {
            *damage = self.damage.min(65_534.0);
        }
        damages
    }
}

/// What is left of the clip of the Daemon's 1101, 1102 and 1103 below which each acts
/// (`0x8907E4`).
pub const DAEMON_ACTS: f32 = 0.3;

/// The item type of the Daemon's ring of poison (`FX_RINGOFPOISON`, `0x51B46E`), whose
/// `items.pak +0x14` size (`tables/items.ron`) sets the ring's reach besides a creature's size.
pub const RING_ITEM: u32 = 1008;

/// The Daemon's 1101's, 1102's and 1103's ratio `⌊([+0x60] + [+0x64]·L)/([+0x68] + [+0x6C]·L)⌋`
/// of `record` at the level in play `level`, 0 for a divisor not above 2⁻²³ (`0x5537B0`, the
/// float `0x890C9C`): the seconds of the burns of 1101 and 1102 (3 at the level 1), the count of
/// 1103's bolts on each side of its aim.
pub fn daemon_ratio(record: &WeaponArt, level: u32) -> u32 {
    let l = f64::from(level);
    let [a, b] = record.value_60.map(f64::from);
    let [c, d] = record.value_68.map(f64::from);
    let divisor = l.mul_add(d, c);
    if divisor <= f64::from(f32::EPSILON) {
        return 0;
    }
    u32::try_from(whole_units(l.mul_add(b, a) / divisor)).unwrap_or(0)
}

/// The poison of each blow of the Daemon's 1101 (and the fire of 1102's) of `record` at the
/// level in play `level`, her multiplier of the kind `multiplier` (1.0 for another caster):
/// `m·([+0x50] + [+0x54]·L)` taken whole (10 + 10·L).
pub fn ring_poison(record: &WeaponArt, level: u32, multiplier: f32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let value = f64::from(level).mul_add(step, base) * f64::from(multiplier);
    narrow(f64::from(i32::try_from(whole_units(value)).unwrap_or(0)))
}

/// The magic of each bolt of the Daemon's 1103 of `record` at the level in play `level`, her
/// magic multiplier `multiplier`: `m·([+0x58] + [+0x5C]·L)` taken whole (10 + 10·L).
pub fn fan_magic(record: &WeaponArt, level: u32, multiplier: f32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    let value = f64::from(level).mul_add(step, base) * f64::from(multiplier);
    narrow(f64::from(i32::try_from(whole_units(value)).unwrap_or(0)))
}

/// The directions of the `2n + 1` bolts of the Daemon's 1103 toward `aim`, the line to its target
/// or point (`0x51AF2B` to `0x51B0BC`, `0x51B170`): over `(2n + 1)·25/d` radians about it, `d` its
/// length held to 50 to 300, in even steps, so that neighbours lie about 25 apart at `d`. The
/// original takes the line, `d` and the turns in the effects' frame, which the bolts' flight
/// brings to the ground (docs/re/effects.md, "The frames of the offsets about a point"): `aim`
/// and the directions are the frame's, `aim` with its height, which counts in `d` and not in the
/// turns about the line on the ground.
pub fn fan(aim: [f32; 3], n: u32) -> Vec<[f32; 2]> {
    let length = aim[0].hypot(aim[1]).hypot(aim[2]);
    let d = f64::from(length.clamp(50.0, 300.0));
    let base = f64::from(aim[1]).atan2(f64::from(aim[0]));
    let count = 2 * n + 1;
    let total = f64::from(count) * 25.0 / d;
    let step = if n == 0 {
        0.0
    } else {
        total / f64::from(2 * n)
    };
    (0..count)
        .map(|i| {
            let angle = base - total / 2.0 + step * f64::from(i);
            let angle = if n == 0 { base } else { angle };
            [narrow(angle.cos()), narrow(angle.sin())]
        })
        .collect()
}

/// The course of a bolt of the Daemon's 1103 (`cParticleSystem_emperor`): its speed, 500, less 300
/// a second, for the 1.14 s of its rays, some 375 units, and on while the last of them lives
/// ([`crate::particles::EMPEROR_RAYS_LIVE`]).
pub const EMPEROR_COURSE: (f32, f32, f32) = (500.0, 300.0, 1.14);

/// How long the Daemon's blast lives, in seconds, and until when its radius grows (its system's
/// `0x7C1790` and `0x7C1890`).
pub const BLAST_LIFE: f32 = 3.0;
pub const BLAST_GROWS: f32 = crate::particles::RING_SPREADS;

/// The Daemon's blast as her charge lands, the object 1168 (`FX_KAMIKAZE`; docs/re/arts.md, "The
/// Daemon's", the objects 1168 and 842): its most radius `R`, `[+0x58] + [+0x5C]·L` at most
/// `[+0x60]` taken whole (150 + 2·L at most 400), the factor of its strikes,
/// `[+0x50] + [+0x54]·L` ([`factor`], 1.35 + 0.15·L), and its knockback's strength `[+0x64]`
/// (20; the FX event `0x92`, `0x51A231`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Blast {
    pub most: f32,
    pub factor: f32,
    pub strength: f32,
}

impl Blast {
    /// The blast of the charge `record` at the level in play `level`.
    pub fn of(record: &WeaponArt, level: u32) -> Self {
        let [base, step] = record.value_58.map(f64::from);
        let most = f64::from(level)
            .mul_add(step, base)
            .min(f64::from(record.value_60[0]));
        Self {
            most: narrow(f64::from(
                i32::try_from(whole_units(most)).unwrap_or(i32::MAX),
            )),
            factor: factor(record, level),
            strength: narrow(f64::from(record.value_60[1])),
        }
    }

    /// Its radius at its time `t` in seconds, its last `last` (set as it is drawn, `0x7C1890`):
    /// `R·t` taken whole below [`BLAST_GROWS`], then three quarters of the last taken whole, so
    /// that it falls to nothing within a few frames.
    pub fn radius(&self, t: f32, last: f32) -> f32 {
        let radius = if t < BLAST_GROWS {
            f64::from(self.most) * f64::from(t)
        } else {
            f64::from(last) * 0.75
        };
        narrow(f64::from(i32::try_from(whole_units(radius)).unwrap_or(0)))
    }

    /// The share of the Daemon's strike at a creature `distance` from her (`0x5ABD80` at
    /// `0x5B1EB1`): `(R − d)/R · max(1, f/2)`; none beyond `R`, where the original takes `R − d`
    /// as an unsigned number (**hypothesis**), a factor of some four thousand million over `R`
    /// (docs/decisions/arts.md, "Daemon's blast edge and level").
    pub fn share(&self, distance: u32) -> Option<f32> {
        let most = f64::from(self.most);
        let distance = f64::from(distance);
        (distance <= most && most > 0.0)
            .then(|| narrow((most - distance) / most * f64::from((self.factor * 0.5).max(1.0))))
    }
}
