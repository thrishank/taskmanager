use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

mod auth;
mod error;
mod state;
mod tasks;
mod users;
mod utils;

#[tokio::main]
async fn main() {
    let database_url = "postgres://postgres:postgres@localhost:5432/task_manager";

    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect");

    println!("Connected to Postgres DB");

    let state = state::AppState {
        db: pool,
        task_cache: moka::future::Cache::new(100),
    };

    let app = app_router().with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

fn app_router() -> Router<state::AppState> {
    Router::new()
        .route("/seed/users", post(users::handlers::seed_users))
        .route("/auth/login", post(auth::handlers::login))
        .route("/auth/verify-2fa", post(auth::handlers::verify_2fa))
        .route(
            "/dev/email-logs/latest",
            get(auth::handlers::latest_email_log),
        )
        .route("/tasks", post(tasks::handlers::create_task))
        .route("/tasks/assign", post(tasks::handlers::assign_task))
        .route("/tasks/view-my-tasks", get(tasks::handlers::view_my_tasks))
}
