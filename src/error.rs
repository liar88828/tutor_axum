use std::collections::HashMap;

use axum::{
    Json,
    extract::multipart::MultipartError,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error : {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Resource not found : {0}")]
    NotFound(String),

    #[error("Username already exists")]
    UsernameTaken,

    #[error("invalid Login")]
    InvalidLogin(),

    #[error("invalid Token")]
    InvalidToken(),

    #[error("Error Multipart")]
    ErrorMultipart(#[from] MultipartError),

    #[error("Error Io")]
    IoError(#[from] std::io::Error),

    #[error("Validation error: {0}")]
    ValidationError(#[from] validify::ValidationErrors),
}
#[derive(Serialize, Default)]
struct ErrorResponse {
    status: u16,
    message: String,
    errors: HashMap<String, Vec<String>>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, data) = match &self {
            AppError::DatabaseError(error) => {
                eprintln!("Database error : {}", error);
                let status = axum::http::StatusCode::INTERNAL_SERVER_ERROR;
                (
                    status,
                    ErrorResponse {
                        status: status.as_u16(),
                        message: "A database error occurred".to_string(),
                        ..Default::default()
                    },
                )
            }
            AppError::NotFound(error) => {
                let status = StatusCode::NOT_FOUND;
                (
                    status,
                    ErrorResponse {
                        status: status.as_u16(),
                        message: error.clone(),
                        ..Default::default()
                    },
                )
            }
            AppError::UsernameTaken => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    status: StatusCode::CONFLICT.as_u16(),
                    message: "Username already exists".to_string(),
                    ..Default::default()
                },
            ),
            AppError::InvalidLogin() => {
                eprintln!("Invalid Login");
                (
                    axum::http::StatusCode::UNAUTHORIZED,
                    ErrorResponse {
                        status: axum::http::StatusCode::UNAUTHORIZED.as_u16(),
                        message: format!("Login failed"),
                        ..Default::default()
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
                        ..Default::default()
                    },
                )
            }
            AppError::ErrorMultipart(error) => (
                StatusCode::BAD_REQUEST,
                ErrorResponse {
                    status: StatusCode::BAD_REQUEST.as_u16(),
                    message: format!("ErrorMultipart : {}", error.to_string()),
                    ..Default::default()
                },
            ),
            AppError::IoError(error) => (
                StatusCode::BAD_REQUEST,
                ErrorResponse {
                    status: StatusCode::BAD_REQUEST.as_u16(),
                    message: format!("Io Error : {}", error.to_string()),
                    ..Default::default()
                },
            ),
            AppError::ValidationError(validation_errors) => {
                let mut errors: HashMap<String, Vec<String>> = HashMap::new();

                for error in validation_errors.field_errors() {
                    let Some(field) = error.field_name() else {
                        continue;
                    };

                    let Some(message) = error.message() else {
                        continue;
                    };

                    let field_errors = errors.entry(field.to_string()).or_default();
                    field_errors.push(message);
                }
                (
                    StatusCode::BAD_REQUEST,
                    ErrorResponse {
                        status: StatusCode::BAD_REQUEST.as_u16(),
                        message: String::from("Validation Error"),
                        errors,
                    },
                )
            }
        };
        let body = Json(data);
        (status, body).into_response()
    }
}
