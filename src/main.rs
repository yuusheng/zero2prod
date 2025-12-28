use axum::{Router, extract::Path, http::StatusCode, routing::get};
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

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(greet))
        .route("/{name}", get(greet))
        .route("/health_check", get(health_check));

    let listener = TcpListener::bind("127.0.0.1:8000")
        .await
        .expect("bind port 8000 failed");

    match axum::serve(listener, app).await {
        Ok(_) => todo!(),
        Err(e) => {
            eprintln!("internal server error: {}", e);
        }
    }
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
