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
