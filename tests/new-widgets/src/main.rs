use std::io;

use apheleia_app::app::Apheleia;
use apheleia_core::{setup_logger, style::color::Color};
use apheleia_ecs::{query::Query, system::params::terminal_events::OnKeys};
use apheleia_widgets::label::{LabelExtension, LabelWidget};

fn get_event_and_set_label(mut keys: OnKeys, q: Query<&mut LabelExtension>) {
    for key_event in keys.iter() {
        for ext in q.iter() {
            ext.text = format!(
                "Pressed: {}",
                key_event.code.as_char().or(Some(' ')).unwrap()
            )
            .to_string();
        }
    }
}

fn main() -> io::Result<()> {
    let _gaurd = setup_logger().expect("Couldn't initialize logger");

    Apheleia::new()
        .create_child(|builder| {
            builder
                .set_position(apheleia_types::point::Point { x: 10, y: 5 })
                .set_size(apheleia_types::size::Size { w: 20, h: 5 })
                .widget(LabelWidget::new("Press any key...".to_string()))
        })
        .add_system(
            apheleia_ecs::types::SystemStage::Event,
            get_event_and_set_label,
        )
        .run()
}
