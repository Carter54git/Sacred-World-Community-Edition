//! Sector streaming: the sectors around the hero's are built in the background (the ground's
//! tile sheets, stacks and mesh, liquid surfaces and sprite quads, `terrain`, `liquids` and
//! `statics`) and spawned when ready; those far away go. A hero that arrives somewhere (the
//! game's start, a teleport, a command, its rise) finds the sectors in view about it whole: its
//! frame waits for them (#1650); under the fixed step it waits for the whole 3 × 3, so that what
//! enters the world does not depend on the window ([`Streamer::at_once`]). An effect that acts
//! and follows nothing ends as its sector leaves the 3 × 3 about the hero ([`EndsIdle`],
//! [`end_idle`]), and a creature there stands off the timer until it comes back ([`OffTimer`],
//! [`off_timer`]). The cells of the sectors that a walking creature's way reaches are read where
//! they are not yet ([`walkers_cells`]), and those of the sectors far from the hero go
//! ([`forget_cells`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use web_time::Instant;

use anyhow::Result;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};
use opensacred_data::world::{SIDE, Sector, Sprites, World};

use crate::fixed_step::{Fixed, HoldsSteps};
use crate::frame::Step;
use crate::game::AppState;
use crate::hero::{Body, Hero};
use crate::liquids::Liquids;
use crate::parallel::{self, Spread};
use crate::sheet_pool::SheetPool;
use crate::tables::Tables;
use crate::terrain::Heights;
use crate::{blended, daynight, iso, liquids, statics, terrain};

/// Sectors around the hero's that load: a radius of 1 is 3 × 3.
const LOAD_RADIUS: i64 = 1;
/// Loaded sectors farther than this go.
const KEEP_RADIUS: i64 = 2;
/// Sectors farther than this from the hero's along either axis have their cells taken out of
/// [`Heights`] ([`forget_cells`]): one past [`KEEP_RADIUS`], so that a kept sector's building
/// whose floors the sector beside it holds keeps them.
const CELLS_RADIUS: i64 = KEEP_RADIUS + 1;
/// The grid of sectors.
const GRID: i64 = 100;
/// Sectors built at once: Bevy compiles its pipelines on the same pool of threads.
const BUILDING_AT_ONCE: usize = 2;
/// Screen-pixel margin added to the camera view when pre-warming [`KEEP_RADIUS`] sectors in the
/// background at wide zoom (`zoom > 1.0`), so crossing a sector boundary finds approaching sectors
/// already built and staged without a synchronous [`Streamer::complete`] stall.
const WARM_MARGIN: Vec2 = Vec2::new(2_048.0, 1_024.0);
/// How far what a sector draws reaches past its cells' diamonds on the original's screen at zoom
/// 1, up, down, left and right, where the world's index does not tell (`SectorEntry::reach`,
/// written before #1656): the most of the 6,050 sectors.
const MOST_REACH: [u16; 4] = [2_034, 841, 1_139, 1_080];
/// The bytes of a sector's textures that go ahead of it in a frame, and one texture more, while
/// it comes in out of view ([`Built::stage`]): its ground's tile sheets that the pool does not
/// hold yet and its sprites' pages. An overworld sector brought 30 to 110 MB of its ground's
/// atlas, which the pool's sheets stand for since #2484, and its sprites' pages, which made the
/// frame it came in some 40 to 70 ms when they all went at once (#1651).
const UPLOAD_PER_FRAME: usize = if cfg!(target_arch = "wasm32") {
    2 << 20
} else {
    8 << 20
};

/// What every build reads: the asset directory, the world index, the sprite table and the
/// shadow atlas, relative to the asset directory, if the converted textures have it; and the
/// tables that the start and every game's load read, each parsed once (#830).
pub struct Shared {
    pub assets: PathBuf,
    pub world: World,
    pub sprites: Sprites,
    pub tables: Tables,
    pub shadows: Option<String>,
}

/// A sector built off the main thread.
pub struct Built {
    pub sector: Sector,
    ground: terrain::Ground,
    liquids: liquids::Surfaces,
    statics: statics::Statics,
}

/// How long a frame of the browser works on the sectors of a place that the hero arrives at, which
/// its one thread builds between the frames ([`Streamer::advance`]).
#[cfg(target_arch = "wasm32")]
const ARRIVAL_BUDGET: std::time::Duration = std::time::Duration::from_millis(8);
/// The sectors that the browser builds side by side for a hero that arrives, whose files it waits
/// for together.
#[cfg(target_arch = "wasm32")]
const ARRIVAL_JOBS: usize = 4;
/// [`UPLOAD_PER_FRAME`] while the hero arrives in the browser.
const ARRIVAL_UPLOAD: usize = 4 << 20;

/// The outcome of building a sector: `None` where the grid has no sector.
type Building = Result<Option<Built>>;

impl Built {
    /// Sends the sector's next tile sheets to the pool and adds its next textures to `images`,
    /// ahead of its entities ([`stage`]), `budget` bytes of them; answers whether any was left,
    /// false once they are all in.
    fn stage(&mut self, images: &mut Assets<Image>, pool: &mut SheetPool, budget: usize) -> bool {
        let (bytes, taken) = self.ground.stage(pool, budget);
        if bytes >= budget {
            return true;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let left = self.stage_strips(images, pool, budget - bytes);
            taken || left
        }
        #[cfg(not(target_arch = "wasm32"))]
        stage(
            self.statics.staged(),
            images,
            taken.then_some(bytes),
            budget,
        )
    }

    /// As [`stage`], in the browser, whose graphics process stands still for a whole page of some
    /// 20 MB: each page a strip at a time.
    #[cfg(target_arch = "wasm32")]
    fn stage_strips(
        &mut self,
        images: &mut Assets<Image>,
        pool: &mut SheetPool,
        budget: usize,
    ) -> bool {
        let mut written = 0;
        let mut any = false;
        for texture in self.statics.staged() {
            if matches!(texture, Staged::Added(_)) {
                continue;
            }
            any = true;
            if written >= budget {
                break;
            }
            written += texture.write(images, pool, budget - written);
        }
        any
    }

    /// Gives back to `pool` any tile sheets this sector already staged before it was discarded.
    fn release(&self, pool: &mut SheetPool) {
        for &sheet in self.ground.taken() {
            pool.release(sheet);
        }
    }
}

/// Adds the next of `textures` not added yet to `images`, `budget` bytes of them and one more, counting the bytes `added` this frame already, if any; answers whether any was left
/// to add.
#[cfg(not(target_arch = "wasm32"))]
fn stage<'a>(
    textures: impl Iterator<Item = &'a mut Staged>,
    images: &mut Assets<Image>,
    mut added: Option<usize>,
    budget: usize,
) -> bool {
    for texture in textures {
        if added.is_some_and(|added| added >= budget) {
            break;
        }
        if let Staged::Waiting(_) = texture {
            *added.get_or_insert(0) += texture.add(images);
        }
    }
    added.is_some()
}

/// A sector's texture, added to the assets ahead of its sector's entities ([`Built::stage`]), or
/// not yet: the render world uploads what is added in the frame it is added.
pub enum Staged {
    Waiting(Image),
    /// Its image added empty, its texels written up to the byte `written` (`sheet_pool::Strip`).
    #[cfg(target_arch = "wasm32")]
    Writing {
        handle: Handle<Image>,
        size: (u32, u32),
        pixels: Arc<Vec<u8>>,
        written: usize,
    },
    Added(Handle<Image>),
}

impl Staged {
    /// Writes its next `budget` bytes, a row of texels at the least, its image added to `images`
    /// first; answers the bytes.
    #[cfg(target_arch = "wasm32")]
    fn write(&mut self, images: &mut Assets<Image>, pool: &mut SheetPool, budget: usize) -> usize {
        if let Self::Waiting(image) = self {
            let size = (image.width(), image.height());
            let pixels = Arc::new(image.data.take().unwrap_or_default());
            *self = Self::Writing {
                handle: images.add(std::mem::take(image)),
                size,
                pixels,
                written: 0,
            };
        }
        let Self::Writing {
            handle,
            size,
            pixels,
            written,
        } = self
        else {
            return 0;
        };
        let before = *written;
        while *written - before < budget
            && let Some(part) =
                crate::sheet_pool::part(*size, *written, budget - (*written - before))
        {
            *written = part.texels.end;
            pool.write(handle.id(), part, pixels);
        }
        let bytes = *written - before;
        if *written >= pixels.len() || bytes == 0 {
            *self = Self::Added(std::mem::take(handle));
        }
        bytes
    }

    /// Adds it to `images` unless it is already; answers the bytes it added.
    #[cfg(not(target_arch = "wasm32"))]
    fn add(&mut self, images: &mut Assets<Image>) -> usize {
        let Self::Waiting(image) = self else {
            return 0;
        };
        let bytes = image.data.as_ref().map_or(0, Vec::len);
        *self = Self::Added(images.add(std::mem::take(image)));
        bytes
    }

    /// Its handle, added to `images` now if it was not before.
    pub fn handle(self, images: &mut Assets<Image>) -> Handle<Image> {
        match self {
            Self::Waiting(image) => images.add(image),
            #[cfg(target_arch = "wasm32")]
            Self::Writing { handle, .. } => handle,
            Self::Added(handle) => handle,
        }
    }
}

/// Builds sector `at`, spread as `spread` says: on its thread alone in the background, its
/// ground and its statics at once over the pool of the frame's wait while a frame waits for it
/// ([`parallel`]).
pub fn build(
    shared: &Shared,
    at: (u32, u32),
    spread: Spread,
    decoded: &terrain::Decoded,
) -> Building {
    let Some(sector) = terrain::read_sector(&shared.assets, &shared.world, at)? else {
        return Ok(None);
    };
    let (ground, statics) = parallel::join(
        spread,
        || terrain::build(&shared.assets, &shared.world, &sector, spread, decoded),
        || {
            statics::build(
                &shared.assets,
                &shared.world,
                &shared.sprites,
                shared.shadows.as_deref(),
                &sector,
                spread,
            )
        },
    );
    let liquids = liquids::build(&sector);
    Ok(Some(Built {
        sector,
        ground: ground?,
        liquids,
        statics: statics?,
    }))
}

/// How a step of a sector's build in the browser went ([`Streamer::web_step`]).
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Went {
    /// It waits for its files or for the worker.
    Waiting,
    /// It came on.
    On,
}

/// WebAssembly tasks share the browser thread. Yield between chunks of
/// offscreen work instead of decoding two entire sectors in one frame.
#[cfg(target_arch = "wasm32")]
struct WebJob {
    at: (u32, u32),
    sector: Sector,
    tiles: Vec<u32>,
    sprites: statics::WebSprites,
    ground: Option<terrain::Ground>,
}

#[derive(Resource)]
pub struct Streamer {
    #[cfg(target_arch = "wasm32")]
    jobs: Vec<WebJob>,
    #[cfg(target_arch = "wasm32")]
    decoded: terrain::Decoded,
    shared: Arc<Shared>,
    /// The entities of each spawned sector, in the order of their places, which the sectors
    /// spawned are taken in whatever the run.
    loaded: BTreeMap<(u32, u32), Vec<Entity>>,
    /// Entities adopted into a sector whose terrain and statics have not spawned yet, folded into
    /// [`Self::loaded`] once that sector spawns and unloaded with `far` sectors or on [`leave`]
    /// without marking the sector built or loaded.
    adopted: BTreeMap<(u32, u32), Vec<Entity>>,
    building: HashMap<(u32, u32), Task<Building>>,
    /// Built and waiting to spawn, one a frame.
    ready: Vec<((u32, u32), Built)>,
    /// Positions without a sector, or whose build failed: not tried again.
    missing: HashSet<(u32, u32)>,
    /// Whether the view waits for the sectors of the place that the hero arrives at
    /// ([`Self::view_waits`]).
    view_waits: bool,
}

