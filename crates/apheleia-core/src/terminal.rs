use std::{
    env,
    io::{self, Stdout, Write, stdout},
    mem::take,
    sync::mpsc,
    thread,
    time::Duration,
};

use crossterm::{
    cursor::{self, MoveTo},
    event::{self},
    execute, queue,
    style::{
        self, Color, Print, SetAttribute, SetAttributes, SetBackgroundColor, SetForegroundColor,
    },
    terminal::Clear,
};
use tracing::info;

use crate::{
    buffer::Buffer,
    cell::layered::LayeredCellsTrait,
    events::CrosstermEvent,
    style::{Style, modifiers::Modifiers},
};

static mut QUEUE_COUNT: u32 = 0;

/// The color depth the terminal supports.
#[derive(Debug)]
pub enum ColorSpace {
    Monochrome,
    Ansi,
    HighColor,
    TrueColor,
}

/// The capability of what the current terminal is able to display.
#[derive(Debug)]
pub struct TerminalCapabilities {
    /// The color depth the terminal supports.
    pub color_space: ColorSpace,
}

/// A handle to the terminal used for drawing frames and reading input events.
///
/// `Terminal` owns the output stream and the detected [`TerminalCapabilities`].
/// Create one with [`Terminal::new`], call [`Terminal::init`] before drawing,
/// and use [`Terminal::render_update`] or [`Terminal::render_clear`] to write a
/// [`Buffer`] to the screen.
pub struct Terminal {
    // TODO: Temporary, eventually abstract this into the backend
    stdout: Stdout,

