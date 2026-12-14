mod error;
mod layers;
mod models;
mod routes;
mod state;

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{delete, get, patch, post},
};
use dotenv::var;
use tokio::net::TcpListener;
use tower::ServiceBuilder;

use crate::{
    error::AppError,
    layers::customers::{middleware_v1, middleware_v2},
    routes::task::{create_task, delete_task, list_task, update_task},
    state::AppState,
};

pub type AppResponse = Result<StatusCode, AppError>;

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

    let app_layer = ServiceBuilder::new()
        .layer(middleware::from_fn(middleware_v1))
        .layer(middleware::from_fn(middleware_v2));

    let app_state = AppState { db: db_pool };
    let app_router = Router::new()
        .route("/", get(list_task))
        .route("/", post(create_task))
        .route("/{id}", patch(update_task))
        .route("/{id}", delete(delete_task))
        .with_state(app_state)
        .layer(app_layer);

    let app = Router::new().nest("/tasks", app_router);

    let listener = TcpListener::bind("localhost:4000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
