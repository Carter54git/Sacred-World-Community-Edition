//! The creatures that a sector keeps as it goes and puts back as it comes in (docs/re/spawning.md,
//! "The sectors' functions"): where each stood ([`Stood`], [`stood_of`], [`level_of`]), the kept
//! placements ([`Kept`], [`keep`]) and their respawn behind its gate ([`Respawns`], [`tick`],
//! [`respawn`]), and what a kept one did as it went, which it takes up as it comes back ([`Left`],
//! [`leave`], [`take_up`]); docs/decisions/spawning.md, "Kept fills come back as they left" and
//! "Kept creatures made again from their records".

use bevy::ecs::world::World;

use super::*;

/// Where a creature that went with its sector stood, on which floor, which way it faced, its
/// health, and whether a bonus against the undead marked it (`undead::Marked`, #3385): none for a
/// body that its dialogue holds (#2457), which lies there.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Stood {
    pub(super) cell: (u32, u32),
    pub(super) layer: i32,
    /// The heading it faced, in a placement's degrees ([`degrees`]), as the original's creature
    /// keeps its direction `+0x70` in its record (`0x44FC50`, #3744).
    pub(super) heading: f32,
    /// Its health as it went, which it comes back with, wounded where it was wounded
    /// (docs/decisions/spawning.md, "Kept fills come back as they left").
    pub(super) health: fight::Health,
    pub(super) marked: bool,
}

impl Stood {
    /// Whether it is a body that lies there ([`stood_of`]).
    pub(super) fn lies(&self) -> bool {
        self.health.current == 0
    }

    /// The sector of its cell.
    pub(super) fn sector(&self) -> (u32, u32) {
        let side = u32::try_from(SIDE).unwrap_or(64);
        (self.cell.0 / side, self.cell.1 / side)
    }
}

/// A creature made by a `FillRegion` (`0x47C610`, outside an `Enter`) waiting for its sector to
/// come in: spawned anew at `level` on first entry (`stood == None`), or respawned where it stood
/// (`stood == Some(stood)`) after sector exits and saves, persisting across area changes.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct RegionCreature {
    pub(super) placement: Placement,
    pub(super) level: u32,
    pub(super) stood: Option<Stood>,
}

/// What became of the placed creatures ([`Placed`]) that went with their sectors
/// (docs/decisions/spawning.md, "Sectors' fills kept through a save").
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from another saved type of its name, which the saves' layout test traces by
// name (#2306); RON writes no struct names.
#[serde(rename = "KeptCreatures")]
pub(super) struct Kept {
    /// The kept placements that went, by index: where each stood or its held body lies, or
    /// `None` once killed.
    #[serde(with = "crate::saves::fixed::sorted_map")]
    pub(super) went: HashMap<usize, Option<Stood>>,
    /// The kept placements spawned, living somewhere: not placed again while they are.
    #[serde(with = "crate::saves::fixed::sorted_set")]
    pub(super) out: HashSet<usize>,
    /// The living creatures of the fills that stood in each sector as it went.
    #[serde(serialize_with = "crate::saves::sorted::map")]
    pub(super) filled: HashMap<(u32, u32), Vec<(Placement, Stood)>>,
    /// The persistent creatures made by `FillRegion` (`0x47C610`, outside an `Enter`) waiting for
    /// their sectors, by sector: never evicted by `FillSector` area switches (`0x94E080`), never
    /// setting a sector's fill time (`+0x59C`), and dropped once killed.
    #[serde(default, serialize_with = "crate::saves::sorted::map")]
    pub(super) region_kept: HashMap<(u32, u32), Vec<RegionCreature>>,
    /// The sectors that kept a time, keeping a fill's living creature as they went (`+0x59C`).
    #[serde(serialize_with = "crate::saves::sorted::set")]
    pub(super) times: HashSet<(u32, u32)>,
    /// The area whose sector filled last (`0x94E080`).
    pub(super) last: Option<u16>,
    /// The next serial of a creature made in play (`names::Id::Born`, #3755).
    pub(super) born: u32,
    /// The world's time of each sector's respawn's gate's last pass, by [`Self::clock`] (#3786).
    #[serde(serialize_with = "crate::saves::sorted::map")]
    pub(super) passed: HashMap<(u32, u32), f64>,
    /// The world's time since the game began, in seconds, which a pause stands and a save keeps:
    /// the respawn's gate's clock, in place of the original's real clock.
    pub(super) clock: f64,
    /// The sectors that were in the world at a save, whose first coming after its load puts back
    /// what they kept whatever the gate and the area, as their creatures stood in the world
    /// (#3761), as the original's sectors of the bit `0x800` run no `Enter` at a load.
    #[serde(serialize_with = "crate::saves::sorted::set")]
    pub(super) standing: HashSet<(u32, u32)>,
}

