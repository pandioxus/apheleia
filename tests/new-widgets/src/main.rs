use std::io;

use apheleia_app::app::Apheleia;
use apheleia_core::style::color::Color;
use apheleia_widgets::container::widget::ContainerWidget;

fn main() -> io::Result<()> {
    Apheleia::new()
        .create_child(|builder| {
            builder
                .set_position(apheleia_types::point::Point { x: 10, y: 5 })
                .set_size(apheleia_types::size::Size { w: 20, h: 5 })
                .widget(ContainerWidget::new().rounded().background(
                    Color::RGB {
                        r: 20,
                        g: 120,
                        b: 120,
                    },
                    255,
                ))
        })
        .run()
}
