use apheleia_core::style::Style;
use apheleia_ecs::{
    canvas::Canvas,
    extension::traits::Extension,
    query::{Query, items::canvas},
};

#[derive(Debug)]
pub struct BorderExtension {
    pub horizontal: char,
    pub vertical: char,
    pub top_left: char,
    pub top_right: char,
    pub bottom_left: char,
    pub bottom_right: char,

    pub style: Style,
}
impl Extension for BorderExtension {}
impl Default for BorderExtension {
    fn default() -> Self {
        BorderExtension::boxed()
    }
}
impl BorderExtension {
    pub fn boxed() -> Self {
        Self {
            horizontal: '─',
            vertical: '│',
            top_left: '┌',
            top_right: '┐',
            bottom_left: '└',
            bottom_right: '┘',
            style: Style::default(),
        }
    }

    pub fn rounded() -> Self {
        Self {
            horizontal: '─',
            vertical: '│',
            top_left: '╭',
            top_right: '╮',
            bottom_left: '╰',
            bottom_right: '╯',
            style: Style::default(),
        }
    }

    pub fn heavy() -> Self {
        Self {
            horizontal: '━',
            vertical: '┃',
            top_left: '┏',
            top_right: '┓',
            bottom_left: '┗',
            bottom_right: '┛',
            style: Style::default(),
        }
    }

    pub fn double() -> Self {
        Self {
            horizontal: '═',
            vertical: '║',
            top_left: '╔',
            top_right: '╗',
            bottom_left: '╚',
            bottom_right: '╝',
            style: Style::default(),
        }
    }
}

pub fn render_border_extensions(query: Query<(&BorderExtension, Canvas)>) {
    for (border, mut canvas) in query.iter() {
        let size = canvas.get_size();
        let z = 0;

        let mut top = String::new();
        top.push(border.top_left);
        top.push_str(&border.horizontal.to_string().repeat((size.w - 2) as usize));
        top.push(border.top_right);
        canvas.write_text(&top, (0, 0), z, Some(border.style));

        let mut bottom = String::new();
        bottom.push(border.bottom_left);
        bottom.push_str(&border.horizontal.to_string().repeat((size.w - 2) as usize));
        bottom.push(border.bottom_right);
        canvas.write_text(
            &bottom,
            (0, size.h.saturating_sub(1)),
            z,
            Some(border.style),
        );

        let mut vertical = border.vertical.to_string();
        vertical.push('\n');
        vertical = vertical.repeat((size.h.saturating_sub(2)) as usize);
        canvas.write_text(&vertical, (0, 1), z, Some(border.style));
        canvas.write_text(&vertical, (size.w - 1, 1), z, Some(border.style));
    }
}
