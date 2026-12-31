use opensacred_data::world::{Cell, Layer, LayerCell};

use super::*;

#[test]
fn a_low_nibble_of_one_or_two_or_flag_bit_three_blocks_the_way() {
    let cell = |ground, flags| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags,
        ground,
    };
    let mut cells = vec![cell(0x40, 0); SIDE * SIDE];
    // A grass cell, a building's mass, water, a cell of flag bit 3, a door of nibble 0.
    cells[1] = cell(0xD1, 0x3);
    cells[2] = cell(0x92, 0);
    cells[3] = cell(0x40, 0x8);
    cells[4] = cell(0xD0, 0x4);
    let sector = Sector {
        x: 2,
        y: 3,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let side = i32::try_from(SIDE).unwrap();
    let walkable = |column| heights.walkable((2 * side + column, 3 * side));
    assert_eq!(
        [0, 1, 2, 3, 4].map(walkable),
        [true, false, false, false, true]
    );
    // A flying object passes the water of the nibble 2 too, not the mass (#2109).
    let passes = |column| heights.passes((2 * side + column, 3 * side), None);
    assert_eq!(
        [0, 1, 2, 3, 4].map(passes),
        [true, false, true, false, true]
    );
    // Outside the loaded sectors.
    assert!(!heights.walkable((0, 0)));
}

#[test]
fn a_liquids_cell_tells_its_bed_and_its_sector_its_liquids() {
    let cell = |ground, heights| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights,
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let mut cells = vec![cell(0x40, [0; 4]); SIDE * SIDE];
    // Grass sunk to −10, the water of the first slot and of the second.
    cells[0] = cell(0x40, [-10; 4]);
    cells[1] = cell(0x92, [-10, -5, -10, -10]);
    cells[2] = cell(0xA0, [-20; 4]);
    let sector = Sector {
        x: 2,
        y: 3,
        id: 0,
        liquids: [1, 11],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let side = i32::try_from(SIDE).unwrap();
    let bed = |column| heights.liquid_bed((2 * side + column, 3 * side));
    assert_eq!(
        [0, 1, 2].map(bed),
        [
            opensacred_rules::spawning::Bed::Dry,
            opensacred_rules::spawning::Bed::Water([-10, -5, -10, -10]),
            opensacred_rules::spawning::Bed::Water([-20; 4]),
        ]
    );
    assert_eq!(heights.liquids((2, 3)), Some([1, 11]));
    assert_eq!(
        (heights.liquid_bed((0, 0)), heights.liquids((0, 0))),
        (opensacred_rules::spawning::Bed::Unloaded, None)
    );
}

/// A sector of one cell repeated, its ground byte `ground`.
fn plain(ground: u8) -> Sector {
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    }
}

#[test]
fn a_flyer_passes_a_closed_trigger_on_the_ground_outside_a_dungeon_alone() {
    let mut heights = Heights::default();
    heights.add(&plain(0x40));
    heights.occupy((5, 5), None);
    assert!(heights.flown_onto((5, 5), None, false));
    assert!(!heights.flown_onto((5, 5), None, true));
    // Its neighbour, which nothing holds, in a dungeon too.
    assert!(heights.flown_onto((5, 6), None, true));
}

#[test]
fn an_object_takes_its_cell_which_the_way_goes_round() {
    let mut heights = Heights::default();
    heights.add(&plain(0x40));
    // A chest at (5, 5) on the ground.
    heights.occupy((5, 5), None);
    assert!(heights.walkable((5, 5)), "its cell may be walked on");
    assert!(
        !heights.walkable_on((5, 5), None),
        "but no creature steps in"
    );
    assert!(heights.walkable_on((5, 6), None));
    let around: Vec<_> = heights
        .neighbours(((5, 4), (None, false)))
        .into_iter()
        .map(|(cell, _)| cell)
        .collect();
    // Not into it, nor past its corner.
    assert!(around.contains(&(6, 4)));
    assert!(!around.contains(&(5, 5)) && !around.contains(&(6, 5)));
    // The way from one side of it to the other goes round it: two steps more.
    let way = crate::paths::path(((5, 4), (None, false)), (5, 6), |place| {
        heights.neighbours(place)
    })
    .unwrap();
    assert_eq!(way.len(), 5);
    assert!(way.iter().all(|&(cell, _)| cell != (5, 5)));
}

