use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use sqlx::{Pool, Postgres};
use tokio::net::TcpListener;

use crate::routes::{health_check, subscribe, subscriptions};

pub struct AppState {
    pub connection: Pool<Postgres>,
}

pub async fn run(listener: TcpListener, connection: Pool<Postgres>) -> std::io::Result<()> {
    let app_state = Arc::new(AppState { connection });
    let app = Router::new()
        .route("/health_check", get(health_check))
        .route("/subscriptions", post(subscribe))
        .route("/subscriptions", get(subscriptions))
        .with_state(app_state);

    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await
}
