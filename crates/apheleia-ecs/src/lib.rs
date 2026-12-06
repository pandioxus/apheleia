pub mod canvas;
pub mod commands;
pub mod extension;
pub mod global_events;
pub mod local_events;
pub mod nodedata;
pub mod query;
pub mod resource;
pub mod system;
pub mod tags;
pub mod world;

pub mod types {
    pub type NodeId = u16;

    #[derive(PartialEq, Eq, Debug)]
    pub enum WorldRunStage {
        Startup,
        RenderClear,

        Event,
        Update,
        Render,
    }

    #[derive(PartialEq, Eq, Debug)]
    pub enum SystemStage {
        Event = 0,

        PreUpdate = 1,
        Update = 2,
        PostUpdate = 3,

        PreRender = 4,
        Render = 5,
        PostRender = 6,
    }
}
