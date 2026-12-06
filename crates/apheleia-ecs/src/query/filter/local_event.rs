use std::marker::PhantomData;

use crate::{local_events::LocalEvent, query::filter::QueryFilter};

pub struct OnLocalEvent<E: LocalEvent> {
    _marker: PhantomData<E>,
}
impl<E: LocalEvent> QueryFilter for OnLocalEvent<E> {
    fn matches(world: &crate::world::World, id: crate::types::NodeId) -> bool {
        world.is_node_marked_with_localevent::<E>(id)
    }
}

pub struct OnRender;
impl QueryFilter for OnRender {
    fn matches(world: &crate::world::World, id: crate::types::NodeId) -> bool {}
}

// pub struct With<T: Extension> {
//     marker: PhantomData<T>,
// }
// impl<T: Extension> QueryFilter for With<T> {
//     fn matches(world: &World, id: NodeId) -> bool {
//         world.get_extension::<T>(id).is_some()
//     }
// }
//
// pub struct Without<T: Extension> {
//     marker: PhantomData<T>,
// }
// impl<T: Extension> QueryFilter for Without<T> {
//     fn matches(world: &World, id: NodeId) -> bool {
//         world.get_extension::<T>(id).is_none()
//     }
// }
