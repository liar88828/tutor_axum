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
                let status = axum::http::StatusCode::INTERNAL_SERVER_ERROR;
                (
                    status,
                    ErrorResponse {
                        status: status.as_u16(),
                        message: "A database error occurred".to_string(),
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
                    },
                )
            }
            AppError::UsernameTaken => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    status: StatusCode::CONFLICT.as_u16(),
                    message: "Username already exists".to_string(),
                },
            ),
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
            AppError::ErrorMultipart(error) => (
                StatusCode::BAD_REQUEST,
                ErrorResponse {
                    status: StatusCode::BAD_REQUEST.as_u16(),
                    message: format!("ErrorMultipart : {}", error.to_string()),
                },
            ),
            AppError::IoError(error) => (
                StatusCode::BAD_REQUEST,
                ErrorResponse {
                    status: StatusCode::BAD_REQUEST.as_u16(),
                    message: format!("Io Error : {}", error.to_string()),
                },
            ),
        };
        let body = Json(data);
        (status, body).into_response()
    }
}
