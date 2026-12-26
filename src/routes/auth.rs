use std::env;

use axum::{Json, extract::State};
use chrono::Duration;
use jsonwebtoken::{EncodingKey, Header};

use crate::{
    error::AppError,
    models::auth::{Claim, LoginRequest, LoginResponse, RegisterRequest, RegisterResponse},
    state::AppState,
};

pub async fn register(
    State(app_state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, AppError> {
    let password_hash = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|_| AppError::InvalidLogin())?;

    let insert_result = sqlx::query("INSERT INTO users (username, password) VALUES ($1, $2)")
        .bind(payload.username)
        .bind(password_hash)
        .execute(&app_state.db)
        .await;

    if let Err(error) = insert_result {
        let username_conflict = error
            .as_database_error()
            .is_some_and(|db_error| {
                db_error.code().as_deref() == Some("23505")
                    && db_error.constraint() == Some("users_username_key")
            });

        if username_conflict {
            return Err(AppError::UsernameTaken);
        }
        return Err(AppError::DatabaseError(error));
    }

    Ok(Json(RegisterResponse {
        message: "Registration successful".to_string(),
    }))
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
