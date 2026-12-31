//! The ground of a sector (docs/02 §5): every cell's diamond, the ground tile with its floor
//! overlays, composed by the ground's shader from the tile sheets of the pool that the loaded
//! sectors share (`sheet_pool`, #2484), each texel of the cell's stack of layers, and draped over
//! a mesh of the cells with their corner heights and light, as the original draws a cell as a
//! quad of its diamond. The mesh lies `iso::GROUND_BEHIND` back along the line of sight, so that
//! it never hides an object.
//!
//! A sector sends its stacks (some 3,000 words) and the sheets the pool does not hold yet, 256 KB
//! each, where it sent an atlas of its composed stacks, 7.7 MB for the median sector and 20 to
//! 30 MB on the overworld about the start.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::{Context, Result};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::{
    App, Asset, Assets, Commands, Component, Entity, Handle, Image, Mesh, Mesh3d, MeshMaterial3d,
    On, Plugin, Query, Remove, ResMut, Resource, TypePath, Vec3, error,
};
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;
use opensacred_data::texture;
pub use opensacred_data::texture::Rgba;
use opensacred_data::world::{Cell, DIAMONDS, LayerCell, SIDE, Sector, World};
use opensacred_rules::ways;

use crate::parallel::{self, Spread};
use crate::sheet_pool::SheetPool;
use crate::{buildings, files, iso, liquids};

mod cells;

/// The corner heights of the cells of the loaded sectors, and of those read for the walkers'
/// ways (`sectors::walkers_cells`), in world units, the drawn ground's and the heights the
/// creatures stand at, and their natures (the high nibble of the ground byte, docs/02 §5.2), by
/// global cell; a sector's go as it lies far from the hero (`sectors::forget_cells`).
#[derive(Resource, Default)]
pub struct Heights {
    cells: cells::Cells,
    /// The inside layers of the loaded sectors.
    layers: HashMap<LayerKey, LoadedLayer>,
    /// The floors of the loaded sectors' buildings, from floor 1 up.
    floors: HashMap<buildings::Anchor, Vec<LayerKey>>,
    /// The building and the floor, from 1, that each inside layer is.
    floor_of: HashMap<LayerKey, (buildings::Anchor, u8)>,
    /// The loaded sectors' buildings open to the sky ([`Self::open`]).
    open: HashSet<buildings::Anchor>,
    /// How high, in world units, each inside layer that is a building's floor lies above the
    /// ground ([`Self::lift`]).
    lifts: HashMap<LayerKey, f32>,
    /// The cells closed to every creature, at their levels: the closed triggers'
    /// ([`Self::occupy`]).
    occupied: HashSet<((i32, i32), Level)>,
    /// The cells explicitly opened by a trigger, at their levels ([`Self::free`]): overrides
    /// static unwalkability (nibble 1/2 or bit 3) while the cell is loaded (`0x636C10`).
    opened: HashSet<((i32, i32), Level)>,
    /// The liquid materials of the loaded sectors' two slots ([`Self::liquids`]).
    liquids: HashMap<(u32, u32), [u8; 2]>,
    /// Whether the liquid material [`liquids::DRAINED`] is drained ([`Self::drain`]).
    drained: bool,
    /// Inside layers covering each global cell, sorted by [`LayerKey`], for O(1) lookups in
    /// [`Self::level_of`].
    layer_cells: HashMap<(i32, i32), Vec<LayerKey>>,
    /// Loaded buildings whose floor (1-based) covers each global cell, sorted by anchor, for O(1)
    /// lookups in [`Self::building_on_floor`].
    floor_cells: HashMap<((i32, i32), usize), Vec<buildings::Anchor>>,
    /// Monotonic counter bumped whenever loaded cells, layers, or occupied triggers change.
    generation: u64,
}

/// An inside layer: of its sector, by its index from 1 (docs/re/movement.md).
pub type LayerKey = (u32, u32, u16);
/// Where the hero walks: the ground (`None`) or an inside layer.
pub type Level = Option<LayerKey>;
/// A level of a place of the way, and whether the step onto the place went from off the stairs
/// onto a stair, which takes the hero to another floor: the client moves a creature between
/// floors only from a stair it did not arrive on, its flag `0x100`, which a cell off the stairs
/// clears (`0x5FCCB0`, docs/re/movement.md).
pub type Footing = (Level, bool);
/// A place of a way's search over floor numbers (`0x4F8AF0`, #2013): the level that its floor
/// number is at its cell ([`Heights::on_floor`]), or the level that a change of floor took it
/// onto; the floor number, 0 the ground; and whether the search takes the change of floor at
/// its cell ([`Heights::floored_neighbours`]).
pub type Floored = (Level, usize, bool);

/// Where a hero put on a cell by a command stands ([`Heights::landing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    /// On the cell, at a level.
    On(Level),
    /// On the ground, at the cell nearest that a hero may step into and walk on from.
    Near((i32, i32)),
}

/// What a cell of the loaded sectors is, as the command `cell-info` tells it
/// ([`Heights::about`]).
#[derive(Clone, Debug, PartialEq)]
pub struct About {
    /// The ground byte (`+0x1F`) and the flags (`+0x1E`, docs/02 §5.2).
    pub ground: u8,
    pub flags: u8,
    /// The corner heights of the drawn ground and those a creature stands at, left, top, right
    /// and bottom.
    pub heights: [f32; 4],
    pub standing: [f32; 4],
    /// Whether the hero may walk on it, whether an arrow flies over it, whether it is an entrance
    /// of its building, and whether a step on it sounds as on a bridge.
    pub walkable: bool,
    pub flown_over: bool,
    pub entrance: bool,
    pub bridged: bool,
    /// The building it is a cell of.
    pub building: Option<buildings::Anchor>,
    /// Whether a closed trigger holds it on the ground ([`Heights::occupy`]).
    pub closed: bool,
    /// The cells of the inside layers whose grids hold it.
    pub inside: Vec<Inside>,
}

/// A cell of an inside layer ([`About`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Inside {
    pub level: LayerKey,
    /// The building and the floor, from 1, that the layer is.
    pub floor: Option<(buildings::Anchor, u8)>,
    pub walkable: bool,
    pub flown_over: bool,
    pub exit: bool,
    /// The floors a stair there takes a creature up (down when below 0), and the cells it moves
    /// it by.
    pub stair: Option<(i8, [i8; 2])>,
    /// Whether a closed trigger holds it.
    pub closed: bool,
    /// Whether a hero who comes onto the layer by the entrances of the ground reaches it
    /// ([`Heights::landing`]'s room).
    pub room: bool,
}

/// How far from a cell given by a command, in cells along each axis, a hero that cannot stand
/// on it is put on the ground nearest it: a sector's side.
pub const LANDING_REACH: i32 = 64;

/// How many places a hero put on a cell by a command must reach from it not to be shut in
/// there ([`Heights::shut_in`]): a quarter of a sector's cells, an estimate; the pocket that
/// #458 met by the building of 4,37 anchored at (268, 2378) is a single cell.
const OPEN: usize = 1024;

/// An inside layer's grid: its first cell, its size, and its cells.
struct LoadedLayer {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    cells: Vec<Spot>,
}

/// A cell of an inside layer: whether the hero may walk on it, whether an arrow flies over it
/// (the low nibble 2), whether it is an exit, which takes the hero out onto the ground, whether it
/// is a stair, whether it carries static door bit 2 (`DOOR`, `0x4`), the heights a creature stands
/// at on its corners ([`second_height`]), and the low nibble of its ground byte.
#[derive(Clone, Copy)]
struct Spot {
    walkable: bool,
    flown_over: bool,
    exit: bool,
    stair: Option<Stair>,
    door: bool,
    standing: [f32; 4],
    kind: u8,
}

/// A stair of a building's floor (the low nibbles 5 to 8 of the ground byte, `0x5FCCB0`): it
/// takes a creature `floors` floors up or down (not below the ground) and moves it by `offsets`
/// cells, the stair cell's offsets (`+0x1C`, `+0x1D`), onto the other floor's grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stair {
    floors: i8,
    offsets: [i8; 2],
}

impl Stair {
    /// The stair of a cell of an inside layer, if it is one: 5 one floor up, 6 one down, 7 two
    /// up, 8 two down.
    fn of(cell: &LayerCell) -> Option<Self> {
        let floors = match cell.ground & 0xF {
            5 => 1,
            6 => -1,
            7 => 2,
            8 => -2,
            _ => return None,
        };
        Some(Self {
            floors,
            offsets: cell.offsets,
        })
    }
}

impl LoadedLayer {
    /// The cell at global `(cx, cy)`, if the grid holds it.
    fn spot(&self, (cx, cy): (i32, i32)) -> Option<Spot> {
        let (x, y) = (cx - self.x, cy - self.y);
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return None;
        }
        self.cells
            .get(usize::try_from(y * self.width + x).ok()?)
            .copied()
    }

    /// Whether global cell `(cx, cy)` may be walked on, if the grid holds it.
    fn get(&self, cell: (i32, i32)) -> Option<bool> {
        self.spot(cell).map(|spot| spot.walkable)
    }
}

/// A cell's flag of a door.
const DOOR: u8 = 0x4;
/// The low nibble of a teleport cell (`0x5FD99F`, docs/re/movement.md, "Changing layers").
const TELEPORT: u8 = 3;
/// The low nibbles of the ground byte that move an object between the ground and a building's
/// inside as it steps onto the cell (`0x5FCCB0`, docs/re/movement.md): an entrance, on a
/// building's cell of the ground, takes it onto the building's inside layer; an exit, on an
/// inside layer, takes it out onto the ground.
const ENTRANCE: u8 = 9;
const EXIT: u8 = 10;

/// Outcome of placing a creature on foot at a cell through `0x5FCCB0` (docs/re/movement.md,
/// "Changing layers", "The first step after a placement"): its resolved cell (shifted to a stair
/// landing when climbed), its resolved level, whether it climbed a stair, and whether `0x5FCCB0`
/// set `+0x14` bit `0x40000000` (nibble 3, stairs 5 to 8, entrance 9 into a building, or exit 10
/// out of one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Put {
    /// The global cell the creature lands on, shifted by stair offsets if it climbed.
    pub cell: (i32, i32),
    /// The resolved level (`None` on ground, `Some` on an inside layer).
    pub level: Level,
    /// Whether the creature is marked as having climbed a stair (`+0x14` bit `0x100`).
    pub climbed: bool,
    /// Whether `0x5FCCB0` set the placement guard (`+0x14` bit `0x40000000`).
    pub just_placed: bool,
}
/// The low nibbles of the ground byte of the cells onto which a walker's first step after a
/// placement is refused (`0x593DC9`, docs/re/movement.md, "The first step after a placement"): a
/// building's mass or a wall, a teleport, and the stairs.
const REFUSED_AFTER_PLACEMENT: [u8; 6] = [1, 3, 5, 6, 7, 8];
/// The low nibble of the ground byte of the cells that may not be walked on but that an arrow
/// flies over: the ponds, the fences and the walls (`0x5BAA60`, docs/re/fight.md, "The archers").
const FLOWN_OVER: u8 = 2;
/// The natures of the two liquids, `WATERA` and `WATERB` (docs/02 §5.2).
const LIQUIDS: [u8; 2] = [9, 10];
/// The natures' names, by the high nibble of the ground byte, as the client's debug line names
/// them (`0x6CD702`, docs/02 §5.2).
pub const NATURES: [&str; 16] = [
    "none",
    "DESERT",
    "ARCTIC",
    "WALD",
    "GRASS",
    "SUMPF",
    "LAVA",
    "BRIDGE",
    "DUNGEON",
    "WATERA",
    "WATERB",
    "STONEROAD",
    "KIESROAD",
    "IND-STONE",
    "IND-WOOD",
    "KIES",
];
/// The nature of a bridge, `BRIDGE` (docs/02 §5.2).
const BRIDGE: u8 = 7;

