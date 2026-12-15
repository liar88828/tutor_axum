use axum::{
    Json,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error : {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Resource not found : {0}")]
    NotFound(String),

    #[error("invalid Login")]
    InvalidLogin(),

    #[error("invalid Token")]
    InvalidToken(),
}
#[derive(Serialize)]
struct ErrorResponse {
    status: u16,
    message: String,
}
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, data) = match &self {
            AppError::DatabaseError(error) => {
                eprintln!("Database error : {}", error);
                (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorResponse {
                        // status: axum::http::StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                        status: 99,
                        message: "A database error occurred".to_string(),
                    },
                )
            }
            AppError::NotFound(error) => {
                eprintln!("Database error : {}", error);
                (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorResponse {
                        // status: axum::http::StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                        status: 404,
                        message: format!("Resource not found: {}", error),
                    },
                )
            }
            AppError::InvalidLogin() => {
                eprintln!("Invalid Login");
                (
                    axum::http::StatusCode::UNAUTHORIZED,
                    ErrorResponse {
                        status: axum::http::StatusCode::UNAUTHORIZED.as_u16(),
                        message: format!("Login failed"),
                    },
                )
            }
            AppError::InvalidToken() => {
                eprintln!("Invalid Token");
                (
                    axum::http::StatusCode::UNAUTHORIZED,
                    ErrorResponse {
                        status: axum::http::StatusCode::UNAUTHORIZED.as_u16(),
                        message: format!("Token Failed"),
                    },
                )
            }
        };
        let body = Json(data);
        (status, body).into_response()
    }
}
