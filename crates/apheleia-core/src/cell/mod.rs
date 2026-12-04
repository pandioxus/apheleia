use crate::style::{
    Style,
    color::{Color, standard_blend},
};

pub(crate) mod layered;

/// A single terminal cell, consisting of a character and its styling.
///
/// Cells are the basic unit of a terminal buffer. Each cell holds one
/// character along with the foreground, background, and modifier
/// attributes used to render it.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The character displayed in this cell.
    pub c: char,
    /// The visual style (colors, alpha, and modifiers) applied to this cell.
    pub style: Style,
}

impl Default for Cell {
    /// Creates an empty cell with the default character and default style.
    fn default() -> Self {
        Self {
            c: Default::default(),
            style: Default::default(),
        }
    }
}

impl Cell {
    /// Composites `upper_cell` onto this cell, as if `upper_cell` were drawn
    /// on top of `self`.
    ///
    /// The behavior is as follows:
    ///
    /// - If this cell's background is fully transparent (`bg_alpha == 0`),
    ///   it is replaced entirely by a copy of `upper_cell`.
    /// - If `upper_cell`'s background is fully transparent, it contributes
    ///   nothing and this cell is left unchanged.
    /// - Otherwise, the two cells are merged:
    ///   - The character is taken from `upper_cell`, unless `ignore_char` is
    ///     `true`, in which case this cell's character is kept.
    ///   - The modifiers and foreground color are taken from `upper_cell`.
    ///   - The background color is blended. If either background is
    ///     `Color::Default`, the non-default one is used as-is. If both are
    ///     explicit colors, they are alpha-blended using `standard_blend`
    ///     and the resulting alpha is stored in `bg_alpha`.
    ///
    /// # Parameters
    ///
    /// - `upper_cell`: The cell being drawn on top of this one.
    /// - `ignore_char`: If `true`, this cell's character is preserved rather
    ///   than being replaced by `upper_cell`'s character.
    pub fn blend(&mut self, upper_cell: &Cell, ignore_char: bool) {
        if self.style.bg_alpha == 0 {
            *self = upper_cell.clone();
            return;
        }

        if upper_cell.style.bg_alpha == 0 {
            return;
        }

        if !ignore_char {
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