    /// The color and feature support detected for this terminal.
    pub capabilities: TerminalCapabilities,
}
impl Terminal {
    /// Creates a new `Terminal` attached to standard output.
    ///
    /// This detects the terminal's capabilities but does not change terminal
    /// state. Call [`Terminal::init`] to prepare the terminal for rendering.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            stdout: stdout(),
            capabilities: get_capabilites(),
        }
    }

    /// Prepares the terminal for rendering by hiding the cursor.
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal command cannot be written to standard output.
    pub fn init(&mut self) -> io::Result<()> {
        execute!(self.stdout, cursor::Hide)?;
        // TODO: Use alternate screen

        Ok(())
    }

    /// Returns the current terminal size as `(columns, rows)`.
    ///
    /// # Errors
    ///
    /// Returns an error if the size cannot be queried from the terminal.
    pub fn get_size(&mut self) -> Result<(u16, u16), io::Error> {
        crossterm::terminal::size()
    }

    /// Starts a background thread that forwards terminal input and timing events.
    ///
    /// The returned receiver yields [`CrosstermEvent::Event`] for each input
    /// event, and [`CrosstermEvent::Tick`] roughly every 16 milliseconds when no
    /// input arrives. The thread exits once the receiver is dropped.
    pub fn events(&mut self) -> mpsc::Receiver<CrosstermEvent> {
        let (tx, rx) = mpsc::channel::<CrosstermEvent>();
        let tick_rate = Duration::from_millis(16);

        thread::spawn(move || {
            loop {
                if event::poll(tick_rate).unwrap_or(false) {
                    if let Ok(event) = event::read()
                        && tx.send(CrosstermEvent::Event(event)).is_err()
                    {
                        break;
                    }
                } else if tx.send(CrosstermEvent::Tick).is_err() {
                    break;
                }
            }
        });

        rx
    }

    /// Draws only the cells that changed since the last render.
    ///
    /// Changed cells are sorted by position, adjacent cells with the same style
    /// are batched into a single write, and the buffer's changed-cell list is
    /// consumed. Cells whose result has a background alpha of zero, or which have
    /// no result, are drawn as spaces. The output is flushed before returning.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to or flushing standard output fails.
    pub fn render_update(&mut self, buffer: &mut Buffer) -> io::Result<()> {
        info!(target: "CORE", "RENDER UPDATE - Started");

        let mut dirty_cells = take(buffer.get_dirty());
        dirty_cells.sort_unstable_by_key(|v| (v.1, v.0));
        dirty_cells.dedup();

        let mut batch_text = String::new();
        let mut current_style = Style::default();
        let mut current_pos = (0u16, 0u16);
        let mut offset_x = 0u16;

        unsafe {
            QUEUE_COUNT = 0;
        }
        for (x, y) in dirty_cells {
            if current_pos.1 != y || current_pos.0 + offset_x != x {
                queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                batch_text.clear();
                current_pos = (x, y);
                current_style = Style::default();
                offset_x = 0;
            }

            let (cell, layered_cells) = buffer.get_mut((current_pos.0 + offset_x, current_pos.1));
            let composed_cell = layered_cells.composite();

            if let Some(composed_cell) = composed_cell {
                if composed_cell.style.bg_alpha == 0 {
                    queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                    batch_text.clear();
                    current_pos = (x, y);
                    offset_x = 0;
                    current_style = Style::default();

                    batch_text.push(' ');
                    offset_x += 1;

                    continue;
                }

                if composed_cell == *cell {
                    queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                    batch_text.clear();
                    current_pos = (x, y);
                    current_style = composed_cell.style;
                    offset_x = 0;

                    batch_text.push(composed_cell.c);
                    continue;
                }

                if composed_cell.style != current_style {
                    queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                    batch_text.clear();
                    current_pos = (x, y);
                    current_style = composed_cell.style;
                    offset_x = 1;

                    batch_text.push(composed_cell.c);

                    *cell = composed_cell;
                    continue;
                }

                batch_text.push(composed_cell.c);
                *cell = composed_cell;
            } else {
                queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                batch_text.clear();
                current_pos = (x, y);
                offset_x = 0;
                current_style = Style::default();

                batch_text.push(' ');
                offset_x += 1;

                continue;
            }
            offset_x += 1;
        }

        queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

        queue!(&mut self.stdout, SetForegroundColor(Color::Reset))?;
        queue!(&mut self.stdout, SetBackgroundColor(Color::Reset))?;

        self.stdout.flush()?;

        info!(target: "CORE", "RENDER UPDATE - Ended. Flushed {} render queue calls", unsafe {QUEUE_COUNT});
        Ok(())
    }

    /// Clears the screen and redraws every cell in the buffer.
    ///
    /// Unlike [`Terminal::render_update`], this redraws the full buffer rather
    /// than only changed cells. Each cell's resolved result is copied into the
    /// buffer, and the buffer's changed-cell tracking is reset afterward.
    ///
    /// # Errors
    ///
    /// Returns an error if clearing the screen, writing output, or flushing
    /// standard output fails.
    pub fn render_clear(&mut self, buffer: &mut Buffer) -> io::Result<()> {
        info!(target: "CORE", "RENDER CLEAR - Started");

        execute!(self.stdout, Clear(crossterm::terminal::ClearType::All))?;

        let mut batch_text = String::new();
        let mut current_style = Style::default();
        let mut current_pos = (0u16, 0u16);

        unsafe {
            QUEUE_COUNT = 0;
        }
        for y in 0..buffer.size.1 {
            for x in 0..buffer.size.0 {
                let (cell, layer_cells) = buffer.get_mut((x, y));
                let composed_cell = layer_cells.composite();

                if let Some(result_cell) = composed_cell {
                    *cell = result_cell.clone();

                    if result_cell.style.bg_alpha == 0 {
                        queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                        batch_text.clear();
                        current_pos = (x.saturating_add(1), y);
                        current_style = Style::default();
                        continue;
                    }

                    if result_cell.style != current_style {
                        queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                        batch_text.clear();
                        current_style = result_cell.style;
                        current_pos = (x, y);
                    }
                    batch_text.push(result_cell.c);
                } else {
                    queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                    batch_text.clear();
                    current_pos = (x.saturating_add(1), y);
                    current_style = Style::default();
                    continue;
                }
            }

            queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

            batch_text.clear();
            current_pos = (0, y);
            current_style = Style::default();
        }

        self.stdout.flush()?;

        buffer.clear_dirty();

        info!(target: "CORE", "RENDER CLEAR - Ended. Flushed {} render queue calls", unsafe {QUEUE_COUNT});
        Ok(())
    }
}

