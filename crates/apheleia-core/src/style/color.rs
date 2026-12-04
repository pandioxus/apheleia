/// A terminal color.
///
/// Variants cover the named colors from the standard 16-color palette, an
/// indexed ANSI color, and a 24-bit RGB color. `Default` means "use the
/// terminal's own default foreground or background" and has no fixed RGB
/// value until it is resolved with [`Color::to_rgba`].
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Color {
    /// The terminal's default foreground or background color.
    Default,

    /// Pure black (ANSI 0).
    Black,
    /// Dark grey, also known as bright black (ANSI 8).
    DarkGrey,

    /// Dark red (ANSI 1).
    DarkRed,
    /// Bright red (ANSI 9).
    Red,

    /// Dark green (ANSI 2).
    DarkGreen,
    /// Bright green (ANSI 10).
    Green,

    /// Dark yellow, often rendered as brown (ANSI 3).
    DarkYellow,
    /// Bright yellow (ANSI 11).
    Yellow,

    /// Dark blue (ANSI 4).
    DarkBlue,
    /// Bright blue (ANSI 12).
    Blue,

    /// Dark magenta (ANSI 5).
    DarkMagenta,
    /// Bright magenta (ANSI 13).
    Magenta,

    /// Dark cyan (ANSI 6).
    DarkCyan,
    /// Bright cyan (ANSI 14).
    Cyan,

    /// Light grey, also known as white in the dim sense (ANSI 7).
    Grey,
    /// Bright white (ANSI 15).
    White,

    /// An indexed color from the 256-color ANSI palette.
    ///
    /// Indices 0–15 are the standard and bright colors, 16–231 form a
    /// 6×6×6 color cube, and 232–255 form a grayscale ramp.
    Ansi(u8),

    /// A 24-bit true color with explicit red, green, and blue components.
    RGB {
        /// Red component, from 0 to 255.
        r: u8,
        /// Green component, from 0 to 255.
        g: u8,
        /// Blue component, from 0 to 255.
        b: u8,
    },
}

/// Alpha-composites an upper color over a lower color using the standard
/// "over" operator.
///
/// Each color is given as an `(r, g, b)` triple paired with an alpha value
/// in the range `0..=255`, where `0` is fully transparent and `255` is fully
/// opaque. The result is returned as `(r, g, b, a)`, with the blended color
/// channels and the combined alpha.
///
/// The combined alpha is `upper_alpha + lower_alpha * (1 - upper_alpha)`,
/// computed on the normalized `0.0..=1.0` scale. Each color channel is then
/// weighted by its contribution to that alpha. If the combined alpha is zero,
/// the color channels are divided by zero and will be `NaN`, which the
/// `as u8` cast turns into `0`.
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

/// Selects which role a color plays, which determines the fallback RGB
/// value for [`Color::Default`].
pub enum ColorType {
    /// Foreground text color.
    Fg,
    /// Background color.
    Bg,
}

impl Color {
    /// Converts this color to an `(r, g, b)` triple.
    ///
    /// Named and ANSI colors map to fixed values. `Color::Default` maps to
    /// white for [`ColorType::Fg`] and black for [`ColorType::Bg`], so the
    /// result depends on which role the color is used for. `Color::RGB`
    /// returns its components unchanged.
    ///
    /// For `Color::Ansi`, indices outside `0..=255` cannot occur because the
    /// field is a `u8`, so the match is exhaustive.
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
