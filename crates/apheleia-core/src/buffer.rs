use smallvec::SmallVec;

use crate::cell::{
    Cell,
    layered::{LayeredCells, LayeredCellsTrait},
};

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
    cells: Vec<(Cell, LayeredCells)>,
    /// Positions `(x, y)` whose cells have changed since the last render.
    dirty: Vec<(u16, u16)>,
}
impl Buffer {
    /// Creates a buffer of the given size, with every position set to a default cell.
    ///
    /// `size` is given as `(columns, rows)`. No positions are marked as changed.
    pub fn new(size: (u16, u16)) -> Self {
        // index = y * width + x
        let mut cells: Vec<(Cell, LayeredCells)> = vec![];
        for _ in 0..size.1 {
            for _ in 0..size.0 {
                cells.push((Cell::default(), SmallVec::new()));
            }
        }

        Self {
            size,
            cells,
            dirty: vec![],
        }
    }

    #[inline]
    pub fn get_dirty(&mut self) -> &mut Vec<(u16, u16)> {
        &mut self.dirty
    }

    #[inline]
    pub fn clear_dirty(&mut self) {
        self.dirty.clear();
    }

    pub fn get_mut(&mut self, position: (u16, u16)) -> &mut (Cell, LayeredCells) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        &mut self.cells[(position.1 * self.size.0 + position.0) as usize]
    }
    pub fn get_cell(&self, position: (u16, u16)) -> &Cell {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        &self.cells[(position.1 * self.size.0 + position.0) as usize].0
    }

    pub fn get_layered_cells(&self, position: (u16, u16)) -> &LayeredCells {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        &self.cells[(position.1 * self.size.0 + position.0) as usize].1
    }

    pub fn composite_cell(&mut self, cell: Cell, position: (u16, u16)) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        self.cells[(position.1 * self.size.0 + position.0) as usize].0 = cell;
    }

    pub fn upsert_at(&mut self, cell: &Cell, position: (u16, u16), z: i8, ignore_char: bool) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        self.cells
            .get_mut((position.1 * self.size.0 + position.0) as usize)
            .unwrap()
            .1
            .upsert_cell(cell, z, ignore_char);
        self.dirty.push(position);
    }

    pub fn insert_at(&mut self, cell: Cell, position: (u16, u16), z: i8) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        self.cells
            .get_mut((position.1 * self.size.0 + position.0) as usize)
            .unwrap()
            .1
            .insert_cell(cell, z);
        self.dirty.push(position);
    }

    pub fn clear_rect(&mut self, position: (u16, u16), size: (u16, u16)) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);
        assert!(position.0 + size.0 <= self.size.0);
        assert!(position.1 + size.1 <= self.size.1);

        for y in (position.1)..(position.1 + size.1) {
            for x in (position.0)..(position.0 + size.0) {
                self.cells[(y * self.size.0 + x) as usize].1.clear();
                self.dirty.push((x, y));
            }
        }
    }

    pub fn clear_rect_at_z(&mut self, position: (u16, u16), z: i8, size: (u16, u16)) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);
        assert!(position.0 + size.0 <= self.size.0);
        assert!(position.1 + size.1 <= self.size.1);

        for y in (position.1)..(position.1 + size.1) {
            for x in (position.0)..(position.0 + size.0) {
                self.cells[(y * self.size.0 + x) as usize].1.remove_at_z(z);
                self.dirty.push((x, y));
            }
        }
    }

    pub fn clear_cell(&mut self, position: (u16, u16)) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        self.cells[(position.1 * self.size.0 + position.0) as usize]
            .1
            .clear();
        self.dirty.push(position);
    }

    pub fn clear_cell_at_z(&mut self, position: (u16, u16), z: i8) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        self.cells[(position.1 * self.size.0 + position.0) as usize]
            .1
            .remove_at_z(z);
        self.dirty.push(position);
    }
}
