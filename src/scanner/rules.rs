use reqwest::{
    StatusCode,
    header::{
        ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_ORIGIN, CONTENT_SECURITY_POLICY,
        HeaderMap, HeaderName, STRICT_TRANSPORT_SECURITY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
    },
};

use crate::domain::scan::{
    AuditLogEntry, AuditSeverity, FindingTone, HeaderAnalysis, MetricTone, ScanFinding, ScanMetric,
};

const REFERRER_POLICY: &str = "referrer-policy";

pub fn default_tabs() -> Vec<String> {
    vec![
        "CORS Scan".to_string(),
        "Security Headers".to_string(),
        "TLS/SSL".to_string(),
    ]
}

pub fn analyze_headers(headers: &HeaderMap) -> HeaderAnalysis {
    let mut findings = Vec::new();
    let mut passed_checks = 0;

    match header_value(headers, &ACCESS_CONTROL_ALLOW_ORIGIN) {
		Some(value) if value == "*" => findings.push(ScanFinding {
			id: "allow-origin-wildcard".to_string(),
			title: "ACCESS-CONTROL-ALLOW-ORIGIN".to_string(),
			value: value.to_string(),
			description:
				"Wildcard origins allow any site to call the endpoint. This can widen data exposure."
					.to_string(),
			tone: FindingTone::Critical,
			flagged: true,
		}),
		Some(_) => passed_checks += 1,
		None => findings.push(ScanFinding {
			id: "allow-origin-missing".to_string(),
			title: "ACCESS-CONTROL-ALLOW-ORIGIN".to_string(),
			value: "missing".to_string(),
			description: "The header is missing, so cross-origin policy is unclear.".to_string(),
			tone: FindingTone::Warning,
			flagged: false,
		}),
	}

    let allow_origin = header_value(headers, &ACCESS_CONTROL_ALLOW_ORIGIN);
    let allow_credentials = header_value(headers, &ACCESS_CONTROL_ALLOW_CREDENTIALS);
    if matches!(allow_origin, Some("*")) && matches!(allow_credentials, Some("true")) {
        findings.push(ScanFinding {
			id: "credentials-with-wildcard".to_string(),
			title: "ACCESS-CONTROL-ALLOW-CREDENTIALS".to_string(),
			value: "true".to_string(),
			description:
				"Credentials combined with wildcard origin are rejected by browsers and indicate risky policy setup."
					.to_string(),
			tone: FindingTone::Critical,
			flagged: true,
		});
    } else {
        passed_checks += 1;
    }

    if header_value(headers, &CONTENT_SECURITY_POLICY).is_some() {
        passed_checks += 1;
    } else {
        findings.push(ScanFinding {
            id: "csp-missing".to_string(),
            title: "CONTENT-SECURITY-POLICY".to_string(),
            value: "missing".to_string(),
            description: "The response does not define a CSP header, so XSS protection is weaker."
                .to_string(),
            tone: FindingTone::Critical,
            flagged: true,
        });
    }

    if header_value(headers, &STRICT_TRANSPORT_SECURITY).is_some() {
        passed_checks += 1;
    } else {
        findings.push(ScanFinding {
            id: "hsts-missing".to_string(),
            title: "STRICT-TRANSPORT-SECURITY".to_string(),
            value: "missing".to_string(),
            description:
                "The HSTS header is missing, so browsers may not enforce HTTPS on later visits."
                    .to_string(),
            tone: FindingTone::Warning,
            flagged: false,
        });
    }

    if header_value(headers, &X_FRAME_OPTIONS).is_some() {
        passed_checks += 1;
    } else {
        findings.push(ScanFinding {
            id: "xfo-missing".to_string(),
            title: "X-FRAME-OPTIONS".to_string(),
            value: "missing".to_string(),
            description:
                "The response is missing frame protection, which can increase clickjacking risk."
                    .to_string(),
            tone: FindingTone::Warning,
            flagged: false,
        });
    }

    if header_value(headers, &X_CONTENT_TYPE_OPTIONS).is_some() {
        passed_checks += 1;
    } else {
        findings.push(ScanFinding {
            id: "xcto-missing".to_string(),
            title: "X-CONTENT-TYPE-OPTIONS".to_string(),
            value: "missing".to_string(),
            description: "The browser may MIME-sniff content because nosniff protection is absent."
                .to_string(),
            tone: FindingTone::Warning,
            flagged: false,
        });
    }

    if headers.contains_key(REFERRER_POLICY) {
        passed_checks += 1;
    } else {
        findings.push(ScanFinding {
            id: "referrer-policy-missing".to_string(),
            title: "REFERRER-POLICY".to_string(),
            value: "missing".to_string(),
            description:
                "The response does not control referrer sharing, so upstream leakage may be higher."
                    .to_string(),
            tone: FindingTone::Neutral,
            flagged: false,
        });
    }

    HeaderAnalysis {
        findings: ensure_findings(findings),
        passed_checks,
    }
}

pub fn build_metrics(analysis: &HeaderAnalysis) -> Vec<ScanMetric> {
    let high_risks = analysis
        .findings
        .iter()
        .filter(|finding| matches!(finding.tone, FindingTone::Critical | FindingTone::Warning))
        .count();

    vec![
        ScanMetric {
            label: "High Risks".to_string(),
            value: format!("{high_risks:02}"),
            tone: MetricTone::Critical,
        },
        ScanMetric {
            label: "Checks Passed".to_string(),
            value: format!("{:02}", analysis.passed_checks),
            tone: MetricTone::Success,
        },
    ]
}

pub fn build_audit_entries(findings: &[ScanFinding]) -> Vec<AuditLogEntry> {
    findings
        .iter()
        .take(4)
        .enumerate()
        .map(|(index, finding)| AuditLogEntry {
            id: format!("audit-{}", finding.id),
            severity: match finding.tone {
                FindingTone::Critical => AuditSeverity::Critical,
                FindingTone::Warning => AuditSeverity::Warning,
                FindingTone::Neutral => AuditSeverity::Info,
            },
            time: format!("T+0{}s", index + 1),
            title: finding.title.clone(),
            description: finding.description.clone(),
            tags: vec!["headers".to_string(), "scanner".to_string()],
        })
        .collect()
}

pub fn collect_raw_headers(status: StatusCode, headers: &HeaderMap) -> Vec<String> {
    let mut lines = vec![format!(
        "HTTP/1.1 {} {}",
        status.as_u16(),
        status.canonical_reason().unwrap_or("UNKNOWN")
    )];

    for (name, value) in headers {
        let rendered = value.to_str().unwrap_or("<binary>");
        lines.push(format!("{}: {}", name.as_str(), rendered));
    }

    lines
}

fn ensure_findings(mut findings: Vec<ScanFinding>) -> Vec<ScanFinding> {
    if findings.is_empty() {
        findings.push(ScanFinding {
			id: "no-major-issues".to_string(),
			title: "SCAN SUMMARY".to_string(),
			value: "No major misconfiguration detected".to_string(),
			description:
				"The basic header rules passed for this request. Deeper scanning can still reveal issues."
					.to_string(),
			tone: FindingTone::Neutral,
			flagged: false,
		});
    }

    findings
}

fn header_value<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}
