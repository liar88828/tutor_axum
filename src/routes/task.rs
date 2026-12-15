use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
};

use crate::{
    error::AppError,
    layers::auth::USER_CONTEXT,
    models::{
        auth::UserContext,
        task::{CreateTask, Task, UpdateTask},
    },
    state::AppState,
};

type AppResponse = Result<StatusCode, AppError>;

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

pub async fn delete_task(State(app_state): State<AppState>, Path(id): Path<i32>) -> AppResponse {
    let data_result = sqlx::query!("DELETE FROM tasks WHERE id = $1 ", id)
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
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTask>,
) -> AppResponse {
    let data_result = sqlx::query!(
        "UPDATE tasks 
    SET 
        title = COALESCE($1, title),
        completed = COALESCE($2, completed)
    WHERE id = $3",
        payload.title,
        payload.completed,
        id,
    )
    .execute(&app_state.db)
    .await?;

    if data_result.rows_affected() > 0 {
        Ok(StatusCode::OK)
    } else {
        Err(AppError::NotFound(format!("task with id {}", id)))
    }
}
