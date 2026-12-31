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
        time: 1.0,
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
            strolls: false,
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

#[test]
fn npc_on_floor_one_sent_within_25_cells_to_ground_exits_building() {
    // docs/decisions/movement.md, "The search's goal on the ground" (#6122): an NPC on floor 1
    // ordered within 25 cells to an outdoor ground cell takes the building's exit with both
    // `onto = None` and `onto = Some(floor1)`.
    let floor1 = Some((0, 0, 1));
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let (inside, outside) = (point((5, 5)), point((5, 9)));
    for order in [
        Walk::run(outside, floor1, 276.0),
        Walk::run(outside, floor1, 276.0).onto(floor1),
    ] {
        let (at, level, _, _) = walked_on(Heights::built_house(), (inside, floor1, false), order)
            .expect("the walk ends");
        assert_eq!(level, None);
        assert!((at - outside).length() <= hero::ARRIVED, "{at}");
    }
}

#[test]
fn wide_melee_npc_walks_narrow_fallback_to_fence_keeping_melee_target() {
    // docs/re/movement.md, "The search (`0x4F8AF0`)" and "The wide walkers (`+0x399`, `0x4F9410`)"
    // (`0x4FB44A`, `0x4FB698`, #6131): a wide melee walker (troll 49, radius 1, `walk.idle = false`)
    // north of a solid fence plans a narrow (`radius = 0`) fallback up to the fence without
    // overwriting its melee target.
    let mut sector = grass(0, 0);
    for x in 0..SIDE {
        sector.cells[10 * SIDE + x].ground = 0x41;
    }
    let mut heights = Heights::default();
    heights.add(&sector);
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let from = point((10, 6));
    let melee_target = point((10, 14));
    let layered = buildings::Layered::at(&heights, from.x, from.z, None);
    let mut app = walking(heights);
    let mind = ai::Mind::new(from, 0x1, (true, false), None, [70.0, 200.0], (49, 2));
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::run(melee_target, None, 200.0).coming_on(),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            mind,
        ))
        .id();
    // First frame plans the narrow fallback to cell (10, 9) without overwriting `walk.target`.
    app.update();
    let walk_after_first = app
        .world()
        .get::<Walk>(npc)
        .expect("still walking to fence");
    assert_eq!(walk_after_first.target(), melee_target);
    let planned = walk_after_first
        .course
        .as_ref()
        .expect("narrow fallback planned");
    assert!(planned.fallback && !planned.is_unreachable());
    assert_eq!(paths::cell_of(planned.leg.x, planned.leg.z), (10, 9));
    // Subsequent frames walk right up to cell (10, 9) against the fence.
    for _ in 0..200 {
        app.update();
        if app.world().get::<Walk>(npc).is_none() {
            break;
        }
    }
    let at = app.world().get::<Transform>(npc).unwrap().translation;
    assert_eq!(paths::cell_of(at.x, at.z), (10, 9));
}

#[test]
fn unreachable_walk_avoids_per_frame_research_and_aim_preserves_unchanged_course() {
    // #6111: when no way exists (e.g. a boxed-in flying walk or no-way fallback), `Walk` caches
    // `Course::Unreachable` instead of re-searching on every frame, and `Walk::aim` with an
    // unchanged target and level keeps the cached course intact.
    let mut sector = grass(0, 0);
    for y in 4..=6 {
        for x in 4..=6 {
            if (x, y) != (5, 5) {
                sector.cells[y * SIDE + x].ground = 0x41;
            }
        }
    }
    let mut heights = Heights::default();
    heights.add(&sector);
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let from = point((5, 5));
    let target = point((15, 5));
    let layered = buildings::Layered::at(&heights, from.x, from.z, None);
    let mut app = walking(heights);
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::fly(target, None, 200.0).onto(None),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    // Frame 1 searches once and stores `Course::Unreachable`.
    app.update();
    {
        let mut walk = app.world_mut().get_mut::<Walk>(npc).unwrap();
        assert!(
            walk.course
                .as_ref()
                .is_some_and(paths::Planned::is_unreachable)
        );
        assert!(!walk.take_searched());
        // Re-aiming with the same target and level keeps the cached course.
        walk.aim(target, None, 4.0);
        assert!(
            walk.course
                .as_ref()
                .is_some_and(paths::Planned::is_unreachable)
        );
    }
    // Additional 16 ms frames (before OTHERS_AGAIN = 2.5 s) do not re-search.
    for _ in 0..5 {
        app.update();
        if let Some(mut walk) = app.world_mut().get_mut::<Walk>(npc) {
            assert!(!walk.take_searched());
        }
    }
}

#[test]
fn npc_walk_drops_off_building_without_exit_and_switches_adjacent_buildings() {
    use opensacred_data::world::{Building, Layer, LayerCell};
    let mut sector = grass(0, 0);
    // Building A at (4..=5, 5) with 2 floors (no nibble-10 exit).
    sector.cells[5 * SIDE + 4].ground = 0xD1;
    sector.cells[5 * SIDE + 4].flags = 0x1;
    sector.cells[5 * SIDE + 5].ground = 0xD1;
    sector.cells[5 * SIDE + 5].flags = 0x1;
    sector.cells[5 * SIDE + 5].offsets = [-1, 0];
    // Adjacent building B at (6..=7, 5) with 1 floor only.
    sector.cells[5 * SIDE + 6].ground = 0xD1;
    sector.cells[5 * SIDE + 6].flags = 0x1;
    sector.cells[5 * SIDE + 7].ground = 0xD1;
    sector.cells[5 * SIDE + 7].flags = 0x1;
    sector.cells[5 * SIDE + 7].offsets = [-1, 0];
    let open = |x| Layer {
        x,
        y: 5,
        width: 2,
        height: 1,
        cells: vec![
            LayerCell {
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0xD0,
            };
            2
        ],
    };
    sector.layers = vec![open(4), open(4), open(6)];
    sector.buildings = vec![
        Building {
            cell: u16::try_from(5 * SIDE + 4).unwrap(),
            floors: vec![1, 2],
            heights: vec![0, 112],
            open: false,
        },
        Building {
            cell: u16::try_from(5 * SIDE + 6).unwrap(),
            floors: vec![3],
            heights: vec![0],
            open: false,
        },
    ];
    let (a1, a2, b1) = (Some((0, 0, 1)), Some((0, 0, 2)), Some((0, 0, 3)));
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let resolve = |start_cell, start_level| {
        let mut heights = Heights::default();
        heights.add(&sector);
        let at = point(start_cell);
        let layered = buildings::Layered::at(&heights, at.x, at.z, start_level);
        let mut app = walking(heights);
        let npc = app
            .world_mut()
            .spawn((
                Transform::from_translation(at),
                Walk::run(at, start_level, 200.0),
                layered,
                crowd::InTheWay::of(0, 0, start_level),
                walker(),
            ))
            .id();
        app.update();
        app.world().get::<crowd::InTheWay>(npc).unwrap().level
    };
    // Standing on floor 1 over non-building cell (3, 5) with no exit drops to ground.
    assert_eq!(resolve((3, 5), a1), None);
    // Standing on A floor 1 over adjacent building B (6, 5) switches to B floor 1.
    assert_eq!(resolve((6, 5), a1), b1);
    // Standing on A floor 2 over adjacent building B (6, 5) drops to ground (B has 1 floor).
    assert_eq!(resolve((6, 5), a2), None);
}

