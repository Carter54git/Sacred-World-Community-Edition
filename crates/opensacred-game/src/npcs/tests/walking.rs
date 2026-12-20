//! Tests of an NPC's walk (`walk`): through a building's entrance, its first step after a
//! placement (`JustPlaced`), off the timer (`sectors::OffTimer`), and out of the 3 × 3 about the
//! hero (`sectors::walkers_cells`).

use super::*;

/// Where an NPC standing at `from` on `level` of the tests' house (`Heights::house`) stands
/// once its walk `order` ends, run by [`walk`] a frame of 16 ms at a time, on which level, and
/// the most it turned in one frame, in radians; `None` while it walks on after 300 frames.
fn walked_in_the_house(from: Vec3, level: Level, order: Walk) -> Option<(Vec3, Level, f32)> {
    walked_on(Heights::house(), (from, level, false), order)
        .map(|(at, level, turned, _)| (at, level, turned))
}

/// [`walked_in_the_house`] on `heights`, the NPC put there where `marked` ([`JustPlaced`]), and
/// whether it is marked still.
fn walked_on(
    heights: Heights,
    (from, level, marked): (Vec3, Level, bool),
    order: Walk,
) -> Option<(Vec3, Level, f32, bool)> {
    let layered = buildings::Layered::at(&heights, from.x, from.z, level);
    let mut app = walking(heights);
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            order,
            layered,
            crowd::InTheWay::of(0, 0, level),
            walker(),
        ))
        .id();
    if marked {
        app.world_mut().entity_mut(npc).insert(JustPlaced);
    }
    let mut turned = 0.0_f32;
    let mut facing = None;
    for _ in 0..300 {
        app.update();
        let world = app.world();
        let at = world.get::<Transform>(npc)?;
        if let Some(before) = facing.replace(at.rotation) {
            turned = turned.max(at.rotation.angle_between(before));
        }
        if world.get::<Walk>(npc).is_none() {
            return Some((
                at.translation,
                world.get::<crowd::InTheWay>(npc)?.level,
                turned,
                world.get::<JustPlaced>(npc).is_some(),
            ));
        }
    }
    None
}

/// An app that runs [`walk`] on `heights` a frame of 16 ms at a time.
fn walking(heights: Heights) -> App {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(16),
        ))
        .insert_resource(heights)
        .init_resource::<crowd::Crowd>()
        .init_resource::<hero::GameSpeed>()
        .init_resource::<WorldTick>()
        .add_systems(
            Update,
            (
                |time: Res<Time>, mut tick: ResMut<WorldTick>| tick.gather(time.delta_secs()),
                walk,
            )
                .chain(),
        );
    app
}

/// An NPC of no model that walks.
fn walker() -> Npc {
    Npc {
        gltf: Handle::default(),
        model: String::new(),
        names: ClipNames::default(),
        graph: None,
        player: None,
        hands_empty: true,
        instrument: None,
        hits: Hits {
            class: 0,
            share: 1.0,
        },
        pace: 1.0,
        stilled: None,
    }
}

#[test]
fn a_creature_off_the_timer_stands_in_its_walk_and_walks_on_as_it_runs_again() {
    // docs/re/movement.md, "The active sectors": the update that walks it stands, and it goes on
    // from where it stood.
    let point = |cell| {
        let point = paths::centre(cell);
        Vec3::new(point.x, 0.0, point.y)
    };
    let (from, to) = (point((5, 9)), point((5, 14)));
    let heights = Heights::house();
    let layered = buildings::Layered::at(&heights, from.x, from.z, None);
    let mut app = walking(heights);
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::run(to, None, 276.0),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::sectors::OffTimer,
        ))
        .id();
    for _ in 0..100 {
        app.update();
    }
    let at = |app: &App| app.world().get::<Transform>(npc).unwrap().translation;
    assert_eq!(at(&app), from);
    assert!(app.world().get::<Walk>(npc).is_some());
    app.world_mut()
        .entity_mut(npc)
        .remove::<crate::sectors::OffTimer>();
    for _ in 0..300 {
        app.update();
        if app.world().get::<Walk>(npc).is_none() {
            break;
        }
    }
    assert!(app.world().get::<Walk>(npc).is_none());
    assert!((at(&app) - to).length() <= hero::ARRIVED, "{}", at(&app));
}

