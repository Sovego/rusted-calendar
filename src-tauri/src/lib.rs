mod db;
mod models;
mod commands;

use db::{init::initialize_db, AppState};
use rusqlite::Connection;
use std::sync::Mutex;

use commands::calendar_cmds::{
    create_calendar, list_calendars, get_calendar, update_calendar, delete_calendar,
};
use commands::event_cmds::{
    create_event, list_events, get_event, update_event, delete_event,
};
use commands::task_cmds::{
    create_task, list_tasks_by_calendar, list_tasks_by_status, get_task, update_task, delete_task,
};

pub fn run() {
    let db_path = dirs::data_dir()
        .expect("could not determine data directory")
        .join("rusted-calendar")
        .join("rusted-calendar.db");

    std::fs::create_dir_all(db_path.parent().unwrap())
        .expect("failed to create database directory");

    let conn = Connection::open(&db_path).expect("failed to open database");
    initialize_db(&conn).expect("failed to initialize database schema");

    tauri::Builder::default()
        .manage(AppState {
            db: Mutex::new(conn),
        })
        .invoke_handler(tauri::generate_handler![
            create_calendar,
            list_calendars,
            get_calendar,
            update_calendar,
            delete_calendar,
            create_event,
            list_events,
            get_event,
            update_event,
            delete_event,
            create_task,
            list_tasks_by_calendar,
            list_tasks_by_status,
            get_task,
            update_task,
            delete_task,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
