use crate::{commands::WorldCommand, nodedata::definition::NodeData, types::NodeId};

#[derive(Debug)]
pub struct SetNodeData(pub NodeId, pub NodeData);
impl SetNodeData {
    pub fn new(id: NodeId, data: NodeData) -> Box<Self> {
        Box::new(Self(id, data))
    }
}
impl WorldCommand for SetNodeData {
    fn execute(self: Box<Self>, world: &mut crate::world::World) {
        world.get_nodedata_mut().write_data(self.0, self.1);
    }
}

#[derive(Debug)]
pub struct CalculateGlobalBoundsForNode(pub NodeId);
impl CalculateGlobalBoundsForNode {
    pub fn new(id: NodeId) -> Box<Self> {
        Box::new(Self(id))
    }
}
impl WorldCommand for CalculateGlobalBoundsForNode {
    fn execute(self: Box<Self>, world: &mut crate::world::World) {
        let bounds = world.calculate_global_bounds(self.0);
        world
            .get_nodedata_mut()
            .get_mut(self.0)
            .expect("NodeData not found for ID")
            .set_global_bounds(bounds);
    }
}
