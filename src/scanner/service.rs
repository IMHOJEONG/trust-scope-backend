use std::time::Duration;

use reqwest::{Client, redirect::Policy};
use tracing::instrument;

use crate::{
    domain::scan::{ScanResponse, ScanTarget},
    error::AppError,
    scanner::{
        rules,
        validation::{ValidatedTarget, validate_scan_target},
    },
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
            .redirect(Policy::none())
            .use_rustls_tls()
            .build()
            .map_err(|error| AppError::ClientBuild(error.to_string()))?;

        Ok(Self { client })
    }

    #[instrument(skip(self))]
    pub async fn scan(&self, raw_url: &str) -> Result<ScanResponse, AppError> {
        let target = validate_scan_target(raw_url).await?;

        let response = self
            .client
            .get(target.url.clone())
            .send()
            .await
            .map_err(|error| AppError::UpstreamRequest(error.to_string()))?;

        let status = response.status();
        let headers = response.headers().clone();
        let analysis = rules::analyze_headers(&headers);
        let metrics = rules::build_metrics(&analysis);
        let findings = analysis.findings;
        let audit_entries = rules::build_audit_entries(&findings);

        Ok(build_scan_response(
            target,
            status,
            headers,
            metrics,
            findings,
            audit_entries,
        ))
    }
}

fn build_scan_response(
    target: ValidatedTarget,
    status: reqwest::StatusCode,
    headers: reqwest::header::HeaderMap,
    metrics: Vec<crate::domain::scan::ScanMetric>,
    findings: Vec<crate::domain::scan::ScanFinding>,
    audit_entries: Vec<crate::domain::scan::AuditLogEntry>,
) -> ScanResponse {
    ScanResponse {
        address: target.url.to_string(),
        target: ScanTarget {
            host: target.host,
            ip: target.ip,
        },
        tabs: rules::default_tabs(),
        active_tab: "CORS Scan".to_string(),
        metrics,
        findings,
        raw_headers: rules::collect_raw_headers(status, &headers),
        audit_entries,
    }
}