#[test]
fn idle_sector_stops_flyers_and_resets_fighting_mind() {
    // #6127: `npcs::walk` stops flying walks too in idle sectors and resets `ai::Mind` to AI
    // state 0 (`0x54E6D0(1, 0)`).
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let mut heights = Heights::default();
    heights.add(&grass(0, 0));
    heights.add(&grass(5, 0));
    let mut app = walking(heights);
    app.world_mut().spawn((
        Transform::from_translation(point((10, 10))),
        hero::Body::standing(),
    ));
    let side = i32::try_from(SIDE).unwrap();
    let idle_from = point((5 * side + 10, 10));
    let idle_to = point((5 * side + 20, 10));
    let layered = buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let flyer = app
        .world_mut()
        .spawn((
            Transform::from_translation(idle_from),
            Walk::fly(idle_to, None, 200.0),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    let mut fighting_mind =
        ai::Mind::new(idle_from, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    assert!(fighting_mind.send_at_hero());
    assert!(fighting_mind.fighting());
    let fighter = app
        .world_mut()
        .spawn((
            Transform::from_translation(idle_from),
            Walk::run(idle_to, None, 140.0),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            fighting_mind,
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(flyer).is_none());
    assert!(app.world().get::<Walk>(fighter).is_none());
    assert!(!app.world().get::<ai::Mind>(fighter).unwrap().fighting());
}

#[test]
fn closed_cell_refusal_blocks_from_closed_spares_hero_followers_and_resets_mind() {
    // #6133: (1) NPC on an unwalkable cell cannot step into an adjacent wall; (2) a hero-owned
    // follower (`walk.moved == true`) keeps its `Walk` on closed-cell refusal (`0x596394`); (3) a
    // fighting non-follower NPC loses `Walk` and leaves its fight (`0x54E6D0(1, 1)`).
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let layered = buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    // 1. Standing on closed cell (0, 0) stepping toward wall (1, 0) is refused.
    let mut app = walking(Heights::row(&[0x41, 0x41, 0x40]));
    let edge = point((0, 0)).lerp(point((1, 0)), 0.48);
    let mut walk_wall = Walk::run(point((1, 0)), None, 276.0)
        .with_course(paths::Planned::unreachable(point((1, 0)), edge));
    walk_wall.moved = true;
    let stuck = app
        .world_mut()
        .spawn((
            Transform::from_translation(edge),
            walk_wall,
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    app.update();
    app.update();
    let at = app.world().get::<Transform>(stuck).unwrap().translation;
    assert_eq!(paths::cell_of(at.x, at.z), (0, 0));
    assert!(app.world().get::<Walk>(stuck).is_none());

    // 2 & 3. Stepping from open (0, 0) into closed (1, 0): hero-owned follower keeps `Walk`,
    // NPC-owned follower and fighting non-follower lose `Walk`, and fighter leaves its fight.
    let mut app = walking(Heights::row(&[0x40, 0x41, 0x40]));
    let hero = app
        .world_mut()
        .spawn((
            Transform::from_translation(point((0, 0))),
            hero::Body::standing(),
        ))
        .id();
    let npc_master = app
        .world_mut()
        .spawn(Transform::from_translation(point((0, 0))))
        .id();
    let near_wall = point((0, 0)).lerp(point((1, 0)), 0.48);
    let moved_walk = || {
        let mut w = Walk::run(point((1, 0)), None, 276.0)
            .with_course(paths::Planned::unreachable(point((1, 0)), near_wall));
        w.moved = true;
        w
    };
    let hero_follower = app
        .world_mut()
        .spawn((
            Transform::from_translation(near_wall),
            moved_walk(),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::followers::Follower::of(hero),
        ))
        .id();
    let npc_follower = app
        .world_mut()
        .spawn((
            Transform::from_translation(near_wall),
            moved_walk(),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::followers::Follower::of(npc_master),
        ))
        .id();
    let mut fighter_mind =
        ai::Mind::new(near_wall, 0x1, (true, false), None, [70.0, 276.0], (76, 2));
    assert!(fighter_mind.send_at_hero());
    let fighter = app
        .world_mut()
        .spawn((
            Transform::from_translation(near_wall),
            moved_walk(),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
            fighter_mind,
        ))
        .id();
    app.update();
    app.update();
    assert!(app.world().get::<Walk>(hero_follower).is_some());
    assert_eq!(
        paths::cell_of(
            app.world()
                .get::<Transform>(hero_follower)
                .unwrap()
                .translation
                .x,
            app.world()
                .get::<Transform>(hero_follower)
                .unwrap()
                .translation
                .z,
        ),
        (0, 0)
    );
    assert!(app.world().get::<Walk>(npc_follower).is_none());
    assert!(app.world().get::<Walk>(fighter).is_none());
    assert!(!app.world().get::<ai::Mind>(fighter).unwrap().fighting());
}

#[test]
fn first_step_placement_refusal_resets_npc_mind() {
    // #6134: first-step refusal onto a teleport cell (`0x54E6D0(1, 0)`) resets `ai::Mind` to AI
    // state 0 in addition to removing `Walk`.
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let mut app = walking(Heights::row(&[0x40, 0x40, 0x43]));
    let from = point((1, 0)).lerp(point((2, 0)), 0.48);
    let mut mind = ai::Mind::new(from, 0x1, (true, false), None, [70.0, 276.0], (76, 2));
    assert!(mind.send_at_hero());
    assert!(mind.fighting());
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::run(point((4, 0)), None, 276.0),
            buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crowd::InTheWay::of(0, 0, None),
            walker(),
            JustPlaced,
            mind,
        ))
        .id();
    app.update();
    app.update();
    assert!(app.world().get::<Walk>(npc).is_none());
    assert!(!app.world().get::<ai::Mind>(npc).unwrap().fighting());
}

#[test]
fn tracked_come_on_and_backwards_walk_evaluate_live_target_distance() {
    // #6136: mode 15 (`0x5987E8`–`0x598915`) evaluates live target distance so (1) a forward
    // `ComesOn` stops when the tracked target moves within `R` even while `walk.target` is stale,
    // and (2) a backwards walk with `tracks` + `within = R` ends as soon as live distance exceeds
    // `R`.
    let mut heights = Heights::default();
    heights.add(&grass(0, 0));
    let mut app = walking(heights);
    let layered = buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let start = Vec3::new(500.0, 0.0, 500.0);
    let target = app
        .world_mut()
        .spawn(Transform::from_translation(start + Vec3::X * 250.0))
        .id();
    // 1. Forward `ComesOn` with stale `walk.target` 250 units away, `within = 90`: moving
    // `target` to 80 units stops the walk immediately.
    let chaser = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            Walk::run(start + Vec3::X * 250.0, None, 200.0)
                .within(90.0)
                .coming_on()
                .tracking(target),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(chaser).is_some());
    app.world_mut()
        .get_mut::<Transform>(target)
        .unwrap()
        .translation = start + Vec3::X * 80.0;
    app.update();
    assert!(app.world().get::<Walk>(chaser).is_none());

    // 2. Backwards mode 15 walk starting at live distance 60 < R (90) toward a far mirrored
    // point: stops as soon as live distance exceeds 90 (well before reaching `walk.target`).
    app.world_mut()
        .get_mut::<Transform>(target)
        .unwrap()
        .translation = start;
    let stepper = app
        .world_mut()
        .spawn((
            Transform::from_translation(start + Vec3::X * 60.0),
            Walk::run(start + Vec3::X * 400.0, None, 200.0)
                .within(90.0)
                .backwards()
                .tracking(target),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(stepper).is_some());
    for _ in 0..30 {
        app.update();
        if app.world().get::<Walk>(stepper).is_none() {
            break;
        }
    }
    assert!(app.world().get::<Walk>(stepper).is_none());
    let final_d = (app.world().get::<Transform>(stepper).unwrap().translation - start)
        .xz()
        .length();
    assert!(final_d > 90.0 && final_d < 150.0, "{final_d}");
}

#[test]
fn wide_walker_avoids_corner_offset_creature_outside_marks() {
    // #6132: `npcs::walk`'s `wide` filter uses `free` (not `open`), so a creature standing at a
    // corner offset of a wide walker's candidate cell outside the 5×5 / line marks blocks that
    // gap and routes the troll (type 49, radius 1) through the alternate open 3-cell gap.
    let mut sector = grass(0, 0);
    for y in 9..=11 {
        for x in 0..SIDE {
            if !(12..=14).contains(&x) && !(18..=20).contains(&x) {
                sector.cells[y * SIDE + x].ground = 0x41;
            }
        }
    }
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let run_troll = |with_bystander: bool| {
        let mut heights = Heights::default();
        heights.add(&sector);
        let mut app = walking(heights);
        if with_bystander {
            let bystander = app.world_mut().spawn_empty().id();
            app.world_mut().resource_mut::<crowd::Crowd>().add(
                (12, 11),
                bystander,
                crowd::InTheWay::of(0, 0, None),
            );
        }
        let start = point((6, 6));
        let target = point((6, 14));
        let troll_mind = ai::Mind::new(start, 0x1, (true, false), None, [70.0, 140.0], (49, 2));
        let troll = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                Walk::run(target, None, 140.0),
                buildings::Layered {
                    building: None,
                    layer: 0,
                    open: false,
                },
                crowd::InTheWay::of(0, 0, None),
                walker(),
                troll_mind,
            ))
            .id();
        app.update();
        app.update();
        let walk = app.world().get::<Walk>(troll).expect("troll walk");
        match &walk.course.as_ref().expect("planned course").course {
            paths::Course::Way(way, _) => way.iter().map(|&(cell, _)| cell).collect::<Vec<_>>(),
            other => panic!("expected searched Course::Way, got {other:?}"),
        }
    };
    let open_path = run_troll(false);
    assert!(
        open_path.contains(&(13, 10)),
        "expected path through closer gap (13, 10), got {open_path:?}"
    );
    let blocked_path = run_troll(true);
    assert!(
        !blocked_path.contains(&(13, 10)),
        "expected corner bystander at (12, 11) to block (13, 10), got {blocked_path:?}"
    );
    assert!(
        blocked_path.contains(&(19, 10)),
        "expected detour through open gap (19, 10), got {blocked_path:?}"
    );
}

#[test]
fn wide_walker_chasing_tracked_hero_crosses_ford_and_reaches_bank_behind_boulder() {
    // #7155 (reported in #7140): a Hill Giant (type 49, radius 1) chasing a tracked hero across a
    // river ford spares the hero on its initial order (`+0x259`), switches to `Goal::Around` on
    // moving re-searches (`+0x259 = 0`), and applies `0x4F8560` goal marks (`goal_bypasses_wide`)
    // so it routes cleanly to both open bank and a cell directly behind a riverbank boulder.
    let mut sector = grass(0, 0);
    // River across rows 11..=14 with a 3-cell-wide ford at columns 10..=12 and a boulder at
    // (13..=15, 11..=12) right below the north bank row 10.
    for y in 11..=14 {
        for x in 0..SIDE {
            if !(10..=12).contains(&x) {
                sector.cells[y * SIDE + x].ground = 0x92;
            }
        }
    }
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    for hero_cell in [(16, 9), (14, 10)] {
        let mut heights = Heights::default();
        heights.add(&sector);
        let mut app = walking(heights);
        let hero_pos = point(hero_cell);
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(hero_pos),
                hero::Body::standing(),
                crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        app.world_mut().resource_mut::<crowd::Crowd>().add(
            hero_cell,
            hero,
            crowd::InTheWay::of(0, 0, None),
        );
        let start = point((14, 17));
        let giant_mind = ai::Mind::new(start, 0x1, (true, false), None, [92.0, 262.0], (49, 2));
        let giant = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                Walk::run(hero_pos, None, 262.0)
                    .within(115.0)
                    .coming_on()
                    .tracking(hero),
                buildings::Layered {
                    building: None,
                    layer: 0,
                    open: false,
                },
                crowd::InTheWay::of(crowd::BIG, 0x1, None),
                walker(),
                giant_mind,
            ))
            .id();
        for _ in 0..350 {
            app.update();
            if app.world().get::<Walk>(giant).is_none() {
                break;
            }
        }
        assert!(
            app.world().get::<Walk>(giant).is_none(),
            "Hill Giant stalled instead of reaching hero at {hero_cell:?}; at {:?}",
            paths::cell_of(
                app.world().get::<Transform>(giant).unwrap().translation.x,
                app.world().get::<Transform>(giant).unwrap().translation.z,
            )
        );
        let pos = app.world().get::<Transform>(giant).unwrap().translation;
        let d = (pos - hero_pos).xz().length();
        assert!(
            d < 115.0,
            "Hill Giant stopped too far ({d:.1}) from hero at {hero_cell:?}, at {:?}",
            paths::cell_of(pos.x, pos.z)
        );
    }
}

