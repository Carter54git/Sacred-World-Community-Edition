//! The fixed step of the game's time (`--fixed-step MS`, #5320): every frame advances the clocks,
//! the real one and the game's, by one [`Fixed`] step whatever the wall clock, so that a driven run
//! of one script with one `--seed` renders the same frames. A frame that ends with something made
//! in the background not in yet (a sector building, a model not drawn, an asset loading, a render
//! pipeline compiling: [`HoldsSteps::hold_steps`]) holds the next: its clocks stand, it is no
//! step, and of `Update` only the world's building runs ([`Builds`]). Every asset load goes through
//! [`LoadTracked`], which holds the steps from the request itself (#5785) through background IO
//! ([`HoldsSteps::hold_assets`]) and handover ([`HoldsSteps::hold_steps`]), so that assets enter
//! the world in one order whichever load ends first, and the world's systems run one at a time in
//! one order. [`Steps`] counts the frames on which the game's time ran, which `wait steps` and
//! `step` wait for. Without the flag every frame is a step of its own length.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use web_time::{Duration, Instant};

use bevy::asset::{
    AssetPath, LoadBuilder, LoadState, RecursiveDependencyLoadState, UntypedAssetId,
    handle_internal_asset_events, meta::Settings,
};
use bevy::ecs::schedule::{
    ApplyDeferred, NodeId, ScheduleCleanupPolicy, ScheduleLabel, SingleThreadedExecutor,
    Stepping as Skips,
};
use bevy::prelude::*;
use bevy::time::{TimeSystems, TimeUpdateStrategy};

use crate::files;
use crate::pause::Play;

/// Whether [`LoadTracked`] attaches load guards and records requested asset ids (enabled under
/// `--fixed-step`).
static TRACKING: AtomicBool = AtomicBool::new(false);

/// Background asset load tasks currently alive from their synchronous request until after
/// `AssetServer` sends their `InternalAssetEvent::Loaded` / `Failed` (`LoadBuilder::with_guard`).
static GUARDED: AtomicUsize = AtomicUsize::new(0);

/// Asset ids requested through [`LoadTracked`] since the last `Last` check.
static PENDING: Mutex<Vec<UntypedAssetId>> = Mutex::new(Vec::new());

/// Enables request-time asset load tracking for `--fixed-step` before plugins build (#5785).
pub fn track_loads() {
    TRACKING.store(true, Ordering::Release);
}

/// Counts a requested asset load in [`GUARDED`] from its synchronous request until its background
/// task finishes sending `InternalAssetEvent` (or is cancelled or dropped on a cache hit).
struct LoadGuard;

impl LoadGuard {
    fn new() -> Self {
        GUARDED.fetch_add(1, Ordering::AcqRel);
        Self
    }
}

impl Drop for LoadGuard {
    fn drop(&mut self) {
        GUARDED.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Whether `id` is still loading or waiting on recursive dependencies in `server` (matching Bevy's
/// own `AssetServer::wait_for_asset_id_poll_fn`).
fn is_pending(server: &AssetServer, id: UntypedAssetId) -> bool {
    matches!(
        server.get_load_states(id),
        Some((LoadState::Loading, _, _))
            | Some((_, _, RecursiveDependencyLoadState::Loading))
            | Some((
                LoadState::Loaded,
                _,
                RecursiveDependencyLoadState::NotLoaded
            ))
    )
}

/// Records `id` in [`PENDING`] if it has not already finished loading in `server`.
fn record(server: &AssetServer, id: UntypedAssetId) {
    if is_pending(server, id)
        && let Ok(mut pending) = PENDING.lock()
    {
        pending.push(id);
    }
}

/// Starts asset loads tracked by `--fixed-step` from their synchronous request (#5785).
pub trait LoadTracked {
    /// Begins loading an asset as [`AssetServer::load`] does, holding `--fixed-step` from this
    /// request through background IO, recursive dependencies and handover.
    fn load_tracked<'a, A: Asset>(&self, path: impl Into<AssetPath<'a>>) -> Handle<A>;

    /// Returns a [`TrackedLoadBuilder`] as [`AssetServer::load_builder`] does, holding
    /// `--fixed-step` from the request.
    #[must_use = "the load doesn't start until TrackedLoadBuilder has been consumed"]
    fn load_tracked_builder(&self) -> TrackedLoadBuilder<'_>;
}

/// A [`LoadBuilder`] that attaches a [`LoadGuard`] and records the requested [`UntypedAssetId`]
/// when `--fixed-step` tracks loads.
pub struct TrackedLoadBuilder<'a> {
    /// The asset server on which the load is requested.
    server: &'a AssetServer,
    /// The underlying Bevy load builder.
    builder: LoadBuilder<'a>,
}

impl TrackedLoadBuilder<'_> {
    /// Overrides the loader settings as [`LoadBuilder::with_settings`] does.
    #[must_use = "the load doesn't start until TrackedLoadBuilder has been consumed"]
    pub fn with_settings<S: Settings>(
        mut self,
        settings: impl Fn(&mut S) + Send + Sync + 'static,
    ) -> Self {
        self.builder = self.builder.with_settings(settings);
        self
    }

