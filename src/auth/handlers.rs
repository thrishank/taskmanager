use axum::{Json, extract::State};

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    auth::models::*,
    state::AppState,
    utils::password::{hash_password, verify_password},
};

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Json<LoginResponse> {
    let user = sqlx::query!(
        r#"
        SELECT id,email,hashed_password
        FROM users
        WHERE email = $1
        "#,
        req.email
    )
    .fetch_one(&state.db)
    .await
    .unwrap();

    let valid = verify_password(&req.password, &user.hashed_password).unwrap();

    if !valid {
        panic!("invalid credentials");
    }

    let otp = crate::auth::service::generate_otp();

    let challenge_id = Uuid::new_v4();

    let otp_hash = hash_password(&otp).unwrap();

    sqlx::query!(
        r#"
        INSERT INTO login_challenges(
            id,
            user_id,
            code_hash,
            expires_at,
            used
        )
        VALUES ($1,$2,$3,$4,$5)
        "#,
        challenge_id,
        user.id,
        otp_hash,
        Utc::now().naive_utc() + Duration::minutes(5),
        false
    )
    .execute(&state.db)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        INSERT INTO email_logs(
            id,
            email,
            code
        )
        VALUES ($1,$2,$3)
        "#,
        Uuid::new_v4(),
        req.email,
        otp
    )
    .execute(&state.db)
    .await
    .unwrap();

    Json(LoginResponse {
        login_challenge_id: challenge_id.to_string(),
    })
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(req): Json<Verify2FARequest>,
) -> Json<Verify2FAResponse> {
    let challenge = sqlx::query_as!(
        LoginChallenge,
        r#"
        SELECT
            id,
            user_id,
            code_hash,
            expires_at,
            used
        FROM login_challenges
        WHERE id = $1
        "#,
        uuid::Uuid::parse_str(&req.challenge_id).unwrap()
    )
    .fetch_one(&state.db)
    .await
    .unwrap();

    if challenge.used {
        panic!("already used");
    }

    if challenge.expires_at < chrono::Utc::now().naive_utc() {
        panic!("expired");
    }

    let valid = verify_password(&req.code, &challenge.code_hash).unwrap();

    if !valid {
        panic!("invalid code");
    }

    sqlx::query!(
        r#"
        UPDATE login_challenges
        SET used = true
        WHERE id = $1
        "#,
        challenge.id
    )
    .execute(&state.db)
    .await
    .unwrap();

    let user = sqlx::query!(
        r#"
        SELECT id,email,role
        FROM users
        WHERE id = $1
        "#,
        challenge.user_id
    )
    .fetch_one(&state.db)
    .await
    .unwrap();

    let token =
        crate::utils::jwt::create_jwt(&user.id.to_string(), &user.email, &user.role).unwrap();

    Json(Verify2FAResponse {
        access_token: token,
    })
}

pub async fn latest_email_log(State(state): State<AppState>) -> Json<serde_json::Value> {
    let log = sqlx::query!(
        r#"
        SELECT email, code
        FROM email_logs
        ORDER BY created_at DESC
        LIMIT 1
        "#
    )
    .fetch_one(&state.db)
    .await
    .unwrap();

    Json(serde_json::json!({
        "email": log.email,
        "code": log.code
    }))
}
