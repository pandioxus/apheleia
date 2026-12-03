use crate::style::{color::Color, modifiers::Modifiers};

pub mod color;
pub mod modifiers;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Style {
    pub fg: Color,
    pub bg: Color,
    pub bg_alpha: u8,

    pub modifiers: Modifiers,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            fg: Color::Default,
            bg: Color::Default,
            bg_alpha: 255,

            modifiers: Modifiers::empty(),
        }
    }
}
