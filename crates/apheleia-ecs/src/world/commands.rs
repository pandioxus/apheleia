use std::mem::take;

use tracing::info;

use crate::{commands::WorldCommand, world::World};

impl World {
    #[inline]
    pub fn insert_command(&mut self, command: Box<dyn WorldCommand>) {
        info!(target: "ECS", "Inserted WorldCommand: {:?}", command);
        self.world_commands.push(command);
    }

    #[inline]
    pub fn append_commands(&mut self, commands: &mut Vec<Box<dyn WorldCommand>>) {
        info!(target: "ECS", "Appended WorldCommands: {:?}", commands);
        self.world_commands.append(commands);
    }

    #[inline]
    pub fn execute_commands(&mut self) {
        info!(target: "ECS", "Executing {} WorldCommands", self.world_commands.len());
        let commands = take(&mut self.world_commands);
        for command in commands {
            command.execute(self);
        }
    }
}
