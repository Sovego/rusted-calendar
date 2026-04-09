use rusqlite::{Connection, Result};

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
    conn: &Connection,
    entity_type: &str,
    entity_id: &str,
    operation: &str,
    payload: &str,
    origin: &str,
) -> Result<i64> {
    todo!()
}

pub fn get_unsynced(conn: &Connection) -> Result<Vec<EventLogEntry>> {
    todo!()
}

pub fn mark_synced(conn: &Connection, sequence_id: i64) -> Result<()> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init::initialize_db;
    use rusqlite::Connection;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().expect("failed to open in-memory DB");
        initialize_db(&conn).expect("initialize_db failed");
        conn
    }

    #[test]
    fn append_creates_entry_and_returns_id() {
        let conn = setup();
        let id1 = append(&conn, "event", "uuid-1", "create", "{}", "local")
            .expect("first append failed");
        let id2 = append(&conn, "event", "uuid-2", "update", "{}", "local")
            .expect("second append failed");
        assert!(id2 > id1, "second id should be greater than first id");
    }

    #[test]
    fn get_unsynced_returns_only_unsynced_entries() {
        let conn = setup();
        append(&conn, "event", "uuid-1", "create", "{}", "local").unwrap();
        append(&conn, "event", "uuid-2", "create", "{}", "local").unwrap();

        let unsynced = get_unsynced(&conn).expect("get_unsynced failed");
        assert_eq!(unsynced.len(), 2, "should return 2 unsynced entries");
    }

    #[test]
    fn mark_synced_excludes_from_unsynced() {
        let conn = setup();
        let id1 = append(&conn, "event", "uuid-1", "create", "{}", "local").unwrap();
        append(&conn, "event", "uuid-2", "create", "{}", "local").unwrap();

        mark_synced(&conn, id1).expect("mark_synced failed");

        let unsynced = get_unsynced(&conn).expect("get_unsynced failed");
        assert_eq!(
            unsynced.len(),
            1,
            "should return only 1 unsynced entry after marking one synced"
        );
        assert_eq!(
            unsynced[0].entity_id, "uuid-2",
            "remaining unsynced should be uuid-2"
        );
    }
}
