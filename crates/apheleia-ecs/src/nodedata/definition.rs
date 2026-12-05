use apheleia_types::{point::Point, rect::Rect, size::Size};

#[derive(Debug, Clone)]
pub struct NodeData {
    z: i8,

    bound: Rect<i32, u16>,
    global_bound: Option<Rect<u16, u16>>,
}
impl NodeData {
    pub fn new(position: Point<i32>, size: Size<u16>, z: i8) -> Self {
        Self {
            z,

            bound: Rect { position, size },
            global_bound: None,
        }
    }

    pub fn get_z(&self) -> i8 {
        self.z
    }
    pub fn set_z(&mut self, z: i8) {
        self.z = z;
    }

    pub fn get_bounds(&self) -> &Rect<i32, u16> {
        &self.bound
    }
    pub fn get_global_bounds(&self) -> &Option<Rect<u16, u16>> {
        &self.global_bound
    }

    pub fn set_bounds(&mut self, bound: Rect<i32, u16>) {
        self.bound = bound;
        self.global_bound = None;
    }
    pub fn set_global_bounds(&mut self, global_bound: Rect<u16, u16>) {
        self.global_bound = Some(global_bound);
    }

    pub fn set_bound_position(&mut self, position: Point<i32>) {
        self.bound.set_position(position);
    }
    pub fn set_bound_size(&mut self, size: Size<u16>) {
        self.bound.set_size(size);
    }
}
