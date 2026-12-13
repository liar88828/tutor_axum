use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post, put},
};
use dotenv::var;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::net::TcpListener;

#[derive(Clone)]
struct AppState {
    db: PgPool,
}
#[derive(Serialize, sqlx::FromRow)]
struct Task {
    id: i32,
    title: String,
    completed: bool,
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
}

#[derive(Deserialize)]
struct UpdateTask {
    title: Option<String>,
    completed: Option<bool>,
}

async fn create_task(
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

async fn list_task(State(app_state): State<AppState>) -> Json<Vec<Task>> {
    let data_result = sqlx::query_as!(Task, "SELECT * FROM tasks ORDER BY id")
        .fetch_all(&app_state.db)
        .await;

    match data_result {
        Ok(tasks) => Json(tasks),
        Err(_) => Json(Vec::new()),
    }
}

async fn delete_task(State(app_state): State<AppState>, Path(id): Path<i32>) -> impl IntoResponse {
    let data_result = sqlx::query!("DELETE FROM tasks WHERE id = $1 ", id)
        .execute(&app_state.db)
        .await;

    match data_result {
        Ok(result) => {
            if result.rows_affected() > 0 {
                StatusCode::OK
            } else {
                StatusCode::NOT_FOUND
            }
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
async fn update_task(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTask>,
) -> impl IntoResponse {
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
    .await;

    match data_result {
        Ok(result) => {
            if result.rows_affected() > 0 {
                StatusCode::OK
            } else {
                StatusCode::NOT_FOUND
            }
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let data_url = var("DATABASE_URL").expect("DATABASE_URL must be set");

    let db_pool = sqlx::PgPool::connect(&data_url)
        .await
        .expect("Can't Connect the database");

    // sqlx::query(
    //     "CREATE TABLE IF NOT EXISTS tasks (
    //         id SERIAL PRIMARY KEY,
    //         title TEXT NOT NULL,
    //         completed BOOLEAN NOT NULL DEFAULT FALSE
    //     )",
    // )
    // .execute(&db_pool)
    // .await
    // .expect("Can't initialize the tasks table");

    let app_state = AppState { db: db_pool };
    let app_router = Router::new()
        .route("/", get(list_task))
        .route("/", post(create_task))
        .route("/{id}", patch(update_task))
        .route("/{id}", delete(delete_task))
        .with_state(app_state);

    let app = Router::new().nest("/tasks", app_router);

    let listener = TcpListener::bind("localhost:4000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
