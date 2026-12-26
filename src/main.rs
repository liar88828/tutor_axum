mod error;
mod layers;
mod migration;
mod models;
mod modules;
mod routes;
mod state;

use std::net::SocketAddr;

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{delete, get, patch, post},
};
use dotenvy::var;
use tokio::net::TcpListener;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::{
    error::AppError,
    modules::auth::{layers::validate_token, routes::router as auth_routes, services::AuthService},
    routes::task::{create_task, delete_task, list_task, update_task, upload},
    state::AppState,
};

pub type AppResponse = Result<StatusCode, AppError>;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_span_events(
            tracing_subscriber::fmt::format::FmtSpan::NEW
                | tracing_subscriber::fmt::format::FmtSpan::CLOSE,
        )
        .init();

    let data_url = var("DATABASE_URL").expect("DATABASE_URL must be set");

    let db_pool = sqlx::PgPool::connect(&data_url)
        .await
        .expect("Can't Connect the database");

    let storage_path = var("STORAGE_PATH").expect("STORAGE_PATH must be set");

    migration::prepare_migration(&db_pool)
        .await
        .expect("Can't prepare database migration");

    let app_state = AppState {
        db: db_pool.clone(),
        storage_path,
        auth_service: AuthService::new(db_pool.clone()),
    };

    let governor_layer = GovernorConfigBuilder::default()
        .per_second(5)
        .burst_size(10)
        .finish()
        .expect("Could not builder governor");

    // let middleware_layer = ServiceBuilder::new()
    //     .layer(middleware::from_fn(middleware_v1))
    //     .layer(middleware::from_fn(middleware_v2));

    pub fn task_routes() -> Router<AppState> {
        Router::new()
            .route("/", get(list_task))
            .route("/", post(create_task))
            .route("/{id}", patch(update_task))
            .route("/{id}", delete(delete_task))
            .route("/upload", post(upload))
            .layer(middleware::from_fn(validate_token))
    }

    let app = Router::new()
        .route("/ping", get(|| async { "pong" }))
        .nest("/auth", auth_routes())
        .nest("/tasks", task_routes())
        // .layer(middleware_layer)
        .with_state(app_state)
        .layer(GovernorLayer::new(governor_layer))
        .layer(TraceLayer::new_for_http());

    let addr = "localhost:4000";
    let listener = TcpListener::bind(addr).await.unwrap();
    tracing::info!(address=%addr,text="Server running");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap()
}
