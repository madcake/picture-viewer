use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use sqlx::{Pool, Sqlite};

use crate::{
    app_store::{Project, ProjectsDao},
    sqlite::appstore::sqlite_appstore::SqliteProjectState,
};

type ProjectDbProjection = (
    String,             // Id
    String,             // DirPath
    String,             // Name
    Option<String>,     // Icon uri
    SqliteProjectState, // Is Active
    i64,                // CreateAt
    i64,                // UpdatedAt
);

pub struct SqliteProjectsDao {
    pool: Arc<Pool<Sqlite>>,
}

impl SqliteProjectsDao {
    pub fn new(pool: Pool<Sqlite>) -> Self {
        Self {
            pool: Arc::new(pool),
        }
    }
}

#[async_trait]
impl ProjectsDao for SqliteProjectsDao {
    async fn add_project(&self, project: Project) -> Result<()> {
        sqlx::query(
            r#"
                INSERT INTO projects(id, dir_path, name, icon, state, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
        )
        .bind(project.id)
        .bind(project.dir_path)
        .bind(project.name)
        .bind(project.icon)
        .bind(if project.is_active {
            SqliteProjectState::Active
        } else {
            SqliteProjectState::Closed
        })
        .bind(project.created_at)
        .bind(project.update_at)
        .execute(self.pool.as_ref())
        .await?;
        Ok(())
    }

    async fn get_projects(&self) -> Vec<Project> {
        sqlx::query_as::<_, ProjectDbProjection>(
            r#"
            SELECT id, dir_path, name, icon, state, created_at, updated_at
            FROM projects
            ORDER BY updated_at
            "#,
        )
        .fetch_all(self.pool.as_ref())
        .await
        .unwrap_or(vec![])
        .into_iter()
        .map(
            |(id, dir_path, name, icon, state, created_at, updated_at)| Project {
                id: id,
                dir_path: dir_path,
                name: name,
                icon: icon,
                is_active: state == SqliteProjectState::Active,
                created_at: created_at,
                update_at: updated_at,
            },
        )
        .collect::<Vec<Project>>()
    }

    async fn get_project(&self, id: String) -> Option<Project> {
        sqlx::query_as::<_, ProjectDbProjection>(
            r#"
            SELECT id, dir_path, name, icon, state, created_at, updated_at
            FROM projects
            WHERE id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await
        .ok()?
        .map(
            |(id, dir_path, name, icon, state, created_at, updated_at)| Project {
                id: id,
                dir_path: dir_path,
                name: name,
                icon: icon,
                is_active: state == SqliteProjectState::Active,
                created_at: created_at,
                update_at: updated_at,
            },
        )
    }

    async fn update_project(&self, project: Project) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE projects SET(
                name = ?1,
                icon = ?2,
                state = ?3
                updated_at = ?4
            )
            WHERE id = ?5
            "#,
        )
        .bind(project.name)
        .bind(project.icon)
        .bind(if project.is_active {
            SqliteProjectState::Active
        } else {
            SqliteProjectState::Closed
        })
        .bind(project.update_at)
        .bind(project.id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }

    async fn remove_project(&self, id: &String) -> Result<()> {
        sqlx::query("DELETE FROM projects WHERE id = ?1")
            .bind(id)
            .execute(self.pool.as_ref())
            .await?;

        Ok(())
    }

    async fn search_project(&self, query: String) -> Vec<Project> {
        sqlx::query_as::<_, ProjectDbProjection>(
            r#"
            SELECT id, dir_path, name, icon, state, created_at, updated_at
            FROM projects
            WHERE dir_path LIKE concat('%', ?1, '%') OR name LIKE concat('%', ?1, '%')
            GROUP BY id
            ORDER BY updated_at DESC
            "#,
        )
        .bind(query)
        .fetch_all(self.pool.as_ref())
        .await
        .unwrap_or(vec![])
        .into_iter()
        .map(
            |(id, dir_path, name, icon, state, created_at, updated_at)| Project {
                id: id,
                dir_path: dir_path,
                name: name,
                icon: icon,
                is_active: state == SqliteProjectState::Active,
                created_at: created_at,
                update_at: updated_at,
            },
        )
        .collect::<Vec<Project>>()
    }
}
