use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::http::HeaderMap;
use tokio::sync::Mutex;

use crate::{config::RateLimitPolicy, error::AppError};

#[derive(Clone, Default)]
pub struct RequestRateLimiter {
    windows: Arc<Mutex<HashMap<String, ClientWindow>>>,
}

#[derive(Debug, Clone)]
struct ClientWindow {
    started_at: Instant,
    requests: u32,
}

impl RequestRateLimiter {
    pub async fn check_request(
        &self,
        headers: &HeaderMap,
        policy: &RateLimitPolicy,
    ) -> Result<(), AppError> {
        if !policy.enabled {
            return Ok(());
        }

        let client_key = client_identifier(headers, policy);
        let mut windows = self.windows.lock().await;
        consume_request(&mut windows, &client_key, policy, Instant::now())
    }
}

pub(crate) fn client_identifier(headers: &HeaderMap, policy: &RateLimitPolicy) -> String {
    if policy.trust_proxy_headers {
        if let Some(value) = header_value(headers, "x-forwarded-for") {
            if let Some(first) = value.split(',').next() {
                let candidate = first.trim();
                if !candidate.is_empty() {
                    return format!("ip:{candidate}");
                }
            }
        }

        if let Some(value) = header_value(headers, "x-real-ip") {
            let candidate = value.trim();
            if !candidate.is_empty() {
                return format!("ip:{candidate}");
            }
        }
    }

    "anonymous".to_string()
}

fn header_value<'a>(headers: &'a HeaderMap, key: &str) -> Option<&'a str> {
    headers.get(key).and_then(|value| value.to_str().ok())
}

fn consume_request(
    windows: &mut HashMap<String, ClientWindow>,
    client_key: &str,
    policy: &RateLimitPolicy,
    now: Instant,
) -> Result<(), AppError> {
    if !policy.enabled {
        return Ok(());
    }

    let window = Duration::from_secs(policy.window_secs);
    let entry = windows
        .entry(client_key.to_string())
        .or_insert_with(|| ClientWindow {
            started_at: now,
            requests: 0,
        });

    if now.duration_since(entry.started_at) >= window {
        entry.started_at = now;
        entry.requests = 0;
    }

    if entry.requests >= policy.max_requests {
        return Err(AppError::TooManyRequests(format!(
            "rate limit exceeded: more than {} requests in {} seconds",
            policy.max_requests, policy.window_secs
        )));
    }

    entry.requests += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashMap,
        time::{Duration, Instant},
    };

    use axum::http::{HeaderMap, HeaderValue};

    use super::{client_identifier, consume_request};
    use crate::config::RateLimitPolicy;

    #[test]
    fn prefers_forwarded_ip_when_proxy_headers_are_trusted() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.7, 10.0.0.1"),
        );

        let policy = RateLimitPolicy {
            enabled: true,
            max_requests: 10,
            window_secs: 60,
            trust_proxy_headers: true,
        };

        assert_eq!(client_identifier(&headers, &policy), "ip:203.0.113.7");
    }

    #[test]
    fn falls_back_to_anonymous_when_proxy_headers_are_disabled() {
        let mut headers = HeaderMap::new();
        headers.insert("x-real-ip", HeaderValue::from_static("203.0.113.7"));

        let policy = RateLimitPolicy {
            enabled: true,
            max_requests: 10,
            window_secs: 60,
            trust_proxy_headers: false,
        };

        assert_eq!(client_identifier(&headers, &policy), "anonymous");
    }

    #[test]
    fn blocks_after_limit_is_reached_within_same_window() {
        let policy = RateLimitPolicy {
            enabled: true,
            max_requests: 2,
            window_secs: 60,
            trust_proxy_headers: true,
        };
        let mut windows = HashMap::new();
        let now = Instant::now();

        assert!(consume_request(&mut windows, "ip:203.0.113.7", &policy, now).is_ok());
        assert!(consume_request(&mut windows, "ip:203.0.113.7", &policy, now).is_ok());

        let error = consume_request(&mut windows, "ip:203.0.113.7", &policy, now).unwrap_err();
        assert!(error.to_string().contains("rate limit exceeded"));
    }

    #[test]
    fn resets_counter_after_window_expires() {
        let policy = RateLimitPolicy {
            enabled: true,
            max_requests: 1,
            window_secs: 60,
            trust_proxy_headers: true,
        };
        let mut windows = HashMap::new();
        let now = Instant::now();

        assert!(consume_request(&mut windows, "ip:203.0.113.7", &policy, now).is_ok());
        assert!(
            consume_request(
                &mut windows,
                "ip:203.0.113.7",
                &policy,
                now + Duration::from_secs(61)
            )
            .is_ok()
        );
    }
}
