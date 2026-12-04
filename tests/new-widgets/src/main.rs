use std::io;

use apheleia_app::app::Apheleia;
use apheleia_core::style::modifiers::Modifiers;
use apheleia_widgets::label::LabelWidget;

fn main() -> io::Result<()> {
    Apheleia::new()
        .create_child(|builder| {
            builder
                .set_position(apheleia_types::point::Point { x: 0, y: 0 })
                .set_size(apheleia_types::size::Size { w: 5, h: 1 })
                .widget(LabelWidget::new("Hello World!".to_string()).set_style(
                    apheleia_core::style::Style {
                        fg: apheleia_core::style::color::Color::Red,
                        modifiers: Modifiers::BOLD | Modifiers::ITALIC,
                        ..Default::default()
                    },
                ))
        })
        .run()
}
