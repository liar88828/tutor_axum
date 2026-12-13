use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{AppendHeaders, IntoResponse},
    routing::{get, post},
};
use dotenv::var;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::{net::TcpListener, sync::Mutex};

// async fn get_user(State(app_state): State<AppState>) -> Json<Vec<User>> {
async fn get_user(State(app_state): State<AppState>) -> impl IntoResponse {
    let users = app_state.users.lock().await;
    return (StatusCode::CREATED, Json(users.clone()));
}

async fn get_profile() -> String {
    String::from("Profile")
}

// async fn detail_user(Path(id): Path<i32>) -> impl IntoResponse {
//     if id == 100 {
//         return (StatusCode::OK, format!("user detail from id {}", id));
//     } else {
//         return (StatusCode::NOT_FOUND, format!("not found "));
//     }
// }

// async fn detail_user(Path(id): Path<i32>) -> Json<User> {
// async fn detail_user(Path(id): Path<i32>) -> impl IntoResponse {
//     let email = format!("jhone{id}@gmail.com");
//     let user = User {
//         email: String::from(email),
//         name: String::from("Jhone Doe"),
//     };
//     return (
//         StatusCode::CREATED,
//         AppendHeaders([("x-api-version", "v1"), ("x-powered-by", "jhone doe")]),
//         Json(user),
//     );
// }

async fn detail_user(State(app_state): State<AppState>, Path(id): Path<i32>) -> impl IntoResponse {
    let (version,): (i32,) = sqlx::query_as("SELECT 1 as version")
        .fetch_one(&app_state.db)
        .await
        .expect("FAILED to test connection");

    let version = format!("Version {}", version);
    return (StatusCode::OK, version);
}

#[derive(Deserialize)]
struct Pagination {
    page: u32,
    size: u32,
}

async fn index_user(Query(pagination): Query<Pagination>) -> impl IntoResponse {
    format!(
        "Menampilkan data user pada bagian halaman {} total {} ",
        pagination.page, pagination.size,
    )
}

#[derive(Deserialize, Serialize, Clone)]
struct User {
    name: String,
    email: String,
}
async fn create_user(
    State(app_state): State<AppState>,
    Json(payload): Json<User>,
) -> impl IntoResponse {
    let mut users = app_state.users.lock().await;

    users.push(payload);
    (StatusCode::CREATED, format!("User Created",))
    // (
    //     StatusCode::CREATED,
    //     format!("User {} create with email {} ", payload.name, payload.email),
    // )
}
#[derive(Clone)]
struct AppState {
    users: Arc<Mutex<Vec<User>>>,
    db: PgPool,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let data_url = var("DATABASE_URL").expect("DATABASE mut be set");

    let db_pool = PgPool::connect(&data_url)
        .await
        .expect("Can't Connect the database");

    // println!("Hello, world!");

    let app_state = AppState {
        users: Arc::new(Mutex::new(Vec::new())),
        db: db_pool,
    };
    let app_router = Router::new()
        .route("/", post(create_user))
        // .route("/{id}", get(detail_user))
        .route("/pagination", get(index_user))
        .route("/profile", get(get_profile))
        .route("/", get(get_user))
        .route("/{id}", get(detail_user))
        .with_state(app_state);

    let app = Router::new().nest("/v1/users", app_router);

    let listener = TcpListener::bind("localhost:4000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
