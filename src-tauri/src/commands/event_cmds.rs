use tauri::State;

use crate::db::{events, AppState};
use crate::models::event::{CalendarEvent, CreateEventInput, UpdateEventInput};

#[tauri::command]
pub fn create_event(
    state: State<AppState>,
    input: CreateEventInput,
) -> Result<CalendarEvent, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::create(&conn, input)
}

#[tauri::command]
pub fn list_events(
    state: State<AppState>,
    calendar_id: String,
    start: String,
    end: String,
) -> Result<Vec<CalendarEvent>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::list_by_range(&conn, &calendar_id, &start, &end)
}

#[tauri::command]
pub fn get_event(state: State<AppState>, id: String) -> Result<CalendarEvent, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::get(&conn, &id)
}

#[tauri::command]
pub fn update_event(
    state: State<AppState>,
    id: String,
    input: UpdateEventInput,
) -> Result<CalendarEvent, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::update(&conn, &id, input)
}

#[tauri::command]
pub fn delete_event(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::delete(&conn, &id)
}
