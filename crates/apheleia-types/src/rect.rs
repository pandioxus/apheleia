use num_traits::Num;

use crate::{point::Point, size::Size};

pub struct Rect<P: Num, S: Num> {
    pub position: Point<P>,
    pub size: Size<S>,
}
