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
            c: ' ',
            style: Style {
                bg: apheleia_core::style::color::Color::Blue,
                bg_alpha: 255,
                ..Default::default()
            },
        },
        (0, 0),
        0,
        false,
    );

    buffer.upsert_at(
        &apheleia_core::cell::Cell {
            c: 'A',
            style: Style {
                ..Default::default()
            },
        },
        (0, 0),
        0,
        true,
    );

    // buffer.write(
    //     "HELLO WORLD",
    //     (0, 0),
    //     0,
    //     Some(Style {
    //         fg: apheleia_core::style::color::Color::RGB {
    //             r: 128,
    //             g: 97,
    //             b: 46,
    //         },
    //         bg: apheleia_core::style::color::Color::Default,
    //         bg_alpha: 150,
    //         modifiers: Modifiers::BOLD | Modifiers::ITALIC,
    //     }),
    // );
    // buffer.write(
    //     "    ",
    //     (0, 0),
    //     1,
    //     Some(Style {
    //         fg: apheleia_core::style::color::Color::Default,
    //         bg: apheleia_core::style::color::Color::RGB {
    //             r: 0,
    //             g: 126,
    //             b: 126,
    //         },
    //         bg_alpha: 150,
    //         modifiers: Modifiers::BOLD | Modifiers::ITALIC,
    //     }),
    // );
    // buffer.write(
    //     " ",
    //     (0, 0),
    //     2,
    //     Some(Style {
    //         fg: apheleia_core::style::color::Color::Default,
    //         bg: apheleia_core::style::color::Color::RGB {
    //             r: 255,
    //             g: 255,
    //             b: 255,
    //         },
    //         bg_alpha: 50,
    //         modifiers: Modifiers::BOLD | Modifiers::ITALIC,
    //     }),
    // );

    term.render_update(&mut buffer)?;

    Ok(())
}
