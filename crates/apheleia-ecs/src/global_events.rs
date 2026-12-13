use std::{
    any::{Any, TypeId},
    collections::HashSet,
    fmt::Debug,
};

use rustc_hash::FxHashMap;
use tracing::info;

use crate::tags::TagTrait;

pub trait GlobalEvent: Any + Debug + 'static {}

#[derive(Default)]
pub struct GlobalEventRegistry {
    events: FxHashMap<TypeId, HashSet<TypeId>>,
}
impl GlobalEventRegistry {
    pub fn mark<T: TagTrait, G: GlobalEvent>(&mut self) {
        info!(target: "ecs", "marking tag: {:?} with global event: {:?}", typeid::of::<t>(), typeid::of::<g>());
        self.events
            .entry(TypeId::of::<T>())
            .and_modify(|set| {
                set.insert(TypeId::of::<G>());
            })
            .or_insert({
                let mut set = HashSet::<TypeId>::default();
                set.insert(TypeId::of::<G>());
                set
            });
    }

    pub fn mark_typeid<G: GlobalEvent>(&mut self, typeid: TypeId) {
        info!(target: "ecs", "marking tag: {:?} with global event: {:?}", typeid, TypeId::of::<g>());
        self.events
            .entry(typeid)
            .and_modify(|set| {
                set.insert(TypeId::of::<G>());
            })
            .or_insert({
                let mut set = HashSet::<TypeId>::default();
                set.insert(TypeId::of::<G>());
                set
            });
    }

    pub fn is_marked<T: TagTrait, G: GlobalEvent>(&self) -> bool {
        let Some(events) = self.events.get(&TypeId::of::<T>()) else {
            return false;
        };

        events.contains(&TypeId::of::<G>())
    }

    pub fn clear(&mut self) {
        info!(target: "ECS", "Cleared global events");
        self.events.clear();
    }
}
