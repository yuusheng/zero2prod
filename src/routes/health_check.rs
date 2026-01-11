use axum::{Json, http::StatusCode};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthCheckResponse {
    pub status: String,
}

#[axum::debug_handler]
pub async fn health_check() -> (StatusCode, Json<HealthCheckResponse>) {
    (
        StatusCode::OK,
        Json(HealthCheckResponse {
            status: "ok".to_string(),
        }),
    )
}

#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn health_check_succeeds() {
        let response = health_check().await;
        assert_eq!(response.0, StatusCode::OK);
    }
}
