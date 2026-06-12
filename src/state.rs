use moka::future::Cache;
use sqlx::PgPool;

use crate::tasks::models::ViewTasksResponse;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub task_cache: Cache<String, ViewTasksResponse>,
}

