use axum::{Router, routing::get};
use tokio::net::TcpListener;

async fn get_user() -> String {
    String::from("User")
}
async fn get_profile() -> String {
    String::from("Profile")
}

#[tokio::main]
async fn main() {
    // println!("Hello, world!");

    let app_router = Router::new()
        .route("/", get(get_user))
        .route("/profile", get(get_profile));

    let app = Router::new().nest("/v1/users", app_router);

    let listener = TcpListener::bind("localhost:4000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