/// Units of the models' height a step of a cell's second corner heights (`+0x18`) is: the client
/// stands a creature on them, times 2.5 (`0x636520`, docs/re/movement.md, "The height").
const STANDING_STEP: f32 = 2.5;

/// The height in world units of a second corner height.
fn second_height(step: i8) -> f32 {
    iso::height(f32::from(step) * STANDING_STEP * iso::PIXELS_PER_MODEL_HEIGHT)
}

/// The height at `(u, v)` of a cell (its fractions along X and Z from its top corner) whose
/// corners, left, top, right and bottom, stand at `corners`, as the client interpolates them
/// (`0x636520`): linearly in the triangle of the diamond's centre, at the corners' mean, and of
/// its side the point lies by, toward the right or the left corner as the point lies right or
/// left of the centre on the screen, toward the bottom or the top one as it lies below or above.
fn on_triangles([left, top, right, bottom]: [f32; 4], u: f32, v: f32) -> f32 {
    let centre = (left + top + right + bottom) / 4.0;
    // On the screen, the point lies `48 (u − v)` pixels right of the centre and `24 (u + v − 1)`
    // below it.
    let (across, down) = (u - v, u + v - 1.0);
    let side = if across > 0.0 { right } else { left };
    let end = if down > 0.0 { bottom } else { top };
    centre + across.abs() * (side - centre) + down.abs() * (end - centre)
}

/// Whether a creature's step on a cell sounds as on a bridge over a liquid, as the client's
/// `0x639080` gives the footstep `BRIDGE` for the cell's nature: a liquid cell whose second corner
/// heights (left, top, right, bottom) differ from its first and rise above 0 at the right or the
/// bottom corner, or at both the left and the top.
fn bridged(cell: &Cell) -> bool {
    let [left, top, right, bottom] = cell.heights2;
    LIQUIDS.contains(&(cell.ground >> 4))
        && cell.heights2 != cell.heights
        && ((left > 0 && top > 0) || right > 0 || bottom > 0)
}

struct LoadedCell {
    heights: [f32; 4],
    /// The heights a creature stands at on the cell's corners ([`second_height`]).
    standing: [f32; 4],
    /// The ground byte (`+0x1F`), and its high nibble, the nature.
    ground: u8,
    nature: u8,
    /// Under a liquid, the first corner heights as the sector's file has them, its bed's
    /// ([`Heights::liquid_bed`]).
    bed: Option<[i8; 4]>,
    /// Whether a step on the cell sounds as on a bridge ([`bridged`]).
    bridged: bool,
    /// The cell's flags (docs/02 §5.2) and the building it belongs to.
    flags: u8,
    building: Option<buildings::Anchor>,
    /// Whether the hero may walk on the cell ([`walkable`]), and whether an arrow flies over it
    /// (the low nibble 2).
    walkable: bool,
    flown_over: bool,
    /// Whether the Daemon in her form of 1094 may step onto it though it may not be walked on
    /// (`opensacred_rules::arts::wades`).
    wadable: bool,
    /// Whether the cell is an entrance of its building ([`ENTRANCE`]).
    entrance: bool,
}

/// Whether a cell of the ground or of an inside layer is statically walkable, by its flags and
/// ground byte (`0x636C10` fallback when no trigger matches, docs/re/movement.md): not when the
/// low nibble of its ground byte is 1 or 2, or its flags have bit 3. Static door bit 2 (`DOOR`)
/// alone never opens a nibble-1/2 or bit-3 cell without an open trigger ([`Heights::free`]).
fn walkable(flags: u8, ground: u8) -> bool {
    !(matches!(ground & 0xF, 1 | 2) || flags & 0x8 != 0)
}

impl Heights {
    /// The tests' house, as in sector 50,40: on the ground of sector (0, 0), a mass of cells
    /// 4..=6 on rows 4..=6 with its door at (5, 6), an entrance (nibble 9), and the cells in front
    /// of it on row 7 building cells of nibble 10, exits; its inside, the layer `(0, 0, 1)` of
    /// cells 4..=7 on rows 4..=7, free but its back wall, the door again, the exits in front of
    /// it, and a column (7) that is walkable on the ground too.
    #[cfg(test)]
    pub(crate) fn house() -> Self {
        Self::house_of(false)
    }

    /// [`Self::house`] as one building anchored at (4, 4), its cells pointing to it, the layer
    /// `(0, 0, 1)` its floor 1.
    #[cfg(test)]
    pub(crate) fn built_house() -> Self {
        Self::house_of(true)
    }

