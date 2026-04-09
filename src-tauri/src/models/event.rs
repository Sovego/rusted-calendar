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
