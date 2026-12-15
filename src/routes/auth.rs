use std::env;

use axum::{Json, extract::State, http::StatusCode};
use chrono::Duration;
use jsonwebtoken::{EncodingKey, Header};

use crate::{
    error::AppError,
    models::auth::{Claim, LoginRequest, LoginResponse, RegisterRequest},
    state::AppState,
};

pub async fn register(
    State(app_state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    let password_hash = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|_| AppError::InvalidLogin())?;

    sqlx::query("INSERT INTO users (username, password) VALUES ($1, $2)")
        .bind(payload.username)
        .bind(password_hash)
        .execute(&app_state.db)
        .await?;

    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let row = sqlx::query_as::<_, (String, String)>(
        "SELECT username, password FROM users WHERE username = $1",
    )
    .bind(&payload.username)
    .fetch_optional(&app_state.db)
    .await?
    .ok_or_else(AppError::InvalidLogin)?;

    let (username, password_hash) = row;

    let verified =
        tokio::task::spawn_blocking(move || bcrypt::verify(&payload.password, &password_hash))
            .await
            .map_err(|_| AppError::InvalidLogin())?
            .map_err(|_| AppError::InvalidLogin())?;

    if !verified {
        return Err(AppError::InvalidLogin());
    }

    // let verified =
    //     bcrypt::verify(&payload.password, &password_hash).map_err(|_| AppError::InvalidLogin())?;
    // if !verified {
    //     return Err(AppError::InvalidLogin());
    // }

    let expiration = chrono::Utc::now()
        .checked_add_signed(Duration::minutes(10))
        .ok_or_else(AppError::InvalidLogin)?;

    let claims = Claim {
        sub: username,
        exp: expiration.timestamp() as usize,
    };

    let jwt_secret = env::var("JWT_SECRET").map_err(|_| AppError::InvalidLogin())?;

    let jwt = jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()).map_err(|_| AppError::InvalidLogin())?,
    )
    .map_err(|_| AppError::InvalidLogin());

    Ok(Json(LoginResponse { token: jwt? }))
}
