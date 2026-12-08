use std::{
    any::{Any, TypeId},
    collections::HashSet,
    default,
    fmt::Debug,
};

use rustc_hash::FxHashMap;
use tracing::info;

use crate::types::NodeId;

pub trait LocalEvent: Any + Debug + 'static {}

#[derive(Debug)]
pub struct RenderEvent;
impl LocalEvent for RenderEvent {}

#[derive(Default)]
pub struct LocalEventRegistry {
    events: FxHashMap<TypeId, HashSet<NodeId>>,
}
impl LocalEventRegistry {
    pub fn mark<T: LocalEvent>(&mut self, id: NodeId) {
        info!(target: "ECS", "Marked NodeID: {} with local event: {:?}", id, TypeId::of::<T>());
        self.events
            .entry(TypeId::of::<T>())
            .and_modify(|set| {
                set.insert(id);
            })
            .or_insert({
                let mut set = HashSet::<NodeId>::default();
                set.insert(id);
                set
            });
    }

    pub fn is_node_marked<T: LocalEvent>(&self, id: NodeId) -> bool {
        if let Some(ids) = self.events.get(&TypeId::of::<T>()) {
            return ids.contains(&id);
        }
        false
    }

    pub fn get_nodes<T: LocalEvent>(&mut self) -> &HashSet<NodeId> {
        self.events.get(&TypeId::of::<T>()).unwrap()
    }

    pub fn clear(&mut self) {
        info!(target: "ECS", "Cleared all local events");
        self.events.clear();
    }
}
