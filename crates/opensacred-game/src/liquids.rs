//! The surfaces of water, lava and sulphur (docs/re/liquids.md). Nature `0x90` (`WATERA`) takes a
//! sector's first liquid slot, `0xA0` (`WATERB`) its second. Each material is a `texture.pak`
//! frame series (`0x4189DF`): clear waters, translucent `B_WATER` without a second layer
//! (material 13, `+0xD0 = -12`), and opaque `-255` materials (`E_WATER`, lavas, sulphur).
//!
//! As drawn (`0x62DD00`, `0x62E0E2`): each surface lies flat at height 0 over 4 × 4 cells, cycling
//! in `CYCLE_STEPS` half-millisecond steps, with corner alpha from bed depth times `+0xD0`. Clear
//! waters add a 2 × 2 bed layer brighter over deeper beds and gone by night
//! (docs/decisions/drawing.md, "Clear waters' second layer per cell").

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result};
use bevy::asset::RenderAssetUsages;
use bevy::color::ColorToComponents;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::{
    AlphaMode, App, AssetServer, Assets, Color, Commands, Component, DetectChangesMut, Entity,
    Handle, Image, IntoScheduleConfigs, Mesh, Mesh3d, MeshMaterial3d, OnExit, Plugin, Query, Res,
    ResMut, Resource, StandardMaterial, Time, Update, Visibility, With, Without, default,
};
use opensacred_data::world::{Cell, SIDE, Sector};

use crate::fixed_step::LoadTracked as _;

use crate::blended::{self, Layer, Sorted};
use crate::daynight::{self, Clock};
use crate::files;
use crate::iso;

/// A liquid material of the original's table.
struct Material {
    /// The frames' name in `texture.pak`, lower case, before the frame's two digits.
    series: &'static str,
    frames: usize,
    /// The int at `+0xD0` of the original's record: a corner of the surface takes an alpha of
    /// its bed's height times it, held to 0…255 (`0x62DD00`). −12 for most waters, opaque from a
    /// bed 22 pixels deep; −255 for the lavas, the sulphur and the swamp's water, opaque over any
    /// bed below 0.
    depth_alpha: i32,
    /// The byte at `+0xCC`: the clear waters, which have the second layer.
    clear: bool,
}

/// The original's 14 liquid materials, in its order (`0x4189DF`); a sector names two of them.
const MATERIALS: [Material; 14] = [
    material("b_water", 50, -12, true),
    material("b_water", 50, -12, true),
    material("c_water", 50, -12, true),
    material("d_water", 50, -12, true),
    material("a_lava", 50, -255, false),
    material("b_lava", 50, -255, false),
    material("c_lava", 20, -255, false),
    material("a_schwefel", 20, -255, false),
    material("d_lava", 50, -255, false),
    material("e_water", 50, -255, false),
    material("f_water", 50, -24, true),
    material("g_water", 50, -12, true),
    material("e_lava", 50, -255, false),
    material("b_water", 50, -12, false),
];

const fn material(series: &'static str, frames: usize, depth_alpha: i32, clear: bool) -> Material {
    Material {
        series,
        frames,
        depth_alpha,
        clear,
    }
}

/// The alpha of a surface's corner over a bed `height` pixels high, of `material`, out of 1.
fn corner_alpha(material: &Material, height: i8) -> f32 {
    let alpha = (i32::from(height) * material.depth_alpha).clamp(0, 255);
    f32::from(u8::try_from(alpha).unwrap_or(u8::MAX)) / 255.0
}

/// The second layer's grey at a corner over a bed `height` pixels high, out of 255: eight times
/// the bed's depth, held to 0…255 (`0x62DD00`), 80 over a bed at −10 and white from −32 down.
fn bed_grey(height: i8) -> u8 {
    u8::try_from((-8 * i32::from(height)).clamp(0, 255)).unwrap_or(u8::MAX)
}

/// What the night leaves of the second layer at a minute of the day, out of 1: its corners'
/// grey times `255 − N`, over 256 (`>> 8`), so that it goes over the dusk.
fn bed_light(minutes: f64) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a share of 0 to 255, out of 256"
    )]
    let light = ((255.0 - daynight::level(minutes)) / 256.0) as f32;
    light
}

/// Ground natures (the high nibble of a cell's ground byte) of the two liquid slots.
const SLOTS: [u8; 2] = [0x9, 0xA];
/// The original's cycle of the frames (`0x62DD00`): `(ms >> 1) & 0x3FF`, 1,024 steps of 2 ms
/// each.
const CYCLE_STEPS: u128 = 1024;
/// Cells a frame spans along each axis of the grid.
const FRAME_CELLS: f32 = 4.0;
/// Cells a frame of the second layer spans: its template steps by 0.5 (`0x624CA2`).
const BED_CELLS: f32 = 2.0;
/// How far back along the line of sight the surfaces lie: in front of the ground and of the
/// miniatures of the liquid cells, which the original draws before them, behind the underlays
/// of list 0, which it draws after them (`0x62AE90`, docs/re/drawing.md). The margins hold
/// across the tallest of those miniatures (`statics::UNDER_LIQUIDS_BACK`) and the underlays of
/// list 0 beside the water, up to 124 pixels below their cell's centre, which the surface's
/// slope brings 170 units nearer: a surface at height 0 lies nearer than one at its bed's
/// height, and 150 units further back than before keeps every margin that held over the bed
/// (counted on the sector files 2026-10-19, #103).
pub const BACK: f32 = 4_450.0;
/// Cells per side of a surface's mesh: a sector's liquid is cut into pieces so that each sorts
/// within the liquids' layer (`blended::Layer::Liquids`) by its own depth, not by the middle of a
/// whole sector.
const CHUNK: usize = 16;