#[test]
fn a_creatures_first_step_after_a_placement_onto_a_teleports_cell_is_refused() {
    // docs/re/movement.md, "The first step after a placement": put just short of a teleport's
    // cell (the nibble 3), which may be walked on, its first step there is refused, its walk
    // ended where it stands and its mark gone; its next walk steps on through it.
    let heights = || Heights::row(&[0x40, 0x40, 0x43]);
    let point = |cell| {
        let point = paths::centre(cell);
        Vec3::new(point.x, 0.0, point.y)
    };
    let from = point((1, 0)).lerp(point((2, 0)), 0.47);
    let beyond = point((4, 0));
    let (at, _, _, marked) = walked_on(
        heights(),
        (from, None, true),
        Walk::run(beyond, None, 276.0),
    )
    .expect("the walk ends");
    assert!((at - from).length() < 1e-3, "{at}");
    assert!(!marked);
    let (at, _, _, _) = walked_on(
        heights(),
        (from, None, false),
        Walk::run(beyond, None, 276.0),
    )
    .expect("the walk ends");
    assert!((at - beyond).length() <= hero::ARRIVED, "{at}");
    // Its first step onto a cell that refuses none takes the mark and goes on.
    let back = point((0, 0));
    let (at, _, _, marked) = walked_on(heights(), (from, None, true), Walk::run(back, None, 276.0))
        .expect("the walk ends");
    assert!((at - back).length() <= hero::ARRIVED, "{at}");
    assert!(!marked);
}

#[test]
fn a_walk_onto_the_ground_of_an_entrance_ends_inside() {
    // The chapel's door as the house has it: the door (5, 6) an entrance on the ground, the
    // cells in front of it on row 7 exits of the inside. The novice, on the ground three cells
    // out, is sent onto the door's ground, as her queue's walk is onto her own level (#1438).
    let house = Some((0, 0, 1));
    let point = |cell| {
        let point = paths::centre(cell);
        Vec3::new(point.x, 0.0, point.y)
    };
    let (door, out) = (point((5, 6)), point((5, 9)));
    let (at, level, turned) =
        walked_in_the_house(out, None, Walk::run(door, None, 276.0).onto(None))
            .expect("the walk ends");
    // It stands at the door inside, where the entrance took it.
    assert!((at - door).length() <= hero::ARRIVED, "{at}");
    assert_eq!(level, house);
    assert!(turned < 0.1, "{turned}");
    // Its queue, finding it on another level than the walk's, orders the walk again from
    // there: it had gone out through the exit before the door to come in onto its ground
    // again, round at every frame, its walk never ending; now the walk ends where it stands.
    let (again, level, turned) =
        walked_in_the_house(at, house, Walk::run(door, house, 276.0).onto(None))
            .expect("the walk ends");
    assert!((again - at).length() < 1.0, "{again}");
    assert_eq!(level, house);
    assert!(turned < 0.1, "{turned}");
}

/// A sector of flat grass at `(x, y)` (`Heights::row`'s).
fn grass(x: u32, y: u32) -> opensacred_data::world::Sector {
    let cell = opensacred_data::world::Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    opensacred_data::world::Sector {
        x,
        y,
        id: x + 100 * y,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    }
}