    /// Begins loading an asset of type `A` stored at `path`, tracking it under `--fixed-step`.
    pub fn load<'b, A: Asset>(self, path: impl Into<AssetPath<'b>>) -> Handle<A> {
        let tracking = TRACKING.load(Ordering::Relaxed);
        let builder = if tracking {
            self.builder.with_guard(LoadGuard::new())
        } else {
            self.builder
        };
        let handle = builder.load(path);
        if tracking {
            record(self.server, handle.id().untyped());
        }
        handle
    }
}

impl LoadTracked for AssetServer {
    fn load_tracked<'a, A: Asset>(&self, path: impl Into<AssetPath<'a>>) -> Handle<A> {
        self.load_tracked_builder().load(path)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "LoadTracked wraps AssetServer::load_builder to track loads from their request"
    )]
    fn load_tracked_builder(&self) -> TrackedLoadBuilder<'_> {
        TrackedLoadBuilder {
            server: self,
            builder: self.load_builder(),
        }
    }
}

/// The `files::loads().1` ended count captured just before `handle_internal_asset_events` runs, so
/// [`settling`] holds one handover frame for any unguarded default-source read that ended after it.
#[derive(Resource, Debug, Default)]
struct HandedOver(Option<u64>);

/// The step of `--fixed-step`, the time every frame advances the clocks by.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixed(pub Duration);

/// The run's steps: whether this frame is one, and how many frames the game's time ran on.
#[derive(Resource, Debug, Default)]
pub struct Steps {
    /// The frames on which the game's time ran, since the process started.
    ran: u64,
    /// Whether this frame's clocks advanced: always without [`Fixed`].
    this: bool,
    /// Since when, by the wall clock, the steps have been held.
    since: Option<Instant>,
    /// Whether the hold lasted [`AT_MOST`], so that the steps run on though something waits.
    gave_up: bool,
    /// Whether the asset server holds back what loaded in this frame.
    withheld: bool,
}

impl Steps {
    /// The frames on which the game's time ran.
    pub fn ran(&self) -> u64 {
        self.ran
    }

    /// A [`Steps`] whose current frame is an active step (`this = true`), for tests.
    #[cfg(test)]
    pub(crate) fn active_for_test() -> Self {
        Self {
            this: true,
            ..Self::default()
        }
    }
}

/// What holds the next frame, as the end of this one found it.
#[derive(Resource, Debug, Default)]
struct Holds {
    /// The names given to [`HoldsSteps::hold_steps`] and [`HoldsSteps::hold_assets`].
    why: Vec<&'static str>,
    /// Whether one of [`HoldsSteps::hold_assets`] holds it, which holds back what loaded too.
    assets: bool,
}

/// The steps of `step N` still to run in a paused game, and whether the game's time runs for them.
#[derive(Resource, Debug, Default)]
pub struct Stepping {
    left: u32,
    running: bool,
}

impl Stepping {
    /// Runs `n` more steps of a paused game, each rendered.
    pub fn add(&mut self, n: u32) {
        self.left = self.left.saturating_add(n);
    }
}

/// How long, by the wall clock, a hold lasts before the steps run on, the log naming what held
/// them: a model that never comes would hold them for ever.
const AT_MOST: Duration = Duration::from_secs(10);

/// The step of the systems of `Last` that find what holds the next frame, before [`decide`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hold;

/// The world's building: the systems of `Update` that a held frame runs under the flag, and the
/// only ones, through Bevy's stepping ([`Skips`]), so that what holds the steps, and for how many
/// frames, changes nothing of the play (#5778). A system joins it only if it takes in, or makes
/// drawable, what the background made, changes nothing on a frame that brings it nothing, and
/// draws no dice that the play draws and reads no clock. The script, sent input, screenshots and
/// recordings wait for a step ([`on_step`]); the player's own keys and clicks in a held frame are
/// lost to the play. Without the flag it is a set like another.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Builds;

