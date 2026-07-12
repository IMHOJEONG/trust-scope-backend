use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub service: String,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct ScanRequest {
    pub url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResponse {
    pub address: String,
    pub target: ScanTarget,
    pub tabs: Vec<String>,
    pub active_tab: String,
    pub metrics: Vec<ScanMetric>,
    pub findings: Vec<ScanFinding>,
    pub raw_headers: Vec<String>,
    pub audit_entries: Vec<AuditLogEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanTarget {
    pub host: String,
    pub ip: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MetricTone {
    Critical,
    Success,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanMetric {
    pub label: String,
    pub value: String,
    pub tone: MetricTone,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum FindingTone {
    Critical,
    Warning,
    Neutral,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScanFinding {
    pub id: String,
    pub title: String,
    pub value: String,
    pub description: String,
    pub tone: FindingTone,
    pub flagged: bool,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum AuditSeverity {
    Critical,
    High,
    Warning,
    Info,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEntry {
    pub id: String,
    pub severity: AuditSeverity,
    pub time: String,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
}

#[derive(Debug)]
pub struct HeaderAnalysis {
    pub findings: Vec<ScanFinding>,
    pub passed_checks: usize,
}
