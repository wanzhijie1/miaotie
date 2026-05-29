use crate::db::Db;
use crate::models::Note;
use tauri::{Emitter, State};
use uuid::Uuid;

pub struct AppState {
    pub db: Db,
}

#[tauri::command]
pub fn get_all_notes(state: State<'_, AppState>) -> Result<Vec<Note>, String> {
    state.db.get_all_notes().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_note(
    state: State<'_, AppState>,
    position_x: Option<f64>,
    position_y: Option<f64>,
) -> Result<Note, String> {
    let id = Uuid::new_v4().to_string();
    let mut note = Note::new(id);
    if let Some(x) = position_x {
        note.position_x = x;
    }
    if let Some(y) = position_y {
        note.position_y = y;
    }
    state.db.create_note(&note).map_err(|e| e.to_string())?;
    Ok(note)
}

#[tauri::command]
pub fn update_note(app: tauri::AppHandle, state: State<'_, AppState>, note: Note) -> Result<(), String> {
    state.db.update_note(&note).map_err(|e| e.to_string())?;
    let _ = app.emit("note-updated", &note);
    Ok(())
}

#[tauri::command]
pub fn delete_note(app: tauri::AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.delete_note(&id).map_err(|e| e.to_string())?;
    let _ = app.emit("note-deleted", &id);
    Ok(())
}

#[tauri::command]
pub fn get_note(state: State<'_, AppState>, id: String) -> Result<Option<Note>, String> {
    state.db.get_note(&id).map_err(|e| e.to_string())
}
