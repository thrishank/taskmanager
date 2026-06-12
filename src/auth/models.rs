use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub login_challenge_id: String,
}

#[derive(Deserialize)]
pub struct Verify2FARequest {
    pub challenge_id: String,
    pub code: String,
}

#[derive(Serialize)]
pub struct Verify2FAResponse {
    pub access_token: String,
}

#[derive(sqlx::FromRow)]
pub struct LoginChallenge {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub code_hash: String,
    pub expires_at: chrono::NaiveDateTime,
    pub used: bool,
}

