use apheleia_app::widget::Widget;
use apheleia_core::style::Style;
use apheleia_ecs::{
    canvas::Canvas,
    commands::{extension::AddExtension, node::NodeAddExtension, system::AddSystem},
    extension::traits::Extension,
    query::Query,
};
use apheleia_types::point::Point;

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

#[derive(Debug, Default)]
pub struct LabelExtension {
    pub text: String,
    pub style: Style,

    pub horizontal_alignment: HorizontalAlignment,
    pub vertical_alignment: VerticalAlignment,
}
impl Extension for LabelExtension {}
impl LabelExtension {
    pub fn new(text: String) -> Self {
        Self {
            text,
            ..Default::default()
        }
    }
}

#[derive(Default)]
pub struct LabelWidget {
    label_ext: LabelExtension,
}
impl LabelWidget {
    pub fn new(text: String) -> Self {
        Self {
            label_ext: LabelExtension::new(text),
        }
    }

    pub fn set_style(mut self, style: Style) -> Self {
        self.label_ext.style = style;
        self
    }

    pub fn set_alignment(
        mut self,
        horizontal: HorizontalAlignment,
        vertical: VerticalAlignment,
    ) -> Self {
        self.label_ext.horizontal_alignment = horizontal;
        self.label_ext.vertical_alignment = vertical;
        self
    }
}
impl Widget for LabelWidget {
    fn build_commands(
        self,
        id: apheleia_ecs::types::NodeId,
    ) -> Vec<Box<dyn apheleia_ecs::commands::WorldCommand>> {
        vec![
            AddExtension::new(id, self.label_ext),
            AddSystem::new(
                apheleia_ecs::types::SystemStage::Render,
                render_label_extensions,
            ),
        ]
    }
}

fn render_label_extensions(query: Query<(&LabelExtension, Canvas)>) {
    for (ext, canvas) in query.iter() {
        let mut position = Point::<u16>::zero();

        // position.x = match ext.horizontal_alignment {}

        //         let mut position = Vec2::zero();
        //
        position.x = match ext.horizontal_alignment {
            HorizontalAlignment::Left => 0,
            HorizontalAlignment::Center => (canvas.size.x / 2) - (ext.text.len() / 2) as u32,
            HorizontalAlignment::Right => canvas.size.x - ext.text.len() as u32,
        };
        position.y = match ext.vertical_alignment {
            VerticalAlignment::Top => 0,
            VerticalAlignment::Center => canvas.size.y / 2,
            VerticalAlignment::Bottom => canvas.size.y - 1,
        };
        //
        //         canvas.write_rich_string(position, &ext.text);
    }
}
