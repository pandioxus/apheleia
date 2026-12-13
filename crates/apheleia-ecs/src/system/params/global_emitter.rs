use std::{any::TypeId, marker::PhantomData};

use crate::{
    global_events::GlobalEvent, system::definitions::SystemParam, tags::TagTrait, world::World,
};

pub struct GlobalEmitter<'w, E: GlobalEvent> {
    world: &'w mut World,
    _marker: PhantomData<E>,
}
impl<E: GlobalEvent> SystemParam for GlobalEmitter<'static, E> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        Some(GlobalEmitter {
            world: unsafe { &mut *world },
            _marker: PhantomData,
        })
    }
}

impl<'w, E: GlobalEvent> GlobalEmitter<'w, E> {
    pub fn mark_tag<T: TagTrait>(&mut self) {
        self.world.mark_global_event::<T, E>();
    }

    // TODO: Complete this
    pub fn mark_typeid(&mut self, t: TypeId) {}
}
