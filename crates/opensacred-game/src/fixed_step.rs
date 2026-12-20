//! The fixed step of the game's time (`--fixed-step MS`, #5320): every frame advances the clocks,
//! the real one and the game's, by one [`Fixed`] step whatever the wall clock, so that a driven run
//! of one script with one `--seed` renders the same frames. A frame that ends with something made
//! in the background not in yet (a sector building, a model not drawn, an asset loading, a render
//! pipeline compiling: what the modules name by [`HoldsSteps::hold_steps`]) holds the next: its
//! clocks stand and it is no step, and the script, the screenshots and the recordings run on the
//! steps alone ([`on_step`]). The asset server hands over what loaded only once no load and no
//! work of [`HoldsSteps::hold_assets`] is under way, so that it enters the world in one order
//! whichever load ends first, and the world's systems run one at a time in one order.
//! [`Steps`] counts the frames on which the game's time ran, which `wait steps` and `step` wait
//! for. Without the flag every frame is a step of its own length.

use web_time::{Duration, Instant};

use bevy::asset::handle_internal_asset_events;
use bevy::ecs::schedule::{ScheduleCleanupPolicy, SingleThreadedExecutor};
use bevy::prelude::*;
use bevy::time::{TimeSystems, TimeUpdateStrategy};

use crate::files;
use crate::pause::Play;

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

/// The frames that a loaded asset holds the steps after its load ends: Bevy takes it in at the
/// next frame's start and tells of it at that frame's end, which its users read at the frame after.
const SETTLE: u32 = 2;

/// The step of the systems of `Last` that find what holds the next frame, before [`decide`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hold;

/// A module's test of what it makes in the background, which holds the steps while it is busy.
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
    mut strategy: ResMut<TimeUpdateStrategy>,
) {
    let Holds { why: held, assets } = std::mem::take(&mut *holds);
    let Some(fixed) = fixed else {
        return;
    };
    let hold = if held.is_empty() {
        steps.since = None;
        steps.gave_up = false;
        false
    } else {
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
}

/// Lets the game's time of a paused game run for the steps of `step N`, and stops it after them.
fn step(
    mut stepping: ResMut<Stepping>,
    mut time: ResMut<Time<Virtual>>,
    play: Option<Res<State<Play>>>,
) {
    if stepping.running && time.delta() > Duration::ZERO {
        stepping.left = stepping.left.saturating_sub(1);
    }
    let paused = play.is_some_and(|play| *play.get() == Play::Paused);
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

/// Holds the steps while an asset loads, and for [`SETTLE`] frames after the last load ended.
fn loading(mut seen: Local<Option<(u64, u32)>>) -> bool {
    let (under_way, ended) = files::loads();
    // The loads ended before the first frame are settled.
    let (last, quiet) = seen.get_or_insert((ended, SETTLE));
    if *last == ended {
        *quiet = quiet.saturating_add(1);
    } else {
        (*last, *quiet) = (ended, 0);
    }
    under_way > 0 || *quiet < SETTLE
}

/// The fixed step: the clocks, the holds and `step`.
pub struct FixedStepPlugin;

impl Plugin for FixedStepPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Steps>()
            .init_resource::<Holds>()
            .init_resource::<Stepping>()
            .add_systems(Startup, start)
            .add_systems(First, count.after(TimeSystems))
            .add_systems(Last, (decide.after(Hold), step.after(decide)))
            .hold_assets("assets loading", loading);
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
                handle_internal_asset_events
                    .ambiguous_with_all()
                    .run_if(hands_over),
            );
        }
    }

    fn finish(&self, app: &mut App) {
        // Under the flag every schedule of the world runs its systems one at a time in one order:
        // those that the schedules leave unordered would run in whichever order the threads take
        // them, which changes from run to run (#5343).
        if app.world().contains_resource::<Fixed>() {
            for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
                schedule.set_executor(SingleThreadedExecutor::new());
            }
        }
    }
}

#[cfg(test)]
mod tests;
