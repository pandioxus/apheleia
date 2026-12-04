use smallvec::SmallVec;

use crate::cell::Cell;

/// A stack of cells, each paired with a z-index, used to composite multiple
/// layers into a single visible cell.
pub type LayeredCells = SmallVec<[(i8, Cell); 2]>;

/// Operations for managing and compositing the layers of a [`LayeredCells`] stack.
pub trait LayeredCellsTrait {
    /// Blends `cell` into the layer at height `z`, creating that layer if it
    /// does not yet exist.
    ///
    /// If a layer at `z` already exists, `cell` is composited onto it using
    /// [`Cell::blend`], with `ignore_char` forwarded to that call. Otherwise
    /// a clone of `cell` is pushed as a new layer at `z`.
    fn upsert_cell(&mut self, cell: &Cell, z: i8, ignore_char: bool);

    /// Places `cell` into the layer at height `z`, replacing any existing
    /// layer at that height.
    ///
    /// Unlike [`upsert_cell`](LayeredCellsTrait::upsert_cell), this does not
    /// blend. If no layer exists at `z`, `cell` is pushed as a new layer.
    fn insert_cell(&mut self, cell: Cell, z: i8);

    /// Removes the layer at height `z`, if one exists.
    ///
    /// The removal uses `swap_remove`, so the order of the remaining layers
    /// may change. This is a no-op if no layer exists at `z`.
    fn remove_at_z(&mut self, z: i8);

    /// Flattens all layers into a single cell by sorting them by `z` and
    /// blending each layer, from lowest to highest, onto the bottom layer.
    ///
    /// The stack is sorted in place as a side effect. Returns `None` if the
    /// stack is empty, otherwise returns the composited cell.
    fn composite(&mut self) -> Option<Cell>;
}

impl LayeredCellsTrait for LayeredCells {
    fn upsert_cell(&mut self, cell: &Cell, z: i8, ignore_char: bool) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            c.blend(cell, ignore_char);
            return;
        }

        self.push((z, cell.clone()));
    }

    fn insert_cell(&mut self, cell: Cell, z: i8) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            *c = cell;
            return;
        }

        self.push((z, cell));
    }

    fn remove_at_z(&mut self, z: i8) {
        if let Some(index) = self.iter().position(|(cell_z, _)| *cell_z == z) {
            self.swap_remove(index);
        }
    }

    fn composite(&mut self) -> Option<Cell> {
        self.sort_by_key(|(z, _)| *z);

        let (_, mut result_cell) = self.first().cloned()?;
        for (_, cell) in &self[1..] {
            result_cell.blend(cell, false);
        }
        Some(result_cell)
    }
}
