use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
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

pub trait AppStore {
    fn projects_dao(&self) -> Arc<dyn ProjectsDao>;
}

// TODO: ProjectRepository
// Idea After update project store we should notify other system components about changes.
// In GPUI simple mechanizm send event from Entity
// Main idea on now create ProjectStore (bad name, check hexagonal architecture manifest) AppState
// and it will single bridge to iteract with data. Any way check hexagonal architecture specification.

#[async_trait]
pub trait ProjectsDao: Sync + Send {
    async fn add_project(&self, project: Project) -> Result<()>;

    async fn get_projects(&self) -> Vec<Project>;

    async fn get_project(&self, id: String) -> Option<Project>;

    async fn update_project(&self, project: Project) -> Result<()>;

    async fn remove_project(&self, id: &String) -> Result<()>;

    async fn search_project(&self, query: String) -> Vec<Project>;
}
