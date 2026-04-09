use tauri::State;

use crate::db::{calendars, AppState};
use crate::models::calendar::{Calendar, CreateCalendarInput, UpdateCalendarInput};

#[tauri::command]
pub fn create_calendar(
    state: State<AppState>,
    input: CreateCalendarInput,
) -> Result<Calendar, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::create(&conn, input)
}

#[tauri::command]
pub fn list_calendars(state: State<AppState>) -> Result<Vec<Calendar>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::list(&conn)
}

#[tauri::command]
pub fn get_calendar(state: State<AppState>, id: String) -> Result<Calendar, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::get(&conn, &id)
}

#[tauri::command]
pub fn update_calendar(
    state: State<AppState>,
    id: String,
    input: UpdateCalendarInput,
) -> Result<Calendar, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::update(&conn, &id, input)
}

#[tauri::command]
pub fn delete_calendar(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::delete(&conn, &id)
}
