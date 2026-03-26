use chrono::Local;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Project {
    pub id: String,
    pub dir_path: String,
    pub name: String,
    pub icon: Option<String>,
    pub is_active: bool,
    pub created_at: i64,
    pub update_at: i64,
}

impl Project {
    pub fn new(dir_path: String, name: String) -> Self {
        let local_now_time = Local::now().timestamp_millis();
        Self {
            id: uuid::Uuid::now_v7().to_string(),
            dir_path: dir_path,
            name: name,
            icon: None,
            is_active: true,
            created_at: local_now_time,
            update_at: local_now_time,
        }
    }
}