/// The respawn's bounds (`Respawn`, `DungeonRespawn` of the balance): the seconds a sector waits
/// after its gate last passed before it may fill anew, a dungeon's longer.
#[derive(Clone, Copy, Debug)]
pub(super) struct Respawns {
    pub(super) open: f32,
    pub(super) dungeon: f32,
}

/// The balance's respawn's bounds, 300 and 1,000 s where `tables/balance.ron` lacks them.
pub(super) fn respawns(balance: Option<&opensacred_data::tables::Balance>) -> Respawns {
    let bound = |name, default| balance.and_then(|b| b.f32(name)).unwrap_or(default);
    Respawns {
        open: bound("Respawn", 300.0),
        dungeon: bound("DungeonRespawn", 1_000.0),
    }
}

/// What a sector that comes in does with its fills ([`Kept::enter`]).
pub(super) struct Entered {
    /// The fills' living creatures that went with it, put back where they stood.
    pub(super) back: Vec<(Placement, Stood)>,
    /// Whether its fills make their creatures anew.
    pub(super) fill: bool,
    /// Whether the sector came from a save's standing set, so its waters' crabs and fish are made
    /// anew (docs/decisions/saves.md, "Crabs and fish made anew at a load").
    pub(super) loaded: bool,
}

/// What a sector that comes in does with a kept placement.
#[derive(Debug, PartialEq)]
pub(super) enum Again {
    /// Places it as its record has it, the first time.
    Anew,
    /// Places it where it stood, with its health.
    AtStood(Stood),
    /// Places nothing: it was killed, or it stands somewhere still.
    Not,
}

impl Kept {
    /// A new serial of a creature made in play.
    pub(super) fn mint(&mut self) -> u32 {
        let serial = self.born;
        self.born = self.born.wrapping_add(1);
        serial
    }

    /// What becomes of kept placement `index` as its sector comes in.
    pub(super) fn again(&self, index: usize) -> Again {
        if self.out.contains(&index) {
            return Again::Not;
        }
        match self.went.get(&index) {
            None => Again::Anew,
            Some(Some(stood)) => Again::AtStood(*stood),
            Some(None) => Again::Not,
        }
    }

