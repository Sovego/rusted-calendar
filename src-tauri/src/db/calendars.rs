use rusqlite::Connection;
use serde_json::json;
use uuid::Uuid;

use crate::db::event_store;
use crate::models::calendar::{Calendar, CreateCalendarInput, UpdateCalendarInput};

fn row_to_calendar(row: &rusqlite::Row) -> Result<Calendar, rusqlite::Error> {
    Ok(Calendar {
        id: row.get(0)?,
        account_id: row.get(1)?,
        name: row.get(2)?,
        color: row.get(3)?,
        ctag: row.get(4)?,
        is_local_only: row.get::<_, i64>(5)? != 0,
    })
}

pub fn create(conn: &Connection, input: CreateCalendarInput) -> Result<Calendar, String> {
    let id = Uuid::new_v4().to_string();
    let color = input.color.unwrap_or_else(|| "#4a9966".to_string());

    let payload = json!({
        "id": id,
        "name": input.name,
        "color": color,
        "is_local_only": true
    })
    .to_string();

    event_store::append(conn, "calendar", &id, "create", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO calendars (id, account_id, name, color, ctag, is_local_only)
         VALUES (?1, NULL, ?2, ?3, NULL, 1)",
        rusqlite::params![id, input.name, color],
    )
    .map_err(|e| e.to_string())?;

    get(conn, &id)
}

pub fn list(conn: &Connection) -> Result<Vec<Calendar>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, account_id, name, color, ctag, is_local_only
             FROM calendars
             ORDER BY name",
        )
        .map_err(|e| e.to_string())?;

    let calendars = stmt
        .query_map([], |row| row_to_calendar(row))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(calendars)
}

pub fn get(conn: &Connection, id: &str) -> Result<Calendar, String> {
    conn.query_row(
        "SELECT id, account_id, name, color, ctag, is_local_only
         FROM calendars
         WHERE id = ?1",
        rusqlite::params![id],
        |row| row_to_calendar(row),
    )
    .map_err(|e| e.to_string())
}

pub fn update(
    conn: &Connection,
    id: &str,
    input: UpdateCalendarInput,
) -> Result<Calendar, String> {
    let existing = get(conn, id)?;

    let new_name = input.name.unwrap_or(existing.name);
    let new_color = input.color.unwrap_or(existing.color);

    let payload = json!({
        "id": id,
        "name": new_name,
        "color": new_color,
    })
    .to_string();

    event_store::append(conn, "calendar", id, "update", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE calendars SET name = ?1, color = ?2 WHERE id = ?3",
        rusqlite::params![new_name, new_color, id],
    )
    .map_err(|e| e.to_string())?;

    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    let payload = json!({ "id": id }).to_string();

    event_store::append(conn, "calendar", id, "delete", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute("DELETE FROM calendars WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init::initialize_db;
    use crate::db::event_store;
    use rusqlite::Connection;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().expect("failed to open in-memory DB");
        initialize_db(&conn).expect("initialize_db failed");
        conn
    }

    #[test]
    fn create_and_get_calendar() {
        let conn = setup();
        let input = CreateCalendarInput {
            name: "Work".to_string(),
            color: Some("#ff0000".to_string()),
        };
        let cal = create(&conn, input).expect("create failed");
        assert_eq!(cal.name, "Work");
        assert_eq!(cal.color, "#ff0000");
        assert!(cal.is_local_only);

        let fetched = get(&conn, &cal.id).expect("get failed");
        assert_eq!(fetched.id, cal.id);
        assert_eq!(fetched.name, "Work");
    }

    #[test]
    fn create_uses_default_color() {
        let conn = setup();
        let input = CreateCalendarInput {
            name: "Personal".to_string(),
            color: None,
        };
        let cal = create(&conn, input).expect("create failed");
        assert_eq!(cal.color, "#4a9966");
    }

    #[test]
    fn list_calendars() {
        let conn = setup();
        create(
            &conn,
            CreateCalendarInput {
                name: "Beta".to_string(),
                color: None,
            },
        )
        .expect("create Beta failed");
        create(
            &conn,
            CreateCalendarInput {
                name: "Alpha".to_string(),
                color: None,
            },
        )
        .expect("create Alpha failed");

        let cals = list(&conn).expect("list failed");
        assert_eq!(cals.len(), 2);
        assert_eq!(cals[0].name, "Alpha");
        assert_eq!(cals[1].name, "Beta");
    }

    #[test]
    fn update_calendar() {
        let conn = setup();
        let cal = create(
            &conn,
            CreateCalendarInput {
                name: "Old Name".to_string(),
                color: None,
            },
        )
        .expect("create failed");

        let updated = update(
            &conn,
            &cal.id,
            UpdateCalendarInput {
                name: Some("New Name".to_string()),
                color: Some("#123456".to_string()),
            },
        )
        .expect("update failed");

        assert_eq!(updated.name, "New Name");
        assert_eq!(updated.color, "#123456");
    }

    #[test]
    fn delete_calendar() {
        let conn = setup();
        let cal = create(
            &conn,
            CreateCalendarInput {
                name: "To Delete".to_string(),
                color: None,
            },
        )
        .expect("create failed");

        delete(&conn, &cal.id).expect("delete failed");

        let result = get(&conn, &cal.id);
        assert!(result.is_err(), "calendar should not exist after delete");
    }

    #[test]
    fn create_appends_to_event_log() {
        let conn = setup();
        let input = CreateCalendarInput {
            name: "Log Test".to_string(),
            color: None,
        };
        let cal = create(&conn, input).expect("create failed");

        let unsynced = event_store::get_unsynced(&conn).expect("get_unsynced failed");
        assert!(
            unsynced.iter().any(|e| e.entity_id == cal.id && e.operation == "create"),
            "event log should contain a create entry for the calendar"
        );
    }
}
