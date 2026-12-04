use std::io;

use apheleia_core::{
    buffer::Buffer,
    setup_logger,
    style::{Style, modifiers::Modifiers},
    terminal::Terminal,
};

fn main() -> io::Result<()> {
    let _g = setup_logger().expect("Failed to initialize logger");

    let mut term = Terminal::new();
    term.init()?;

    let size = crossterm::terminal::size().unwrap();
    println!("Terminal Size: {:?}", size);

    let mut buffer = Buffer::new(size);

    term.render_clear(&mut buffer)?;

    buffer.upsert_at(
        &apheleia_core::cell::Cell {
            c: 'H',
            style: Style::default(),
        },
        (0, 0),
        0,
    );
    buffer.upsert_at(
        &apheleia_core::cell::Cell {
            c: '\0',
            style: Style {
                bg: apheleia_core::style::color::Color::Cyan,
                bg_alpha: 150,
                ..Default::default()
            },
        },
        (0, 0),
        0,
    );

    term.render_update(&mut buffer)?;

    Ok(())
}
