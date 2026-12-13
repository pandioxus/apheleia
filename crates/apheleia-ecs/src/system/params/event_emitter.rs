use std::marker::PhantomData;

use crate::{
    local_events::{LocalEvent, LocalEventRegistry},
    system::definitions::SystemParam,
    types::NodeId,
};

pub struct LocalEmitter<'w, E: LocalEvent> {
    local_events: &'w mut LocalEventRegistry,
    _marker: PhantomData<E>,
}
impl<E: LocalEvent> SystemParam for LocalEmitter<'static, E> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        let world = unsafe { &mut *world };
        Some(LocalEmitter {
            local_events: world.get_local_events_mut(),
            _marker: PhantomData,
        })
    }
}

impl<'w, E: LocalEvent> LocalEmitter<'w, E> {
    pub fn mark_id(&mut self, id: NodeId) {
        self.local_events.mark::<E>(id);
    }
}
