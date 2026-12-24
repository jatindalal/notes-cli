mod ffi;

use ffi::{
    Notes, Note
};

use eframe::egui;

fn main() -> Result<eframe::Result, &'static str>
{
    let notes_db = Notes::open("../db.sqlite")?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default(),
        ..Default::default()
    };
    let out = eframe::run_native(
        "Notes",
        options,
        Box::new(|cc| {
            let notes_app = NotesApp::new_notes(notes_db)?;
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
    selected_note_title: String,
}

impl eframe::App for NotesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("note_list").show(ui, |ui| {
            let num_notes = self.notes.len();
            for i in 0..num_notes {
                if ui.button(self.notes[i].title.clone()).clicked() {
                    self.selected_note_id = i;
                    self.selected_note_text = self.notes[self.selected_note_id].text.as_deref().unwrap_or("").to_string();
                    self.selected_note_title = self.notes[self.selected_note_id].title.clone();
                }
            }
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.selected_note_title),
            );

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
    fn new_notes(notes_db: Notes) -> Result<NotesApp, &'static str> {
        let notes = notes_db.list()?;
        let selected_note_id = 0;
        let mut selected_note_text = String::from("");
        let mut selected_note_title = String::from("");
        if notes.len() > 0 {
            selected_note_text = notes[selected_note_id].text.as_deref().unwrap_or("").to_string();
            selected_note_title = notes[selected_note_id].title.clone();
        }
        Ok( NotesApp {
            notes_db: notes_db,
            notes: notes,
            selected_note_id: selected_note_id,
            selected_note_text: selected_note_text,
            selected_note_title: selected_note_title,
        })
    }

}