    /// What sector `at` does with its fills as it comes in, `filling` its area where it has fills,
    /// `area_of` another sector's (`FillSector`, `0x47CCEC`…`0x47CDEF`, the sector's information's
    /// byte `+0xD7`; docs/re/spawning.md, "The sectors' functions"): within `bound` seconds of
    /// its respawn's gate's last pass it fills nothing, the creatures it kept coming back and all
    /// else as it is (docs/decisions/spawning.md, "Respawn's gate as meant"); else the gate
    /// passes, and where it kept a time and its area filled last, the creatures it kept come
    /// back, none where it kept none, and it fills nothing; else it fills anew, dropping what it
    /// kept, and an area other than the last drops what every sector of another area kept, its
    /// time and its gate's pass. A sector of no fills puts back what it kept (`0x4939F0`).
    pub(super) fn enter(
        &mut self,
        at: (u32, u32),
        filling: Option<u16>,
        bound: f64,
        area_of: impl Fn((u32, u32)) -> u16,
    ) -> Entered {
        let back = self.filled.remove(&at).unwrap_or_default();
        if self.standing.remove(&at) {
            return Entered {
                back,
                fill: false,
                loaded: true,
            };
        }
        let Some(area) = filling else {
            return Entered {
                back,
                fill: false,
                loaded: false,
            };
        };
        if self
            .passed
            .get(&at)
            .is_some_and(|&pass| self.clock < pass + bound)
        {
            bevy::log::debug!("npcs: {at:?} fills no sooner than {bound} s after its last");
            return Entered {
                back,
                fill: false,
                loaded: false,
            };
        }
        self.passed.insert(at, self.clock);
        if self.times.contains(&at) && self.last == Some(area) {
            return Entered {
                back,
                fill: false,
                loaded: false,
            };
        }
        if self.last != Some(area) {
            bevy::log::debug!("npcs: the area {area} fills after {:?}", self.last);
            self.filled.retain(|&sector, _| area_of(sector) == area);
            self.times.retain(|&sector| area_of(sector) == area);
            self.passed.retain(|&sector, _| area_of(sector) == area);
            self.last = Some(area);
        }
        Entered {
            back: Vec::new(),
            fill: true,
            loaded: false,
        }
    }

    /// Where the kept placement `index` of the cell `cell` lives away from the world
    /// (`Npcs::lives_away`): nowhere while it is in the world, where it stood once it went
    /// living, nowhere once killed or lying dead, and at its own cell before it was ever placed
    /// where its maker `made` it already.
    pub(super) fn away(&self, index: usize, cell: (u32, u32), made: bool) -> Option<(u32, u32)> {
        if self.out.contains(&index) {
            return None;
        }
        match self.went.get(&index) {
            Some(stood) => stood.filter(|stood| !stood.lies()).map(|stood| stood.cell),
            None => made.then_some(cell),
        }
    }

    /// Where the body of the kept placement `index` lies away from the world, its dialogue holding
    /// it (#2457).
    pub(super) fn lies(&self, index: usize) -> Option<(u32, u32)> {
        if self.out.contains(&index) {
            return None;
        }
        self.went
            .get(&index)
            .copied()
            .flatten()
            .filter(Stood::lies)
            .map(|stood| stood.cell)
    }

    /// Notes that a placed creature is spawned.
    pub(super) fn spawned(&mut self, placed: &Placed) {
        if let Source::Kept(index) = placed.source {
            self.out.insert(index);
        }
    }

    /// Notes that a placed creature goes, `stood` where it stood if it lives: a fill's living
    /// creature is kept whatever its class and its health, the undead and one at 1 health among
    /// them (docs/decisions/spawning.md, "Undead fills kept"), and comes back with the health it
    /// went with ("Kept fills come back as they left").
    pub(super) fn gone(&mut self, placed: &Placed, stood: Option<Stood>) {
        match &placed.source {
            Source::Kept(index) => {
                self.out.remove(index);
                self.went.insert(*index, stood);
            }
            Source::Filled(placement) => {
                // Kept while it lives with the sector it stood in, not the one that filled it,
                // which keeps a time then (`0x4954C0`, `0x495664`).
                if let Some(stood) = stood.filter(|stood| !stood.lies()) {
                    let sector = stood.sector();
                    self.filled
                        .entry(sector)
                        .or_default()
                        .push(((**placement).clone(), stood));
                    self.times.insert(sector);
                }
            }
            Source::RegionFilled(placement) => {
                // Lacks the `Enter` fill mark (`+0x2B8` bit `0x80`, `0x4811B7`): persists across
                // sector exits and area changes in the sector it stood in without setting a
                // sector fill time.
                if let Some(stood) = stood {
                    let sector = stood.sector();
                    self.region_kept
                        .entry(sector)
                        .or_default()
                        .push(RegionCreature {
                            placement: (**placement).clone(),
                            level: stood.health.level,
                            stood: Some(stood),
                        });
                }
            }
        }
    }

