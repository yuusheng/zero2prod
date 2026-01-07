use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::Request,
    routing::{get, post},
};
use sqlx::{Pool, Postgres};
use tokio::net::TcpListener;
use tower_http::trace::DefaultOnResponse;
use tracing::Level;

use crate::routes::{health_check, subscribe, subscriptions};

pub struct AppState {
    pub connection: Pool<Postgres>,
}

pub async fn run(listener: TcpListener, connection: Pool<Postgres>) -> std::io::Result<()> {
    tracing::info!("Starting server...");
    let app_state = Arc::new(AppState { connection });
    let app = Router::new()
        .route("/health_check", get(health_check))
        .route("/subscriptions", post(subscribe))
        .route("/subscriptions", get(subscriptions))
        .layer(
            tower_http::trace::TraceLayer::new_for_http()
                .make_span_with(|request: &Request<Body>| {
                    let request_id = uuid::Uuid::new_v4();
                    tracing::span!(
                        Level::DEBUG,
                        "request",
                        method = tracing::field::display(request.method()),
                        uri = tracing::field::display(request.uri()),
                        version = tracing::field::debug(request.version()),
                        request_id = tracing::field::display(request_id)
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(app_state);

    tracing::info!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await
}
