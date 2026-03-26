use std::sync::Arc;

use gpui::{App, AppContext, Context, Entity, EventEmitter, Global, Task};

use crate::{app_state::AppState, app_store::ProjectsDao, models::Project};

// Repository have to next parts:
// 1. RepositoryState (hold states)
// 2. Repository trait (provide actons)
pub struct AppConfigRepositoryState {
    pub projects_dao: Arc<dyn ProjectsDao>,
}

pub trait AppConfigRepository {
    fn get_all_projects(&self, filter_query: &str, cx: &App) -> Task<Vec<Project>>;
    fn add_project(&self, dir_path: String, name: String, cx: &App) -> Task<()>;
    fn remove_project(&self, project_id: String, cx: &App) -> Task<()>;
    fn get_next_project_name(&self, cx: &App) -> Task<String>;
}

struct GlobalAppConfigRepository(Entity<AppConfigRepositoryState>);

impl Global for GlobalAppConfigRepository {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AppConfigEvent {
    AddProject,
    RemoveProject,
    UpdateProject,
}

impl EventEmitter<AppConfigEvent> for AppConfigRepositoryState {}

impl AppConfigRepositoryState {
    pub fn init(cx: &mut App) {
        let entity = cx.new(|cx| Self::new(cx));
        Self::set_global(entity, cx)
    }

    fn new(cx: &mut Context<Self>) -> Self {
        let app_state = AppState::state(cx);
        Self {
            projects_dao: app_state.store.projects_dao().clone(),
        }
    }

    pub fn entity(cx: &App) -> Entity<Self> {
        cx.global::<GlobalAppConfigRepository>().0.clone()
    }

    pub fn repository(cx: &App) -> impl AppConfigRepository {
        cx.global::<GlobalAppConfigRepository>().0.clone()
    }

    fn set_global(entity: Entity<Self>, cx: &mut App) {
        cx.set_global(GlobalAppConfigRepository(entity));
    }
}

impl AppConfigRepository for Entity<AppConfigRepositoryState> {
    fn get_all_projects(&self, filter_query: &str, cx: &App) -> Task<Vec<Project>> {
        let dao = self.read(cx).projects_dao.clone();
        let filter_query = filter_query.to_string();
        cx.background_executor()
            .spawn(async move { dao.search_project(filter_query).await })
    }

    fn add_project(&self, dir_path: String, name: String, cx: &App) -> Task<()> {
        // TODO: Return new project
        let project = Project::new(dir_path, name);
        let dao = self.read(cx).projects_dao.clone();
        let entity = self.clone();
        cx.spawn(async move |cx| {
            let _ = cx
                .background_spawn(async move { dao.add_project(project).await })
                .await;
            let _ = entity.update(cx, |_, cx| cx.emit(AppConfigEvent::AddProject));
        })
    }

    fn remove_project(&self, project_id: String, cx: &App) -> Task<()> {
        let dao = self.read(cx).projects_dao.clone();
        let entity = self.clone();
        cx.spawn(async move |cx| {
            let _ = cx
                .background_spawn(async move {
                    let _ = dao.remove_project(&project_id).await;
                })
                .await;
            let _ = entity.update(cx, |_, cx| cx.emit(AppConfigEvent::AddProject));
        })
    }

    fn get_next_project_name(&self, cx: &App) -> Task<String> {
        let dao = self.read(cx).projects_dao.clone();
        cx.background_executor().spawn(async move {
            let projects = dao.get_projects().await;
            let default_number = projects
                .into_iter()
                .map(|item| {
                    let parts: Vec<&str> = item.name.split('-').collect();
                    if let Some(first) = parts.first()
                        && (*first).trim().to_lowercase() == String::from("project")
                    {
                        parts
                            .last()
                            .unwrap_or(&"0")
                            .trim()
                            .parse::<i32>()
                            .unwrap_or(0)
                    } else {
                        0
                    }
                })
                .max()
                .unwrap_or(0);
            format!("Project-{}", default_number + 1)
        })
    }
}

impl AppConfigRepositoryState {
    pub async fn update_project(project: Project, cx: &mut App) -> Result<(), anyhow::Error> {
        let entity = Self::entity(cx);
        // Add new project to store. Return error.
        entity.read(cx).projects_dao.update_project(project).await?;
        // Broadcast event
        entity.update(cx, |_, cx| cx.emit(AppConfigEvent::UpdateProject));

        Ok(())
    }
}
