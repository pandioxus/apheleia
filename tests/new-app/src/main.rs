use std::io;

use apheleia_app::app::Apheleia;
use apheleia_core::style::{Style, color::Color};
use apheleia_ecs::{
    canvas::Canvas,
    query::{Query, filter::local_event::OnRender},
    types::{NodeId, SystemStage},
};
use apheleia_types::{point::Point, size::Size};

fn render_test(query: Query<(NodeId, Canvas), OnRender>) {
    for (id, mut canvas) in query.iter() {
        canvas.write_text(
            format!("hello {}\nworld", id).as_str(),
            (0, 0),
            Some(Style {
                bg: Color::RGB { r: 50, g: 0, b: 0 },
                ..Default::default()
            }),
        );
    }
}
fn another_render_test(query: Query<(NodeId, Canvas), OnRender>) {
    for (id, mut canvas) in query.iter() {
        canvas.write_text(
            "   ",
            (0, 0),
            Some(Style {
                bg: Color::RGB {
                    r: 255,
                    g: 255,
                    b: 255,
                },
                ..Default::default()
            }),
        );
    }
}

fn main() -> io::Result<()> {
    Apheleia::new()
        .create_child(|builder| {
            builder
                .set_position(Point { x: 10, y: 5 })
                .set_size(Size { w: 10, h: 10 })
                .create_child(|builder| {
                    builder
                        .set_position(Point { x: 5, y: 5 })
                        .set_size(Size { w: 5, h: 5 })
                })
        })
        .add_system(SystemStage::Render, render_test)
        .add_system(SystemStage::Render, another_render_test)
        .run()
}
