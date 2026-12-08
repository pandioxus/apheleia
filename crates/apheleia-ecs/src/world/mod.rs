pub mod bounds;
pub mod commands;
pub mod extensions;
pub mod global_events;
pub mod local_events;
pub mod node;
pub mod nodedata;
pub mod resource;
pub mod systems;
pub mod tags;

use std::{cell::RefCell, rc::Rc};

use apheleia_core::{buffer::Buffer, events::TerminalEvent};
use apheleia_types::id_gen::IdGenerator;
use tree_ds::prelude::{Node, Tree};

use crate::{
    commands::WorldCommand,
    extension::store::ExtensionStore,
    global_events::GlobalEventRegistry,
    local_events::LocalEventRegistry,
    nodedata::store::NodeDataStore,
    resource::store::ResourceStore,
    system::store::SystemStore,
    tags::TagRegistry,
    types::{NodeId, WorldRunStage},
};

pub struct World {
    pub is_running: bool,
    pub terminal_size: (u16, u16),
    pub buffer: Rc<RefCell<Buffer>>,

    pub app_events: Vec<TerminalEvent>,
    pub current_stage: WorldRunStage,

    nodeid_gen: IdGenerator<NodeId>,
    registered_nodeids: Vec<NodeId>,
    pub relations: Tree<NodeId, NodeId>,

    nodedata: NodeDataStore,
    resource_store: ResourceStore,
    extension_store: ExtensionStore,
    system_store: SystemStore,

    tags_registry: TagRegistry,
    local_events: LocalEventRegistry,
    global_events: GlobalEventRegistry,

    world_commands: Vec<Box<dyn WorldCommand>>,
}
impl World {
    pub fn new(terminal_size: (u16, u16)) -> Self {
        let mut relations = Tree::<NodeId, NodeId>::new(None);
        relations.add_node(Node::new(0, None), None).ok();

        Self {
            is_running: true,
            current_stage: WorldRunStage::Startup,

            terminal_size,
            buffer: Rc::new(RefCell::new(Buffer::new(terminal_size))),

            app_events: Default::default(),

            nodeid_gen: IdGenerator::new(1), // 0 is reserved for terminal 'root'
            registered_nodeids: Default::default(),
            relations,

            nodedata: Default::default(),
            resource_store: Default::default(),
            extension_store: Default::default(),
            system_store: Default::default(),

            tags_registry: Default::default(),
            local_events: Default::default(),
            global_events: Default::default(),

            world_commands: Default::default(),
        }
    }
}