#[test]
fn wide_walker_ordered_to_closed_cell_adjacent_to_wall_paths_beside_it() {
    // #7155 (`0x4F8560`, `0x4F9410`): ordering a wide walker (type 49, radius 1) onto a closed
    // target cell marks its walkable eight neighbours passable (`Goal::Around`), letting it path
    // beside the closed cell even when those neighbours border another obstacle.
    let mut sector = grass(0, 0);
    // Wall along row 11 across the sector, leaving open ground on rows <= 10.
    for x in 0..SIDE {
        sector.cells[11 * SIDE + x].ground = 0x41;
    }
    // Closed cell at (14, 10) right against the wall; its northern neighbour (14, 9) is wide,
    // while (13, 10) and (15, 10) border the wall.
    sector.cells[10 * SIDE + 14].ground = 0x41;
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let mut app = walking(heights);
    let start = point((6, 6));
    let closed_target = point((14, 10));
    let giant_mind = ai::Mind::new(start, 0x1, (true, false), None, [92.0, 262.0], (49, 2));
    let giant = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            Walk::run(closed_target, None, 262.0),
            buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crowd::InTheWay::of(crowd::BIG, 0x1, None),
            walker(),
            giant_mind,
        ))
        .id();
    for _ in 0..250 {
        app.update();
        if app.world().get::<Walk>(giant).is_none() {
            break;
        }
    }
    assert!(app.world().get::<Walk>(giant).is_none());
    let at = paths::cell_of(
        app.world().get::<Transform>(giant).unwrap().translation.x,
        app.world().get::<Transform>(giant).unwrap().translation.z,
    );
    assert!(
        (at.0 - 14).abs() <= 1 && (at.1 - 10).abs() <= 1 && at != (14, 10),
        "expected wide walker beside closed target (14, 10), got {at:?}"
    );
}

