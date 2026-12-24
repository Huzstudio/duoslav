use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub &'static str);
pub type ApiResult<T> = Result<T, ApiError>;
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0,Json(json!({"error":{"code":self.1,"message":self.0.canonical_reason().unwrap_or("Request failed"),"request_id":uuid::Uuid::new_v4().to_string(),"retryable":self.0.is_server_error()}}))).into_response()
    }
}
impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        let _ = e;
        tracing::error!("database operation failed");
        Self(StatusCode::SERVICE_UNAVAILABLE, "database_unavailable")
    }
}
pub fn bad(code: &'static str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, code)
}
pub fn missing() -> ApiError {
    ApiError(StatusCode::NOT_FOUND, "not_found")
}
pub fn conflict() -> ApiError {
    ApiError(StatusCode::CONFLICT, "operation_conflict")
}
pub fn unavailable() -> ApiError {
    ApiError(StatusCode::SERVICE_UNAVAILABLE, "provider_unavailable")
}
