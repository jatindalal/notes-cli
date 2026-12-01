mod ffi;

use ffi::{
    Notes, Note
};

use gpui::{
    App, Application, Bounds, Context, IntoElement, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size
};

struct NotesView {
    notes: Vec<Note>
}

impl Render for NotesView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut value: String = "".to_string();
        for note in &self.notes {
            for i in 0..note.values.len() {
                if note.names[i] == "text" {
                    value.push_str(&format!("{}\n", note.values[i]));
                }
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(0xddddaa))
            .size(px(500.0))
            .justify_center()
            .items_center()
            .shadow_lg()
            .child(value)
    }
}

fn main() -> Result<(), &'static str>
{
    let notes_db = Notes::open("../db.sqlite")?;
    let notes = notes_db.list()?;
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| NotesView {
                    notes: notes
                })
            },
        ).unwrap();
    });
    Ok(())
}
