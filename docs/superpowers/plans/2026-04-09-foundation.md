# Rusted Calendar: Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Establish the project foundation — Tauri v2 + Svelte 5 scaffold, event-sourced SQLite database, domain models with CRUD commands, and the main UI shell with a basic month calendar view.

**Architecture:** Tauri v2 backend with Svelte 5 frontend. Rust handles all data persistence via an event-sourced SQLite store. Frontend communicates via Tauri invoke commands. Three-column layout with collapsible sidebars.

**Tech Stack:** Rust (edition 2024), Tauri v2, Svelte 5 (runes), TypeScript, Vite, SQLite (rusqlite), serde/serde_json, chrono, uuid

**Note:** This is Plan 1 of 6. Subsequent plans: (2) Week/Day views + event editing, (3) Task management UI, (4) CalDAV sync, (5) Notifications + system tray, (6) Theming.

---

## File Structure

```
rusted-calendar/
├── package.json
├── vite.config.ts
├── tsconfig.json
├── svelte.config.js
├── index.html
├── src/                          # Svelte frontend
│   ├── main.ts
│   ├── App.svelte
│   ├── app.css
│   └── lib/
│       ├── types.ts
│       └── components/
│           ├── Layout.svelte
│           ├── TopBar.svelte
│           ├── LeftSidebar.svelte
│           ├── RightSidebar.svelte
│           ├── StatusBar.svelte
│           ├── MonthView.svelte
│           ├── MiniCalendar.svelte
│           ├── CalendarList.svelte
│           └── TaskPanel.svelte
├── src-tauri/                    # Rust backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   ├── capabilities/
│   │   └── default.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── db/
│       │   ├── mod.rs
│       │   ├── init.rs
│       │   ├── event_store.rs
│       │   ├── calendars.rs
│       │   ├── events.rs
│       │   └── tasks.rs
│       ├── models/
│       │   ├── mod.rs
│       │   ├── calendar.rs
│       │   ├── event.rs
│       │   └── task.rs
│       └── commands/
│           ├── mod.rs
│           ├── calendar_cmds.rs
│           ├── event_cmds.rs
│           └── task_cmds.rs
```

---

## Task 1: Project Scaffolding

**Files:**
- Delete: `Cargo.toml`, `src/main.rs`
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`, `svelte.config.js`, `index.html`
- Create: `src/main.ts`, `src/App.svelte`, `src/app.css`
- Create: `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/build.rs`
- Create: `src-tauri/capabilities/default.json`
- Create: `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`
- Modify: `.gitignore`

- [ ] **Step 1: Remove the hello-world Rust project**

```bash
rm Cargo.toml src/main.rs
rmdir src
```

- [ ] **Step 2: Create frontend configuration files**

`package.json`:
```json
{
  "name": "rusted-calendar",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  },
  "dependencies": {
    "@tauri-apps/api": "^2"
  },
  "devDependencies": {
    "@sveltejs/vite-plugin-svelte": "^5",
    "@tauri-apps/cli": "^2",
    "svelte": "^5",
    "typescript": "^5",
    "vite": "^6"
  }
}
```

`vite.config.ts`:
```typescript
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import path from "path";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  resolve: {
    alias: {
      $lib: path.resolve("./src/lib"),
    },
  },
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
```

`tsconfig.json`:
```json
{
  "compilerOptions": {
    "target": "ESNext",
    "module": "ESNext",
    "resolveJsonModule": true,
    "allowJs": true,
    "checkJs": true,
    "isolatedModules": true,
    "moduleResolution": "bundler",
    "strict": true,
    "noEmit": true,
    "skipLibCheck": true,
    "paths": {
      "$lib/*": ["./src/lib/*"]
    }
  },
  "include": ["src/**/*.ts", "src/**/*.svelte"]
}
```

`svelte.config.js`:
```javascript
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
};
```

- [ ] **Step 3: Create frontend entry point**

`index.html`:
```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Rusted Calendar</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
```

`src/main.ts`:
```typescript
import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";

mount(App, { target: document.getElementById("app")! });
```

`src/App.svelte`:
```svelte
<main>
  <h1>Rusted Calendar</h1>
  <p>Foundation scaffold working.</p>
</main>
```

`src/app.css` (dark theme base with CSS variables for future theming):
```css
:root {
  --bg-primary: #1a1a2e;
  --bg-secondary: #16213e;
  --bg-tertiary: #0f3460;
  --text-primary: #e0e0e0;
  --text-secondary: #a0a0a0;
  --text-muted: #666680;
  --accent: #e94560;
  --border: #2a2a4a;
  --card-bg: #1e1e3a;
  --success: #4a9966;
  --warning: #c9a227;
  --danger: #e55050;
  --font-family: "Inter", -apple-system, BlinkMacSystemFont, sans-serif;
  --font-size-base: 14px;
  --radius: 6px;
  --sidebar-width: 220px;
  --task-panel-width: 240px;
  --topbar-height: 48px;
  --statusbar-height: 28px;
}

*,
*::before,
*::after {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

html,
body,
#app {
  height: 100%;
  overflow: hidden;
}

body {
  font-family: var(--font-family);
  font-size: var(--font-size-base);
  color: var(--text-primary);
  background: var(--bg-primary);
}

::-webkit-scrollbar {
  width: 6px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: var(--border);
  border-radius: 3px;
}
```

- [ ] **Step 4: Create Tauri backend**

`src-tauri/Cargo.toml`:
```toml
[package]
name = "rusted-calendar"
version = "0.1.0"
edition = "2024"

[lib]
name = "rusted_calendar_lib"
crate-type = ["lib", "cdylib", "staticlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.32", features = ["bundled"] }
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
```

`src-tauri/build.rs`:
```rust
fn main() {
    tauri_build::build();
}
```

`src-tauri/tauri.conf.json`:
```json
{
  "$schema": "https://raw.githubusercontent.com/nicegui/nicegui/main/nicegui/static/tauri/tauri-conf-schema.json",
  "productName": "Rusted Calendar",
  "version": "0.1.0",
  "identifier": "com.rusted-calendar.app",
  "build": {
    "frontendDist": "../dist",
    "devUrl": "http://localhost:1420",
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build"
  },
  "app": {
    "title": "Rusted Calendar",
    "windows": [
      {
        "title": "Rusted Calendar",
        "width": 1200,
        "height": 800,
        "minWidth": 800,
        "minHeight": 600
      }
    ],
    "security": {
      "csp": null
    }
  }
}
```

`src-tauri/capabilities/default.json`:
```json
{
  "identifier": "default",
  "description": "Default capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default"
  ]
}
```

`src-tauri/src/main.rs`:
```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rusted_calendar_lib::run();
}
```

`src-tauri/src/lib.rs`:
```rust
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 5: Update `.gitignore`**

```
/target
/dist
node_modules
.superpowers/
```

- [ ] **Step 6: Install dependencies**

```bash
npm install
```

- [ ] **Step 7: Verify the Rust backend compiles**

```bash
cd src-tauri && cargo check
```

Expected: compiles successfully with no errors.

- [ ] **Step 8: Verify `npm run tauri dev` launches the app**

```bash
npm run tauri dev
```

Expected: a native window opens showing "Rusted Calendar" and "Foundation scaffold working."

Close the window after verifying.

- [ ] **Step 9: Commit**

```bash
git add -A
git commit -m "feat: scaffold Tauri v2 + Svelte 5 project"
```

---

## Task 2: Database Initialization

**Files:**
- Create: `src-tauri/src/db/mod.rs`, `src-tauri/src/db/init.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write the failing test for database initialization**

Create `src-tauri/src/db/mod.rs`:
```rust
pub mod init;
```

Create `src-tauri/src/db/init.rs`:
```rust
use rusqlite::Connection;

pub fn initialize_db(_conn: &Connection) -> Result<(), rusqlite::Error> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        initialize_db(&conn).unwrap();
        conn
    }

    #[test]
    fn creates_all_tables() {
        let conn = setup();
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert!(tables.contains(&"event_log".to_string()));
        assert!(tables.contains(&"accounts".to_string()));
        assert!(tables.contains(&"calendars".to_string()));
        assert!(tables.contains(&"events".to_string()));
        assert!(tables.contains(&"tasks".to_string()));
        assert!(tables.contains(&"reminders".to_string()));
    }

    #[test]
    fn initialize_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        initialize_db(&conn).unwrap();
        initialize_db(&conn).unwrap(); // second call should not error
    }
}
```

Add the db module to `src-tauri/src/lib.rs`:
```rust
mod db;

pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd src-tauri && cargo test db::init::tests
```

Expected: FAIL — `todo!()` panics.

- [ ] **Step 3: Implement the schema migration**

Replace the `initialize_db` function body in `src-tauri/src/db/init.rs` (keep the tests):

```rust
pub fn initialize_db(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "
        PRAGMA journal_mode=WAL;
        PRAGMA foreign_keys=ON;

        CREATE TABLE IF NOT EXISTS event_log (
            sequence_id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            operation TEXT NOT NULL CHECK(operation IN ('create', 'update', 'delete')),
            payload TEXT NOT NULL,
            origin TEXT NOT NULL DEFAULT 'local',
            synced INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS accounts (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            server_url TEXT NOT NULL,
            auth_encrypted TEXT,
            sync_token TEXT,
            color TEXT
        );

        CREATE TABLE IF NOT EXISTS calendars (
            id TEXT PRIMARY KEY,
            account_id TEXT,
            name TEXT NOT NULL,
            color TEXT NOT NULL DEFAULT '#4a9966',
            ctag TEXT,
            is_local_only INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS events (
            id TEXT PRIMARY KEY,
            calendar_id TEXT NOT NULL,
            uid TEXT,
            etag TEXT,
            summary TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            location TEXT NOT NULL DEFAULT '',
            dtstart TEXT NOT NULL,
            dtend TEXT NOT NULL,
            all_day INTEGER NOT NULL DEFAULT 0,
            rrule TEXT,
            recurrence_id TEXT,
            reminders TEXT NOT NULL DEFAULT '[]',
            raw_ical TEXT,
            FOREIGN KEY (calendar_id) REFERENCES calendars(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            calendar_id TEXT NOT NULL,
            uid TEXT,
            etag TEXT,
            summary TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            priority INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'needs-action',
            due TEXT,
            completed_at TEXT,
            tags TEXT NOT NULL DEFAULT '[]',
            parent_id TEXT,
            rrule TEXT,
            raw_ical TEXT,
            FOREIGN KEY (calendar_id) REFERENCES calendars(id) ON DELETE CASCADE,
            FOREIGN KEY (parent_id) REFERENCES tasks(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS reminders (
            id TEXT PRIMARY KEY,
            entity_type TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            trigger_at TEXT NOT NULL,
            snoozed_until TEXT,
            dismissed INTEGER NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_event_log_entity ON event_log(entity_type, entity_id);
        CREATE INDEX IF NOT EXISTS idx_event_log_synced ON event_log(synced);
        CREATE INDEX IF NOT EXISTS idx_events_calendar ON events(calendar_id);
        CREATE INDEX IF NOT EXISTS idx_events_dtstart ON events(dtstart);
        CREATE INDEX IF NOT EXISTS idx_tasks_calendar ON tasks(calendar_id);
        CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
        CREATE INDEX IF NOT EXISTS idx_tasks_due ON tasks(due);
        CREATE INDEX IF NOT EXISTS idx_reminders_trigger ON reminders(trigger_at);
        ",
    )
}
```

- [ ] **Step 4: Run tests to verify they pass**

```bash
cd src-tauri && cargo test db::init::tests
```

Expected: 2 tests pass.

- [ ] **Step 5: Wire database into Tauri app state**

Update `src-tauri/src/db/mod.rs`:
```rust
pub mod init;

use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
}
```

Update `src-tauri/src/lib.rs`:
```rust
mod db;

use db::AppState;
use rusqlite::Connection;
use std::sync::Mutex;

pub fn run() {
    let data_dir = dirs_or_default();
    std::fs::create_dir_all(&data_dir).expect("failed to create data directory");

    let db_path = data_dir.join("rusted-calendar.db");
    let conn = Connection::open(&db_path).expect("failed to open database");
    db::init::initialize_db(&conn).expect("failed to initialize database");

    tauri::Builder::default()
        .manage(AppState {
            db: Mutex::new(conn),
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn dirs_or_default() -> std::path::PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("rusted-calendar")
}
```

Add `dirs` to `src-tauri/Cargo.toml` dependencies:
```toml
dirs = "6"
```

- [ ] **Step 6: Verify it compiles**

```bash
cd src-tauri && cargo check
```

Expected: compiles with no errors.

- [ ] **Step 7: Commit**

```bash
cd src-tauri && cargo test db::init::tests
git add -A
git commit -m "feat: add SQLite database initialization with event-sourced schema"
```

---

## Task 3: Event Store

**Files:**
- Create: `src-tauri/src/db/event_store.rs`
- Modify: `src-tauri/src/db/mod.rs`

- [ ] **Step 1: Write failing tests for the event store**

Create `src-tauri/src/db/event_store.rs`:
```rust
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct EventLogEntry {
    pub sequence_id: i64,
    pub timestamp: String,
    pub entity_type: String,
    pub entity_id: String,
    pub operation: String,
    pub payload: String,
    pub origin: String,
    pub synced: bool,
}

pub fn append(
    _conn: &Connection,
    _entity_type: &str,
    _entity_id: &str,
    _operation: &str,
    _payload: &str,
    _origin: &str,
) -> Result<i64, rusqlite::Error> {
    todo!()
}

pub fn get_unsynced(_conn: &Connection) -> Result<Vec<EventLogEntry>, rusqlite::Error> {
    todo!()
}

pub fn mark_synced(_conn: &Connection, _sequence_id: i64) -> Result<(), rusqlite::Error> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init::initialize_db;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        initialize_db(&conn).unwrap();
        conn
    }

    #[test]
    fn append_creates_entry_and_returns_id() {
        let conn = setup();
        let id = append(&conn, "calendar", "cal-1", "create", r#"{"name":"Work"}"#, "local").unwrap();
        assert!(id > 0);

        let id2 = append(&conn, "calendar", "cal-1", "update", r#"{"name":"Work2"}"#, "local").unwrap();
        assert_eq!(id2, id + 1);
    }

    #[test]
    fn get_unsynced_returns_only_unsynced_entries() {
        let conn = setup();
        append(&conn, "calendar", "cal-1", "create", r#"{}"#, "local").unwrap();
        append(&conn, "event", "evt-1", "create", r#"{}"#, "local").unwrap();

        let entries = get_unsynced(&conn).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].entity_type, "calendar");
        assert_eq!(entries[1].entity_type, "event");
        assert!(!entries[0].synced);
    }

    #[test]
    fn mark_synced_excludes_from_unsynced() {
        let conn = setup();
        let id = append(&conn, "calendar", "cal-1", "create", r#"{}"#, "local").unwrap();
        append(&conn, "event", "evt-1", "create", r#"{}"#, "local").unwrap();

        mark_synced(&conn, id).unwrap();

        let entries = get_unsynced(&conn).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].entity_type, "event");
    }
}
```

Add to `src-tauri/src/db/mod.rs`:
```rust
pub mod init;
pub mod event_store;

use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
}
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
cd src-tauri && cargo test db::event_store::tests
```

Expected: FAIL — 3 tests panic with `todo!()`.

- [ ] **Step 3: Implement the event store functions**

Replace the function bodies in `src-tauri/src/db/event_store.rs` (keep structs and tests):

```rust
pub fn append(
    conn: &Connection,
    entity_type: &str,
    entity_id: &str,
    operation: &str,
    payload: &str,
    origin: &str,
) -> Result<i64, rusqlite::Error> {
    let timestamp = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO event_log (timestamp, entity_type, entity_id, operation, payload, origin, synced)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
        params![timestamp, entity_type, entity_id, operation, payload, origin],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_unsynced(conn: &Connection) -> Result<Vec<EventLogEntry>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT sequence_id, timestamp, entity_type, entity_id, operation, payload, origin, synced
         FROM event_log WHERE synced = 0 ORDER BY sequence_id",
    )?;
    let entries = stmt
        .query_map([], |row| {
            Ok(EventLogEntry {
                sequence_id: row.get(0)?,
                timestamp: row.get(1)?,
                entity_type: row.get(2)?,
                entity_id: row.get(3)?,
                operation: row.get(4)?,
                payload: row.get(5)?,
                origin: row.get(6)?,
                synced: row.get::<_, i32>(7)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(entries)
}

pub fn mark_synced(conn: &Connection, sequence_id: i64) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE event_log SET synced = 1 WHERE sequence_id = ?1",
        params![sequence_id],
    )?;
    Ok(())
}
```

- [ ] **Step 4: Run tests to verify they pass**

```bash
cd src-tauri && cargo test db::event_store::tests
```

Expected: 3 tests pass.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: add append-only event store for event-sourced persistence"
```

---

## Task 4: Calendar Model & CRUD

**Files:**
- Create: `src-tauri/src/models/mod.rs`, `src-tauri/src/models/calendar.rs`
- Create: `src-tauri/src/db/calendars.rs`
- Create: `src-tauri/src/commands/mod.rs`, `src-tauri/src/commands/calendar_cmds.rs`
- Modify: `src-tauri/src/db/mod.rs`, `src-tauri/src/lib.rs`

- [ ] **Step 1: Define the Calendar model**

Create `src-tauri/src/models/mod.rs`:
```rust
pub mod calendar;
```

Create `src-tauri/src/models/calendar.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Calendar {
    pub id: String,
    pub account_id: Option<String>,
    pub name: String,
    pub color: String,
    pub ctag: Option<String>,
    pub is_local_only: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateCalendarInput {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCalendarInput {
    pub name: Option<String>,
    pub color: Option<String>,
}
```

Add `mod models;` to `src-tauri/src/lib.rs`.

- [ ] **Step 2: Write failing tests for calendar CRUD**

Create `src-tauri/src/db/calendars.rs`:
```rust
use rusqlite::{params, Connection};

use crate::db::event_store;
use crate::models::calendar::{Calendar, CreateCalendarInput, UpdateCalendarInput};

pub fn create(conn: &Connection, input: CreateCalendarInput) -> Result<Calendar, String> {
    let _ = (conn, input);
    todo!()
}

pub fn list(conn: &Connection) -> Result<Vec<Calendar>, String> {
    let _ = conn;
    todo!()
}

pub fn get(conn: &Connection, id: &str) -> Result<Calendar, String> {
    let _ = (conn, id);
    todo!()
}

pub fn update(conn: &Connection, id: &str, input: UpdateCalendarInput) -> Result<Calendar, String> {
    let _ = (conn, id, input);
    todo!()
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    let _ = (conn, id);
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init::initialize_db;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        initialize_db(&conn).unwrap();
        conn
    }

    #[test]
    fn create_and_get_calendar() {
        let conn = setup();
        let cal = create(
            &conn,
            CreateCalendarInput {
                name: "Personal".into(),
                color: Some("#ff0000".into()),
            },
        )
        .unwrap();

        assert_eq!(cal.name, "Personal");
        assert_eq!(cal.color, "#ff0000");
        assert!(cal.is_local_only);

        let fetched = get(&conn, &cal.id).unwrap();
        assert_eq!(fetched.id, cal.id);
        assert_eq!(fetched.name, "Personal");
    }

    #[test]
    fn create_uses_default_color() {
        let conn = setup();
        let cal = create(
            &conn,
            CreateCalendarInput {
                name: "Work".into(),
                color: None,
            },
        )
        .unwrap();
        assert_eq!(cal.color, "#4a9966");
    }

    #[test]
    fn list_calendars() {
        let conn = setup();
        create(
            &conn,
            CreateCalendarInput { name: "A".into(), color: None },
        )
        .unwrap();
        create(
            &conn,
            CreateCalendarInput { name: "B".into(), color: None },
        )
        .unwrap();

        let cals = list(&conn).unwrap();
        assert_eq!(cals.len(), 2);
    }

    #[test]
    fn update_calendar() {
        let conn = setup();
        let cal = create(
            &conn,
            CreateCalendarInput { name: "Old".into(), color: None },
        )
        .unwrap();

        let updated = update(
            &conn,
            &cal.id,
            UpdateCalendarInput {
                name: Some("New".into()),
                color: Some("#00ff00".into()),
            },
        )
        .unwrap();

        assert_eq!(updated.name, "New");
        assert_eq!(updated.color, "#00ff00");
    }

    #[test]
    fn delete_calendar() {
        let conn = setup();
        let cal = create(
            &conn,
            CreateCalendarInput { name: "Temp".into(), color: None },
        )
        .unwrap();

        delete(&conn, &cal.id).unwrap();
        let result = get(&conn, &cal.id);
        assert!(result.is_err());
    }

    #[test]
    fn create_appends_to_event_log() {
        let conn = setup();
        create(
            &conn,
            CreateCalendarInput { name: "Test".into(), color: None },
        )
        .unwrap();

        let unsynced = event_store::get_unsynced(&conn).unwrap();
        assert_eq!(unsynced.len(), 1);
        assert_eq!(unsynced[0].entity_type, "calendar");
        assert_eq!(unsynced[0].operation, "create");
    }
}
```

Add `pub mod calendars;` to `src-tauri/src/db/mod.rs`.

- [ ] **Step 3: Run tests to verify they fail**

```bash
cd src-tauri && cargo test db::calendars::tests
```

Expected: FAIL — 6 tests panic with `todo!()`.

- [ ] **Step 4: Implement calendar CRUD**

Replace function bodies in `src-tauri/src/db/calendars.rs` (keep tests):

```rust
pub fn create(conn: &Connection, input: CreateCalendarInput) -> Result<Calendar, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let color = input.color.unwrap_or_else(|| "#4a9966".into());

    let calendar = Calendar {
        id: id.clone(),
        account_id: None,
        name: input.name,
        color,
        ctag: None,
        is_local_only: true,
    };

    let payload = serde_json::to_string(&calendar).map_err(|e| e.to_string())?;
    event_store::append(conn, "calendar", &id, "create", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO calendars (id, account_id, name, color, ctag, is_local_only)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            calendar.id,
            calendar.account_id,
            calendar.name,
            calendar.color,
            calendar.ctag,
            calendar.is_local_only as i32
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(calendar)
}

pub fn list(conn: &Connection) -> Result<Vec<Calendar>, String> {
    let mut stmt = conn
        .prepare("SELECT id, account_id, name, color, ctag, is_local_only FROM calendars ORDER BY name")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Calendar {
                id: row.get(0)?,
                account_id: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                ctag: row.get(4)?,
                is_local_only: row.get::<_, i32>(5)? != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(rows)
}

pub fn get(conn: &Connection, id: &str) -> Result<Calendar, String> {
    conn.query_row(
        "SELECT id, account_id, name, color, ctag, is_local_only FROM calendars WHERE id = ?1",
        params![id],
        |row| {
            Ok(Calendar {
                id: row.get(0)?,
                account_id: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                ctag: row.get(4)?,
                is_local_only: row.get::<_, i32>(5)? != 0,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn update(conn: &Connection, id: &str, input: UpdateCalendarInput) -> Result<Calendar, String> {
    let existing = get(conn, id)?;

    let name = input.name.unwrap_or(existing.name);
    let color = input.color.unwrap_or(existing.color);

    let payload = serde_json::json!({ "name": name, "color": color }).to_string();
    event_store::append(conn, "calendar", id, "update", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE calendars SET name = ?1, color = ?2 WHERE id = ?3",
        params![name, color, id],
    )
    .map_err(|e| e.to_string())?;

    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    event_store::append(conn, "calendar", id, "delete", "{}", "local")
        .map_err(|e| e.to_string())?;

    conn.execute("DELETE FROM calendars WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}
```

Add imports at top:
```rust
use uuid;
use serde_json;
```

- [ ] **Step 5: Run tests to verify they pass**

```bash
cd src-tauri && cargo test db::calendars::tests
```

Expected: 6 tests pass.

- [ ] **Step 6: Wire Tauri commands**

Create `src-tauri/src/commands/mod.rs`:
```rust
pub mod calendar_cmds;
```

Create `src-tauri/src/commands/calendar_cmds.rs`:
```rust
use tauri::State;

use crate::db::{calendars, AppState};
use crate::models::calendar::{Calendar, CreateCalendarInput, UpdateCalendarInput};

#[tauri::command]
pub fn create_calendar(state: State<'_, AppState>, input: CreateCalendarInput) -> Result<Calendar, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::create(&conn, input)
}

#[tauri::command]
pub fn list_calendars(state: State<'_, AppState>) -> Result<Vec<Calendar>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::list(&conn)
}

#[tauri::command]
pub fn get_calendar(state: State<'_, AppState>, id: String) -> Result<Calendar, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::get(&conn, &id)
}

#[tauri::command]
pub fn update_calendar(state: State<'_, AppState>, id: String, input: UpdateCalendarInput) -> Result<Calendar, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::update(&conn, &id, input)
}

#[tauri::command]
pub fn delete_calendar(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    calendars::delete(&conn, &id)
}
```

Update `src-tauri/src/lib.rs` to register commands:
```rust
mod commands;
mod db;
mod models;

use db::AppState;
use rusqlite::Connection;
use std::sync::Mutex;

use commands::calendar_cmds::*;

pub fn run() {
    let data_dir = dirs_or_default();
    std::fs::create_dir_all(&data_dir).expect("failed to create data directory");

    let db_path = data_dir.join("rusted-calendar.db");
    let conn = Connection::open(&db_path).expect("failed to open database");
    db::init::initialize_db(&conn).expect("failed to initialize database");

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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn dirs_or_default() -> std::path::PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("rusted-calendar")
}
```

- [ ] **Step 7: Verify it compiles**

```bash
cd src-tauri && cargo check
```

Expected: compiles with no errors.

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "feat: add Calendar model with CRUD operations and Tauri commands"
```

---

## Task 5: Calendar Event Model & CRUD

**Files:**
- Create: `src-tauri/src/models/event.rs`, `src-tauri/src/db/events.rs`
- Create: `src-tauri/src/commands/event_cmds.rs`
- Modify: `src-tauri/src/models/mod.rs`, `src-tauri/src/db/mod.rs`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/lib.rs`

- [ ] **Step 1: Define the CalendarEvent model**

Create `src-tauri/src/models/event.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub calendar_id: String,
    pub uid: Option<String>,
    pub etag: Option<String>,
    pub summary: String,
    pub description: String,
    pub location: String,
    pub dtstart: String,
    pub dtend: String,
    pub all_day: bool,
    pub rrule: Option<String>,
    pub recurrence_id: Option<String>,
    pub reminders: String,
    pub raw_ical: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateEventInput {
    pub calendar_id: String,
    pub summary: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub dtstart: String,
    pub dtend: String,
    pub all_day: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEventInput {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub dtstart: Option<String>,
    pub dtend: Option<String>,
    pub all_day: Option<bool>,
}
```

Add `pub mod event;` to `src-tauri/src/models/mod.rs`.

- [ ] **Step 2: Write failing tests for event CRUD**

Create `src-tauri/src/db/events.rs`:
```rust
use rusqlite::{params, Connection};

use crate::db::event_store;
use crate::models::event::{CalendarEvent, CreateEventInput, UpdateEventInput};

pub fn create(conn: &Connection, input: CreateEventInput) -> Result<CalendarEvent, String> {
    let _ = (conn, input);
    todo!()
}

pub fn list_by_range(conn: &Connection, calendar_id: &str, start: &str, end: &str) -> Result<Vec<CalendarEvent>, String> {
    let _ = (conn, calendar_id, start, end);
    todo!()
}

pub fn get(conn: &Connection, id: &str) -> Result<CalendarEvent, String> {
    let _ = (conn, id);
    todo!()
}

pub fn update(conn: &Connection, id: &str, input: UpdateEventInput) -> Result<CalendarEvent, String> {
    let _ = (conn, id, input);
    todo!()
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    let _ = (conn, id);
    todo!()
}

fn row_to_event(row: &rusqlite::Row) -> Result<CalendarEvent, rusqlite::Error> {
    Ok(CalendarEvent {
        id: row.get(0)?,
        calendar_id: row.get(1)?,
        uid: row.get(2)?,
        etag: row.get(3)?,
        summary: row.get(4)?,
        description: row.get(5)?,
        location: row.get(6)?,
        dtstart: row.get(7)?,
        dtend: row.get(8)?,
        all_day: row.get::<_, i32>(9)? != 0,
        rrule: row.get(10)?,
        recurrence_id: row.get(11)?,
        reminders: row.get(12)?,
        raw_ical: row.get(13)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{calendars, init::initialize_db};
    use crate::models::calendar::CreateCalendarInput;

    fn setup() -> (Connection, String) {
        let conn = Connection::open_in_memory().unwrap();
        initialize_db(&conn).unwrap();
        let cal = calendars::create(
            &conn,
            CreateCalendarInput { name: "Test".into(), color: None },
        )
        .unwrap();
        (conn, cal.id)
    }

    #[test]
    fn create_and_get_event() {
        let (conn, cal_id) = setup();
        let evt = create(
            &conn,
            CreateEventInput {
                calendar_id: cal_id,
                summary: "Meeting".into(),
                description: Some("Team sync".into()),
                location: Some("Room 42".into()),
                dtstart: "2026-04-09T10:00:00".into(),
                dtend: "2026-04-09T11:00:00".into(),
                all_day: None,
            },
        )
        .unwrap();

        assert_eq!(evt.summary, "Meeting");
        assert_eq!(evt.description, "Team sync");
        assert_eq!(evt.location, "Room 42");
        assert!(!evt.all_day);

        let fetched = get(&conn, &evt.id).unwrap();
        assert_eq!(fetched.summary, "Meeting");
    }

    #[test]
    fn list_by_date_range() {
        let (conn, cal_id) = setup();
        create(&conn, CreateEventInput {
            calendar_id: cal_id.clone(),
            summary: "April Event".into(),
            description: None, location: None,
            dtstart: "2026-04-15T10:00:00".into(),
            dtend: "2026-04-15T11:00:00".into(),
            all_day: None,
        }).unwrap();
        create(&conn, CreateEventInput {
            calendar_id: cal_id.clone(),
            summary: "May Event".into(),
            description: None, location: None,
            dtstart: "2026-05-10T10:00:00".into(),
            dtend: "2026-05-10T11:00:00".into(),
            all_day: None,
        }).unwrap();

        let april = list_by_range(&conn, &cal_id, "2026-04-01", "2026-05-01").unwrap();
        assert_eq!(april.len(), 1);
        assert_eq!(april[0].summary, "April Event");
    }

    #[test]
    fn update_event() {
        let (conn, cal_id) = setup();
        let evt = create(&conn, CreateEventInput {
            calendar_id: cal_id,
            summary: "Old".into(),
            description: None, location: None,
            dtstart: "2026-04-09T10:00:00".into(),
            dtend: "2026-04-09T11:00:00".into(),
            all_day: None,
        }).unwrap();

        let updated = update(&conn, &evt.id, UpdateEventInput {
            summary: Some("New".into()),
            description: None, location: None,
            dtstart: None, dtend: None, all_day: None,
        }).unwrap();

        assert_eq!(updated.summary, "New");
    }

    #[test]
    fn delete_event() {
        let (conn, cal_id) = setup();
        let evt = create(&conn, CreateEventInput {
            calendar_id: cal_id,
            summary: "Temp".into(),
            description: None, location: None,
            dtstart: "2026-04-09T10:00:00".into(),
            dtend: "2026-04-09T11:00:00".into(),
            all_day: None,
        }).unwrap();

        delete(&conn, &evt.id).unwrap();
        assert!(get(&conn, &evt.id).is_err());
    }
}
```

Add `pub mod events;` to `src-tauri/src/db/mod.rs`.

- [ ] **Step 3: Run tests to verify they fail**

```bash
cd src-tauri && cargo test db::events::tests
```

Expected: FAIL — 4 tests panic with `todo!()`.

- [ ] **Step 4: Implement event CRUD**

Replace function bodies in `src-tauri/src/db/events.rs` (keep `row_to_event` and tests):

```rust
pub fn create(conn: &Connection, input: CreateEventInput) -> Result<CalendarEvent, String> {
    let id = uuid::Uuid::new_v4().to_string();

    let event = CalendarEvent {
        id: id.clone(),
        calendar_id: input.calendar_id,
        uid: None,
        etag: None,
        summary: input.summary,
        description: input.description.unwrap_or_default(),
        location: input.location.unwrap_or_default(),
        dtstart: input.dtstart,
        dtend: input.dtend,
        all_day: input.all_day.unwrap_or(false),
        rrule: None,
        recurrence_id: None,
        reminders: "[]".into(),
        raw_ical: None,
    };

    let payload = serde_json::to_string(&event).map_err(|e| e.to_string())?;
    event_store::append(conn, "event", &id, "create", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO events (id, calendar_id, uid, etag, summary, description, location,
         dtstart, dtend, all_day, rrule, recurrence_id, reminders, raw_ical)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            event.id, event.calendar_id, event.uid, event.etag,
            event.summary, event.description, event.location,
            event.dtstart, event.dtend, event.all_day as i32,
            event.rrule, event.recurrence_id, event.reminders, event.raw_ical
        ],
    ).map_err(|e| e.to_string())?;

    Ok(event)
}

pub fn list_by_range(conn: &Connection, calendar_id: &str, start: &str, end: &str) -> Result<Vec<CalendarEvent>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, calendar_id, uid, etag, summary, description, location,
             dtstart, dtend, all_day, rrule, recurrence_id, reminders, raw_ical
             FROM events WHERE calendar_id = ?1 AND dtstart >= ?2 AND dtstart < ?3
             ORDER BY dtstart",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map(params![calendar_id, start, end], |row| row_to_event(row))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(rows)
}

pub fn get(conn: &Connection, id: &str) -> Result<CalendarEvent, String> {
    conn.query_row(
        "SELECT id, calendar_id, uid, etag, summary, description, location,
         dtstart, dtend, all_day, rrule, recurrence_id, reminders, raw_ical
         FROM events WHERE id = ?1",
        params![id],
        |row| row_to_event(row),
    )
    .map_err(|e| e.to_string())
}

pub fn update(conn: &Connection, id: &str, input: UpdateEventInput) -> Result<CalendarEvent, String> {
    let existing = get(conn, id)?;

    let summary = input.summary.unwrap_or(existing.summary);
    let description = input.description.unwrap_or(existing.description);
    let location = input.location.unwrap_or(existing.location);
    let dtstart = input.dtstart.unwrap_or(existing.dtstart);
    let dtend = input.dtend.unwrap_or(existing.dtend);
    let all_day = input.all_day.unwrap_or(existing.all_day);

    let payload = serde_json::json!({
        "summary": summary, "description": description, "location": location,
        "dtstart": dtstart, "dtend": dtend, "all_day": all_day,
    })
    .to_string();
    event_store::append(conn, "event", id, "update", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE events SET summary=?1, description=?2, location=?3,
         dtstart=?4, dtend=?5, all_day=?6 WHERE id=?7",
        params![summary, description, location, dtstart, dtend, all_day as i32, id],
    )
    .map_err(|e| e.to_string())?;

    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    event_store::append(conn, "event", id, "delete", "{}", "local")
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM events WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
```

- [ ] **Step 5: Run tests to verify they pass**

```bash
cd src-tauri && cargo test db::events::tests
```

Expected: 4 tests pass.

- [ ] **Step 6: Wire Tauri commands**

Create `src-tauri/src/commands/event_cmds.rs`:
```rust
use tauri::State;

use crate::db::{events, AppState};
use crate::models::event::{CalendarEvent, CreateEventInput, UpdateEventInput};

#[tauri::command]
pub fn create_event(state: State<'_, AppState>, input: CreateEventInput) -> Result<CalendarEvent, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::create(&conn, input)
}

#[tauri::command]
pub fn list_events(state: State<'_, AppState>, calendar_id: String, start: String, end: String) -> Result<Vec<CalendarEvent>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::list_by_range(&conn, &calendar_id, &start, &end)
}

#[tauri::command]
pub fn get_event(state: State<'_, AppState>, id: String) -> Result<CalendarEvent, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::get(&conn, &id)
}

#[tauri::command]
pub fn update_event(state: State<'_, AppState>, id: String, input: UpdateEventInput) -> Result<CalendarEvent, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::update(&conn, &id, input)
}

#[tauri::command]
pub fn delete_event(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    events::delete(&conn, &id)
}
```

Add `pub mod event_cmds;` to `src-tauri/src/commands/mod.rs`.

Add to imports and `invoke_handler` in `src-tauri/src/lib.rs`:
```rust
use commands::event_cmds::*;

// In the invoke_handler, add:
// create_event, list_events, get_event, update_event, delete_event,
```

- [ ] **Step 7: Verify it compiles and all tests pass**

```bash
cd src-tauri && cargo test
```

Expected: all tests pass (init: 2, event_store: 3, calendars: 6, events: 4).

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "feat: add CalendarEvent model with CRUD operations and Tauri commands"
```

---

## Task 6: Task Model & CRUD

**Files:**
- Create: `src-tauri/src/models/task.rs`, `src-tauri/src/db/tasks.rs`
- Create: `src-tauri/src/commands/task_cmds.rs`
- Modify: `src-tauri/src/models/mod.rs`, `src-tauri/src/db/mod.rs`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/lib.rs`

- [ ] **Step 1: Define the Task model**

Create `src-tauri/src/models/task.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub calendar_id: String,
    pub uid: Option<String>,
    pub etag: Option<String>,
    pub summary: String,
    pub description: String,
    pub priority: i32,
    pub status: String,
    pub due: Option<String>,
    pub completed_at: Option<String>,
    pub tags: String,
    pub parent_id: Option<String>,
    pub rrule: Option<String>,
    pub raw_ical: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskInput {
    pub calendar_id: String,
    pub summary: String,
    pub description: Option<String>,
    pub priority: Option<i32>,
    pub due: Option<String>,
    pub tags: Option<Vec<String>>,
    pub parent_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskInput {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub priority: Option<i32>,
    pub status: Option<String>,
    pub due: Option<String>,
    pub tags: Option<Vec<String>>,
}
```

Add `pub mod task;` to `src-tauri/src/models/mod.rs`.

- [ ] **Step 2: Write failing tests for task CRUD**

Create `src-tauri/src/db/tasks.rs`:
```rust
use rusqlite::{params, Connection};

use crate::db::event_store;
use crate::models::task::{CreateTaskInput, Task, UpdateTaskInput};

pub fn create(conn: &Connection, input: CreateTaskInput) -> Result<Task, String> {
    let _ = (conn, input);
    todo!()
}

pub fn list_by_calendar(conn: &Connection, calendar_id: &str) -> Result<Vec<Task>, String> {
    let _ = (conn, calendar_id);
    todo!()
}

pub fn list_by_status(conn: &Connection, status: &str) -> Result<Vec<Task>, String> {
    let _ = (conn, status);
    todo!()
}

pub fn get(conn: &Connection, id: &str) -> Result<Task, String> {
    let _ = (conn, id);
    todo!()
}

pub fn update(conn: &Connection, id: &str, input: UpdateTaskInput) -> Result<Task, String> {
    let _ = (conn, id, input);
    todo!()
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    let _ = (conn, id);
    todo!()
}

fn row_to_task(row: &rusqlite::Row) -> Result<Task, rusqlite::Error> {
    Ok(Task {
        id: row.get(0)?,
        calendar_id: row.get(1)?,
        uid: row.get(2)?,
        etag: row.get(3)?,
        summary: row.get(4)?,
        description: row.get(5)?,
        priority: row.get(6)?,
        status: row.get(7)?,
        due: row.get(8)?,
        completed_at: row.get(9)?,
        tags: row.get(10)?,
        parent_id: row.get(11)?,
        rrule: row.get(12)?,
        raw_ical: row.get(13)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{calendars, init::initialize_db};
    use crate::models::calendar::CreateCalendarInput;

    fn setup() -> (Connection, String) {
        let conn = Connection::open_in_memory().unwrap();
        initialize_db(&conn).unwrap();
        let cal = calendars::create(
            &conn,
            CreateCalendarInput { name: "Test".into(), color: None },
        )
        .unwrap();
        (conn, cal.id)
    }

    #[test]
    fn create_and_get_task() {
        let (conn, cal_id) = setup();
        let task = create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id,
                summary: "Buy groceries".into(),
                description: Some("Milk, eggs, bread".into()),
                priority: Some(1),
                due: Some("2026-04-10".into()),
                tags: Some(vec!["errands".into()]),
                parent_id: None,
            },
        )
        .unwrap();

        assert_eq!(task.summary, "Buy groceries");
        assert_eq!(task.priority, 1);
        assert_eq!(task.status, "needs-action");
        assert_eq!(task.tags, r#"["errands"]"#);

        let fetched = get(&conn, &task.id).unwrap();
        assert_eq!(fetched.summary, "Buy groceries");
    }

    #[test]
    fn list_by_calendar_and_status() {
        let (conn, cal_id) = setup();
        create(&conn, CreateTaskInput {
            calendar_id: cal_id.clone(), summary: "Task A".into(),
            description: None, priority: None, due: None, tags: None, parent_id: None,
        }).unwrap();
        let task_b = create(&conn, CreateTaskInput {
            calendar_id: cal_id.clone(), summary: "Task B".into(),
            description: None, priority: None, due: None, tags: None, parent_id: None,
        }).unwrap();

        // Complete task B
        update(&conn, &task_b.id, UpdateTaskInput {
            summary: None, description: None, priority: None,
            status: Some("completed".into()), due: None, tags: None,
        }).unwrap();

        let all = list_by_calendar(&conn, &cal_id).unwrap();
        assert_eq!(all.len(), 2);

        let active = list_by_status(&conn, "needs-action").unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].summary, "Task A");
    }

    #[test]
    fn create_subtask() {
        let (conn, cal_id) = setup();
        let parent = create(&conn, CreateTaskInput {
            calendar_id: cal_id.clone(), summary: "Parent".into(),
            description: None, priority: None, due: None, tags: None, parent_id: None,
        }).unwrap();

        let child = create(&conn, CreateTaskInput {
            calendar_id: cal_id, summary: "Child".into(),
            description: None, priority: None, due: None, tags: None,
            parent_id: Some(parent.id.clone()),
        }).unwrap();

        assert_eq!(child.parent_id, Some(parent.id));
    }

    #[test]
    fn update_task_marks_completed() {
        let (conn, cal_id) = setup();
        let task = create(&conn, CreateTaskInput {
            calendar_id: cal_id, summary: "Do thing".into(),
            description: None, priority: None, due: None, tags: None, parent_id: None,
        }).unwrap();

        let updated = update(&conn, &task.id, UpdateTaskInput {
            summary: None, description: None, priority: None,
            status: Some("completed".into()), due: None, tags: None,
        }).unwrap();

        assert_eq!(updated.status, "completed");
        assert!(updated.completed_at.is_some());
    }

    #[test]
    fn delete_task() {
        let (conn, cal_id) = setup();
        let task = create(&conn, CreateTaskInput {
            calendar_id: cal_id, summary: "Temp".into(),
            description: None, priority: None, due: None, tags: None, parent_id: None,
        }).unwrap();

        delete(&conn, &task.id).unwrap();
        assert!(get(&conn, &task.id).is_err());
    }
}
```

Add `pub mod tasks;` to `src-tauri/src/db/mod.rs`.

- [ ] **Step 3: Run tests to verify they fail**

```bash
cd src-tauri && cargo test db::tasks::tests
```

Expected: FAIL — 5 tests panic with `todo!()`.

- [ ] **Step 4: Implement task CRUD**

Replace function bodies in `src-tauri/src/db/tasks.rs` (keep `row_to_task` and tests):

```rust
pub fn create(conn: &Connection, input: CreateTaskInput) -> Result<Task, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let tags_json = serde_json::to_string(&input.tags.unwrap_or_default()).map_err(|e| e.to_string())?;

    let task = Task {
        id: id.clone(),
        calendar_id: input.calendar_id,
        uid: None,
        etag: None,
        summary: input.summary,
        description: input.description.unwrap_or_default(),
        priority: input.priority.unwrap_or(0),
        status: "needs-action".into(),
        due: input.due,
        completed_at: None,
        tags: tags_json,
        parent_id: input.parent_id,
        rrule: None,
        raw_ical: None,
    };

    let payload = serde_json::to_string(&task).map_err(|e| e.to_string())?;
    event_store::append(conn, "task", &id, "create", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO tasks (id, calendar_id, uid, etag, summary, description, priority,
         status, due, completed_at, tags, parent_id, rrule, raw_ical)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            task.id, task.calendar_id, task.uid, task.etag,
            task.summary, task.description, task.priority,
            task.status, task.due, task.completed_at,
            task.tags, task.parent_id, task.rrule, task.raw_ical
        ],
    ).map_err(|e| e.to_string())?;

    Ok(task)
}

pub fn list_by_calendar(conn: &Connection, calendar_id: &str) -> Result<Vec<Task>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, calendar_id, uid, etag, summary, description, priority,
             status, due, completed_at, tags, parent_id, rrule, raw_ical
             FROM tasks WHERE calendar_id = ?1 ORDER BY priority DESC, due ASC NULLS LAST",
        )
        .map_err(|e| e.to_string())?;

    stmt.query_map(params![calendar_id], |row| row_to_task(row))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn list_by_status(conn: &Connection, status: &str) -> Result<Vec<Task>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, calendar_id, uid, etag, summary, description, priority,
             status, due, completed_at, tags, parent_id, rrule, raw_ical
             FROM tasks WHERE status = ?1 ORDER BY priority DESC, due ASC NULLS LAST",
        )
        .map_err(|e| e.to_string())?;

    stmt.query_map(params![status], |row| row_to_task(row))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn get(conn: &Connection, id: &str) -> Result<Task, String> {
    conn.query_row(
        "SELECT id, calendar_id, uid, etag, summary, description, priority,
         status, due, completed_at, tags, parent_id, rrule, raw_ical
         FROM tasks WHERE id = ?1",
        params![id],
        |row| row_to_task(row),
    )
    .map_err(|e| e.to_string())
}

pub fn update(conn: &Connection, id: &str, input: UpdateTaskInput) -> Result<Task, String> {
    let existing = get(conn, id)?;

    let summary = input.summary.unwrap_or(existing.summary);
    let description = input.description.unwrap_or(existing.description);
    let priority = input.priority.unwrap_or(existing.priority);
    let status = input.status.unwrap_or(existing.status.clone());
    let due = input.due.or(existing.due);
    let tags = match input.tags {
        Some(t) => serde_json::to_string(&t).map_err(|e| e.to_string())?,
        None => existing.tags,
    };

    let completed_at = if status == "completed" && existing.status != "completed" {
        Some(chrono::Utc::now().to_rfc3339())
    } else if status != "completed" {
        None
    } else {
        existing.completed_at
    };

    let payload = serde_json::json!({
        "summary": summary, "description": description, "priority": priority,
        "status": status, "due": due, "tags": tags, "completed_at": completed_at,
    })
    .to_string();
    event_store::append(conn, "task", id, "update", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE tasks SET summary=?1, description=?2, priority=?3, status=?4,
         due=?5, completed_at=?6, tags=?7 WHERE id=?8",
        params![summary, description, priority, status, due, completed_at, tags, id],
    )
    .map_err(|e| e.to_string())?;

    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    event_store::append(conn, "task", id, "delete", "{}", "local")
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
```

- [ ] **Step 5: Run tests to verify they pass**

```bash
cd src-tauri && cargo test db::tasks::tests
```

Expected: 5 tests pass.

- [ ] **Step 6: Wire Tauri commands**

Create `src-tauri/src/commands/task_cmds.rs`:
```rust
use tauri::State;

use crate::db::{tasks, AppState};
use crate::models::task::{CreateTaskInput, Task, UpdateTaskInput};

#[tauri::command]
pub fn create_task(state: State<'_, AppState>, input: CreateTaskInput) -> Result<Task, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::create(&conn, input)
}

#[tauri::command]
pub fn list_tasks_by_calendar(state: State<'_, AppState>, calendar_id: String) -> Result<Vec<Task>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::list_by_calendar(&conn, &calendar_id)
}

#[tauri::command]
pub fn list_tasks_by_status(state: State<'_, AppState>, status: String) -> Result<Vec<Task>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::list_by_status(&conn, &status)
}

#[tauri::command]
pub fn get_task(state: State<'_, AppState>, id: String) -> Result<Task, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::get(&conn, &id)
}

#[tauri::command]
pub fn update_task(state: State<'_, AppState>, id: String, input: UpdateTaskInput) -> Result<Task, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::update(&conn, &id, input)
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    tasks::delete(&conn, &id)
}
```

Add `pub mod task_cmds;` to `src-tauri/src/commands/mod.rs`.

Update `src-tauri/src/lib.rs` — add imports and register all task commands in `invoke_handler`:
```rust
use commands::task_cmds::*;

// Add to invoke_handler:
// create_task, list_tasks_by_calendar, list_tasks_by_status,
// get_task, update_task, delete_task,
```

- [ ] **Step 7: Run all tests**

```bash
cd src-tauri && cargo test
```

Expected: all 20 tests pass (init: 2, event_store: 3, calendars: 6, events: 4, tasks: 5).

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "feat: add Task model with CRUD operations and Tauri commands"
```

---

## Task 7: UI Shell Layout

**Files:**
- Create: `src/lib/types.ts`
- Create: `src/lib/components/Layout.svelte`
- Create: `src/lib/components/TopBar.svelte`
- Create: `src/lib/components/LeftSidebar.svelte`
- Create: `src/lib/components/RightSidebar.svelte`
- Create: `src/lib/components/StatusBar.svelte`
- Modify: `src/App.svelte`

- [ ] **Step 1: Create shared TypeScript types**

Create `src/lib/types.ts`:
```typescript
export interface Calendar {
  id: string;
  account_id: string | null;
  name: string;
  color: string;
  ctag: string | null;
  is_local_only: boolean;
}

export interface CalendarEvent {
  id: string;
  calendar_id: string;
  uid: string | null;
  etag: string | null;
  summary: string;
  description: string;
  location: string;
  dtstart: string;
  dtend: string;
  all_day: boolean;
  rrule: string | null;
  recurrence_id: string | null;
  reminders: string;
  raw_ical: string | null;
}

export interface Task {
  id: string;
  calendar_id: string;
  uid: string | null;
  etag: string | null;
  summary: string;
  description: string;
  priority: number;
  status: "needs-action" | "in-process" | "completed";
  due: string | null;
  completed_at: string | null;
  tags: string;
  parent_id: string | null;
  rrule: string | null;
  raw_ical: string | null;
}
```

- [ ] **Step 2: Create Layout component**

Create `src/lib/components/Layout.svelte`:
```svelte
<script lang="ts">
  import TopBar from "./TopBar.svelte";
  import LeftSidebar from "./LeftSidebar.svelte";
  import RightSidebar from "./RightSidebar.svelte";
  import StatusBar from "./StatusBar.svelte";
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
  let leftOpen = $state(true);
  let rightOpen = $state(true);
</script>

<div class="layout">
  <TopBar
    onToggleLeft={() => (leftOpen = !leftOpen)}
    onToggleRight={() => (rightOpen = !rightOpen)}
  />
  <div class="main">
    {#if leftOpen}
      <LeftSidebar />
    {/if}
    <main class="content">
      {@render children()}
    </main>
    {#if rightOpen}
      <RightSidebar />
    {/if}
  </div>
  <StatusBar />
</div>

<style>
  .layout {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .main {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .content {
    flex: 1;
    overflow: auto;
    padding: 8px;
  }
</style>
```

- [ ] **Step 3: Create TopBar component**

Create `src/lib/components/TopBar.svelte`:
```svelte
<script lang="ts">
  let {
    onToggleLeft,
    onToggleRight,
  }: {
    onToggleLeft: () => void;
    onToggleRight: () => void;
  } = $props();

  let currentView = $state<"month" | "week" | "day">("month");
  let currentDate = $state(new Date());

  let monthLabel = $derived(
    currentDate.toLocaleDateString("en-US", { month: "long", year: "numeric" }),
  );

  function prevMonth() {
    const d = new Date(currentDate);
    d.setMonth(d.getMonth() - 1);
    currentDate = d;
  }

  function nextMonth() {
    const d = new Date(currentDate);
    d.setMonth(d.getMonth() + 1);
    currentDate = d;
  }

  function goToday() {
    currentDate = new Date();
  }
</script>

<header class="topbar">
  <button class="topbar-btn" onclick={onToggleLeft} title="Toggle sidebar">☰</button>
  <span class="app-title">Rusted Calendar</span>

  <div class="view-switcher">
    {#each ["month", "week", "day"] as view}
      <button
        class="view-btn"
        class:active={currentView === view}
        onclick={() => (currentView = view as typeof currentView)}
      >
        {view.charAt(0).toUpperCase() + view.slice(1)}
      </button>
    {/each}
  </div>

  <div class="date-nav">
    <button class="topbar-btn" onclick={prevMonth}>‹</button>
    <span class="month-label">{monthLabel}</span>
    <button class="topbar-btn" onclick={nextMonth}>›</button>
  </div>

  <button class="topbar-btn today-btn" onclick={goToday}>Today</button>

  <div class="spacer"></div>

  <button class="topbar-btn" title="Notifications">
    🔔
  </button>
  <button class="topbar-btn" onclick={onToggleRight} title="Toggle tasks">
    ☑
  </button>
  <button class="topbar-btn" title="Settings">⚙</button>
</header>

<style>
  .topbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    height: var(--topbar-height);
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .app-title {
    font-weight: 600;
    font-size: 15px;
    margin-right: 8px;
  }

  .view-switcher {
    display: flex;
    gap: 2px;
    background: var(--bg-primary);
    border-radius: var(--radius);
    padding: 2px;
  }

  .view-btn {
    padding: 4px 12px;
    border: none;
    border-radius: calc(var(--radius) - 2px);
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 12px;
  }

  .view-btn.active {
    background: var(--accent);
    color: white;
  }

  .date-nav {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .month-label {
    min-width: 140px;
    text-align: center;
    font-size: 14px;
  }

  .today-btn {
    font-size: 12px;
    padding: 4px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  .topbar-btn {
    background: none;
    border: none;
    color: var(--text-primary);
    cursor: pointer;
    padding: 4px 8px;
    border-radius: var(--radius);
    font-size: 16px;
  }

  .topbar-btn:hover {
    background: var(--bg-tertiary);
  }

  .spacer {
    flex: 1;
  }
</style>
```

- [ ] **Step 4: Create sidebar and status bar components**

Create `src/lib/components/LeftSidebar.svelte`:
```svelte
<aside class="left-sidebar">
  <div class="sidebar-section">
    <div class="section-label">MINI CALENDAR</div>
    <p class="placeholder">Coming next step</p>
  </div>
  <div class="sidebar-section">
    <div class="section-label">CALENDARS</div>
    <p class="placeholder">Coming next step</p>
  </div>
  <div class="sidebar-section">
    <div class="section-label">ACCOUNTS</div>
    <p class="placeholder">No accounts configured</p>
  </div>
</aside>

<style>
  .left-sidebar {
    width: var(--sidebar-width);
    border-right: 1px solid var(--border);
    background: var(--bg-secondary);
    padding: 12px;
    overflow-y: auto;
    flex-shrink: 0;
  }

  .sidebar-section {
    margin-bottom: 16px;
  }

  .section-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    margin-bottom: 8px;
    letter-spacing: 0.5px;
  }

  .placeholder {
    font-size: 12px;
    color: var(--text-secondary);
  }
</style>
```

Create `src/lib/components/RightSidebar.svelte`:
```svelte
<aside class="right-sidebar">
  <div class="sidebar-section">
    <div class="section-label">TASKS</div>
    <p class="placeholder">Coming next step</p>
  </div>
  <div class="sidebar-section">
    <div class="section-label">TAGS</div>
    <p class="placeholder">No tags yet</p>
  </div>
</aside>

<style>
  .right-sidebar {
    width: var(--task-panel-width);
    border-left: 1px solid var(--border);
    background: var(--bg-secondary);
    padding: 12px;
    overflow-y: auto;
    flex-shrink: 0;
  }

  .sidebar-section {
    margin-bottom: 16px;
  }

  .section-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    margin-bottom: 8px;
    letter-spacing: 0.5px;
  }

  .placeholder {
    font-size: 12px;
    color: var(--text-secondary);
  }
</style>
```

Create `src/lib/components/StatusBar.svelte`:
```svelte
<footer class="statusbar">
  <span class="status-item online">● Online</span>
  <span class="status-item">Last sync: never</span>
  <span class="status-item right">0 pending changes</span>
</footer>

<style>
  .statusbar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 12px;
    height: var(--statusbar-height);
    background: var(--bg-secondary);
    border-top: 1px solid var(--border);
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .online {
    color: var(--success);
  }

  .right {
    margin-left: auto;
  }
</style>
```

- [ ] **Step 5: Wire Layout into App.svelte**

Replace `src/App.svelte`:
```svelte
<script lang="ts">
  import Layout from "./lib/components/Layout.svelte";
</script>

<Layout>
  <div class="calendar-placeholder">
    <p>Month view coming in the next task.</p>
  </div>
</Layout>

<style>
  .calendar-placeholder {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--text-secondary);
  }
</style>
```

- [ ] **Step 6: Verify the layout renders**

```bash
npm run tauri dev
```

Expected: App window shows the three-column layout with top bar (view switcher, date nav), left sidebar (placeholder sections), center area (placeholder), right sidebar (placeholder), and status bar. Both sidebars toggle when clicking ☰ and ☑ buttons.

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat: add UI shell layout with collapsible sidebars and top bar"
```

---

## Task 8: Month Calendar View

**Files:**
- Create: `src/lib/components/MonthView.svelte`
- Create: `src/lib/components/MiniCalendar.svelte`
- Modify: `src/App.svelte`, `src/lib/components/LeftSidebar.svelte`

- [ ] **Step 1: Create MonthView component**

Create `src/lib/components/MonthView.svelte`:
```svelte
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { CalendarEvent, Calendar } from "$lib/types";

  let currentDate = $state(new Date());
  let calendars = $state<Calendar[]>([]);
  let events = $state<CalendarEvent[]>([]);

  const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

  let year = $derived(currentDate.getFullYear());
  let month = $derived(currentDate.getMonth());

  let gridDays = $derived.by(() => {
    const firstDay = new Date(year, month, 1);
    const lastDay = new Date(year, month + 1, 0);
    const startDow = (firstDay.getDay() + 6) % 7; // Monday = 0

    const days: Array<{ date: Date; isCurrentMonth: boolean; isToday: boolean }> = [];
    const today = new Date();

    for (let i = startDow - 1; i >= 0; i--) {
      const d = new Date(year, month, -i);
      days.push({ date: d, isCurrentMonth: false, isToday: sameDay(d, today) });
    }

    for (let d = 1; d <= lastDay.getDate(); d++) {
      const date = new Date(year, month, d);
      days.push({ date, isCurrentMonth: true, isToday: sameDay(date, today) });
    }

    while (days.length < 42) {
      const d = new Date(year, month + 1, days.length - startDow - lastDay.getDate() + 1);
      days.push({ date: d, isCurrentMonth: false, isToday: sameDay(d, today) });
    }

    return days;
  });

  function sameDay(a: Date, b: Date): boolean {
    return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
  }

  function dateKey(d: Date): string {
    return d.toISOString().slice(0, 10);
  }

  let eventsByDate = $derived.by(() => {
    const map = new Map<string, CalendarEvent[]>();
    for (const evt of events) {
      const key = evt.dtstart.slice(0, 10);
      if (!map.has(key)) map.set(key, []);
      map.get(key)!.push(evt);
    }
    return map;
  });

  let calendarColors = $derived.by(() => {
    const map = new Map<string, string>();
    for (const cal of calendars) {
      map.set(cal.id, cal.color);
    }
    return map;
  });

  async function loadData() {
    try {
      calendars = await invoke<Calendar[]>("list_calendars");
      const start = new Date(year, month, 1).toISOString().slice(0, 10);
      const end = new Date(year, month + 1, 1).toISOString().slice(0, 10);

      let allEvents: CalendarEvent[] = [];
      for (const cal of calendars) {
        const calEvents = await invoke<CalendarEvent[]>("list_events", {
          calendarId: cal.id,
          start,
          end,
        });
        allEvents = allEvents.concat(calEvents);
      }
      events = allEvents;
    } catch (e) {
      console.error("Failed to load calendar data:", e);
    }
  }

  $effect(() => {
    year;
    month;
    loadData();
  });
</script>

<div class="month-grid">
  <div class="day-headers">
    {#each DAYS as day}
      <div class="day-header">{day}</div>
    {/each}
  </div>
  <div class="day-cells">
    {#each gridDays as { date, isCurrentMonth, isToday }}
      <div
        class="day-cell"
        class:other-month={!isCurrentMonth}
        class:today={isToday}
      >
        <span class="day-number" class:today-badge={isToday}>{date.getDate()}</span>
        <div class="day-events">
          {#each eventsByDate.get(dateKey(date)) ?? [] as evt}
            <div
              class="event-chip"
              style="background: {calendarColors.get(evt.calendar_id) ?? 'var(--accent)'};"
              title={evt.summary}
            >
              {#if !evt.all_day}
                <span class="event-time">{evt.dtstart.slice(11, 16)}</span>
              {/if}
              {evt.summary}
            </div>
          {/each}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .month-grid {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .day-headers {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    border-bottom: 1px solid var(--border);
  }

  .day-header {
    padding: 6px;
    text-align: center;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .day-cells {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    grid-template-rows: repeat(6, 1fr);
    flex: 1;
  }

  .day-cell {
    border: 1px solid var(--border);
    padding: 4px;
    overflow: hidden;
    min-height: 0;
  }

  .day-cell.other-month {
    opacity: 0.35;
  }

  .day-cell.today {
    background: rgba(233, 69, 96, 0.06);
  }

  .day-number {
    font-size: 12px;
    display: inline-block;
    margin-bottom: 2px;
  }

  .today-badge {
    background: var(--accent);
    color: white;
    border-radius: 50%;
    width: 22px;
    height: 22px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-weight: 600;
  }

  .day-events {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .event-chip {
    font-size: 10px;
    padding: 1px 4px;
    border-radius: 2px;
    color: white;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .event-time {
    opacity: 0.8;
    margin-right: 2px;
  }
</style>
```

- [ ] **Step 2: Create MiniCalendar component**

Create `src/lib/components/MiniCalendar.svelte`:
```svelte
<script lang="ts">
  const DAYS = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

  let currentDate = $state(new Date());
  let year = $derived(currentDate.getFullYear());
  let month = $derived(currentDate.getMonth());

  let monthLabel = $derived(
    currentDate.toLocaleDateString("en-US", { month: "short", year: "numeric" }),
  );

  let gridDays = $derived.by(() => {
    const firstDay = new Date(year, month, 1);
    const lastDay = new Date(year, month + 1, 0);
    const startDow = (firstDay.getDay() + 6) % 7;
    const today = new Date();

    const days: Array<{ num: number; isCurrentMonth: boolean; isToday: boolean }> = [];

    for (let i = startDow - 1; i >= 0; i--) {
      const d = new Date(year, month, -i);
      days.push({ num: d.getDate(), isCurrentMonth: false, isToday: false });
    }

    for (let d = 1; d <= lastDay.getDate(); d++) {
      const date = new Date(year, month, d);
      const isToday =
        date.getFullYear() === today.getFullYear() &&
        date.getMonth() === today.getMonth() &&
        date.getDate() === today.getDate();
      days.push({ num: d, isCurrentMonth: true, isToday });
    }

    while (days.length % 7 !== 0) {
      days.push({ num: days.length - startDow - lastDay.getDate() + 1, isCurrentMonth: false, isToday: false });
    }

    return days;
  });

  function prev() {
    currentDate = new Date(year, month - 1, 1);
  }
  function next() {
    currentDate = new Date(year, month + 1, 1);
  }
</script>

<div class="mini-cal">
  <div class="mini-header">
    <button class="mini-btn" onclick={prev}>‹</button>
    <span>{monthLabel}</span>
    <button class="mini-btn" onclick={next}>›</button>
  </div>
  <div class="mini-grid">
    {#each DAYS as day}
      <span class="mini-day-header">{day}</span>
    {/each}
    {#each gridDays as { num, isCurrentMonth, isToday }}
      <span
        class="mini-day"
        class:other={!isCurrentMonth}
        class:today={isToday}
      >{num}</span>
    {/each}
  </div>
</div>

<style>
  .mini-cal {
    margin-bottom: 8px;
  }

  .mini-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 6px;
    font-size: 12px;
    font-weight: 600;
  }

  .mini-btn {
    background: none;
    border: none;
    color: var(--text-primary);
    cursor: pointer;
    padding: 2px 6px;
    font-size: 14px;
  }

  .mini-grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 1px;
    text-align: center;
    font-size: 10px;
  }

  .mini-day-header {
    color: var(--text-muted);
    padding: 2px 0;
  }

  .mini-day {
    padding: 2px 0;
    cursor: pointer;
    border-radius: 50%;
  }

  .mini-day:hover {
    background: var(--bg-tertiary);
  }

  .mini-day.other {
    opacity: 0.3;
  }

  .mini-day.today {
    background: var(--accent);
    color: white;
    font-weight: 600;
  }
</style>
```

- [ ] **Step 3: Wire MonthView into App and MiniCalendar into LeftSidebar**

Update `src/App.svelte`:
```svelte
<script lang="ts">
  import Layout from "./lib/components/Layout.svelte";
  import MonthView from "./lib/components/MonthView.svelte";
</script>

<Layout>
  <MonthView />
</Layout>
```

Update the mini calendar placeholder in `src/lib/components/LeftSidebar.svelte` — replace the first `sidebar-section` div:
```svelte
<script lang="ts">
  import MiniCalendar from "./MiniCalendar.svelte";
</script>

<aside class="left-sidebar">
  <div class="sidebar-section">
    <MiniCalendar />
  </div>
  <div class="sidebar-section">
    <div class="section-label">CALENDARS</div>
    <p class="placeholder">Coming next step</p>
  </div>
  <div class="sidebar-section">
    <div class="section-label">ACCOUNTS</div>
    <p class="placeholder">No accounts configured</p>
  </div>
</aside>
```

Keep the existing `<style>` block unchanged.

- [ ] **Step 4: Verify the month view renders**

```bash
npm run tauri dev
```

Expected: App shows a month calendar grid with day headers (Mon–Sun), numbered cells, today highlighted with a red badge, and a working mini calendar in the left sidebar with month navigation.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: add month calendar view and mini calendar sidebar"
```

---

## Task 9: Calendar List & Task Panel

**Files:**
- Create: `src/lib/components/CalendarList.svelte`
- Create: `src/lib/components/TaskPanel.svelte`
- Modify: `src/lib/components/LeftSidebar.svelte`, `src/lib/components/RightSidebar.svelte`

- [ ] **Step 1: Create CalendarList component**

Create `src/lib/components/CalendarList.svelte`:
```svelte
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Calendar } from "$lib/types";

  let calendars = $state<Calendar[]>([]);
  let adding = $state(false);
  let newName = $state("");

  async function loadCalendars() {
    try {
      calendars = await invoke<Calendar[]>("list_calendars");
    } catch (e) {
      console.error("Failed to load calendars:", e);
    }
  }

  async function addCalendar() {
    if (!newName.trim()) return;
    try {
      await invoke("create_calendar", {
        input: { name: newName.trim(), color: null },
      });
      newName = "";
      adding = false;
      await loadCalendars();
    } catch (e) {
      console.error("Failed to create calendar:", e);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") addCalendar();
    if (e.key === "Escape") { adding = false; newName = ""; }
  }

  $effect(() => {
    loadCalendars();
  });
</script>

<div class="calendar-list">
  {#each calendars as cal}
    <div class="calendar-item">
      <span class="color-dot" style="background: {cal.color};"></span>
      <span class="cal-name">{cal.name}</span>
    </div>
  {/each}

  {#if adding}
    <input
      class="add-input"
      bind:value={newName}
      onkeydown={handleKeydown}
      placeholder="Calendar name..."
    />
  {:else}
    <button class="add-btn" onclick={() => (adding = true)}>+ Add calendar</button>
  {/if}
</div>

<style>
  .calendar-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .calendar-item {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    padding: 2px 0;
  }

  .color-dot {
    width: 10px;
    height: 10px;
    border-radius: 2px;
    flex-shrink: 0;
  }

  .cal-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .add-btn {
    background: none;
    border: none;
    color: var(--accent);
    cursor: pointer;
    font-size: 11px;
    padding: 4px 0;
    text-align: left;
  }

  .add-input {
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-primary);
    font-size: 12px;
    padding: 4px 8px;
    outline: none;
  }

  .add-input:focus {
    border-color: var(--accent);
  }
</style>
```

- [ ] **Step 2: Create TaskPanel component**

Create `src/lib/components/TaskPanel.svelte`:
```svelte
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Task, Calendar } from "$lib/types";

  let tasks = $state<Task[]>([]);
  let adding = $state(false);
  let newSummary = $state("");

  async function loadTasks() {
    try {
      const calendars = await invoke<Calendar[]>("list_calendars");
      let allTasks: Task[] = [];
      for (const cal of calendars) {
        const calTasks = await invoke<Task[]>("list_tasks_by_calendar", {
          calendarId: cal.id,
        });
        allTasks = allTasks.concat(calTasks);
      }
      tasks = allTasks;
    } catch (e) {
      console.error("Failed to load tasks:", e);
    }
  }

  async function toggleTask(task: Task) {
    const newStatus = task.status === "completed" ? "needs-action" : "completed";
    try {
      await invoke("update_task", {
        id: task.id,
        input: { summary: null, description: null, priority: null, status: newStatus, due: null, tags: null },
      });
      await loadTasks();
    } catch (e) {
      console.error("Failed to update task:", e);
    }
  }

  async function addTask() {
    if (!newSummary.trim()) return;
    try {
      const calendars = await invoke<Calendar[]>("list_calendars");
      if (calendars.length === 0) {
        console.error("No calendar to add task to");
        return;
      }
      await invoke("create_task", {
        input: {
          calendar_id: calendars[0].id,
          summary: newSummary.trim(),
          description: null,
          priority: null,
          due: null,
          tags: null,
          parent_id: null,
        },
      });
      newSummary = "";
      adding = false;
      await loadTasks();
    } catch (e) {
      console.error("Failed to create task:", e);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") addTask();
    if (e.key === "Escape") { adding = false; newSummary = ""; }
  }

  function priorityLabel(p: number): string {
    if (p >= 1 && p <= 4) return "High";
    if (p === 5) return "Med";
    if (p >= 6 && p <= 9) return "Low";
    return "";
  }

  function priorityColor(p: number): string {
    if (p >= 1 && p <= 4) return "var(--danger)";
    if (p === 5) return "var(--warning)";
    if (p >= 6 && p <= 9) return "var(--success)";
    return "var(--text-muted)";
  }

  $effect(() => {
    loadTasks();
  });
</script>

<div class="task-panel">
  {#each tasks as task}
    <div class="task-item" class:completed={task.status === "completed"}>
      <input
        type="checkbox"
        checked={task.status === "completed"}
        onchange={() => toggleTask(task)}
      />
      <div class="task-content">
        <span class="task-summary">{task.summary}</span>
        <div class="task-meta">
          {#if task.due}
            <span>Due {task.due}</span>
          {/if}
          {#if task.priority > 0}
            <span style="color: {priorityColor(task.priority)};">{priorityLabel(task.priority)}</span>
          {/if}
        </div>
      </div>
    </div>
  {/each}

  {#if adding}
    <input
      class="add-input"
      bind:value={newSummary}
      onkeydown={handleKeydown}
      placeholder="Task summary..."
    />
  {:else}
    <button class="add-btn" onclick={() => (adding = true)}>+ Add task</button>
  {/if}
</div>

<style>
  .task-panel {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .task-item {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 6px;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  .task-item.completed {
    opacity: 0.5;
  }

  .task-item.completed .task-summary {
    text-decoration: line-through;
  }

  input[type="checkbox"] {
    margin-top: 3px;
    cursor: pointer;
  }

  .task-content {
    flex: 1;
    min-width: 0;
  }

  .task-summary {
    font-size: 13px;
    display: block;
  }

  .task-meta {
    font-size: 10px;
    color: var(--text-muted);
    display: flex;
    gap: 8px;
    margin-top: 2px;
  }

  .add-btn {
    background: none;
    border: none;
    color: var(--accent);
    cursor: pointer;
    font-size: 11px;
    padding: 4px 0;
    text-align: left;
  }

  .add-input {
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-primary);
    font-size: 12px;
    padding: 6px 8px;
    outline: none;
  }

  .add-input:focus {
    border-color: var(--accent);
  }
</style>
```

- [ ] **Step 3: Wire components into sidebars**

Update `src/lib/components/LeftSidebar.svelte`:
```svelte
<script lang="ts">
  import MiniCalendar from "./MiniCalendar.svelte";
  import CalendarList from "./CalendarList.svelte";
</script>

<aside class="left-sidebar">
  <div class="sidebar-section">
    <MiniCalendar />
  </div>
  <div class="sidebar-section">
    <div class="section-label">CALENDARS</div>
    <CalendarList />
  </div>
  <div class="sidebar-section">
    <div class="section-label">ACCOUNTS</div>
    <p class="placeholder">No accounts configured</p>
  </div>
</aside>
```

Keep the existing `<style>` block.

Update `src/lib/components/RightSidebar.svelte`:
```svelte
<script lang="ts">
  import TaskPanel from "./TaskPanel.svelte";
</script>

<aside class="right-sidebar">
  <div class="sidebar-section">
    <div class="section-label">TASKS</div>
    <TaskPanel />
  </div>
</aside>
```

Keep the existing `<style>` block.

- [ ] **Step 4: Verify everything works end-to-end**

```bash
npm run tauri dev
```

Expected:
1. Left sidebar shows MiniCalendar and CalendarList with "+ Add calendar" button
2. Clicking "+ Add calendar" shows an inline input; typing a name and pressing Enter creates a calendar that appears in the list
3. Right sidebar shows TaskPanel with "+ Add task"
4. Creating a task (after creating a calendar) shows it in the task panel with a checkbox
5. Checking a task marks it as completed (dimmed, strikethrough)
6. Month view is fully rendered with today highlighted

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: add CalendarList and TaskPanel sidebar components with CRUD"
```

---

## Task 10: Update Documentation

**Files:**
- Modify: `CLAUDE.md`

- [ ] **Step 1: Update CLAUDE.md with new project structure and commands**

Replace the contents of `CLAUDE.md`:

```markdown
# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rusted Calendar — a graphical desktop calendar and task management application. Tauri v2 backend (Rust) with Svelte 5 frontend (TypeScript). Offline-first with event-sourced SQLite storage, designed for future CalDAV sync and CRDT migration.

## Build & Run Commands

- **Dev mode:** `npm run tauri dev`
- **Production build:** `npm run tauri build`
- **Rust tests:** `cd src-tauri && cargo test`
- **Rust single test:** `cd src-tauri && cargo test <test_name>`
- **Rust check:** `cd src-tauri && cargo check`
- **Rust lint:** `cd src-tauri && cargo clippy`
- **Rust format:** `cd src-tauri && cargo fmt`
- **Frontend dev server only:** `npm run dev`
- **Frontend build only:** `npm run build`

## Architecture

**Backend (src-tauri/src/):**
- `db/` — SQLite database layer. `init.rs` for schema, `event_store.rs` for the append-only event log, `calendars.rs`/`events.rs`/`tasks.rs` for entity CRUD. All mutations go through the event store first, then project to materialized tables.
- `models/` — Data structures (Calendar, CalendarEvent, Task) with serde Serialize/Deserialize. Input types (Create*/Update*) live alongside their model.
- `commands/` — Tauri IPC command handlers. Thin wrappers that acquire the DB lock from AppState and call into `db/` functions.
- `lib.rs` — App entry point: initializes database, registers Tauri commands.

**Frontend (src/):**
- `lib/types.ts` — TypeScript interfaces mirroring Rust models.
- `lib/components/` — Svelte 5 components. Layout.svelte is the shell (three-column with collapsible sidebars). MonthView for calendar grid, MiniCalendar for sidebar navigation, CalendarList and TaskPanel for CRUD.
- `app.css` — Global CSS with CSS custom properties for theming.

**IPC pattern:** Frontend calls `invoke('command_name', { args })` from `@tauri-apps/api/core`. Backend commands acquire `State<AppState>` (Mutex-wrapped SQLite connection), call db functions, return `Result<T, String>`.

**Event-sourced storage:** Every mutation appends to `event_log` table before updating materialized tables. This log is the foundation for future sync/CRDT.
```

- [ ] **Step 2: Run all tests and verify**

```bash
cd src-tauri && cargo test
```

Expected: all 20 tests pass.

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "docs: update CLAUDE.md for Tauri + Svelte project structure"
```
