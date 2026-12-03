pub mod render;

use smallvec::SmallVec;

use crate::cell::{Cell, layered::LayeredCells};

pub struct Buffer {
    pub size: (u16, u16),

    pub cells: Vec<(Cell, LayeredCells)>, // Current view of cell
    pub changed_cells: Vec<(u16, u16)>,
}
impl Buffer {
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
            changed_cells: vec![],
        }
    }

    #[inline]
    pub fn get_cell_mut(&mut self, position: (u16, u16)) -> &mut (Cell, LayeredCells) {
        &mut self.cells[(position.1 * self.size.0 + position.0) as usize]
    }

    #[inline]
    pub fn clear_changed(&mut self) {
        self.changed_cells.clear();
    }
}
