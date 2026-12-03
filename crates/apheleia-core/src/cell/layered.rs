use smallvec::SmallVec;

use crate::cell::Cell;

/// A stack of cells at different z-levels that share a single buffer position.
///
/// Each entry pairs a z-index with the [`Cell`] drawn at that level. Layers are
/// composited in ascending z order when the stack is resolved with
/// [`MultiLayerCellTrait::result`].
pub type MultiLayerCell = SmallVec<[(i8, Cell); 2]>;

/// Operations for adding, removing, and resolving layered cells.
pub trait MultiLayerCellTrait {
    fn add_update_cell(&mut self, z: i8, cell: &Cell, ignore_char: bool);
    fn add_cell(&mut self, z: i8, cell: &Cell);

    fn clear_on_z(&mut self, z: i8);
    fn result(&mut self) -> Option<Cell>;
}
impl MultiLayerCellTrait for MultiLayerCell {
    fn add_update_cell(&mut self, z: i8, cell: &Cell, ignore_char: bool) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            c.update(cell, ignore_char);
            return;
        }

        self.push((z, cell.clone()));
    }
    fn add_cell(&mut self, z: i8, cell: &Cell) {
        let c_cell = self.iter_mut().find(|(cell_z, _)| *cell_z == z);
        if let Some((_, c)) = c_cell {
            *c = cell.clone();
            return;
        }

        self.push((z, cell.clone()));
    }

    fn clear_on_z(&mut self, z: i8) {
        if let Some(index) = self.iter().position(|(cell_z, _)| *cell_z == z) {
            self.swap_remove(index);
        }
    }

    fn result(&mut self) -> Option<Cell> {
        self.sort_by_key(|(z, _)| *z);

        let (_, mut result_cell) = self.first().cloned()?;
        for (_, cell) in &self[1..] {
            result_cell.update(cell, false);
        }
        Some(result_cell)
    }
}
