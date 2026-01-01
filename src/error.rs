use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sqlx::Error as SqlxError;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    // 数据库错误
    Database(SqlxError),
    // 其他可能的错误：验证失败、未找到、权限不足等
    NotFound,
    Unauthorized,
    BadRequest(String),
    // ...
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Database(e) => write!(f, "Database error: {}", e),
            AppError::NotFound => write!(f, "Not found"),
            AppError::Unauthorized => write!(f, "Unauthorized"),
            AppError::BadRequest(msg) => write!(f, "Bad request: {}", msg),
        }
    }
}

// 让 AppError 可以被 ? 自动转换（From trait）
impl From<SqlxError> for AppError {
    fn from(err: SqlxError) -> Self {
        // 可以在这里做更细粒度的映射，比如：
        // - 唯一约束冲突 → BadRequest
        // - 连接失败 → InternalServerError
        // - 行未找到 → NotFound
        // 暂时先统一归为 Database 错误
        AppError::Database(err)
    }
}

// 关键：实现 IntoResponse，让 Axum 能自动返回 HTTP 响应
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Database(ref e) => {
                // 可在此处根据具体 SQLx 错误细化状态码
                // 例如：sqlx::Error::RowNotFound → 404
                if matches!(e, SqlxError::RowNotFound) {
                    (StatusCode::NOT_FOUND, "Record not found".to_string())
                } else {
                    // 记录日志（见下文）
                    tracing::error!("Database error: {}", e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Internal server error".to_string(),
                    )
                }
            }
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not found".to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
        };

        // 返回 JSON 错误（也可返回 HTML，看需求）
        (
            status,
            axum::Json(serde_json::json!({
                "error": error_message
            })),
        )
            .into_response()
    }
}
