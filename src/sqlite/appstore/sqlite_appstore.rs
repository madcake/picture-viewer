use std::{path::PathBuf, str::FromStr, sync::Arc};

use anyhow::{Ok, Result};
use sqlx::{
    Pool, Sqlite,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::{
    app_store::{AppStore, ProjectsDao},
    sqlite::appstore::projects_dao::SqliteProjectsDao,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, sqlx::Type)]
#[sqlx(type_name = "sqlite_project_state", rename_all = "lowercase")]
pub enum SqliteProjectState {
    Active,
    Closed,
}

pub struct SqliteAppStore {
    _db_pool: Pool<Sqlite>,
}

impl SqliteAppStore {
    pub async fn new() -> Self {
        let pool = Self::create_pool().await.expect("Init config error");

        Self { _db_pool: pool }
    }
}

impl AppStore for SqliteAppStore {
    fn projects_dao(&self) -> Arc<dyn ProjectsDao> {
        Arc::new(SqliteProjectsDao::new(self._db_pool.clone()))
    }
}

impl SqliteAppStore {
    async fn create_pool() -> Result<Pool<Sqlite>> {
        let db_parh = Self::get_db_path()?;
        println!("Config path: {:?}", db_parh);
        let pool = Self::from_path(db_parh).await?;
        Self::initialize_schema(&pool.clone()).await?;

        Ok(pool)
    }

    fn get_db_path() -> Result<PathBuf> {
        let home_dir =
            dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Could not find home directory"))?;
        Ok(home_dir.join(".picture-viewer").join("config.db"))
    }

    async fn from_path(db_path: PathBuf) -> Result<Pool<Sqlite>> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", db_path.display()))?
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        Ok(pool)
    }

    /// Initialize the database schema
    async fn initialize_schema(pool: &Pool<Sqlite>) -> Result<()> {
        sqlx::query(
            r#"
                CREATE TABLE IF NOT EXISTS projects (
                    id TEXT PRIMARY KEY,
                    dir_path TEXT NOT NULL,
                    name TEXT NOT NULL,
                    icon TEXT,
                    state sqlite_project_state NOT NULL,
                    created_at INTEGER,
                    updated_at INTEGER
                )
                "#,
        )
        .execute(pool)
        .await?;

        Ok(())
    }
}
