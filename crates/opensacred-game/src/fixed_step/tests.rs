use super::*;

/// What holds the steps in a test.
#[derive(Resource, Default)]
struct Busy(bool);

const STEP: Duration = Duration::from_millis(10);

/// An app of the fixed step alone, at [`STEP`] where `fixed`, its steps held while [`Busy`].
fn app(fixed: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(FixedStepPlugin)
        .init_resource::<Busy>()
        .hold_steps("the test", |busy: Res<Busy>| busy.0);
    if fixed {
        app.insert_resource(Fixed(STEP));
    }
    app
}

fn game_time(app: &App) -> Duration {
    app.world().resource::<Time<Virtual>>().elapsed()
}

fn real_time(app: &App) -> Duration {
    app.world().resource::<Time<Real>>().elapsed()
}

fn on_step(app: &App) -> bool {
    app.world().resource::<Steps>().this
}

#[test]
fn every_frame_advances_the_clocks_by_the_step() {
    let mut app = app(true);
    // The first frame starts the clocks, as without the flag, and is no step.
    app.update();
    assert!(!on_step(&app));
    assert_eq!(game_time(&app), Duration::ZERO);
    for _ in 0..5 {
        app.update();
        assert!(on_step(&app));
    }
    assert_eq!(game_time(&app), STEP * 5);
    assert_eq!(real_time(&app), STEP * 5);
    assert_eq!(app.world().resource::<Steps>().ran(), 5);
}

#[test]
fn a_hold_stands_the_clocks_from_the_next_frame_until_it_ends() {
    let mut app = app(true);
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().resource_mut::<Busy>().0 = true;
    // The frame that ends busy still ran on the step decided before it.
    app.update();
    assert_eq!(game_time(&app), STEP * 3);
    app.update();
    app.update();
    assert!(!on_step(&app));
    assert_eq!(game_time(&app), STEP * 3);
    assert_eq!(real_time(&app), STEP * 3);
    assert_eq!(app.world().resource::<Steps>().ran(), 3);
    app.world_mut().resource_mut::<Busy>().0 = false;
    // The frame that ends no longer busy is still held, as the one before decided.
    app.update();
    assert_eq!(game_time(&app), STEP * 3);
    app.update();
    assert!(on_step(&app));
    assert_eq!(game_time(&app), STEP * 4);
    assert_eq!(app.world().resource::<Steps>().ran(), 4);
}

#[test]
fn without_the_flag_every_frame_is_a_step_and_nothing_holds() {
    let mut app = app(false);
    app.world_mut().resource_mut::<Busy>().0 = true;
    for _ in 0..3 {
        app.update();
        assert!(on_step(&app));
    }
    assert!(matches!(
        app.world().resource::<TimeUpdateStrategy>(),
        TimeUpdateStrategy::Automatic
    ));
}

#[test]
fn step_runs_a_paused_games_time_for_its_steps_alone() {
    let mut app = app(true);
    app.update();
    app.insert_resource(State::new(Play::Paused));
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.update();
    let before = game_time(&app);
    app.world_mut().resource_mut::<Stepping>().add(3);
    let ran = app.world().resource::<Steps>().ran();
    for _ in 0..8 {
        app.update();
    }
    assert_eq!(game_time(&app), before + STEP * 3);
    assert_eq!(app.world().resource::<Steps>().ran(), ran + 3);
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
}

#[test]
fn step_leaves_alone_a_game_that_went_on_meanwhile() {
    let mut app = app(true);
    app.insert_resource(State::new(Play::Paused));
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.world_mut().resource_mut::<Stepping>().add(5);
    app.update();
    app.update();
    // The game goes on, as `pause off` makes it: its time runs and stays running.
    app.insert_resource(State::new(Play::Running));
    for _ in 0..4 {
        app.update();
    }
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());
}

#[test]
fn under_the_flag_the_systems_run_one_at_a_time_on_the_frames_thread() {
    let mut app = app(true);
    let threads = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    // Systems that share nothing, which the schedule leaves unordered.
    for _ in 0..8 {
        let threads = std::sync::Arc::clone(&threads);
        app.add_systems(Update, move || {
            std::thread::sleep(Duration::from_millis(1));
            threads.lock().unwrap().push(std::thread::current().id());
        });
    }
    app.finish();
    for _ in 0..3 {
        app.update();
    }
    let threads = threads.lock().unwrap();
    assert_eq!(threads.len(), 24);
    assert!(threads.iter().all(|&id| id == std::thread::current().id()));
}

