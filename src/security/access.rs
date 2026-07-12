use axum::{
    body::Body,
    extract::State,
    http::{Request, header::AUTHORIZATION},
    middleware::Next,
    response::Response,
};

use crate::{app::AppState, error::AppError, security::auth::authorize_header};

pub async fn require_protected_access(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    state
        .request_rate_limiter
        .check_request(request.headers(), &state.access_policy.rate_limit)
        .await?;

    let authorization = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok());

    authorize_header(
        state.access_policy.api_token.as_deref(),
        state.access_policy.api_auth_enabled,
        authorization,
    )?;

    Ok(next.run(request).await)
}
