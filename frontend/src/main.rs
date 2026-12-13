mod ffi;

use ffi::{
    Notes, Note
};

use eframe::egui;

fn main() -> Result<eframe::Result, &'static str>
{
    let notes_db = Notes::open("../db.sqlite")?;
    let notes = notes_db.list()?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default(),
        ..Default::default()
    };
    let out = eframe::run_native(
        "Notes",
        options,
        Box::new(|cc| {
            let notes_app = NotesApp {
                notes_db: notes_db,
                notes: notes
            };
            Ok(Box::new(notes_app))
        })
    );
    Ok(out)
}

struct NotesApp {
    notes_db: Notes,
    notes: Vec<Note>,
}

impl eframe::App for NotesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Notes App");

            for note in &self.notes {
                let mut text = String::from("");
                for i in 0..note.values.len() {
                    text.push_str(&format!("{} {}\n", note.names[i], note.values[i]));
                }
                ui.label(text);
            }
        });
    }
}