/// How many frames each counted system ran on.
#[derive(Resource, Default)]
struct Ran {
    play: u32,
    builds: u32,
    seen: u32,
}

/// What a building system made, which another of the building sees in its frame.
#[derive(Component)]
struct Made;

#[test]
fn a_held_frame_runs_of_update_the_building_alone_its_commands_applied_between() {
    let mut app = app(true);
    app.init_resource::<Ran>()
        .add_systems(Update, |mut ran: ResMut<Ran>| ran.play += 1)
        .add_systems(
            Update,
            (
                |mut commands: Commands, mut ran: ResMut<Ran>| {
                    ran.builds += 1;
                    commands.spawn(Made);
                },
                |made: Query<(), With<Made>>, mut ran: ResMut<Ran>| {
                    ran.seen = u32::try_from(made.iter().count()).unwrap();
                },
            )
                .chain()
                .in_set(Builds),
        );
    app.finish();
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().resource_mut::<Busy>().0 = true;
    // The frame that ends busy is still a step; the three after it are held.
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(app.world().resource::<Steps>().ran(), 3);
    let ran = app.world().resource::<Ran>();
    assert_eq!((ran.play, ran.builds), (4, 7));
    // Each frame's building saw what it made in that frame, its commands applied at once.
    assert_eq!(ran.seen, 7);
    app.world_mut().resource_mut::<Busy>().0 = false;
    for _ in 0..2 {
        app.update();
    }
    let ran = app.world().resource::<Ran>();
    assert_eq!((ran.play, ran.builds), (5, 9));
}

/// A message of the play, written on a step.
#[derive(Message)]
struct Sent;

#[test]
fn a_message_written_on_the_step_before_a_hold_is_read_on_the_step_after_it() {
    let mut app = app(true);
    app.add_message::<Sent>()
        .init_resource::<Ran>()
        // The reader runs before the writer, so that it reads in the next frame.
        .add_systems(
            Update,
            (
                |mut sent: MessageReader<Sent>, mut ran: ResMut<Ran>| {
                    ran.seen += u32::try_from(sent.read().count()).unwrap();
                },
                |mut sent: MessageWriter<Sent>, busy: Res<Busy>| {
                    if busy.0 {
                        sent.write(Sent);
                    }
                },
            )
                .chain(),
        );
    app.finish();
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().resource_mut::<Busy>().0 = true;
    // The step that ends busy writes; the frame after it is held, and busy still.
    for _ in 0..2 {
        app.update();
    }
    app.world_mut().resource_mut::<Busy>().0 = false;
    app.update();
    // Two frames held, the reader skipped on them.
    assert_eq!(app.world().resource::<Steps>().ran(), 3);
    assert_eq!(app.world().resource::<Ran>().seen, 0);
    app.update();
    assert_eq!(app.world().resource::<Ran>().seen, 1);
}

#[test]
fn without_the_flag_the_building_is_a_set_like_another() {
    let mut app = app(false);
    app.init_resource::<Ran>()
        .add_systems(Update, |mut ran: ResMut<Ran>| ran.play += 1)
        .add_systems(
            Update,
            (|mut ran: ResMut<Ran>| ran.builds += 1).in_set(Builds),
        );
    app.finish();
    app.world_mut().resource_mut::<Busy>().0 = true;
    for _ in 0..3 {
        app.update();
    }
    let ran = app.world().resource::<Ran>();
    assert_eq!((ran.play, ran.builds), (3, 3));
    assert!(!app.world().contains_resource::<Skips>());
}

/// Serializes tests that toggle the process-wide `TRACKING`/`GUARDED`/`PENDING` statics when run
/// in one process (`cargo test`); `cargo nextest` runs each test in its own process anyway.
static LOAD_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A tiny test asset loaded from raw bytes.
#[derive(Asset, TypePath, Debug, PartialEq, Eq)]
struct Blob(Vec<u8>);

/// Loads a [`Blob`] from any `.blob` file; `gate` suspends the loader after Bevy opens the asset
/// reader and drops its own internal handle, so tests can drop the caller's handle mid-load.
#[derive(TypePath)]
struct BlobLoader {
    gate: std::sync::Arc<AsyncGate>,
}

