use chrono::Utc;
use rusqlite::Connection;
use serde_json::json;
use uuid::Uuid;

use crate::db::event_store;
use crate::models::task::{CreateTaskInput, Task, UpdateTaskInput};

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

pub fn create(conn: &Connection, input: CreateTaskInput) -> Result<Task, String> {
    let id = Uuid::new_v4().to_string();
    let description = input.description.unwrap_or_default();
    let priority = input.priority.unwrap_or(0);
    let tags_json = serde_json::to_string(&input.tags.unwrap_or_default())
        .map_err(|e| e.to_string())?;

    let payload = json!({
        "id": id,
        "calendar_id": input.calendar_id,
        "summary": input.summary,
        "description": description,
        "priority": priority,
        "status": "needs-action",
        "due": input.due,
        "tags": tags_json,
        "parent_id": input.parent_id,
    })
    .to_string();

    event_store::append(conn, "task", &id, "create", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO tasks (id, calendar_id, uid, etag, summary, description, priority,
                            status, due, completed_at, tags, parent_id, rrule, raw_ical)
         VALUES (?1, ?2, NULL, NULL, ?3, ?4, ?5, 'needs-action', ?6, NULL, ?7, ?8, NULL, NULL)",
        rusqlite::params![
            id,
            input.calendar_id,
            input.summary,
            description,
            priority,
            input.due,
            tags_json,
            input.parent_id,
        ],
    )
    .map_err(|e| e.to_string())?;

    get(conn, &id)
}

pub fn list_by_calendar(conn: &Connection, calendar_id: &str) -> Result<Vec<Task>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, calendar_id, uid, etag, summary, description, priority,
                    status, due, completed_at, tags, parent_id, rrule, raw_ical
             FROM tasks
             WHERE calendar_id = ?1
             ORDER BY priority DESC, due ASC NULLS LAST",
        )
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map(rusqlite::params![calendar_id], |row| row_to_task(row))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(tasks)
}

pub fn list_by_status(conn: &Connection, status: &str) -> Result<Vec<Task>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, calendar_id, uid, etag, summary, description, priority,
                    status, due, completed_at, tags, parent_id, rrule, raw_ical
             FROM tasks
             WHERE status = ?1
             ORDER BY priority DESC, due ASC NULLS LAST",
        )
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map(rusqlite::params![status], |row| row_to_task(row))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(tasks)
}

pub fn get(conn: &Connection, id: &str) -> Result<Task, String> {
    conn.query_row(
        "SELECT id, calendar_id, uid, etag, summary, description, priority,
                status, due, completed_at, tags, parent_id, rrule, raw_ical
         FROM tasks
         WHERE id = ?1",
        rusqlite::params![id],
        |row| row_to_task(row),
    )
    .map_err(|e| e.to_string())
}

