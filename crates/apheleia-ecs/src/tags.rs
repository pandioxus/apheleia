use std::{
    any::{Any, TypeId},
    collections::HashSet,
    fmt::Debug,
};

use rustc_hash::FxHashMap;
use tracing::info;

use crate::{types::NodeId, world::node};

pub trait TagTrait: Any + Debug + 'static {}

#[derive(Default)]
pub struct TagRegistry {
    nodes: FxHashMap<TypeId, HashSet<NodeId>>,
    tags: FxHashMap<NodeId, HashSet<TypeId>>,
}
impl TagRegistry {
    pub fn tag_node<T: TagTrait>(&mut self, id: NodeId) {
        info!(target: "ECS", "Tagged node: {} with Type {:?}", id, TypeId::of::<T>());
        self.nodes
            .entry(TypeId::of::<T>())
            .and_modify(|set| {
                set.insert(id);
            })
            .or_insert({
                let mut set = HashSet::<NodeId>::default();
                set.insert(id);
                set
            });

        self.tags
            .entry(id)
            .and_modify(|set| {
                set.insert(TypeId::of::<T>());
            })
            .or_insert({
                let mut set = HashSet::<TypeId>::default();
                set.insert(TypeId::of::<T>());
                set
            });
    }

    pub fn is_node_tagged<T: TagTrait>(&self, id: NodeId) -> bool {
        let Some(nodes) = self.nodes.get(&TypeId::of::<T>()) else {
            return false;
        };

        nodes.contains(&id)
    }

    pub fn get_tags_for_node(&self, id: NodeId) -> Option<&HashSet<TypeId>> {
        let Some(tags) = self.tags.get(&id) else {
            return None;
        };

        Some(tags)
    }

    pub fn get_nodes_tagged<T: TagTrait>(&self) -> Option<&HashSet<NodeId>> {
        let Some(nodes) = self.nodes.get(&TypeId::of::<T>()) else {
            return None;
        };

        Some(nodes)
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
    }
}
