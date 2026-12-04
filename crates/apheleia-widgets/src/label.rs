use apheleia_app::widget::Widget;
use apheleia_ecs::extension::traits::Extension;

#[derive(Default, Debug)]
pub enum HorizontalAlignment {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Default, Debug)]
pub enum VerticalAlignment {
    #[default]
    Top,
    Center,
    Bottom,
}

pub struct LabelWidget {
    label_ext: LabelExtension,
}
impl Widget for LabelWidget {
    fn build_commands(self) -> Vec<Box<dyn apheleia_ecs::commands::WorldCommand>> {}
}

#[derive(Debug, Default)]
pub struct LabelExtension {
    pub text: String,

    pub horizontal_alignment: HorizontalAlignment,
    pub vertical_alignment: VerticalAlignment,
}
impl Extension for LabelExtension {}