/// The liquids of a sector, built off the main thread: the surfaces' meshes and the clear
/// waters' second layer's, by material, and the middles of its cells of deep lava, whence the lava
/// bursts (`lava_bursts`).
pub struct Surfaces {
    surfaces: Vec<(u8, Mesh)>,
    beds: Vec<(u8, Mesh)>,
    vents: Vec<bevy::math::Vec3>,
}

/// A mesh being built.
#[derive(Default)]
struct Piece {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// Whether the liquid material `material` is a clear water (`+0xCC`), whose cells gate and centre
/// the water's ambient loops (`0x62DD00`, `0x62E093`; `ambience::waters_seen`), while the loop
/// count includes every liquid material.
pub fn clear(material: u8) -> bool {
    MATERIALS
        .get(usize::from(material))
        .is_some_and(|material| material.clear)
}

/// Whether `cell` lies under a liquid, of either slot.
pub fn liquid(cell: &Cell) -> bool {
    SLOTS.contains(&(cell.ground >> 4))
}

/// The liquid material that the pump of main quest 65 drains (`B_WATER` without its second
/// layer), in the sectors 55,20, 29,72 and 30,72 alone, and the building whose state 2 drains it,
/// at (3563, 1336), the gate of 55,20 that `SwitchPump65` gives it (`0x62B4A1`–`0x62B550`;
/// docs/re/drawing.md, "The drained cells"; #3021).
pub const DRAINED: u8 = 13;
pub const PUMP_GATE: crate::buildings::Anchor = (3563, 1336);
const PUMPED: u8 = 2;

/// Whether the material [`DRAINED`] is drained now, which newly built sectors read for their
/// miniatures ([`is_drained`]).
static DRAINED_NOW: AtomicBool = AtomicBool::new(false);

/// Whether `cell` of `sector` is a liquid cell of the drainable material [`DRAINED`]
/// (`0x62B4A1`–`0x62B550`; docs/re/drawing.md, "The drained cells").
pub fn drains_material(sector: &Sector, cell: &Cell) -> bool {
    liquid(cell) && material_of(sector, cell) == Some(DRAINED)
}

/// Whether the material [`DRAINED`] is currently drained.
pub fn is_drained() -> bool {
    DRAINED_NOW.load(Ordering::Relaxed)
}

/// The liquid material of `cell` of `sector`, by its slot: its nature `WATERA` the first and
/// `WATERB` the second (docs/02 §5.1).
fn material_of(sector: &Sector, cell: &Cell) -> Option<u8> {
    let slot = SLOTS
        .iter()
        .position(|&nature| nature == cell.ground >> 4)?;
    sector.liquids.get(slot).copied()
}

/// A surface, second layer, or wet underwater miniature batch of the material [`DRAINED`], hidden
/// while it is drained (`0x62B4A1`–`0x62B550`).
#[derive(Component)]
pub struct Drains;

/// A dry list-0 miniature batch of the material [`DRAINED`], shown only while it is drained
/// (`0x62B4A1`–`0x62B550`, `0x62BB09`; docs/re/drawing.md, "The liquid cells").
#[derive(Component)]
pub struct Drained;

/// Drains the material [`DRAINED`] while the gate [`PUMP_GATE`] has the state 2, and fills it
/// again where it has not: its surfaces and wet underwater miniatures hidden, its dry list-0
/// miniatures shown, and its cells no liquid's to the beds, the water's sound and the steps
/// (`terrain::Heights::drain`).
fn drain(
    buildings: Option<Res<crate::buildings::Buildings>>,
    mut heights: ResMut<crate::terrain::Heights>,
    mut wet_meshes: Query<&mut Visibility, (With<Drains>, Without<Drained>)>,
    mut dry_meshes: Query<&mut Visibility, (With<Drained>, Without<Drains>)>,
) {
    let drained = buildings.is_some_and(|buildings| buildings.state(PUMP_GATE) == PUMPED);
    if DRAINED_NOW.swap(drained, Ordering::Relaxed) != drained {
        bevy::log::info!("liquids: the material {DRAINED} drained {drained}");
    }
    heights.drain(drained);
    let (wet_vis, dry_vis) = if drained {
        (Visibility::Hidden, Visibility::Inherited)
    } else {
        (Visibility::Inherited, Visibility::Hidden)
    };
    for mut shown in &mut wet_meshes {
        shown.set_if_neq(wet_vis);
    }
    for mut shown in &mut dry_meshes {
        shown.set_if_neq(dry_vis);
    }
}

/// Resets [`DRAINED_NOW`] when leaving play so a subsequent new game starts wet.
fn leave() {
    DRAINED_NOW.store(false, Ordering::Relaxed);
}

/// Builds the surfaces of `sector`'s liquid cells, and the second layer of its clear waters.
pub fn build(sector: &Sector) -> Surfaces {
    let (sx, sy) = (sector.x as usize * SIDE, sector.y as usize * SIDE);
    let mut surfaces = Vec::new();
    let mut beds = Vec::new();
    let mut vents = Vec::new();
    for (slot, nature) in SLOTS.into_iter().enumerate() {
        let material = sector.liquids[slot];
        let Some(spec) = MATERIALS.get(usize::from(material)) else {
            continue;
        };
        vents.extend(
            deep_lava(sector, nature, material)
                .map(|(x, y)| iso::ground((sx + x) as f32 + 0.5, (sy + y) as f32 + 0.5)),
        );
        let mut pieces: HashMap<(usize, usize), Piece> = HashMap::new();
        let mut bed_pieces: HashMap<(usize, usize), Piece> = HashMap::new();
        for (index, cell) in sector.cells.iter().enumerate() {
            if cell.ground >> 4 != nature {
                continue;
            }
            let (row, column) = (index / SIDE, index % SIDE);
            if spec.clear {
                bed(
                    bed_pieces.entry((row / CHUNK, column / CHUNK)).or_default(),
                    cell,
                    (sx + column, sy + row),
                );
            }
            let piece = pieces.entry((row / CHUNK, column / CHUNK)).or_default();
            let Piece {
                positions,
                uvs,
                colours,
                indices,
            } = piece;
            // Left, top, right, bottom as grid points (row, column).
            let corners = [
                (row + 1, column),
                (row, column),
                (row, column + 1),
                (row + 1, column + 1),
            ];
            let Ok(first) = u32::try_from(positions.len()) else {
                break;
            };
            for (k, (r, c)) in corners.into_iter().enumerate() {
                let (gx, gy) = ((sx + c) as f32, (sy + r) as f32);
                // Flat at height 0: the original's corners are the cell's diamond on the screen,
                // without the bed's heights (`0x62DD00`).
                let point = iso::ground(gx, gy) + iso::forward() * BACK;
                positions.push(point.to_array());
                // A frame spans 4 × 4 cells with sector column `cx` -> `u` and row `cy` -> `v`
                // (`0x624A00`, `0x62DD00`).
                uvs.push([gx / FRAME_CELLS, gy / FRAME_CELLS]);
                colours.push([1.0, 1.0, 1.0, corner_alpha(spec, cell.heights[k])]);
            }
            // The original's strip: left, top, bottom, right, split along the top and bottom
            // corners, which the alphas run across.
            indices.extend([first, first + 1, first + 3, first + 1, first + 2, first + 3]);
        }
        surfaces.extend(meshes(pieces).into_iter().map(|mesh| (material, mesh)));
        beds.extend(meshes(bed_pieces).into_iter().map(|mesh| (material, mesh)));
    }
    Surfaces {
        surfaces,
        beds,
        vents,
    }
}

/// The cells of `sector` of the nature `nature` and its slot's material `material` whose lava is
/// deep (`opensacred_rules::particles::deep_lava`) and whose eight neighbours are liquid
/// (`0x62B6FE`), as `(column, row)`; a cell on the sector's edge, whose neighbours lie in another,
/// is left out (docs/decisions/drawing.md, "Lava bursts away from a sector's edge").
fn deep_lava(sector: &Sector, nature: u8, material: u8) -> impl Iterator<Item = (usize, usize)> {
    let at = move |column: usize, row: usize| sector.cells.get(row * SIDE + column);
    (1..SIDE - 1)
        .flat_map(move |row| (1..SIDE - 1).map(move |column| (column, row)))
        .filter(move |&(column, row)| {
            at(column, row).is_some_and(|cell| {
                cell.ground >> 4 == nature
                    && opensacred_rules::particles::deep_lava(material, cell.heights)
            }) && (row - 1..=row + 1)
                .all(|r| (column - 1..=column + 1).all(|c| at(c, r).is_some_and(liquid)))
        })
}

/// Adds the second layer of the clear water's cell at global `(x, y)` to `piece`: the cell's
/// ground quad on its bed, with its heights, as the original draws it (`0x62DD00`), each corner
/// as grey as the bed is deep there, the frame mapped over 2 × 2 cells. Each corner lies on the
/// screen where the bed's corner does, at the depth of the surface there, so that it lies over
/// and under what the surface does.
fn bed(piece: &mut Piece, cell: &Cell, (x, y): (usize, usize)) {
    let Ok(first) = u32::try_from(piece.positions.len()) else {
        return;
    };
    // Left, top, right, bottom as grid points (x, y), the order of the cell's heights.
    let corners = [(x, y + 1), (x, y), (x + 1, y), (x + 1, y + 1)];
    for (k, (gx, gy)) in corners.into_iter().enumerate() {
        let (gx, gy) = (gx as f32, gy as f32);
        let height = cell.heights[k];
        // A pixel of height lifts a point as far on the screen as a 48th of a cell back along
        // both axes of the grid does on the ground.
        let back = f32::from(height) / 48.0;
        let point = iso::ground(gx - back, gy - back) + iso::forward() * BACK;
        piece.positions.push(point.to_array());
        piece.uvs.push([gx / BED_CELLS, gy / BED_CELLS]);
        // The original's grey multiplies the frame's 8-bit values; the material multiplies in
        // linear light, and the frame holds sRGB values (`srgb`).
        let grey = bed_grey(height);
        piece
            .colours
            .push(Color::srgb_u8(grey, grey, grey).to_linear().to_f32_array());
    }
    // The ground's quad, split along its left and right corners (`terrain`).
    piece
        .indices
        .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}

/// The meshes of `pieces`, in the order of their keys.
fn meshes(mut pieces: HashMap<(usize, usize), Piece>) -> Vec<Mesh> {
    let mut keys: Vec<_> = pieces.keys().copied().collect();
    keys.sort_unstable();
    let mut meshes = Vec::new();
    for key in keys {
        let Some(piece) = pieces.remove(&key) else {
            continue;
        };
        let normals = vec![[0.0, 1.0, 0.0]; piece.positions.len()];
        meshes.push(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, piece.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, piece.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, piece.colours)
            .with_inserted_indices(Indices::U32(piece.indices)),
        );
    }
    meshes
}

