use num_traits::Num;

use crate::{point::Point, size::Size};

#[derive(Debug, Clone)]
pub struct Rect<P: Num, S: Num> {
    pub position: Point<P>,
    pub size: Size<S>,
}
impl<P: Num, S: Num> Rect<P, S> {
    pub fn get_position(&self) -> &Point<P> {
        &self.position
    }
    pub fn get_size(&self) -> &Size<S> {
        &self.size
    }

    pub fn set_position(&mut self, position: Point<P>) {
        self.position = position;
    }
    pub fn set_size(&mut self, size: Size<S>) {
        self.size = size;
    }
}
