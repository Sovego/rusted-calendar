use rusqlite::Connection;
use serde_json::json;
use uuid::Uuid;

use crate::db::event_store;
use crate::models::event::{CalendarEvent, CreateEventInput, UpdateEventInput};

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
        all_day: row.get::<_, i64>(9)? != 0,
        rrule: row.get(10)?,
        recurrence_id: row.get(11)?,
        reminders: row.get(12)?,
        raw_ical: row.get(13)?,
    })
}

pub fn create(conn: &Connection, input: CreateEventInput) -> Result<CalendarEvent, String> {
    let id = Uuid::new_v4().to_string();
    let description = input.description.unwrap_or_default();
    let location = input.location.unwrap_or_default();
    let all_day = input.all_day.unwrap_or(false);

    let payload = json!({
        "id": id,
        "calendar_id": input.calendar_id,
        "summary": input.summary,
        "description": description,
        "location": location,
        "dtstart": input.dtstart,
        "dtend": input.dtend,
        "all_day": all_day,
    })
    .to_string();

    event_store::append(conn, "event", &id, "create", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO events (id, calendar_id, uid, etag, summary, description, location,
                             dtstart, dtend, all_day, rrule, recurrence_id, reminders, raw_ical)
         VALUES (?1, ?2, NULL, NULL, ?3, ?4, ?5, ?6, ?7, ?8, NULL, NULL, '[]', NULL)",
        rusqlite::params![
            id,
            input.calendar_id,
            input.summary,
            description,
            location,
            input.dtstart,
            input.dtend,
            all_day as i64,
        ],
    )
    .map_err(|e| e.to_string())?;

    get(conn, &id)
}

