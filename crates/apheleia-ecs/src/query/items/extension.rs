use crate::{extension::traits::Extension, query::items::QueryItem, types::NodeId, world::World};

impl<E: Extension> QueryItem for &E {
    type Item<'w> = &'w E;

    fn match_ids(world: &World) -> Option<Vec<NodeId>> {
        if let Some(ids) = world.get_nodeids_with_extension::<E>() {
            return Some(ids.to_vec());
        }
        None
    }

    unsafe fn fetch<'w>(world: *mut World, id: NodeId) -> Option<Self::Item<'w>> {
        let world = unsafe { &*world };
        world.get_extension::<E>(id)
    }
}

/// Implement [`QueryType`] for mutable referece to [`Extension`]
impl<E: Extension> QueryItem for &mut E {
    type Item<'w> = &'w mut E;

    fn match_ids(world: &World) -> Option<Vec<NodeId>> {
        if let Some(ids) = world.get_nodeids_with_extension::<E>() {
            return Some(ids.to_vec());
        }
        None
    }

    unsafe fn fetch<'w>(world: *mut World, id: NodeId) -> Option<Self::Item<'w>> {
        let world = unsafe { &mut *world };
        world.get_extension_mut::<E>(id)
    }
}