#[test]
fn a_sector_given_by_hand_starts_on_the_walkable_cell_nearest_its_centre() {
    let cell = |ground, height| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [5 * height; 4],
        light: [255; 4],
        heights2: [height; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    // Rock (nibble 1) but for two cells of grass, (40, 30) at height 8 and (10, 10).
    let mut cells = vec![cell(0xD1, 0); SIDE * SIDE];
    cells[30 * SIDE + 40] = cell(0x40, 8);
    cells[10 * SIDE + 10] = cell(0x40, 0);
    let mut sector = Sector {
        x: 2,
        y: 3,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    // At the height a creature stands at there, its second heights' (`+0x18`).
    assert_eq!(
        start(&sector),
        iso::ground(2.0 * 64.0 + 40.5, 3.0 * 64.0 + 30.5) + Vec3::Y * second_height(8)
    );
    // No walkable cell: the sector's centre.
    for cell in &mut sector.cells {
        cell.ground = 0xD1;
    }
    assert_eq!(start(&sector), center(&sector));
}

#[test]
fn a_wandering_system_stops_at_an_entrance_and_an_exit_and_passes_open_ground() {
    let heights = Heights::house();
    // The door (the nibble 9) and the cells before it (10) stop it, the open ground does not.
    assert!(heights.stops_flight((5, 6)) && heights.stops_flight((4, 7)));
    assert!(!heights.stops_flight((1, 1)) && heights.passes((1, 1), None));
    // The house's mass does not stop it by its kind, nor lets it pass.
    assert!(!heights.stops_flight((5, 5)) && !heights.passes((5, 5), None));
    assert!(!heights.stops_flight((-1, 0)));
}

#[test]
fn a_flight_passes_water_but_a_chest_and_a_bolt_ends_at_a_teleport_a_stair_and_a_doorway() {
    // Grass, water (the nibble 2, which an arrow flies over), a teleport (3), a stair (6), an exit
    // (10), rock (1), and grass that a chest's closed trigger holds.
    let mut heights = Heights::row(&[0x40, 0x42, 0x43, 0x46, 0x4A, 0x41, 0x40]);
    heights.occupy((6, 0), None);
    let cells =
        |test: &dyn Fn((i32, i32)) -> bool| (0..7).map(|x| test((x, 0))).collect::<Vec<_>>();
    // `0x636D20`: a cell that may be walked on and no closed trigger holds, else water.
    assert_eq!(
        cells(&|cell| heights.passes(cell, None)),
        [true, true, true, true, true, false, false]
    );
    // `0x636D70` besides: the teleport, the stair and the exit stop a bolt.
    assert_eq!(
        cells(&|cell| heights.flies_through(cell, None)),
        [true, true, false, false, false, false, false]
    );
}

#[test]
fn an_entrance_takes_the_hero_in_and_an_exit_out() {
    let heights = Heights::house();
    let house = Some((0, 0, 1));
    assert!(!heights.walkable((5, 5)) && heights.walkable_on((5, 5), house));
    assert!(!heights.walkable_on((5, 4), house));
    assert!(heights.walkable((5, 6)) && heights.walkable_on((5, 6), house));
    // Onto the door from outside, in; onto the cells in front of it from inside, out.
    assert_eq!(heights.transition((5, 6), None), house);
    assert_eq!(heights.transition((5, 7), house), None);
    assert_eq!(
        heights.neighbours(((5, 6), (None, false))),
        vec![((5, 6), (house, false))]
    );
    assert_eq!(
        heights.neighbours(((5, 7), (house, false))),
        vec![((5, 7), (None, false))]
    );
    // Nowhere else: an exit on the ground, the entrance inside, a cell walkable at both
    // levels.
    assert_eq!(heights.transition((5, 7), None), None);
    assert_eq!(heights.transition((5, 6), house), house);
    assert_eq!(heights.transition((7, 5), None), None);
    assert_eq!(heights.transition((7, 5), house), house);
    for place in [
        ((5, 7), None),
        ((5, 6), house),
        ((7, 5), None),
        ((7, 5), house),
    ] {
        assert!(
            heights
                .neighbours((place.0, (place.1, false)))
                .iter()
                .all(|&(_, (level, _))| level == place.1),
            "{place:?}"
        );
    }
    // The way in and the way out pass the door and the cells in front of it.
    let neighbours = |place| heights.neighbours(place);
    let way = crate::paths::path(((5, 9), (None, false)), (5, 5), neighbours).unwrap();
    assert_eq!(way.last(), Some(&((5, 5), (house, false))));
    let through = way.windows(2).find(|w| w[0].1 != w[1].1).unwrap();
    assert_eq!(through, [((5, 6), (None, false)), ((5, 6), (house, false))]);
    let way = crate::paths::path(((5, 5), (house, false)), (5, 9), neighbours).unwrap();
    assert_eq!(way.last(), Some(&((5, 9), (None, false))));
    let through = way.windows(2).find(|w| w[0].1 != w[1].1).unwrap();
    assert_eq!(through[1].1, (None, false));
    assert_eq!(through[0].0.1, 7);
    // A hero on the mass is inside.
    assert_eq!(heights.level_of((5, 5)), house);
    // A walker on it goes onto its floor 1, its cells the building's; at a cell that the
    // floor's grid covers but no building owns, it stays on the ground (#3847).
    assert_eq!(heights.lifted_onto((5, 5)), house);
    assert_eq!(heights.level_of((7, 5)), house);
    assert_eq!(heights.lifted_onto((7, 5)), None);
}

#[test]
fn the_stairs_take_the_hero_between_a_buildings_floors() {
    let cell = |ground, flags, offsets| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets,
        flags,
        ground,
    };
    // A house of cells 4..=6 on rows 4..=6, its cells pointing to its anchor (4, 4), its door
    // an entrance at (5, 6).
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    for x in 4..=6_i8 {
        for y in 4..=6_i8 {
            let at = usize::try_from(y).unwrap() * SIDE + usize::try_from(x).unwrap();
            cells[at] = cell(0xD1, 0x1, [4 - x, 4 - y]);
        }
    }
    cells[6 * SIDE + 5] = cell(0xD9, 0x5, [-1, -2]);
    let free = LayerCell {
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0xD0,
    };
    let stair = |ground, offsets| LayerCell {
        ground,
        offsets,
        ..free
    };
    // Floor 1 over the house, a stair up at (6, 5) to (5, 4) of floor 2; floor 2 a cell up
    // and left, 3..=6, a stair down at (5, 4) back to (6, 5), another down two floors at
    // (3, 3).
    let grid = |x0: u32, stairs: &[((u32, u32), LayerCell)]| Layer {
        x: x0,
        y: x0,
        width: 4,
        height: 4,
        cells: (0..4)
            .flat_map(|y| (0..4).map(move |x| (x0 + x, x0 + y)))
            .map(|at| {
                stairs
                    .iter()
                    .find(|(s, _)| *s == at)
                    .map_or(free, |&(_, c)| c)
            })
            .collect(),
    };
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![
            grid(4, &[((6, 5), stair(0xD5, [-1, -1]))]),
            grid(
                3,
                &[((5, 4), stair(0xD6, [1, 1])), ((3, 3), stair(0xD8, [0, 0]))],
            ),
        ],
        buildings: vec![opensacred_data::world::Building {
            cell: u16::try_from(4 * SIDE + 4).unwrap(),
            floors: vec![1, 2],
            heights: vec![0, 112],
            open: false,
        }],
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let (first, second) = (Some((0, 0, 1)), Some((0, 0, 2)));
    // In at the door onto floor 1; the floors of the building at (4, 4).
    assert_eq!(heights.transition((5, 6), None), first);
    assert_eq!(heights.level_of((5, 5)), first);
    // A walker on the building's mass goes onto its floor 1 (#3847).
    assert_eq!(heights.lifted_onto((5, 5)), first);
    // A line from a floor tests a cell of the building on that floor of it, a cell of no
    // building on the ground, and closes where the building has no such floor; from the
    // ground, the ground (#3852).
    assert_eq!(heights.line_level((5, 5), 1), Some(first));
    assert_eq!(heights.line_level((5, 5), 2), Some(second));
    assert_eq!(heights.line_level((5, 5), 3), None);
    assert_eq!(heights.line_level((0, 0), 1), Some(None));
    assert_eq!(heights.line_level((5, 5), 0), Some(None));
    assert_eq!(heights.floor(second), Some(((4, 4), 2)));
    // Floor 2 112 units of the models' height up, 192 pixels on the original's screen; the
    // ground and floor 1 at the ground's.
    let raised = iso::height(192.32) - heights.lift(second);
    assert!(raised.abs() < 0.1, "{raised}");
    assert_eq!(heights.lift(first), 0.0);
    assert_eq!(heights.lift(None), 0.0);
    assert_eq!(heights.floor_level((4, 4), 2), second);
    assert_eq!(heights.floor_level((4, 4), 3), None);
    // Up the stair to (5, 4) of floor 2, down again to (6, 5); two floors down, the ground.
    assert_eq!(heights.climb((6, 5), first), Some(((5, 4), second)));
    assert_eq!(heights.climb((5, 4), second), Some(((6, 5), first)));
    assert_eq!(heights.climb((3, 3), second), Some(((3, 3), None)));
    assert_eq!(heights.climb((5, 5), first), None);
    // A step onto a stair from off the stairs climbs; from a stair, or standing on one, not.
    assert!(
        heights
            .neighbours(((6, 4), (first, false)))
            .contains(&((6, 5), (first, true)))
    );
    assert_eq!(
        heights.neighbours(((6, 5), (first, true))),
        vec![((5, 4), (second, false))]
    );
    assert!(
        heights
            .neighbours(((5, 4), (second, false)))
            .iter()
            .all(|&(_, footing)| footing == (second, false))
    );
    // The way from floor 1 to a cell of floor 2 alone goes up the stair.
    let way = crate::paths::path(((4, 5), (first, false)), (3, 4), |place| {
        heights.neighbours(place)
    })
    .unwrap();
    assert_eq!(way.last(), Some(&((3, 4), (second, false))));
    let up = way.windows(2).find(|w| w[0].1.0 != w[1].1.0).unwrap();
    assert_eq!(up, [((6, 5), (first, true)), ((5, 4), (second, false))]);
    // `building_on_floor` scans overlapping floor grids (used by door perimeter helpers), while
    // `on_floor` keeps non-building ground cells on the ground (`0x6354D0`).
    assert_eq!(heights.building_on_floor((3, 3), 2), Some((4, 4)));
    assert_eq!(heights.building_on_floor((3, 3), 1), None);
    assert_eq!(heights.on_floor((3, 3), 2), None);
}

/// A house of two floors for the search over floor numbers: on the ground of sector (0, 0)
/// its mass of cells 4..=6 on rows 4..=6, anchored at (4, 4), its door an entrance at (5, 6)
/// and the cells in front of it on row 7 exits; floor 1 over cells 4..=7 on rows 4..=7, its
/// back row a wall, the door, the exits in front of it, and a stair up at (6, 5) to (5, 4) of
/// floor 2, over cells 3..=6 on rows 3..=6.
pub(crate) fn two_floors() -> Heights {
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    for x in 4..=6_i8 {
        let column = usize::try_from(x).unwrap();
        for y in 4..=6_i8 {
            let at = usize::try_from(y).unwrap() * SIDE + column;
            cells[at] = cell(0xD1, 0x1, [4 - x, 4 - y]);
        }
        cells[7 * SIDE + column] = cell(0x4A, 0x1, [4 - x, -3]);
    }
    cells[6 * SIDE + 5] = cell(0xD9, 0x5, [-1, -2]);
    let layer_cell = |ground, offsets| LayerCell {
        heights2: [0; 4],
        offsets,
        flags: 0,
        ground,
    };
    let grid = |x0: u32, kinds: &dyn Fn(u32, u32) -> LayerCell| Layer {
        x: x0,
        y: x0,
        width: 4,
        height: 4,
        cells: (0..4)
            .flat_map(|y| (0..4).map(move |x| (x0 + x, x0 + y)))
            .map(|(x, y)| kinds(x, y))
            .collect(),
    };
    let first = |x, y| match (x, y) {
        (4..=6, 4) => layer_cell(0xD1, [0, 0]),
        (5, 6) => layer_cell(0xD9, [0, 0]),
        (4..=6, 7) => layer_cell(0xDA, [0, 0]),
        (6, 5) => layer_cell(0xD5, [-1, -1]),
        _ => layer_cell(0xD0, [0, 0]),
    };
    let second = |x, y| match (x, y) {
        (5, 4) => layer_cell(0xD6, [1, 1]),
        _ => layer_cell(0xD0, [0, 0]),
    };
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![grid(4, &first), grid(3, &second)],
        buildings: vec![opensacred_data::world::Building {
            cell: u16::try_from(4 * SIDE + 4).unwrap(),
            floors: vec![1, 2],
            heights: vec![0, 112],
            open: false,
        }],
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    heights
}

#[test]
fn the_search_over_floor_numbers_changes_floor_only_toward_the_targets() {
    let heights = two_floors();
    let (first, second) = (Some((0, 0, 1)), Some((0, 0, 2)));
    let walkable = |cell, level| heights.walkable_on(cell, level);
    let next = |place, floors| heights.floored_neighbours(place, floors, walkable);
    // The changes of floor: in at the door, out at the cells in front of it, up the stair.
    assert_eq!(heights.floor_change((5, 6), 0), Some(((5, 6), first)));
    assert_eq!(heights.floor_change((5, 7), 1), Some(((5, 7), None)));
    assert_eq!(heights.floor_change((6, 5), 1), Some(((5, 4), second)));
    assert_eq!(heights.floor_change((5, 7), 0), None);
    assert_eq!(heights.floor_change((5, 5), 1), None);
    // On one floor the door is a cell of the ground like the others, beyond which the mass
    // stops the way: the house is not crossed on the ground.
    let outside = ((5, 7), (None, 0, false));
    assert!(next(outside, (0, 0)).contains(&((5, 6), (None, 0, false))));
    let around = |place| next(place, (0, 0));
    assert_eq!(
        crate::paths::path(((5, 9), (None, 0, false)), (5, 5), around),
        None
    );
    // From the ground to floor 1 the door is taken, onto floor 1 at the door.
    assert!(next(outside, (0, 1)).contains(&((5, 6), (None, 0, true))));
    assert_eq!(
        next(((5, 6), (None, 0, true)), (0, 1)),
        vec![((5, 6), (first, 1, false))]
    );
    let way = crate::paths::path_onto(
        ((5, 9), (None, 0, false)),
        (5, 5),
        |(_, floor, _)| floor == 1,
        |place| next(place, (0, 1)),
    )
    .unwrap();
    assert_eq!(way.last(), Some(&((5, 5), (first, 1, false))));
    // From floor 1 down to the ground, out at the cells in front of the door; the door, which
    // leads away from the target's floor, is closed.
    let inside = ((5, 6), (first, 1, false));
    assert!(next(inside, (1, 0)).contains(&((5, 7), (first, 1, true))));
    assert_eq!(
        next(((5, 7), (first, 1, true)), (1, 0)),
        vec![((5, 7), (None, 0, false))]
    );
    // From the ground to floor 2: the stair up taken from floor 1, the exits, which lead back
    // onto the walker's own floor, closed.
    let hall = ((5, 5), (first, 1, false));
    assert!(next(hall, (0, 2)).contains(&((6, 5), (first, 1, true))));
    assert!(
        next(inside, (0, 2))
            .iter()
            .all(|&(cell, (_, _, change))| cell.1 != 7 || change),
        "{:?}",
        next(inside, (0, 2))
    );
    assert!(!next(inside, (0, 2)).iter().any(|&(cell, _)| cell.1 == 7));
    // On floor 1 alone the exits and the stair are cells like the others.
    assert!(next(inside, (1, 1)).contains(&((5, 7), (first, 1, false))));
    assert!(next(hall, (1, 1)).contains(&((6, 5), (first, 1, false))));
    // At the floor number 1 a cell off any floor's grid is the ground's.
    assert_eq!(heights.on_floor((9, 9), 1), None);
}

/// A cell of a sector of the tests.
fn cell(ground: u8, flags: u8, offsets: [i8; 2]) -> Cell {
    Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets,
        flags,
        ground,
    }
}