    /// The tests' house, its cells of one building where `built`, else each its own.
    #[cfg(test)]
    fn house_of(built: bool) -> Self {
        use opensacred_data::world::{Building, Layer};

        let cell = |ground, flags, (x, y): (i8, i8)| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: if built { [4 - x, 4 - y] } else { [0; 2] },
            flags,
            ground,
        };
        let mut cells = vec![cell(0x40, 0, (4, 4)); SIDE * SIDE];
        for x in 4..=6_u8 {
            for y in 4..=6_u8 {
                cells[usize::from(y) * SIDE + usize::from(x)] =
                    cell(0xD1, 0x1, (x.cast_signed(), y.cast_signed()));
            }
            cells[7 * SIDE + usize::from(x)] = cell(0x4A, 0x1, (x.cast_signed(), 7));
        }
        cells[6 * SIDE + 5] = cell(0xD9, 0x5, (5, 6));
        let inside = |x: u32, y: u32| LayerCell {
            heights2: [0; 4],
            offsets: [0; 2],
            flags: if (x, y) == (1, 2) { 4 } else { 0 },
            ground: match (x, y) {
                (0..=2, 0) => 0xD1,
                (1, 2) => 0xD9,
                (0..=2, 3) => 0xDA,
                _ => 0xD0,
            },
        };
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: vec![Layer {
                x: 4,
                y: 4,
                width: 4,
                height: 4,
                cells: (0..4)
                    .flat_map(|y| (0..4).map(move |x| inside(x, y)))
                    .collect(),
            }],
            buildings: if built {
                vec![Building {
                    cell: u16::try_from(4 * SIDE + 4).unwrap_or_default(),
                    floors: vec![1],
                    heights: vec![0],
                    open: false,
                }]
            } else {
                Vec::new()
            },
        };
        let mut heights = Self::default();
        heights.add(&sector);
        heights
    }

    /// The tests' row: the cells `(x, 0)` of sector (0, 0) of the ground bytes `grounds` from
    /// `x` 0 on, the rest of the sector grass (nibble 0), all flat at height 0.
    #[cfg(test)]
    pub(crate) fn row(grounds: &[u8]) -> Self {
        Self::row_of((0, 0), 0, grounds)
    }

    /// The tests' row `row` of the sector `sector`: its cells of the ground bytes `grounds` from
    /// its first column on, the rest of the sector grass (nibble 0), all flat at height 0.
    #[cfg(test)]
    pub(crate) fn row_of(sector: (u32, u32), row: usize, grounds: &[u8]) -> Self {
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
        let mut cells = vec![cell(0x40); SIDE * SIDE];
        for (x, &ground) in grounds.iter().enumerate() {
            cells[row * SIDE + x] = cell(ground);
        }
        let mut heights = Self::default();
        heights.add(&Sector {
            x: sector.0,
            y: sector.1,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    /// Adds the cells of `sector` and its inside layers.
    pub fn add(&mut self, sector: &Sector) {
        self.generation = self.generation.wrapping_add(1);
        self.liquids.insert((sector.x, sector.y), sector.liquids);
        for (index, layer) in sector.layers.iter().enumerate() {
            let (Ok(key), Ok(x), Ok(y), Ok(width), Ok(height)) = (
                u16::try_from(index + 1),
                i32::try_from(layer.x),
                i32::try_from(layer.y),
                i32::try_from(layer.width),
                i32::try_from(layer.height),
            ) else {
                continue;
            };
            let cells = layer
                .cells
                .iter()
                .map(|cell| Spot {
                    walkable: walkable(cell.flags, cell.ground),
                    flown_over: cell.ground & 0xF == FLOWN_OVER,
                    exit: cell.ground & 0xF == EXIT,
                    stair: Stair::of(cell),
                    door: cell.flags & DOOR != 0,
                    standing: cell.heights2.map(second_height),
                    kind: cell.ground & 0xF,
                })
                .collect();
            let layer_key = (sector.x, sector.y, key);
            for ly in y..y + height {
                for lx in x..x + width {
                    let entry = self.layer_cells.entry((lx, ly)).or_default();
                    if let Err(pos) = entry.binary_search(&layer_key) {
                        entry.insert(pos, layer_key);
                    }
                }
            }
            self.layers.insert(
                layer_key,
                LoadedLayer {
                    x,
                    y,
                    width,
                    height,
                    cells,
                },
            );
        }
        for building in &sector.buildings {
            let Some(anchor) = buildings::cell(sector, usize::from(building.cell)) else {
                continue;
            };
            let floors: Vec<LayerKey> = building
                .floors
                .iter()
                .map(|&layer| (sector.x, sector.y, layer))
                .collect();
            for (n, &key) in floors.iter().enumerate() {
                let floor = n + 1;
                if let Ok(floor_u8) = u8::try_from(floor) {
                    self.floor_of.insert(key, (anchor, floor_u8));
                }
                if let Some(&height) = building.heights.get(n) {
                    self.lifts.insert(
                        key,
                        iso::height(f32::from(height) * iso::PIXELS_PER_MODEL_HEIGHT),
                    );
                }
                if let Some(layer) = self.layers.get(&key) {
                    for ly in layer.y..layer.y + layer.height {
                        for lx in layer.x..layer.x + layer.width {
                            let entry = self.floor_cells.entry(((lx, ly), floor)).or_default();
                            if let Err(pos) = entry.binary_search(&anchor) {
                                entry.insert(pos, anchor);
                            }
                        }
                    }
                }
            }
            self.floors.insert(anchor, floors);
            if building.open {
                self.open.insert(anchor);
            }
        }
        let cells = sector
            .cells
            .iter()
            .enumerate()
            .map(|(index, cell)| LoadedCell {
                heights: cell.heights.map(|h| iso::height(f32::from(h))),
                standing: cell.heights2.map(second_height),
                ground: cell.ground,
                nature: cell.ground >> 4,
                bed: liquids::liquid(cell).then_some(cell.heights),
                bridged: bridged(cell),
                flags: cell.flags,
                building: buildings::anchor(sector, index),
                walkable: walkable(cell.flags, cell.ground),
                flown_over: cell.ground & 0xF == FLOWN_OVER,
                wadable: opensacred_rules::arts::wades(cell.ground, cell.heights),
                entrance: cell.ground & 0xF == ENTRANCE
                    && cell.flags & buildings::BUILDING_CELL != 0,
            });
        self.cells.add((sector.x, sector.y), cells.collect());
    }

    /// The sectors whose cells it holds, each that [`Self::add`] put in and [`Self::remove`] did
    /// not take out.
    pub fn sectors(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        // Every sector added keeps its entry of the liquids.
        self.liquids.keys().copied()
    }

    /// Takes out what [`Self::add`] put in of sector `(x, y)`: its cells, its inside layers and
    /// its buildings' floors. The cells that its closed triggers hold stay closed
    /// ([`Self::occupy`]), as its triggers close them again as it comes in.
    pub fn remove(&mut self, (x, y): (u32, u32)) {
        let Ok(side) = u32::try_from(SIDE) else {
            return;
        };
        if self.liquids.remove(&(x, y)).is_none() {
            return;
        }
        self.generation = self.generation.wrapping_add(1);
        self.cells.remove((x, y));
        let its_layer = |&(lx, ly, _): &LayerKey| (lx, ly) == (x, y);
        // A building's anchor is a cell of the sector whose record holds its floors.
        let its_building = |&(ax, ay): &buildings::Anchor| (ax / side, ay / side) == (x, y);
        for (&anchor, floors) in &self.floors {
            if !its_building(&anchor) {
                continue;
            }
            for (n, key) in floors.iter().enumerate() {
                let floor = n + 1;
                if let Some(layer) = self.layers.get(key) {
                    for ly in layer.y..layer.y + layer.height {
                        for lx in layer.x..layer.x + layer.width {
                            if let Some(entry) = self.floor_cells.get_mut(&((lx, ly), floor)) {
                                entry.retain(|&a| a != anchor);
                                if entry.is_empty() {
                                    self.floor_cells.remove(&((lx, ly), floor));
                                }
                            }
                        }
                    }
                }
            }
        }
        for (&key, layer) in &self.layers {
            if !its_layer(&key) {
                continue;
            }
            for ly in layer.y..layer.y + layer.height {
                for lx in layer.x..layer.x + layer.width {
                    if let Some(entry) = self.layer_cells.get_mut(&(lx, ly)) {
                        entry.retain(|&k| k != key);
                        if entry.is_empty() {
                            self.layer_cells.remove(&(lx, ly));
                        }
                    }
                }
            }
        }
        self.layers.retain(|key, _| !its_layer(key));
        self.floor_of.retain(|key, _| !its_layer(key));
        self.lifts.retain(|key, _| !its_layer(key));
        self.floors.retain(|anchor, _| !its_building(anchor));
        self.open.retain(|anchor| !its_building(anchor));
    }

    /// Monotonic counter bumped whenever loaded cells, layers, or occupied triggers change.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The cell of world `(x, z)`; `None` outside the loaded sectors.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the cell of a point in the world is a small non-negative whole number, checked"
    )]
    fn cell(&self, x: f32, z: f32) -> Option<(&LoadedCell, f32, f32)> {
        let (fx, fz) = (x / iso::CELL, z / iso::CELL);
        let (cx, cz) = (fx.floor(), fz.floor());
        if !(0.0..1e6).contains(&cx) || !(0.0..1e6).contains(&cz) {
            return None;
        }
        let cell = self.cells.get(&(cx as u32, cz as u32))?;
        Some((cell, fx - cx, fz - cz))
    }

    /// The building the cell at world `(x, z)` belongs to, and the cell's flags.
    pub fn building(&self, x: f32, z: f32) -> Option<(buildings::Anchor, u8)> {
        self.cell(x, z)
            .and_then(|(cell, _, _)| cell.building.map(|building| (building, cell.flags)))
    }

    /// The building that global cell `(cx, cy)` of the ground belongs to, in a loaded sector
    /// (`0x6354D0`).
    pub fn building_at(&self, (cx, cy): (i32, i32)) -> Option<buildings::Anchor> {
        let key = (u32::try_from(cx).ok()?, u32::try_from(cy).ok()?);
        self.cells.get(&key)?.building
    }

    /// Whether global cell `(cx, cy)` lies in a loaded sector.
    pub fn holds(&self, (cx, cy): (i32, i32)) -> bool {
        match (u32::try_from(cx), u32::try_from(cy)) {
            (Ok(cx), Ok(cy)) => self.cells.contains_key(&(cx, cy)),
            _ => false,
        }
    }

    /// Whether global cell `cell` at `level` is loaded (in a loaded sector on ground, or within
    /// the loaded inside layer's grid; `0x634C50`).
    pub(crate) fn holds_at(&self, cell: (i32, i32), level: Level) -> bool {
        match level {
            None => self.holds(cell),
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.spot(cell))
                .is_some(),
        }
    }

    /// Whether global `cell` lies within the loaded floor-`floor` grid of the building at `cell`
    /// (`0x6354D0`, `0x634C50`), or in a loaded ground sector when `floor == 0`.
    pub(crate) fn has_floor_at(&self, cell: (i32, i32), floor: i32) -> bool {
        match usize::try_from(floor) {
            Ok(0) => self.holds(cell),
            Ok(floor) => self
                .on_floor(cell, floor)
                .is_some_and(|key| self.holds_at(cell, Some(key))),
            Err(_) => false,
        }
    }

    /// Whether `cell` on `level` carries static door flag bit 2 (`DOOR`, `0x4`; `0x636C55`–
    /// `0x636C7B`, docs/re/movement.md, "Which cells may be walked on").
    pub fn has_door_flag(&self, (cx, cy): (i32, i32), level: Level) -> bool {
        match level {
            None => match (u32::try_from(cx), u32::try_from(cy)) {
                (Ok(x), Ok(y)) => self
                    .cells
                    .get(&(x, y))
                    .is_some_and(|cell| cell.flags & DOOR != 0),
                _ => false,
            },
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.spot((cx, cy)))
                .is_some_and(|spot| spot.door),
        }
    }

    /// Whether global cell `(cx, cy)` of the ground is a building cell (`+0x1E` bit 0,
    /// `buildings::BUILDING_CELL`; `0x472AF0`).
    pub fn is_building_cell(&self, (cx, cy): (i32, i32)) -> bool {
        match (u32::try_from(cx), u32::try_from(cy)) {
            (Ok(cx), Ok(cy)) => self
                .cells
                .get(&(cx, cy))
                .is_some_and(|cell| cell.flags & buildings::BUILDING_CELL != 0),
            _ => false,
        }
    }

    /// Whether global cell `(cx, cy)` of the ground may be walked on; not outside the loaded
    /// sectors.
    pub fn walkable(&self, (cx, cy): (i32, i32)) -> bool {
        match (u32::try_from(cx), u32::try_from(cy)) {
            (Ok(cx), Ok(cy)) => self.cells.get(&(cx, cy)).is_some_and(|cell| cell.walkable),
            _ => false,
        }
    }

    /// Whether a creature may step into a cell at a level, as the client's test of a step does
    /// (`0x636C10`, `0x4F7E10`, docs/re/movement.md, "Which cells may be walked on"): an unloaded
    /// cell is never walkable; when a trigger patch holds `(cell, level)`, its open/closed state
    /// decides directly (bypassing static nibble 1/2 and bit 3); otherwise the static cell test
    /// decides (the creatures and the chests that stop only some are `crowd`'s).
    pub fn walkable_on(&self, cell: (i32, i32), level: Level) -> bool {
        // Asked for every cell that a way's search looks at: the cell is found once.
        let walkable = match level {
            None => {
                let (Ok(cx), Ok(cy)) = (u32::try_from(cell.0), u32::try_from(cell.1)) else {
                    return false;
                };
                self.cells.get(&(cx, cy)).map(|cell| cell.walkable)
            }
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.spot(cell))
                .map(|spot| spot.walkable),
        };
        let Some(walkable) = walkable else {
            return false;
        };
        !self.occupied.contains(&(cell, level))
            && (walkable || self.opened.contains(&(cell, level)))
    }

    /// Whether the Daemon in her form of 1094 may step into a cell at a level that may not be
    /// walked on (`0x4EBCA0` at `0x4EBD62`): a cell of the ground that she wades over
    /// (`opensacred_rules::arts::wades`) and no closed trigger holds; the inside layers keep no
    /// first heights, and none there.
    pub fn wadable_on(&self, (cx, cy): (i32, i32), level: Level) -> bool {
        level.is_none()
            && !self.occupied.contains(&((cx, cy), level))
            && match (u32::try_from(cx), u32::try_from(cy)) {
                (Ok(x), Ok(y)) => self.cells.get(&(x, y)).is_some_and(|cell| cell.wadable),
                _ => false,
            }
    }

    /// Whether boat `1879` (`opensacred_rules::horses::BOAT`) may step into a ground water cell
    /// of nibble 2 (`0x90`, `0xA0`, `0x4EBCA0`; docs/re/horses.md, "The types and the links")
    /// when no closed trigger holds.
    pub fn boat_water_on(&self, (cx, cy): (i32, i32), level: Level) -> bool {
        level.is_none()
            && !self.occupied.contains(&((cx, cy), level))
            && match (u32::try_from(cx), u32::try_from(cy)) {
                (Ok(x), Ok(y)) => self
                    .cells
                    .get(&(x, y))
                    .is_some_and(|cell| cell.ground == 0x92 || cell.ground == 0xA2),
                _ => false,
            }
    }

    /// Whether a flyer aloft, in a dungeon's sector or not (`dungeon`), may step into a cell at a
    /// level (`0x4EBCA0` for a creature of `+0x1F4` bit `0x200000`, #2250): on the ground, one
    /// that may be walked on or one of the nibble 2 low enough that the Daemon wades over it in
    /// her form of 1094 ([`Self::wadable_on`], the same test), a closed trigger's too outside a
    /// dungeon (`0x63D180`); in an inside layer, one a walker may step into.
    pub fn flown_onto(&self, (cx, cy): (i32, i32), level: Level, dungeon: bool) -> bool {
        if level.is_some() || dungeon {
            return self.walkable_on((cx, cy), level) || self.wadable_on((cx, cy), level);
        }
        self.walkable((cx, cy))
            || (self.holds((cx, cy)) && self.opened.contains(&((cx, cy), None)))
            || match (u32::try_from(cx), u32::try_from(cy)) {
                (Ok(x), Ok(y)) => self.cells.get(&(x, y)).is_some_and(|cell| cell.wadable),
                _ => false,
            }
    }

    /// Whether a ridden horse may not step into `cell` at `level` (`0x4F7E10`; docs/re/horses.md,
    /// "The cells and the buildings"): low nibble 3 (a teleport) or 5 to 8 (the stairs), on the
    /// ground or in an inside layer's grid; nibbles 9 and 10 (entrance/exit) and ordinary inside
    /// floor cells are not barred by `0x4F7E10`.
    pub fn barred_to_riders(&self, (cx, cy): (i32, i32), level: Level) -> bool {
        let kind = match level {
            None => match (u32::try_from(cx), u32::try_from(cy)) {
                (Ok(x), Ok(y)) => self.cells.get(&(x, y)).map(|cell| cell.ground & 0xF),
                _ => None,
            },
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.spot((cx, cy)))
                .map(|spot| spot.kind),
        };
        kind.is_some_and(|nibble| matches!(nibble, 3 | 5..=8))
    }

    /// Whether a cell of the ground is of a low nibble that stops a wandering system (`0x636D70`,
    /// docs/re/effects.md, "Shaddar's slaves"): 3, a teleport, 5 to 8, the stairs, and 9 and 10,
    /// an entrance and an exit.
    pub fn stops_flight(&self, (cx, cy): (i32, i32)) -> bool {
        match (u32::try_from(cx), u32::try_from(cy)) {
            (Ok(x), Ok(y)) => self
                .cells
                .get(&(x, y))
                .is_some_and(|cell| matches!(cell.ground & 0xF, 3 | 5..=10)),
            _ => false,
        }
    }

    /// Whether a cell's static ground or inside-layer grid is walkable at `level`, ignoring
    /// dynamic closed triggers (`self.occupied`); use [`Self::walkable_on`] for `0x636C10` with
    /// closed triggers included.
    pub fn walkable_at(&self, cell: (i32, i32), level: Level) -> bool {
        match level {
            None => self.walkable(cell),
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.get(cell))
                .unwrap_or(false),
        }
    }

    /// Whether an arrow flies over a cell at a level that may not be walked on: one of the low
    /// nibble 2 of its ground byte, on the ground or in an inside layer's grid (`0x5BAA60`).
    pub fn flown_over(&self, (cx, cy): (i32, i32), level: Level) -> bool {
        match level {
            None => match (u32::try_from(cx), u32::try_from(cy)) {
                (Ok(x), Ok(y)) => self.cells.get(&(x, y)).is_some_and(|cell| cell.flown_over),
                _ => false,
            },
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.spot((cx, cy)))
                .is_some_and(|spot| spot.flown_over),
        }
    }

    /// Whether a flying object passes a cell at a level (`0x636D20`, `0x636A60`): one that may be
    /// walked on ([`Self::walkable_on`]) or that an arrow flies over ([`Self::flown_over`]), as a
    /// trap's ball and a bolt fly over a cliff's edge (#2109).
    pub fn passes(&self, cell: (i32, i32), level: Level) -> bool {
        self.walkable_on(cell, level) || self.flown_over(cell, level)
    }

    /// Whether a flying system that the teleports, the stairs and the doorways stop passes a cell
    /// at a level (`0x636D70` and `0x636D20`): a bolt, Pong's ball, a wandering swarm. The cell
    /// must pass [`Self::passes`] and be of no low nibble that [`Self::stops_flight`] names.
    pub fn flies_through(&self, cell: (i32, i32), level: Level) -> bool {
        self.passes(cell, level) && !self.stops_flight(cell)
    }

    /// The flags (`+0x1E`) of global cell `(cx, cy)` of the ground; `None` outside the loaded
    /// sectors.
    pub fn flags(&self, (cx, cy): (i32, i32)) -> Option<u8> {
        let cell = (u32::try_from(cx).ok()?, u32::try_from(cy).ok()?);
        self.cells.get(&cell).map(|cell| cell.flags)
    }

    /// How many floors a loaded building has.
    pub fn floor_count(&self, building: buildings::Anchor) -> usize {
        self.floors.get(&building).map_or(0, Vec::len)
    }

    /// Marks a cell at a level as closed to every creature: a cell that a start script's
    /// `TriggerPatch` puts under a closed trigger, the chests' and the barrels' among them
    /// (`0x4EBCA0`, `0x636C10`, docs/re/movement.md, "The objects in the way"), which the ways go
    /// round and the steps stop at. It stays closed until its trigger opens ([`Self::free`]), and
    /// a sector that comes in again applies its triggers' states again.
    pub fn occupy(&mut self, cell: (i32, i32), level: Level) {
        let removed = self.opened.remove(&(cell, level));
        let inserted = self.occupied.insert((cell, level));
        if removed || inserted {
            self.generation = self.generation.wrapping_add(1);
        }
    }

    /// Marks a trigger-patched cell at a level as open (`0x636C10`, #372): clears any closed
    /// trigger on it and records an open override so statically unwalkable nibble-1/2 or bit-3
    /// cells (doors and quest gates) become walkable while loaded.
    pub fn free(&mut self, cell: (i32, i32), level: Level) {
        let removed = self.occupied.remove(&(cell, level));
        let inserted = self.opened.insert((cell, level));
        if removed || inserted {
            self.generation = self.generation.wrapping_add(1);
        }
    }

    /// The places a hero at a place goes to next, as the client moves an object between levels
    /// as it steps onto a cell (`0x5FCCB0`, docs/re/movement.md): from a stair stepped onto from
    /// off the stairs, only the cell of the floor that the stair leads to; at an entrance or an
    /// exit, only the same cell at the level that it leads to; else the walkable neighbours at
    /// its level.
    pub fn neighbours(&self, place: ((i32, i32), Footing)) -> Vec<((i32, i32), Footing)> {
        self.neighbours_by(place, |cell, level| self.walkable_on(cell, level))
    }

    /// [`Self::neighbours`], a cell at a level stepped into where `walkable` holds it.
    pub fn neighbours_by(
        &self,
        (cell, (level, climbing)): ((i32, i32), Footing),
        walkable: impl Fn((i32, i32), Level) -> bool,
    ) -> Vec<((i32, i32), Footing)> {
        if climbing && let Some((to, floor)) = self.climb(cell, level) {
            return vec![(to, (floor, false))];
        }
        let through = self.transition(cell, level);
        if through != level && walkable(cell, through) {
            return vec![(cell, (through, false))];
        }
        let on_stairs = self.on_stairs(cell, level);
        crate::paths::around(cell, |next| walkable(next, level))
            .map(|next| (next, (level, !on_stairs && self.on_stairs(next, level))))
            .collect()
    }

    /// Where a way's search over floor numbers changes floor at a cell of the floor number
    /// `floor` (`0x4F87C0`, docs/re/movement.md, "The search"): on the ground an entrance onto
    /// the building's floor 1, on floor 1 an exit onto the ground, on any floor a stair of its
    /// level to the floor and the cell it leads to; `None` for any other cell. The place it
    /// leads to is the one that the step onto the cell takes a walker to (`0x5FCCB0`,
    /// [`Self::transition`], [`Self::climb`]), and its floor number that level's. The original's
    /// search takes a teleport's static too, of which none exists (docs/re/movement.md, "Changing
    /// layers").
    pub fn floor_change(&self, cell: (i32, i32), floor: usize) -> Option<((i32, i32), Level)> {
        let level = self.on_floor(cell, floor);
        match floor {
            0 => self
                .transition(cell, None)
                .map(|inside| (cell, Some(inside))),
            1 if level.is_some() && self.transition(cell, level).is_none() => Some((cell, None)),
            _ => None,
        }
        .or_else(|| self.climb(cell, level))
    }

    /// The places a way's search over floor numbers goes to next from a place (`0x4F8AF0`,
    /// docs/re/movement.md, "The search"), the walker's floor number and the target's
    /// `floors`: from a change of floor that it takes, the place the change leads to; else the
    /// neighbours at its floor number that `walkable` holds at their levels there
    /// ([`Self::on_floor`]), where floors differ a neighbour with a change of floor taken as a
    /// change, or closed, as [`ways::change`] says.
    pub fn floored_neighbours(
        &self,
        place: ((i32, i32), Floored),
        floors: (usize, usize),
        walkable: impl Fn((i32, i32), Level) -> bool,
    ) -> Vec<((i32, i32), Floored)> {
        self.floored_neighbours_with(place, floors, walkable, false)
    }

    /// As [`Self::floored_neighbours`], for wide walkers (`0x4F9410`; docs/re/movement.md, "The
    /// wide walkers (`+0x399`, `0x4F9410`)"), keeping away-from-target floor changes open via
    /// [`ways::change_wide`].
    pub fn floored_neighbours_wide(
        &self,
        place: ((i32, i32), Floored),
        floors: (usize, usize),
        walkable: impl Fn((i32, i32), Level) -> bool,
    ) -> Vec<((i32, i32), Floored)> {
        self.floored_neighbours_with(place, floors, walkable, true)
    }

    fn floored_neighbours_with(
        &self,
        (cell, (_, floor, change)): ((i32, i32), Floored),
        (start, target): (usize, usize),
        walkable: impl Fn((i32, i32), Level) -> bool,
        wide: bool,
    ) -> Vec<((i32, i32), Floored)> {
        if change {
            return self
                .floor_change(cell, floor)
                .map(|(to, level)| vec![(to, (level, self.floor_number(level), false))])
                .unwrap_or_default();
        }
        crate::paths::around(cell, |next| walkable(next, self.on_floor(next, floor)))
            .filter_map(|next| {
                let at = self.on_floor(next, floor);
                let Some((_, to)) = self.floor_change(next, floor) else {
                    return Some((next, (at, floor, false)));
                };
                let step = if wide {
                    ways::change_wide(start, target, floor, self.floor_number(to))
                } else {
                    ways::change(start, target, floor, self.floor_number(to))
                };
                match step {
                    ways::Change::Ordinary => Some((next, (at, floor, false))),
                    ways::Change::Taken => Some((next, (at, floor, true))),
                    ways::Change::Closed => None,
                }
            })
            .collect()
    }

    /// The stair at a cell of a level, if it is one.
    fn stair(&self, cell: (i32, i32), level: Level) -> Option<Stair> {
        self.layers
            .get(&level?)
            .and_then(|layer| layer.spot(cell))
            .and_then(|spot| spot.stair)
    }

    /// Whether a cell of a level is a stair.
    pub fn on_stairs(&self, cell: (i32, i32), level: Level) -> bool {
        self.stair(cell, level).is_some()
    }

    /// Whether the ground cell at global `(cx, cy)` belongs to a loaded sector.
    pub fn loaded(&self, (cx, cy): (i32, i32)) -> bool {
        u32::try_from(cx)
            .ok()
            .zip(u32::try_from(cy).ok())
            .is_some_and(|key| self.cells.contains_key(&key))
    }

    /// Low nibble of the ground byte (`+0x1F`) of global `(cx, cy)` on `level`; `None` where
    /// the cell or layer spot is not loaded.
    pub fn nibble(&self, (cx, cy): (i32, i32), level: Level) -> Option<u8> {
        match level {
            Some(key) => self
                .layers
                .get(&key)
                .and_then(|layer| layer.spot((cx, cy)))
                .map(|spot| spot.kind),
            None => u32::try_from(cx)
                .ok()
                .zip(u32::try_from(cy).ok())
                .and_then(|key| self.cells.get(&key))
                .map(|cell| cell.ground & 0xF),
        }
    }

    /// Whether a walker's first step after a placement is refused onto a cell of a level by the
    /// cell's kind ([`REFUSED_AFTER_PLACEMENT`], `0x593DC9`): none where the cell is not loaded.
    pub fn refuses_placed(&self, cell: (i32, i32), level: Level) -> bool {
        self.nibble(cell, level)
            .is_some_and(|kind| REFUSED_AFTER_PLACEMENT.contains(&kind))
    }

    /// Whether the cursor shows the hand over a cell of a level (`0x616AD0`'s cell, docs/re/cursor.md,
    /// #2508): a cell of the low nibble 3, a teleport, or 5 to 8, the stairs, on the ground or on
    /// a building's floor.
    pub fn beckons(&self, cell: (i32, i32), level: Level) -> bool {
        self.nibble(cell, level)
            .is_some_and(|kind| matches!(kind, 3 | 5..=8))
    }

    /// Where a stair at a cell of a building's floor takes a creature (`0x5FCCB0`): its floors up
    /// or down, onto the ground at the same cell below floor 1, else onto that floor of the
    /// building at the cell that the stair's offsets give; `None` where the building has no
    /// such floor, or the cell is no stair.
    pub fn climb(&self, cell: (i32, i32), level: Level) -> Option<((i32, i32), Level)> {
        let stair = self.stair(cell, level)?;
        let (building, floor) = self.floor(level)?;
        let to = (i16::from(floor) + i16::from(stair.floors)).max(0);
        if to == 0 {
            return Some((cell, None));
        }
        let next = *self
            .floors
            .get(&building)?
            .get(usize::try_from(to - 1).ok()?)?;
        let [dx, dy] = stair.offsets.map(i32::from);
        Some(((cell.0 + dx, cell.1 + dy), Some(next)))
    }

    /// Returns heights containing only `lift` for floor `level`, for tests of floor height lifts.
    #[cfg(test)]
    pub(crate) fn for_test_lift(level: LayerKey, lift: f32) -> Self {
        let mut heights = Self::default();
        heights.lifts.insert(level, lift);
        heights
    }

    /// How high over its grid's heights a creature at a level stands: a building's floor's height
    /// (`Static.PAK +0x33` of the floor's object, times 28 units of the models' height), 0 on the
    /// ground and on floor 1, as the client adds it (`0x449950`, docs/re/movement.md, "The
    /// height").
    pub fn lift(&self, level: Level) -> f32 {
        level
            .and_then(|key| self.lifts.get(&key))
            .copied()
            .unwrap_or(0.0)
    }

    /// The level of floor `floor` (from 1) of `building`: `None` where it is not loaded.
    pub fn floor_level(&self, building: buildings::Anchor, floor: usize) -> Level {
        self.floors
            .get(&building)
            .and_then(|floors| floors.get(floor.checked_sub(1)?))
            .copied()
    }

    /// The building and the floor, from 1, that a level is.
    pub fn floor(&self, level: Level) -> Option<(buildings::Anchor, u8)> {
        self.floor_of.get(&level?).copied()
    }

    /// Whether a building is open to the sky, its object's flag `0x400`: the client draws the
    /// objects of all its floors whatever its state (docs/re/drawing.md, "Buildings: masks and
    /// layers").
    pub fn open(&self, building: buildings::Anchor) -> bool {
        self.open.contains(&building)
    }

    /// The building one of whose floor `floor` (from 1) has a grid that holds global `cell`: the
    /// building of the cell on the ground, else any loaded one's.
    pub fn building_on_floor(&self, cell: (i32, i32), floor: usize) -> Option<buildings::Anchor> {
        let holds = |building: &buildings::Anchor| {
            self.floors
                .get(building)
                .and_then(|floors| floors.get(floor.checked_sub(1)?))
                .and_then(|key| self.layers.get(key))
                .is_some_and(|layer| layer.spot(cell).is_some())
        };
        self.building_at(cell).filter(holds).or_else(|| {
            self.floor_cells
                .get(&(cell, floor))
                .and_then(|anchors| anchors.first().copied())
        })
    }

    /// The level of the floor `floor` (from 1, 0 the ground) at global `cell`, as the way's
    /// tests take a floor (`0x6354D0`): that floor of the building there, else the ground.
    pub fn on_floor(&self, cell: (i32, i32), floor: usize) -> Level {
        match floor {
            0 => None,
            floor => self
                .building_at(cell)
                .and_then(|building| self.floor_level(building, floor)),
        }
    }

    /// The level on which a straight line of a walker on the floor number `floor` tests `cell`
    /// (`0x4FCC80` through `0x4F7DD0` and `0x6354D0`; docs/re/fight.md, "Across a building's
    /// levels", #3852): the ground for the floor 0 and at a cell that is no building's; else that
    /// floor of the building of the cell on the ground, `None` where the building has no such
    /// floor, which closes the line.
    pub fn line_level(&self, cell: (i32, i32), floor: usize) -> Option<Level> {
        if floor == 0 {
            return Some(None);
        }
        match self.building_at(cell) {
            None => Some(None),
            Some(building) => self.floor_level(building, floor).map(Some),
        }
    }

    /// Resolves `cell` for a straight-line test (`0x4FCC80` through `0x4F7DD0` and `0x6354D0`)
    /// starting at `level`: uses [`Self::line_level`] when `level` belongs to a loaded building
    /// floor, and preserves `level` directly otherwise (on the ground or on synthetic test layers
    /// without building floor metadata).
    pub fn straight_level(&self, cell: (i32, i32), level: Level) -> Option<Level> {
        match self.floor(level) {
            Some((_, floor)) => self.line_level(cell, usize::from(floor)),
            None => Some(level),
        }
    }

    /// The floor of a level, from 1, 0 for the ground.
    pub fn floor_number(&self, level: Level) -> usize {
        self.floor(level).map_or(0, |(_, floor)| usize::from(floor))
    }

    /// The level of a hero at a level that steps onto a cell: on the ground, an entrance of a
    /// building takes it onto the building's inside ([`Self::level_of`]); on an inside layer, an
    /// exit takes it out onto the ground; any other cell leaves it where it is (`0x5FCCB0`).
    pub fn transition(&self, cell: (i32, i32), level: Level) -> Level {
        match level {
            None => {
                let entrance = match (u32::try_from(cell.0), u32::try_from(cell.1)) {
                    (Ok(cx), Ok(cy)) => self.cells.get(&(cx, cy)).is_some_and(|c| c.entrance),
                    _ => false,
                };
                if entrance { self.level_of(cell) } else { None }
            }
            Some(key) => {
                let exit = self
                    .layers
                    .get(&key)
                    .and_then(|layer| layer.spot(cell))
                    .is_some_and(|spot| spot.exit);
                if exit { None } else { level }
            }
        }
    }

    /// The level that an object or creature at `level` takes upon moving onto `cell` before
    /// entrance, exit and stair transitions (`0x5FCCB0`, `0x5FCEAE`–`0x5FCFE6`; docs/re/movement.md,
    /// "Changing layers"; docs/re/fight.md, "Across a building's levels"):
    /// - on a building's floor, keeps its layer within the same building (`0x5FCFC7`), drops to
    ///   ground off any building (`0x5FCF5E`), and switches to another building's matching floor
    ///   (or ground if that building has fewer floors, `0x5FCF81`–`0x5FCFE6`);
    /// - on the ground, lifts onto floor 1 of the building there on a ground mass cell (low nibble
    ///   1 or 2) where floor 1 is walkable ([`Self::lifted_onto`]), and stays on ground otherwise.
    pub fn flown_level(&self, cell: (i32, i32), level: Level) -> Level {
        match level {
            Some(_) => {
                let here = self.building_at(cell)?;
                match self.floor(level) {
                    Some((own, _)) if own == here => level,
                    Some((_, floor)) => self.floor_level(here, usize::from(floor)),
                    None => level,
                }
            }
            None => self.lifted_onto(cell),
        }
    }

    /// Resolves a creature's placement on foot at `cell` from `level` through `0x5FCCB0`:
    /// floor/building resolution ([`Self::flown_level`]), teleport nibble 3 (`0x5FD99F`),
    /// entrance/exit transitions ([`Self::transition`]), and stair climbs ([`Self::climb`]).
    /// Leaves `level` and `climbed` unchanged when `cell` is not loaded.
    pub fn put_at(&self, cell: (i32, i32), level: Level, climbed: bool) -> Put {
        if !self.loaded(cell) {
            return Put {
                cell,
                level,
                climbed,
                just_placed: false,
            };
        }
        let resolved = self.flown_level(cell, level);
        let mut just_placed = self.nibble(cell, resolved) == Some(TELEPORT);
        let transitioned = self.transition(cell, resolved);
        if transitioned != resolved {
            just_placed = true;
        }
        let mut out_cell = cell;
        let mut out_level = transitioned;
        let mut out_climbed = climbed && self.on_stairs(cell, out_level);
        if !out_climbed && let Some((to, next)) = self.climb(cell, out_level) {
            out_cell = to;
            out_level = next;
            out_climbed = true;
            just_placed = true;
        }
        Put {
            cell: out_cell,
            level: out_level,
            climbed: out_climbed,
            just_placed,
        }
    }

    /// The level that an impact placed at `cell` with `level` resolves to (`0x5FCCB0`,
    /// `0x5FCEAE`–`0x5FCFE6`, `0x5FDE26`–`0x5FDE32`; docs/re/fight.md, "Across a building's levels",
    /// #5915): a floor above ground drops to ground off any building or where the building lacks
    /// that floor, and a ground impact on a building's mass cell whose floor 1 is walkable snaps
    /// onto floor 1.
    pub fn impact_level(&self, cell: (i32, i32), level: Level) -> Level {
        match level {
            Some(_) => self.line_level(cell, self.floor_number(level)).flatten(),
            None => self.flown_level(cell, None),
        }
    }

    /// The inside layer that a ground object or creature on a building's mass cell (ground low
    /// nibble 1 or 2, `0x5FCCB0`; docs/re/movement.md, "Changing layers") goes onto
    /// ([`Self::level_of`]), only where the ground cell belongs to a building (`0x634EC0`;
    /// docs/re/drawing.md, "Buildings: masks and layers"): a bit-3 non-mass cell stays on the
    /// ground, and a door-flagged mass cell still lifts.
    pub fn lifted_onto(&self, cell: (i32, i32)) -> Level {
        self.building_at(cell)?;
        let mass = u32::try_from(cell.0)
            .ok()
            .zip(u32::try_from(cell.1).ok())
            .and_then(|key| self.cells.get(&key))
            .is_some_and(|c| matches!(c.ground & 0xF, 1 | FLOWN_OVER));
        if !mass {
            return None;
        }
        self.level_of(cell)
    }

    /// The inside layer that a hero at a cell of a building goes onto, through its entrance or
    /// at a start on its mass: the building's floor 1, the first child of its object
    /// (`0x5FCCB0`, `0x635440`), where its grid holds the cell walkable; for a building whose
    /// floors are not known, the first of the inside layers whose grids hold the cell walkable.
    pub fn level_of(&self, cell: (i32, i32)) -> Level {
        let walkable_in = |key: &LayerKey| {
            self.layers
                .get(key)
                .and_then(|layer| layer.get(cell))
                .unwrap_or(false)
        };
        let building = match (u32::try_from(cell.0), u32::try_from(cell.1)) {
            (Ok(cx), Ok(cy)) => self.cells.get(&(cx, cy)).and_then(|c| c.building),
            _ => None,
        };
        if let Some(floors) = building.and_then(|b| self.floors.get(&b)) {
            return floors.first().copied().filter(walkable_in);
        }
        self.layer_cells
            .get(&cell)?
            .iter()
            .copied()
            .find(walkable_in)
    }

    /// Where a hero put on global `cell` by a command (`cell`, `sector`) stands, so that it can
    /// walk on (#458): where the ground may not be walked on there, on the inside layer that
    /// [`Self::level_of`] gives where the cell is one of its rooms ([`Self::room`]); else on
    /// the cell of the ground nearest it, the cell itself first, within [`LANDING_REACH`] along
    /// each axis, that a hero may step into and that does not shut it in ([`Self::shut_in`]);
    /// `None` where there is none. The client has no such command: its hero comes onto a
    /// building's floor by an entrance or a stair, or starts on one where a script puts it,
    /// onto floor 1 wherever the floor's grid holds the cell walkable, and so do the empty
    /// cells of the grid about its rooms.
    pub fn landing(&self, cell: (i32, i32)) -> Option<Landing> {
        if !self.walkable(cell)
            && let Some(level) = self.level_of(cell)
            && self.room(cell, level)
        {
            return Some(Landing::On(Some(level)));
        }
        let (x, y) = cell;
        let mut near: Vec<(i32, i32)> = (-LANDING_REACH..=LANDING_REACH)
            .flat_map(|dy| (-LANDING_REACH..=LANDING_REACH).map(move |dx| (x + dx, y + dy)))
            .filter(|&at| self.walkable_on(at, None))
            .collect();
        // Nearest first; of those as near, row by row.
        near.sort_by_key(|&(ax, ay)| (ax - x).pow(2) + (ay - y).pow(2));
        let mut shut = HashSet::new();
        for at in near {
            if shut.contains(&(at, (None, false))) {
                continue;
            }
            match self.shut_in(at) {
                None if at == cell => return Some(Landing::On(None)),
                None => return Some(Landing::Near(at)),
                Some(reached) => shut.extend(reached),
            }
        }
        None
    }

    /// What global `cell` of the loaded sectors is, on the ground and on the inside layers whose
    /// grids hold it, for `cell-info`; `None` outside the loaded sectors.
    pub fn about(&self, cell: (i32, i32)) -> Option<About> {
        let loaded = self
            .cells
            .get(&(u32::try_from(cell.0).ok()?, u32::try_from(cell.1).ok()?))?;
        let mut inside: Vec<Inside> = self
            .layers
            .iter()
            .filter_map(|(&level, layer)| {
                let spot = layer.spot(cell)?;
                Some(Inside {
                    level,
                    floor: self.floor_of.get(&level).copied(),
                    walkable: spot.walkable,
                    flown_over: spot.flown_over,
                    exit: spot.exit,
                    stair: spot.stair.map(|stair| (stair.floors, stair.offsets)),
                    closed: self.occupied.contains(&(cell, Some(level))),
                    room: self.room(cell, level),
                })
            })
            .collect();
        inside.sort_by_key(|inside| (inside.floor, inside.level));
        Some(About {
            ground: loaded.ground,
            flags: loaded.flags,
            heights: loaded.heights,
            standing: loaded.standing,
            walkable: loaded.walkable,
            flown_over: loaded.flown_over,
            entrance: loaded.entrance,
            bridged: loaded.bridged,
            building: loaded.building,
            closed: self.occupied.contains(&(cell, None)),
            inside,
        })
    }

    /// The places that a hero on global `cell` of the ground reaches, by the ways of
    /// [`Self::neighbours`] through the buildings' doors and floors, whatever closed triggers
    /// hold, when they are fewer than [`OPEN`]: a pocket of the ground that it cannot walk out
    /// of, such as a building's cell of the ground amid its masses; `None` where it walks on.
    fn shut_in(&self, cell: (i32, i32)) -> Option<HashSet<((i32, i32), Footing)>> {
        self.reached(cell, None)
    }

    /// How many places a hero on global `cell` of `level` reaches, as [`Self::shut_in`] counts
    /// them, when they are fewer than [`OPEN`]: the size of the pocket it stands in; `None` where
    /// it walks on (`cell-info`).
    pub fn pocket(&self, cell: (i32, i32), level: Level) -> Option<usize> {
        self.reached(cell, level).map(|reached| reached.len())
    }

    /// The places that a hero on global `cell` of `level` reaches, when they are fewer than
    /// [`OPEN`] ([`Self::shut_in`]).
    fn reached(&self, cell: (i32, i32), level: Level) -> Option<HashSet<((i32, i32), Footing)>> {
        let walkable = |at, on| self.walkable_at(at, on);
        let start = (cell, (level, false));
        let mut seen = HashSet::from([start]);
        let mut queue = vec![start];
        while let Some(place) = queue.pop() {
            for next in self.neighbours_by(place, walkable) {
                if seen.insert(next) {
                    if seen.len() >= OPEN {
                        return None;
                    }
                    queue.push(next);
                }
            }
        }
        Some(seen)
    }

    /// Whether a hero that comes onto inside layer `level` by the entrances of the ground that
    /// lead onto it reaches its global `cell`, by the ways of [`Self::neighbours`] through the
    /// building's floors, whatever closed triggers hold (a closed door, a chest).
    fn room(&self, cell: (i32, i32), level: LayerKey) -> bool {
        let walkable = |at, on| self.walkable_at(at, on);
        let mut seen: HashSet<((i32, i32), Footing)> = self
            .cells
            .iter()
            .filter(|(_, loaded)| loaded.entrance)
            .filter_map(|((x, y), _)| Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?)))
            .filter(|&at| self.level_of(at) == Some(level) && walkable(at, Some(level)))
            .map(|at| (at, (Some(level), false)))
            .collect();
        let mut queue: Vec<_> = seen.iter().copied().collect();
        while let Some(place) = queue.pop() {
            if place.0 == cell && place.1.0 == Some(level) {
                return true;
            }
            for next in self.neighbours_by(place, walkable) {
                // Out by an exit or down the stairs onto the ground, it has left the building.
                if next.1.0.is_some() && seen.insert(next) {
                    queue.push(next);
                }
            }
        }
        false
    }

    /// The bed of the global cell `(cx, cy)` under a liquid, the natures `WATERA` and `WATERB`:
    /// [`opensacred_rules::spawning::Bed::Water`] with its four first corner heights as its
    /// sector's file has them (`0x47C5B0`), [`opensacred_rules::spawning::Bed::Dry`] for a loaded
    /// non-liquid or drained cell, and [`opensacred_rules::spawning::Bed::Unloaded`] outside the
    /// loaded sectors (docs/decisions/spawning.md, "Crabs and fish by the loaded sectors").
    pub fn liquid_bed(&self, (cx, cy): (i32, i32)) -> opensacred_rules::spawning::Bed {
        let (Ok(x), Ok(y)) = (u32::try_from(cx), u32::try_from(cy)) else {
            return opensacred_rules::spawning::Bed::Unloaded;
        };
        let key = (x, y);
        let Some(cell) = self.cells.get(&key) else {
            return opensacred_rules::spawning::Bed::Unloaded;
        };
        if self.dry(key) {
            return opensacred_rules::spawning::Bed::Dry;
        }
        match cell.bed {
            Some(bed) => opensacred_rules::spawning::Bed::Water(bed),
            None => opensacred_rules::spawning::Bed::Dry,
        }
    }

    /// The liquid material [`liquids::DRAINED`] drained, or filled again: its cells no liquid's
    /// to the beds ([`Self::liquid_bed`], [`Self::liquid_material`]), and their steps sounding
    /// as on a bridge ([`Self::step_nature`]; `0x62B4A1`, `0x63968C`–`0x6397C3`, #3021).
    pub fn drain(&mut self, drained: bool) {
        if self.drained != drained {
            self.drained = drained;
            self.generation = self.generation.wrapping_add(1);
        }
    }

    /// Whether the global cell `key` is a liquid cell of the material drained now.
    fn dry(&self, key: (u32, u32)) -> bool {
        self.drained && self.material(key) == Some(liquids::DRAINED)
    }

    /// The liquid material of the global cell `key` under a liquid, drained or not.
    fn material(&self, key: (u32, u32)) -> Option<u8> {
        let cell = self.cells.get(&key)?;
        cell.bed?;
        let side = u32::try_from(SIDE).ok()?;
        let slots = self.liquids(((key.0 / side), (key.1 / side)))?;
        slots.get(usize::from(cell.nature.checked_sub(9)?)).copied()
    }

    /// The liquid material of the global cell `(cx, cy)` under a liquid: its sector's material of
    /// the cell's slot, `WATERA` the first and `WATERB` the second (docs/02 §5.1); `None` for any
    /// other cell and outside the loaded sectors.
    pub fn liquid_material(&self, (cx, cy): (i32, i32)) -> Option<u8> {
        let key = (u32::try_from(cx).ok()?, u32::try_from(cy).ok()?);
        self.material(key).filter(|_| !self.dry(key))
    }

    /// The liquid materials of a loaded sector's two slots (docs/02 §5.1).
    pub fn liquids(&self, sector: (u32, u32)) -> Option<[u8; 2]> {
        self.liquids.get(&sector).copied()
    }

    /// The nature of the ground's cell at world `(x, z)` (its ground byte's high nibble,
    /// `+0x1F`), which the gust's dust takes its colour by (`twisters`); `None` outside the
    /// loaded sectors.
    pub fn nature(&self, x: f32, z: f32) -> Option<u8> {
        self.cell(x, z).map(|(cell, _, _)| cell.nature)
    }

    /// The nature a creature's step on the cell at world `(x, z)` sounds by, as the client's
    /// `0x639080` gives it to the footstep: `BRIDGE` on a bridge over a liquid ([`bridged`],
    /// laying no water ripples there: docs/decisions/sound.md, "No water ripples on bridges over
    /// water") or on a drained material-13 liquid cell (`dry`), else the cell's own.
    pub fn step_nature(&self, x: f32, z: f32) -> Option<u8> {
        let (cx, cy) = crate::paths::cell_of(x, z);
        let dry = u32::try_from(cx)
            .ok()
            .zip(u32::try_from(cy).ok())
            .is_some_and(|key| self.dry(key));
        self.cell(x, z).map(|(cell, _, _)| {
            if cell.bridged || dry {
                BRIDGE
            } else {
                cell.nature
            }
        })
    }

    /// The height a creature at world `(x, z)` on a level stands at, as the client gives it
    /// (`0x636520`, `0x449950`): the second corner heights of the level's cell there, or of the
    /// ground's where the level's grid has none, interpolated on the triangles of the cell's
    /// centre ([`on_triangles`]), and on a building's floor the floor's height over them
    /// ([`Self::lift`]); `None` outside the loaded sectors.
    pub fn standing(&self, x: f32, z: f32, level: Level) -> Option<f32> {
        let (fx, fz) = (x / iso::CELL, z / iso::CELL);
        let corners = level
            .and_then(|key| self.layers.get(&key))
            .and_then(|layer| layer.spot(crate::paths::cell_of(x, z)))
            .map(|spot| spot.standing)
            .or_else(|| self.cell(x, z).map(|(cell, _, _)| cell.standing))?;
        Some(on_triangles(corners, fx - fx.floor(), fz - fz.floor()) + self.lift(level))
    }

    /// The height of the drawn ground at world `(x, z)`, interpolated between the corners of its
    /// cell (left, top, right, bottom); `None` outside the loaded sectors. A creature stands at
    /// [`Self::standing`] instead.
    pub fn at(&self, x: f32, z: f32) -> Option<f32> {
        let (cell, u, v) = self.cell(x, z)?;
        let [left, top, right, bottom] = cell.heights;
        Some(
            top * (1.0 - u) * (1.0 - v)
                + right * u * (1.0 - v)
                + left * (1.0 - u) * v
                + bottom * u * v,
        )
    }
}

