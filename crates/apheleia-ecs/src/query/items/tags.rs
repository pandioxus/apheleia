use std::{any::TypeId, collections::HashSet};

use crate::query::items::QueryItem;

pub struct Tags;
impl QueryItem for Tags {
    type Item<'w> = &'w HashSet<TypeId>;

    fn match_ids(_world: &crate::world::World) -> Option<Vec<crate::types::NodeId>> {
        None
    }

    unsafe fn fetch<'w>(
        world: *mut crate::world::World,
        id: crate::types::NodeId,
    ) -> Option<Self::Item<'w>> {
        let world = unsafe { &mut *world };
        world.get_tags().get_tags_for_node(id)
    }
}
