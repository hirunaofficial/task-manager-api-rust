use axum::{response::Json};
use chrono::Utc;
use crate::models::HealthResponse;

// Health check endpoint
pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        timestamp: Utc::now(),
    })
}
