use std::sync::Arc;

use gpui::{App, AppContext, Context, Entity, Global};

use crate::{app_store::AppStore, sqlite::appstore::SqliteAppStore};

pub struct AppState {
    pub store: Arc<dyn AppStore>,
}

struct GlobalAppState(Entity<AppState>);

impl Global for GlobalAppState {}

impl AppState {
    pub fn init(cx: &mut App) {
        let state = cx.new(|cx| Self::new(cx));
        Self::set_global(state, cx);
    }

    fn new(cx: &mut Context<Self>) -> Self {
        let store = cx
            .background_executor()
            .block(async move { SqliteAppStore::new().await });
        Self {
            store: Arc::new(store),
        }
    }

    fn set_global(entity: Entity<Self>, cx: &mut App) {
        cx.set_global(GlobalAppState(entity));
    }

    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<GlobalAppState>().0.clone()
    }

    pub fn state(cx: &App) -> &Self {
        cx.global::<GlobalAppState>().0.clone().read(cx)
    }
}
