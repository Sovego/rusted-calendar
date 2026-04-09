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