    /// What it keeps once the creatures `standing` went, each where it stood or killed, as their
    /// sectors keep them going ([`Self::gone`]): a save keeps the sectors in the world so (#1959).
    pub(super) fn with_gone<'a>(
        &self,
        standing: impl IntoIterator<Item = (&'a Placed, Option<Stood>)>,
    ) -> Self {
        let mut kept = self.clone();
        for (placed, stood) in standing {
            kept.gone(placed, stood);
        }
        kept
    }
}

/// Counts the respawn's gate's clock and trigger latch timers, on the world's time, which a pause
/// stands (#3786; `cEvent_trigger` mode 2 `0x8092F0`).
pub(super) fn tick(time: Res<Time>, npcs: Option<ResMut<Npcs>>) {
    if let Some(mut npcs) = npcs {
        npcs.kept.clock += time.delta_secs_f64();
        let dt = time.delta_secs();
        if !npcs.latched.is_empty() {
            npcs.latched.retain(|_, left| {
                *left -= dt;
                *left > 0.0
            });
        }
    }
}

/// Spawns `placement`'s creature where it stood when it went with its sector, on that floor,
/// with the health and the level it had; a body that its dialogue holds lying there (#2457),
/// hired by none.
pub(super) fn respawn(
    commands: &mut Commands,
    placement: &Placement,
    stood: Stood,
    (heights, states, assets): (&Heights, &buildings::Buildings, &AssetServer),
    (rules, items, horses): (
        &fight::Rules,
        (&fight::Templates, &opensacred_rules::drops::Sockets),
        &HorseRows,
    ),
) -> Entity {
    let mut there = placement.clone();
    there.cell = stood.cell;
    there.layer = stood.layer;
    there.heading = stood.heading;
    if stood.lies() {
        there.hire = None;
    }
    bevy::log::debug!("npcs: {} back {stood:?}", placement.model);
    let entity = spawn(
        commands,
        &there,
        heights,
        states,
        assets,
        (stood.health.level, rules, items, horses),
    );
    commands.entity(entity).insert(stood.health);
    if stood.lies() {
        commands.entity(entity).insert(Dies::fallen());
    }
    if stood.marked {
        commands.entity(entity).insert(crate::undead::Marked);
    }
    entity
}

/// Where the placed creature `placed` that goes with its sector stood, `stood`, to be kept: none
/// for a dryad ghost's dummy, which ends with its ghost as the sector goes, so that the sector
/// fills anew at a later coming (docs/decisions/ai.md, "Dryad ghost and dummy end with their
/// sector").
pub(super) fn stood_kept(placed: &Placed, stood: Option<Stood>) -> Option<Stood> {
    match &placed.source {
        Source::Filled(placement) if placement.creature.0 == opensacred_rules::undead::DUMMY => {
            None
        }
        _ => stood,
    }
}