#[test]
fn walkers_cells_loads_for_pre_walk_mind_and_far_follower_and_applies_trigger_patches() {
    // #6153: `walkers_cells` loads idle sectors for ticking pre-walk `Mind`s and far `Follower`s,
    // applies `StartCode` / `npcs.closed` `TriggerPatch`es on every loaded sector, and
    // `forget_cells` preserves sectors reached by far followers.
    let dir = std::env::temp_dir().join(format!(
        "opensacred-walkers-cells-6153-{}",
        std::process::id()
    ));
    let streamer = streamer_of(&dir, &[(1, 0), (2, 0), (3, 0), (5, 0)]);
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let mut heights = Heights::default();
    heights.add(&grass(1, 0));
    heights.add(&grass(2, 0));
    let mut npcs = Npcs::bare(&[]);
    npcs.closed
        .entry((3, 0))
        .or_default()
        .push(("chest_trigger".into(), (195, 30, 0)));
    let mut app = walking(heights);
    app.insert_resource(streamer)
        .insert_resource(npcs)
        .add_systems(
            Update,
            (crate::sectors::walkers_cells, crate::sectors::forget_cells).chain(),
        );
    let hero = app
        .world_mut()
        .spawn((
            Transform::from_translation(point((100, 30))),
            hero::Body::standing(),
        ))
        .id();
    // Pre-walk `Mind` (no `Walk`) near the border of sector (2, 0) reaching into idle sector (3, 0).
    let mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    app.world_mut()
        .spawn((Transform::from_translation(point((180, 30))), mind));
    // Far `Follower` in sector (5, 0) outside both 3×3 and `CELLS_RADIUS`.
    app.world_mut().spawn((
        Transform::from_translation(point((350, 30))),
        crate::followers::Follower::of(hero),
    ));
    app.update();
    let heights = app.world().resource::<Heights>();
    assert!(heights.holds((192, 30)), "sector (3, 0) loaded for Mind");
    assert!(
        !heights.walkable_on((195, 30), None),
        "closed TriggerPatch applied on sector (3, 0)"
    );
    assert!(
        heights.holds((350, 30)),
        "sector (5, 0) loaded for far Follower and kept by forget_cells"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fast_npc_step_blocks_at_wall_and_stops_at_transition_centre() {
    // #6154 (`0x5961F5`, `0x596340`): a fast NPC step cannot jump a 1-cell wall and stops at the
    // centre of a teleport/floor-change cell along a multi-cell step.
    let run_step = |row: &[u8]| {
        let mut app = App::new();
        app.add_plugins(bevy::prelude::MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(250),
            ))
            .insert_resource(Heights::row(row))
            .init_resource::<crowd::Crowd>()
            .init_resource::<hero::GameSpeed>()
            .init_resource::<WorldTick>()
            .add_systems(Update, walk);
        let start = iso::ground(0.5, 0.5);
        let goal = iso::ground(4.5, 0.5);
        let mut order = Walk::run(goal, None, 1_000.0);
        order.course = Some(paths::Planned::new(
            goal,
            goal,
            paths::Course::Straight(start.xz()),
            start,
        ));
        let npc = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                order,
                buildings::Layered {
                    building: None,
                    layer: 0,
                    open: false,
                },
                crowd::InTheWay::of(0, 0, None),
                walker(),
            ))
            .id();
        app.update();
        app.update();
        app.world().get::<Transform>(npc).unwrap().translation
    };
    let blocked = run_step(&[0x40, 0x40, 0x41, 0x40, 0x40]);
    assert_eq!(paths::cell_of(blocked.x, blocked.z), (0, 0));
    let stopped = run_step(&[0x40, 0x40, 0x43, 0x40, 0x40]);
    assert_eq!(paths::cell_of(stopped.x, stopped.z), (2, 0));
    assert!((stopped.xz() - paths::centre((2, 0))).length() < 0.01);
}

#[test]
fn npc_ordered_to_closed_cell_paths_beside_and_stops_when_adjacent() {
    // #6155 (`0x4F8560`): an NPC ordered to a closed cell walks to a neighbouring open cell's
    // centre and stops cleanly; ordered again while already adjacent it stops without moving.
    let mut sector = grass(0, 0);
    sector.cells[5 * SIDE + 6].ground = 0x41;
    let mut heights = Heights::default();
    heights.add(&sector);
    let mut app = walking(heights);
    let start = iso::ground(2.5, 5.5);
    let closed_target = iso::ground(6.5, 5.5);
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            Walk::run(closed_target, None, 180.0),
            buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    for _ in 0..200 {
        app.update();
        if app.world().get::<Walk>(npc).is_none() {
            break;
        }
    }
    assert!(app.world().get::<Walk>(npc).is_none());
    let final_pos = app.world().get::<Transform>(npc).unwrap().translation;
    let beside_centre = iso::ground(5.5, 5.5);
    assert!(
        (final_pos - beside_centre).xz().length() <= hero::ARRIVED,
        "expected NPC beside closed cell at {beside_centre:?}, got {final_pos:?}"
    );
    // Ordering again while already adjacent stops immediately without stepping.
    app.world_mut()
        .entity_mut(npc)
        .insert(Walk::run(closed_target, None, 180.0));
    app.update();
    app.update();
    assert!(app.world().get::<Walk>(npc).is_none());
    assert_eq!(
        app.world().get::<Transform>(npc).unwrap().translation,
        final_pos
    );
}