impl Streamer {
    /// The sectors spawned, in the order of their places.
    pub fn sectors(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.loaded.keys().copied()
    }

    /// Whether sector `at` has been built and spawned into the world.
    pub fn is_loaded(&self, at: (u32, u32)) -> bool {
        self.loaded.contains_key(&at)
    }

    /// Marks sector `at` as spawned in tests without building its terrain and statics.
    #[cfg(test)]
    pub(crate) fn mark_loaded(&mut self, at: (u32, u32)) {
        self.loaded.entry(at).or_default();
    }

    /// The area of the sector at `at` in the world's index, which the client turns into a region
    /// (docs/re/sound.md); `None` where the world has no sector.
    pub fn area(&self, at: (u32, u32)) -> Option<u8> {
        self.shared
            .world
            .sectors
            .iter()
            .find(|entry| (entry.x, entry.y) == at)
            .map(|entry| entry.area)
    }

    /// Makes `entity` part of sector `at`: it goes when the sector goes, and leaves the sector's
    /// list when it goes before ([`forget`]). Adopting into a sector not yet in [`Self::loaded`]
    /// queues `entity` in [`Self::adopted`] so the sector still streams its ground and statics.
    pub fn adopt(&mut self, commands: &mut Commands, at: (u32, u32), entity: Entity) {
        if let Some(entities) = self.loaded.get_mut(&at) {
            entities.push(entity);
        } else {
            self.adopted.entry(at).or_default().push(entity);
        }
        commands.entity(entity).try_insert(InSector(at));
    }

    /// Takes `entity` from its sector, which no longer despawns it: a creature that the scripts
    /// hire goes with the hero wherever it goes (#657).
    pub fn disown(&mut self, entity: Entity) {
        for entities in self.loaded.values_mut() {
            entities.retain(|&kept| kept != entity);
        }
        self.adopted.retain(|_, entities| {
            entities.retain(|&kept| kept != entity);
            !entities.is_empty()
        });
    }

    /// Reads sector `at`'s terrain cells into `heights` when absent and not already marked
    /// missing; returns `true` when new cells were added so callers can apply trigger patches.
    pub(crate) fn ensure_cells(&mut self, at: (u32, u32), heights: &mut Heights) -> bool {
        let side = i32::try_from(SIDE).unwrap_or(64);
        let first = (
            i32::try_from(at.0).unwrap_or(0).saturating_mul(side),
            i32::try_from(at.1).unwrap_or(0).saturating_mul(side),
        );
        if self.missing.contains(&at) || heights.holds(first) {
            return false;
        }
        match terrain::read_sector(&self.shared.assets, &self.shared.world, at) {
            Ok(Some(sector)) => {
                heights.add(&sector);
                true
            }
            Ok(None) => {
                self.missing.insert(at);
                false
            }
            Err(e) => {
                error!("sector {},{}: its cells: {e:#}", at.0, at.1);
                self.missing.insert(at);
                false
            }
        }
    }

    /// Takes sector `at` out as it goes, as the original's exit takes what stands in its sector,
    /// whatever made it (`0x4954C0`; docs/re/spawning.md, "The sectors' functions"): answers what
    /// goes with it, what it adopted and each of the creatures `adopted` by another sector that
    /// stands in it, and the creatures it adopted that stand in a sector of `near` in place, each
    /// with that sector, which takes it (#329). `stands` tells the sector a placed creature stands
    /// in, none for any other entity.
    fn going(
        &mut self,
        at: (u32, u32),
        near: &HashSet<(u32, u32)>,
        stands: impl Fn(Entity) -> Option<(u32, u32)>,
        adopted: &[(Entity, (u32, u32))],
    ) -> Going {
        let mut gone = Vec::new();
        let mut taken = Vec::new();
        let owned = self
            .loaded
            .remove(&at)
            .into_iter()
            .flatten()
            .chain(self.adopted.remove(&at).into_iter().flatten());
        for entity in owned {
            match stands(entity) {
                Some(to) if to != at && near.contains(&to) && self.loaded.contains_key(&to) => {
                    taken.push((to, entity));
                }
                _ => gone.push(entity),
            }
        }
        for &(entity, by) in adopted {
            if by == at || stands(entity) != Some(at) {
                continue;
            }
            if let Some(entities) = self.loaded.get_mut(&by)
                && let Some(index) = entities.iter().position(|&kept| kept == entity)
            {
                entities.remove(index);
                gone.push(entity);
            } else if let Some(entities) = self.adopted.get_mut(&by)
                && let Some(index) = entities.iter().position(|&kept| kept == entity)
            {
                entities.remove(index);
                if entities.is_empty() {
                    self.adopted.remove(&by);
                }
                gone.push(entity);
            }
        }
        Going { gone, taken }
    }

    /// Whether every sector near world point `hero` is in place, spawned or known to be missing,
    /// and nothing more is building. Right after a teleport the sectors of the new place are not
    /// asked for yet, so empty queues alone do not tell (#202).
    pub fn settled(&self, hero: Vec3) -> bool {
        self.building.is_empty()
            && self.ready.is_empty()
            && around(sector_of(hero), LOAD_RADIUS)
                .all(|at| self.loaded.contains_key(&at) || self.missing.contains(&at))
    }

    /// The sectors being built or waiting to spawn.
    pub fn building(&self) -> usize {
        self.building.len() + self.ready.len()
    }

    /// A streamer that starts with sector `at`, built already.
    pub fn new(shared: Arc<Shared>, at: (u32, u32), first: Built) -> Self {
        Self {
            ready: vec![(at, first)],
            ..Self::empty(shared)
        }
    }

    /// A streamer with no sector yet.
    pub(crate) fn empty(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            #[cfg(target_arch = "wasm32")]
            jobs: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            decoded: terrain::Decoded::default(),
            loaded: BTreeMap::new(),
            adopted: BTreeMap::new(),
            building: HashMap::new(),
            ready: Vec::new(),
            missing: HashSet::new(),
            view_waits: false,
        }
    }

    /// Whether the view stays on the place that the hero left until the sectors in view of the
    /// one it arrives at are in, as in the browser, whose one thread takes many frames to build
    /// them (docs/decisions/spawning.md, "The view waits at a teleport in the browser").
    pub fn view_waits(&self) -> bool {
        self.view_waits
    }

    /// How far what sector `at` draws reaches past its cells, as the world's index tells, else
    /// [`MOST_REACH`].
    fn reach(&self, at: (u32, u32)) -> [u16; 4] {
        self.shared
            .world
            .sectors
            .iter()
            .find(|entry| (entry.x, entry.y) == at)
            .and_then(|entry| entry.reach)
            .unwrap_or(MOST_REACH)
    }

    /// Whether sector `at` is in place: spawned, or known to be missing.
    fn holds(&self, at: (u32, u32)) -> bool {
        self.loaded.contains_key(&at) || self.missing.contains(&at)
    }

    /// Brings the build of sector `at` a step on in the browser, begun if it was not: at once
    /// whatever it waits for where a frame waits for it (`urgent`), else only with what is there.
    /// Built, it is [`Self::ready`].
    #[cfg(target_arch = "wasm32")]
    fn web_step(&mut self, at: (u32, u32), urgent: bool) -> Result<Went> {
        let shared = &self.shared;
        let Some(index) = self.jobs.iter().position(|job| job.at == at) else {
            if !urgent && !terrain::sector_ready(&shared.assets, &shared.world, at) {
                return Ok(Went::Waiting);
            }
            if let Some(sector) = terrain::read_sector(&shared.assets, &shared.world, at)? {
                self.jobs.push(WebJob {
                    at,
                    tiles: self.decoded.pending(&sector),
                    sprites: statics::WebSprites::new(at, &sector, &shared.sprites),
                    sector,
                    ground: None,
                });
            } else {
                self.missing.insert(at);
            }
            return Ok(Went::On);
        };
        let job = &mut self.jobs[index];
        let dir = shared.assets.join("world");
        if job.ground.is_none() {
            if !urgent && !self.decoded.ready(&dir, &shared.world, &job.tiles) {
                return Ok(Went::Waiting);
            }
            if self.decoded.warm(&dir, &shared.world, &mut job.tiles)? {
                job.ground = Some(terrain::build(
                    &shared.assets,
                    &shared.world,
                    &job.sector,
                    Spread::Alone,
                    &self.decoded,
                )?);
            }
            return Ok(Went::On);
        }
        match job.sprites.step(&dir, &shared.sprites, urgent)? {
            statics::Stepped::Waiting => return Ok(Went::Waiting),
            statics::Stepped::On => return Ok(Went::On),
            statics::Stepped::Done => {}
        }
        let job = self.jobs.remove(index);
        let statics = job.sprites.finish(shared, &job.sector)?;
        self.ready.push((
            at,
            Built {
                ground: anyhow::Context::context(job.ground, "no ground")?,
                liquids: liquids::build(&job.sector),
                sector: job.sector,
                statics,
            },
        ));
        Ok(Went::On)
    }

    /// [`Self::web_step`], a build that fails taken as [`Self::finish`] takes it.
    #[cfg(target_arch = "wasm32")]
    fn web_step_or_miss(&mut self, at: (u32, u32), urgent: bool) -> Went {
        self.web_step(at, urgent).unwrap_or_else(|e| {
            self.jobs.retain(|job| job.at != at);
            self.finish(at, Err(e));
            Went::On
        })
    }

    /// Whether sector `at` is in place, or built and waiting to spawn.
    #[cfg(target_arch = "wasm32")]
    fn built(&self, at: (u32, u32)) -> bool {
        self.holds(at) || self.ready.iter().any(|&(ready, _)| ready == at)
    }

    /// Brings the first [`ARRIVAL_JOBS`] of `wanted` not built yet on, in turns, for
    /// [`ARRIVAL_BUDGET`] or until each waits for its files or the worker.
    #[cfg(target_arch = "wasm32")]
    fn advance(&mut self, wanted: &[(u32, u32)]) {
        let started = Instant::now();
        loop {
            let turn: Vec<_> = wanted
                .iter()
                .copied()
                .filter(|&at| !self.built(at))
                .take(ARRIVAL_JOBS)
                .collect();
            let mut on = false;
            for at in turn {
                on |= self.web_step_or_miss(at, false) == Went::On;
                if started.elapsed() >= ARRIVAL_BUDGET {
                    return;
                }
            }
            if !on {
                return;
            }
        }
    }

    /// Starts building sector `at` in the background.
    fn start(&mut self, at: (u32, u32)) {
        let shared = Arc::clone(&self.shared);
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let decoded = terrain::Decoded::default();
            build(&shared, at, Spread::Alone, &decoded)
        });
        self.building.insert(at, task);
    }

    /// Drops ready sectors outside `near` and releases any tile sheets they already staged in
    /// `pool`.
    fn drop_far(&mut self, near: &HashSet<(u32, u32)>, pool: &mut SheetPool) {
        self.ready.retain(|(at, built)| {
            let keep = near.contains(at);
            if !keep {
                built.release(pool);
            }
            keep
        });
    }

    /// Takes sector `at` built: ready to spawn, or missing where the grid has none or its build
    /// failed.
    fn finish(&mut self, at: (u32, u32), result: Building) {
        match result {
            Ok(Some(built)) => self.ready.push((at, built)),
            Ok(None) => {
                self.missing.insert(at);
            }
            Err(e) => {
                error!("sector {},{}: {e:#}", at.0, at.1);
                self.missing.insert(at);
            }
        }
    }

    /// The sectors of the 3 × 3 about world point `p` that come in within the frame: those that
    /// `view` shows ([`in_view`]); under the fixed step (`fixed`) all of them, whatever the view,
    /// so that one script with one seed brings the same sectors into the world in the same frames
    /// at any window size.
    fn at_once(&self, p: Vec3, view: View, fixed: bool) -> Vec<(u32, u32)> {
        if fixed {
            around(sector_of(p), LOAD_RADIUS).collect()
        } else {
            in_view(p, view, |at| self.reach(at)).collect()
        }
    }

    /// Builds every sector of `at_once` ([`Streamer::at_once`]) that is neither in place nor
    /// ready, all at once, and waits for them, those building already among them; answers how
    /// many it waited for. The original's view takes the 3 × 3 about its centre
    /// whenever the centre changes (`0x62A5C0`) through its sector cache (`0x634340`), which reads
    /// a sector not in memory on the spot (`0x637790`), so that its frame waits for them; here a
    /// sector's tile sheets and sprites' pages are textures to upload, and those out of view
    /// follow in the background. Those not building yet are built at once over the pool of the
    /// frame's wait ([`parallel`]).
    fn complete(&mut self, at_once: &[(u32, u32)]) -> usize {
        let wanted: Vec<_> = at_once
            .iter()
            .copied()
            .filter(|&at| !self.holds(at) && !self.ready.iter().any(|(ready, _)| *ready == at))
            .collect();
        // A camera move can bring a partially packed sector into view.
        // Consume its remaining work instead of decoding its assets twice.
        #[cfg(target_arch = "wasm32")]
        for &at in &wanted {
            while self.jobs.iter().any(|job| job.at == at) {
                self.web_step_or_miss(at, true);
            }
        }
        let new: Vec<_> = wanted
            .iter()
            .filter(|at| {
                !self.building.contains_key(at)
                    && !self.holds(**at)
                    && !self.ready.iter().any(|(ready, _)| ready == *at)
            })
            .copied()
            .collect();
        let shared = &*self.shared;
        // A visible sector can need the same sheets as its neighbours or
        // the in-flight job. Reuse those pixels, even on a teleport.
        #[cfg(not(target_arch = "wasm32"))]
        let decoded = &terrain::Decoded::default();
        #[cfg(target_arch = "wasm32")]
        let decoded = &self.decoded;
        let built = parallel::map(new, Spread::Wide, |at| {
            (at, build(shared, at, Spread::Wide, decoded))
        });
        for (at, result) in built {
            self.finish(at, result);
        }
        for &at in &wanted {
            if let Some(task) = self.building.remove(&at) {
                let result = block_on(task);
                self.finish(at, result);
            }
        }
        wanted.len()
    }
}

