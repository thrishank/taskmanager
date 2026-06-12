use axum::{Json, extract::State, http::StatusCode};

use crate::{
    auth::current_user::CurrentUser,
    state::AppState,
    tasks::models::{
        AssignTaskRequest, CacheInfo, CreateTaskRequest, Summary, TaskResponse, UserInfo,
        ViewTasksResponse,
    },
};

pub async fn create_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<CreateTaskRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if user.role != "admin" {
        return Err(StatusCode::FORBIDDEN);
    }

    let id = uuid::Uuid::new_v4();

    sqlx::query!(
        r#"
        INSERT INTO tasks(
            id,
            title,
            description,
            priority,
            created_by_id
        )
        VALUES ($1,$2,$3,$4,$5)
        "#,
        id,
        req.title,
        req.description,
        req.priority,
        user.id
    )
    .execute(&state.db)
    .await
    .unwrap();

    Ok(Json(serde_json::json!({
        "task_id": id
    })))
}

pub async fn assign_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<AssignTaskRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if user.role != "admin" {
        return Err(StatusCode::FORBIDDEN);
    }

    let assignee = sqlx::query!(
        r#"
        SELECT id
        FROM users
        WHERE email = $1
        "#,
        req.assigned_to_email
    )
    .fetch_one(&state.db)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        UPDATE tasks
        SET assigned_to_id = $1
        WHERE id = $2
        "#,
        assignee.id,
        uuid::Uuid::parse_str(&req.task_id).unwrap()
    )
    .execute(&state.db)
    .await
    .unwrap();

    state.task_cache.invalidate(&assignee.id.to_string()).await;

    Ok(Json(serde_json::json!({
        "success": true
    })))
}

pub async fn view_my_tasks(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Json<ViewTasksResponse> {
    let cache_key = user.id.to_string();

    if let Some(mut cached) = state.task_cache.get(&cache_key).await {
        cached.cache.hit = true;
        return Json(cached);
    }

    let rows = sqlx::query!(
        r#"
        SELECT
            t.id,
            t.title,
            t.status,
            t.priority,
            u.email
        FROM tasks t
        JOIN users u
            ON t.assigned_to_id = u.id
        WHERE assigned_to_id = $1
        "#,
        user.id
    )
    .fetch_all(&state.db)
    .await
    .unwrap();

    let tasks = rows
        .into_iter()
        .map(|r| TaskResponse {
            id: r.id.to_string(),
            title: r.title,
            status: r.status,
            priority: r.priority,
            assigned_to: r.email,
        })
        .collect::<Vec<_>>();

    let response = ViewTasksResponse {
        user: UserInfo {
            email: user.email,
            role: user.role,
        },
        summary: Summary {
            total_assigned_tasks: tasks.len(),
        },
        tasks,
        cache: CacheInfo { hit: false },
    };

    state.task_cache.insert(cache_key, response.clone()).await;

    Json(response)
}
