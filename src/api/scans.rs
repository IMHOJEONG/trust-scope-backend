use axum::{Json, Router, extract::State, routing::post};

use crate::{
    app::AppState,
    domain::scan::{ScanRequest, ScanResponse},
    error::AppError,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/scans", post(create_scan))
}

async fn create_scan(
    State(state): State<AppState>,
    Json(request): Json<ScanRequest>,
) -> Result<Json<ScanResponse>, AppError> {
    let result = state.scanner.scan(&request.url).await?;
    Ok(Json(result))
}
