use axum::{extract::Request, middleware::Next, response::Response};
use tokio::time::Instant;

pub async fn middleware_v1(req: Request, next: Next) -> Response {
    println!("Middleware 1");
    println!("Middleware : sebelum request");
    let response = next.run(req).await;

    println!("Middleware : setelah request");
    response
}

pub async fn middleware_v2(req: Request, next: Next) -> Response {
    let current = Instant::now();
    println!("Middleware 2");

    let mut response = next.run(req).await;
    // println!("latency: {:?}", current.elapsed());
    // Header values must use valid header bytes; Debug formatting may include `µs`.
    let elapsed = current.elapsed().as_micros().to_string();

    response
        .headers_mut()
        .insert("x-response", elapsed.parse().unwrap());
    response
}
