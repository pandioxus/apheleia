use apheleia_app::widget::Widget;
use apheleia_core::style::color::Color;
use apheleia_ecs::commands::{WorldCommand, extension::AddExtension, system::AddSystem};

use crate::container::{
    background::{BackgroundExtension, render_background_extensions},
    border::{BorderExtension, render_border_extensions},
};

#[derive(Debug)]
pub struct ContainerWidget {
    border_ext: Option<BorderExtension>,
    background_ext: Option<BackgroundExtension>,
}
impl ContainerWidget {
    pub fn new() -> Self {
        Self {
            border_ext: None,
            background_ext: None,
        }
    }

    pub fn background(mut self, color: Color, alpha: u8) -> Self {
        self.background_ext = Some(BackgroundExtension::new(color, alpha));
        self
    }

    pub fn none(mut self) -> Self {
        self.border_ext = None;
        self
    }

    pub fn boxed(mut self) -> Self {
        self.border_ext = Some(BorderExtension::boxed());
        self
    }

    pub fn rounded(mut self) -> Self {
        self.border_ext = Some(BorderExtension::rounded());
        self
    }

    pub fn heavy(mut self) -> Self {
        self.border_ext = Some(BorderExtension::heavy());
        self
    }

    pub fn double(mut self) -> Self {
        self.border_ext = Some(BorderExtension::double());
        self
    }

    pub fn set_border_ext(mut self, border: BorderExtension) -> Self {
        self.border_ext = Some(border);
        self
    }
}
impl Widget for ContainerWidget {
    fn build_commands(
        self,
        id: apheleia_ecs::types::NodeId,
    ) -> Vec<Box<dyn apheleia_ecs::commands::WorldCommand>> {
        let mut vec: Vec<Box<dyn WorldCommand>> = Default::default();

        if let Some(ext) = self.background_ext {
            vec.push(AddExtension::new(id, ext));
            vec.push(AddSystem::new(
                apheleia_ecs::types::SystemStage::PreRender,
                render_background_extensions,
            ));
        }

        if let Some(ext) = self.border_ext {
            vec.push(AddExtension::new(id, ext));
            vec.push(AddSystem::new(
                apheleia_ecs::types::SystemStage::Render,
                render_border_extensions,
            ));
        }
        vec
    }
}