impl bevy::asset::AssetLoader for BlobLoader {
    type Asset = Blob;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &(),
        _load_context: &mut bevy::asset::LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        self.gate.wait().await;
        let mut data = Vec::new();
        reader.read_to_end(&mut data).await?;
        Ok(Blob(data))
    }

    fn extensions(&self) -> &[&str] {
        &["blob"]
    }
}

/// An async gate that blocks [`GatedReader`] with `Poll::Pending` until opened, so cancelled
/// asset load tasks drop their [`LoadGuard`] promptly without blocking an `IoTaskPool` thread.
struct AsyncGate {
    open: std::sync::atomic::AtomicBool,
    wakers: std::sync::Mutex<Vec<std::task::Waker>>,
}

impl AsyncGate {
    fn new(open: bool) -> Self {
        Self {
            open: std::sync::atomic::AtomicBool::new(open),
            wakers: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn set(&self, open: bool) {
        self.open.store(open, Ordering::Release);
        if open && let Ok(mut wakers) = self.wakers.lock() {
            for waker in wakers.drain(..) {
                waker.wake();
            }
        }
    }

    async fn wait(&self) {
        std::future::poll_fn(|cx| {
            if self.open.load(Ordering::Acquire) {
                return std::task::Poll::Ready(());
            }
            if let Ok(mut wakers) = self.wakers.lock() {
                wakers.push(cx.waker().clone());
            }
            if self.open.load(Ordering::Acquire) {
                std::task::Poll::Ready(())
            } else {
                std::task::Poll::Pending
            }
        })
        .await;
    }
}

/// An `AssetReader` whose reads suspend until `gate` opens, without touching `files::loads()`, to
/// test that `LoadTracked` holds the steps from the request itself before any reader opens.
struct GatedReader {
    gate: std::sync::Arc<AsyncGate>,
    files: std::sync::Arc<std::collections::HashMap<String, Vec<u8>>>,
}

impl bevy::asset::io::AssetReader for GatedReader {
    async fn read<'a>(
        &'a self,
        path: &'a std::path::Path,
    ) -> Result<Box<dyn bevy::asset::io::Reader + 'a>, bevy::asset::io::AssetReaderError> {
        self.gate.wait().await;
        let key = path.to_string_lossy().replace('\\', "/");
        match self.files.get(&key) {
            Some(bytes) => Ok(Box::new(bevy::asset::io::VecReader::new(bytes.clone()))),
            None => Err(bevy::asset::io::AssetReaderError::NotFound(
                path.to_path_buf(),
            )),
        }
    }

    async fn read_meta<'a>(
        &'a self,
        path: &'a std::path::Path,
    ) -> Result<Box<dyn bevy::asset::io::Reader + 'a>, bevy::asset::io::AssetReaderError> {
        Err(bevy::asset::io::AssetReaderError::NotFound(
            path.to_path_buf(),
        ))
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a std::path::Path,
    ) -> Result<Box<bevy::asset::io::PathStream>, bevy::asset::io::AssetReaderError> {
        Err(bevy::asset::io::AssetReaderError::NotFound(
            path.to_path_buf(),
        ))
    }

    async fn is_directory<'a>(
        &'a self,
        _path: &'a std::path::Path,
    ) -> Result<bool, bevy::asset::io::AssetReaderError> {
        Ok(false)
    }
}

/// Builds a `--fixed-step` app with a [`GatedReader`] and [`BlobLoader`], returning the reader's
/// open gate and the loader's body gate.
fn gated_app(
    files: &[(&str, &[u8])],
) -> (App, std::sync::Arc<AsyncGate>, std::sync::Arc<AsyncGate>) {
    let open_gate = std::sync::Arc::new(AsyncGate::new(false));
    let load_gate = std::sync::Arc::new(AsyncGate::new(true));
    let map: std::sync::Arc<std::collections::HashMap<String, Vec<u8>>> = std::sync::Arc::new(
        files
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_vec()))
            .collect(),
    );
    let gate_clone = std::sync::Arc::clone(&open_gate);
    let mut app = App::new();
    app.register_asset_source(
        bevy::asset::io::AssetSourceId::Default,
        bevy::asset::io::AssetSourceBuilder::new(move || {
            Box::new(GatedReader {
                gate: std::sync::Arc::clone(&gate_clone),
                files: std::sync::Arc::clone(&map),
            })
        }),
    )
    .add_plugins((
        MinimalPlugins,
        AssetPlugin {
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        },
        FixedStepPlugin,
    ))
    .insert_resource(Fixed(STEP))
    .init_asset::<Blob>()
    .register_asset_loader(BlobLoader {
        gate: std::sync::Arc::clone(&load_gate),
    });
    app.finish();
    // Frame 0 starts clocks; Frame 1 is Step 1.
    app.update();
    app.update();
    (app, open_gate, load_gate)
}

