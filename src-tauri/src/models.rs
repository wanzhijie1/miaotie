use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub color: String,
    pub position_x: f64,
    pub position_y: f64,
    pub width: f64,
    pub height: f64,
    pub is_pinned: bool,
    pub is_minimized: bool,
    pub created_at: String,
    pub updated_at: String,
    pub sync_status: String,
    pub deleted: bool,
}

impl Note {
    pub fn new(id: String) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id,
            title: String::new(),
            content: String::new(),
            color: "yellow".to_string(),
            position_x: 100.0,
            position_y: 100.0,
            width: 280.0,
            height: 320.0,
            is_pinned: false,
            is_minimized: false,
            created_at: now.clone(),
            updated_at: now,
            sync_status: "pending".to_string(),
            deleted: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub token: String,
    pub last_sync_at: Option<String>,
}
