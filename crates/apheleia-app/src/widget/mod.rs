use apheleia_ecs::{commands::WorldCommand, types::NodeId};

pub trait Widget {
    fn build_commands(self, id: NodeId) -> Vec<Box<dyn WorldCommand>>;
}
