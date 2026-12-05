use std::io;

use apheleia_app::app::Apheleia;
use apheleia_widgets::container::widget::ContainerWidget;

fn main() -> io::Result<()> {
    Apheleia::new()
        .create_child(|builder| {
            builder
                .set_position(apheleia_types::point::Point { x: 10, y: 5 })
                .set_size(apheleia_types::size::Size { w: 20, h: 5 })
                .widget(
                    ContainerWidget::new()
                        .boxed()
                        .background(apheleia_core::style::color::Color::Blue, 255),
                )
        })
        .run()
}
