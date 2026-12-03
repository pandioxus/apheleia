/// A terminal color, either a named color, an ANSI palette index, or an RGB value.
///
/// Named variants map to the standard 16-color palette, with `Dark*` variants
/// being the darker counterparts of their bright forms. `Default` defers to the
/// terminal's own foreground or background color. Use [`Color::Ansi`] to pick
/// any of the 256 palette entries, and [`Color::RGB`] for 24-bit color.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Color {
    Default,

    Black,
    DarkGrey,

    DarkRed,
    Red,

    DarkGreen,
    Green,

    DarkYellow,
    Yellow,

    DarkBlue,
    Blue,

    DarkMagenta,
    Magenta,

    DarkCyan,
    Cyan,

    Grey,
    White,

    /// An entry from the 256-color ANSI palette.
    ///
    /// Indices 0 through 15 are the standard colors, 16 through 231 form a
    /// 6×6×6 color cube, and 232 through 255 are a grayscale ramp.
    Ansi(u8),

    /// A 24-bit RGB color with red, green, and blue components from 0 to 255.
    RGB {
        r: u8,
        g: u8,
        b: u8,
    },
}

/// Composites an upper color over a lower color using standard alpha blending.
///
/// Both colors are given as `(r, g, b)` tuples with accompanying alpha values,
/// where `0` is fully transparent and `255` is fully opaque. Returns the
/// resulting `(r, g, b, a)` after blending, with each channel rounded to the
/// nearest integer.
pub fn standard_blend(
    lower_color: (u8, u8, u8),
    lower_alpha: u8,
    upper_color: (u8, u8, u8),
    upper_alpha: u8,
) -> (u8, u8, u8, u8) {
    let lower_alpha = lower_alpha as f32 / 255f32;
    let upper_alpha = upper_alpha as f32 / 255f32;
    let alpha = upper_alpha + (lower_alpha * (1f32 - upper_alpha));

    (
        ((upper_color.0 as f32 * upper_alpha)
            + (lower_color.0 as f32 * lower_alpha * (1f32 - upper_alpha)) / alpha)
            .round() as u8,
        ((upper_color.1 as f32 * upper_alpha)
            + (lower_color.1 as f32 * lower_alpha * (1f32 - upper_alpha)) / alpha)
            .round() as u8,
        ((upper_color.2 as f32 * upper_alpha)
            + (lower_color.2 as f32 * lower_alpha * (1f32 - upper_alpha)) / alpha)
            .round() as u8,
        (alpha * 255f32).round() as u8,
    )
}

/// Selects whether a color is applied to the foreground or the background.
///
/// Used by [`Color::to_rgba`] to resolve [`Color::Default`] to the matching
/// default color for that role.
pub enum ColorType {
    Fg,
    Bg,
}
impl Color {
    /// Converts this color to its approximate `(r, g, b)` value.
    ///
    /// Named and ANSI colors are mapped to fixed RGB values that approximate a
    /// typical terminal palette, since the actual values depend on the user's
    /// terminal theme. [`Color::Default`] resolves to white for
    /// [`ColorType::Fg`] and black for [`ColorType::Bg`].
    ///
    /// The `color_type` argument only affects [`Color::Default`]; all other
    /// variants ignore it.
    pub fn to_rgba(&self, color_type: ColorType) -> (u8, u8, u8) {
        match self {
            Color::Default => match color_type {
                ColorType::Fg => (255, 255, 255),
                ColorType::Bg => (0, 0, 0),
            },

            Color::Black => (0, 0, 0),
            Color::DarkGrey => (100, 100, 100),
            Color::DarkRed => (128, 0, 0),
            Color::Red => (255, 0, 0),
            Color::DarkGreen => (0, 128, 0),
            Color::Green => (0, 255, 0),
            Color::DarkYellow => (128, 128, 0),
            Color::Yellow => (255, 255, 0),
            Color::DarkBlue => (0, 0, 128),
            Color::Blue => (0, 0, 255),
            Color::DarkMagenta => (128, 0, 128),
            Color::Magenta => (255, 0, 255),
            Color::DarkCyan => (0, 128, 128),
            Color::Cyan => (0, 255, 255),
            Color::Grey => (192, 192, 192),
            Color::White => (255, 255, 255),

            Color::Ansi(v) => {
                match v {
                    // Standard 16 colors
                    0 => (0, 0, 0),
                    1 => (128, 0, 0),
                    2 => (0, 128, 0),
                    3 => (128, 128, 0),
                    4 => (0, 0, 128),
                    5 => (128, 0, 128),
                    6 => (0, 128, 128),
                    7 => (192, 192, 192),
                    8 => (100, 100, 100),
                    9 => (255, 0, 0),
                    10 => (0, 255, 0),
                    11 => (255, 255, 0),
                    12 => (0, 0, 255),
                    13 => (255, 0, 255),
                    14 => (0, 255, 255),
                    15 => (255, 255, 255),
                    // 216 Color Cube (16..=231)
                    16..=231 => {
                        let i = v - 16;
                        let r = i / 36;
                        let g = (i % 36) / 6;
                        let b = i % 6;
                        let steps = [0, 95, 135, 175, 215, 255];
                        (steps[r as usize], steps[g as usize], steps[b as usize])
                    }
                    // Grayscale ramp (232..=255)
                    232..=255 => {
                        let gray = 8 + (v - 232) * 10;
                        (gray, gray, gray)
                    }
                }
            }
            Color::RGB { r, g, b } => (*r, *g, *b),
        }
    }
}
