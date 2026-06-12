use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: String,
    pub priority: String,
}

#[derive(Deserialize)]
pub struct AssignTaskRequest {
    pub task_id: String,
    pub assigned_to_email: String,
}

#[derive(Serialize, Clone)]
pub struct TaskResponse {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Serialize, Clone)]
pub struct ViewTasksResponse {
    pub user: UserInfo,
    pub tasks: Vec<TaskResponse>,
    pub summary: Summary,
    pub cache: CacheInfo,
}

#[derive(Serialize, Clone)]
pub struct UserInfo {
    pub email: String,
    pub role: String,
}

#[derive(Serialize, Clone)]
pub struct Summary {
    pub total_assigned_tasks: usize,
}

#[derive(Serialize, Clone)]
pub struct CacheInfo {
    pub hit: bool,
}

