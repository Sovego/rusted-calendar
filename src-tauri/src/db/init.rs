use rusqlite::{Connection, Result};

pub fn initialize_db(conn: &Connection) -> Result<()> {
    conn.execute_batch("PRAGMA journal_mode=WAL;")?;
    conn.execute_batch("PRAGMA foreign_keys=ON;")?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS event_log (
            sequence_id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp   TEXT    NOT NULL,
            entity_type TEXT    NOT NULL,
            entity_id   TEXT    NOT NULL,
            operation   TEXT    NOT NULL CHECK(operation IN ('create','update','delete')),
            payload     TEXT    NOT NULL,
            origin      TEXT    NOT NULL DEFAULT 'local',
            synced      INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS accounts (
            id             TEXT PRIMARY KEY,
            name           TEXT NOT NULL,
            server_url     TEXT NOT NULL,
            auth_encrypted TEXT,
            sync_token     TEXT,
            color          TEXT
        );

        CREATE TABLE IF NOT EXISTS calendars (
            id            TEXT PRIMARY KEY,
            account_id    TEXT,
            name          TEXT    NOT NULL,
            color         TEXT    NOT NULL DEFAULT '#4a9966',
            ctag          TEXT,
            is_local_only INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS events (
            id            TEXT PRIMARY KEY,
            calendar_id   TEXT NOT NULL,
            uid           TEXT,
            etag          TEXT,
            summary       TEXT NOT NULL,
            description   TEXT NOT NULL DEFAULT '',
            location      TEXT NOT NULL DEFAULT '',
            dtstart       TEXT NOT NULL,
            dtend         TEXT NOT NULL,
            all_day       INTEGER NOT NULL DEFAULT 0,
            rrule         TEXT,
            recurrence_id TEXT,
            reminders     TEXT NOT NULL DEFAULT '[]',
            raw_ical      TEXT,
            FOREIGN KEY (calendar_id) REFERENCES calendars(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id           TEXT PRIMARY KEY,
            calendar_id  TEXT NOT NULL,
            uid          TEXT,
            etag         TEXT,
            summary      TEXT    NOT NULL,
            description  TEXT    NOT NULL DEFAULT '',
            priority     INTEGER NOT NULL DEFAULT 0,
            status       TEXT    NOT NULL DEFAULT 'needs-action',
            due          TEXT,
            completed_at TEXT,
            tags         TEXT    NOT NULL DEFAULT '[]',
            parent_id    TEXT,
            rrule        TEXT,
            raw_ical     TEXT,
            FOREIGN KEY (calendar_id) REFERENCES calendars(id) ON DELETE CASCADE,
            FOREIGN KEY (parent_id)   REFERENCES tasks(id)     ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS reminders (
            id            TEXT PRIMARY KEY,
            entity_type   TEXT    NOT NULL,
            entity_id     TEXT    NOT NULL,
            trigger_at    TEXT    NOT NULL,
            snoozed_until TEXT,
            dismissed     INTEGER NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_event_log_entity
            ON event_log(entity_type, entity_id);
        CREATE INDEX IF NOT EXISTS idx_event_log_synced
            ON event_log(synced);
        CREATE INDEX IF NOT EXISTS idx_events_calendar_id
            ON events(calendar_id);
        CREATE INDEX IF NOT EXISTS idx_events_dtstart
            ON events(dtstart);
        CREATE INDEX IF NOT EXISTS idx_tasks_calendar_id
            ON tasks(calendar_id);
        CREATE INDEX IF NOT EXISTS idx_tasks_status
            ON tasks(status);
        CREATE INDEX IF NOT EXISTS idx_tasks_due
            ON tasks(due);
        CREATE INDEX IF NOT EXISTS idx_reminders_trigger_at
            ON reminders(trigger_at);
        ",
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn open_test_db() -> Connection {
        Connection::open_in_memory().expect("failed to open in-memory DB")
    }

    #[test]
    fn creates_all_tables() {
        let conn = open_test_db();
        initialize_db(&conn).expect("initialize_db failed");

        let tables: Vec<String> = {
            let mut stmt = conn
                .prepare(
                    "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name",
                )
                .unwrap();
            stmt.query_map([], |row| row.get(0))
                .unwrap()
                .map(|r| r.unwrap())
                .collect()
        };

        let expected = vec![
            "accounts",
            "calendars",
            "event_log",
            "events",
            "reminders",
            "tasks",
        ];
        for table in &expected {
            assert!(
                tables.contains(&table.to_string()),
                "Missing table: {}",
                table
            );
        }
    }

    #[test]
    fn initialize_is_idempotent() {
        let conn = open_test_db();
        initialize_db(&conn).expect("first initialize_db failed");
        initialize_db(&conn).expect("second initialize_db failed (not idempotent)");
    }
}
