use axum::{Json, extract::State};

use chrono::Utc;
use uuid::Uuid;

use crate::{state::AppState, utils::password::hash_password};

use super::models::SeedUsersResponse;

pub async fn seed_users(State(state): State<AppState>) -> Json<SeedUsersResponse> {
    let admin_hash = hash_password("password123").unwrap();

    let james_hash = hash_password("password123").unwrap();

    let now = Utc::now().naive_utc();

    // Admin
    sqlx::query(
        r#"
        INSERT INTO users (
            id,
            full_name,
            email,
            hashed_password,
            role,
            created_at,
            updated_at
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7)
        ON CONFLICT(email) DO NOTHING
        "#,
    )
    .bind(Uuid::new_v4())
    .bind("Admin")
    .bind("admin@example.com")
    .bind(admin_hash)
    .bind("admin")
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await
    .unwrap();

    // James Bond
    sqlx::query(
        r#"
        INSERT INTO users (
            id,
            full_name,
            email,
            hashed_password,
            role,
            created_at,
            updated_at
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7)
        ON CONFLICT(email) DO NOTHING
        "#,
    )
    .bind(Uuid::new_v4())
    .bind("James Bond")
    .bind("jamesbond@example.com")
    .bind(james_hash)
    .bind("staff")
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await
    .unwrap();

    Json(SeedUsersResponse {
        message: "Users seeded".to_string(),
    })
}
