mod db;

use db::{init::initialize_db, AppState};
use rusqlite::Connection;
use std::sync::Mutex;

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
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