fn queue_batch(
    stdout: &mut Stdout,
    text: &str,
    position: (u16, u16),
    style: Style,
) -> io::Result<()> {
    if text.is_empty() {
        return Ok(());
    }

    let mut attr: crossterm::style::Attributes = crossterm::style::Attributes::none();
    if !style.modifiers.eq(&Modifiers::NONE) {
        if style.modifiers.contains(Modifiers::BOLD) {
            attr.set(style::Attribute::Bold);
        }
        if style.modifiers.contains(Modifiers::ITALIC) {
            attr.set(style::Attribute::Italic);
        }
        if style.modifiers.contains(Modifiers::DOUBLE_UNDERLINE) {
            attr.set(style::Attribute::DoubleUnderlined);
        }
        if style.modifiers.contains(Modifiers::UNDERLINE) {
            attr.set(style::Attribute::Underlined);
        }
        if style.modifiers.contains(Modifiers::REVERSE) {
            attr.set(style::Attribute::Reverse);
        }
        if style.modifiers.contains(Modifiers::BLINK) {
            attr.set(style::Attribute::SlowBlink);
        }
        if style.modifiers.contains(Modifiers::CONCEAL) {
            attr.set(style::Attribute::Hidden);
        }
        if style.modifiers.contains(Modifiers::STRIKETHROUGH) {
            attr.set(style::Attribute::CrossedOut);
        }
    }

    let fg: crossterm::style::Color = match style.fg {
        crate::style::color::Color::Default => Color::Reset,

        crate::style::color::Color::Black => Color::Black,
        crate::style::color::Color::DarkGrey => Color::DarkGrey,
        crate::style::color::Color::DarkRed => Color::DarkRed,
        crate::style::color::Color::Red => Color::Red,
        crate::style::color::Color::DarkGreen => Color::DarkGreen,
        crate::style::color::Color::Green => Color::Green,
        crate::style::color::Color::DarkYellow => Color::DarkYellow,
        crate::style::color::Color::Yellow => Color::Yellow,
        crate::style::color::Color::DarkBlue => Color::DarkBlue,
        crate::style::color::Color::Blue => Color::Blue,
        crate::style::color::Color::DarkMagenta => Color::DarkMagenta,
        crate::style::color::Color::Magenta => Color::Magenta,
        crate::style::color::Color::DarkCyan => Color::DarkCyan,
        crate::style::color::Color::Cyan => Color::Cyan,
        crate::style::color::Color::Grey => Color::Grey,
        crate::style::color::Color::White => Color::White,
        crate::style::color::Color::Ansi(v) => Color::AnsiValue(v),
        crate::style::color::Color::RGB { r, g, b } => Color::Rgb { r, g, b },
    };

    let bg: crossterm::style::Color = match style.bg {
        crate::style::color::Color::Default => Color::Reset,

        crate::style::color::Color::Black => Color::Black,
        crate::style::color::Color::DarkGrey => Color::DarkGrey,
        crate::style::color::Color::DarkRed => Color::DarkRed,
        crate::style::color::Color::Red => Color::Red,
        crate::style::color::Color::DarkGreen => Color::DarkGreen,
        crate::style::color::Color::Green => Color::Green,
        crate::style::color::Color::DarkYellow => Color::DarkYellow,
        crate::style::color::Color::Yellow => Color::Yellow,
        crate::style::color::Color::DarkBlue => Color::DarkBlue,
        crate::style::color::Color::Blue => Color::Blue,
        crate::style::color::Color::DarkMagenta => Color::DarkMagenta,
        crate::style::color::Color::Magenta => Color::Magenta,
        crate::style::color::Color::DarkCyan => Color::DarkCyan,
        crate::style::color::Color::Cyan => Color::Cyan,
        crate::style::color::Color::Grey => Color::Grey,
        crate::style::color::Color::White => Color::White,
        crate::style::color::Color::Ansi(v) => Color::AnsiValue(v),
        crate::style::color::Color::RGB { r, g, b } => Color::Rgb { r, g, b },
    };

    queue!(stdout, SetAttribute(style::Attribute::Reset))?;
    queue!(stdout, SetAttributes(attr))?;
    queue!(stdout, MoveTo(position.0, position.1))?;
    queue!(stdout, SetForegroundColor(fg))?;
    queue!(stdout, SetBackgroundColor(bg))?;
    queue!(stdout, Print(text))?;

    info!(target: "TERMINAL", "Queued FG: {:?}; BG: {:?}; POSITION: {:?}; ATTRS: {:?}; \nTEXT: {}", fg, bg, position, attr, text);
    unsafe {
        QUEUE_COUNT += 1;
    }

    Ok(())
}

fn get_capabilites() -> TerminalCapabilities {
    let mut color_space: ColorSpace = ColorSpace::Monochrome;
    if let Ok(value) = env::var("TERM") {
        if value.eq("vt100") || value.eq("dumb") {
            color_space = ColorSpace::Monochrome;
        } else if value.eq("xterm") {
            color_space = ColorSpace::Ansi;
        } else if value.eq("xterm-256color") || value.eq("screen-256color") {
            color_space = ColorSpace::HighColor;
        }
    };

    if let Ok(value) = env::var("COLORTERM")
        && value.eq("truecolor")
    {
        color_space = ColorSpace::TrueColor;
    }

    let capabilities = TerminalCapabilities { color_space };

    info!(target: "CORE", "Found Terminal capabilities: {:#?}", capabilities);

    capabilities
}
