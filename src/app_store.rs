use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;

use crate::models::Project;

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
