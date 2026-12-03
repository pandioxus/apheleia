pub mod render;

use smallvec::SmallVec;

use crate::cell::{Cell, layered::MultiLayerCell};

/// A grid of terminal cells, along with the positions that have changed since the last render.
///
/// Each position holds a current [`Cell`] alongside a [`MultiLayerCell`] stack of
/// layered cells that are composited to produce the displayed result. Positions
/// are addressed as `(x, y)` with the origin at the top-left corner.
pub struct Buffer {
    /// The width and height of the buffer, as `(columns, rows)`.
    pub size: (u16, u16),

    /// The cells in row-major order, where the index of `(x, y)` is `y * width + x`.
    ///
    /// Each entry holds the cell as it was last rendered, paired with the layers
    /// that are composited on top of it.
    pub cells: Vec<(Cell, MultiLayerCell)>,
    /// Positions `(x, y)` whose cells have changed since the last render.
    pub changed_cells: Vec<(u16, u16)>,
}
impl Buffer {
    /// Creates a buffer of the given size, with every position set to a default cell.
    ///
    /// `size` is given as `(columns, rows)`. No positions are marked as changed.
    pub fn new(size: (u16, u16)) -> Self {
        let mut cells: Vec<(Cell, MultiLayerCell)> = vec![];
        for _ in 0..size.1 {
            for _ in 0..size.0 {
                cells.push((Cell::default(), SmallVec::new()));
            }
        }

        Self {
            size,
            cells,
            changed_cells: vec![],
        }
    }

    #[inline]
    pub fn get_cell_mut(&mut self, position: (u16, u16)) -> &mut (Cell, MultiLayerCell) {
        &mut self.cells[(position.1 * self.size.0 + position.0) as usize]
    }

    #[inline]
    pub fn clear_changed(&mut self) {
        self.changed_cells.clear();
    }
}
