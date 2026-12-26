use axum::{
    Json,
    extract::{Multipart, Path, State},
    http::StatusCode,
};
use serde::Serialize;
use tokio::{fs::File, io::AsyncWriteExt};
use uuid::Uuid;

use crate::{
    error::AppError,
    modules::auth::layers::USER_CONTEXT,
    models::task::{CreateTask, Task, UpdateTask},
    state::AppState,
};

type AppResponse = Result<StatusCode, AppError>;

#[derive(Serialize)]
pub struct UploadResponse {
    message: String,
}

pub async fn create_task(
    State(app_state): State<AppState>,
    // Extension(user_context): Extension<UserContext>,
    Json(payload): Json<CreateTask>,
) -> Result<Json<Task>, (StatusCode, String)> {
    let user_ctx = USER_CONTEXT.with(|u| u.clone());

    let data_result = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, completed, created_by) VALUES ($1, $2, $3) \
         RETURNING id, title, completed, created_by, created_at, updated_at",
    )
    .bind(payload.title)
    .bind(payload.completed)
    .bind(user_ctx.username)
    .fetch_one(&app_state.db)
    .await;

    match data_result {
        Ok(task) => Ok(Json(task)),
        Err(error) => {
            eprintln!("Failed to create task: {error}");
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                String::from("Failed to create task"),
            ))
        }
    }
}

pub async fn list_task(State(app_state): State<AppState>) -> Result<Json<Vec<Task>>, StatusCode> {
    let tasks = sqlx::query_as::<_, Task>(
        "SELECT id, title, completed, created_by, created_at, updated_at FROM tasks ORDER BY id",
    )
    .fetch_all(&app_state.db)
    .await
    .map_err(|err| {
        eprintln!("Database error: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(tasks))
}

pub async fn delete_task(State(app_state): State<AppState>, Path(id): Path<i64>) -> AppResponse {
    let data_result = sqlx::query("DELETE FROM tasks WHERE id = $1")
        .bind(id)
        .execute(&app_state.db)
        .await?;

    if data_result.rows_affected() > 0 {
        Ok(StatusCode::OK)
    } else {
        Err(AppError::NotFound(format!("task with id {}", id)))
    }
}

pub async fn update_task(
    State(app_state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateTask>,
) -> AppResponse {
    let data_result = sqlx::query(
        "UPDATE tasks
         SET title = COALESCE($1, title),
             completed = COALESCE($2, completed)
         WHERE id = $3",
    )
    .bind(payload.title)
    .bind(payload.completed)
    .bind(id)
    .execute(&app_state.db)
    .await?;

    if data_result.rows_affected() > 0 {
        Ok(StatusCode::OK)
    } else {
        Err(AppError::NotFound(format!("task with id {}", id)))
    }
}

pub async fn upload(
    State(app_state): State<AppState>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<UploadResponse>), AppError> {
    while let Some(mut field) = multipart.next_field().await? {
        let name = field.name().unwrap_or_default();
        if name != "image" {
            continue;
        }
        let content_type = field.content_type().unwrap_or_default();
        if !content_type.starts_with("image/") {
            continue;
        }

        let ext_opt = std::path::Path::new(field.file_name().unwrap_or_default())
            .extension()
            .and_then(std::ffi::OsStr::to_str);
        let ext = match ext_opt {
            Some(ext) => ext,
            None => continue,
        };

        let file_name = format!("{}.{}", Uuid::new_v4().to_string(), ext);
        let path = std::path::Path::new(&app_state.storage_path).join(file_name);

        let mut file = File::create(path).await?;

        while let Some(chunk) = field.chunk().await? {
            file.write_all(&chunk).await?
        }

        return Ok((
            StatusCode::CREATED,
            Json(UploadResponse {
                message: "Image uploaded successfully".to_string(),
            }),
        ));
    }
    Err(AppError::NotFound(
        "No image file was provided. Include an image in the multipart field named 'image'."
            .to_string(),
    ))
}