#[test]
fn walk_steer_preserves_searched_window_mode_and_recomputes_leg() {
    // #6148: `Walk::steer()` clears `course` so `paths::leg` recomputes toward a far target,
    // while preserving `Planned::searched()` so a 3+-cell course forces window search
    // (`Course::Way`, never `Course::Straight`) even on clear open ground.
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(Heights::row(&[0x40; 64]))
        .init_resource::<crowd::Crowd>()
        .init_resource::<hero::GameSpeed>()
        .init_resource::<crate::frame::WorldTick>()
        .add_systems(Update, walk);
    let start = iso::ground(5.5, 5.5);
    let old_leg = iso::ground(20.5, 5.5);
    let far_target = iso::ground(50.5, 5.5);
    let s = (None, 0, false);
    let searched = paths::Planned::new(
        old_leg,
        old_leg,
        paths::Course::Way(vec![((5, 5), s), ((6, 5), s), ((7, 5), s)], None),
        start,
    );
    assert!(searched.searched());
    let mut w = Walk::run(far_target, None, 140.0).with_course(searched);
    w.steer();
    assert!(w.course.is_none());
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            w,
            buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    app.update();
    app.update();
    let planned = app
        .world()
        .get::<Walk>(npc)
        .unwrap()
        .course
        .as_ref()
        .expect("replanned course");
    assert!(
        matches!(planned.course, paths::Course::Way(..)),
        "expected window search Course::Way after steering a searched course, got {:?}",
        planned.course
    );
    assert!(
        (planned.sought - old_leg).xz().length() > iso::CELL,
        "expected paths::leg to recompute beyond old_leg {old_leg:?}, got {:?}",
        planned.sought
    );
}

#[test]
fn no_way_fallback_at_own_cell_caches_unreachable_and_balks_without_ending_walk() {
    // #6194: when a non-fighting NPC finds no way and `ways::no_way_end` stops at the NPC's own
    // cell, `no_way_fallback` must keep `walk.target` intact and cache `Course::Unreachable`
    // rather than overwriting `walk.target` with the NPC's own cell (which ended `Walk` on the
    // same frame and caused a 10 Hz failed-BFS loop).
    let mut sector = grass(0, 0);
    for x in 0..SIDE {
        sector.cells[10 * SIDE + x].ground = 0x41;
    }
    let mut heights = Heights::default();
    heights.add(&sector);
    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    // Stand right at the north edge of cell (10, 9), directly facing the solid wall row y = 10.
    let edge = point((10, 9)).lerp(point((10, 10)), 0.49);
    let target = point((10, 15));
    let layered = buildings::Layered::at(&heights, edge.x, edge.z, None);
    let mut app = walking(heights);
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(edge),
            Walk::to(target, None, 120.0).onto(None),
            layered,
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    // Frame 1 (`dt = 0` in ManualDuration) searches once and caches `Course::Unreachable`; frame 2
    // steps into the wall and balks for `OTHERS_AGAIN` without removing `Walk`.
    app.update();
    app.update();
    let walk = app
        .world()
        .get::<Walk>(npc)
        .expect("Walk stays held instead of ending on the same frame");
    assert_eq!(walk.target(), target);
    assert!(
        walk.course
            .as_ref()
            .is_some_and(paths::Planned::is_unreachable),
        "expected Course::Unreachable when narrow fallback ends at own cell"
    );
    assert!(
        (walk.balked - paths::OTHERS_AGAIN).abs() < 1e-3,
        "expected unreachable balk to hold for OTHERS_AGAIN, got {}",
        walk.balked
    );
    // Subsequent frames while balked do not remove `Walk` or re-search.
    for _ in 0..10 {
        app.update();
        let mut walk = app.world_mut().get_mut::<Walk>(npc).expect("still balked");
        assert!(!walk.take_searched());
    }
}

