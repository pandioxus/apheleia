use std::{any::TypeId, marker::PhantomData};

use crate::{
    global_events::{GlobalEvent, GlobalEventRegistry},
    system::definitions::SystemParam,
    tags::TagTrait,
};

pub struct GlobalEmitter<'w, E: GlobalEvent> {
    global_events: &'w mut GlobalEventRegistry,
    _marker: PhantomData<E>,
}
impl<E: GlobalEvent> SystemParam for GlobalEmitter<'static, E> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        Some(GlobalEmitter {
            global_events: unsafe { &mut *world }.get_global_events_mut(),
            _marker: PhantomData,
        })
    }
}

impl<'w, E: GlobalEvent> GlobalEmitter<'w, E> {
    pub fn mark_tag<T: TagTrait>(&mut self) {
        self.global_events.mark::<T, E>();
    }

    // TODO: Complete this
    pub fn mark_typeid(&mut self, t: TypeId) {
        self.global_events.mark_typeid::<E>(t);
    }
}
