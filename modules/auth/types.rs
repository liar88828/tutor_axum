use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validify::Validify;

#[derive(Deserialize, Serialize)]
pub struct Claim {
    pub sub: String,
    pub exp: usize,
}

#[derive(Deserialize, Validify)]
pub struct LoginRequest {
    #[validate(length(min = 5, max = 100, message = "Username just 5 - 100"))]
    pub username: String,
    pub password: String,
}

#[derive(Clone, FromRow)]
pub struct LoginCheck {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub message: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
}

#[derive(Clone)]
pub struct UserContext {
    pub username: String,
}
