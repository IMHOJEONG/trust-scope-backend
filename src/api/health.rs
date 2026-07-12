use axum::{Json, Router, routing::get};

use crate::domain::scan::HealthResponse;

pub fn router() -> Router<crate::app::AppState> {
    Router::new().route("/health", get(health_check))
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        service: "trust-scope-scanner".to_string(),
        status: "ok".to_string(),
    })
}