#[test]
fn tracked_load_holds_steps_from_request_then_hands_over_and_cached_hits_hold_none() {
    let _guard = LOAD_TEST_LOCK.lock().unwrap();
    let (mut app, gate, _load_gate) = gated_app(&[("one.blob", b"abc")]);
    let steps_before = app.world().resource::<Steps>().ran();
    assert_eq!(steps_before, 1);

    // Request a load while the reader gate is closed (`files::loads()` stays (0, 0)): the very
    // next frame must be held from the synchronous request itself.
    let handle: Handle<Blob> = app
        .world()
        .resource::<AssetServer>()
        .load_tracked("one.blob");
    app.update(); // Step 2 (decides to hold Frame 3 with withheld=true)
    assert_eq!(app.world().resource::<Steps>().ran(), 2);
    assert!(app.world().resource::<Steps>().withheld);

    // While the gate stays closed, frames are held and time does not advance.
    app.update();
    app.update();
    assert!(!on_step(&app));
    assert_eq!(app.world().resource::<Steps>().ran(), 2);
    assert!(
        app.world()
            .resource::<Assets<Blob>>()
            .get(&handle)
            .is_none()
    );

    // Open the gate and wait until the background task finishes IO and drops its LoadGuard.
    gate.set(true);
    for _ in 0..200 {
        if GUARDED.load(Ordering::Acquire) == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(GUARDED.load(Ordering::Acquire), 0);

    // Next held frame sees Phase 1 clear (`withheld = false`) and Phase 2 still pending handover.
    app.update();
    assert!(!on_step(&app));
    assert!(!app.world().resource::<Steps>().withheld);
    // Next held frame runs `handle_internal_asset_events` and clears Phase 2.
    app.update();
    assert!(!on_step(&app));
    assert_eq!(
        app.world().resource::<Assets<Blob>>().get(&handle),
        Some(&Blob(b"abc".to_vec()))
    );
    // Next frame resumes stepping with the asset already present.
    app.update();
    assert!(on_step(&app));
    assert_eq!(app.world().resource::<Steps>().ran(), 3);

    // A second request for the already-loaded cached asset holds zero frames.
    let cached: Handle<Blob> = app
        .world()
        .resource::<AssetServer>()
        .load_tracked("one.blob");
    assert_eq!(cached.id(), handle.id());
    app.update();
    assert!(on_step(&app));
    assert_eq!(app.world().resource::<Steps>().ran(), 4);
    app.update();
    assert!(on_step(&app));
    assert_eq!(app.world().resource::<Steps>().ran(), 5);
}

#[test]
fn missing_and_dropped_tracked_loads_release_the_hold_without_stalling() {
    let _guard = LOAD_TEST_LOCK.lock().unwrap();
    let (mut app, open_gate, load_gate) = gated_app(&[("drop.blob", b"xyz")]);

    // Missing asset fails cleanly and releases the hold.
    open_gate.set(true);
    let _missing: Handle<Blob> = app
        .world()
        .resource::<AssetServer>()
        .load_tracked("missing.blob");
    for _ in 0..200 {
        if GUARDED.load(Ordering::Acquire) == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut resumed = false;
    let start_steps = app.world().resource::<Steps>().ran();
    for _ in 0..6 {
        app.update();
        if app.world().resource::<Steps>().ran() > start_steps + 1 {
            resumed = true;
            break;
        }
    }
    assert!(resumed, "a failed load must release the fixed-step hold");

    // A load whose strong handle is dropped while suspended in the loader cancels cleanly.
    load_gate.set(false);
    let dropped: Handle<Blob> = app
        .world()
        .resource::<AssetServer>()
        .load_tracked("drop.blob");
    drop(dropped);
    // `Assets::track_assets` runs in PreUpdate even when withheld, cancelling the pending task.
    let before = app.world().resource::<Steps>().ran();
    let mut released = false;
    for _ in 0..20 {
        app.update();
        if app.world().resource::<Steps>().ran() > before + 1 {
            released = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(released, "dropping a handle mid-load must release the hold");
}
