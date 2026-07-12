use crate::error::AppError;

pub(crate) fn authorize_header(
    expected_token: Option<&str>,
    auth_enabled: bool,
    authorization: Option<&str>,
) -> Result<(), AppError> {
    if !auth_enabled {
        return Ok(());
    }

    let expected_token = expected_token.ok_or_else(|| {
        AppError::Internal("api auth is enabled but SCANNER_API_TOKEN is missing".to_string())
    })?;

    let authorization = authorization
        .ok_or_else(|| AppError::Unauthorized("missing Authorization header".to_string()))?;

    let token = extract_bearer_token(authorization)
        .ok_or_else(|| AppError::Unauthorized("invalid bearer token format".to_string()))?;

    if token != expected_token {
        return Err(AppError::Unauthorized("invalid bearer token".to_string()));
    }

    Ok(())
}

fn extract_bearer_token(header: &str) -> Option<&str> {
    let (scheme, token) = header.split_once(' ')?;

    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }

    let token = token.trim();
    if token.is_empty() {
        return None;
    }

    Some(token)
}

#[cfg(test)]
mod tests {
    use super::{authorize_header, extract_bearer_token};

    #[test]
    fn extracts_bearer_token_from_header() {
        assert_eq!(
            extract_bearer_token("Bearer secret-token"),
            Some("secret-token")
        );
        assert_eq!(
            extract_bearer_token("bearer another-token"),
            Some("another-token")
        );
    }

    #[test]
    fn rejects_non_bearer_authorization_formats() {
        assert_eq!(extract_bearer_token("Basic abc123"), None);
        assert_eq!(extract_bearer_token("Bearer"), None);
        assert_eq!(extract_bearer_token("Bearer   "), None);
    }

    #[test]
    fn authorization_passes_when_auth_is_disabled() {
        assert!(authorize_header(None, false, None).is_ok());
    }

    #[test]
    fn authorization_requires_header_when_enabled() {
        let error = authorize_header(Some("secret"), true, None).unwrap_err();
        assert!(error.to_string().contains("missing Authorization header"));
    }

    #[test]
    fn authorization_rejects_wrong_token() {
        let error = authorize_header(Some("secret"), true, Some("Bearer wrong")).unwrap_err();
        assert!(error.to_string().contains("invalid bearer token"));
    }

    #[test]
    fn authorization_accepts_matching_token() {
        assert!(authorize_header(Some("secret"), true, Some("Bearer secret")).is_ok());
    }
}
