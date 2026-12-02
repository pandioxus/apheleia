use apheleia_types::{point::Point, size::Size};

use crate::{types::NodeId, world::World};

fn clip(start: i32, len: u16, clip_start: u16, clip_end: u16) -> (u16, u16) {
    let end = start + len as i32;

    let clipped_start = start.clamp(clip_start as i32, clip_end as i32);
    let clipped_end = end.clamp(clip_start as i32, clip_end as i32);

    (clipped_start as u16, (clipped_end - clipped_start) as u16)
}

impl World {
    pub fn calculate_global_bounds(&self, node_id: NodeId) -> (Point<u16>, Size<u16>) {
        assert!(node_id != 0);

        let parent_id = self.relations.get_ancestor_ids(&node_id).ok().unwrap()[0];
        let (node_position, node_size) = self
            .get_nodedata(node_id)
            .expect("NodeData for given node_id does not exist")
            .get_bounds();

        if parent_id == 0 {
            let (gx, gw) = clip(node_position.x, node_size.w, 0, self.terminal_size.0);
            let (gy, gh) = clip(node_position.y, node_size.h, 0, self.terminal_size.1);

            return (Point::<u16>::new(gx, gy), Size::<u16>::new(gw, gh));
        }

        // TODO: Implement for when parent is a regular node

        // let (parent_position, parent_size) = self
        //     .get_nodedata(parent_id)
        //     .expect("NodeData for given node_id's parent does not exist")
        //     .get_bounds();

        todo!()
    }
}
