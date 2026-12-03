use smallvec::SmallVec;

use crate::{
    cell::{
        Cell,
        layered::{LayeredCells, MultiLayerCellTrait},
    },
    style::Style,
};

pub struct Buffer {
    pub size: (u16, u16),

    cells: Vec<(Cell, LayeredCells)>, // Current view of cell
    dirty: Vec<(u16, u16)>,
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
            dirty: vec![],
        }
    }

    // #[inline]
    // pub fn get_cell_mut(&mut self, position: (u16, u16)) -> &mut (Cell, LayeredCells) {
    //     &mut self.cells[(position.1 * self.size.0 + position.0) as usize]
    // }

    #[inline]
    pub fn clear_dirty(&mut self) {
        self.dirty.clear();
    }

    pub fn upsert_at(&mut self, cell: &Cell, position: (u16, u16), z: i8, ignore_char: bool) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        let z_cells = &mut self
            .cells
            .get_mut((position.1 * self.size.0 + position.0) as usize)
            .unwrap()
            .1;

        z_cells.upsert_cell(z, cell, ignore_char);
        self.dirty.push(position);
    }

    pub fn insert_at(&mut self, cell: &Cell, position: (u16, u16), z: i8) {
        assert!(position.0 < self.size.0);
        assert!(position.1 < self.size.1);

        let z_cells = &mut self
            .cells
            .get_mut((position.1 * self.size.0 + position.0) as usize)
            .unwrap()
            .1;

        z_cells.insert_cell(z, cell);
        self.dirty.push(position);
    }

    //     pub fn clear_rect(&mut self, position: (u16, u16), size: (u16, u16)) {
    //         for y in position.1..(position.1 + size.1) {
    //             for x in position.0..(position.0 + size.0) {
    //                 self.clear_cell((x, y));
    //             }
    //         }
    //     }
    //
    //     pub fn clear_rect_on_z(&mut self, position: (u16, u16), size: (u16, u16), z: i8) {
    //         for y in position.1..(position.1 + size.1) {
    //             for x in position.0..(position.0 + size.0) {
    //                 self.clear_cell_on_z((x, y), z);
    //             }
    //         }
    //     }
    //
    //     pub fn clear_cell(&mut self, position: (u16, u16)) {
    //         self.cells[(position.1 * self.size.0 + position.0) as usize]
    //             .1
    //             .clear();
    //     }
    //
    //     pub fn clear_cell_on_z(&mut self, position: (u16, u16), z: i8) {
    //         self.cells[(position.1 * self.size.0 + position.0) as usize]
    //             .1
    //             .remove_on_z(z);
    //     }
}
