use std::ffi::{c_int, c_char, c_void, CString, CStr};
use std::vec::Vec;

unsafe extern "C" {
    fn open_notes(db_path: *const c_char) -> *mut c_void;
    fn close_notes(db_handle: *mut c_void) -> bool;
    fn add_note(db_handle: *mut c_void, note_title: *const c_char, note_text: *const c_char) -> bool;
    fn list_notes(db_handle: *mut c_void) -> *mut c_void;
    fn delete_note(db_handle: *mut c_void, note_id: c_int) -> bool;
    fn validate_schema(db_handle: *mut c_void) -> bool;

    fn free_notes(result: *mut *mut c_void);
}

#[derive(Debug)]
pub struct Note {
    pub id: i32,
    pub title: String,
    pub text: Option<String>,
    pub day: String,
}

#[repr(C)]
struct NoteRaw {
    id: i32,
    title: *const c_char,
    text: *const c_char,
    day: *const c_char,
}

#[repr(C)]
struct NotesRaw {
    container: *const *const NoteRaw,
    size: usize,
    capacity: usize,
}

struct RawNotesGuard {
    handle: *mut c_void,
}

impl RawNotesGuard {
    fn create_result(handle: *mut c_void) -> Result<RawNotesGuard, &'static str> {
        if handle.is_null() {
            return Err("Can't get results if they are null");
        }
        Ok(RawNotesGuard { handle: handle })
    }
    fn get(&self) -> Vec<Note> {
        let mut notes: Vec<Note> = Vec::new();
        let notes_raw = self.handle as *mut NotesRaw;
        let size = unsafe { (*notes_raw).size };
        if size == 0 {
            return notes;
        }

        let container = unsafe { std::slice::from_raw_parts((*notes_raw).container, size) };
        for raw_note in container {
            let mut text = None;
            let text_ptr = unsafe { (*(*raw_note)).text };
            if !text_ptr.is_null() {
                text = Some(unsafe { CStr::from_ptr(text_ptr) }.to_string_lossy().into_owned());
            }
            let day = unsafe { CStr::from_ptr((*(*raw_note)).day) }.to_string_lossy().into_owned();
            let title = unsafe { CStr::from_ptr((*(*raw_note)).title) }.to_string_lossy().into_owned();
            let id = unsafe { (*(*raw_note)).id };

            let note = Note { id: id, title: title, text: text, day: day };
            notes.push(note);
        }
        notes
    }
}

impl Drop for RawNotesGuard {
    fn drop(&mut self) {
        unsafe {
            free_notes(&mut self.handle as *mut *mut c_void);
        }
    }
}

pub struct Notes {
    db_handle: *mut c_void,
}

impl Notes {
    pub fn open(db_path: &str) -> Result<Notes, &'static str>  {
        let path = CString::new(db_path).map_err(|_| {
            "Invalid DB Path"
        })?;
        unsafe {
            let db_handle = open_notes(path.as_ptr());
            if db_handle.is_null() {
                return Err("Failed to get database handle");
            }
            if !validate_schema(db_handle) {
                close_notes(db_handle);
                return Err("Failed to validate database schema");
            }
            Ok(Notes { db_handle: db_handle })
        }
    }

    pub fn add(&self, note_title_view: &str, note_text_view: &str) -> bool {
        let note_title = CString::new(note_title_view)
                            .expect("null byte here can only come from user input which isn't possible");
        let note_text = CString::new(note_text_view)
                            .expect("null byte here can only come from user input which isn't possible");
        unsafe {
            add_note(self.db_handle, note_title.as_ptr(), note_text.as_ptr())
        }
    }

    pub fn list(&self) -> Result<Vec<Note>, &'static str> {
        let raw_notes_handle = unsafe { list_notes(self.db_handle) };
        let query_result = RawNotesGuard::create_result(raw_notes_handle)?;
        Ok(query_result.get())
    }

    pub fn delete(&self, note_id: i32) -> bool {
        unsafe {
            delete_note(self.db_handle, note_id)
        }
    }
}

impl Drop for Notes {
    fn drop(&mut self) {
        let closed_status = unsafe {
            close_notes(self.db_handle)
        };
        if !closed_status {
            eprintln!("Failed to close DB properly!");
        }
    }
}
