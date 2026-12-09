use smallvec::SmallVec;

use crate::cell::Cell;

/// A stack of cells, each paired with a z-index, used to composite multiple
/// layers into a single visible cell.
///
/// Backed by a `SmallVec` that stores up to two entries inline before
/// allocating on the heap, since most cells have only one or two layers.
pub type LayeredCells = SmallVec<[(i8, Cell); 2]>;

/// Operations for managing and compositing the layers of a [`LayeredCells`] stack.
///
/// Each layer is identified by its `z` index.
pub trait LayeredCellsTrait {
    /// Blends `cell` into the layer at height `z`, creating that layer if it
    /// does not yet exist.
    ///
    /// If a layer at `z` already exists, `cell` is composited onto it using
    /// [`Cell::blend`]. Otherwise a clone of `cell` is pushed as a new layer
    /// at `z`.
    ///
    /// Characters of `'\0'` in `cell` are treated as transparent, so they
    /// leave the existing character of the layer unchanged.
    fn upsert_cell(&mut self, cell: &Cell, z: i8);

    /// Places `cell` into the layer at height `z`, replacing any existing
    /// layer at that height.
    ///
    /// Unlike [`upsert_cell`](LayeredCellsTrait::upsert_cell), this does not
    /// blend. If no layer exists at `z`, `cell` is pushed as a new layer.
    fn insert_cell(&mut self, cell: Cell, z: i8);

    // TODO: Update docs for this function
    /// Removes the layer at height `z`, if one exists.
    ///
    /// The removal uses `swap_remove`, so the order of the remaining layers
    /// may change. This is a no-op if no layer exists at `z`.
    fn remove_at_z(&mut self, z: i8) -> bool;

    /// Flattens all layers into a single cell by sorting them by `z` and
    /// blending each layer, from lowest to highest, onto the bottom layer.
    ///
    /// The stack is sorted in place as a side effect. Returns `None` if the
    /// stack is empty. Otherwise returns the composited cell. If the
    /// composited character is still `'\0'` after blending, it is replaced
    /// with a space `' '` so the result is always a visible character.
    fn composite(&mut self) -> Option<Cell>;
}

impl LayeredCellsTrait for LayeredCells {
    fn upsert_cell(&mut self, cell: &Cell, z: i8) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            c.blend(cell);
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

    fn remove_at_z(&mut self, z: i8) -> bool {
        if let Some(index) = self.iter().position(|(cell_z, _)| *cell_z == z) {
            self.swap_remove(index);
            return true;
        }

        false
    }

    fn composite(&mut self) -> Option<Cell> {
        self.sort_by_key(|(z, _)| *z);

        let (_, mut result_cell) = self.first().cloned()?;
        for (_, cell) in &self[1..] {
            result_cell.blend(cell);
        }

        if result_cell.c == '\0' {
            result_cell.c = ' ';
        }
        Some(result_cell)
    }
}