pub fn list_by_range(
    conn: &Connection,
    calendar_id: &str,
    start: &str,
    end: &str,
) -> Result<Vec<CalendarEvent>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, calendar_id, uid, etag, summary, description, location,
                    dtstart, dtend, all_day, rrule, recurrence_id, reminders, raw_ical
             FROM events
             WHERE calendar_id = ?1 AND dtstart >= ?2 AND dtstart < ?3
             ORDER BY dtstart",
        )
        .map_err(|e| e.to_string())?;

    let events = stmt
        .query_map(rusqlite::params![calendar_id, start, end], |row| {
            row_to_event(row)
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(events)
}

pub fn get(conn: &Connection, id: &str) -> Result<CalendarEvent, String> {
    conn.query_row(
        "SELECT id, calendar_id, uid, etag, summary, description, location,
                dtstart, dtend, all_day, rrule, recurrence_id, reminders, raw_ical
         FROM events
         WHERE id = ?1",
        rusqlite::params![id],
        |row| row_to_event(row),
    )
    .map_err(|e| e.to_string())
}

pub fn update(
    conn: &Connection,
    id: &str,
    input: UpdateEventInput,
) -> Result<CalendarEvent, String> {
    let existing = get(conn, id)?;

    let new_summary = input.summary.unwrap_or(existing.summary);
    let new_description = input.description.unwrap_or(existing.description);
    let new_location = input.location.unwrap_or(existing.location);
    let new_dtstart = input.dtstart.unwrap_or(existing.dtstart);
    let new_dtend = input.dtend.unwrap_or(existing.dtend);
    let new_all_day = input.all_day.unwrap_or(existing.all_day);

    let payload = json!({
        "id": id,
        "summary": new_summary,
        "description": new_description,
        "location": new_location,
        "dtstart": new_dtstart,
        "dtend": new_dtend,
        "all_day": new_all_day,
    })
    .to_string();

    event_store::append(conn, "event", id, "update", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE events SET summary = ?1, description = ?2, location = ?3,
                          dtstart = ?4, dtend = ?5, all_day = ?6
         WHERE id = ?7",
        rusqlite::params![
            new_summary,
            new_description,
            new_location,
            new_dtstart,
            new_dtend,
            new_all_day as i64,
            id,
        ],
    )
    .map_err(|e| e.to_string())?;

    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    let payload = json!({ "id": id }).to_string();

    event_store::append(conn, "event", id, "delete", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute("DELETE FROM events WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::calendars;
    use crate::db::init::initialize_db;
    use crate::models::calendar::CreateCalendarInput;
    use rusqlite::Connection;

    fn setup() -> (Connection, String) {
        let conn = Connection::open_in_memory().expect("failed to open in-memory DB");
        initialize_db(&conn).expect("initialize_db failed");
        let cal = calendars::create(
            &conn,
            CreateCalendarInput {
                name: "Test Calendar".to_string(),
                color: None,
            },
        )
        .expect("create calendar failed");
        (conn, cal.id)
    }

    #[test]
    fn create_and_get_event() {
        let (conn, cal_id) = setup();
        let input = CreateEventInput {
            calendar_id: cal_id.clone(),
            summary: "Team Meeting".to_string(),
            description: Some("Weekly sync".to_string()),
            location: Some("Room 1".to_string()),
            dtstart: "2026-04-09T10:00:00Z".to_string(),
            dtend: "2026-04-09T11:00:00Z".to_string(),
            all_day: Some(false),
        };

        let ev = create(&conn, input).expect("create event failed");
        assert_eq!(ev.summary, "Team Meeting");
        assert_eq!(ev.description, "Weekly sync");
        assert_eq!(ev.location, "Room 1");
        assert!(!ev.all_day);
        assert_eq!(ev.calendar_id, cal_id);

        let fetched = get(&conn, &ev.id).expect("get event failed");
        assert_eq!(fetched.id, ev.id);
        assert_eq!(fetched.summary, "Team Meeting");
    }

    #[test]
    fn list_by_date_range() {
        let (conn, cal_id) = setup();

        create(
            &conn,
            CreateEventInput {
                calendar_id: cal_id.clone(),
                summary: "Event A".to_string(),
                description: None,
                location: None,
                dtstart: "2026-04-09T08:00:00Z".to_string(),
                dtend: "2026-04-09T09:00:00Z".to_string(),
                all_day: None,
            },
        )
        .expect("create A failed");

        create(
            &conn,
            CreateEventInput {
                calendar_id: cal_id.clone(),
                summary: "Event B".to_string(),
                description: None,
                location: None,
                dtstart: "2026-04-10T08:00:00Z".to_string(),
                dtend: "2026-04-10T09:00:00Z".to_string(),
                all_day: None,
            },
        )
        .expect("create B failed");

        create(
            &conn,
            CreateEventInput {
                calendar_id: cal_id.clone(),
                summary: "Event C".to_string(),
                description: None,
                location: None,
                dtstart: "2026-04-11T08:00:00Z".to_string(),
                dtend: "2026-04-11T09:00:00Z".to_string(),
                all_day: None,
            },
        )
        .expect("create C failed");

        let results = list_by_range(
            &conn,
            &cal_id,
            "2026-04-09T00:00:00Z",
            "2026-04-11T00:00:00Z",
        )
        .expect("list_by_range failed");

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].summary, "Event A");
        assert_eq!(results[1].summary, "Event B");
    }

    #[test]
    fn update_event() {
        let (conn, cal_id) = setup();
        let ev = create(
            &conn,
            CreateEventInput {
                calendar_id: cal_id,
                summary: "Original".to_string(),
                description: None,
                location: None,
                dtstart: "2026-04-09T10:00:00Z".to_string(),
                dtend: "2026-04-09T11:00:00Z".to_string(),
                all_day: None,
            },
        )
        .expect("create failed");

        let updated = update(
            &conn,
            &ev.id,
            UpdateEventInput {
                summary: Some("Updated".to_string()),
                description: Some("New desc".to_string()),
                location: None,
                dtstart: None,
                dtend: None,
                all_day: None,
            },
        )
        .expect("update failed");

        assert_eq!(updated.summary, "Updated");
        assert_eq!(updated.description, "New desc");
        assert_eq!(updated.dtstart, "2026-04-09T10:00:00Z");
    }

    #[test]
    fn delete_event() {
        let (conn, cal_id) = setup();
        let ev = create(
            &conn,
            CreateEventInput {
                calendar_id: cal_id,
                summary: "To Delete".to_string(),
                description: None,
                location: None,
                dtstart: "2026-04-09T10:00:00Z".to_string(),
                dtend: "2026-04-09T11:00:00Z".to_string(),
                all_day: None,
            },
        )
        .expect("create failed");

        delete(&conn, &ev.id).expect("delete failed");

        let result = get(&conn, &ev.id);
        assert!(result.is_err(), "event should not exist after delete");
    }
}