/// Notes what a placed creature leaves as it goes with its sector, or with the game (#329): a
/// kept one's place, floor and health, or where its body lies that its dialogue or the kept-body
/// bit (`undead::LIES_ON`, `0x4956D2`–`0x4956F1`) holds (#2457), or that it was killed, the
/// death's functions it still has (#656), the scripts' mark to rise again as the play left it,
/// and the steps of its script queue and what it did ([`leave`]), which it takes again as it
/// comes back, as a save keeps them (#5300, #5293); a fill's living one, with its sector.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn keep(
    removed: On<Remove<Placed>>,
    creatures: Query<(
        &Placed,
        &Transform,
        (
            Option<&crowd::InTheWay>,
            Option<&crate::riding::Ridden>,
            Option<&Corpse>,
            Option<&crate::spells::Changed>,
        ),
        Option<&fight::Health>,
        (Has<Dies>, Has<Talk>),
        (Option<&OnDeath>, Option<&ScriptQueue>),
        (Has<Remade>, Has<crate::undead::Marked>, Has<RisesAgain>),
    )>,
    (heights, real): (Option<Res<Heights>>, Option<Res<Time<bevy::time::Real>>>),
    npcs: Option<ResMut<Npcs>>,
) {
    let (
        Ok((
            placed,
            transform,
            (way, ridden, corpse, changed),
            health,
            (dying, talk),
            (on_death, queue),
            (remade, marked, rises),
        )),
        Some(mut npcs),
    ) = (creatures.get(removed.entity), npcs)
    else {
        return;
    };
    // What it did as it went ([`leave`]), kept below where it goes living.
    let left = match placed.source {
        Source::Kept(index) => npcs.left.remove(&index),
        Source::Filled(_) | Source::RegionFilled(_) => None,
    };
    // A creature changed into an animal stands where it is hidden (#3767).
    let way = way.or_else(|| changed.map(crate::spells::Changed::way));
    let Some(level) = level_of(way, ridden, corpse) else {
        return;
    };
    // A creature made again by a `RegionChange` leaves its place to its new self (#1064).
    if remade {
        return;
    }
    if let Source::Kept(index) = placed.source
        && let Some(placement) = npcs.placements.get_mut(index)
    {
        placement.on_death = on_death
            .map(|on_death| on_death.0.clone())
            .unwrap_or_default();
        // As a hero's strike may have cleared it or Sharifa taken it (`fight::marked_after`).
        placement.rises = rises;
    }
    let stood = stood_kept(
        placed,
        stood_of(
            (transform, level),
            health,
            (dying, body_held(talk, corpse)),
            heights.as_deref(),
        )
        .map(|stood| Stood { marked, ..stood }),
    );
    // Its queue's steps and what it did, which the original's spared object keeps off the timer
    // and takes up at its sector's return (docs/re/movement.md, "The active sectors"): a quest's
    // walk and the function its queue calls after it, its walk, its mind, its effects' seconds;
    // a body that its dialogue holds its queue alone, lying as it lay.
    if let (Source::Kept(index), Some(stood)) = (&placed.source, stood) {
        let now = real.map_or(0.0, |real| real.elapsed_secs_f64());
        let saved = queue.map(|queue| queue.saved(now));
        if let Some(saved) = saved.filter(|saved| !saved.is_empty()) {
            bevy::log::debug!(
                "npcs: {} leaves a queue of {} steps",
                removed.entity,
                saved.0.len()
            );
            npcs.queues.insert(*index, saved);
        }
        if let Some(left) = left.filter(|_| !stood.lies()) {
            npcs.left.insert(*index, left);
        }
    }
    bevy::log::debug!(
        "npcs: {} of {:?} goes, {stood:?}",
        removed.entity,
        placed.at
    );
    npcs.kept.gone(placed, stood);
    // One that stood in another sector's cell, walked or teleported there, comes back with that
    // sector (#2453): the prince's company of quest 55 in the catacombs' hideout.
    if let (Source::Kept(index), Some(stood)) = (&placed.source, stood) {
        let sector = stood.sector();
        let filed = npcs
            .by_sector
            .get(&sector)
            .is_some_and(|list| list.contains(index));
        if !filed {
            npcs.file_under(*index, sector);
        }
    }
}

/// What a kept creature did as it went with its sector, as a save keeps a creature's doing
/// (`doings::Doing`), its references by the names of its own table: which it takes up as its
/// sector brings it back ([`take_up`]); docs/decisions/spawning.md, "Kept creatures made again
/// from their records".
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Left {
    /// Its doing, without the parts whose other half is another creature (`Doing::alone`).
    pub(super) doing: crate::doings::Doing,
    /// The names that its references point at.
    pub(super) refs: crate::names::Refs,
}

/// What `entity` leaves of what it does ([`Left`]), none where it does nothing that a save
/// keeps: as it goes with its sector ([`leave`]), or as a save keeps it beyond the sectors that a
/// load brings in (`creatures`).
pub(super) fn left_of(world: &World, entity: Entity) -> Option<Left> {
    let doing = crate::doings::Doing::of(world, entity)?.alone();
    let mut refs = crate::names::Refs::default();
    let mut saving = crate::names::Saving {
        world,
        refs: &mut refs,
    };
    let doing = crate::names::mapped(doing, &mut saving);
    Some(Left { doing, refs })
}