/// A module's test of what it makes in the background, which holds the steps while it is busy:
/// true only while the systems of [`Builds`] alone can make it false, as no other runs meanwhile.
pub trait HoldsSteps {
    /// Holds the next step in the frames that end with `busy` true; `why` names it in the log
    /// if the hold lasts.
    fn hold_steps<M>(
        &mut self,
        why: &'static str,
        busy: impl IntoSystem<(), bool, M> + 'static,
    ) -> &mut Self;

    /// Holds the next step as [`HoldsSteps::hold_steps`] does, and what loaded with it: for work
    /// whose results enter the world over several frames, so that what loads enters after them.
    fn hold_assets<M>(
        &mut self,
        why: &'static str,
        busy: impl IntoSystem<(), bool, M> + 'static,
    ) -> &mut Self;
}

impl HoldsSteps for App {
    fn hold_steps<M>(
        &mut self,
        why: &'static str,
        busy: impl IntoSystem<(), bool, M> + 'static,
    ) -> &mut Self {
        hold(self, why, false, busy)
    }

    fn hold_assets<M>(
        &mut self,
        why: &'static str,
        busy: impl IntoSystem<(), bool, M> + 'static,
    ) -> &mut Self {
        hold(self, why, true, busy)
    }
}

/// Adds the test `busy` of what holds the next step, and what loaded too where `assets`.
fn hold<'a, M>(
    app: &'a mut App,
    why: &'static str,
    assets: bool,
    busy: impl IntoSystem<(), bool, M> + 'static,
) -> &'a mut App {
    // An app without this module's plugin (a module's tests) holds nothing.
    app.add_systems(
        Last,
        busy.pipe(move |In(busy): In<bool>, holds: Option<ResMut<Holds>>| {
            if let Some(mut holds) = holds.filter(|_| busy) {
                holds.why.push(why);
                holds.assets |= assets;
            }
        })
        .run_if(resource_exists::<Fixed>)
        .in_set(Hold),
    )
}

/// Whether this frame is a step, the condition of the systems that run on the steps alone.
pub fn on_step(steps: Option<Res<Steps>>) -> bool {
    steps.is_none_or(|steps| steps.this)
}

/// Whether the asset server hands over what loaded in this frame, the condition of its system.
fn hands_over(steps: Option<Res<Steps>>) -> bool {
    steps.is_none_or(|steps| !steps.withheld)
}

/// The clocks advanced by the step from the first frame.
fn start(fixed: Option<Res<Fixed>>, mut strategy: ResMut<TimeUpdateStrategy>) {
    if let Some(fixed) = fixed {
        *strategy = TimeUpdateStrategy::ManualDuration(fixed.0);
    }
}

/// Counts the frame as the clocks advanced it.
fn count(
    (real, game): (Res<Time<Real>>, Res<Time<Virtual>>),
    fixed: Option<Res<Fixed>>,
    mut steps: ResMut<Steps>,
) {
    steps.this = fixed.is_none() || real.delta() > Duration::ZERO;
    if game.delta() > Duration::ZERO {
        steps.ran += 1;
    }
}

/// The step of the next frame, or none where something holds it, and whether what loaded waits,
/// unless the hold has lasted [`AT_MOST`].
fn decide(
    fixed: Option<Res<Fixed>>,
    mut holds: ResMut<Holds>,
    mut steps: ResMut<Steps>,
    (mut strategy, skips): (ResMut<TimeUpdateStrategy>, Option<ResMut<Skips>>),
) {
    let Holds { why: held, assets } = std::mem::take(&mut *holds);
    let Some(fixed) = fixed else {
        return;
    };
    let hold = if held.is_empty() {
        if steps.since.take().is_some() {
            debug!("fixed step: steps run again after the step {}", steps.ran);
        }
        steps.gave_up = false;
        false
    } else {
        if steps.since.is_none() {
            debug!(
                "fixed step: holding after the step {} by {}",
                steps.ran,
                held.join(", ")
            );
        }
        let since = *steps.since.get_or_insert_with(Instant::now);
        if !steps.gave_up && since.elapsed() >= AT_MOST {
            steps.gave_up = true;
            warn!(
                "fixed step: held {} s by {}; the steps run on",
                AT_MOST.as_secs(),
                held.join(", ")
            );
        }
        !steps.gave_up
    };
    steps.withheld = hold && assets;
    *strategy = TimeUpdateStrategy::ManualDuration(if hold { Duration::ZERO } else { fixed.0 });
    // Bevy takes the change in as the next frame begins.
    if let Some(mut skips) = skips.filter(|skips| skips.is_enabled() != hold) {
        if hold {
            skips.enable();
        } else {
            skips.disable();
        }
    }
}

