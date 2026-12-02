use apheleia_types::{point::Point, size::Size};

#[derive(Debug, Clone)]
pub struct NodeData {
    pub position: Point<i32>,
    pub size: Size<u16>,

    pub global_position: Option<Point<u16>>,
    pub global_size: Option<Size<u16>>,
}
impl NodeData {
    pub fn new(position: Point<i32>, size: Size<u16>) -> Self {
        Self {
            position,
            size,

            global_position: None,
            global_size: None,
        }
    }

    pub fn get_bounds(&self) -> (Point<i32>, Size<u16>) {
        (self.position.clone(), self.size.clone())
    }

    pub fn set_global_bounds(&mut self, position: Point<u16>, size: Size<u16>) {
        self.global_position = Some(position);
        self.global_size = Some(size);
    }

    pub fn set_position(&mut self, position: Point<i32>) {
        self.position = position;

        self.global_position = None;
        self.global_size = None;
    }

    pub fn set_size(&mut self, size: Size<u16>) {
        self.size = size;

        self.global_position = None;
        self.global_size = None;
    }
}
