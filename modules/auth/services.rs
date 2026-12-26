use std::env;

use axum::{Json, extract::State};
use chrono::Duration;
use jsonwebtoken::{EncodingKey, Header};
use sqlx::PgPool;
use tracing::instrument;

use crate::{error::AppError, modules::auth::repositories::AuthRepository, state::AppState};

use super::types::{Claim, LoginRequest, LoginResponse, RegisterRequest, RegisterResponse};
#[derive(Clone)]
pub struct AuthService {
    repo: AuthRepository,
}

impl AuthService {
    pub fn new(db: PgPool) -> Self {
        Self {
            repo: AuthRepository::new(db),
        }
    }

    #[instrument(skip(self, payload),fields(username=%payload.username))]
    pub async fn login(&self, payload: LoginRequest) -> Result<LoginResponse, AppError> {
        let row = self.repo.check_username(&payload.username).await?;

        let user = match row {
            None => return Err(AppError::InvalidLogin()),
            Some(user) => user,
        };

        let verified =
            tokio::task::spawn_blocking(move || bcrypt::verify(&payload.password, &user.password))
                .await
                .map_err(|_| AppError::InvalidLogin())?
                .map_err(|_| AppError::InvalidLogin())?;

        if !verified {
            return Err(AppError::InvalidLogin());
        }

        let expiration = chrono::Utc::now()
            .checked_add_signed(Duration::minutes(10))
            .ok_or_else(AppError::InvalidLogin)?;

        let claims = Claim {
            sub: user.username,
            exp: expiration.timestamp() as usize,
        };

        let jwt_secret = env::var("JWT_SECRET").map_err(|_| AppError::InvalidLogin())?;
        let jwt = jsonwebtoken::encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(jwt_secret.as_ref()).map_err(|_| AppError::InvalidLogin())?,
        )
        .map_err(|_| AppError::InvalidLogin())?;

        Ok(LoginResponse { token: jwt })
    }
}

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
        let username_conflict = error.as_database_error().is_some_and(|db_error| {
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

// pub async fn login(
//     State(app_state): State<AppState>,
//     Json(payload): Json<LoginRequest>,
// ) -> Result<Json<LoginResponse>, AppError> {
//     let (username, password_hash) = row;
//     let password = payload.password;
//     let verified = tokio::task::spawn_blocking(move || bcrypt::verify(&password, &password_hash))
//         .await
//         .map_err(|_| AppError::InvalidLogin())?
//         .map_err(|_| AppError::InvalidLogin())?;

//     if !verified {
//         return Err(AppError::InvalidLogin());
//     }

//     let expiration = chrono::Utc::now()
//         .checked_add_signed(Duration::minutes(10))
//         .ok_or_else(AppError::InvalidLogin)?;

//     let claims = Claim {
//         sub: username,
//         exp: expiration.timestamp() as usize,
//     };

//     let jwt_secret = env::var("JWT_SECRET").map_err(|_| AppError::InvalidLogin())?;
//     let token = jsonwebtoken::encode(
//         &Header::default(),
//         &claims,
//         &EncodingKey::from_secret(jwt_secret.as_ref()).map_err(|_| AppError::InvalidLogin())?,
//     )
//     .map_err(|_| AppError::InvalidLogin())?;

//     Ok(Json(LoginResponse { token }))
// }
