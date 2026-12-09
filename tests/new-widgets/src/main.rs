use std::io;

use apheleia_app::app::Apheleia;
use apheleia_core::setup_logger;
use apheleia_ecs::{
    local_events::RenderEvent,
    query::Query,
    system::params::{event_emitter::LocalEmitter, terminal_events::keys::OnKeys},
    types::NodeId,
};
use apheleia_widgets::label::{LabelExtension, LabelWidget};

fn get_event_and_set_label(
    mut keys: OnKeys,
    mut emitter: LocalEmitter<RenderEvent>,
    q: Query<(NodeId, &mut LabelExtension)>,
) {
    for key_event in keys.iter() {
        for (id, ext) in q.iter() {
            ext.text = format!(
                "YA PRESSED: {}",
                key_event.code.as_char().or(Some(' ')).unwrap()
            )
            .to_string();

            emitter.mark_id(id);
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
