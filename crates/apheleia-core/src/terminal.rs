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
    event::{self, DisableMouseCapture, EnableMouseCapture},
    execute, queue,
    style::{
        self, Color, Print, SetAttribute, SetAttributes, SetBackgroundColor, SetForegroundColor,
    },
    terminal::{self, Clear, EnterAlternateScreen, LeaveAlternateScreen},
};
use tracing::info;

use crate::{
    buffer::Buffer,
    cell::{Cell, layered::LayeredCellsTrait},
    events::CrosstermEvent,
    style::{Style, modifiers::Modifiers},
};

static mut QUEUE_COUNT: u32 = 0;

/// The color depth a terminal is believed to support.
///
/// Values are ordered from least to most capable: monochrome offers no
/// color, ANSI offers the 16 standard colors, high color offers the 256-color
/// palette, and true color offers 24-bit RGB.
#[derive(Debug)]
pub enum ColorSpace {
    /// No color support. Only plain text and attributes are available.
    Monochrome,
    /// The 16 standard ANSI colors.
    Ansi,
    /// The 256-color ANSI palette.
    HighColor,
    /// 24-bit RGB color.
    TrueColor,
}

/// A summary of what the current terminal is able to display.
///
/// Built once by [`Terminal::new`] from environment variables, so it reflects
/// the environment's guess rather than a query of the terminal itself.
#[derive(Debug)]
pub struct TerminalCapabilities {
    /// The color depth the terminal is expected to support.
    pub color_space: ColorSpace,
}

/// A handle to the terminal, used to set it up, read input, and render a
/// [`Buffer`] to the screen.
///
/// Output is written to standard output through crossterm. Rendering is
/// incremental: [`Terminal::render_update`] only redraws positions recorded as
/// dirty in the buffer, while [`Terminal::render_clear`] redraws the whole
/// buffer after clearing the screen.
pub struct Terminal {
    // TODO: Temporary, eventually abstract this into the backend
    /// The handle used for all terminal output.
    stdout: Stdout,
    /// The color and feature support detected when the terminal was created.
    pub capabilities: TerminalCapabilities,

    event_rx: Option<mpsc::Receiver<CrosstermEvent>>,
}

impl Terminal {
    /// Creates a new terminal handle and detects its capabilities from the
    /// environment.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            stdout: stdout(),
            capabilities: get_capabilites(),