/// What goes with a sector that leaves, and what the sectors that stay take of it
/// ([`Streamer::going`]).
#[derive(Debug, PartialEq)]
struct Going {
    /// The entities that go.
    gone: Vec<Entity>,
    /// The creatures that another sector takes, each with that sector.
    taken: Vec<((u32, u32), Entity)>,
}

/// The sector that adopted an entity ([`Streamer::adopt`]).
#[derive(Component)]
pub struct InSector((u32, u32));

/// Takes an adopted entity that goes before its sector off the sector's list, whatever despawns
/// it: an item the hero picks up, a creature the scripts remove, an undead's corpse made anew; its
/// sector, once gone, would despawn it again (#1588).
fn forget(
    gone: On<Despawn<InSector>>,
    sectors: Query<&InSector>,
    streamer: Option<ResMut<Streamer>>,
) {
    let (Ok(InSector(at)), Some(mut streamer)) = (sectors.get(gone.entity), streamer) else {
        return;
    };
    if let Some(entities) = streamer.loaded.get_mut(at) {
        entities.retain(|&kept| kept != gone.entity);
    }
    if let Some(entities) = streamer.adopted.get_mut(at) {
        entities.retain(|&kept| kept != gone.entity);
        if entities.is_empty() {
            streamer.adopted.remove(at);
        }
    }
}

/// Despawns every sector of the game left, with what they adopted, and gives back the tile sheets
/// that those built and not spawned took of the pool; the sectors being built go with the
/// streamer (`game`).
pub fn leave(
    mut commands: Commands,
    streamer: Option<Res<Streamer>>,
    pool: Option<ResMut<SheetPool>>,
) {
    for entity in streamer.iter().flat_map(|s| {
        s.loaded
            .values()
            .flatten()
            .chain(s.adopted.values().flatten())
    }) {
        commands.entity(*entity).try_despawn();
    }
    if let (Some(streamer), Some(mut pool)) = (streamer, pool) {
        for (_, built) in &streamer.ready {
            built.release(&mut pool);
        }
    }
}

/// The sector under world point `p`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a sector index of the world is a small whole number"
)]
fn sector_of(p: Vec3) -> (i64, i64) {
    let size = iso::CELL * SIDE as f32;
    ((p.x / size).floor() as i64, (p.z / size).floor() as i64)
}

