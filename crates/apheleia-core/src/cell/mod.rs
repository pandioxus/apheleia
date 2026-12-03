use crate::style::{
    Style,
    color::{Color, standard_blend},
};

pub(crate) mod layered;

/// A single character position in a terminal buffer, paired with its style.
///
/// Cells are stacked and composited when a buffer is rendered, so a cell with a
/// transparent background (`style.bg_alpha == 0`) lets the cells beneath it show
/// through.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The character displayed in this cell.
    pub c: char,

    /// The colors and modifiers applied to this cell.
    pub style: Style,
}

impl Default for Cell {
    /// Returns an empty cell containing a null character with the default style.
    fn default() -> Self {
        Self {
            c: Default::default(),
            style: Default::default(),
        }
    }
}
impl Cell {
    pub fn blend(&mut self, upper_cell: &Cell, ignore_char: bool) {
        if self.style.bg_alpha == 0 {
            *self = upper_cell.clone();
            return;
        }

        if upper_cell.style.bg_alpha == 0 {
            return;
        }

        if ignore_char {
            self.c = upper_cell.c;
        }
        self.style.modifiers = upper_cell.style.modifiers;
        let mut bg_alpha = 255;
        self.style.bg = match (self.style.bg, upper_cell.style.bg) {
            (Color::Default, _) => upper_cell.style.bg,
            (_, Color::Default) => self.style.bg,
            (_, _) => {
                let (r, g, b, a) = standard_blend(
                    self.style.bg.to_rgba(crate::style::color::ColorType::Bg),
                    self.style.bg_alpha,
                    upper_cell
                        .style
                        .bg
                        .to_rgba(crate::style::color::ColorType::Bg),
                    upper_cell.style.bg_alpha,
                );

                bg_alpha = a;
                Color::RGB { r, g, b }
            }
        };
        self.style.bg_alpha = bg_alpha;
        self.style.fg = upper_cell.style.fg;
    }
}