/// A house of cells 4..=10 on rows 4..=10, its cells pointing to its anchor (4, 4), its door an
/// entrance at (7, 10) where `door`.
fn house(door: bool) -> Sector {
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    for x in 4..=10_i8 {
        for y in 4..=10_i8 {
            let at = usize::try_from(y).unwrap() * SIDE + usize::try_from(x).unwrap();
            cells[at] = cell(0xD1, 0x1, [4 - x, 4 - y]);
        }
    }
    if door {
        cells[10 * SIDE + 7] = cell(0xD9, 0x5, [-3, -6]);
    }
    // Floor 1 over the whole mass and the row in front of it: its rooms (6..=8) within
    // walls (rows and columns 5 and 9) opened at (7, 9) onto the door, which walls flank,
    // and the exits in front of the door; about the walls, the empty cells of the grid,
    // all zeros, walkable but reached from no room (#458).
    let inside = |x: u32, y: u32| LayerCell {
        heights2: [0; 4],
        offsets: [0; 2],
        flags: if (x, y) == (7, 10) { 4 } else { 0 },
        ground: match (x, y) {
            (7, 10) => 0xD9,
            (6..=8, 11) => 0xDA,
            (7, 9) | (6..=8, 6..=8) => 0xD0,
            (6 | 8, 10) | (5 | 9, 5..=9) | (5..=9, 5 | 9) => 0xD1,
            _ => 0,
        },
    };
    Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![Layer {
            x: 4,
            y: 4,
            width: 7,
            height: 8,
            cells: (4..=11)
                .flat_map(|y| (4..=10).map(move |x| inside(x, y)))
                .collect(),
        }],
        buildings: vec![opensacred_data::world::Building {
            cell: u16::try_from(4 * SIDE + 4).unwrap(),
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    }
}

#[test]
fn a_cell_tells_its_ground_its_floors_and_its_pocket() {
    let mut heights = Heights::default();
    heights.add(&house(true));
    let first = (0, 0, 1);
    // The door: an entrance of the house on the ground, an entrance on floor 1 too, in its
    // room.
    let door = heights.about((7, 10)).unwrap();
    assert_eq!((door.ground, door.flags), (0xD9, 0x5));
    assert!(door.walkable && door.entrance && !door.closed);
    assert_eq!(door.building, Some((4, 4)));
    assert_eq!(door.inside.len(), 1);
    let inside = &door.inside[0];
    assert_eq!(inside.level, first);
    assert_eq!(inside.floor, Some(((4, 4), 1)));
    assert!(inside.walkable && inside.room && !inside.exit);
    // A room's cell: the mass on the ground; a wall's, walkable on no level; an empty cell
    // behind the walls, walkable on floor 1 but in no room.
    let room = heights.about((7, 7)).unwrap();
    assert!(!room.walkable && room.inside[0].walkable && room.inside[0].room);
    let wall = heights.about((5, 7)).unwrap();
    assert!(!wall.walkable && !wall.inside[0].walkable);
    let behind = heights.about((4, 6)).unwrap();
    assert!(behind.inside[0].walkable && !behind.inside[0].room);
    // The exits in front of the door; a cell off the house, which no layer holds.
    assert!(heights.about((7, 11)).unwrap().inside[0].exit);
    assert!(heights.about((1, 1)).unwrap().inside.is_empty());
    // A closed trigger's cell; outside the loaded sectors.
    heights.occupy((1, 1), None);
    assert!(heights.about((1, 1)).unwrap().closed);
    assert_eq!(heights.about((64, 0)), None);
    // A cell of the mass on the ground is a pocket of one place; the empty strip behind the
    // walls of floor 1 leads out by the exits in front of the door; the ground walks on.
    assert_eq!(heights.pocket((7, 7), None), Some(1));
    assert_eq!(heights.pocket((4, 6), Some(first)), None);
    assert_eq!(heights.pocket((1, 2), None), None);
}

#[test]
fn a_command_lands_the_hero_on_the_ground_or_in_a_room_else_on_the_ground_nearest() {
    let mut heights = Heights::default();
    heights.add(&house(true));
    let first = Some((0, 0, 1));
    // On the ground where it may be walked on, the door's cell among them.
    assert_eq!(heights.landing((1, 1)), Some(Landing::On(None)));
    assert_eq!(heights.landing((7, 10)), Some(Landing::On(None)));
    // In the rooms, reached from the door.
    assert_eq!(heights.landing((7, 7)), Some(Landing::On(first)));
    assert_eq!(heights.landing((7, 9)), Some(Landing::On(first)));
    // The empty cells behind the walls, which floor 1's grid holds walkable, as the client
    // would put a hero that starts there: on the ground nearest them instead.
    assert_eq!(heights.level_of((4, 6)), first);
    assert_eq!(heights.landing((4, 6)), Some(Landing::Near((3, 6))));
    assert_eq!(heights.landing((9, 10)), Some(Landing::Near((9, 11))));
    // A wall's cell, which no floor holds walkable.
    assert_eq!(heights.landing((5, 7)), Some(Landing::Near((3, 7))));
    // A closed door bars no room; a closed trigger's cell of the ground is not stood on.
    heights.occupy((7, 10), None);
    heights.occupy((7, 10), first);
    heights.occupy((3, 6), None);
    assert_eq!(heights.landing((7, 7)), Some(Landing::On(first)));
    assert_eq!(heights.landing((4, 6)), Some(Landing::Near((3, 5))));
    // A house without an entrance has no room to land in.
    let mut heights = Heights::default();
    heights.add(&house(false));
    assert_eq!(heights.level_of((7, 7)), first);
    assert_eq!(heights.landing((7, 7)), Some(Landing::Near((7, 3))));
    // Nor does a pocket of the ground within a wall, cells 21..=23 on rows 21..=23: the
    // hero lands on the ground beyond it, out of which it walks.
    let mut sector = house(true);
    for x in 20..=24 {
        for y in 20..=24 {
            if [x, y].iter().any(|&v| v == 20 || v == 24) {
                sector.cells[y * SIDE + x] = cell(0x42, 0, [0, 0]);
            }
        }
    }
    let mut heights = Heights::default();
    heights.add(&sector);
    assert!(heights.walkable((22, 22)));
    assert_eq!(heights.landing((22, 22)), Some(Landing::Near((22, 19))));
    assert_eq!(heights.landing((21, 21)), Some(Landing::Near((21, 19))));
    assert_eq!(heights.landing((25, 22)), Some(Landing::On(None)));
    // Nothing to stand on within reach.
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell(0x92, 0, [0, 0]); SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    assert_eq!(heights.landing((5, 5)), None);
}

#[test]
fn the_mesh_maps_the_cells_to_the_flat_screen_of_their_sector() {
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    let sector = Sector {
        x: 3,
        y: 5,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mesh = mesh(&sector);
    let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
        mesh.attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        panic!("no texture coordinates");
    };
    // Cell (row 2, column 5): its corners left, top, right, bottom, whatever the sector.
    let first = 4 * (2 * SIDE + 5);
    let top = [48.0 * 3.0, 24.0 * 7.0];
    assert_eq!(uvs[first + 1], top);
    assert_eq!(uvs[first], [top[0] - 48.0, top[1] + 24.0]);
    assert_eq!(uvs[first + 2], [top[0] + 48.0, top[1] + 24.0]);
    assert_eq!(uvs[first + 3], [top[0], top[1] + 48.0]);
}

#[test]
fn heights_interpolate_between_the_corners_of_a_cell() {
    let cell = |heights| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights,
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    let mut cells = vec![cell([0; 4]); SIDE * SIDE];
    // Left, top, right, bottom of cell (row 0, column 1).
    cells[1] = cell([20, 0, 10, 30]);
    let sector = Sector {
        x: 2,
        y: 3,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let corner = |cx: f32, cy: f32| {
        let p = iso::ground(2.0 * SIDE as f32 + cx, 3.0 * SIDE as f32 + cy);
        heights.at(p.x, p.z).unwrap()
    };
    assert!((corner(1.0, 0.0) - 0.0).abs() < 1e-4);
    assert!((corner(1.999, 0.0) - iso::height(10.0)).abs() < 0.05);
    assert!((corner(1.5, 0.5) - iso::height(15.0)).abs() < 1e-3);
    assert!(heights.at(-1.0, 0.0).is_none());
}

#[test]
fn a_creature_stands_on_the_second_heights_on_the_triangles_of_its_cell() {
    let cell = |heights2| Cell {
        tile: 0,
        overlays: Vec::new(),
        // A pond's bed, which the creatures do not stand on.
        heights: [-10; 4],
        light: [255; 4],
        heights2,
        offsets: [0; 2],
        flags: 0,
        ground: 0x90,
    };
    let mut cells = vec![cell([0; 4]); SIDE * SIDE];
    // Left, top, right, bottom of cell (row 0, column 1): its centre at their mean, 3.
    cells[1] = cell([4, 0, 8, 0]);
    // A grid of one cell over it, 10 steps up, floor 1 of a building raised 28 units.
    let sector = Sector {
        x: 2,
        y: 3,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![Layer {
            x: 2 * 64 + 1,
            y: 3 * 64,
            width: 1,
            height: 1,
            cells: vec![LayerCell {
                heights2: [10; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0xD0,
            }],
        }],
        buildings: vec![opensacred_data::world::Building {
            cell: 1,
            floors: vec![1],
            heights: vec![28],
            open: false,
        }],
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let at = |cx: f32, cy: f32, level| {
        let p = iso::ground(2.0 * SIDE as f32 + cx, 3.0 * SIDE as f32 + cy);
        heights.standing(p.x, p.z, level).unwrap()
    };
    let steps = |value: f32| value * second_height(1);
    let close = |a: f32, b: f32| (a - b).abs() < 0.05;
    // The corners and the centre.
    assert!(close(at(1.0, 0.0, None), 0.0));
    assert!(close(at(1.5, 0.5, None), steps(3.0)));
    assert!(close(at(1.999, 0.001, None), steps(8.0)));
    assert!(close(at(1.001, 0.999, None), steps(4.0)));
    // One point in each triangle, off its medians, where a bilinear surface differs: right
    // and bottom, right and top, left and top, left and bottom.
    assert!(close(at(1.75, 0.375, None), steps(4.5)));
    assert!(close(at(1.625, 0.125, None), steps(4.75)));
    assert!(close(at(1.125, 0.375, None), steps(1.75)));
    assert!(close(at(1.375, 0.875, None), steps(2.75)));
    // A unit of the second heights is 2.5 units of the models' height.
    assert!(close(
        second_height(4),
        iso::height(10.0 * iso::PIXELS_PER_MODEL_HEIGHT)
    ));
    // On the layer: its cell's heights and the floor's over them; beside its grid, the
    // ground's cell's heights and the floor's.
    let floor = Some((2, 3, 1));
    let lift = iso::height(28.0 * iso::PIXELS_PER_MODEL_HEIGHT);
    assert!(close(heights.lift(floor), lift));
    assert!(close(at(1.5, 0.5, floor), steps(10.0) + lift));
    assert!(close(at(2.5, 0.5, floor), lift));
    // Outside the loaded sectors.
    assert!(heights.standing(-1.0, 0.0, None).is_none());
}

#[test]
fn the_pumps_material_drained_is_no_liquid_and_steps_as_on_a_bridge() {
    let cell = |ground| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [-10; 4],
        light: [255; 4],
        heights2: [-10; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let mut cells = vec![cell(0x40); SIDE * SIDE];
    // Water A of the material 0, water B of the material 13.
    cells[1] = cell(0x90);
    cells[2] = cell(0xA0);
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0, liquids::DRAINED],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let step = |heights: &Heights, column: f32| {
        let p = iso::ground(column + 0.5, 0.5);
        heights.step_nature(p.x, p.z).unwrap()
    };
    assert_eq!(heights.liquid_material((2, 0)), Some(liquids::DRAINED));
    assert!(matches!(
        heights.liquid_bed((2, 0)),
        opensacred_rules::spawning::Bed::Water(_)
    ));
    assert_eq!(step(&heights, 2.0), 10);
    heights.drain(true);
    assert_eq!(heights.liquid_material((2, 0)), None);
    assert_eq!(
        heights.liquid_bed((2, 0)),
        opensacred_rules::spawning::Bed::Dry
    );
    assert_eq!(step(&heights, 2.0), BRIDGE);
    // The other material stays a liquid.
    assert_eq!(heights.liquid_material((1, 0)), Some(0));
    assert_eq!(step(&heights, 1.0), 9);
    heights.drain(false);
    assert_eq!(heights.liquid_material((2, 0)), Some(liquids::DRAINED));
}

#[test]
fn a_step_on_a_bridge_over_a_liquid_sounds_as_on_a_bridge() {
    let cell = |ground, heights, heights2| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights,
        light: [255; 4],
        heights2,
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let bed = [-10; 4];
    let mut cells = vec![cell(0x40, [0; 4], [0; 4]); SIDE * SIDE];
    // Water under a deck; under one at the left corner alone; under its own heights; water
    // a little below the surface; water B under a deck; grass raised.
    cells[1] = cell(0x90, bed, [3, 3, 6, 6]);
    cells[2] = cell(0x90, bed, [5, 0, 0, 0]);
    cells[3] = cell(0x90, [5; 4], [5; 4]);
    cells[4] = cell(0x90, bed, [0, -1, -1, 0]);
    cells[5] = cell(0xA0, bed, [0, 0, 0, 2]);
    cells[6] = cell(0x40, [10; 4], [2; 4]);
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mut heights = Heights::default();
    heights.add(&sector);
    let nature = |column: f32| {
        let p = iso::ground(column + 0.5, 0.5);
        heights.step_nature(p.x, p.z).unwrap()
    };
    assert_eq!(
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(nature),
        [BRIDGE, 9, 9, 9, BRIDGE, 4]
    );
}

#[test]
fn a_stack_composes_from_the_pool_as_a_test_of_every_pixel_does() {
    let sheet = |width: usize, height: usize, seed: usize| texture::Rgba {
        width,
        height,
        pixels: (0..4 * width * height)
            .map(|i| u8::try_from((i * 7 + seed * 13) % 251).unwrap())
            .collect(),
    };
    // The second sheet narrower than its diamonds' boxes reach.
    let sheets = HashMap::from([
        (0, Arc::new(sheet(256, 256, 1))),
        (1, Arc::new(sheet(150, 100, 2))),
    ]);
    // A ground tile, an overlay through another tile's mask, and one through its own alpha
    // partly beyond its sheet; another stack before it, so that it begins past the start.
    let layers: Layers = vec![(3, None), (6, Some(DIAMONDS + 2)), (DIAMONDS + 5, None)];
    let other: Layers = vec![(DIAMONDS + 17, None)];
    // The pool's layers of the two sheets, as the pool pads them.
    let layer_of = |sheet: u32| [700_u16, 1023][sheet as usize];
    let pool: HashMap<u16, Arc<texture::Rgba>> = sheets
        .iter()
        .map(|(&sheet, texels)| {
            let mut pool = crate::sheet_pool::SheetPool::new(&mut Assets::default());
            pool.take(sheet, texels).unwrap();
            let padded = pool_texels(&pool, sheet);
            (layer_of(sheet), padded)
        })
        .collect();
    let (words, starts) = encode(&[other, layers.clone()], layer_of);
    assert_eq!(starts, [0, 2]);

    // `ground.wesl`'s `composed`, word by word.
    let diamond = |k: u32| {
        let (row, column) = (k / 2, k % 2);
        (104 * column + 52 * (row % 2) + 2, 25 * row)
    };
    let tile_texel = |tile: u32, x: u32, y: u32| {
        let layer = u16::try_from(tile & 1023).unwrap();
        let (ox, oy) = diamond((tile >> 10) & 31);
        let texels = &pool[&layer];
        let at = 4 * ((oy + y) as usize * crate::sheet_pool::SHEET + (ox + x) as usize);
        [0, 1, 2, 3].map(|k| u32::from(texels.pixels[at + k]))
    };
    let composed = |at: usize, x: u32, y: u32| {
        let mut out = [0_u32; 3];
        for &layer in &words[at + 1..=at + words[at] as usize] {
            let colour = tile_texel(layer, x, y);
            let alpha = if layer & (1 << 30) != 0 {
                tile_texel(layer >> 15, x, y)[3]
            } else {
                colour[3]
            };
            for k in 0..3 {
                out[k] = match alpha {
                    255 => colour[k],
                    0 => out[k],
                    a => (colour[k] * a + out[k] * (255 - a)) / 255,
                };
            }
        }
        out
    };

    // Each pixel of the diamond, its layers laid over one by one from the sheets themselves.
    let pixel = |tile: u32, x: usize, y: usize| {
        let sheet = &sheets[&(tile / DIAMONDS)];
        let (ox, oy) = diamond_origin(tile % DIAMONDS);
        let (sx, sy) = (ox + x, oy + y);
        if sx >= sheet.width || sy >= sheet.height {
            return [0; 4];
        }
        let at = 4 * (sy * sheet.width + sx);
        [0, 1, 2, 3].map(|k| sheet.pixels[at + k])
    };
    for y in 0..48 {
        for x in (0..96).filter(|&x| inside(x, y)) {
            let mut expected = [0_u16; 3];
            for &(art, mask) in &layers {
                let colour = pixel(art, x, y);
                let a = u16::from(mask.map_or(colour[3], |mask| pixel(mask, x, y)[3]));
                for k in 0..3 {
                    expected[k] = (u16::from(colour[k]) * a + expected[k] * (255 - a)) / 255;
                }
            }
            let got = composed(2, u32::try_from(x).unwrap(), u32::try_from(y).unwrap());
            assert_eq!(got, expected.map(u32::from), "the pixel {x}, {y}");
        }
    }
}

/// The texels that `pool` writes for `sheet`.
fn pool_texels(pool: &crate::sheet_pool::SheetPool, sheet: u32) -> Arc<texture::Rgba> {
    let layer = pool.layer(sheet).unwrap();
    pool.pending_of(layer).unwrap()
}

#[test]
fn a_tile_sheet_decodes_once_for_the_sectors_built_together() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let decoded = Decoded::default();
    let decodes = AtomicUsize::new(0);
    let sheets = parallel::map((0..64).collect(), Spread::Wide, |_: usize| {
        decoded
            .get(7, || {
                decodes.fetch_add(1, Ordering::SeqCst);
                Ok(texture::Rgba {
                    width: 1,
                    height: 1,
                    pixels: vec![1, 2, 3, 4],
                })
            })
            .unwrap()
    });
    assert_eq!(decodes.load(Ordering::SeqCst), 1);
    assert!(sheets.iter().all(|sheet| Arc::ptr_eq(sheet, &sheets[0])));
    // A sheet that does not decode fails every build that asks for it, decoded no more.
    let error = decoded
        .get(8, || Err(anyhow::anyhow!("broken")))
        .unwrap_err();
    assert_eq!(error.to_string(), "broken");
    let again = decoded
        .get(8, || panic!("decoded twice"))
        .unwrap_err()
        .to_string();
    assert!(again.contains("tile sheet 8"), "{again}");
}

#[test]
fn an_arrow_keeps_a_buildings_floor_over_its_cells_and_takes_it_from_the_ground_over_its_mass() {
    let heights = Heights::built_house();
    let floor = Some((0, 0, 1));
    // On the floor 1: kept over the building's cells, the door and the exits among them; the
    // ground off them.
    for cell in [(5, 5), (5, 6), (5, 7)] {
        assert_eq!(heights.flown_level(cell, floor), floor);
    }
    assert_eq!(heights.flown_level((5, 8), floor), None);
    // On the ground: kept over the exits and the door; the floor 1 over the mass where it may
    // be walked, but at the back wall, where it may not.
    for cell in [(5, 8), (5, 7), (5, 6), (5, 4)] {
        assert_eq!(heights.flown_level(cell, None), None);
    }
    assert_eq!(heights.flown_level((5, 5), None), floor);
}

#[test]
fn a_first_step_after_a_placement_is_refused_onto_a_wall_a_teleport_or_a_stair() {
    // docs/re/movement.md, "The first step after a placement" (`0x593DC9`): the low nibbles 1,
    // 3 and 5 to 8.
    let heights = Heights::row(&[
        0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A,
    ]);
    let refused: Vec<bool> = (0..11)
        .map(|x| heights.refuses_placed((x, 0), None))
        .collect();
    assert_eq!(
        refused,
        [
            false, true, false, true, false, true, true, true, true, false, false
        ]
    );
    // On a building's inside layer by its own cells: its back wall refused, its floor, its door
    // and its exits not; a cell not loaded neither.
    let heights = Heights::house();
    let house = Some((0, 0, 1));
    assert!(heights.refuses_placed((5, 4), house));
    assert!(!heights.refuses_placed((5, 5), house));
    assert!(!heights.refuses_placed((5, 6), house) && !heights.refuses_placed((5, 7), house));
    assert!(heights.refuses_placed((5, 5), None));
    assert!(!heights.refuses_placed((-1, 0), None));
}

#[test]
fn a_sector_taken_out_leaves_no_cell_layer_or_floor_of_its_own_and_its_closed_cells_closed() {
    let mut heights = Heights::built_house();
    let grass = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    heights.add(&Sector {
        x: 1,
        y: 0,
        id: 1,
        liquids: [0; 2],
        cells: vec![grass; SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let floor = Some((0, 0, 1));
    heights.occupy((5, 6), None);
    assert_eq!(
        heights.sectors().collect::<BTreeSet<_>>(),
        BTreeSet::from([(0, 0), (1, 0)])
    );
    assert!(heights.walkable_at((5, 5), floor) && heights.floor(floor).is_some());
    heights.remove((0, 0));
    assert_eq!(heights.sectors().collect::<Vec<_>>(), [(1, 0)]);
    assert!(!heights.holds((0, 0)) && !heights.holds((63, 63)));
    assert!(heights.holds((64, 0)) && heights.holds((127, 63)) && heights.walkable((64, 0)));
    assert!(!heights.walkable_at((5, 5), floor));
    assert_eq!(heights.floor(floor), None);
    assert_eq!(heights.floor_count((4, 4)), 0);
    // Its trigger closes the cell again as the sector comes back.
    assert!(heights.occupied.contains(&((5, 6), None)));
    // A sector it does not hold changes nothing.
    heights.remove((5, 5));
    assert_eq!(heights.sectors().collect::<Vec<_>>(), [(1, 0)]);
}

#[test]
fn a_mortar_impacts_level_follows_the_buildings_floors_at_its_landing_cell() {
    // docs/re/fight.md, "Across a building's levels" (`0x5FCCB0`, #5915): a floor above ground
    // stays on a building's matching floor and drops to ground off any building; a ground impact
    // snaps onto floor 1 over a building's mass where floor 1 is walkable.
    let heights = Heights::built_house();
    let floor = Some((0, 0, 1));
    assert_eq!(heights.impact_level((5, 5), floor), floor);
    assert_eq!(heights.impact_level((5, 6), floor), floor);
    assert_eq!(heights.impact_level((5, 8), floor), None);
    assert_eq!(heights.impact_level((5, 5), None), floor);
    assert_eq!(heights.impact_level((5, 6), None), None);
    assert_eq!(heights.impact_level((5, 4), None), None);
    assert_eq!(heights.impact_level((5, 8), None), None);
}

#[test]
fn on_floor_uses_building_at_without_scanning_other_buildings() {
    // docs/re/movement.md, "Which cells may be walked on" (`0x6354D0`, #6125, #6111):
    // a non-building ground cell inside a floor grid stays on ground, while a building cell
    // outside its floor-1 grid still resolves to that building's floor 1 (unwalkable) instead of
    // ground or another building.
    let mut heights = Heights::built_house();
    let floor1 = Some((0, 0, 1));
    // Cell (7, 5) lies inside floor 1's 4x4 layer grid (4..=7, 4..=7), yet is not a building cell.
    assert_eq!(heights.building_at((7, 5)), None);
    assert_eq!(heights.building_on_floor((7, 5), 1), Some((4, 4)));
    assert_eq!(heights.on_floor((7, 5), 1), None);
    assert_eq!(heights.on_floor((5, 5), 1), floor1);
    assert_eq!(heights.on_floor((5, 5), 0), None);

    // Building A anchored at (4, 4) owns cell (3, 5) outside its floor-1 grid (4..=7), while
    // building B anchored at (10, 10) has a floor-1 grid overlapping (3, 5).
    use opensacred_data::world::{Building, Layer};
    let cell = |ground, flags, offsets| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets,
        flags,
        ground,
    };
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    cells[4 * SIDE + 4] = cell(0xD1, 0x1, [0, 0]);
    cells[5 * SIDE + 3] = cell(0xD1, 0x1, [1, -1]);
    cells[10 * SIDE + 10] = cell(0xD1, 0x1, [0, 0]);
    let layer_cell = LayerCell {
        heights2: [0; 4],
        offsets: [0, 0],
        flags: 0,
        ground: 0xD0,
    };
    let mut two = Heights::default();
    two.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![
            Layer {
                x: 4,
                y: 4,
                width: 2,
                height: 2,
                cells: vec![layer_cell; 4],
            },
            Layer {
                x: 2,
                y: 4,
                width: 3,
                height: 3,
                cells: vec![layer_cell; 9],
            },
        ],
        buildings: vec![
            Building {
                cell: u16::try_from(4 * SIDE + 4).unwrap(),
                floors: vec![1],
                heights: vec![0],
                open: false,
            },
            Building {
                cell: u16::try_from(10 * SIDE + 10).unwrap(),
                floors: vec![2],
                heights: vec![0],
                open: false,
            },
        ],
    });
    assert_eq!(two.building_at((3, 5)), Some((4, 4)));
    assert_eq!(two.on_floor((3, 5), 1), Some((0, 0, 1)));
    assert!(!two.walkable_on((3, 5), Some((0, 0, 1))));
    // Removing sector clears the spatial floor-cell index too.
    heights.remove((0, 0));
    assert_eq!(heights.building_on_floor((7, 5), 1), None);
}

#[test]
fn barred_to_riders_blocks_only_teleports_and_stairs_on_ground_and_floors() {
    // Ground nibbles 0..=10 laid along row 0.
    let ground: Vec<u8> = (0..=10_u8).map(|n| 0x40 | n).collect();
    let heights = Heights::row(&ground);
    for nibble in 0..=10_i32 {
        let barred = matches!(nibble, 3 | 5..=8);
        assert_eq!(
            heights.barred_to_riders((nibble, 0), None),
            barred,
            "ground nibble {nibble}"
        );
    }
    // On inside layers (`two_floors()`): ordinary floor cell `(5, 5)`, entrance `(5, 6)`, and exit
    // `(5, 7)` are not barred, while stairs `(6, 5)` (nibble 5) and `(5, 4)` (nibble 6) are barred.
    let house = two_floors();
    let floor1 = Some((0, 0, 1));
    let floor2 = Some((0, 0, 2));
    assert!(!house.barred_to_riders((5, 5), floor1));
    assert!(!house.barred_to_riders((5, 6), floor1));
    assert!(!house.barred_to_riders((5, 7), floor1));
    assert!(house.barred_to_riders((6, 5), floor1));
    assert!(house.barred_to_riders((5, 4), floor2));
    assert!(!house.barred_to_riders((4, 4), floor2));
}

#[test]
fn building_mass_lift_uses_ground_nibbles_and_switches_adjacent_buildings() {
    // docs/re/movement.md, "Changing layers" (`0x5FCCB0`, `0x5FCEAE`–`0x5FCFE6`):
    // - ground building-mass lift matches low nibbles 1 and 2 (ignoring bit-3 non-mass cells and
    //   including door-flagged mass cells);
    // - moving off a building drops to ground; moving from building A onto adjacent building B
    //   switches to B's matching floor or drops to ground when B lacks that floor.
    use opensacred_data::world::{Building, Layer};
    let cell = |ground, flags, offsets| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets,
        flags,
        ground,
    };
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    // Building A anchored at (4, 4), 2 floors, ground footprint (4..=6, 4..=5):
    // - (4, 4): bit 3 + nibble 0 (unwalkable, NOT a mass cell -> must not lift)
    // - (5, 4): bit 2 (DOOR) + nibble 1 (walkable mass -> must lift)
    // - (6, 4): bit 2 (DOOR) + nibble 2 (walkable flown-over mass -> must lift)
    // - (4..=6, 5): nibble 1 ordinary mass
    cells[4 * SIDE + 4] = cell(0xD0, 0x1 | 0x8, [0, 0]);
    cells[4 * SIDE + 5] = cell(0xD1, 0x1 | 0x4, [-1, 0]);
    cells[4 * SIDE + 6] = cell(0xD2, 0x1 | 0x4, [-2, 0]);
    for x in 4..=6_i8 {
        cells[5 * SIDE + usize::try_from(x).unwrap()] = cell(0xD1, 0x1, [4 - x, -1]);
    }
    // Adjacent building B anchored at (7, 4), 1 floor only, ground footprint (7..=8, 4..=5).
    for y in 4..=5_i8 {
        for x in 7..=8_i8 {
            cells[usize::try_from(y).unwrap() * SIDE + usize::try_from(x).unwrap()] =
                cell(0xD1, 0x1, [7 - x, 4 - y]);
        }
    }
    // Adjacent building C anchored at (9, 4), 2 floors, ground footprint (9..=10, 4..=5).
    for y in 4..=5_i8 {
        for x in 9..=10_i8 {
            cells[usize::try_from(y).unwrap() * SIDE + usize::try_from(x).unwrap()] =
                cell(0xD1, 0x1, [9 - x, 4 - y]);
        }
    }
    let open_layer = |x, y, width, height| Layer {
        x,
        y,
        width,
        height,
        cells: vec![
            LayerCell {
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0xD0,
            };
            usize::try_from(width * height).unwrap()
        ],
    };
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![
            open_layer(4, 4, 3, 2), // A floor 1 -> (0, 0, 1)
            open_layer(4, 4, 3, 2), // A floor 2 -> (0, 0, 2)
            open_layer(7, 4, 2, 2), // B floor 1 -> (0, 0, 3)
            open_layer(9, 4, 2, 2), // C floor 1 -> (0, 0, 4)
            open_layer(9, 4, 2, 2), // C floor 2 -> (0, 0, 5)
        ],
        buildings: vec![
            Building {
                cell: u16::try_from(4 * SIDE + 4).unwrap(),
                floors: vec![1, 2],
                heights: vec![0, 112],
                open: false,
            },
            Building {
                cell: u16::try_from(4 * SIDE + 7).unwrap(),
                floors: vec![3],
                heights: vec![0],
                open: false,
            },
            Building {
                cell: u16::try_from(4 * SIDE + 9).unwrap(),
                floors: vec![4, 5],
                heights: vec![0, 112],
                open: false,
            },
        ],
    });
    let (a1, a2) = (Some((0, 0, 1)), Some((0, 0, 2)));
    let b1 = Some((0, 0, 3));
    let (c1, c2) = (Some((0, 0, 4)), Some((0, 0, 5)));
    // Bit-3 nibble-0 does not lift; door-flagged nibble 1 and nibble 2 lift onto floor 1.
    assert_eq!(heights.lifted_onto((4, 4)), None);
    assert_eq!(heights.flown_level((4, 4), None), None);
    assert_eq!(heights.lifted_onto((5, 4)), a1);
    assert_eq!(heights.lifted_onto((6, 4)), a1);
    // Moving off building drops to ground.
    assert_eq!(heights.flown_level((3, 5), a1), None);
    assert_eq!(heights.flown_level((3, 5), a2), None);
    // Moving from A onto adjacent B switches floor 1 -> B floor 1 and drops floor 2 -> ground.
    assert_eq!(heights.flown_level((7, 5), a1), b1);
    assert_eq!(heights.flown_level((7, 5), a2), None);
    // Moving from A onto C (2 floors) switches floor 1 -> C1 and floor 2 -> C2.
    assert_eq!(heights.flown_level((9, 5), a1), c1);
    assert_eq!(heights.flown_level((9, 5), a2), c2);
}

