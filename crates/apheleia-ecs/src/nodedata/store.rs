use apheleia_types::slot_map::SlotMap;
use tracing::info;

use crate::{nodedata::definition::NodeData, types::NodeId};

pub struct NodeDataStore {
    data: SlotMap<NodeData>,
}
impl Default for NodeDataStore {
    fn default() -> Self {
        Self {
            data: SlotMap::new(1),
        }
    }
}
impl NodeDataStore {
    #[inline]
    pub fn write_data(&mut self, id: NodeId, data: NodeData) {
        info!(target: "ECS", "Writing for ID: {}; NodeData: {:#?}", id, data);
        self.data.insert(id as u32, data);
    }

    #[inline]
    pub fn remove(&mut self, id: NodeId) {
        info!(target: "ECS", "Removed NodeData for ID: {}", id);
        self.data.remove(id as u32);
    }

    #[inline]
    pub fn get(&self, id: NodeId) -> Option<&NodeData> {
        self.data.get(id as u32)
    }

    #[inline]
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut NodeData> {
        self.data.get_mut(id as u32)
    }
}
