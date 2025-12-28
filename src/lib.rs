use axum::{Router, extract::Path, http::StatusCode, routing::get, serve::Listener};
use tokio::net::TcpListener;

async fn greet(name: Option<Path<String>>) -> String {
    let name = match name {
        Some(Path(n)) => n,
        None => "World".to_string(),
    };
    format!("Hello, {name}")
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}

pub async fn run(listener: TcpListener) -> std::io::Result<()> {
    let app = Router::new()
        .route("/", get(greet))
        .route("/{name}", get(greet))
        .route("/health_check", get(health_check));

    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await
}
#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn health_check_succeeds() {
        let response = health_check().await;
        assert_eq!(response, StatusCode::OK);
    }
}
