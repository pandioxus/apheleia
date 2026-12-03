use crate::style::{color::Color, modifiers::Modifiers};

pub mod color;
pub mod modifiers;

/// The visual appearance of a terminal cell: its colors and text modifiers.
///
/// `bg_alpha` controls how much of the background color is applied when the
/// cell is composited over what lies beneath it. A value of `255` is fully
/// opaque, and `0` is fully transparent, in which case the background color is
/// ignored.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Style {
    pub fg: Color,
    pub bg: Color,
    pub bg_alpha: u8,

    pub modifiers: Modifiers,
}
impl Default for Style {
    /// Returns a style with default foreground and background colors, a fully
    /// opaque background, and no modifiers applied.
    fn default() -> Self {
        Self {
            fg: Color::Default,
            bg: Color::Default,
            bg_alpha: 255,

            modifiers: Modifiers::empty(),
        }
    }
}
