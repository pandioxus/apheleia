use smallvec::SmallVec;

use crate::cell::{
    Cell,
    layered::{LayeredCells, LayeredCellsTrait},
};

/// A two-dimensional grid of terminal cells with support for layered drawing.
///
/// Each position in the buffer stores the composited [`Cell`] alongside a
/// stack of [`LayeredCells`] entries. Writes are recorded in
/// a dirty list so a renderer can later redraw only the positions that changed.
///
/// Positions are `(x, y)` pairs, with `x` as the column and `y` as the row,
/// both zero-based. Storage is row-major, so the index of a position is
/// `y * width + x`.
pub struct Buffer {
    /// The width and height of the buffer, as `(width, height)` in cells.
    pub size: (u16, u16),

    /// The flat storage for every cell, paired with its layer stack.
    cells: Vec<(Cell, LayeredCells)>,
    /// Positions that have been written since the last call to
    /// [`Buffer::clear_dirty`]. A position may appear more than once.
    dirty: Vec<(u16, u16)>,
}

impl Buffer {
    /// Creates a buffer of the given `(width, height)`, with every cell set to
    /// its default value and an empty layer stack.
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

    /// Returns a mutable reference to the list of dirty positions.
    #[inline]
    pub fn get_dirty(&mut self) -> &mut Vec<(u16, u16)> {
        &mut self.dirty
    }

    /// Removes all entries from the dirty list.
    #[inline]
    pub fn clear_dirty(&mut self) {
        self.dirty.clear();
    }

    /// Returns a mutable reference to the cell and layer stack at `position`.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn get_mut(&mut self, position: (u16, u16)) -> &mut (Cell, LayeredCells) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        &mut self.cells[(position.1 * self.size.0 + position.0) as usize]
    }

    /// Returns the composited base cell at `position`.
    ///
    /// This is the cell stored directly in the buffer, not the result of
    /// compositing the layer stack. Use [`Buffer::get_layered_cells`] to read
    /// the layers.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn get_cell(&self, position: (u16, u16)) -> &Cell {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        &self.cells[(position.1 * self.size.0 + position.0) as usize].0
    }

    /// Returns the layer stack at `position`.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn get_layered_cells(&self, position: (u16, u16)) -> &LayeredCells {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        &self.cells[(position.1 * self.size.0 + position.0) as usize].1
    }

    /// Overwrites the base cell at `position` with `cell`.
    ///
    /// This replaces the stored base cell directly and does not touch the
    /// layer stack or the dirty list.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn composite_cell(&mut self, cell: Cell, position: (u16, u16)) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        self.cells[(position.1 * self.size.0 + position.0) as usize].0 = cell;
    }

    /// Blends `cell` into the layer at height `z` for `position`, and marks
    /// the position as dirty.
    ///
    /// If a layer already exists at `z`, the cell is composited onto it with
    /// [`Cell::blend`]. Otherwise a new layer is pushed. See
    /// [`LayeredCellsTrait::upsert_cell`] for details.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn upsert_at(&mut self, cell: &Cell, position: (u16, u16), z: i8) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        self.cells
            .get_mut((position.1 * self.size.0 + position.0) as usize)
            .unwrap()
            .1
            .upsert_cell(cell, z);
        self.dirty.push(position);
    }

    /// Replaces the layer at height `z` for `position` with `cell`, and marks
    /// the position as dirty.
    ///
    /// Unlike [`Buffer::upsert_at`], this does not blend. See
    /// [`LayeredCellsTrait::insert_cell`] for details.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn insert_at(&mut self, cell: Cell, position: (u16, u16), z: i8) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        self.cells
            .get_mut((position.1 * self.size.0 + position.0) as usize)
            .unwrap()
            .1
            .insert_cell(cell, z);
        self.dirty.push(position);
    }

    /// Clears every layer stack in a rectangle and marks each position in it
    /// as dirty.
    ///
    /// The rectangle starts at `position` and spans `size` cells. Base cells
    /// are not modified, only their layer stacks.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer, or if the rectangle extends
    /// past the buffer's right or bottom edge.
    pub fn clear_rect(&mut self, position: (u16, u16), size: (u16, u16)) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );
        assert!(
            position.0 + size.0 <= self.size.0,
            "rect right edge {} exceeds buffer width {}",
            position.0 + size.0,
            self.size.0
        );
        assert!(
            position.1 + size.1 <= self.size.1,
            "rect bottom edge {} exceeds buffer height {}",
            position.1 + size.1,
            self.size.1
        );

        for y in (position.1)..(position.1 + size.1) {
            for x in (position.0)..(position.0 + size.0) {
                self.cells[(y * self.size.0 + x) as usize].1.clear();
                self.dirty.push((x, y));
            }
        }
    }

    /// Removes the layer at height `z` from every position in a rectangle,
    /// and marks each position as dirty.
    ///
    /// The rectangle starts at `position` and spans `size` cells. Layers at
    /// other z-indices and base cells are left unchanged.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer, or if the rectangle extends
    /// past the buffer's right or bottom edge.
    pub fn clear_rect_at_z(&mut self, position: (u16, u16), z: i8, size: (u16, u16)) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );
        assert!(
            position.0 + size.0 <= self.size.0,
            "rect right edge {} exceeds buffer width {}",
            position.0 + size.0,
            self.size.0
        );
        assert!(
            position.1 + size.1 <= self.size.1,
            "rect bottom edge {} exceeds buffer height {}",
            position.1 + size.1,
            self.size.1
        );

        for y in (position.1)..(position.1 + size.1) {
            for x in (position.0)..(position.0 + size.0) {
                let exists = self.cells[(y * self.size.0 + x) as usize].1.remove_at_z(z);
                if exists {
                    self.dirty.push((x, y));
                }
            }
        }
    }

    /// Clears the layer stack at `position` and marks it as dirty.
    ///
    /// The base cell is not modified.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn clear_cell(&mut self, position: (u16, u16)) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        self.cells[(position.1 * self.size.0 + position.0) as usize]
            .1
            .clear();
        self.dirty.push(position);
    }

    /// Removes the layer at height `z` from `position` and marks it as dirty.
    ///
    /// Layers at other z-indices and the base cell are left unchanged.
    ///
    /// # Panics
    ///
    /// Panics if `position` is outside the buffer's bounds.
    pub fn clear_cell_at_z(&mut self, position: (u16, u16), z: i8) {
        assert!(
            position.0 < self.size.0,
            "x position {} is out of bounds for buffer width {}",
            position.0,
            self.size.0
        );
        assert!(
            position.1 < self.size.1,
            "y position {} is out of bounds for buffer height {}",
            position.1,
            self.size.1
        );

        let result = self.cells[(position.1 * self.size.0 + position.0) as usize]
            .1
            .remove_at_z(z);
        if result {
            self.dirty.push(position);
        }
    }
}