/// A streamer whose assets in `dir` hold the [`grass`] sectors `sectors`, each a file of its own.
fn streamer_of(dir: &std::path::Path, sectors: &[(u32, u32)]) -> crate::sectors::Streamer {
    use opensacred_data::world::{SectorEntry, Sprites, World};
    std::fs::create_dir_all(dir.join("world")).unwrap();
    let entries = sectors
        .iter()
        .map(|&(x, y)| {
            let file = format!("{x}_{y}.sector");
            let sector = grass(x, y).encode().unwrap();
            std::fs::write(dir.join("world").join(&file), sector).unwrap();
            SectorEntry {
                x,
                y,
                id: x + 100 * y,
                file,
                music: 0,
                area: 0,
                dungeon: false,
                weather: Vec::new(),
                nature: 0,
                reach: None,
            }
        })
        .collect();
    crate::sectors::Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
        assets: dir.to_path_buf(),
        world: World {
            sectors: entries,
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        },
        sprites: Sprites {
            sprites: Vec::new(),
        },
        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
        shadows: None,
    }))
}

#[test]
fn a_queued_walk_out_of_the_3_by_3_stops_on_the_idle_sectors_first_cell_and_is_dropped() {
    // docs/re/movement.md, "No step in an idle sector" and "The way's reach and its sectors": the
    // hero in sector (1, 0), the creature in (2, 0) is sent into (3, 0), idle, whose cells no
    // sector loaded holds; its way reads them, it stops on the idle sector's first column, and
    // its queue drops the walk and goes on.
    let dir = std::env::temp_dir().join(format!("opensacred-walkers-cells-{}", std::process::id()));
    let streamer = streamer_of(&dir, &[(0, 0), (1, 0), (2, 0), (3, 0), (2, 1)]);
    let point = |cell| {
        let point = paths::centre(cell);
        Vec3::new(point.x, 0.0, point.y)
    };
    let mut heights = Heights::default();
    for x in 0..3 {
        heights.add(&grass(x, 0));
    }
    let (from, to) = (point((180, 30)), point((220, 30)));
    assert!(!heights.holds((192, 30)));
    let layered = buildings::Layered::at(&heights, from.x, from.z, None);
    let off = point((150, 60));
    let off_layered = buildings::Layered::at(&heights, off.x, off.z, None);
    let mut app = walking(heights);
    app.insert_resource(streamer)
        .add_message::<sfx::Play>()
        .add_systems(
            Update,
            (crate::sectors::walkers_cells, take_steps)
                .chain()
                .before(walk),
        );
    app.world_mut().spawn((
        Transform::from_translation(point((100, 30))),
        hero::Body::standing(),
    ));
    let mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    let steps = [
        Queued::Walk {
            to,
            onto: None,
            orders: 0,
            noted: Vec3::ZERO,
        },
        Queued::Sound(7),
    ];
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            mind,
            ScriptQueue(steps.into()),
        ))
        .id();
    // One off the timer at the edge of (2, 1), which walks not, reads none of it.
    app.world_mut().spawn((
        Transform::from_translation(off),
        Walk::run(point((150, 80)), None, 276.0),
        off_layered,
        crowd::InTheWay::of(0, 0, None),
        walker(),
        crate::sectors::OffTimer,
    ));
    let cell = |app: &App| {
        let at = app.world().get::<Transform>(npc).unwrap().translation;
        paths::cell_of(at.x, at.z)
    };
    let left = |app: &App| {
        app.world()
            .get::<ScriptQueue>(npc)
            .map(|queue| queue.0.len())
    };
    let mut stopped = None;
    for frame in 0..3_000 {
        app.update();
        if stopped.is_none() && cell(&app).0 >= 192 {
            stopped = Some(frame);
        }
        if left(&app) != Some(2) {
            break;
        }
    }
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(left(&app), Some(1));
    assert_eq!(cell(&app), (192, 30));
    assert!(stopped.is_some());
    // It stands there.
    for _ in 0..100 {
        app.update();
    }
    assert_eq!(cell(&app), (192, 30));
    assert!(app.world().get::<Walk>(npc).is_none());
    let heights = app.world().resource::<Heights>();
    assert!(heights.holds((192, 30)));
    assert!(!heights.holds((150, 70)));
}
