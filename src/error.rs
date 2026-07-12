use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("too many requests: {0}")]
    TooManyRequests(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("http client setup failed: {0}")]
    ClientBuild(String),
    #[error("upstream request failed: {0}")]
    UpstreamRequest(String),
    #[error("scanner command failed: {0}")]
    ScannerCommand(String),
    #[error("scanner output parsing failed: {0}")]
    ScannerOutput(String),
    #[error("internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::InvalidRequest(_) => StatusCode::BAD_REQUEST,
            Self::UpstreamRequest(_) | Self::ScannerCommand(_) | Self::ScannerOutput(_) => {
                StatusCode::BAD_GATEWAY
            }
            Self::ClientBuild(_) | Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (
            status,
            Json(ErrorBody {
                error: self.to_string(),
            }),
        )
            .into_response()
    }
}
