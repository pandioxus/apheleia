use std::fmt::Debug;

use crate::{
    commands::WorldCommand,
    system::definitions::{IntoSystem, System},
    types::SystemStage,
    world::World,
};

pub struct AddSystem {
    pub stage: SystemStage,
    pub system: Box<dyn System>,
}

impl Debug for AddSystem {
    /// Formats the command for debugging purposes.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AddSystem")
            .field("stage", &self.stage)
            .field("type_id", &self.system.id())
            .finish()
    }
}

impl AddSystem {
    pub fn new<Params>(stage: SystemStage, system: impl IntoSystem<Params>) -> Box<Self> {
        Box::new(Self {
            stage,
            system: system.into_system(),
        })
    }
}

impl WorldCommand for AddSystem {
    fn execute(self: Box<Self>, world: &mut World) {
        world
            .get_systems_mut()
            .add_system_boxed(self.stage, self.system);
    }
}