#[test]
fn swing_runs_before_walk_in_npcs_plugin_and_opens_floor_one_exit_for_goes_out() {
    use std::collections::{HashMap, HashSet, VecDeque};

    use bevy::ecs::schedule::{NodeId, SystemKey};
    use bevy::state::app::AppExtStates;

    // 1. Verify `swing` is scheduled before `walk` inside `NpcsPlugin`'s `Update` schedule (#6194).
    let mut schedule_app = App::new();
    schedule_app
        .add_plugins(bevy::MinimalPlugins)
        .add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<crate::game::AppState>()
        .add_plugins(crate::npcs::NpcsPlugin);
    schedule_app
        .world_mut()
        .schedule_scope(Update, |world, schedule| {
            schedule.initialize(world).unwrap();
            let find = |needle: &str| -> SystemKey {
                schedule
                    .systems()
                    .unwrap()
                    .find_map(|(key, system)| {
                        system.name().as_string().ends_with(needle).then_some(key)
                    })
                    .unwrap_or_else(|| panic!("no system ending with {needle}"))
            };
            let graph = schedule.graph();
            let members = |root: NodeId| -> Vec<SystemKey> {
                let mut out = Vec::new();
                let mut seen = HashSet::from([root]);
                let mut queue = VecDeque::from([root]);
                while let Some(node) = queue.pop_front() {
                    match node {
                        NodeId::System(key) => out.push(key),
                        NodeId::Set(_) => {
                            for child in graph.hierarchy().neighbors(node) {
                                if seen.insert(child) {
                                    queue.push_back(child);
                                }
                            }
                        }
                    }
                }
                out
            };
            let mut edges: HashMap<SystemKey, Vec<SystemKey>> = HashMap::new();
            for (from, to) in graph.dependency().all_edges() {
                let targets = members(to);
                for src in members(from) {
                    edges.entry(src).or_default().extend(&targets);
                }
            }
            let reaches = |from: SystemKey, target: SystemKey| -> bool {
                let mut seen = HashSet::from([from]);
                let mut queue = VecDeque::from([from]);
                while let Some(node) = queue.pop_front() {
                    if node == target {
                        return true;
                    }
                    if let Some(nexts) = edges.get(&node) {
                        for &next in nexts {
                            if seen.insert(next) {
                                queue.push_back(next);
                            }
                        }
                    }
                }
                false
            };
            let swing_id = find("::doors::swing");
            let walk_id = find("::walking::walk");
            assert!(
                reaches(swing_id, walk_id),
                "swing must run before walk in Step::Npcs"
            );
        });

    // 2. Verify an indoor townsperson given `Swing::to(true)` + `Walk::to(outdoors).onto(None)`
    // in the same tick opens the floor-1 static door cell and plans a way outside instead of
    // failing BFS against the closed door.
    let mut heights = Heights::built_house();
    let floor1 = Some((0, 0, 1));
    let mut npcs_res = tests::bare_npcs();
    npcs_res
        .triggers
        .insert("house_door".into(), vec![(5, 6, 0)]);
    npcs_res
        .closed
        .insert((0, 0), vec![("house_door".into(), (5, 6, 0))]);
    apply_trigger_patches(&npcs_res, &mut heights, (0, 0));
    assert!(!heights.walkable_on((5, 6), floor1));

    let point = |cell| {
        let p = paths::centre(cell);
        Vec3::new(p.x, 0.0, p.y)
    };
    let indoors = point((5, 5));
    let outdoors = point((5, 10));
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(heights)
        .insert_resource(npcs_res)
        .init_resource::<crowd::Crowd>()
        .init_resource::<hero::GameSpeed>()
        .init_resource::<crate::frame::WorldTick>()
        .add_message::<sfx::Play>()
        .add_systems(Update, ((stand_open, swing).chain(), walk).chain());

    let player = app
        .world_mut()
        .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
        .id();
    let door = app
        .world_mut()
        .spawn((
            Door {
                kind: 5700,
                gltf: Handle::default(),
                clips: None,
                player: Some(player),
                open: false,
                trigger: Some("house_door".into()),
                along: Vec2::X,
            },
            Swing::to(true),
        ))
        .id();
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(indoors),
            Walk::to(outdoors, floor1, 120.0).onto(None),
            buildings::Layered {
                building: Some((4, 4)),
                layer: 1,
                open: false,
            },
            crowd::InTheWay::of(0, 0, floor1),
            walker(),
        ))
        .id();

    app.update();
    assert!(app.world().get::<Door>(door).unwrap().open);
    assert!(
        app.world()
            .resource::<Heights>()
            .walkable_on((5, 6), floor1)
    );
    let walk = app
        .world()
        .get::<Walk>(npc)
        .expect("indoor townsperson keeps its GoesOut walk after door opens");
    assert_eq!(walk.target(), outdoors);
    assert!(
        walk.course
            .as_ref()
            .is_some_and(|planned| !planned.fallback && !planned.is_unreachable()),
        "expected a valid exit path through the opened floor-1 door, got {:?}",
        walk.course
    );
}

