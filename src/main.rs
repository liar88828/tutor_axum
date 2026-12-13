use axum::Router;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // println!("Hello, world!");

    let app = Router::new();

    let listener = TcpListener::bind("localhost:4000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
