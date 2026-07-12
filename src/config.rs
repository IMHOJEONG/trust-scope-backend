use std::env;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub request_timeout_secs: u64,
    pub scanner_user_agent: String,
    pub scanner_backend: ScannerBackend,
    pub nuclei: NucleiConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScannerBackend {
    Internal,
    Nuclei,
}

#[derive(Debug, Clone)]
pub struct NucleiConfig {
    pub enabled: bool,
    pub docker_binary: String,
    pub image: String,
    pub timeout_secs: u64,
    pub rate_limit: u32,
    pub concurrency: u16,
    pub severity_filter: Vec<String>,
    pub templates_dir: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: resolve_port(
                env::var("PORT").ok().as_deref(),
                env::var("APP_PORT").ok().as_deref(),
                4001,
            ),
            request_timeout_secs: parse_env_u64("REQUEST_TIMEOUT_SECS", 10),
            scanner_user_agent: env::var("SCANNER_USER_AGENT")
                .unwrap_or_else(|_| "TrustScopeScanner/0.1".to_string()),
            scanner_backend: ScannerBackend::from_env_value(
                &env::var("SCANNER_BACKEND").unwrap_or_else(|_| "internal".to_string()),
            )
            .unwrap_or(ScannerBackend::Internal),
            nuclei: NucleiConfig::from_env(),
        }
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn validate(&self) -> Result<(), AppError> {
        if self.scanner_backend == ScannerBackend::Nuclei && !self.nuclei.enabled {
            return Err(AppError::InvalidRequest(
                "SCANNER_BACKEND is set to nuclei, but NUCLEI_ENABLED is false".to_string(),
            ));
        }

        Ok(())
    }
}

impl ScannerBackend {
    pub fn from_env_value(value: &str) -> Result<Self, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "internal" => Ok(Self::Internal),
            "nuclei" => Ok(Self::Nuclei),
            other => Err(AppError::InvalidRequest(format!(
                "unsupported scanner backend: {other}"
            ))),
        }
    }
}

impl NucleiConfig {
    pub fn from_env() -> Self {
        Self {
            enabled: parse_env_bool("NUCLEI_ENABLED", false),
            docker_binary: env::var("NUCLEI_DOCKER_BIN").unwrap_or_else(|_| "docker".to_string()),
            image: env::var("NUCLEI_IMAGE")
                .unwrap_or_else(|_| "projectdiscovery/nuclei:latest".to_string()),
            timeout_secs: parse_env_u64("NUCLEI_TIMEOUT_SECS", 30),
            rate_limit: parse_env_u32("NUCLEI_RATE_LIMIT", 10),
            concurrency: parse_env_u16("NUCLEI_CONCURRENCY", 5),
            severity_filter: parse_csv_env(
                "NUCLEI_SEVERITIES",
                &["critical", "high", "medium", "low", "info"],
            ),
            templates_dir: env::var("NUCLEI_TEMPLATES_DIR")
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
        }
    }
}

fn resolve_port(port_value: Option<&str>, app_port_value: Option<&str>, default: u16) -> u16 {
    port_value
        .and_then(parse_u16)
        .or_else(|| app_port_value.and_then(parse_u16))
        .unwrap_or(default)
}

fn parse_env_u16(key: &str, default: u16) -> u16 {
    env::var(key)
        .ok()
        .and_then(|value| parse_u16(&value))
        .unwrap_or(default)
}

fn parse_env_u32(key: &str, default: u32) -> u32 {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(default)
}

fn parse_env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(default)
}

fn parse_env_bool(key: &str, default: bool) -> bool {
    env::var(key)
        .ok()
        .map(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(default)
}

fn parse_csv_env(key: &str, default: &[&str]) -> Vec<String> {
    env::var(key)
        .ok()
        .map(|value| parse_csv_values(&value))
        .filter(|values| !values.is_empty())
        .unwrap_or_else(|| default.iter().map(|value| value.to_string()).collect())
}

fn parse_csv_values(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|segment| segment.trim().to_ascii_lowercase())
        .filter(|segment| !segment.is_empty())
        .collect()
}

fn parse_u16(value: &str) -> Option<u16> {
    value.trim().parse::<u16>().ok()
}

#[cfg(test)]
mod tests {
    use super::{ScannerBackend, parse_csv_values, resolve_port};

    #[test]
    fn parses_known_scanner_backends() {
        assert_eq!(
            ScannerBackend::from_env_value("internal").unwrap(),
            ScannerBackend::Internal
        );
        assert_eq!(
            ScannerBackend::from_env_value("NuClEi").unwrap(),
            ScannerBackend::Nuclei
        );
    }

    #[test]
    fn rejects_unknown_scanner_backends() {
        let error = ScannerBackend::from_env_value("zap").unwrap_err();
        assert!(error.to_string().contains("unsupported scanner backend"));
    }

    #[test]
    fn parses_csv_values_for_severity_lists() {
        assert_eq!(
            parse_csv_values("critical, high,medium"),
            vec!["critical", "high", "medium"]
        );
    }

    #[test]
    fn prefers_platform_port_over_app_port() {
        assert_eq!(resolve_port(Some("8080"), Some("4001"), 3000), 8080);
        assert_eq!(resolve_port(None, Some("4001"), 3000), 4001);
        assert_eq!(resolve_port(None, None, 3000), 3000);
    }
}
