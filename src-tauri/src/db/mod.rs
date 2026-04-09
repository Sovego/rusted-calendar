pub mod init;
pub mod event_store;
pub mod calendars;
pub mod events;
pub mod tasks;

use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
}
