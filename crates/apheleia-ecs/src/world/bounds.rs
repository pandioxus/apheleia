use apheleia_types::{point::Point, rect::Rect, size::Size};

use crate::{types::NodeId, world::World};

fn clip(start: i32, len: u16, clip_start: u16, clip_end: u16) -> (u16, u16) {
    let end = start + len as i32;

    let clipped_start = start.clamp(clip_start as i32, clip_end as i32);
    let clipped_end = end.clamp(clip_start as i32, clip_end as i32);

    (clipped_start as u16, (clipped_end - clipped_start) as u16)
}

impl World {
    pub fn calculate_global_bounds(&self, node_id: NodeId) -> Rect<u16, u16> {
        assert!(node_id != 0);

        let parent_id = self.relations.get_ancestor_ids(&node_id).ok().unwrap()[0];
        let node_bound = self
            .get_nodedata()
            .get(node_id)
            .expect("NodeData for given node_id does not exist")
            .get_bounds();

        if parent_id == 0 {
            let (gx, gw) = clip(
                node_bound.get_position().x,
                node_bound.get_size().w,
                0,
                self.terminal_size.0,
            );
            let (gy, gh) = clip(
                node_bound.get_position().y,
                node_bound.get_size().h,
                0,
                self.terminal_size.1,
            );

            return Rect {
                position: Point { x: gx, y: gy },
                size: Size { w: gw, h: gh },
            };
        }

        let parent_global_bound = self
            .get_nodedata()
            .get(parent_id)
            .expect("NodeData for given node_id's parent does not exist")
            .get_global_bounds()
            .as_ref()
            .expect("NodeData for given node_id's parent is not computed");

        let node_rel_x = (parent_global_bound.get_position().x as i32)
            .saturating_add(node_bound.get_position().x);
        let node_rel_y = (parent_global_bound.get_position().y as i32)
            .saturating_add(node_bound.get_position().y);

        let (gx, gw) = clip(
            node_rel_x,
            node_bound.get_size().w,
            parent_global_bound.get_position().x,
            parent_global_bound
                .get_position()
                .x
                .saturating_add(parent_global_bound.get_size().w)
                .min(self.terminal_size.0),
        );
        let (gy, gh) = clip(
            node_rel_y,
            node_bound.get_size().h,
            parent_global_bound.get_position().y,
            parent_global_bound
                .get_position()
                .y
                .saturating_add(parent_global_bound.get_size().h)
                .min(self.terminal_size.1),
        );

        Rect {
            position: Point { x: gx, y: gy },
            size: Size { w: gw, h: gh },
        }
    }
}
