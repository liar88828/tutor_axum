use std::fmt::format;

use axum::{
    Json, Router,
    extract::{Path, Query},
    routing::{get, post},
};
use serde::Deserialize;
use tokio::net::TcpListener;

async fn get_user() -> String {
    String::from("User")
}
async fn get_profile() -> String {
    String::from("Profile")
}

async fn detail_user(Path(id): Path<i32>) -> String {
    format!("user detail from id {}", id)
}

#[derive(Deserialize)]
struct Pagination {
    page: u32,
    size: u32,
}

async fn index_user(Query(pagination): Query<Pagination>) -> String {
    format!(
        "Menampilkan data user pada bagian halaman {} total {} ",
        pagination.page, pagination.size,
    )
}
#[derive(Deserialize)]
struct User {
    name: String,
    email: String,
}
async fn create_user(Json(payload): Json<User>) -> String {
    format!("User {} create with email {} ", payload.name, payload.email)
}

#[tokio::main]
async fn main() {
    // println!("Hello, world!");

    let app_router = Router::new()
        .route("/", post(create_user))
        .route("/pagination", get(index_user))
        .route("/{id}", get(detail_user))
        .route("/", get(get_user))
        .route("/profile", get(get_profile));

    let app = Router::new().nest("/v1/users", app_router);

    let listener = TcpListener::bind("localhost:4000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
