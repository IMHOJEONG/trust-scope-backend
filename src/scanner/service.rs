use std::time::Duration;

use reqwest::Client;
use tokio::net::lookup_host;
use tracing::instrument;
use url::Url;

use crate::{
    domain::scan::{ScanResponse, ScanTarget},
    error::AppError,
    scanner::rules,
};

#[derive(Clone)]
pub struct SecurityScanner {
    client: Client,
}

impl SecurityScanner {
    pub fn new(request_timeout_secs: u64, user_agent: String) -> Result<Self, AppError> {
        let client = Client::builder()
            .user_agent(user_agent)
            .connect_timeout(Duration::from_secs(request_timeout_secs))
            .timeout(Duration::from_secs(request_timeout_secs))
            .use_rustls_tls()
            .build()
            .map_err(|error| AppError::ClientBuild(error.to_string()))?;

        Ok(Self { client })
    }

    #[instrument(skip(self))]
    pub async fn scan(&self, raw_url: &str) -> Result<ScanResponse, AppError> {
        let url = parse_scan_url(raw_url)?;
        let host = url
            .host_str()
            .ok_or_else(|| AppError::InvalidRequest("url host is missing".to_string()))?;
        let ip = resolve_ip(host).await.unwrap_or_else(|_| "-".to_string());

        let response = self
            .client
            .get(url.clone())
            .send()
            .await
            .map_err(|error| AppError::UpstreamRequest(error.to_string()))?;

        let status = response.status();
        let headers = response.headers().clone();
        let analysis = rules::analyze_headers(&headers);
        let metrics = rules::build_metrics(&analysis);
        let findings = analysis.findings;
        let audit_entries = rules::build_audit_entries(&findings);

        Ok(ScanResponse {
            address: url.to_string(),
            target: ScanTarget {
                host: host.to_string(),
                ip,
            },
            tabs: rules::default_tabs(),
            active_tab: "CORS Scan".to_string(),
            metrics,
            findings,
            raw_headers: rules::collect_raw_headers(status, &headers),
            audit_entries,
        })
    }
}

fn parse_scan_url(raw_url: &str) -> Result<Url, AppError> {
    let url = Url::parse(raw_url)
        .map_err(|error| AppError::InvalidRequest(format!("invalid url: {error}")))?;

    match url.scheme() {
        "http" | "https" => Ok(url),
        _ => Err(AppError::InvalidRequest(
            "only http and https URLs are supported".to_string(),
        )),
    }
}

async fn resolve_ip(host: &str) -> Result<String, AppError> {
    let mut addresses = lookup_host((host, 443))
        .await
        .map_err(|error| AppError::Internal(error.to_string()))?;

    addresses
        .next()
        .map(|address| address.ip().to_string())
        .ok_or_else(|| AppError::Internal("ip resolution returned no address".to_string()))
}