/// The first place of the grid, by its rows, with no sector of the world index `world` within
/// [`KEEP_RADIUS`] of it and that whole square on the grid: where no sector streams in, the
/// stand's (`stage`); none where every place has a sector near.
pub fn free_place(world: &World) -> Option<(u32, u32)> {
    let held: HashSet<(u32, u32)> = world
        .sectors
        .iter()
        .map(|entry| (entry.x, entry.y))
        .collect();
    let inside = KEEP_RADIUS..GRID - KEEP_RADIUS;
    inside
        .clone()
        .flat_map(|y| inside.clone().map(move |x| (x, y)))
        .find(|&at| around(at, KEEP_RADIUS).all(|near| !held.contains(&near)))
        .and_then(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
}

/// Whether the world point `at` lies in the sectors that a load brings in about the hero at
/// `hero` before it gives the creatures their doings back, those within [`LOAD_RADIUS`] of its
/// sector, which [`Streamer::settled`] waits for (`doings::gather`, #3820).
pub fn brought_in(hero: Vec3, at: Vec3) -> bool {
    near_hero(sector_of(hero), sector_of(at))
}

/// Whether the world point `at` lies in one of the active sectors about the hero at `hero`, the
/// 3 × 3 within [`LOAD_RADIUS`] of its sector (docs/re/movement.md, "The active sectors").
pub fn active(hero: Vec3, at: Vec3) -> bool {
    near_hero(sector_of(hero), sector_of(at))
}

/// Where the hero stands as the sectors take its place: its body's, or its start's while its
/// model loads.
pub fn hero_point(mut bodies: impl Iterator<Item = Vec3>, hero: Option<&Hero>) -> Option<Vec3> {
    bodies.next().or_else(|| hero.map(|hero| hero.position))
}

/// Whether the sector `(x, y)` is one that a load brings in about the hero at `hero`
/// ([`brought_in`]).
pub fn sector_brought_in(hero: Vec3, (x, y): (u32, u32)) -> bool {
    near_hero(sector_of(hero), (i64::from(x), i64::from(y)))
}

/// Whether the sector `(x, y)` lies within [`LOAD_RADIUS`] of the hero's `(hx, hy)`.
fn near_hero((hx, hy): (i64, i64), (x, y): (i64, i64)) -> bool {
    (x - hx).abs() <= LOAD_RADIUS && (y - hy).abs() <= LOAD_RADIUS
}

/// The sectors within `radius` of `(x, y)` on the grid.
fn around((x, y): (i64, i64), radius: i64) -> impl Iterator<Item = (u32, u32)> {
    (-radius..=radius)
        .flat_map(move |dy| (-radius..=radius).map(move |dx| (x + dx, y + dy)))
        .filter(|&(x, y)| (0..GRID).contains(&x) && (0..GRID).contains(&y))
        .filter_map(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
}

/// The sectors within `radius` of `here`, ordered nearest to `point` on the ground first
/// (breaking ties by grid coordinates) so background warming builds the sectors the hero is
/// closest to before the far corners.
fn nearest_around(point: Vec3, here: (i64, i64), radius: i64) -> Vec<(u32, u32)> {
    let side = SIDE as f32;
    let distance_sq = |at: (u32, u32)| {
        let centre = iso::ground((at.0 as f32 + 0.5) * side, (at.1 as f32 + 0.5) * side);
        (centre - point).xz().length_squared()
    };
    let mut sectors: Vec<(u32, u32)> = around(here, radius).collect();
    sectors.sort_by(|&a, &b| {
        distance_sq(a)
            .total_cmp(&distance_sq(b))
            .then_with(|| a.cmp(&b))
    });
    sectors
}

/// What the world's camera shows about the point it looks at: half its width and half its
/// height on the original's screen at zoom 1 (`iso`), `384·z` high at the zoom `z` and as wide as
/// the window's proportions make it; at the widest zoom on a 16:9 screen 1,365 by 768.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View(Vec2);

impl View {
    /// The view of the camera's `zoom` (its projection's scale) on a window `aspect` times as
    /// wide as it is high.
    pub fn of(zoom: f32, aspect: f32) -> Self {
        let half = iso::SCREEN_HEIGHT / 2.0 * zoom;
        Self(Vec2::new(half * aspect, half))
    }

    /// The widest view, at the widest zoom on a 16:9 window, while no camera tells.
    fn widest() -> Self {
        Self::of(*iso::ZOOM.end(), 16.0 / 9.0)
    }
}

/// Where world point `p` shows on the original's screen at zoom 1, in pixels right and down,
/// the ground's origin at 0: `48 (cx − cy)`, `24 (cx + cy)` for the ground's point of the global
/// cell `(cx, cy)`, a point above the ground higher by its height.
fn on_screen(p: Vec3) -> Vec2 {
    Vec2::new(p.dot(iso::right()), -p.dot(iso::up())) * iso::PIXELS_PER_UNIT
}

/// Whether sector `at`'s cells' diamonds, widened by `reach` (up, down, left and right), meet the
/// rectangle of `view` about the screen's point `centre`: the two convex shapes apart along none
/// of their edges' normals, the screen's axes and the diamonds' two.
fn meets(at: (u32, u32), reach: [u16; 4], centre: Vec2, view: View) -> bool {
    let side = SIDE as f32;
    let (x, y) = (at.0 as f32 * side, at.1 as f32 * side);
    let diamond = [(x, y), (x + side, y), (x + side, y + side), (x, y + side)]
        .map(|(cx, cy)| on_screen(iso::ground(cx, cy)));
    let [up, down, left, right] = reach.map(f32::from);
    let widened = [(-left, -up), (right, -up), (right, down), (-left, down)].map(Vec2::from);
    let half = view.0;
    let rectangle = [
        centre - half,
        centre + Vec2::new(half.x, -half.y),
        centre + half,
        centre + Vec2::new(-half.x, half.y),
    ];
    let span = |points: &[Vec2], axis: Vec2| {
        points
            .iter()
            .map(|point| point.dot(axis))
            .fold((f32::MAX, f32::MIN), |(low, high), v| {
                (low.min(v), high.max(v))
            })
    };
    [Vec2::X, Vec2::Y, Vec2::new(1.0, 2.0), Vec2::new(1.0, -2.0)]
        .into_iter()
        .all(|axis| {
            let (low, high) = span(&diamond, axis);
            let (wide_low, wide_high) = span(&widened, axis);
            let (seen_low, seen_high) = span(&rectangle, axis);
            low + wide_low <= seen_high && seen_low <= high + wide_high
        })
}

/// Background-warming candidates about `point` (in sector `here`; docs/decisions/drawing.md,
/// "Sectors built in the background"): always the active 3 × 3 ([`LOAD_RADIUS`]) nearest first,
/// followed at wide zoom (`zoom > 1.0`, outside `--fixed-step`) by approaching [`KEEP_RADIUS`]
/// sectors whose widened view meets the camera.
fn warm_candidates(
    point: Vec3,
    here: (i64, i64),
    view: View,
    zoom: Option<f32>,
    fixed: bool,
    reach: impl Fn((u32, u32)) -> [u16; 4],
) -> Vec<(u32, u32)> {
    let mut candidates = nearest_around(point, here, LOAD_RADIUS);
    if !fixed && zoom.is_some_and(|z| z > 1.0) {
        let centre = on_screen(point);
        let widened = View(view.0 + WARM_MARGIN);
        for at in nearest_around(point, here, KEEP_RADIUS) {
            if !near_hero(here, (i64::from(at.0), i64::from(at.1)))
                && meets(at, reach(at), centre, widened)
            {
                candidates.push(at);
            }
        }
    }
    candidates
}

/// The sectors of the 3 × 3 about world point `p` that a view of `view` about it shows, by how
/// far what each draws reaches past its cells (`reach`, #1656): at the original's zoom 1 some
/// 2.4 an arrival on average, against 3.5 within half a sector along both axes of the ground
/// before, and at the widest zoom 3.6 with the tall sprites of a sector below the screen's edge.
/// The rest of the 3 × 3 follows in the background, out of view.
fn in_view(
    p: Vec3,
    view: View,
    reach: impl Fn((u32, u32)) -> [u16; 4],
) -> impl Iterator<Item = (u32, u32)> {
    let centre = on_screen(p);
    around(sector_of(p), LOAD_RADIUS).filter(move |&at| meets(at, reach(at), centre, view))
}

/// Spawns the sectors that are ready, starts building those that come near the hero, and
/// despawns those far from it with what stands in them ([`Streamer::going`]); the sectors in view
/// of a hero that arrives somewhere, or of one near a sector not in yet, come in within the frame,
/// in the order of their places, and under the fixed step the whole 3 × 3 ([`Streamer::at_once`]).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries one by one"
)]
pub fn stream(
    mut commands: Commands,
    mut streamer: ResMut<Streamer>,
    (bodies, hero): (Query<(&Transform, &Body)>, Option<Res<Hero>>),
    roaming: Query<
        (Entity, &Transform, Option<&InSector>),
        Or<(With<crate::npcs::Placed>, With<crate::npcs::Remakes>)>,
    >,
    mut heights: ResMut<Heights>,
    mut liquids: ResMut<Liquids>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<blended::Sorted>>,
    mut sprite_materials: ResMut<Assets<statics::SpriteMaterial>>,
    (mut grounds, mut pool): (ResMut<Assets<terrain::GroundMaterial>>, ResMut<SheetPool>),
    (light_types, fall_types): (
        Res<daynight::LightTypes>,
        Option<Res<crate::waterfalls::Types>>,
    ),
    (glow, fixed): (Option<Res<statics::Glow>>, Option<Res<Fixed>>),
    (shadows, settings, clock): (
        Option<Res<statics::StaticShadows>>,
        Option<Res<crate::settings::Settings>>,
        Option<Res<daynight::Clock>>,
    ),
    (fade, cameras, windows): (
        Res<statics::Fade>,
        Query<&Projection, iso::Eye>,
        Query<&Window>,
    ),
) {
    let streamer = &mut *streamer;
    // What the world's camera shows, its zoom on the window's proportions.
    let zoom = cameras.iter().find_map(|projection| match projection {
        Projection::Orthographic(ortho) => Some(ortho.scale),
        _ => None,
    });
    let aspect = windows
        .iter()
        .next()
        .map(|window| window.width() / window.height().max(1.0));
    let view = match (zoom, aspect) {
        (Some(zoom), Some(aspect)) => View::of(zoom, aspect),
        _ => View::widest(),
    };
    // Under the fixed step the builds are taken together once the last ends, so that the sectors
    // spawn in one order whichever thread ends first (`fixed_step`).
    let waits = fixed.is_some() && !streamer.building.values().all(Task::is_finished);
    let mut finished: Vec<_> = streamer
        .building
        .iter_mut()
        .filter(|_| !waits)
        .filter_map(|(&at, task)| check_ready(task).map(|result| (at, result)))
        .collect();
    finished.sort_unstable_by_key(|&(at, _)| at);
    for (at, result) in finished {
        streamer.building.remove(&at);
        streamer.finish(at, result);
    }
    // Where the hero stands, or starts while its model loads, and whether it arrives there.
    let (point, arriving) = match (bodies.iter().next(), hero) {
        (Some((transform, body)), _) => (transform.translation, body.arriving()),
        (None, Some(hero)) => (hero.position, true),
        (None, None) => return,
    };
    let here = sector_of(point);
    let near: HashSet<(u32, u32)> = around(here, KEEP_RADIUS).collect();
    // Built for a place the hero has left: give back any staged tile sheets too (#5899).
    streamer.drop_far(&near, &mut pool);
    // A hero that arrives somewhere sees its place whole in its frame, as the original's (#1650),
    // and a walk never shows a sector missing.
    let at_once = streamer.at_once(point, view, fixed.is_some());
    let missing_visible = at_once.iter().any(|&at| !streamer.holds(at));
    // The browser's one thread would stand still for as long as it reads and builds them: the view
    // waits on the place left instead, the new one's sectors coming in over the frames.
    let over_frames = cfg!(target_arch = "wasm32") && fixed.is_none();
    let arrives = over_frames && arriving && missing_visible;
    let whole = (arriving && !over_frames) || (missing_visible && !arrives);
    if whole {
        let started = Instant::now();
        let waited = streamer.complete(&at_once);
        if waited > 0 {
            info!(
                "sectors: {waited} about {},{} built at once in {} ms",
                here.0,
                here.1,
                started.elapsed().as_millis()
            );
        }
    }
    // Those of the frame at once, in the order of their places. The rest come out of view one at
    // a time, in the order they were built: the first sends its textures ahead of it over the
    // frames, and comes in the frame after its last (#1651).
    let mut spawning = Vec::new();
    if whole {
        let (mut now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut streamer.ready)
            .into_iter()
            .partition(|(at, _)| at_once.contains(at));
        now.sort_unstable_by_key(|&(at, _)| at);
        spawning = now;
        streamer.ready = later;
    }
    if arrives {
        // Those in view first.
        streamer.ready.sort_by_key(|(at, _)| !at_once.contains(at));
    }
    let upload = if over_frames && arriving {
        ARRIVAL_UPLOAD
    } else {
        UPLOAD_PER_FRAME
    };
    // What a sector that comes in at once has begun to write is written whole.
    #[cfg(target_arch = "wasm32")]
    for (_, built) in &mut spawning {
        for texture in built.statics.staged() {
            if matches!(texture, Staged::Writing { .. }) {
                texture.write(&mut images, &mut pool, usize::MAX);
            }
        }
    }
    if let Some((_, built)) = streamer.ready.first_mut()
        && !built.stage(&mut images, &mut pool, upload)
    {
        spawning.push(streamer.ready.remove(0));
    }
    for (at, mut built) in spawning {
        info!(
            "sector {},{}: {} static objects, {} with a sprite; the pool holds {} tile sheets",
            at.0,
            at.1,
            built.statics.objects,
            built.statics.drawn,
            pool.held()
        );
        heights.add(&built.sector);
        let lights = daynight::sources(&built.sector, &light_types);
        let falls = fall_types
            .as_deref()
            .map(|types| crate::waterfalls::sources(&built.sector, types))
            .unwrap_or_default();
        let mut entities = terrain::spawn(
            &mut commands,
            built.ground,
            &mut pool,
            &mut images,
            &mut meshes,
            &mut grounds,
        )
        .unwrap_or_else(|e| {
            error!("sector {},{}: its ground: {e:#}", at.0, at.1);
            Vec::new()
        });
        entities.extend(liquids::spawn(
            &mut commands,
            built.liquids,
            &mut liquids,
            &assets,
            &mut meshes,
            &mut materials,
            crate::settings::detail(settings.as_deref()),
            clock.as_deref(),
        ));
        let glows = std::mem::take(&mut built.statics.glows);
        if let Some(glow) = &glow {
            entities.extend(statics::spawn_glows(
                &mut commands,
                glows,
                &mut meshes,
                &glow.0,
            ));
        }
        entities.extend(statics::spawn(
            &mut commands,
            built.statics,
            &assets,
            &mut images,
            &mut meshes,
            &mut sprite_materials,
            statics::Common {
                fade: &fade,
                shadows: shadows.as_deref(),
            },
        ));
        entities.extend(lights.into_iter().map(|source| {
            let mut entity = commands.spawn((
                Transform::from_translation(source.at),
                Visibility::default(),
                daynight::Light(source.radius),
            ));
            if let Some((building, mask)) = source.part {
                let visibility = if mask == crate::buildings::OUTSIDE {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                entity.insert((crate::buildings::Part { building, mask }, visibility));
            }
            entity.id()
        }));
        entities.extend(falls.into_iter().map(|position| {
            commands
                .spawn((
                    Transform::from_translation(position),
                    crate::waterfalls::Fall,
                ))
                .id()
        }));
        if let Some(waiting) = streamer.adopted.remove(&at) {
            entities.extend(waiting);
        }
        streamer.loaded.entry(at).or_default().extend(entities);
    }

    streamer.view_waits = arrives && at_once.iter().any(|&at| !streamer.holds(at));

    #[cfg(target_arch = "wasm32")]
    if over_frames {
        let mut jobs = std::mem::take(&mut streamer.jobs);
        jobs.retain(|job| !streamer.holds(job.at) && near.contains(&job.at));
        streamer.jobs = jobs;
        // The nearest edge first, rather than the northwest corner. It never changes which
        // sectors are active.
        let side = iso::CELL * SIDE as f32;
        let position = Vec2::new(point.x, point.z) / side;
        let mut next: Vec<_> = around(here, LOAD_RADIUS)
            .filter(|&at| !streamer.built(at))
            .collect();
        next.sort_by_key(|&(x, y)| {
            let corner = Vec2::new(x as f32, y as f32);
            let closest = position.clamp(corner, corner + Vec2::ONE);
            position.distance_squared(closest).to_bits()
        });
        if arrives {
            // Those in view alone, the whole of the frame's time theirs.
            next.retain(|at| at_once.contains(at));
            streamer.advance(&next);
        } else if arriving {
            // Its landing may wait for the whole 3 × 3 (`hero::land`).
            streamer.advance(&next);
        } else if !missing_visible {
            let begun = streamer.jobs.first().map(|job| job.at);
            if let Some(at) = begun.or(next.first().copied()) {
                streamer.web_step_or_miss(at, false);
            }
        }
    }
    for at in warm_candidates(point, here, view, zoom, fixed.is_some(), |at| {
        streamer.reach(at)
    }) {
        if cfg!(target_arch = "wasm32") && fixed.is_none() {
            break;
        }
        if streamer.building.len() >= BUILDING_AT_ONCE {
            break;
        }
        if streamer.holds(at)
            || streamer.building.contains_key(&at)
            || streamer.ready.iter().any(|(ready, _)| *ready == at)
        {
            continue;
        }
        streamer.start(at);
    }
    if streamer.view_waits {
        return;
    }
    let mut far: Vec<(u32, u32)> = streamer
        .loaded
        .keys()
        .chain(streamer.adopted.keys())
        .filter(|at| !near.contains(at))
        .copied()
        .collect();
    far.sort_unstable();
    far.dedup();
    let stands = |entity| {
        roaming
            .get(entity)
            .ok()
            .and_then(|(_, at, _)| around(sector_of(at.translation), 0).next())
    };
    let adopted: Vec<(Entity, (u32, u32))> = roaming
        .iter()
        .filter_map(|(entity, _, sector)| Some((entity, sector?.0)))
        .collect();
    for at in far {
        let Going { gone, taken } = streamer.going(at, &near, stands, &adopted);
        for (to, entity) in taken {
            streamer.adopt(&mut commands, to, entity);
        }
        // What its kept creatures did, noted before they go (#5293).
        if !gone.is_empty() {
            let leaving = gone.clone();
            commands.queue(move |world: &mut bevy::ecs::world::World| {
                crate::npcs::leave(world, &leaving);
            });
        }
        for entity in gone {
            commands.entity(entity).despawn();
        }
    }
}

/// An effect, or its look, that follows nothing and whose type is of no persistent kind and of
/// neither system flag that spares it, which ends at once as its sector leaves the sectors within
/// [`LOAD_RADIUS`] of the hero's ([`end_idle`]): the sector's exit destroys it (`0x4954C0`), and
/// the tick of a sector off the timer ends one that runs there (`0x5A6210`; docs/re/spawning.md,
/// "The sectors' functions").
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct EndsIdle;

/// Ends each effect of [`EndsIdle`] whose place lies outside the sectors within [`LOAD_RADIUS`]
/// of the hero's, the hero's place taken as [`stream`] takes it: its look goes as at its own end.
/// A sight plays out there, and a persistent effect runs on while its sector is loaded:
/// - docs/decisions/spawning.md, "Sights play out outside the 3 × 3";
/// - docs/decisions/spawning.md, "Persistent effects run on while their sectors are loaded".
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub fn end_idle(
    mut commands: Commands,
    (bodies, hero): (Query<&Transform, With<Body>>, Option<Res<Hero>>),
    effects: Query<(Entity, &Transform), (With<EndsIdle>, Without<Body>)>,
) {
    let Some(point) = hero_point(bodies.iter().map(|at| at.translation), hero.as_deref()) else {
        return;
    };
    let here = sector_of(point);
    for (entity, at) in &effects {
        if !near_hero(here, sector_of(at.translation)) {
            debug!("sectors: {entity} ends as its sector leaves the 3 × 3 about the hero");
            commands.entity(entity).despawn();
        }
    }
}

/// A creature off the timer (docs/re/movement.md, "The active sectors"): its own update stands
/// (its thought, its walk, its queue, its strikes, its arts' and its effects' seconds and its
/// regeneration; its clips at a speed of 0, `npc_time`), while it keeps its place and its
/// components and the scripts and the others still reach it ([`off_timer`]). The creatures of the
/// ring about the 3 × 3 stand so with what they did, where the original's exit destroys most of
/// them (docs/decisions/spawning.md, "Sectors' creatures kept and seeded").
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct OffTimer;

/// A creature that took itself off the timer past [`opensacred_rules::timers::RUNS_TO`]
/// (`0x53793C`) and was unlinked from its cell's chain (`0x5FC8B0`; docs/re/movement.md, "The
/// active sectors"): omitted by [`crate::crowd::gather`] until its first active update after
/// [`OffTimer`] is removed re-links it (`0x44BA20`–`0x44BBA9`, [`relink`]). Sector-leave
/// (`0x6262A0`) and newly made idle creatures keep their cell chain link.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Unlinked;

/// Takes each creature off the timer ([`OffTimer`]) or puts it back on, the hero's place taken
/// as [`stream`] takes it, by `opensacred_rules::timers::stands`: whether its sector lies within
/// [`LOAD_RADIUS`] of the hero's, whether the hero's move took its sector out of them, whether it
/// was made outside them (which takes the rest of its sector off with it), and how far it is from
/// the hero. A creature taking itself off the timer past `RUNS_TO` (neither `left` nor `made`) is
/// also marked [`Unlinked`] (`0x5FC8B0`) until its first active update ([`relink`]). No follower
/// stands, nor a creature whose teleport is under way (`script_attacks::Phase`):
/// docs/decisions/spawning.md, "Followers and teleports run on outside the 3 × 3".
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub fn off_timer(
    mut commands: Commands,
    (bodies, hero): (Query<&Transform, With<Body>>, Option<Res<Hero>>),
    mut last: Local<Option<(i64, i64)>>,
    creatures: Query<
        (
            Entity,
            &Transform,
            Ref<crate::npcs::Npc>,
            Has<OffTimer>,
            Has<crate::followers::Follower>,
            Has<crate::script_attacks::Phase>,
        ),
        Without<Body>,
    >,
) {
    let Some(point) = hero_point(bodies.iter().map(|at| at.translation), hero.as_deref()) else {
        return;
    };
    let here = sector_of(point);
    let before = last.replace(here).filter(|&before| before != here);
    let made: HashSet<(i64, i64)> = creatures
        .iter()
        .filter(|(_, _, npc, ..)| npc.is_added())
        .map(|(_, at, ..)| sector_of(at.translation))
        .filter(|&sector| !near_hero(here, sector))
        .collect();
    for (entity, at, _, off, follows, phases) in &creatures {
        let sector = sector_of(at.translation);
        let near = follows || phases || near_hero(here, sector);
        let left = before.is_some_and(|before| near_hero(before, sector));
        let made_here = made.contains(&sector);
        let offset = (at.translation.x - point.x, at.translation.z - point.z);
        let stands = opensacred_rules::timers::stands(off, near, left, made_here, offset);
        if stands && !off {
            debug!("sectors: {entity} stands off the timer");
            if !left && !made_here {
                commands.entity(entity).insert((OffTimer, Unlinked));
            } else {
                commands.entity(entity).insert(OffTimer);
            }
        } else if off && !stands {
            debug!("sectors: {entity} runs on the timer again");
            commands.entity(entity).remove::<OffTimer>();
        }
    }
}

/// Re-links creatures that returned to an active sector (`OffTimer` removed) on their first
/// active update (`0x44BA20`–`0x44BBA9`; docs/re/movement.md, "The active sectors").
pub fn relink(
    mut commands: Commands,
    unlinked: Query<Entity, (With<Unlinked>, Without<OffTimer>)>,
) {
    for entity in &unlinked {
        debug!("sectors: {entity} linked back into its cell chain on first active update");
        commands.entity(entity).remove::<Unlinked>();
    }
}

/// Reads into [`Heights`] on the spot the cells of each sector that the window of a ticking
/// creature's way search or straight-way query meets ([`reached`]) and that it does not hold,
/// re-applying recorded `TriggerPatch` flags (`npcs::apply_trigger_patches`, `0x637AF0`,
/// `0x493440`): the original's ways and pre-walk queries read any sector's cells through its
/// sector cache, from the sector's file where they are not in memory (`0x634340`;
/// docs/re/movement.md, "The way's reach and its sectors"), so that a creature in the 3 × 3 (or
/// a follower/phasing creature beyond it) finds its way and straight lines into idle sectors.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub fn walkers_cells(
    mut streamer: ResMut<Streamer>,
    mut heights: ResMut<Heights>,
    npcs: Option<Res<crate::npcs::Npcs>>,
    #[cfg(target_arch = "wasm32")] fixed: Option<Res<Fixed>>,
    (bodies, hero): (Query<&Transform, With<Body>>, Option<Res<Hero>>),
    walkers: Query<
        (
            &Transform,
            Option<&crate::ai::Mind>,
            Has<crate::followers::Follower>,
            Has<crate::script_attacks::Phase>,
        ),
        (
            Or<(
                With<crate::npcs::Walk>,
                With<crate::ai::Mind>,
                With<crate::followers::Follower>,
                With<crate::script_attacks::Phase>,
            )>,
            Without<OffTimer>,
            Without<Body>,
        ),
    >,
) {
    let Some(point) = hero_point(bodies.iter().map(|at| at.translation), hero.as_deref()) else {
        return;
    };
    let wanted: HashSet<(u32, u32)> = walkers
        .iter()
        .filter(|(at, _, follows, phases)| *follows || *phases || active(point, at.translation))
        .flat_map(|(at, mind, ..)| {
            let radius = mind.map_or(0, |mind| opensacred_rules::ways::radius(mind.creature));
            reached(at.translation, radius)
        })
        .filter(|&at| !streamer.missing.contains(&at) && !heights.holds(first_cell(at)))
        .collect();
    for at in wanted {
        // The browser's frame does not wait for a file: the walkers take the cells for closed
        // until it has come.
        #[cfg(target_arch = "wasm32")]
        if fixed.is_none()
            && !terrain::sector_ready(&streamer.shared.assets, &streamer.shared.world, at)
        {
            continue;
        }
        match terrain::read_sector(&streamer.shared.assets, &streamer.shared.world, at) {
            Ok(Some(sector)) => {
                debug!("sectors: {},{}: its cells read for a walker", at.0, at.1);
                heights.add(&sector);
                if let Some(npcs) = npcs.as_deref() {
                    crate::npcs::apply_trigger_patches(npcs, &mut heights, at);
                }
            }
            Ok(None) => {
                streamer.missing.insert(at);
            }
            Err(e) => {
                error!("sector {},{}: its cells: {e:#}", at.0, at.1);
                streamer.missing.insert(at);
            }
        }
    }
}

