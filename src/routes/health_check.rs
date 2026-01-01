use axum::http::StatusCode;

pub async fn health_check() -> StatusCode {
    StatusCode::OK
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
