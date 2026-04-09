use tauri::State;

use crate::db::{tasks, AppState};
use crate::models::task::{CreateTaskInput, Task, UpdateTaskInput};

#[tauri::command]
pub fn create_task(state: State<AppState>, input: CreateTaskInput) -> Result<Task, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::create(&conn, input)
}

#[tauri::command]
pub fn list_tasks_by_calendar(
    state: State<AppState>,
    calendar_id: String,
) -> Result<Vec<Task>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::list_by_calendar(&conn, &calendar_id)
}

#[tauri::command]
pub fn list_tasks_by_status(
    state: State<AppState>,
    status: String,
) -> Result<Vec<Task>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::list_by_status(&conn, &status)
}

#[tauri::command]
pub fn get_task(state: State<AppState>, id: String) -> Result<Task, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::get(&conn, &id)
}

#[tauri::command]
pub fn update_task(
    state: State<AppState>,
    id: String,
    input: UpdateTaskInput,
) -> Result<Task, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::update(&conn, &id, input)
}

#[tauri::command]
pub fn delete_task(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::delete(&conn, &id)
}
