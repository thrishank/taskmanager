use rand::Rng;

pub fn generate_otp() -> String {
    let mut rng = rand::rng();

    format!("{:06}", rng.random_range(0..1_000_000))
}

use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};

use crate::utils::jwt::verify_jwt;

use super::current_user::CurrentUser;

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = (axum::http::StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let header = parts.headers.get(AUTHORIZATION).ok_or((
            axum::http::StatusCode::UNAUTHORIZED,
            "Missing Authorization".into(),
        ))?;

        let token = header.to_str().unwrap().strip_prefix("Bearer ").unwrap();

        let claims = verify_jwt(token)
            .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, "Invalid token".into()))?;

        Ok(CurrentUser {
            id: uuid::Uuid::parse_str(&claims.sub).unwrap(),
            email: claims.email,
            role: claims.role,
        })
    }
}
