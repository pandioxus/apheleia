use apheleia_app::widget::Widget;
use apheleia_core::events::MouseEventKind;
use apheleia_ecs::{
    commands::{WorldCommand, extension::AddExtension, system::AddSystem},
    extension::traits::Extension,
    nodedata::definition::NodeData,
    query::Query,
    system::params::terminal_events::mouse::OnMouse,
};

use crate::{
    container::{
        background::{BackgroundExtension, render_background_extensions},
        border::{BorderExtension, render_border_extensions},
    },
    label::{LabelExtension, render_label_extensions},
};

#[derive(Debug)]
pub struct ButtonExtension;
impl Extension for ButtonExtension {}

pub struct ButtonWidget {
    label_ext: LabelExtension,
    border_ext: Option<BorderExtension>,
    background_ext: Option<BackgroundExtension>,
}
impl ButtonWidget {
    pub fn new(text: &str) -> Self {
        ButtonWidget {
            label_ext: {
                let mut ext = LabelExtension::new(text.to_string());
                ext.horizontal_alignment = crate::label::HorizontalAlignment::Center;
                ext.vertical_alignment = crate::label::VerticalAlignment::Center;
                ext
            },
            border_ext: Some(BorderExtension::default()),
            background_ext: None,
        }
    }
}
impl Widget for ButtonWidget {
    fn build_commands(self, id: apheleia_ecs::types::NodeId) -> Vec<Box<dyn WorldCommand>> {
        let mut commands: Vec<Box<dyn WorldCommand>> = Default::default();

        commands.push(AddExtension::new(id, ButtonExtension));
        commands.push(AddExtension::new(id, self.label_ext));
        commands.push(AddSystem::new(
            apheleia_ecs::types::SystemStage::Event,
            handle_button_press,
        ));
        commands.push(AddSystem::new(
            apheleia_ecs::types::SystemStage::Render,
            render_label_extensions,
        ));

        if let Some(border_ext) = self.border_ext {
            commands.push(AddExtension::new(id, border_ext));
            commands.push(AddSystem::new(
                apheleia_ecs::types::SystemStage::Render,
                render_border_extensions,
            ));
        }
        if let Some(background_ext) = self.background_ext {
            commands.push(AddExtension::new(id, background_ext));
            commands.push(AddSystem::new(
                apheleia_ecs::types::SystemStage::PreRender,
                render_background_extensions,
            ));
        }

        commands
    }
}

// TODO: Eventually make this into Query<NodeData, With<ButtonExtension>>
fn handle_button_press(mut mouse_events: OnMouse, query: Query<(NodeData, &ButtonExtension)>) {
    for event in mouse_events.iter() {
        if event.kind != MouseEventKind::Down(apheleia_core::events::MouseButton::Left) {
            continue;
        }

        let (x, y) = (event.column, event.row);
        for (data, _) in query.iter() {
            let bounds = data.get_global_bounds().as_ref().unwrap();
            let position = bounds.get_position();
            let size = bounds.get_size();

            if x >= position.x
                && x < position.x + size.w
                && y >= position.y
                && y < position.y + size.h
            {
                tracing::info!(target: "BUTTON", "Pressed");
            }
        }
    }
}
