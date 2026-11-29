mod ffi;

use ffi::Notes;

use gpui::{
    App, Application, Bounds, Window, WindowBounds, WindowOptions, px, size
};

fn main() -> Result<(), &'static str>
{
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(500.)), cx);
        // cx.open_window(
        //     WindowOptions {
        //         window_bounds: Some(WindowBounds::Windowed(bounds)),
        //         ..Default::default()
        //     },
        //     |_, cx| {
        //
        //     },
        // ).unwrap();
    });
    // let notes_db = Notes::open("../db.sqlite")?;
    // let notes = notes_db.list()?;
    // for note in notes {
    //     println!("{0:?} {1:?}", note.names, note.values)
    // }
    Ok(())
}
