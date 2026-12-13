use std::marker::PhantomData;

use crate::{
    local_events::{LocalEvent, RenderEvent},
    query::filter::QueryFilter,
    types::WorldRunStage,
};

pub struct OnLocalEvent<E: LocalEvent> {
    _marker: PhantomData<E>,
}
impl<E: LocalEvent> QueryFilter for OnLocalEvent<E> {
    fn matches(world: &crate::world::World, id: crate::types::NodeId) -> bool {
        world.get_local_events().is_node_marked::<E>(id)
    }
}

pub struct OnRender;
impl QueryFilter for OnRender {
    fn matches(world: &crate::world::World, id: crate::types::NodeId) -> bool {
        if world.current_stage == WorldRunStage::RenderClear {
            return true;
        }

        world.get_local_events().is_node_marked::<RenderEvent>(id)
    }
}
