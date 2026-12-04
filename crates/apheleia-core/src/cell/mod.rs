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
///
/// The null character `'\0'` is treated as transparent: when a cell is
/// blended on top of another, a `'\0'` character leaves the underlying
/// character unchanged.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The character displayed in this cell. A value of `'\0'` means the
    /// cell has no character of its own and is transparent with respect to
    /// the character when blended.
    pub c: char,
    /// The visual style (colors, alpha, and modifiers) applied to this cell.
    pub style: Style,
}

impl Default for Cell {
    /// Creates an empty cell with the null character `'\0'` and the default
    /// style.
    fn default() -> Self {
        Self {
            c: '\0',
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
    ///   - The character is taken from `upper_cell`, unless it is `'\0'`, in
    ///     which case this cell's character is kept.
    ///   - The modifiers and foreground color are taken from `upper_cell`.
    ///   - The background color is blended. If either background is
    ///     `Color::Default`, the non-default one is used as-is. If both are
    ///     explicit colors, they are alpha-blended using `standard_blend`
    ///     and the resulting alpha is stored in `bg_alpha`.
    ///
    /// # Parameters
    ///
    /// - `upper_cell`: The cell being drawn on top of this one.
    pub fn blend(&mut self, upper_cell: &Cell) {
        if self.style.bg_alpha == 0 {
            *self = upper_cell.clone();
            return;
        }

        if upper_cell.style.bg_alpha == 0 {
            return;
        }

        if upper_cell.c != '\0' {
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
