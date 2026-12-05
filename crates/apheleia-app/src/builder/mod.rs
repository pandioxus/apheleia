use apheleia_ecs::{
    commands::{
        WorldCommand,
        node::{CreateNode, NodeAddExtension, NodeSetData, NodeSubCommand},
        nodedata::CalculateGlobalBoundsForNode,
    },
    extension::traits::Extension,
    nodedata::definition::NodeData,
    types::NodeId,
};
use apheleia_types::{point::Point, size::Size};

use crate::{app::Apheleia, widget::Widget};

pub struct NodeBuilder<'w> {
    app: &'w mut Apheleia,

    id: NodeId,
    parent_id: NodeId,
    nodedata: NodeData,
    node_subcommands: Vec<Box<dyn NodeSubCommand>>,
    commands: Vec<Box<dyn WorldCommand>>,
}
impl<'w> NodeBuilder<'w> {
    pub fn new(parent_id: NodeId, app: &'w mut Apheleia) -> NodeBuilder<'w> {
        let id = app.get_world_mut().node_create();
        Self {
            app,

            id,
            parent_id,
            nodedata: NodeData::new(Point::zero(), Size::zero(), 0),
            node_subcommands: Default::default(),
            commands: Default::default(),
        }
    }

    pub fn set_z(mut self, z: i8) -> Self {
        self.nodedata.set_z(z);
        self
    }

    pub fn set_position(mut self, position: Point<i32>) -> Self {
        self.nodedata.set_bound_position(position);
        self
    }

    pub fn set_size(mut self, size: Size<u16>) -> Self {
        self.nodedata.set_bound_size(size);
        self
    }

    pub fn add_extension<T: Extension>(mut self, extension: T) -> Self {
        self.node_subcommands.push(NodeAddExtension::new(extension));
        self
    }

    pub fn create_child(mut self, f: impl FnOnce(NodeBuilder) -> NodeBuilder) -> Self {
        let builder = f(NodeBuilder::new(self.id, self.app));
        self.commands.append(&mut builder.build());
        self
    }

    pub fn widget(mut self, widget: impl Widget) -> Self {
        self.commands.append(&mut widget.build_commands(self.id));
        self
    }

    pub fn build(mut self) -> Vec<Box<dyn WorldCommand>> {
        self.node_subcommands.push(NodeSetData::new(self.nodedata));

        let mut commands: Vec<Box<dyn WorldCommand>> = vec![
            CreateNode::new(self.parent_id, self.id, self.node_subcommands),
            CalculateGlobalBoundsForNode::new(self.id),
        ];
        commands.append(&mut self.commands);
        commands
    }
}
