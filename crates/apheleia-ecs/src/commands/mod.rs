pub mod extension;
pub mod node;
pub mod nodedata;
pub mod resource;
pub mod system;

use std::fmt::Debug;

use crate::world::World;

pub trait WorldCommand: Debug {
    fn execute(self: Box<Self>, world: &mut World);
}