pub fn update(conn: &Connection, id: &str, input: UpdateTaskInput) -> Result<Task, String> {
    let existing = get(conn, id)?;

    let new_summary = input.summary.unwrap_or(existing.summary);
    let new_description = input.description.unwrap_or(existing.description);
    let new_priority = input.priority.unwrap_or(existing.priority);
    let new_status = input.status.unwrap_or(existing.status.clone());
    let new_due = input.due.or(existing.due);
    let new_tags_json = match input.tags {
        Some(tags) => serde_json::to_string(&tags).map_err(|e| e.to_string())?,
        None => existing.tags,
    };

    // Handle completed_at transitions
    let new_completed_at = if new_status == "completed" && existing.status != "completed" {
        Some(Utc::now().to_rfc3339())
    } else if new_status != "completed" {
        None
    } else {
        existing.completed_at
    };

    let payload = json!({
        "id": id,
        "summary": new_summary,
        "description": new_description,
        "priority": new_priority,
        "status": new_status,
        "due": new_due,
        "tags": new_tags_json,
        "completed_at": new_completed_at,
    })
    .to_string();

    event_store::append(conn, "task", id, "update", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE tasks SET summary = ?1, description = ?2, priority = ?3,
                         status = ?4, due = ?5, tags = ?6, completed_at = ?7
         WHERE id = ?8",
        rusqlite::params![
            new_summary,
            new_description,
            new_priority,
            new_status,
            new_due,
            new_tags_json,
            new_completed_at,
            id,
        ],
    )
    .map_err(|e| e.to_string())?;

    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), String> {
    let payload = json!({ "id": id }).to_string();

    event_store::append(conn, "task", id, "delete", &payload, "local")
        .map_err(|e| e.to_string())?;

    conn.execute("DELETE FROM tasks WHERE id = ?1", rusqlite::params![id])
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
    fn create_and_get_task() {
        let (conn, cal_id) = setup();
        let input = CreateTaskInput {
            calendar_id: cal_id.clone(),
            summary: "Buy groceries".to_string(),
            description: Some("Milk, eggs, bread".to_string()),
            priority: Some(2),
            due: Some("2026-04-10".to_string()),
            tags: Some(vec!["personal".to_string(), "shopping".to_string()]),
            parent_id: None,
        };

        let task = create(&conn, input).expect("create task failed");
        assert_eq!(task.summary, "Buy groceries");
        assert_eq!(task.description, "Milk, eggs, bread");
        assert_eq!(task.priority, 2);
        assert_eq!(task.status, "needs-action");
        assert_eq!(task.calendar_id, cal_id);
        assert!(task.completed_at.is_none());

        let fetched = get(&conn, &task.id).expect("get task failed");
        assert_eq!(fetched.id, task.id);
        assert_eq!(fetched.summary, "Buy groceries");
    }

    #[test]
    fn list_by_calendar_and_status() {
        let (conn, cal_id) = setup();

        create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id.clone(),
                summary: "Task A".to_string(),
                description: None,
                priority: Some(1),
                due: None,
                tags: None,
                parent_id: None,
            },
        )
        .expect("create A failed");

        let task_b = create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id.clone(),
                summary: "Task B".to_string(),
                description: None,
                priority: Some(5),
                due: None,
                tags: None,
                parent_id: None,
            },
        )
        .expect("create B failed");

        update(
            &conn,
            &task_b.id,
            UpdateTaskInput {
                summary: None,
                description: None,
                priority: None,
                status: Some("completed".to_string()),
                due: None,
                tags: None,
            },
        )
        .expect("update B failed");

        let all_tasks = list_by_calendar(&conn, &cal_id).expect("list_by_calendar failed");
        assert_eq!(all_tasks.len(), 2);
        // Higher priority first
        assert_eq!(all_tasks[0].summary, "Task B");

        let needs_action = list_by_status(&conn, "needs-action").expect("list_by_status failed");
        assert_eq!(needs_action.len(), 1);
        assert_eq!(needs_action[0].summary, "Task A");

        let completed = list_by_status(&conn, "completed").expect("list_by_status failed");
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].summary, "Task B");
    }

    #[test]
    fn create_subtask() {
        let (conn, cal_id) = setup();

        let parent = create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id.clone(),
                summary: "Parent Task".to_string(),
                description: None,
                priority: None,
                due: None,
                tags: None,
                parent_id: None,
            },
        )
        .expect("create parent failed");

        let child = create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id.clone(),
                summary: "Child Task".to_string(),
                description: None,
                priority: None,
                due: None,
                tags: None,
                parent_id: Some(parent.id.clone()),
            },
        )
        .expect("create child failed");

        assert_eq!(child.parent_id, Some(parent.id));
    }

    #[test]
    fn update_task_marks_completed() {
        let (conn, cal_id) = setup();
        let task = create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id,
                summary: "Finish report".to_string(),
                description: None,
                priority: None,
                due: None,
                tags: None,
                parent_id: None,
            },
        )
        .expect("create failed");

        assert!(task.completed_at.is_none());

        let updated = update(
            &conn,
            &task.id,
            UpdateTaskInput {
                summary: None,
                description: None,
                priority: None,
                status: Some("completed".to_string()),
                due: None,
                tags: None,
            },
        )
        .expect("update failed");

        assert_eq!(updated.status, "completed");
        assert!(updated.completed_at.is_some(), "completed_at should be set");

        // Revert to needs-action should clear completed_at
        let reverted = update(
            &conn,
            &task.id,
            UpdateTaskInput {
                summary: None,
                description: None,
                priority: None,
                status: Some("needs-action".to_string()),
                due: None,
                tags: None,
            },
        )
        .expect("revert update failed");

        assert_eq!(reverted.status, "needs-action");
        assert!(reverted.completed_at.is_none(), "completed_at should be cleared");
    }

    #[test]
    fn delete_task() {
        let (conn, cal_id) = setup();
        let task = create(
            &conn,
            CreateTaskInput {
                calendar_id: cal_id,
                summary: "To Delete".to_string(),
                description: None,
                priority: None,
                due: None,
                tags: None,
                parent_id: None,
            },
        )
        .expect("create failed");

        delete(&conn, &task.id).expect("delete failed");

        let result = get(&conn, &task.id);
        assert!(result.is_err(), "task should not exist after delete");
    }
}
