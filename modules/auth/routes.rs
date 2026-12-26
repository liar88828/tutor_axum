use axum::{Json, Router, extract::State, routing::post};
use validify::Validate;

use crate::{
    error::AppError,
    modules::auth::types::{LoginRequest, LoginResponse},
    state::AppState,
};

use super::services::register;

pub async fn login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    payload.validate()?;
    let result = app_state.auth_service.login(payload).await?;
    Ok(Json(result))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/register", post(register))
}
