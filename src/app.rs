use axum::{
    Router,
    http::{HeaderValue, Method},
    middleware,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use url::Url;

use crate::{
    api,
    config::{AccessPolicy, AppConfig},
    error::AppError,
    scanner::service::SecurityScanner,
    security::{access::require_protected_access, rate_limit::RequestRateLimiter},
};

#[derive(Clone)]
pub struct AppState {
    pub scanner: SecurityScanner,
    pub access_policy: AccessPolicy,
    pub request_rate_limiter: RequestRateLimiter,
}

pub fn build_router(config: &AppConfig) -> Result<Router, AppError> {
    let scanner = SecurityScanner::new(config)?;
    let cors = build_cors_layer(&config.access_policy)?;

    let state = AppState {
        scanner,
        access_policy: config.access_policy.clone(),
        request_rate_limiter: RequestRateLimiter::default(),
    };

    let protected_router = api::protected_router().route_layer(middleware::from_fn_with_state(
        state.clone(),
        require_protected_access,
    ));

    Ok(api::public_router()
        .merge(protected_router)
        .with_state(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http()))
}

fn build_cors_layer(access_policy: &AccessPolicy) -> Result<CorsLayer, AppError> {
    let layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
        ]);

    if access_policy.allowed_origins.is_empty() {
        return Ok(layer);
    }

    let origins = access_policy
        .allowed_origins
        .iter()
        .map(|origin| validate_origin(origin))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(layer.allow_origin(AllowOrigin::list(origins)))
}

fn validate_origin(origin: &str) -> Result<HeaderValue, AppError> {
    let url = Url::parse(origin).map_err(|error| {
        AppError::InvalidRequest(format!("invalid ALLOWED_ORIGINS value `{origin}`: {error}"))
    })?;

    match url.scheme() {
        "http" | "https" => {}
        _ => {
            return Err(AppError::InvalidRequest(format!(
                "invalid ALLOWED_ORIGINS value `{origin}`: only http and https origins are allowed"
            )));
        }
    }

    if url.host_str().is_none() {
        return Err(AppError::InvalidRequest(format!(
            "invalid ALLOWED_ORIGINS value `{origin}`: host is required"
        )));
    }

    if url.query().is_some() || url.fragment().is_some() {
        return Err(AppError::InvalidRequest(format!(
            "invalid ALLOWED_ORIGINS value `{origin}`: query and fragment are not allowed"
        )));
    }

    if url.path() != "/" && !url.path().is_empty() {
        return Err(AppError::InvalidRequest(format!(
            "invalid ALLOWED_ORIGINS value `{origin}`: path is not allowed"
        )));
    }

    let normalized = origin.trim_end_matches('/');
    HeaderValue::from_str(normalized).map_err(|error| {
        AppError::InvalidRequest(format!("invalid ALLOWED_ORIGINS value `{origin}`: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use super::{build_cors_layer, validate_origin};
    use crate::config::{AccessPolicy, RateLimitPolicy};

    fn sample_rate_limit() -> RateLimitPolicy {
        RateLimitPolicy {
            enabled: true,
            max_requests: 10,
            window_secs: 60,
            trust_proxy_headers: true,
        }
    }

    #[test]
    fn builds_cors_layer_with_empty_origin_list() {
        let policy = AccessPolicy {
            api_auth_enabled: false,
            api_token: None,
            allowed_origins: vec![],
            rate_limit: sample_rate_limit(),
        };

        let layer = build_cors_layer(&policy);
        assert!(layer.is_ok());
    }

    #[test]
    fn rejects_invalid_origin_values() {
        let policy = AccessPolicy {
            api_auth_enabled: false,
            api_token: None,
            allowed_origins: vec!["not a valid origin".to_string()],
            rate_limit: sample_rate_limit(),
        };

        let error = build_cors_layer(&policy).unwrap_err();
        assert!(error.to_string().contains("invalid ALLOWED_ORIGINS"));
    }

    #[test]
    fn rejects_origin_with_path() {
        let error = validate_origin("https://app.example.com/path").unwrap_err();
        assert!(error.to_string().contains("path is not allowed"));
    }

    #[test]
    fn accepts_plain_origin() {
        assert!(validate_origin("https://app.example.com").is_ok());
        assert!(validate_origin("https://app.example.com/").is_ok());
    }
}