/// The sectors of the grid that the window of a way's search about the cell of world point `p`
/// meets (`opensacred_rules::ways::WINDOW`), widened by a wide walker's radius `radius`, which its
/// squares reach past the window's cells.
fn reached(p: Vec3, radius: i32) -> impl Iterator<Item = (u32, u32)> {
    let (cx, cy) = crate::paths::cell_of(p.x, p.z);
    let half = opensacred_rules::ways::WINDOW / 2;
    let side = i32::try_from(SIDE).unwrap_or(i32::MAX);
    let sectors = move |cell: i32| {
        let (low, high) = (cell - half - radius, cell + half - 1 + radius);
        i64::from(low.div_euclid(side))..=i64::from(high.div_euclid(side))
    };
    sectors(cy)
        .flat_map(move |y| sectors(cx).map(move |x| (x, y)))
        .filter(|&(x, y)| (0..GRID).contains(&x) && (0..GRID).contains(&y))
        .filter_map(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
}

/// The global cell of the ground that sector `at` begins with, its least along both axes.
fn first_cell((x, y): (u32, u32)) -> (i32, i32) {
    let side = u32::try_from(SIDE).unwrap_or(u32::MAX);
    let cell = |n: u32| i32::try_from(n.saturating_mul(side)).unwrap_or(i32::MAX);
    (cell(x), cell(y))
}

/// Takes out of [`Heights`] the cells of each sector farther from the hero's than
/// [`CELLS_RADIUS`] along either axis, the hero's place taken as [`stream`] takes it, after the
/// despawns of [`stream`], whose creatures read their floors as they go (`npcs::keep`); a sector
/// that comes back brings its cells again. The original reads the sectors' cells through a cache
/// of 96 sectors, which frees the others (`0x634340`; docs/re/movement.md, "Which cells may be
/// walked on").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub fn forget_cells(
    mut heights: ResMut<Heights>,
    (bodies, hero): (Query<&Transform, With<Body>>, Option<Res<Hero>>),
    far_walkers: Query<
        (&Transform, Option<&crate::ai::Mind>),
        (
            Or<(
                With<crate::followers::Follower>,
                With<crate::script_attacks::Phase>,
            )>,
            Without<OffTimer>,
            Without<Body>,
        ),
    >,
) {
    let Some(point) = hero_point(bodies.iter().map(|at| at.translation), hero.as_deref()) else {
        return;
    };
    let (hx, hy) = sector_of(point);
    let kept_by_walkers: HashSet<(u32, u32)> = far_walkers
        .iter()
        .flat_map(|(at, mind)| {
            let radius = mind.map_or(0, |mind| opensacred_rules::ways::radius(mind.creature));
            reached(at.translation, radius)
        })
        .collect();
    let far: Vec<(u32, u32)> = heights
        .sectors()
        .filter(|&at @ (x, y)| {
            ((i64::from(x) - hx).abs() > CELLS_RADIUS || (i64::from(y) - hy).abs() > CELLS_RADIUS)
                && !kept_by_walkers.contains(&at)
        })
        .collect();
    for at in far {
        debug!("sectors: {},{}: its cells go", at.0, at.1);
        heights.remove(at);
    }
}

