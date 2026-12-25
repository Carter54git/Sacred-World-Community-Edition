//! The cells of the loaded sectors by their place in the world ([`Cells`]), found without a hash:
//! the creatures' ways ask for thousands of them a frame.
use opensacred_data::world::SIDE;

use super::LoadedCell;

/// The sectors along each axis of the world.
const GRID: usize = 100;

/// The cells of the loaded sectors, each sector's in one piece, row by row.
#[derive(Default)]
pub(super) struct Cells {
    /// By the sector's row and column; empty until the first sector comes in.
    sectors: Vec<Option<Box<[LoadedCell]>>>,
}

impl Cells {
    /// Where sector `(x, y)` lies in `sectors`; `None` outside the world.
    fn slot(x: usize, y: usize) -> Option<usize> {
        (x < GRID && y < GRID).then(|| y * GRID + x)
    }

    /// The cell at global `(cx, cy)`, if its sector is loaded.
    pub(super) fn get(&self, &(cx, cy): &(u32, u32)) -> Option<&LoadedCell> {
        let (cx, cy) = (usize::try_from(cx).ok()?, usize::try_from(cy).ok()?);
        self.sectors
            .get(Self::slot(cx / SIDE, cy / SIDE)?)?
            .as_ref()?
            .get(cy % SIDE * SIDE + cx % SIDE)
    }

    /// Whether the sector of the cell at global `(cx, cy)` is loaded.
    pub(super) fn contains_key(&self, cell: &(u32, u32)) -> bool {
        self.get(cell).is_some()
    }

    /// Takes in the `cells` of sector `(x, y)`, row by row, in the place of those it had.
    pub(super) fn add(&mut self, (x, y): (u32, u32), cells: Box<[LoadedCell]>) {
        let slot = usize::try_from(x)
            .ok()
            .zip(usize::try_from(y).ok())
            .and_then(|(x, y)| Self::slot(x, y));
        let Some(slot) = slot else {
            return;
        };
        if self.sectors.is_empty() {
            self.sectors.resize_with(GRID * GRID, || None);
        }
        self.sectors[slot] = Some(cells);
    }

    /// Takes out the cells of sector `(x, y)`.
    pub(super) fn remove(&mut self, (x, y): (u32, u32)) {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
            && let Some(slot) = Self::slot(x, y)
            && let Some(sector) = self.sectors.get_mut(slot)
        {
            *sector = None;
        }
    }

    /// Every loaded cell with its global place.
    pub(super) fn iter(&self) -> impl Iterator<Item = ((u32, u32), &LoadedCell)> {
        self.sectors
            .iter()
            .enumerate()
            .filter_map(|(slot, sector)| Some((slot, sector.as_ref()?)))
            .flat_map(|(slot, sector)| {
                sector.iter().enumerate().filter_map(move |(index, cell)| {
                    let x = u32::try_from(slot % GRID * SIDE + index % SIDE).ok()?;
                    let y = u32::try_from(slot / GRID * SIDE + index / SIDE).ok()?;
                    Some(((x, y), cell))
                })
            })
    }
}
