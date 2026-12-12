use std::{hash::BuildHasherDefault, io};

use apheleia_app::{app::Apheleia, builder};
use apheleia_core::{
    setup_logger,
    style::{
        self,
        color::{self, Color},
    },
};
use apheleia_ecs::{
    local_events::RenderEvent,
    query::Query,
    system::params::{event_emitter::LocalEmitter, terminal_events::keys::OnKeys},
    types::NodeId,
};
use apheleia_types::point::Point;
use apheleia_widgets::{
    button::ButtonWidget,
    container::widget::ContainerWidget,
    label::{LabelExtension, LabelWidget},
};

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

    let app = Apheleia::new();
    let size = app.get_world().terminal_size;

    if size.0 <= 70 {
        return Ok(());
    }

    app.create_child(|builder| {
        builder
            .set_position(Point::zero())
            .set_size(apheleia_types::size::Size {
                w: 25,
                h: size.1 + 1,
            })
            .widget(ContainerWidget::new().rounded())
            .create_child(|builder| {
                builder
                    .set_position(Point { x: 1, y: 0 })
                    .set_size(apheleia_types::size::Size { w: 23, h: 1 })
                    .set_z(1)
                    .widget(LabelWidget::new("Example".to_string()))
            })
    })
    .create_child(|builder| {
        builder
            .set_position(Point { x: 25, y: 0 })
            .set_size(apheleia_types::size::Size {
                w: (size.0 - 25),
                h: size.1 + 1,
            })
            .widget(ContainerWidget::new().rounded())
    })
    .run()
}
