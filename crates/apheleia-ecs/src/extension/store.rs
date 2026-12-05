use std::any::{Any, TypeId};

use rustc_hash::FxHashMap;
use sparseset::SparseSet;
use tracing::info;

use crate::{extension::traits::Extension, types::NodeId};

trait ExtensionContainer<T: Extension>: Any {
    fn insert(&mut self, id: NodeId, extension: T);
    /// Returns True if extension existed an is successfully removed, else False
    fn remove(&mut self, id: NodeId) -> bool;

    fn get_nodes(&self) -> &Vec<u16>;
    fn get(&self, id: NodeId) -> Option<&T>;
    fn get_mut(&mut self, id: NodeId) -> Option<&mut T>;
}

struct ExtensionPool<T: Extension> {
    extensions: SparseSet<T>,
    nodeids: Vec<NodeId>,
}
impl<T: Extension> Default for ExtensionPool<T> {
    fn default() -> Self {
        Self {
            extensions: SparseSet::with_capacity(NodeId::MAX as usize),
            nodeids: Default::default(),
        }
    }
}

impl<T: Extension> ExtensionContainer<T> for ExtensionPool<T> {
    fn insert(&mut self, id: NodeId, extension: T) {
        self.nodeids.push(id);
        self.extensions.insert(id as usize, extension);
    }

    fn remove(&mut self, id: NodeId) -> bool {
        self.nodeids.retain(|&x| x != id);
        if let Some(_) = self.extensions.remove(id as usize) {
            return true;
        }

        false
    }

    fn get_nodes(&self) -> &Vec<u16> {
        &self.nodeids
    }

    fn get(&self, id: NodeId) -> Option<&T> {
        self.extensions.get(id as usize)
    }
    fn get_mut(&mut self, id: NodeId) -> Option<&mut T> {
        self.extensions.get_mut(id as usize)
    }
}

#[derive(Default)]
pub(crate) struct ExtensionStore {
    pools: FxHashMap<TypeId, Box<dyn Any>>,
}
impl ExtensionStore {
    pub fn register_extension<T: Extension>(&mut self) {
        self.pools
            .entry(TypeId::of::<T>())
            .or_insert(Box::new(ExtensionPool::<T>::default()));
    }

    pub fn add_extension<T: Extension>(&mut self, node_id: NodeId, extension: T) {
        info!(target: "ECS", "Binding ID: {} with extension: {:#?} of TypeID: {:?}", node_id, extension, TypeId::of::<T>());

        if let Some(pool) = self.pools.get_mut(&TypeId::of::<T>()) {
            pool.downcast_mut::<ExtensionPool<T>>()
                .expect("Couldn't downcast extension pool")
                .insert(node_id, extension);
            return;
        }

        let mut pool = ExtensionPool::<T>::default();
        pool.insert(node_id, extension);
        self.pools.insert(TypeId::of::<T>(), Box::new(pool));
    }

    pub fn get_nodes_with_extension<T: Extension>(&self) -> Option<&Vec<u16>> {
        let Some(pool) = self.pools.get(&TypeId::of::<T>()) else {
            return None;
        };

        Some(
            pool.downcast_ref::<ExtensionPool<T>>()
                .expect("Couldn't downcast extension pool")
                .get_nodes(),
        )
    }

    pub fn get_extension<T: Extension>(&self, node_id: NodeId) -> Option<&T> {
        let Some(pool) = self.pools.get(&TypeId::of::<T>()) else {
            return None;
        };

        pool.downcast_ref::<ExtensionPool<T>>()
            .expect("Couldn't downcast extension pool")
            .get(node_id)
    }
    pub fn get_extension_mut<T: Extension>(&mut self, node_id: NodeId) -> Option<&mut T> {
        let Some(pool) = self.pools.get_mut(&TypeId::of::<T>()) else {
            return None;
        };

        pool.downcast_mut::<ExtensionPool<T>>()
            .expect("Couldn't downcast extension pool")
            .get_mut(node_id)
    }

    pub fn remove_extension<T: Extension>(&mut self, node_id: NodeId) {
        let Some(pool) = self.pools.get_mut(&TypeId::of::<T>()) else {
            return;
        };

        let result = pool
            .downcast_mut::<ExtensionPool<T>>()
            .expect("Couldn't downcast extension pool")
            .remove(node_id);

        if result {
            info!(target: "ECS", "Removed extension of TypeID: {:?} from NodeID: {}", TypeId::of::<T>(), node_id);
        } else {
            info!(target: "ECS", "Tried to remove extension of TypeID: {:?} but NodeID: {} isn't binded with one", TypeId::of::<T>(), node_id);
        }
    }
}