/// The top-left corner of diamond `k` (0..18) in its 256 × 256 sheet: nine rows 25 texels apart,
/// two columns 104 apart, odd rows shifted by 52, a margin of 2 (docs/02 §5.4), as `ground.wesl`
/// finds it.
#[cfg(test)]
fn diamond_origin(k: u32) -> (usize, usize) {
    let (row, column) = (k as usize / 2, k as usize % 2);
    let shift = if row % 2 == 1 { 52 } else { 0 };
    (104 * column + shift + 2, 25 * row)
}

/// Whether pixel `(x, y)` of a diamond's box lies inside the diamond.
#[cfg(test)]
fn inside(x: usize, y: usize) -> bool {
    let dx = (x as f32 + 0.5 - 48.0).abs() / 48.0;
    let dy = (y as f32 + 0.5 - 24.0).abs() / 24.0;
    dx + dy <= 1.0
}

/// A texture that the game reads on the CPU, as the converter writes it: 8-bit RGBA, its texels as
/// the master's (`opensacred_data::texture`).
pub fn read_texture(path: &Path) -> Result<Rgba> {
    let data = files::read(path).with_context(|| format!("reading {}", path.display()))?;
    texture::read(&data).with_context(|| format!("decoding {}", path.display()))
}

/// The tile sheets decoded for the sectors built together, each once: the four sectors in view of
/// a hero that arrives on the overworld take some 400, 170 of them distinct (#1654).
#[derive(Default)]
pub struct Decoded(Mutex<HashMap<u32, Arc<Once>>>);