/// A material's frames, the one material that shows them on every surface, and the one of the
/// second layer, for a clear water.
struct Animated {
    frames: Vec<Handle<Image>>,
    material: Handle<Sorted>,
    bed: Option<Handle<Sorted>>,
}

/// The frames of every liquid material, loaded when a surface first needs them.
#[derive(Resource, Default)]
pub struct Liquids {
    /// The frame files of each series, relative to the asset directory, in order.
    files: HashMap<&'static str, Vec<String>>,
    animated: HashMap<u8, Animated>,
}

impl Liquids {
    /// Finds the frames of every series among the converted textures (`textures/texture`).
    pub fn read(assets: &Path) -> Result<Self> {
        let dir = assets.join("textures").join("texture");
        let mut found: HashMap<&'static str, Vec<(usize, String)>> = HashMap::new();
        let entries =
            files::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))?;
        for path in entries {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            // `01073-b_water00.ktx2`.
            let Some((_, rest)) = name.split_once('-') else {
                continue;
            };
            let Some(stem) = rest
                .strip_suffix(opensacred_data::texture::EXTENSION)
                .and_then(|rest| rest.strip_suffix('.'))
            else {
                continue;
            };
            let Some(split) = stem.len().checked_sub(2) else {
                continue;
            };
            let (series, frame) = stem.split_at(split);
            let Ok(frame) = frame.parse::<usize>() else {
                continue;
            };
            if let Some(m) = MATERIALS.iter().find(|m| m.series == series) {
                found
                    .entry(m.series)
                    .or_default()
                    .push((frame, format!("textures/texture/{name}")));
            }
        }
        let files = found
            .into_iter()
            .map(|(series, mut frames)| {
                frames.sort();
                (series, frames.into_iter().map(|(_, file)| file).collect())
            })
            .collect();
        Ok(Self {
            files,
            animated: HashMap::new(),
        })
    }

    /// The materials of liquid `material`, the surfaces' and the second layer's, its frames
    /// loaded on first use, with the second layer's initial light taken from `clock` (or white
    /// when `clock` is absent, as in synthetic scene tests).
    fn material(
        &mut self,
        material: u8,
        assets: &AssetServer,
        materials: &mut Assets<Sorted>,
        clock: Option<&Clock>,
    ) -> Option<&Animated> {
        if self.animated.contains_key(&material) {
            return self.animated.get(&material);
        }
        let spec = MATERIALS.get(usize::from(material))?;
        let files = self.files.get(spec.series)?;
        let frames: Vec<Handle<Image>> = files
            .iter()
            .take(spec.frames)
            .map(|file| {
                assets
                    .load_tracked_builder()
                    .with_settings(|settings: &mut ImageLoaderSettings| {
                        settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                            address_mode_u: ImageAddressMode::Repeat,
                            address_mode_v: ImageAddressMode::Repeat,
                            ..ImageSamplerDescriptor::linear()
                        });
                    })
                    .load(file.clone())
            })
            .collect();
        let handle = materials.add(blended::sorted(
            StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: frames.first().cloned(),
                unlit: true,
                cull_mode: None,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            Layer::Liquids,
        ));
        // Added to the frame (`ONE`, `ONE`), filtered linearly.
        let bed_color = clock.map_or(Color::WHITE, |clock| {
            let light = bed_light(clock.minutes());
            Color::srgb(light, light, light)
        });
        let bed = spec.clear.then(|| {
            materials.add(blended::sorted(
                StandardMaterial {
                    base_color: bed_color,
                    base_color_texture: frames.first().cloned(),
                    unlit: true,
                    cull_mode: None,
                    alpha_mode: AlphaMode::Add,
                    ..default()
                },
                Layer::LiquidBeds,
            ))
        });
        self.animated.insert(
            material,
            Animated {
                frames,
                material: handle,
                bed,
            },
        );
        self.animated.get(&material)
    }
}