#[test]
fn put_at_preserves_upper_floor_and_marks_transitions_stairs_and_teleports() {
    let heights = two_floors();
    let (floor1, floor2) = (Some((0, 0, 1)), Some((0, 0, 2)));
    // Floor 2 -> another floor-2 cell over building keeps floor 2 without marking just_placed.
    let same = heights.put_at((5, 5), floor2, false);
    assert_eq!(
        (same.cell, same.level, same.just_placed),
        ((5, 5), floor2, false)
    );
    // Floor 1 -> exit cell (5, 7) transitions to ground and marks just_placed.
    let exit = heights.put_at((5, 7), floor1, false);
    assert_eq!(
        (exit.cell, exit.level, exit.just_placed),
        ((5, 7), None, true)
    );
    // Ground -> entrance cell (5, 6) enters floor 1 and marks just_placed.
    let enter = heights.put_at((5, 6), None, false);
    assert_eq!(
        (enter.cell, enter.level, enter.just_placed),
        ((5, 6), floor1, true)
    );
    // Floor 1 -> stair up (6, 5) climbs to (5, 4) on floor 2 and marks just_placed.
    let climb = heights.put_at((6, 5), floor1, false);
    assert_eq!(
        (climb.cell, climb.level, climb.climbed, climb.just_placed),
        ((5, 4), floor2, true, true)
    );
    // Ground -> nibble 3 (teleport cell) marks just_placed.
    let tp_heights = Heights::row(&[0x40, 0x43]);
    let tp = tp_heights.put_at((1, 0), None, false);
    assert_eq!((tp.level, tp.just_placed), (None, true));
}

