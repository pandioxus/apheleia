pub mod bounds;
pub mod commands;
pub mod node;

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
    types::{NodeId, SystemStage, WorldRunStage},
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

    #[inline]
    pub fn get_nodedata(&self) -> &NodeDataStore {
        &self.nodedata
    }
    #[inline]
    pub fn get_nodedata_mut(&mut self) -> &mut NodeDataStore {
        &mut self.nodedata
    }

    #[inline]
    pub fn get_resources(&self) -> &ResourceStore {
        &self.resource_store
    }
    #[inline]
    pub fn get_resources_mut(&mut self) -> &mut ResourceStore {
        &mut self.resource_store
    }

    #[inline]
    pub fn get_extensions(&self) -> &ExtensionStore {
        &self.extension_store
    }
    #[inline]
    pub fn get_extensions_mut(&mut self) -> &mut ExtensionStore {
        &mut self.extension_store
    }

    #[inline]
    pub fn get_systems(&self) -> &SystemStore {
        &self.system_store
    }
    #[inline]
    pub fn get_systems_mut(&mut self) -> &mut SystemStore {
        &mut self.system_store
    }
    pub fn run_system_stage(&mut self, stage: SystemStage) {
        let ptr = self as *mut World;
        self.system_store.run_stage(stage, ptr);
    }

    #[inline]
    pub fn get_tags(&self) -> &TagRegistry {
        &self.tags_registry
    }
    #[inline]
    pub fn get_tags_mut(&mut self) -> &mut TagRegistry {
        &mut self.tags_registry
    }

    #[inline]
    pub fn get_local_events(&self) -> &LocalEventRegistry {
        &self.local_events
    }
    #[inline]
    pub fn get_local_events_mut(&mut self) -> &mut LocalEventRegistry {
        &mut self.local_events
    }

    #[inline]
    pub fn get_global_events(&self) -> &GlobalEventRegistry {
        &self.global_events
    }
    #[inline]
    pub fn get_global_events_mut(&mut self) -> &mut GlobalEventRegistry {
        &mut self.global_events
    }
}