/// Whether the view waits on the place that the hero left ([`Streamer::view_waits`]).
fn view_waits(streamer: Option<Res<Streamer>>) -> bool {
    streamer.is_some_and(|streamer| streamer.view_waits())
}

/// The sectors streamed in and out around the hero.
pub struct SectorsPlugin;

impl Plugin for SectorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // It takes in the sectors built, and starts their builds as the hero moves.
                stream.in_set(crate::fixed_step::Builds),
                // What stands about the place left stays while the view is still on it.
                (end_idle, off_timer, forget_cells)
                    .after(stream)
                    .run_if(not(view_waits)),
                walkers_cells.after(stream),
            )
                .in_set(Step::Sectors),
        )
        .add_systems(
            Update,
            relink.after(crate::npcs::Updated).in_set(Step::Npcs),
        )
        .add_systems(OnExit(AppState::InGame), leave)
        .add_observer(forget)
        .hold_assets("sectors building", |streamer: Option<Res<Streamer>>| {
            streamer.is_some_and(|streamer| streamer.building() > 0)
        });
    }
}

#[cfg(test)]
mod tests {
    use opensacred_data::world::World;

    use super::*;

    fn shared() -> Arc<Shared> {
        Arc::new(Shared {
            assets: PathBuf::new(),
            world: World {
                sectors: Vec::new(),
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: Sprites {
                sprites: Vec::new(),
            },
            tables: Tables::new(&PathBuf::new()),
            shadows: None,
        })
    }

    #[test]
    fn a_free_place_has_no_sector_within_the_kept_square_and_none_is_free_on_a_full_grid() {
        let entry = |x, y| opensacred_data::world::SectorEntry {
            x,
            y,
            id: 0,
            file: String::new(),
            music: 0,
            area: 0,
            dungeon: false,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let world = |sectors| World {
            sectors,
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        // An empty grid's first place is the first whose square lies on the grid whole.
        assert_eq!(free_place(&world(Vec::new())), Some((2, 2)));
        // A sector takes each place within two of it on both axes.
        assert_eq!(free_place(&world(vec![entry(4, 2)])), Some((7, 2)));
        assert_eq!(free_place(&world(vec![entry(2, 4)])), Some((5, 2)));
        assert_eq!(free_place(&world(vec![entry(3, 3)])), Some((6, 2)));
        // A sector in every fifth place of every fifth row leaves no square of five free.
        let every = (0..100)
            .step_by(5)
            .flat_map(|y| (0..100).step_by(5).map(move |x| entry(x, y)))
            .collect();
        assert_eq!(free_place(&world(every)), None);
    }

    #[test]
    fn leaving_the_game_despawns_its_sectors_and_what_they_adopted() {
        let shared = shared();
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .insert_state(AppState::InGame)
            .add_systems(OnExit(AppState::InGame), leave);
        let ground = app.world_mut().spawn(Transform::default()).id();
        let npc = app.world_mut().spawn(Transform::default()).id();
        let weapon = app
            .world_mut()
            .spawn((Transform::default(), ChildOf(npc)))
            .id();
        let camera = app.world_mut().spawn(Transform::default()).id();
        let mut streamer = Streamer::empty(shared);
        let mut commands = app.world_mut().commands();
        streamer.adopt(&mut commands, (50, 39), ground);
        streamer.adopt(&mut commands, (50, 39), npc);
        app.insert_resource(streamer);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        for gone in [ground, npc, weapon] {
            assert!(app.world().get_entity(gone).is_err());
        }
        assert!(app.world().get_entity(camera).is_ok());
    }

    #[test]
    fn an_adopted_entity_despawned_before_its_sector_leaves_its_list() {
        let mut app = App::new();
        app.add_observer(forget);
        let item = app.world_mut().spawn(Transform::default()).id();
        let npc = app.world_mut().spawn(Transform::default()).id();
        let mut streamer = Streamer::empty(shared());
        streamer.mark_loaded((50, 39));
        let mut commands = app.world_mut().commands();
        streamer.adopt(&mut commands, (50, 39), item);
        streamer.adopt(&mut commands, (50, 39), npc);
        app.insert_resource(streamer);
        app.world_mut().flush();
        // Picked up: the sector keeps only the creature.
        app.world_mut().despawn(item);
        assert_eq!(app.world().resource::<Streamer>().loaded[&(50, 39)], [npc]);
        // The sector goes, and the creature that walked out of it goes with the next one (#329).
        let mut streamer = app.world_mut().remove_resource::<Streamer>().unwrap();
        streamer.loaded.remove(&(50, 39));
        streamer.mark_loaded((51, 39));
        let mut commands = app.world_mut().commands();
        streamer.adopt(&mut commands, (51, 39), npc);
        app.insert_resource(streamer);
        app.world_mut().flush();
        app.world_mut().despawn(npc);
        assert!(app.world().resource::<Streamer>().loaded[&(51, 39)].is_empty());
    }

    #[test]
    fn a_going_sector_takes_what_stands_in_it_and_gives_a_creature_beside_it_to_its_sector() {
        let mut world = bevy::ecs::world::World::new();
        let [ground, walked, stayed, strayed, home] = [(); 5].map(|()| world.spawn_empty().id());
        let (going, staying) = ((50, 39), (51, 39));
        let mut streamer = Streamer::empty(shared());
        streamer.loaded.insert(going, vec![ground, walked, stayed]);
        streamer.loaded.insert(staying, vec![strayed, home]);
        // Where each placed creature stands: one of the going sector's walked into the one that
        // stays, and one of the staying sector's into the one that goes.
        let stands = |entity| match entity {
            e if e == walked || e == home => Some(staying),
            e if e == stayed || e == strayed => Some(going),
            _ => None,
        };
        let adopted = [
            (walked, going),
            (stayed, going),
            (strayed, staying),
            (home, staying),
        ];
        let near = HashSet::from([staying]);
        let Going { gone, taken } = streamer.going(going, &near, stands, &adopted);
        assert_eq!(gone, [ground, stayed, strayed]);
        assert_eq!(taken, [(staying, walked)]);
        assert!(!streamer.loaded.contains_key(&going));
        assert_eq!(streamer.loaded[&staying], [home]);
        // Where the one beside it is not near, the creature that walked there goes too.
        streamer.loaded.insert(going, vec![walked]);
        let gone = streamer.going(going, &HashSet::new(), stands, &[]);
        assert_eq!(
            gone,
            Going {
                gone: vec![walked],
                taken: Vec::new()
            }
        );
    }

    #[test]
    fn stream_transfers_and_exits_roaming_enter_creatures_by_standing_sector() {
        use bevy::asset::AssetApp;

        // `Enter` `CreateNPC` creatures carry `Remakes` without `Placed` (`0x4954C0`, `0x5FCCB0`,
        // `#6498`): when their birth sector leaves the 5 × 5 while they stand in an active sector,
        // `stream` transfers them there instead of despawning them; when the sector they stand in
        // leaves, `stream` despawns them.
        let size = iso::CELL * SIDE as f32;
        let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<blended::Sorted>()
            .init_asset::<statics::SpriteMaterial>()
            .init_asset::<terrain::GroundMaterial>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<Heights>()
            .init_resource::<Liquids>()
            .init_resource::<daynight::LightTypes>()
            .init_resource::<statics::Fade>()
            .add_systems(Update, stream);
        let pool = SheetPool::new(&mut app.world_mut().resource_mut::<Assets<Image>>());
        app.insert_resource(pool);

        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(at(50.0, 50.0)),
                Body::standing(),
            ))
            .id();
        // Sector (47, 50) is outside KEEP_RADIUS (2) of (50, 50), so `stream` unloads it;
        // sector (50, 50) stays loaded.
        let mut streamer = Streamer::empty(shared());
        streamer.mark_loaded((50, 50));
        streamer.mark_loaded((47, 50));
        let stay_ground = app.world_mut().spawn_empty().id();
        let enter_npc = app
            .world_mut()
            .spawn((
                Transform::from_translation(at(50.0, 50.0)),
                crate::npcs::Remakes::dummy(),
            ))
            .id();
        {
            let mut commands = app.world_mut().commands();
            streamer.adopt(&mut commands, (50, 50), stay_ground);
            streamer.adopt(&mut commands, (47, 50), enter_npc);
        }
        app.insert_resource(streamer);
        app.world_mut().flush();

        app.update();
        assert!(app.world().get_entity(enter_npc).is_ok());
        assert_eq!(
            app.world().get::<InSector>(enter_npc).map(|s| s.0),
            Some((50, 50))
        );

        // Now move the hero far away so (50, 50) unloads too: the `Enter` NPC despawns with it.
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = at(60.0, 60.0);
        app.update();
        assert!(app.world().get_entity(enter_npc).is_err());
    }

    #[test]
    fn the_hero_loads_the_sectors_around_it_on_the_grid() {
        let point = iso::ground(50.5 * SIDE as f32, 39.2 * SIDE as f32);
        assert_eq!(sector_of(point), (50, 39));
        assert_eq!(around((50, 39), 1).count(), 9);
        assert_eq!(
            around((0, 0), 1).collect::<Vec<_>>(),
            [(0, 0), (1, 0), (0, 1), (1, 1)]
        );
    }

    #[test]
    fn an_acting_effect_ends_as_its_sector_leaves_the_3_by_3_about_the_hero() {
        // docs/re/spawning.md, "The sectors' functions": the exit destroys an FX object that
        // follows nothing as its sector leaves the 3 × 3 about the hero (`0x4954C0`).
        use bevy::ecs::system::RunSystemOnce;
        let size = iso::CELL * SIDE as f32;
        let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let mut world = bevy::ecs::world::World::new();
        world.spawn((
            Transform::from_translation(at(50.0, 50.0)),
            Body::standing(),
        ));
        let here = world
            .spawn((Transform::from_translation(at(50.0, 50.0)), EndsIdle))
            .id();
        let near = world
            .spawn((Transform::from_translation(at(51.0, 49.0)), EndsIdle))
            .id();
        let far = world
            .spawn((Transform::from_translation(at(52.0, 50.0)), EndsIdle))
            .id();
        let unmarked = world
            .spawn(Transform::from_translation(at(52.0, 50.0)))
            .id();
        world
            .run_system_once(end_idle)
            .expect("the idle effects end");
        let stands = |entity| world.get_entity(entity).is_ok();
        assert!(stands(here) && stands(near) && stands(unmarked));
        assert!(!stands(far));
    }

    #[test]
    fn a_sectors_cells_go_once_it_lies_past_the_ring_about_the_kept_sectors() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::Cell;
        let grass = |x, y| Sector {
            x,
            y,
            id: x + 100 * y,
            liquids: [0; 2],
            cells: vec![
                Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                SIDE * SIDE
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let size = iso::CELL * SIDE as f32;
        let mut world = bevy::ecs::world::World::new();
        let hero = world
            .spawn((
                Transform::from_translation(Vec3::new(50.5 * size, 0.0, 50.5 * size)),
                Body::standing(),
            ))
            .id();
        let mut heights = Heights::default();
        let sectors = [(50, 50), (53, 50), (47, 47), (54, 50), (50, 46)];
        for (x, y) in sectors {
            heights.add(&grass(x, y));
        }
        world.insert_resource(heights);
        let held = |world: &mut bevy::ecs::world::World| {
            world
                .run_system_once(forget_cells)
                .expect("the far sectors' cells go");
            world
                .resource::<Heights>()
                .sectors()
                .collect::<HashSet<_>>()
        };
        // Within three sectors of the hero's along each axis they stay.
        assert_eq!(
            held(&mut world),
            HashSet::from([(50, 50), (53, 50), (47, 47)])
        );
        // As the hero moves on, the sectors behind it go.
        world
            .entity_mut(hero)
            .insert(Transform::from_translation(Vec3::new(
                51.5 * size,
                0.0,
                50.5 * size,
            )));
        assert_eq!(held(&mut world), HashSet::from([(50, 50), (53, 50)]));
    }

    #[test]
    fn a_creature_stands_off_the_timer_as_its_sector_leaves_or_far_or_made_there_and_runs_back_near()
     {
        // docs/re/movement.md, "The active sectors".
        let size = iso::CELL * SIDE as f32;
        let at = |x: f32, y: f32| Transform::from_translation(Vec3::new(x * size, 0.0, y * size));
        let mut world = bevy::ecs::world::World::new();
        let system = world.register_system(off_timer);
        let hero = world.spawn((at(50.5, 50.5), Body::standing())).id();
        let npc = |world: &mut bevy::ecs::world::World| {
            crate::npcs::Npc::with_player(world.spawn_empty().id())
        };
        let spawn = |world: &mut bevy::ecs::world::World, x, y| {
            let npc = npc(world);
            world.spawn((at(x, y), npc)).id()
        };
        let near = spawn(&mut world, 51.5, 50.5);
        let east = spawn(&mut world, 51.5, 50.5);
        let south = spawn(&mut world, 50.5, 51.5);
        let follower = spawn(&mut world, 52.5, 50.5);
        world
            .entity_mut(follower)
            .insert(crate::followers::Follower::of(hero));
        let phasing = spawn(&mut world, 52.5, 49.5);
        world
            .entity_mut(phasing)
            .insert(crate::script_attacks::Phase::to(Vec3::ZERO, None));
        let run = |world: &mut bevy::ecs::world::World| {
            world.run_system(system).expect("the timers' marks");
        };
        let off = |world: &bevy::ecs::world::World, entity| world.get::<OffTimer>(entity).is_some();
        run(&mut world);
        assert!(!off(&world, near) && !off(&world, east) && !off(&world, south));
        // Made outside the 3 × 3, a follower and a creature that teleports run.
        assert!(!off(&world, follower) && !off(&world, phasing));
        // One that walks out of the 3 × 3 runs on to 6,900 from the hero.
        world.entity_mut(east).insert(at(52.05, 50.5));
        world.entity_mut(south).insert(at(50.5, 52.05));
        run(&mut world);
        assert!(!off(&world, east) && !off(&world, south));
        world.entity_mut(east).insert(at(52.6, 50.5));
        run(&mut world);
        assert!(off(&world, east) && !off(&world, south));
        // A creature made outside the 3 × 3 stands, and the others of its sector with it.
        let made = spawn(&mut world, 50.5, 52.5);
        run(&mut world);
        assert!(off(&world, made) && off(&world, south));
        // As the hero moves on, a sector that leaves the 3 × 3 stands its creatures.
        world.entity_mut(hero).insert(at(49.5, 50.5));
        run(&mut world);
        assert!(off(&world, near));
        assert!(!off(&world, follower) && !off(&world, phasing));
        // Back within the 3 × 3, a creature runs again, and one outside stands on.
        world.entity_mut(hero).insert(at(50.5, 50.5));
        run(&mut world);
        assert!(!off(&world, near));
        assert!(off(&world, east) && off(&world, made) && off(&world, south));
        assert!(!off(&world, hero));
    }

    #[test]
    fn the_sectors_are_settled_only_around_where_the_hero_is_now() {
        let mut streamer = Streamer::empty(shared());
        for at in around((50, 39), LOAD_RADIUS) {
            streamer.loaded.insert(at, Vec::new());
        }
        let start = iso::ground(50.5 * SIDE as f32, 39.5 * SIDE as f32);
        assert!(streamer.settled(start));
        // Teleported: nothing builds yet, but the sectors of the new place are not in.
        let away = iso::ground(45.5 * SIDE as f32, 52.5 * SIDE as f32);
        assert!(!streamer.settled(away));
        for at in around((45, 52), LOAD_RADIUS) {
            streamer.missing.insert(at);
        }
        assert!(streamer.settled(away));
    }

    #[test]
    fn a_hero_that_arrives_waits_for_the_sectors_its_view_shows() {
        AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let at = |x: f32, y: f32| iso::ground(x * SIDE as f32, y * SIDE as f32);
        let seen = |p, view, reach: &dyn Fn((u32, u32)) -> [u16; 4]| {
            let mut seen: Vec<_> = in_view(p, view, reach).collect();
            seen.sort_unstable();
            seen
        };
        let none = |_| [0; 4];
        let close = View::of(1.0, 16.0 / 9.0);
        // In the middle of a sector at zoom 1, the view shows it alone.
        let middle = at(45.5, 52.5);
        assert_eq!(seen(middle, close, &none), [(45, 52)]);
        // The sector below it on screen comes in by sprites that reach 1,200 pixels up: its
        // diamond's top lies 1,536 below the middle, the view's edge 384.
        let tall = |at| {
            if at == (46, 53) {
                [1_200, 0, 0, 0]
            } else {
                [0; 4]
            }
        };
        assert_eq!(seen(middle, close, &tall), [(45, 52), (46, 53)]);
        // 1,100 do not reach.
        let short = |at| {
            if at == (46, 53) {
                [1_100, 0, 0, 0]
            } else {
                [0; 4]
            }
        };
        assert_eq!(seen(middle, close, &short), [(45, 52)]);
        // The widest view near a corner takes in the neighbours across it.
        let corner = at(45.9, 52.2);
        let widest = View::widest();
        assert_eq!(
            seen(corner, widest, &none),
            [(45, 51), (45, 52), (46, 51), (46, 52)]
        );
        let mut streamer = Streamer::empty(shared());
        // One building in the background already, from an earlier frame.
        streamer.start((46, 51));
        // The grid of the test has no sectors and its index no reach: each takes the most.
        let shown = streamer.at_once(corner, close, false);
        assert_eq!(
            shown.len(),
            in_view(corner, close, |at| streamer.reach(at)).count()
        );
        assert_eq!(streamer.complete(&shown), shown.len());
        // Each is known to be missing as the frame goes on, the rest of the 3 × 3 not yet asked
        // for.
        assert!(streamer.building.is_empty());
        assert_eq!(streamer.missing.len(), shown.len());
        assert_eq!(streamer.complete(&shown), 0);
        // At the grid's corner, those that the grid has: its own and the two beside it on
        // screen, which the most reach takes in.
        let grid_corner = streamer.at_once(at(0.1, 0.1), close, false);
        assert_eq!(streamer.complete(&grid_corner), 3);
    }

    #[test]
    fn under_the_fixed_step_the_whole_3_by_3_comes_in_at_once_whatever_the_view() {
        let at = |x: f32, y: f32| iso::ground(x * SIDE as f32, y * SIDE as f32);
        let streamer = Streamer::empty(shared());
        let middle = at(45.5, 52.5);
        let whole: Vec<_> = around((45, 52), LOAD_RADIUS).collect();
        assert_eq!(whole.len(), 9);
        for view in [
            View::of(1.0, 4.0 / 3.0),
            View::of(1.0, 16.0 / 9.0),
            View::widest(),
        ] {
            assert_eq!(streamer.at_once(middle, view, true), whole);
        }
        // Without it, the view decides: in the middle of a sector at zoom 1 the grid's sectors,
        // each taking the most reach, are fewer than the 3 × 3.
        let shown = streamer.at_once(middle, View::of(1.0, 16.0 / 9.0), false);
        assert!(shown.len() < whole.len());
        assert_eq!(
            shown,
            in_view(middle, View::of(1.0, 16.0 / 9.0), |at| streamer.reach(at)).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_sectors_textures_go_ahead_of_it_a_frames_share_at_a_time() {
        let texture = |bytes: usize| {
            Staged::Waiting(Image {
                data: Some(vec![0; bytes]),
                ..Image::default()
            })
        };
        let mib = 1 << 20;
        let mut textures = vec![
            texture(6 * mib),
            texture(4 * mib),
            texture(4 * mib),
            texture(1),
        ];
        let mut images = Assets::<Image>::default();
        let added = |textures: &[Staged]| {
            textures
                .iter()
                .filter(|texture| matches!(texture, Staged::Added(_)))
                .count()
        };
        // The first frame adds 10 MiB, the one that passes the 8 crossing it.
        assert!(stage(
            textures.iter_mut(),
            &mut images,
            None,
            UPLOAD_PER_FRAME
        ));
        assert_eq!(added(&textures), 2);
        assert!(stage(
            textures.iter_mut(),
            &mut images,
            None,
            UPLOAD_PER_FRAME
        ));
        assert_eq!(added(&textures), 4);
        // All in: the sector comes in.
        assert!(!stage(
            textures.iter_mut(),
            &mut images,
            None,
            UPLOAD_PER_FRAME
        ));
        assert_eq!(images.len(), 4);
        // Its entities take the handles that went ahead.
        let first = textures.swap_remove(0);
        let Staged::Added(handle) = &first else {
            panic!("the first texture went ahead");
        };
        let handle = handle.clone();
        assert_eq!(first.handle(&mut images), handle);
        assert_eq!(images.len(), 4);
    }

    #[test]
    fn discarding_a_far_ready_sector_releases_its_staged_sheets() {
        let mut images = Assets::<Image>::default();
        let mut pool = SheetPool::new(&mut images);
        let sheet = || {
            Arc::new(terrain::Rgba {
                width: crate::sheet_pool::SHEET,
                height: crate::sheet_pool::SHEET,
                pixels: vec![0; 4 * crate::sheet_pool::SHEET * crate::sheet_pool::SHEET],
            })
        };
        let sector = |x, y| Sector {
            x,
            y,
            id: x + 100 * y,
            liquids: [0; 2],
            cells: Vec::new(),
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let make = |at: (u32, u32),
                    ids: &[u32],
                    images: &mut Assets<Image>,
                    pool: &mut SheetPool| {
            let s = sector(at.0, at.1);
            let mut built = Built {
                liquids: liquids::build(&s),
                sector: s,
                ground: terrain::Ground::with_sheets(ids.iter().map(|&id| (id, sheet())).collect()),
                statics: statics::Statics::default(),
            };
            built.stage(images, pool, UPLOAD_PER_FRAME);
            built
        };
        let far = make((10, 10), &[100, 101], &mut images, &mut pool);
        let kept = make((50, 50), &[101, 102], &mut images, &mut pool);
        assert_eq!(pool.held(), 3);
        let mut streamer = Streamer::empty(shared());
        streamer.ready.push(((10, 10), far));
        streamer.ready.push(((50, 50), kept));
        let near: HashSet<(u32, u32)> = around((50, 50), KEEP_RADIUS).collect();
        streamer.drop_far(&near, &mut pool);
        assert_eq!(streamer.ready.len(), 1);
        assert_eq!(streamer.ready[0].0, (50, 50));
        // Sheet 100 was only held by the discarded sector and is freed; 101 and 102 stay held by
        // the kept sector.
        assert_eq!(pool.held(), 2);
        assert!(pool.layer(100).is_none());
        assert!(pool.layer(101).is_some() && pool.layer(102).is_some());
        // Teleporting away from the remaining sector frees its sheets too.
        streamer.drop_far(&HashSet::new(), &mut pool);
        assert!(streamer.ready.is_empty());
        assert_eq!(pool.held(), 0);
    }

    #[test]
    fn warming_orders_sectors_nearest_to_the_hero_first() {
        let side = SIDE as f32;
        // Standing near the east edge of sector (50, 50), its own sector comes first and the
        // eastern neighbour (51, 50) next, before the northwest corner (49, 49).
        let point = iso::ground(50.9 * side, 50.5 * side);
        let ordered = nearest_around(point, (50, 50), LOAD_RADIUS);
        assert_eq!(ordered.len(), 9);
        assert_eq!(ordered[0], (50, 50));
        assert_eq!(ordered[1], (51, 50));
        assert_ne!(ordered[ordered.len() - 1], (51, 50));
    }

    #[test]
    fn zoomed_out_warming_includes_approaching_keep_radius_sectors() {
        let side = SIDE as f32;
        let none = |_| [0; 4];
        // Approaching the west edge of sector (53, 39) at zoom = 2.0 on 16:9.
        let point = iso::ground(53.05 * side, 39.5 * side);
        let here = sector_of(point);
        let wide = View::of(2.0, 16.0 / 9.0);
        // At zoom = 1.0 or under --fixed-step, only LOAD_RADIUS (3 × 3) sectors warm.
        assert_eq!(
            warm_candidates(
                point,
                here,
                View::of(1.0, 16.0 / 9.0),
                Some(1.0),
                false,
                none
            )
            .len(),
            9
        );
        assert_eq!(
            warm_candidates(point, here, wide, Some(2.0), true, none).len(),
            9
        );
        // At zoom = 2.0 without --fixed-step, the 3 × 3 come first and the approaching radius-2
        // western neighbour (51, 39) is queued behind them.
        let warmed = warm_candidates(point, here, wide, Some(2.0), false, none);
        assert!(warmed.len() > 9);
        assert!(
            warmed[..9]
                .iter()
                .all(|&(x, y)| { near_hero(here, (i64::from(x), i64::from(y))) })
        );
        assert!(warmed[9..].contains(&(51, 39)));
    }

    #[test]
    fn spawning_follower_or_phase_in_idle_sector_takes_other_npcs_off_timer() {
        // #6146: `0x5FBB8A` puts the whole idle sector off the timer whenever any creature is
        // created there; `0x54D6E0` keeps only the follower or phasing creature itself running.
        let side = SIDE as f32;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, off_timer);
        let hero_pos = iso::ground(10.9 * side, 10.5 * side);
        let idle_a = iso::ground(12.1 * side, 10.5 * side);
        let idle_b = iso::ground(12.1 * side, 11.1 * side);
        assert!((idle_a - hero_pos).xz().length() < f32::from(opensacred_rules::timers::RUNS_TO));
        assert!((idle_b - hero_pos).xz().length() < f32::from(opensacred_rules::timers::RUNS_TO));
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(hero_pos), Body::standing()))
            .id();
        let npc_a = app
            .world_mut()
            .spawn((
                Transform::from_translation(idle_a),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
            ))
            .id();
        let npc_b = app
            .world_mut()
            .spawn((
                Transform::from_translation(idle_b),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
            ))
            .id();
        // Tick 1 consumes `is_added()` for the two existing NPCs; then put them back on the timer
        // as ticking creatures that walked into their idle sectors.
        app.update();
        app.world_mut().entity_mut(npc_a).remove::<OffTimer>();
        app.world_mut().entity_mut(npc_b).remove::<OffTimer>();
        app.update();
        assert!(app.world().get::<OffTimer>(npc_a).is_none());
        assert!(app.world().get::<OffTimer>(npc_b).is_none());
        // Spawning a Follower in idle_a and a Phase creature in idle_b must take npc_a and npc_b
        // off the timer while leaving the Follower and Phase creatures themselves on the timer.
        let follower = app
            .world_mut()
            .spawn((
                Transform::from_translation(idle_a),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
                crate::followers::Follower::of(hero),
            ))
            .id();
        let phaser = app
            .world_mut()
            .spawn((
                Transform::from_translation(idle_b),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
                crate::script_attacks::Phase::to(idle_b, None),
            ))
            .id();
        app.update();
        assert!(app.world().get::<OffTimer>(npc_a).is_some());
        assert!(app.world().get::<OffTimer>(npc_b).is_some());
        assert!(app.world().get::<OffTimer>(follower).is_none());
        assert!(app.world().get::<OffTimer>(phaser).is_none());
    }

    #[test]
    fn self_off_timer_past_6900_unlinks_until_first_active_update_while_sector_leave_does_not() {
        let side = SIDE as f32;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, (off_timer, relink).chain());
        let hero_start = iso::ground(10.5 * side, 10.5 * side);
        let far_idle = iso::ground(13.0 * side, 10.5 * side);
        let leaving_sector = iso::ground(11.5 * side, 10.5 * side);
        assert!(
            (far_idle - hero_start).xz().length() > f32::from(opensacred_rules::timers::RUNS_TO)
        );
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(hero_start), Body::standing()))
            .id();
        let far_npc = app
            .world_mut()
            .spawn((
                Transform::from_translation(far_idle),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
            ))
            .id();
        let leave_npc = app
            .world_mut()
            .spawn((
                Transform::from_translation(leaving_sector),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
            ))
            .id();
        // Tick 1: `far_npc` is newly added outside 3x3 (`made_here`), so OffTimer without Unlinked.
        app.update();
        assert!(app.world().get::<OffTimer>(far_npc).is_some());
        assert!(app.world().get::<Unlinked>(far_npc).is_none());
        // Simulate `far_npc` ticking in an idle sector past 6,900 (not newly made, not sector leave).
        app.world_mut().entity_mut(far_npc).remove::<OffTimer>();
        app.update();
        assert!(app.world().get::<OffTimer>(far_npc).is_some());
        assert!(app.world().get::<Unlinked>(far_npc).is_some());
        // Move hero west by 1 sector so `leave_npc`'s sector leaves the 3x3 (`0x6262A0`): OffTimer
        // set without Unlinked.
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = iso::ground(9.5 * side, 10.5 * side);
        app.update();
        assert!(app.world().get::<OffTimer>(leave_npc).is_some());
        assert!(app.world().get::<Unlinked>(leave_npc).is_none());
        // Bring hero into `far_npc`'s sector: `off_timer` removes `OffTimer`, then `relink` clears
        // `Unlinked` on its first active update.
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = far_idle;
        app.update();
        assert!(app.world().get::<OffTimer>(far_npc).is_none());
        assert!(app.world().get::<Unlinked>(far_npc).is_none());
    }

    #[test]
    fn adopting_into_unloaded_sector_does_not_mark_it_loaded_and_merges_when_spawned() {
        use bevy::asset::AssetApp;

        let size = iso::CELL * SIDE as f32;
        let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<blended::Sorted>()
            .init_asset::<statics::SpriteMaterial>()
            .init_asset::<terrain::GroundMaterial>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<Heights>()
            .init_resource::<Liquids>()
            .init_resource::<daynight::LightTypes>()
            .init_resource::<statics::Fade>()
            .add_systems(Update, stream);
        let pool = SheetPool::new(&mut app.world_mut().resource_mut::<Assets<Image>>());
        app.insert_resource(pool);

        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(at(41.0, 48.0)),
                Body::standing(),
            ))
            .id();
        let early_horse = app
            .world_mut()
            .spawn(Transform::from_translation(at(40.0, 48.0)))
            .id();
        let mut streamer = Streamer::empty(shared());
        {
            let mut commands = app.world_mut().commands();
            streamer.adopt(&mut commands, (40, 48), early_horse);
        }
        app.world_mut().flush();
        // Adopting into an unloaded sector must not mark it loaded, held, or visible in `sectors()`.
        assert!(!streamer.is_loaded((40, 48)));
        assert!(!streamer.holds((40, 48)));
        assert_eq!(streamer.sectors().count(), 0);
        assert!(!streamer.settled(at(41.0, 48.0)));
        assert_eq!(streamer.adopted[&(40, 48)], [early_horse]);

        // When sector `(40, 48)` subsequently finishes building and spawns in `stream`, the
        // earlier adopted entity is folded into `loaded` rather than overwritten or orphaned.
        let sector = Sector {
            x: 40,
            y: 48,
            id: 3179,
            liquids: [0; 2],
            cells: Vec::new(),
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let built = Built {
            liquids: liquids::build(&sector),
            sector,
            ground: terrain::Ground::with_sheets(Vec::new()),
            statics: statics::Statics::default(),
        };
        streamer.ready.push(((40, 48), built));
        app.insert_resource(streamer);
        app.update();

        let streamer = app.world().resource::<Streamer>();
        assert!(streamer.is_loaded((40, 48)));
        assert!(streamer.adopted.is_empty());
        assert!(
            streamer.loaded[&(40, 48)].contains(&early_horse),
            "early adopted entity must be folded into loaded sector, not overwritten"
        );
        // Moving past KEEP_RADIUS unloads `(40, 48)` along with `early_horse`.
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = at(50.0, 48.0);
        app.update();
        assert!(app.world().get_entity(early_horse).is_err());
    }

    #[test]
    fn entities_adopted_into_unloaded_sectors_clean_up_on_forget_disown_far_stream_and_leave() {
        use bevy::asset::AssetApp;

        let size = iso::CELL * SIDE as f32;
        let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .insert_state(AppState::InGame)
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<blended::Sorted>()
        .init_asset::<statics::SpriteMaterial>()
        .init_asset::<terrain::GroundMaterial>()
        .init_asset::<bevy::render::storage::ShaderBuffer>()
        .init_resource::<Heights>()
        .init_resource::<Liquids>()
        .init_resource::<daynight::LightTypes>()
        .init_resource::<statics::Fade>()
        .add_observer(forget)
        .add_systems(Update, stream)
        .add_systems(OnExit(AppState::InGame), leave);
        let pool = SheetPool::new(&mut app.world_mut().resource_mut::<Assets<Image>>());
        app.insert_resource(pool);

        app.world_mut().spawn((
            Transform::from_translation(at(50.0, 50.0)),
            Body::standing(),
        ));
        let forgotten = app.world_mut().spawn_empty().id();
        let disowned = app.world_mut().spawn_empty().id();
        let far_entity = app.world_mut().spawn_empty().id();
        let near_entity = app.world_mut().spawn_empty().id();

        let mut streamer = Streamer::empty(shared());
        {
            let mut commands = app.world_mut().commands();
            streamer.adopt(&mut commands, (49, 50), forgotten);
            streamer.adopt(&mut commands, (49, 50), disowned);
            streamer.adopt(&mut commands, (40, 50), far_entity);
            streamer.adopt(&mut commands, (48, 50), near_entity);
        }
        app.insert_resource(streamer);
        app.world_mut().flush();

        // `forget` and `disown` clear adopted entries cleanly.
        app.world_mut().despawn(forgotten);
        app.world_mut().resource_mut::<Streamer>().disown(disowned);
        assert!(
            !app.world()
                .resource::<Streamer>()
                .adopted
                .contains_key(&(49, 50))
        );

        // `stream` unloads `far_entity` outside KEEP_RADIUS while keeping `near_entity` inside.
        app.update();
        assert!(app.world().get_entity(far_entity).is_err());
        assert!(app.world().get_entity(near_entity).is_ok());
        assert!(app.world().get_entity(disowned).is_ok());

        // Leaving `AppState::InGame` despawns remaining `adopted` entities too.
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert!(app.world().get_entity(near_entity).is_err());
        assert!(app.world().get_entity(disowned).is_ok());
    }
}