#[test]
fn trigger_patches_override_static_walls_and_unpatched_door_walls_stay_closed() {
    // docs/re/movement.md, "Which cells may be walked on" (`0x636C10`):
    // (a) static bit-2 cell with ground nibble 1 and no trigger is closed;
    // (b) nibble-2 cell without static bit 2 patched by a trigger is closed while occupied and
    //     walkable after opening (`free`);
    // (d) an open-trigger override on an unloaded cell stays unwalkable.
    let cell = |ground, flags| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags,
        ground,
    };
    let mut cells = vec![cell(0x40, 0); SIDE * SIDE];
    cells[1] = cell(0xD1, DOOR);
    cells[2] = cell(0x42, 0);
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    // (a) Unpatched static bit-2 + nibble 1 wall stays closed.
    assert!(!heights.walkable_on((1, 0), None));
    // (b) Patched nibble-2 cell without static bit 2: closed while occupied, open after `free`.
    heights.occupy((2, 0), None);
    assert!(!heights.walkable_on((2, 0), None));
    heights.free((2, 0), None);
    assert!(heights.walkable_on((2, 0), None));
    // Closing again overrides back to closed.
    heights.occupy((2, 0), None);
    assert!(!heights.walkable_on((2, 0), None));
    // (d) Open-trigger override on an unloaded cell still returns false.
    heights.free((200, 200), None);
    assert!(!heights.walkable_on((200, 200), None));
}

#[test]
fn beckons_matches_teleports_and_stairs_on_building_floors() {
    // #6152 (`0x616AD0`, docs/re/cursor.md): `Heights::beckons` returns true for teleport (nibble
    // 3) and stair (nibbles 5–8) cells on building inside layers as well as on the ground.
    use opensacred_data::world::{Building, Layer};
    let cell = |ground| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let layer_cells: Vec<LayerCell> = (0..=10_u8)
        .map(|nibble| LayerCell {
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0xD0 | nibble,
        })
        .collect();
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell(0x40); SIDE * SIDE],
        statics: Vec::new(),
        layers: vec![Layer {
            x: 4,
            y: 4,
            width: 11,
            height: 1,
            cells: layer_cells,
        }],
        buildings: vec![Building {
            cell: u16::try_from(4 * SIDE + 4).unwrap(),
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let floor1 = Some((0, 0, 1));
    for nibble in 0..=10_i32 {
        assert_eq!(
            heights.beckons((4 + nibble, 4), floor1),
            matches!(nibble, 3 | 5..=8),
            "inside-layer nibble {nibble}"
        );
    }
    assert!(!heights.beckons((100, 100), floor1));
}