            event_rx: None,
        }
    }

    /// Prepares the terminal for rendering by hiding the cursor.
    ///
    /// # Errors
    ///
    /// Returns an error if the cursor command cannot be written to standard
    /// output.
    pub fn init(&mut self) -> io::Result<()> {
        self.event_rx = Some(self.spawn_event_listener());

        crossterm::terminal::enable_raw_mode()?;
        execute!(self.stdout, cursor::Hide)?;
        execute!(self.stdout, EnterAlternateScreen)?;
        execute!(self.stdout, EnableMouseCapture)?;

        Ok(())
    }

    /// Returns the current terminal size as `(width, height)` in cells.
    ///
    /// # Errors
    ///
    /// Returns an error if the size cannot be queried from the terminal.
    pub fn get_size(&mut self) -> Result<(u16, u16), io::Error> {
        crossterm::terminal::size()
    }

    pub fn spawn_event_listener(&mut self) -> mpsc::Receiver<CrosstermEvent> {
        let (tx, rx) = mpsc::channel::<CrosstermEvent>();
        let poll_rate = Duration::from_millis(16);

        thread::spawn(move || {
            loop {
                match event::poll(poll_rate) {
                    Ok(true) => {
                        if let Ok(event) = event::read()
                            && tx.send(CrosstermEvent::Event(event)).is_err()
                        {
                            break;
                        }
                    }
                    Ok(false) => {
                        // Optional: keep Tick if systems rely on it,
                        // otherwise omit so the channel stays quiet when idle.
                        // if tx.send(CrosstermEvent::Tick).is_err() {
                        //     break;
                        // }
                    }
                    Err(_) => break,
                }
            }
        });

        rx
    }

    pub fn poll_event(&self) -> Option<CrosstermEvent> {
        self.event_rx.as_ref()?.try_recv().ok()
    }

    /// Redraws only the positions that were marked dirty since the last update.
    ///
    /// The dirty list is taken from `buffer`, sorted in row-major order, and
    /// deduplicated. Each dirty position is composited from its layer stack.
    /// Adjacent positions with the same style are grouped into one batch so
    /// they are written with a single cursor move.
    ///
    /// Composited cells with a background alpha of `0` are drawn as spaces
    /// with the default style, and positions with no layers are cleared the
    /// same way. The composited result is written back into the buffer's base
    /// cell so later updates can compare against it.
    ///
    /// The output is flushed once at the end.
    ///
    /// # Errors
    ///
    /// Returns an error if any command cannot be written to standard output
    /// or the final flush fails.
    pub fn render_update(&mut self, buffer: &mut Buffer) -> io::Result<()> {
        info!(target: "CORE", "RENDER UPDATE - Started");
        tracing::info!(target: "CORE", "Test");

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
                    // current_pos = (x, y);
                    // current_style = composed_cell.style;
                    offset_x = 0;

                    // batch_text.push(composed_cell.c);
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
                if *cell == Cell::default() {
                    queue_batch(&mut self.stdout, &batch_text, current_pos, current_style)?;

                    batch_text.clear();
                    current_pos = (x, y);
                    offset_x = 0;
                    current_style = Style::default();

                    continue;
                }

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

    /// Clears the screen and redraws every position in the buffer.
    ///
    /// Each row is composited from its layer stack and written in batches of
    /// matching style. Composited cells with a background alpha of `0`, and
    /// positions with no layers, are skipped rather than drawn. Each composited
    /// result is written back into the buffer's base cell, and the dirty list
    /// is cleared at the end since every position has just been drawn.
    ///
    /// The output is flushed once at the end.
    ///
    /// # Errors
    ///
    /// Returns an error if the screen cannot be cleared, any command cannot be
    /// written to standard output, or the final flush fails.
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
            current_pos = (0, y);

            for x in 0..buffer.size.0 {
                tracing::info!(target: "TERMINALDEBUG", "current position: {} {} & {:?}", x, y, current_pos);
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
            current_style = Style::default();
        }

        self.stdout.flush()?;

        buffer.clear_dirty();

        info!(target: "CORE", "RENDER CLEAR - Ended. Flushed {} render queue calls", unsafe {QUEUE_COUNT});
        Ok(())
    }

    pub fn quit(&mut self) -> io::Result<()> {
        terminal::disable_raw_mode()?;

        execute!(self.stdout, cursor::Show)?;
        execute!(self.stdout, LeaveAlternateScreen)?;
        execute!(self.stdout, DisableMouseCapture)?;

        Ok(())
    }
}

/// Queues a run of text at `position` with the given style, without flushing.
///
/// The text is written with the style's modifiers, foreground, and background
/// applied. Empty text is a no-op, so callers can flush a batch without
/// checking it first.
///
/// Every call is also logged and counted in the `QUEUE_COUNT` static, which
/// the render methods report at the end of each pass.
///
/// # Errors
///
/// Returns an error if any queued command cannot be written to `stdout`.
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

/// Detects the terminal's color support from environment variables.
///
/// `TERM` sets the base color space: `vt100` and `dumb` map to monochrome,
/// `xterm` to ANSI, and `xterm-256color` or `screen-256color` to high color.
/// Any other value, or no `TERM` at all, leaves the color space as monochrome.
/// `COLORTERM=truecolor` then upgrades the result to true color, regardless of
/// `TERM`.
///
/// The detected capabilities are logged at info level before being returned.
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
