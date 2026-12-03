use smallvec::SmallVec;

use crate::cell::Cell;

/// A stack of cells at different z-levels that share a single buffer position.
///
/// Each entry pairs a z-index with the [`Cell`] drawn at that level. Layers are
/// composited in ascending z order when the stack is resolved with
/// [`LayeredCellsTrait::composite`].
pub type LayeredCells = SmallVec<[(i8, Cell); 2]>;

/// Operations for adding, removing, and compositing layered cells.
pub trait LayeredCellsTrait {
    /// Blends `cell` into the layer at `z`, or adds it as a new layer if none exists.
    ///
    /// If a layer already exists at `z`, `cell` is merged into it using
    /// [`Cell::blend`], with `ignore_char` controlling whether the character is
    /// replaced. Otherwise, `cell` is pushed as a new layer.
    fn upsert_cell(&mut self, cell: &Cell, z: i8, ignore_char: bool);

    /// Sets the layer at `z` to `cell`, replacing any existing layer at that z-index.
    ///
    /// If no layer exists at `z`, `cell` is pushed as a new layer.
    fn insert_cell(&mut self, cell: Cell, z: i8);

    /// Removes the layer at `z`, if one exists.
    ///
    /// The removal does not preserve the order of the remaining layers, since
    /// they are re-sorted whenever the stack is composited.
    fn remove_at_z(&mut self, z: i8);

    /// Sorts the layers by z-index and composites them into a single cell.
    ///
    /// The lowest layer serves as the base, and each higher layer is blended onto
    /// it with [`Cell::blend`]. Returns `None` if the stack has no layers.
    fn composite(&mut self) -> Option<Cell>;
}

impl LayeredCellsTrait for LayeredCells {
    /// Blends `cell` into the layer at `z`, or adds it as a new layer if none exists.
    ///
    /// If a layer already exists at `z`, `cell` is merged into it using
    /// [`Cell::blend`], with `ignore_char` controlling whether the character is
    /// replaced. Otherwise, `cell` is pushed as a new layer.
    fn upsert_cell(&mut self, cell: &Cell, z: i8, ignore_char: bool) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            c.blend(cell, ignore_char);
            return;
        }

        self.push((z, cell.clone()));
    }

    /// Sets the layer at `z` to `cell`, replacing any existing layer at that z-index.
    ///
    /// If no layer exists at `z`, `cell` is pushed as a new layer.
    fn insert_cell(&mut self, cell: Cell, z: i8) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            *c = cell;
            return;
        }

        self.push((z, cell));
    }

    /// Removes the layer at `z`, if one exists.
    ///
    /// The removal does not preserve the order of the remaining layers, since
    /// they are re-sorted whenever the stack is composited.
    fn remove_at_z(&mut self, z: i8) {
        if let Some(index) = self.iter().position(|(cell_z, _)| *cell_z == z) {
            self.swap_remove(index);
        }
    }

    /// Sorts the layers by z-index and composites them into a single cell.
    ///
    /// The lowest layer serves as the base, and each higher layer is blended onto
    /// it with [`Cell::blend`]. Returns `None` if the stack has no layers.
    fn composite(&mut self) -> Option<Cell> {
        self.sort_by_key(|(z, _)| *z);

        let (_, mut result_cell) = self.first().cloned()?;
        for (_, cell) in &self[1..] {
            result_cell.blend(cell, false);
        }
        Some(result_cell)
    }
}
