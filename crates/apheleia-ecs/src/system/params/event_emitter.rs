use std::marker::PhantomData;

use crate::{
    local_events::LocalEvent, system::definitions::SystemParam, types::NodeId, world::World,
};

pub struct LocalEmitter<'w, E: LocalEvent> {
    world: &'w mut World,
    _marker: PhantomData<E>,
}
impl<E: LocalEvent> SystemParam for LocalEmitter<'static, E> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        let world = unsafe { &mut *world };
        Some(LocalEmitter {
            world,
            _marker: PhantomData,
        })
    }
}

impl<'w, E: LocalEvent> LocalEmitter<'w, E> {
    pub fn mark_id(&mut self, id: NodeId) {
        self.world.mark_localevent::<E>(id);
    }
}
