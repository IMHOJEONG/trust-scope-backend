use axum::Router;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{api, config::AppConfig, error::AppError, scanner::service::SecurityScanner};

#[derive(Clone)]
pub struct AppState {
    pub scanner: SecurityScanner,
}

pub fn build_router(config: &AppConfig) -> Result<Router, AppError> {
    let scanner = SecurityScanner::new(
        config.request_timeout_secs,
        config.scanner_user_agent.clone(),
    )?;

    Ok(api::router()
        .with_state(AppState { scanner })
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http()))
}