/// Marks the systems of [`Builds`] to run while Bevy's stepping skips the rest of `Update`, as
/// `Update`'s built graph lists them, again whenever its systems change in number: `Update`'s
/// graph is built and in [`Schedules`] by `Last`.
fn mark_builds(schedules: Res<Schedules>, mut skips: ResMut<Skips>, mut marked: Local<usize>) {
    let Some(update) = schedules.get(Update) else {
        return;
    };
    let count = update.systems_len();
    if count == *marked {
        return;
    }
    let Ok(builds) = update.graph().systems_in_set(Builds.intern()) else {
        return;
    };
    for &key in builds {
        skips.always_run_node(Update, NodeId::System(key));
    }
    *marked = count;
}

/// Lets the game's time of a paused game run for the steps of `step N`, and stops it after them.
fn step(
    mut stepping: ResMut<Stepping>,
    mut time: ResMut<Time<Virtual>>,
    play: Option<Res<State<Play>>>,
    halt: Option<Res<crate::pause::Halt>>,
) {
    if stepping.running && time.delta() > Duration::ZERO {
        stepping.left = stepping.left.saturating_sub(1);
    }
    let paused = play.is_some_and(|play| *play.get() == Play::Paused)
        || halt.is_some_and(|halt| halt.held());
    if stepping.left > 0 && paused {
        time.unpause();
        stepping.running = true;
    } else if stepping.running {
        // A game that went on meanwhile keeps its time running.
        if paused {
            time.pause();
        }
        stepping.running = false;
        stepping.left = 0;
    }
}

/// Records `files::loads().1` right before `handle_internal_asset_events` drains loaded assets.
fn snapshot_handed_over(mut handed: ResMut<HandedOver>) {
    handed.0 = Some(files::loads().1);
}

/// Phase 1: holds the steps and asset handover while any guarded load task or `AssetFiles` reader
/// is running in the background.
fn io_busy() -> bool {
    GUARDED.load(Ordering::Acquire) > 0 || files::loads().0 > 0
}

/// Phase 2: holds the steps (without withholding `handle_internal_asset_events`) while any
/// requested asset or recursive dependency is still pending handover, or an unguarded `AssetFiles`
/// read finished after the last handover.
fn settling(
    server: Option<Res<AssetServer>>,
    handed: Res<HandedOver>,
    mut tracked: Local<HashSet<UntypedAssetId>>,
    mut initial_ended: Local<Option<u64>>,
) -> bool {
    let Some(server) = server else {
        return false;
    };
    if let Ok(mut pending) = PENDING.lock() {
        tracked.extend(pending.drain(..));
    }
    tracked.retain(|&id| is_pending(&server, id));
    let ended = files::loads().1;
    let seen = handed
        .0
        .unwrap_or_else(|| *initial_ended.get_or_insert(ended));
    !tracked.is_empty() || ended != seen
}

/// The fixed step: the clocks, the holds and `step`.
pub struct FixedStepPlugin;

impl Plugin for FixedStepPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Steps>()
            .init_resource::<Holds>()
            .init_resource::<Stepping>()
            .init_resource::<HandedOver>()
            .add_systems(Startup, start)
            .add_systems(First, count.after(TimeSystems))
            .add_systems(Last, (decide.after(Hold), step.after(decide)))
            .hold_assets("assets loading", io_busy)
            .hold_steps("assets handing over", settling);
        // Bevy's system that hands over what loaded, again under the condition; an app without
        // the asset server (a module's tests) has none.
        let removed = app.remove_systems_in_set(
            PreUpdate,
            handle_internal_asset_events,
            ScheduleCleanupPolicy::RemoveSystemsOnly,
        );
        if removed.is_ok_and(|removed| removed > 0) {
            app.add_systems(
                PreUpdate,
                (
                    snapshot_handed_over.before(handle_internal_asset_events),
                    handle_internal_asset_events.ambiguous_with_all(),
                )
                    .run_if(hands_over),
            );
        }
    }

    fn finish(&self, app: &mut App) {
        // Under the flag every schedule of the world runs its systems one at a time in one order:
        // those that the schedules leave unordered would run in whichever order the threads take
        // them, which changes from run to run (#5343).
        if app.world().contains_resource::<Fixed>() {
            track_loads();
            for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
                schedule.set_executor(SingleThreadedExecutor::new());
            }
            // A held frame runs of `Update` the systems of `Builds` alone, and the points where
            // their commands apply.
            let mut skips = Skips::new();
            skips
                .add_schedule(Update)
                .always_run(Update.intern(), ApplyDeferred);
            app.insert_resource(skips)
                .add_systems(Last, mark_builds.before(decide));
        }
    }
}

#[cfg(test)]
mod tests;