/// Spawns a sector's liquid surfaces with initial bed visibility from `detail`, initial drained
/// surface visibility from [`is_drained`], and initial bed light from `clock`; returns the
/// entities.
#[expect(
    clippy::too_many_arguments,
    reason = "spawning liquid meshes takes ECS commands, assets and initial detail/clock state"
)]
pub fn spawn(
    commands: &mut Commands,
    surfaces: Surfaces,
    liquids: &mut Liquids,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<Sorted>,
    detail: u8,
    clock: Option<&Clock>,
) -> Vec<Entity> {
    let mut entities = Vec::new();
    if !surfaces.vents.is_empty() {
        entities.push(
            commands
                .spawn(crate::lava_bursts::Vents(surfaces.vents))
                .id(),
        );
    }
    let bed_vis = if detail == 2 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let drains_vis = if is_drained() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    let all = surfaces
        .surfaces
        .into_iter()
        .map(|(material, mesh)| (material, mesh, false))
        .chain(
            surfaces
                .beds
                .into_iter()
                .map(|(material, mesh)| (material, mesh, true)),
        );
    for (material, mesh, bed) in all {
        let Some(animated) = liquids.material(material, assets, materials, clock) else {
            continue;
        };
        let handle = if bed {
            animated.bed.clone()
        } else {
            Some(animated.material.clone())
        };
        let Some(handle) = handle else {
            continue;
        };
        let mut entity = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(handle)));
        if bed {
            entity.insert((Bed, bed_vis));
        }
        if material == DRAINED {
            entity.insert((Drains, drains_vis));
        }
        entities.push(entity.id());
    }
    entities
}

