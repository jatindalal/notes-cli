mod ffi;

use ffi::{
    Notes, Note
};

use eframe::egui;

fn main() -> Result<eframe::Result, &'static str>
{
    let notes_db = Notes::open("../db.sqlite")?;
    let notes = notes_db.list()?;
    let first_note_text = notes[0].text.as_deref().unwrap_or("").to_string().clone();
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
                notes: notes,
                selected_note_id: 0,
                selected_note_text: first_note_text,
            };
            Ok(Box::new(notes_app))
        })
    );
    Ok(out)
}

struct NotesApp {
    notes_db: Notes,
    notes: Vec<Note>,
    selected_note_id: usize,
    selected_note_text: String,
}

impl eframe::App for NotesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("note_list").show(ui, |ui| {
            let num_notes = self.notes.len();
            for i in 0..num_notes {
                if ui.button(format!("{}", i)).clicked() {
                    self.selected_note_id = i;
                    self.selected_note_text = self.notes[self.selected_note_id].text.as_deref().unwrap_or("").to_string();
                }
            }
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Selected Note");

            ui.add(
                egui::TextEdit::multiline(&mut self.selected_note_text),
            );
        });

        ui.separator();

        ui.vertical_centered(|ui| {
            ui.label("This will be the bottom text");
        });
    }

}

impl NotesApp {
    fn main_grid_contents(&mut self, ui: &mut egui::Ui) {
        
    }
}
