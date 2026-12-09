use std::{cell::RefCell, rc::Rc};

use apheleia_core::{buffer::Buffer, cell::Cell, style::Style};
use apheleia_types::size::Size;

use crate::{nodedata::definition::NodeData, types::NodeId};

pub struct Canvas {
    id: NodeId,
    nodedata: NodeData,
    buffer: Rc<RefCell<Buffer>>,
}
impl Canvas {
    pub fn new(id: NodeId, nodedata: NodeData, buffer: Rc<RefCell<Buffer>>) -> Self {
        Self {
            id,
            nodedata,
            buffer,
        }
    }

    pub fn get_size(&self) -> Size<u16> {
        self.nodedata
            .get_global_bounds()
            .as_ref()
            .unwrap()
            .get_size()
            .clone()
    }

    pub fn clear_rect(&mut self) {
        let bounds = self.nodedata.get_global_bounds().as_ref().unwrap();
        let bounds_position = bounds.get_position();
        let size = bounds.get_size();

        let mut buffer = self.buffer.borrow_mut();
        buffer.clear_rect_at_z(
            (bounds_position.x, bounds_position.y),
            self.nodedata.get_z(),
            (size.w, size.h),
        );
    }

    pub fn write_text(&mut self, text: &str, position: (u16, u16), style: Option<Style>) {
        let bounds = self.nodedata.get_global_bounds().as_ref().unwrap();
        let bounds_position = bounds.get_position();
        let size = bounds.get_size();

        let mut offset_y = 0u16;
        let mut offset_x = 0u16;
        for c in text.chars() {
            if offset_x as u16 >= size.w || offset_y >= size.h {
                offset_x += 1;
                continue;
            }

            if c == '\n' {
                offset_y += 1;
                offset_x = 0;
                continue;
            }

            let cell = Cell {
                c,
                style: style.unwrap_or_default(),
            };
            self.buffer.borrow_mut().upsert_at(
                &cell,
                (
                    bounds_position.x + position.0 + offset_x,
                    bounds_position.y + position.1 + offset_y,
                ),
                self.nodedata.get_z(),
            );

            offset_x += 1;
        }
    }

    // // TODO: Temporary to get something drawn
    // pub fn write_text(&mut self, text: &str, position: (u16, u16), z: i8, style: Option<Style>) {
    //     self.buffer.borrow_mut().write(text, position, z, style);
    // }
}
