use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
};

use crate::{
    error::AppError,
    models::task::{CreateTask, Task, UpdateTask},
    state::AppState,
};

type AppResponse = Result<StatusCode, AppError>;

pub async fn create_task(
    State(app_state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<Json<Task>, (StatusCode, String)> {
    let data_result =
        sqlx::query_as("INSERT INTO tasks (title) VALUES ($1) RETURNING id, title, completed")
            .bind(payload.title)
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

pub async fn list_task(State(app_state): State<AppState>) -> Json<Vec<Task>> {
    let data_result = sqlx::query_as!(Task, "SELECT * FROM tasks ORDER BY id")
        .fetch_all(&app_state.db)
        .await;

    match data_result {
        Ok(tasks) => Json(tasks),
        Err(_) => Json(Vec::new()),
    }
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