/// A tile sheet decoded once, by the first build to ask for it; none where it failed.
type Once = OnceLock<Option<Arc<Rgba>>>;

#[cfg(target_arch = "wasm32")]
impl Decoded {
    pub fn pending(&self, sector: &Sector) -> Vec<u32> {
        let (layers, _) = stacks(sector);
        let mut sheets: Vec<_> = layers
            .into_iter()
            .flatten()
            .flat_map(|(art, mask)| std::iter::once(art).chain(mask))
            .map(|tile| tile / DIAMONDS)
            .collect();
        sheets.sort_unstable();
        sheets.dedup();
        if let Ok(mut cache) = self.0.lock() {
            // 256 x 256 RGBA sheets. Keep the cache local to this world.
            if cache.len() > 384 {
                cache.retain(|id, _| sheets.binary_search(id).is_ok());
            }
            sheets.retain(|id| !cache.contains_key(id));
        }
        sheets
    }

    /// Whether every sheet of `todo` can be read without waiting for the network, all of them
    /// asked for.
    #[cfg(target_arch = "wasm32")]
    pub fn ready(&self, dir: &Path, world: &World, todo: &[u32]) -> bool {
        todo.iter().fold(true, |ready, &id| {
            let name = usize::try_from(id).ok().and_then(|id| world.sheets.get(id));
            name.is_none_or(|name| files::ready(dir.join(name))) && ready
        })
    }

