use tokio::process::Command;

use serde::Deserialize;

use crate::{
    config::NucleiConfig,
    domain::scan::{
        AuditLogEntry, AuditSeverity, FindingTone, MetricTone, ScanFinding, ScanMetric,
        ScanResponse, ScanTarget,
    },
    error::AppError,
    scanner::validation::ValidatedTarget,
};

#[derive(Clone)]
pub struct NucleiScanner {
    config: NucleiConfig,
}

impl NucleiScanner {
    pub fn new(config: NucleiConfig) -> Self {
        Self { config }
    }

    pub async fn scan(&self, target: &ValidatedTarget) -> Result<ScanResponse, AppError> {
        let args = build_docker_args(&self.config, target);
        let output = Command::new(&self.config.docker_binary)
            .args(&args)
            .output()
            .await
            .map_err(|error| AppError::ScannerCommand(error.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::ScannerCommand(format!(
                "nuclei docker run failed: {}",
                stderr.trim()
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        parse_nuclei_jsonl(&stdout, target, &self.config)
    }
}

fn build_docker_args(config: &NucleiConfig, target: &ValidatedTarget) -> Vec<String> {
    let mut args = vec![
        "run".to_string(),
        "--rm".to_string(),
        config.image.clone(),
        "-target".to_string(),
        target.url.to_string(),
        "-jsonl".to_string(),
        "-silent".to_string(),
        "-duc".to_string(),
        "-timeout".to_string(),
        config.timeout_secs.to_string(),
        "-rl".to_string(),
        config.rate_limit.to_string(),
        "-c".to_string(),
        config.concurrency.to_string(),
    ];

    if !config.severity_filter.is_empty() {
        args.push("-severity".to_string());
        args.push(config.severity_filter.join(","));
    }

    if let Some(templates_dir) = &config.templates_dir {
        args.push("-t".to_string());
        args.push(templates_dir.clone());
    }

    args
}

fn parse_nuclei_jsonl(
    stdout: &str,
    target: &ValidatedTarget,
    config: &NucleiConfig,
) -> Result<ScanResponse, AppError> {
    let events = parse_events(stdout)?;
    let findings = build_findings(&events);
    let metrics = build_metrics(&findings);
    let audit_entries = build_audit_entries(&events, &findings);

    Ok(ScanResponse {
        address: target.url.to_string(),
        target: ScanTarget {
            host: target.host.clone(),
            ip: target.ip.clone(),
        },
        tabs: vec![
            "Nuclei Scan".to_string(),
            "Template Findings".to_string(),
            "Execution Log".to_string(),
        ],
        active_tab: "Nuclei Scan".to_string(),
        metrics,
        findings,
        raw_headers: build_execution_log(config, stdout),
        audit_entries,
    })
}

fn parse_events(stdout: &str) -> Result<Vec<NucleiEvent>, AppError> {
    let mut events = Vec::new();

    for line in stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let event = serde_json::from_str::<NucleiEvent>(line).map_err(|error| {
            AppError::ScannerOutput(format!("invalid nuclei jsonl line: {error}"))
        })?;
        events.push(event);
    }

    Ok(events)
}

fn build_findings(events: &[NucleiEvent]) -> Vec<ScanFinding> {
    if events.is_empty() {
        return vec![ScanFinding {
            id: "nuclei-no-findings".to_string(),
            title: "NUCLEI SUMMARY".to_string(),
            value: "No matching templates".to_string(),
            description: "Nuclei finished without template matches for the current target."
                .to_string(),
            tone: FindingTone::Neutral,
            flagged: false,
        }];
    }

    events
        .iter()
        .enumerate()
        .map(|(index, event)| ScanFinding {
            id: event
                .template_id
                .clone()
                .unwrap_or_else(|| format!("nuclei-{index}")),
            title: event
                .info
                .as_ref()
                .and_then(|info| info.name.clone())
                .unwrap_or_else(|| {
                    event
                        .template_id
                        .clone()
                        .unwrap_or_else(|| "NUCLEI FINDING".to_string())
                }),
            value: event
                .matched_at
                .clone()
                .or_else(|| event.matcher_name.clone())
                .or_else(|| event.ip.clone())
                .unwrap_or_else(|| "match detected".to_string()),
            description: event
                .info
                .as_ref()
                .and_then(|info| info.description.clone())
                .unwrap_or_else(|| "Nuclei matched a template for this target.".to_string()),
            tone: map_finding_tone(event.severity()),
            flagged: matches!(event.severity(), Some("critical" | "high")),
        })
        .collect()
}

fn build_metrics(findings: &[ScanFinding]) -> Vec<ScanMetric> {
    let risky_matches = findings
        .iter()
        .filter(|finding| matches!(finding.tone, FindingTone::Critical | FindingTone::Warning))
        .count();

    vec![
        ScanMetric {
            label: "High Risks".to_string(),
            value: format!("{risky_matches:02}"),
            tone: MetricTone::Critical,
        },
        ScanMetric {
            label: "Templates Matched".to_string(),
            value: format!("{:02}", findings.len()),
            tone: MetricTone::Success,
        },
    ]
}

fn build_audit_entries(events: &[NucleiEvent], findings: &[ScanFinding]) -> Vec<AuditLogEntry> {
    findings
        .iter()
        .enumerate()
        .take(4)
        .map(|(index, finding)| {
            let event = events.get(index);
            let tags = event
                .and_then(|item| item.info.as_ref())
                .and_then(|info| info.tags.clone())
                .unwrap_or_else(|| vec!["nuclei".to_string(), "template".to_string()]);

            AuditLogEntry {
                id: format!("nuclei-audit-{index}"),
                severity: map_audit_severity(event.and_then(NucleiEvent::severity)),
                time: format!("T+0{}s", index + 1),
                title: finding.title.clone(),
                description: finding.description.clone(),
                tags,
            }
        })
        .collect()
}

fn build_execution_log(config: &NucleiConfig, stdout: &str) -> Vec<String> {
    let event_count = stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .count();

    let mut lines = vec![
        format!("Scanner: nuclei (docker image: {})", config.image),
        format!(
            "Configured severities: {}",
            config.severity_filter.join(", ")
        ),
        format!("Configured rate limit: {} req/s", config.rate_limit),
        format!("Configured concurrency: {}", config.concurrency),
        format!("Template matches: {event_count}"),
    ];

    if let Some(templates_dir) = &config.templates_dir {
        lines.push(format!("Templates directory: {templates_dir}"));
    }

    lines
}

fn map_finding_tone(severity: Option<&str>) -> FindingTone {
    match severity {
        Some("critical") | Some("high") => FindingTone::Critical,
        Some("medium") | Some("low") => FindingTone::Warning,
        _ => FindingTone::Neutral,
    }
}

fn map_audit_severity(severity: Option<&str>) -> AuditSeverity {
    match severity {
        Some("critical") => AuditSeverity::Critical,
        Some("high") => AuditSeverity::High,
        Some("medium") | Some("low") => AuditSeverity::Warning,
        _ => AuditSeverity::Info,
    }
}

#[derive(Debug, Deserialize)]
struct NucleiEvent {
    #[serde(rename = "template-id")]
    template_id: Option<String>,
    #[serde(rename = "matched-at")]
    matched_at: Option<String>,
    #[serde(rename = "matcher-name")]
    matcher_name: Option<String>,
    ip: Option<String>,
    info: Option<NucleiInfo>,
}

impl NucleiEvent {
    fn severity(&self) -> Option<&str> {
        self.info.as_ref().and_then(|info| info.severity.as_deref())
    }
}

#[derive(Debug, Deserialize)]
struct NucleiInfo {
    name: Option<String>,
    severity: Option<String>,
    description: Option<String>,
    tags: Option<Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::{build_docker_args, parse_nuclei_jsonl};
    use crate::{config::NucleiConfig, scanner::validation::ValidatedTarget};
    use url::Url;

    #[test]
    fn builds_expected_docker_command_args() {
        let config = sample_config();
        let target = sample_target();
        let args = build_docker_args(&config, &target);

        assert!(args.contains(&"run".to_string()));
        assert!(args.contains(&config.image));
        assert!(args.contains(&"-jsonl".to_string()));
        assert!(args.contains(&"-severity".to_string()));
        assert!(args.contains(&"critical,high".to_string()));
        assert!(args.contains(&"-t".to_string()));
        assert!(args.contains(&"/templates/custom".to_string()));
    }

    #[test]
    fn parses_nuclei_jsonl_into_scan_response() {
        let config = sample_config();
        let target = sample_target();
        let stdout = concat!(
            "{\"template-id\":\"cves/2024/example\",\"matched-at\":\"https://example.com\",\"info\":{\"name\":\"Demo Critical Finding\",\"severity\":\"critical\",\"description\":\"Critical template matched\",\"tags\":[\"cve\",\"nuclei\"]}}\n",
            "{\"template-id\":\"misconfig/example\",\"matcher-name\":\"header-check\",\"info\":{\"name\":\"Header Weakness\",\"severity\":\"medium\",\"description\":\"Header policy needs review\",\"tags\":[\"headers\"]}}\n"
        );

        let response = parse_nuclei_jsonl(stdout, &target, &config).unwrap();

        assert_eq!(response.active_tab, "Nuclei Scan");
        assert_eq!(response.findings.len(), 2);
        assert_eq!(response.metrics[0].value, "02");
        assert_eq!(response.audit_entries.len(), 2);
        assert!(response.raw_headers[0].contains("nuclei"));
    }

    fn sample_config() -> NucleiConfig {
        NucleiConfig {
            enabled: true,
            docker_binary: "docker".to_string(),
            image: "projectdiscovery/nuclei:latest".to_string(),
            timeout_secs: 30,
            rate_limit: 10,
            concurrency: 5,
            severity_filter: vec!["critical".to_string(), "high".to_string()],
            templates_dir: Some("/templates/custom".to_string()),
        }
    }

    fn sample_target() -> ValidatedTarget {
        ValidatedTarget {
            url: Url::parse("https://example.com").unwrap(),
            host: "example.com".to_string(),
            ip: "93.184.216.34".to_string(),
        }
    }
}