#[test]
fn failed_order_search_retries_once_within_fifty_in_ai_state_2() {
    // Surround `(12, 10)` with a 3x3 closed wall so searching `(12, 10)` fails `Goal::Around`,
    // while shifting the target near its west edge `(12.05, 10.5)` by `rand() % 101 - 50` reaches
    // `(11, 10)`, whose open neighbour `(10, 10)` allows `Goal::Around` to succeed on retry.
    let mut cells = vec![
        opensacred_data::world::Cell {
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
    ];
    for dy in -1..=1 {
        for dx in -1..=1 {
            let x = usize::try_from(12 + dx).unwrap();
            let y = usize::try_from(10 + dy).unwrap();
            cells[y * SIDE + x].ground = 0x01;
        }
    }
    let mut heights = Heights::default();
    heights.add(&opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let start = iso::ground(8.5, 10.5);
    let pocket_west_edge = iso::ground(12.05, 10.5);
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(heights)
        .init_resource::<crowd::Crowd>()
        .init_resource::<hero::GameSpeed>()
        .init_resource::<crate::frame::WorldTick>()
        .add_systems(Update, walk);
    let npcs: Vec<Entity> = (0..12)
        .map(|_| {
            app.world_mut()
                .spawn((
                    Transform::from_translation(start),
                    Walk::to(pocket_west_edge, None, 120.0),
                    buildings::Layered {
                        building: None,
                        layer: 0,
                        open: false,
                    },
                    crowd::InTheWay::of(0, 0, None),
                    walker(),
                ))
                .id()
        })
        .collect();
    app.update();
    let retried = npcs.iter().any(|&npc| {
        app.world().get::<Walk>(npc).is_some_and(|w| {
            w.target() != pocket_west_edge
                && (w.target().x - pocket_west_edge.x).abs() <= 50.0
                && (w.target().z - pocket_west_edge.z).abs() <= 50.0
                && w.course
                    .as_ref()
                    .is_some_and(|planned| !planned.fallback && !planned.is_unreachable())
        })
    });
    assert!(
        retried,
        "expected ±50 retry on failed order search to reach the open rim"
    );
}

#[test]
fn order_refuses_unwalkable_start_and_stops_far_townsfolk_unless_follower_or_owned() {
    // `0x4F7710` (`0x4F7750`–`0x4F77E1`): non-follower unowned NPC on an unwalkable cell is
    // refused on a non-retryable initial order (AI state 0, `Walk::idle`), while the hero's
    // follower and owned horse are exempt. Non-follower townsfolk (`+0x1F4 & 0x408`) ordered
    // past 1,300 are stopped (`0x54E6D0(1, 0)`); hero's follower is exempt.
    const SIDE: usize = 64;
    let mut cells = vec![
        opensacred_data::world::Cell {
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
    ];
    cells[5 * SIDE + 5].ground = 0x01; // closed start cell (5, 5)
    let mut heights = Heights::default();
    heights.add(&opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let closed_pos = iso::ground(5.5, 5.5);
    let open_pos = iso::ground(10.5, 5.5);
    let near_target = iso::ground(14.5, 5.5);
    let far_target = iso::ground(50.5, 5.5); // > 1,300 units from (10.5, 5.5)

    let mut app = walking(heights);
    let hero = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            Transform::from_translation(open_pos),
        ))
        .id();
    let layer = || buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };

    let unowned_closed = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(near_target, None, 120.0).idle(),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    let follower_closed = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(near_target, None, 120.0).idle(),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::followers::Follower::of(hero),
        ))
        .id();
    let owned_horse = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(near_target, None, 120.0).idle(),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::riding::Horse { class: 1 },
        ))
        .id();
    app.world_mut()
        .insert_resource(crate::riding::Owned(Some(owned_horse)));

    let townsperson_far = app
        .world_mut()
        .spawn((
            Transform::from_translation(open_pos),
            Walk::to(far_target, None, 120.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::ai::Mind::new(open_pos, 0x8, (false, false), None, [70.0, 180.0], (200, 3)),
        ))
        .id();
    let townsperson_follower_far = app
        .world_mut()
        .spawn((
            Transform::from_translation(open_pos),
            Walk::to(far_target, None, 120.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::ai::Mind::new(
                open_pos,
                0x400,
                (false, false),
                None,
                [70.0, 180.0],
                (200, 3),
            ),
            crate::followers::Follower::of(hero),
        ))
        .id();

    app.update();
    assert!(app.world().get::<Walk>(unowned_closed).is_none());
    assert!(app.world().get::<Walk>(follower_closed).is_some());
    assert!(app.world().get::<Walk>(owned_horse).is_some());
    assert!(app.world().get::<Walk>(townsperson_far).is_none());
    assert!(app.world().get::<Walk>(townsperson_follower_far).is_some());
}

#[test]
fn horses_mounted_npcs_and_0xf0_animals_are_barred_from_stairs_and_horse_skips_floor_transition() {
    // `0x4F7E10` bars NPC horses, mounted NPCs, and `+0x1F4 & 0xF0` creatures from teleport (3)
    // and stair (5–8) cells, and `0x5FCCB0` skips floor transitions for horses.
    const SIDE: usize = 64;
    let mut cells = vec![
        opensacred_data::world::Cell {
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
    ];
    // Barrier of stair cells (nibble 5) across column 10.
    for y in 0..SIDE {
        cells[y * SIDE + 10].ground = 0x45;
    }
    let mut heights = Heights::default();
    heights.add(&opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let from = iso::ground(8.5, 10.5);
    let across = iso::ground(12.5, 10.5);
    let layer = || buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };

    let mut app = walking(heights);
    let foot_npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::to(across, None, 200.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    let horse_npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::to(across, None, 200.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::riding::Horse { class: 1 },
        ))
        .id();
    let animal_0xf0 = app
        .world_mut()
        .spawn((
            Transform::from_translation(from),
            Walk::to(across, None, 200.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::ai::Mind::new(from, 0x40, (false, false), None, [70.0, 180.0], (10, 6)),
        ))
        .id();

    for _ in 0..120 {
        app.update();
    }
    assert!(
        paths::cell_of(
            app.world()
                .get::<Transform>(foot_npc)
                .unwrap()
                .translation
                .x,
            app.world()
                .get::<Transform>(foot_npc)
                .unwrap()
                .translation
                .z,
        )
        .0 >= 12
    );
    assert!(
        paths::cell_of(
            app.world()
                .get::<Transform>(horse_npc)
                .unwrap()
                .translation
                .x,
            app.world()
                .get::<Transform>(horse_npc)
                .unwrap()
                .translation
                .z,
        )
        .0 < 10
    );
    assert!(
        paths::cell_of(
            app.world()
                .get::<Transform>(animal_0xf0)
                .unwrap()
                .translation
                .x,
            app.world()
                .get::<Transform>(animal_0xf0)
                .unwrap()
                .translation
                .z,
        )
        .0 < 10
    );

    // Horse standing on a house entrance stays on ground (`None`), while an ordinary NPC enters
    // floor 1 (`0x5FCCB0`).
    let house = Heights::house();
    let entrance = iso::ground(5.5, 6.5);
    let outside = iso::ground(5.5, 9.5);
    let mut house_app = walking(house);
    let horse_at_door = house_app
        .world_mut()
        .spawn((
            Transform::from_translation(entrance),
            Walk::to(outside, None, 120.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::riding::Horse { class: 1 },
        ))
        .id();
    let walker_at_door = house_app
        .world_mut()
        .spawn((
            Transform::from_translation(entrance),
            Walk::to(outside, None, 120.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    house_app.update();
    assert_eq!(
        house_app
            .world()
            .get::<crowd::InTheWay>(horse_at_door)
            .unwrap()
            .level,
        None
    );
    assert!(
        house_app
            .world()
            .get::<crowd::InTheWay>(walker_at_door)
            .unwrap()
            .level
            .is_some()
    );
}

#[test]
fn search_paces_non_standing_factored_clip_by_motion_factor_as_well() {
    // `0x4F75F0` -> `0x413610`: pacing applies to any clip in play past its blend (including
    // non-standing attack clips) and multiplies by the clip's `motions::Factors` entry.
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(60),
    ))
    .insert_resource(hero::GameSpeed(1.25))
    .init_resource::<crate::motions::Factors>()
    .add_systems(Update, paced);
    let mut idle_clip = AnimationClip::default();
    idle_clip.set_duration(1.0);
    let mut attack_clip = AnimationClip::default();
    attack_clip.set_duration(1.0);
    let (idle_handle, attack_handle) = {
        let mut assets = app.world_mut().resource_mut::<Assets<AnimationClip>>();
        (assets.add(idle_clip), assets.add(attack_clip))
    };
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(attack_handle.id(), 1.4);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let idle = graph.add_clip(idle_handle.clone(), 1.0, root);
    let idle_again = graph.add_clip(idle_handle, 1.0, root);
    let attack = graph.add_clip(attack_handle.clone(), 1.0, root);
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut player, attack, Duration::ZERO)
        .repeat()
        .set_speed(1.0);
    let player = app
        .world_mut()
        .spawn((player, transitions, AnimationGraphHandle(graph.clone())))
        .id();
    let clips = Clips {
        graph,
        idle,
        walk: None,
        run: None,
        fly: None,
        stance: None,
        idle_again,
        stance_again: None,
        talk: None,
        fun: [None; 4],
        attacks: vec![(attack, attack_handle, [0.5, 0.0])],
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let npc = app
        .world_mut()
        .spawn(Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(clips),
            player: Some(player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.3,
            time: 1.0,
            stilled: None,
        })
        .id();
    // Advance past `SHOT_END_BLEND` (0.2 s) so `search_paces` holds.
    for _ in 0..5 {
        app.update();
    }
    app.world_mut().entity_mut(npc).insert(SearchesWay);
    app.update();
    let speed = app
        .world()
        .get::<AnimationPlayer>(player)
        .and_then(|player| player.animation(attack))
        .map(bevy::animation::ActiveAnimation::speed)
        .unwrap_or_default();
    let expected = 1.25 * 1.3 * 1.4;
    assert!(
        (speed - expected).abs() < 1e-5,
        "expected {expected}, got {speed}"
    );
}

#[test]
fn unwalkable_start_retries_only_in_ai_states_2_and_4_and_stops_when_boxed_in() {
    // `0x4F7750`–`0x4F77E1` & `0x4F53A9`–`0x4F56F0`: on an unwalkable start cell (`0xD2`), an
    // initial order (`+0x152 == 0`) fails `0x4F7750`, and only AI states 2 and 4 retry in the
    // same frame with `+0x152 == 2` (bypassing `0x4F7750`) to step onto an open neighbour; AI
    // states 0 (`Walk::idle`), 1 (door opening), and 8 (ranged fight) are refused without
    // retrying, and a boxed-in AI-4 creature stops without stepping (`0x4F562E`).
    let mut cells = vec![
        opensacred_data::world::Cell {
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
    ];
    cells[5 * SIDE + 5].ground = 0xD2; // unwalkable low obstacle with open neighbours
    for dy in -1..=1 {
        for dx in -1..=1 {
            let x = usize::try_from(20 + dx).unwrap();
            let y = usize::try_from(20 + dy).unwrap();
            cells[y * SIDE + x].ground = 0x01;
        }
    }
    cells[20 * SIDE + 20].ground = 0xD2; // boxed in on all 8 sides
    let mut heights = Heights::default();
    heights.add(&opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let closed_pos = iso::ground(5.5, 5.5);
    let target = iso::ground(9.5, 5.5);
    let boxed_pos = iso::ground(20.5, 20.5);
    let boxed_target = iso::ground(24.5, 20.5);

    let mut app = walking(heights);
    let door = app.world_mut().spawn_empty().id();
    let layer = || buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };

    let mut melee_mind = crate::ai::Mind::new(
        closed_pos,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (670, 2),
    );
    assert!(melee_mind.send_at_hero());
    let melee = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::run(target, None, 180.0).coming_on(),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            melee_mind,
        ))
        .id();

    let behaviour_mind = crate::ai::Mind::new(
        closed_pos,
        0x1,
        (false, false),
        None,
        [70.0, 180.0],
        (200, 3),
    );
    let behaviour = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(target, None, 120.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            behaviour_mind,
        ))
        .id();

    let idle_npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(target, None, 120.0).idle(),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::ai::Mind::new(
                closed_pos,
                0x1,
                (false, false),
                None,
                [70.0, 180.0],
                (200, 3),
            ),
        ))
        .id();

    let door_opener = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(target, None, 120.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            crate::ai::Mind::new(
                closed_pos,
                0x1,
                (false, true),
                None,
                [70.0, 180.0],
                (670, 2),
            )
            .opening_door_for_test(door),
        ))
        .id();

    let mut ranged_mind = crate::ai::Mind::new(
        closed_pos,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (272, 2),
    );
    ranged_mind.thinks.ranged = true;
    assert!(ranged_mind.send_at_hero());
    let ranged = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::run(target, None, 180.0),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            ranged_mind,
        ))
        .id();

    let mut boxed_mind =
        crate::ai::Mind::new(boxed_pos, 0x1, (false, true), None, [70.0, 180.0], (670, 2));
    assert!(boxed_mind.send_at_hero());
    let boxed = app
        .world_mut()
        .spawn((
            Transform::from_translation(boxed_pos),
            Walk::run(boxed_target, None, 180.0).coming_on(),
            layer(),
            crowd::InTheWay::of(0, 0, None),
            walker(),
            boxed_mind,
        ))
        .id();

    app.update();
    assert!(
        app.world().get::<Walk>(melee).is_some_and(|w| {
            w.course
                .as_ref()
                .is_some_and(|p| !p.fallback && !p.is_unreachable())
        }),
        "melee AI-4 NPC on unwalkable cell should plan a way out via +0x152=2 retry"
    );
    assert!(
        app.world().get::<Walk>(behaviour).is_some_and(|w| {
            w.course
                .as_ref()
                .is_some_and(|p| !p.fallback && !p.is_unreachable())
        }),
        "AI-2 NPC on unwalkable cell should plan a way out via +0x152=2 retry"
    );
    assert!(
        app.world().get::<Walk>(idle_npc).is_none(),
        "AI-0 idle walk on unwalkable cell should be refused without retry"
    );
    assert!(
        app.world().get::<Walk>(door_opener).is_none(),
        "AI-1 door-opening walk on unwalkable cell should be refused without retry"
    );
    assert!(
        app.world().get::<Walk>(ranged).is_none(),
        "AI-8 ranged walk on unwalkable cell should be refused without retry"
    );
    assert!(
        app.world().get::<Walk>(boxed).is_none(),
        "boxed-in AI-4 NPC should stop without stepping (0x4F562E)"
    );
    assert_eq!(
        app.world().get::<Transform>(boxed).unwrap().translation,
        boxed_pos,
        "boxed-in NPC must not creep inside its closed cell"
    );

    // Stepping several frames carries the melee fighter cleanly off (5, 5) onto walkable ground.
    for _ in 0..25 {
        app.update();
    }
    let after = app.world().get::<Transform>(melee).unwrap().translation;
    let after_cell = paths::cell_of(after.x, after.z);
    assert_ne!(
        after_cell,
        (5, 5),
        "melee fighter should step off unwalkable (5, 5)"
    );
    assert!(
        app.world()
            .resource::<Heights>()
            .walkable_on(after_cell, None),
        "melee fighter should land on walkable ground, got {after_cell:?}"
    );
}

