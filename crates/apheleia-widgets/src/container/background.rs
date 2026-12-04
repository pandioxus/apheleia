use apheleia_core::style::{Style, color::Color};
use apheleia_ecs::{canvas::Canvas, extension::traits::Extension, query::Query};

#[derive(Debug)]
pub struct BackgroundExtension {
    pub bg: Color,
    pub alpha: u8,
}
impl Default for BackgroundExtension {
    fn default() -> Self {
        Self {
            bg: Color::Default,
            alpha: 0,
        }
    }
}
impl Extension for BackgroundExtension {}
impl BackgroundExtension {
    pub fn new(bg: Color, alpha: u8) -> Self {
        Self { bg, alpha }
    }
}

pub fn render_background_extensions(query: Query<(&BackgroundExtension, Canvas)>) {
    for (ext, mut canvas) in query.iter() {
        let size = canvas.get_size();
        let z = 0;

        let text = " ".to_string().repeat(size.w as usize);
        for y in 0..size.h {
            canvas.write_text(
                &text,
                (0, y),
                z,
                Some(Style {
                    bg: ext.bg,
                    bg_alpha: ext.alpha,
                    ..Default::default()
                }),
            );
        }

        // canvas.write_text(
        //     &text,
        //     (0, 0),
        //     z,
        //     Some(Style {
        //         bg: ext.bg,
        //         bg_alpha: ext.alpha,
        //         ..Default::default()
        //     }),
        // );
    }
}
