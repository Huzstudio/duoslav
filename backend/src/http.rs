use axum::{
    body::{Body, to_bytes},
    extract::Request,
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use uuid::Uuid;
pub async fn envelope(request: Request, next: Next) -> Response {
    let id = Uuid::new_v4().to_string();
    let started = std::time::Instant::now();
    let mut response =
        match tokio::time::timeout(std::time::Duration::from_secs(20), next.run(request)).await {
            Ok(r) => r,
            Err(_) => crate::error::ApiError(StatusCode::SERVICE_UNAVAILABLE, "request_timeout")
                .into_response(),
        };
    if response.status().is_client_error() || response.status().is_server_error() {
        let (parts, body) = response.into_parts();
        let bytes = to_bytes(body, 32768).await.unwrap_or_default();
        let mut value:Value=serde_json::from_slice(&bytes).unwrap_or_else(|_|json!({"error":{"code":"invalid_request","message":parts.status.canonical_reason().unwrap_or("Request failed"),"retryable":parts.status.is_server_error()}}));
        if !value["error"].is_object() {
            value = json!({"error":{"code":"invalid_request","message":"Request failed","retryable":false}})
        }
        value["error"]["request_id"] = json!(id);
        response = Response::from_parts(parts, Body::from(value.to_string()));
        response.headers_mut().remove(header::CONTENT_LENGTH);
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
    }
    response
        .headers_mut()
        .insert("x-request-id", id.parse().unwrap());
    tracing::info!(request_id=%id,status=response.status().as_u16(),duration_ms=started.elapsed().as_millis(),"API request completed");
    response
}