#[test]
fn moving_research_on_unwalkable_cell_bypasses_own_cell_gate() {
    // `0x4F7750`: moving re-searches (`+0x152 == 1` at `0x4F6426`) skip the own-cell `0x4EBCA0`
    // check, even for a non-follower unowned AI-0 walk still standing inside an unwalkable cell.
    let mut cells = vec![
        opensacred_data::world::Cell {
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
    ];
    cells[5 * SIDE + 5].ground = 0xD2;
    let mut heights = Heights::default();
    heights.add(&opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let closed_pos = iso::ground(5.5, 5.5);
    let target = iso::ground(9.5, 5.5);
    let mut app = walking(heights);
    // Advance past `OTHERS_AGAIN` (2.5 s) so `planned.due(...)` forces a moving re-search.
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(3.0);
    let planned = paths::Planned::new(
        target,
        target,
        paths::Course::Way(
            vec![((5, 5), (None, 0, false)), ((6, 5), (None, 0, false))],
            None,
        ),
        closed_pos,
    );
    let npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(closed_pos),
            Walk::to(target, None, 120.0).idle().with_course(planned),
            buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crowd::InTheWay::of(0, 0, None),
            walker(),
        ))
        .id();
    app.update();
    let walk = app
        .world()
        .get::<Walk>(npc)
        .expect("moving re-search (+0x152 == 1) must not refuse an unwalkable start cell");
    assert!(
        walk.course
            .as_ref()
            .is_some_and(|p| !p.fallback && !p.is_unreachable()),
        "expected a valid re-searched course, got {:?}",
        walk.course
    );
}