    pub fn warm(&self, dir: &Path, world: &World, todo: &mut Vec<u32>) -> Result<bool> {
        let start = web_time::Instant::now();
        while let Some(id) = todo.pop() {
            self.get(id, || {
                let name = world
                    .sheets
                    .get(usize::try_from(id)?)
                    .context("missing tile sheet")?;
                read_texture(&dir.join(name))
            })?;
            if start.elapsed().as_millis() >= 2 {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Decoded {
    /// Sheet `sheet`, which `decode` decodes unless another build has or is decoding it; that
    /// one's build then waits for it.
    fn get(&self, sheet: u32, decode: impl FnOnce() -> Result<Rgba>) -> Result<Arc<Rgba>> {
        let mut cache = self
            .0
            .lock()
            .map_err(|_| anyhow::anyhow!("the tile sheets' lock poisoned"))?;
        // Bound repeated teleports even when no background job gets a turn.
        #[cfg(target_arch = "wasm32")]
        if cache.len() >= 512 && !cache.contains_key(&sheet) {
            cache.retain(|_, cell| {
                cell.get()
                    .and_then(Option::as_ref)
                    .is_some_and(|pixels| Arc::strong_count(pixels) > 1)
            });
            if cache.len() >= 512 {
                cache.clear();
            }
        }
        let cell = cache.entry(sheet).or_default().clone();
        drop(cache);
        let mut failed = None;
        let decoded =
            cell.get_or_init(|| decode().map(Arc::new).map_err(|e| failed = Some(e)).ok());
        match (decoded, failed) {
            (Some(decoded), _) => Ok(Arc::clone(decoded)),
            (None, Some(e)) => Err(e),
            (None, None) => Err(anyhow::anyhow!(
                "tile sheet {sheet} did not decode for another sector"
            )),
        }
    }
}

/// The tile sheets that a sector's slots take their layers from, decoded.
struct Sheets {
    loaded: HashMap<u32, Arc<Rgba>>,
}

impl Sheets {
    /// Decodes the sheets of every layer of `stacks` that `decoded` has not, spread as `spread`
    /// says ([`parallel::map`]): a sector of the overworld takes some 100, which one thread read
    /// and decoded in some 25 ms.
    fn read(
        dir: &Path,
        world: &World,
        stacks: &[Layers],
        spread: Spread,
        decoded: &Decoded,
    ) -> Result<Self> {
        let sheets: BTreeSet<u32> = stacks
            .iter()
            .flatten()
            .flat_map(|&(art, mask)| std::iter::once(art).chain(mask))
            .map(|tile| tile / DIAMONDS)
            .collect();
        let loaded = parallel::map(sheets.into_iter().collect(), spread, |sheet| {
            let image = decoded.get(sheet, || {
                let name = world
                    .sheets
                    .get(usize::try_from(sheet)?)
                    .with_context(|| format!("no tile sheet {sheet}"))?;
                read_texture(&dir.join(name))
            })?;
            Ok((sheet, image))
        });
        Ok(Self {
            loaded: loaded.into_iter().collect::<Result<_>>()?,
        })
    }

    /// The sheets, by number.
    fn into_sorted(self) -> Vec<(u32, Arc<Rgba>)> {
        let mut sheets: Vec<_> = self.loaded.into_iter().collect();
        sheets.sort_unstable_by_key(|&(sheet, _)| sheet);
        sheets
    }
}

/// The layers of a cell: its ground tile, then each overlay's art and mask.
type Layers = Vec<(u32, Option<u32>)>;

fn layers(cell: &Cell) -> Layers {
    std::iter::once((cell.tile, None))
        .chain(cell.overlays.iter().map(|o| (o.art, o.mask)))
        .collect()
}

/// The distinct stacks of layers of a sector's cells in the order the cells first take them, and
/// the stack of every cell.
fn stacks(sector: &Sector) -> (Vec<Layers>, Vec<usize>) {
    let mut stacks: HashMap<Layers, usize> = HashMap::new();
    let mut order: Vec<Layers> = Vec::new();
    let slots = sector
        .cells
        .iter()
        .map(|cell| {
            let key = layers(cell);
            *stacks.entry(key.clone()).or_insert_with(|| {
                order.push(key);
                order.len() - 1
            })
        })
        .collect();
    (order, slots)
}

/// The words a row of the stacks' texture holds ([`encode`], `ground.wesl`).
const STACKS_ROW: usize = 4096;
/// The bits of a layer of the pool, and of a diamond of a sheet, in a stack's word ([`word`]).
const LAYER_BITS: u32 = 10;
const DIAMOND_BITS: u32 = 5;
/// The bit of a word that tells its layer has a mask.
const MASKED: u32 = 1 << 30;

/// A layer of a stack as `ground.wesl` reads it: the pool's layer and the diamond of its art, of
/// its mask, and whether it has one.
fn word(art: u32, mask: Option<u32>, layer_of: &impl Fn(u32) -> u16) -> u32 {
    let tile = |tile: u32| u32::from(layer_of(tile / DIAMONDS)) | (tile % DIAMONDS) << LAYER_BITS;
    let shift = LAYER_BITS + DIAMOND_BITS;
    tile(art) | mask.map_or(0, |mask| tile(mask) << shift | MASKED)
}

/// The stacks of a sector as the words of `ground.wesl`'s texture: each its count of layers,
/// then a word a layer ([`word`]), the sheets' layers in the pool by `layer_of`; and where each
/// stack begins.
fn encode(stacks: &[Layers], layer_of: impl Fn(u32) -> u16) -> (Vec<u32>, Vec<u32>) {
    let mut words = Vec::new();
    let mut starts = Vec::with_capacity(stacks.len());
    for stack in stacks {
        starts.push(u32::try_from(words.len()).unwrap_or(u32::MAX));
        words.push(u32::try_from(stack.len()).unwrap_or(0));
        words.extend(stack.iter().map(|&(art, mask)| word(art, mask, &layer_of)));
    }
    (words, starts)
}

/// The mesh of the cells: a quad per cell over its four corners (left, top, right, bottom), each
/// at its own height, with the corner's light as the vertex colour and its flat screen position
/// in the sector, in pixels, as the texture coordinate (`ground.wesl` finds the cell's slot).
fn mesh(sector: &Sector) -> Mesh {
    let (sx, sy) = (sector.x as f32 * SIDE as f32, sector.y as f32 * SIDE as f32);
    let mut positions = Vec::with_capacity(4 * sector.cells.len());
    let mut uvs = Vec::with_capacity(4 * sector.cells.len());
    let mut colours = Vec::with_capacity(4 * sector.cells.len());
    let mut indices = Vec::with_capacity(6 * sector.cells.len());
    for (index, cell) in sector.cells.iter().enumerate() {
        let (row, column) = ((index / SIDE) as f32, (index % SIDE) as f32);
        // Corners in the order of the cell's heights: left, top, right, bottom, as grid points
        // (column, row) and as offsets of the top corner on screen.
        let corners = [
            ((column, row + 1.0), (-48.0, 24.0)),
            ((column, row), (0.0, 0.0)),
            ((column + 1.0, row), (48.0, 24.0)),
            ((column + 1.0, row + 1.0), (0.0, 48.0)),
        ];
        // The top corner of the cell's diamond on the sector's flat screen.
        let (top_x, top_y) = (48.0 * (column - row), 24.0 * (column + row));
        let first = u32::try_from(positions.len()).unwrap_or(u32::MAX);
        for (k, ((cx, cy), (dx, dy))) in corners.into_iter().enumerate() {
            let point = iso::ground(sx + cx, sy + cy)
                + Vec3::Y * iso::height(f32::from(cell.heights[k]))
                + iso::forward() * iso::GROUND_BEHIND;
            positions.push(point.to_array());
            uvs.push([top_x + dx, top_y + dy]);
            let light = f32::from(cell.light[k]) / 255.0;
            colours.push([light, light, light, 1.0]);
        }
        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

/// Reads the world index, `world/world.ron`.
pub fn read_world(assets: &Path) -> Result<World> {
    let index = assets.join("world").join(opensacred_data::world::INDEX);
    let text =
        files::read_to_string(&index).with_context(|| format!("reading {}", index.display()))?;
    ron::from_str(&text).with_context(|| format!("parsing {}", index.display()))
}

/// Whether [`read_sector`] answers sector `(x, y)` without waiting for the network.
#[cfg(target_arch = "wasm32")]
pub fn sector_ready(assets: &Path, world: &World, (x, y): (u32, u32)) -> bool {
    let entry = world.sectors.iter().find(|s| (s.x, s.y) == (x, y));
    entry.is_none_or(|entry| files::ready(assets.join("world").join(&entry.file)))
}

/// Reads sector `(x, y)`; `None` where the grid has no sector.
pub fn read_sector(assets: &Path, world: &World, (x, y): (u32, u32)) -> Result<Option<Sector>> {
    let Some(entry) = world.sectors.iter().find(|s| (s.x, s.y) == (x, y)) else {
        return Ok(None);
    };
    let path = assets.join("world").join(&entry.file);
    let data = files::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let sector = Sector::decode(&data).with_context(|| format!("decoding {}", path.display()))?;
    Ok(Some(sector))
}

/// The ground of a sector, built off the main thread: its tile sheets decoded, its stacks of
/// layers, the stack of every cell, and the mesh of its cells; and the sheets it has taken of the
/// pool so far ([`Ground::stage`]).
pub struct Ground {
    sheets: Vec<(u32, Arc<Rgba>)>,
    taken: Vec<u32>,
    stacks: Vec<Layers>,
    slots: Vec<usize>,
    mesh: Mesh,
}

impl Ground {
    /// Takes its next sheets of `pool`, ahead of its entities, until the bytes they are to write
    /// reach `budget` and one more; answers the bytes, and whether it took any.
    pub fn stage(&mut self, pool: &mut SheetPool, budget: usize) -> (usize, bool) {
        let mut bytes = 0;
        let mut any = false;
        while self.taken.len() < self.sheets.len() {
            if bytes >= budget {
                return (bytes, true);
            }
            any = true;
            let (sheet, texels) = &self.sheets[self.taken.len()];
            match pool.take(*sheet, texels) {
                Ok((_, written)) => bytes += written,
                Err(e) => error!("tile sheet {sheet}: {e:#}"),
            }
            self.taken.push(*sheet);
        }
        (bytes, any)
    }

    /// The sheets it has taken of the pool, to give back where it never spawns.
    pub fn taken(&self) -> &[u32] {
        &self.taken
    }

    /// A minimal ground carrying `sheets` for tests of staging and release.
    #[cfg(test)]
    pub(crate) fn with_sheets(sheets: Vec<(u32, Arc<Rgba>)>) -> Self {
        Self {
            sheets,
            taken: Vec::new(),
            stacks: Vec::new(),
            slots: Vec::new(),
            mesh: Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            ),
        }
    }
}

/// The ground of a sector: its stacks of layers and their tile sheets, decoded, and the mesh of
/// its cells, spread as `spread` says, its sheets taken from `decoded` ([`Sheets::read`]).
pub fn build(
    assets: &Path,
    world: &World,
    sector: &Sector,
    spread: Spread,
    decoded: &Decoded,
) -> Result<Ground> {
    let (stacks, slots) = stacks(sector);
    let sheets = Sheets::read(&assets.join("world"), world, &stacks, spread, decoded)?;
    Ok(Ground {
        sheets: sheets.into_sorted(),
        taken: Vec::new(),
        stacks,
        slots,
        mesh: mesh(sector),
    })
}

/// The centre of a sector on its ground.
pub fn center(sector: &Sector) -> Vec3 {
    let half = SIDE as f32 / 2.0;
    let cell = &sector.cells[SIDE * SIDE / 2 + SIDE / 2];
    let mean = cell.heights.iter().map(|&h| f32::from(h)).sum::<f32>() / 4.0;
    iso::ground(
        sector.x as f32 * SIDE as f32 + half,
        sector.y as f32 * SIDE as f32 + half,
    ) + Vec3::Y * iso::height(mean)
}

/// Where the hero starts in a sector given by hand (`--sector`): the centre of the walkable cell
/// nearest the sector's centre, at the height a creature stands at there (the mean of the cell's
/// second corner heights, [`Heights::standing`]), or the sector's centre where no cell is
/// walkable.
pub fn start(sector: &Sector) -> Vec3 {
    let middle = SIDE / 2;
    let Some((index, cell)) = sector
        .cells
        .iter()
        .enumerate()
        .filter(|(_, cell)| walkable(cell.flags, cell.ground))
        .min_by_key(|(index, _)| {
            (index % SIDE).abs_diff(middle).pow(2) + (index / SIDE).abs_diff(middle).pow(2)
        })
    else {
        return center(sector);
    };
    let mean = cell.heights2.map(second_height).iter().sum::<f32>() / 4.0;
    iso::ground(
        sector.x as f32 * SIDE as f32 + (index % SIDE) as f32 + 0.5,
        sector.y as f32 * SIDE as f32 + (index / SIDE) as f32 + 0.5,
    ) + Vec3::Y * mean
}

/// The shader of [`GroundMaterial`], embedded in the binary.
const SHADER: &str = "embedded://opensacred_game/ground.wesl";

/// The ground's material, unlit (`ground.wesl`): the sector's ground filtered as one image, each
/// texel composed of the stack of the cell it lies in, its layers read from the pool of tile
/// sheets, so that the cells' edges blend as their insides do (filtering each cell alone left a
/// step at every edge, a grid of diamonds once magnified); the texel as stored, in sRGB values,
/// times the vertex colour, the corners' light, then decoded to linear light. The original
/// multiplies the 8-bit texel by its corners' diffuse colour (docs/02 §5.3); the vertex colour of
/// a `StandardMaterial` multiplies in linear light instead, which leaves shaded ground too light.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GroundMaterial {
    /// The pool of the loaded sectors' tile sheets ([`SheetPool`]).
    #[texture(0, dimension = "2d_array", sample_type = "u_int")]
    sheets: Handle<Image>,
    /// Where the stack of every cell begins in `stacks`, row by row.
    #[texture(1, sample_type = "u_int")]
    cells: Handle<Image>,
    /// The sector's stacks ([`encode`]), [`STACKS_ROW`] words a row.
    #[texture(2, sample_type = "u_int")]
    stacks: Handle<Image>,
}

impl Material for GroundMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// The depth prepass holds the models' depths alone (`models`).
    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The ground's material, its shader and the pool of its tile sheets.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "ground.wesl");
        app.add_plugins((
            MaterialPlugin::<GroundMaterial>::default(),
            crate::sheet_pool::SheetPoolPlugin,
        ))
        .add_observer(give_back);
    }
}

/// The tile sheets that a sector's ground takes of the pool, which it gives back as it goes.
#[derive(Component)]
pub struct PoolSheets(Vec<u32>);

/// Gives a ground's sheets back to the pool as it goes.
fn give_back(
    gone: On<Remove<PoolSheets>>,
    grounds: Query<&PoolSheets>,
    mut pool: ResMut<SheetPool>,
) {
    if let Ok(PoolSheets(sheets)) = grounds.get(gone.entity) {
        for &sheet in sheets {
            pool.release(sheet);
        }
    }
}

/// A texture of 32-bit words, `width` across, of `words`, its last row filled with zeros.
fn words_image(words: &[u32], width: usize) -> Result<Image> {
    let rows = words.len().div_ceil(width).max(1);
    let mut bytes = Vec::with_capacity(4 * width * rows);
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes.resize(4 * width * rows, 0);
    Ok(Image::new(
        Extent3d {
            width: u32::try_from(width)?,
            height: u32::try_from(rows)?,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::R32Uint,
        RenderAssetUsages::RENDER_WORLD,
    ))
}

/// Spawns a ground as an unlit mesh, the tiles carrying their own shading and the corners their
/// light, as in the original, its sheets taken of `pool` where it had not taken them already
/// ([`Ground::stage`]); returns the entities.
pub fn spawn(
    commands: &mut Commands,
    mut ground: Ground,
    pool: &mut SheetPool,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<GroundMaterial>,
) -> Result<Vec<Entity>> {
    ground.stage(pool, usize::MAX);
    let (words, starts) = encode(&ground.stacks, |sheet| pool.layer(sheet).unwrap_or(0));
    let cells: Vec<u32> = ground.slots.iter().map(|&slot| starts[slot]).collect();
    let material = GroundMaterial {
        sheets: pool.image(),
        cells: images.add(words_image(&cells, SIDE)?),
        stacks: images.add(words_image(&words, STACKS_ROW)?),
    };
    Ok(vec![
        commands
            .spawn((
                Mesh3d(meshes.add(ground.mesh)),
                MeshMaterial3d(materials.add(material)),
                PoolSheets(ground.taken),
            ))
            .id(),
    ])
}

#[cfg(test)]
pub(crate) mod tests;