/// A clear water's second layer, drawn at the options' highest detail alone (docs/re/liquids.md).
#[derive(Component)]
pub struct Bed;

/// Shows the clear waters' second layers at the detail 2 and hides them below it.
pub fn beds(
    settings: Option<Res<crate::settings::Settings>>,
    mut beds: Query<&mut Visibility, With<Bed>>,
) {
    let wanted = if crate::settings::detail(settings.as_deref()) == 2 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut beds {
        visibility.set_if_neq(wanted);
    }
}

/// The frame of `count` to show at `ms` milliseconds (`0x62DD00`, `0x890710`, `0x84A1F4`;
/// docs/re/liquids.md, "Frames over time"): `(((ms >> 1) & 0x3FF) * count) / 1024`.
fn frame_at(ms: u128, count: usize) -> Option<usize> {
    let count = u128::try_from(count).ok()?;
    let phase = (ms >> 1) % CYCLE_STEPS;
    usize::try_from(phase * count / CYCLE_STEPS).ok()
}

/// Shows each material's frame of the moment, once it has loaded, on its surfaces and its
/// second layer: a material whose texture is not loaded is not drawn at all. The second layer
/// always takes the night's share by the clock (even while the target frame image is loading),
/// and frames advance on virtual time (docs/decisions/drawing.md, "Liquids pause with the game").
pub fn animate(
    time: Res<Time>,
    clock: Option<Res<Clock>>,
    liquids: Res<Liquids>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<Sorted>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    // The animation stands on its first frame at the options' lowest detail.
    let ms = if crate::settings::detail(settings.as_deref()) == 0 {
        0
    } else {
        time.elapsed().as_millis()
    };
    let light = bed_light(clock.map_or(0.0, |clock| clock.minutes()));
    let light = Color::srgb(light, light, light);
    for animated in liquids.animated.values() {
        let frame = frame_at(ms, animated.frames.len())
            .and_then(|i| animated.frames.get(i))
            .filter(|frame| images.contains(*frame));
        if let Some(frame) = frame
            && let Some(material) = materials.get(&animated.material)
            && material.base.base_color_texture.as_ref() != Some(frame)
            && let Some(mut material) = materials.get_mut(&animated.material)
        {
            material.base.base_color_texture = Some(frame.clone());
        }
        let Some(handle) = animated.bed.as_ref() else {
            continue;
        };
        let Some(material) = materials.get(handle) else {
            continue;
        };
        let texture_differs = frame.is_some() && material.base.base_color_texture.as_ref() != frame;
        if !texture_differs && material.base.base_color == light {
            continue;
        }
        if let Some(mut material) = materials.get_mut(handle) {
            if let Some(frame) = frame {
                material.base.base_color_texture = Some(frame.clone());
            }
            material.base.base_color = light;
        }
    }
}

/// The liquids' frames.
pub struct LiquidsPlugin;

