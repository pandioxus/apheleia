use apheleia_ecs::commands::WorldCommand;

pub trait Widget {
    fn build_commands(self) -> Vec<Box<dyn WorldCommand>>;
}