/// Notes what each kept creature of `gone` does ([`Left`]) before their despawns as their
/// sectors go (`sectors::stream`), which [`keep`] keeps for each that leaves standing alive.
pub(crate) fn leave(world: &mut World, gone: &[Entity]) {
    let left: Vec<(usize, Left)> = gone
        .iter()
        .filter_map(|&entity| {
            let Source::Kept(index) = world.get::<Placed>(entity)?.source else {
                return None;
            };
            Some((index, left_of(world, entity)?))
        })
        .collect();
    if let Some(mut npcs) = world.get_resource_mut::<Npcs>()
        && !left.is_empty()
    {
        npcs.left.extend(left);
    }
}

/// What a kept creature that came back with its sector left as it went, which [`take_up`] gives
/// it in its first frame.
#[derive(Component, Debug)]
pub(super) struct TakesUp(pub(super) Left);

/// Gives each creature that came back with its sector what it did as it went ([`TakesUp`]), its
/// references mapped to the creatures that bear their names now, none where none does: once all
/// of the frame's placements bear their names, so that two that went together find each other,
/// and before the steps and the thoughts of that frame (#5293).
pub(super) fn take_up(world: &mut World) {
    let mut coming = world.query_filtered::<Entity, With<TakesUp>>();
    let coming: Vec<Entity> = coming.iter(world).collect();
    for entity in coming {
        let Some(TakesUp(left)) = world.entity_mut(entity).take::<TakesUp>() else {
            continue;
        };
        let (doing, lost) = crate::saves::loaded(world, &left.refs, left.doing);
        bevy::log::debug!("npcs: {entity} takes up what it did, {lost} of its references lost");
        doing.give(world, entity);
    }
}

/// The level a creature stands or lies on: its place's in the others' `way`, a ridden horse's kept
/// aside under its rider (#2288), or where its `corpse` fell, its place in the way gone.
pub(crate) fn level_of(
    way: Option<&crowd::InTheWay>,
    ridden: Option<&crate::riding::Ridden>,
    corpse: Option<&Corpse>,
) -> Option<Level> {
    way.or_else(|| ridden.and_then(crate::riding::Ridden::way))
        .map(|way| way.level)
        .or_else(|| corpse.map(|corpse| corpse.level))
}

/// Whether a dead creature's body is held by a dialogue or the kept-body bit (`+0x1F4` bit
/// `0x2000`, `0x4956D2`–`0x4956F1`; docs/re/ai.md, "The kept body's bit"; docs/re/spawning.md,
/// "The sectors' functions").
pub(super) fn body_held(talk: bool, corpse: Option<&Corpse>) -> bool {
    talk || corpse.is_some_and(|corpse| corpse.flags & opensacred_rules::undead::LIES_ON != 0)
}

/// Where a creature at `transform` on `level` stands as it goes, on its floor with its `health`;
/// none once killed or dying, but a dead one's body held by a dialogue or `undead::LIES_ON`
/// (`0x53ECA0`, `0x4956D2`–`0x4956F1`; [`body_held`], #2457), which lies there with no health
/// ([`Stood::lies`]).
pub(super) fn stood_of(
    (transform, level): (&Transform, Level),
    health: Option<&fight::Health>,
    (dying, held): (bool, bool),
    heights: Option<&Heights>,
) -> Option<Stood> {
    let (x, y) = paths::cell_of(transform.translation.x, transform.translation.z);
    let layer = heights
        .and_then(|heights| heights.floor(level))
        .map_or(0, |(_, floor)| i32::from(floor));
    let (Ok(x), Ok(y), Some(&health)) = (u32::try_from(x), u32::try_from(y), health) else {
        return None;
    };
    let health = match (dying, held) {
        (false, _) if health.current > 0 => health,
        (true, true) => fight::Health {
            current: 0,
            ..health
        },
        _ => return None,
    };
    Some(Stood {
        cell: (x, y),
        layer,
        heading: heading_of(transform.rotation),
        health,
        marked: false,
    })
}

#[cfg(test)]
mod tests;