impl Plugin for LiquidsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (animate, beds, drain)
                .in_set(crate::frame::Playing)
                .after(crate::frame::Step::Sectors),
        )
        .add_systems(OnExit(crate::game::AppState::InGame), leave);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Vec2, Vec3};

    use super::*;

    #[test]
    fn a_liquid_is_as_opaque_as_its_bed_is_deep() {
        let (water, f_water, lava) = (&MATERIALS[0], &MATERIALS[10], &MATERIALS[4]);
        let alpha = |m, h| (corner_alpha(m, h) * 255.0).round();
        // `B_WATER`: clear over a bed at 0 or above, 60, 120, 180 at −5, −10, −15, opaque from −22.
        assert_eq!(
            [0, 5, -5, -10, -15, -22, -30].map(|h| alpha(water, h)),
            [0.0, 0.0, 60.0, 120.0, 180.0, 255.0, 255.0]
        );
        // `F_WATER` twice as fast, a lava opaque over any bed below 0.
        assert_eq!(alpha(f_water, -5), 120.0);
        assert_eq!([0, -1, -30].map(|h| alpha(lava, h)), [0.0, 255.0, 255.0]);
    }

    #[test]
    fn a_surface_lies_flat_over_its_bed() {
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
        // A `B_WATER` cell over a bed sloping from 0 at the left to −20 at the right.
        cells[2 * SIDE + 3] = cell(0x90, [0, -10, -20, -10]);
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0, 4],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let Surfaces { surfaces, beds, .. } = build(&sector);
        let [(0, mesh)] = &surfaces[..] else {
            panic!("one surface of material 0");
        };
        assert_eq!(beds.len(), 1, "a second layer under the clear water");
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        // Every corner at height 0, the surface's depth behind it.
        let lifted = iso::forward() * BACK;
        for p in positions {
            assert!((p[1] - lifted.y).abs() < 1e-3, "{p:?}");
        }
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(colours)) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("colours");
        };
        let alphas: Vec<f32> = colours.iter().map(|c| (c[3] * 255.0).round()).collect();
        assert_eq!(alphas, [0.0, 120.0, 240.0, 120.0]);
    }

    #[test]
    fn a_deep_lava_amid_liquid_is_a_vent() {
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
        // A 3 × 3 pool of the second slot's `A_LAVA`, deep but at one corner of its middle's
        // neighbour, and another of the first slot's water.
        for (row, column) in (4..7).flat_map(|row| (4..7).map(move |column| (row, column))) {
            cells[row * SIDE + column] = cell(0xA0, [-10; 4]);
            cells[row * SIDE + column + 10] = cell(0x90, [-10; 4]);
        }
        cells[4 * SIDE + 4] = cell(0xA0, [-10, -10, -1, -10]);
        let sector = Sector {
            x: 1,
            y: 0,
            id: 0,
            liquids: [0, 4],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let Surfaces { vents, .. } = build(&sector);
        assert_eq!(vents, [iso::ground((SIDE + 5) as f32 + 0.5, 5.5)]);
    }

    #[test]
    fn the_second_layer_is_as_bright_as_the_bed_is_deep() {
        // 80 over a bed at −10, white from −32 down, none over a bed at 0 or above.
        assert_eq!(
            [5, 0, -1, -10, -31, -32, -60].map(bed_grey),
            [0, 0, 8, 80, 248, 255, 255]
        );
        // All of it by day, none by night.
        assert!((bed_light(12.0 * 60.0) - 255.0 / 256.0).abs() < 1e-6);
        assert_eq!(bed_light(0.0), 0.0);
    }

    #[test]
    fn the_second_layer_lies_on_the_bed_at_the_surfaces_depth() {
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0, -10, -20, -10],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x90,
        };
        let mut piece = Piece::default();
        bed(&mut piece, &cell, (3, 2));
        // On the screen, each corner as far below the surface's as the bed is deep, at the depth
        // of the surface's plane there.
        let screen =
            |p: Vec3| Vec2::new(p.dot(iso::right()), -p.dot(iso::up())) * iso::PIXELS_PER_UNIT;
        let corners = [(3.0, 3.0), (3.0, 2.0), (4.0, 2.0), (4.0, 3.0)];
        for ((gx, gy), (position, height)) in corners
            .into_iter()
            .zip(piece.positions.iter().zip(cell.heights))
        {
            let position = Vec3::from_array(*position);
            let flat = iso::ground(gx, gy) + iso::forward() * BACK;
            let shift = screen(position) - screen(flat);
            assert!(
                (shift - Vec2::new(0.0, -f32::from(height))).length() < 1e-2,
                "{shift}"
            );
            assert!((position.y - flat.y).abs() < 1e-3, "{position}");
        }
        assert_eq!(piece.uvs[1], [1.5, 1.0]);
    }

    #[test]
    fn only_the_clear_waters_have_the_second_layer() {
        let clear: Vec<usize> = (0..MATERIALS.len())
            .filter(|&m| MATERIALS[m].clear)
            .collect();
        assert_eq!(clear, [0, 1, 2, 3, 10, 11]);
    }

    #[test]
    fn every_material_runs_through_its_frames_in_two_seconds() {
        assert_eq!(frame_at(0, 50), Some(0));
        assert_eq!(frame_at(41, 50), Some(0));
        assert_eq!(frame_at(42, 50), Some(1));
        assert_eq!(frame_at(2047, 50), Some(49));
        assert_eq!(frame_at(2048, 50), Some(0));
        // 20 frames take as long as 50, stepping on halved milliseconds.
        assert_eq!(frame_at(103, 20), Some(0));
        assert_eq!(frame_at(104, 20), Some(1));
        assert_eq!(frame_at(1024, 20), Some(10));
        assert_eq!(frame_at(1024, 50), Some(25));
        for count in [20_usize, 50] {
            for ms in 0..2048_u128 {
                let expected = usize::try_from(((ms >> 1) & 0x3FF) * count as u128 / 1024).unwrap();
                assert_eq!(frame_at(ms, count), Some(expected), "ms={ms} count={count}");
            }
        }
    }

    #[test]
    fn drain_updates_wet_and_dry_meshes_live_and_resets_on_game_exit() {
        // docs/re/drawing.md, "The liquid cells" (`0x62B4A1`–`0x62B550`, `0x62BB09`): toggling
        // building `(3563, 1336)` state 1 -> 2 flips already-spawned wet/dry meshes immediately,
        // and exiting `AppState::InGame` resets `DRAINED_NOW` so `is_drained()` is `false` again.
        use bevy::prelude::{MinimalPlugins, NextState};
        use bevy::state::app::AppExtStates;
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x90,
        };
        let sector = Sector {
            x: 29,
            y: 72,
            id: 0,
            liquids: [DRAINED, 0],
            cells: vec![cell.clone()],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(crate::game::AppState::InGame)
            .init_resource::<crate::buildings::Buildings>()
            .init_resource::<crate::terrain::Heights>()
            .add_systems(
                Update,
                drain.run_if(bevy::state::condition::in_state(
                    crate::game::AppState::InGame,
                )),
            )
            .add_systems(OnExit(crate::game::AppState::InGame), leave);

        let wet_mesh = app.world_mut().spawn((Drains, Visibility::Inherited)).id();
        let dry_mesh = app.world_mut().spawn((Drained, Visibility::Hidden)).id();

        app.update();
        assert!(drains_material(&sector, &cell));
        assert!(!is_drained());
        assert_eq!(
            app.world().get::<Visibility>(wet_mesh).copied(),
            Some(Visibility::Inherited)
        );
        assert_eq!(
            app.world().get::<Visibility>(dry_mesh).copied(),
            Some(Visibility::Hidden)
        );

        // Drain the basin live while meshes are already loaded.
        app.world_mut()
            .insert_resource(crate::buildings::Buildings::inside(PUMP_GATE, 1));
        app.update();
        assert!(is_drained());
        assert_eq!(
            app.world().get::<Visibility>(wet_mesh).copied(),
            Some(Visibility::Hidden)
        );
        assert_eq!(
            app.world().get::<Visibility>(dry_mesh).copied(),
            Some(Visibility::Inherited)
        );

        // Exit play: `DRAINED_NOW` resets so a subsequent game starts wet.
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::Menu);
        app.update();
        assert!(!is_drained());
    }

    #[test]
    fn waiting_pump_state_drains_material_13_when_sector_55_20_is_unloaded() {
        use bevy::prelude::{MinimalPlugins, NextState};
        use bevy::state::app::AppExtStates;
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x90,
        };
        let sector = Sector {
            x: 29,
            y: 72,
            id: 0,
            liquids: [DRAINED, 0],
            cells: vec![cell; SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let mut heights = crate::terrain::Heights::default();
        heights.add(&sector);

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            crate::frame::FramePlugin,
            crate::buildings::BuildingsPlugin,
        ))
        .insert_state(crate::game::AppState::InGame)
        .insert_resource(heights)
        .insert_resource(crate::scripts::BuildingStates(vec![((3563, 1336), 2)]))
        .add_systems(
            Update,
            drain
                .in_set(crate::frame::Playing)
                .after(crate::frame::Step::Buildings),
        )
        .add_systems(OnExit(crate::game::AppState::InGame), leave);

        let wet_mesh = app.world_mut().spawn((Drains, Visibility::Inherited)).id();
        let dry_mesh = app.world_mut().spawn((Drained, Visibility::Hidden)).id();

        app.update();
        assert!(is_drained());
        assert!(
            app.world()
                .resource::<crate::terrain::Heights>()
                .liquid_material((29 * 64, 72 * 64))
                .is_none()
        );
        assert_eq!(
            app.world().get::<Visibility>(wet_mesh).copied(),
            Some(Visibility::Hidden)
        );
        assert_eq!(
            app.world().get::<Visibility>(dry_mesh).copied(),
            Some(Visibility::Inherited)
        );

        // Restoring a save with `(3563, 1336)` in `waiting` alone also keeps material 13 drained.
        app.world_mut()
            .resource_mut::<crate::buildings::Buildings>()
            .again(crate::buildings::SavedBuildings {
                states: Vec::new(),
                waiting: vec![((3563, 1336), 2)],
            });
        app.update();
        assert!(is_drained());

        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::Menu);
        app.update();
        assert!(!is_drained());
    }

    #[test]
    fn newly_streamed_sectors_apply_bed_visibility_drain_and_night_light_on_same_frame() {
        use std::time::Duration;

        use bevy::asset::AssetPlugin;
        use bevy::prelude::{AppExtStates, AssetApp, MinimalPlugins, NextState};

        let make_liquids = |images: &mut Assets<Image>, materials: &mut Assets<Sorted>| {
            let loaded_frame = images.add(Image::default());
            let mut frames_0 = vec![Handle::default(); 50];
            frames_0[0] = loaded_frame.clone();
            let surf_0 = materials.add(blended::sorted(
                StandardMaterial {
                    base_color: Color::WHITE,
                    base_color_texture: Some(loaded_frame.clone()),
                    ..default()
                },
                Layer::Liquids,
            ));
            let bed_0 = materials.add(blended::sorted(
                StandardMaterial {
                    base_color: Color::WHITE,
                    base_color_texture: Some(loaded_frame.clone()),
                    ..default()
                },
                Layer::LiquidBeds,
            ));
            let surf_13 = materials.add(blended::sorted(
                StandardMaterial {
                    base_color: Color::WHITE,
                    base_color_texture: Some(loaded_frame),
                    ..default()
                },
                Layer::Liquids,
            ));
            let mut liquids = Liquids::default();
            liquids.animated.insert(
                0,
                Animated {
                    frames: frames_0,
                    material: surf_0,
                    bed: Some(bed_0.clone()),
                },
            );
            liquids.animated.insert(
                DRAINED,
                Animated {
                    frames: Vec::new(),
                    material: surf_13,
                    bed: None,
                },
            );
            (liquids, bed_0)
        };

        let make_surfaces = || {
            let mut cells = vec![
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
            ];
            cells[0].ground = 0x90;
            cells[0].heights = [-10; 4];
            cells[1].ground = 0xA0;
            cells[1].heights = [-10; 4];
            build(&Sector {
                x: 29,
                y: 72,
                id: 0,
                liquids: [0, DRAINED],
                cells,
                statics: Vec::new(),
                layers: Vec::new(),
                buildings: Vec::new(),
            })
        };

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
            crate::frame::FramePlugin,
            LiquidsPlugin,
        ))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<Sorted>()
        .insert_state(crate::game::AppState::InGame)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(1024),
        ))
        .insert_resource(Clock::at(0, 0))
        .init_resource::<crate::terrain::Heights>()
        .init_resource::<crate::buildings::Buildings>();

        let mut settings = crate::settings::Settings::default();
        settings.graphics.detail = 1;
        app.insert_resource(settings);

        let bed_0 = {
            let world = app.world_mut();
            let mut images = world.remove_resource::<Assets<Image>>().unwrap();
            let mut materials = world.remove_resource::<Assets<Sorted>>().unwrap();
            let (liquids, bed_0) = make_liquids(&mut images, &mut materials);
            world.insert_resource(images);
            world.insert_resource(materials);
            world.insert_resource(liquids);
            bed_0
        };

        #[derive(Resource, Default)]
        struct PendingSpawn(Option<Surfaces>);
        app.insert_resource(PendingSpawn(Some(make_surfaces())));
        app.add_systems(
            Update,
            (|mut buildings: ResMut<crate::buildings::Buildings>| {
                *buildings = crate::buildings::Buildings::inside(PUMP_GATE, 1);
            })
            .in_set(crate::frame::Step::Buildings),
        );
        app.add_systems(
            Update,
            (|mut commands: Commands,
              mut pending: ResMut<PendingSpawn>,
              mut liquids: ResMut<Liquids>,
              assets: Res<AssetServer>,
              mut meshes: ResMut<Assets<Mesh>>,
              mut materials: ResMut<Assets<Sorted>>,
              settings: Option<Res<crate::settings::Settings>>,
              clock: Option<Res<Clock>>| {
                if let Some(surfaces) = pending.0.take() {
                    spawn(
                        &mut commands,
                        surfaces,
                        &mut liquids,
                        &assets,
                        &mut meshes,
                        &mut materials,
                        crate::settings::detail(settings.as_deref()),
                        clock.as_deref(),
                    );
                }
            })
            .in_set(crate::frame::Step::Sectors),
        );

        app.update();
        let bed_vis = *app
            .world_mut()
            .query_filtered::<&Visibility, With<Bed>>()
            .single(app.world())
            .unwrap();
        let drains_vis = *app
            .world_mut()
            .query_filtered::<&Visibility, With<Drains>>()
            .single(app.world())
            .unwrap();
        let bed_mat = app
            .world()
            .resource::<Assets<Sorted>>()
            .get(&bed_0)
            .unwrap();
        assert_eq!(bed_vis, Visibility::Hidden);
        assert_eq!(drains_vis, Visibility::Hidden);
        assert_eq!(bed_mat.base.base_color, Color::srgb(0.0, 0.0, 0.0));

        // At detail = 2 during midnight, Bed becomes Inherited while bed material stays black even
        // with frames[25] absent.
        app.world_mut()
            .resource_mut::<crate::settings::Settings>()
            .graphics
            .detail = 2;
        app.update();
        let bed_vis = *app
            .world_mut()
            .query_filtered::<&Visibility, With<Bed>>()
            .single(app.world())
            .unwrap();
        let bed_mat = app
            .world()
            .resource::<Assets<Sorted>>()
            .get(&bed_0)
            .unwrap();
        assert_eq!(bed_vis, Visibility::Inherited);
        assert_eq!(bed_mat.base.base_color, Color::srgb(0.0, 0.0, 0.0));

        // Direct `spawn` while drained sets Drains to Hidden and Bed to Hidden at detail 1.
        app.world_mut().resource_mut::<PendingSpawn>().0 = Some(make_surfaces());
        app.world_mut()
            .resource_mut::<crate::settings::Settings>()
            .graphics
            .detail = 1;
        app.update();
        for vis in app
            .world_mut()
            .query_filtered::<&Visibility, With<Drains>>()
            .iter(app.world())
        {
            assert_eq!(*vis, Visibility::Hidden);
        }

        // Reset global `DRAINED_NOW` on exit.
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::Menu);
        app.update();
        assert!(!is_drained());
    }
}
