use apheleia_types::{point::Point, rect::Rect, size::Size};

#[derive(Debug, Clone)]
pub struct NodeData {
    bound: Rect<i32, u16>,
    global_bound: Option<Rect<u16, u16>>, //     pub position: Point<i32>,
                                          //     pub size: Size<u16>,
                                          //
                                          //     pub global_position: Option<Point<u16>>,
                                          //     pub global_size: Option<Size<u16>>,
}
impl NodeData {
    pub fn new(position: Point<i32>, size: Size<u16>) -> Self {
        Self {
            bound: Rect { position, size },
            global_bound: None,
        }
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
}
