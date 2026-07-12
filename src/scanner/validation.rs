use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tokio::net::lookup_host;
use url::Url;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct ValidatedTarget {
    pub url: Url,
    pub host: String,
    pub ip: String,
}

pub async fn validate_scan_target(raw_url: &str) -> Result<ValidatedTarget, AppError> {
    let url = parse_scan_url(raw_url)?;

    if !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::InvalidRequest(
            "URLs with embedded credentials are not allowed".to_string(),
        ));
    }

    let host = url
        .host_str()
        .ok_or_else(|| AppError::InvalidRequest("url host is missing".to_string()))?
        .to_ascii_lowercase();

    reject_blocked_hostname(&host)?;

    let port = url
        .port_or_known_default()
        .ok_or_else(|| AppError::InvalidRequest("could not determine target port".to_string()))?;

    let resolved = resolve_socket_addrs(&host, port).await?;

    if let Some(blocked) = resolved.iter().find(|address| is_blocked_ip(address.ip())) {
        return Err(AppError::InvalidRequest(format!(
            "target resolves to a blocked address: {}",
            blocked.ip()
        )));
    }

    let first_public_ip = resolved
        .first()
        .map(|address| address.ip().to_string())
        .ok_or_else(|| AppError::Internal("ip resolution returned no address".to_string()))?;

    Ok(ValidatedTarget {
        url,
        host,
        ip: first_public_ip,
    })
}

fn parse_scan_url(raw_url: &str) -> Result<Url, AppError> {
    let trimmed = raw_url.trim();

    if trimmed.is_empty() {
        return Err(AppError::InvalidRequest(
            "url must not be empty".to_string(),
        ));
    }

    let url = Url::parse(trimmed)
        .map_err(|error| AppError::InvalidRequest(format!("invalid url: {error}")))?;

    match url.scheme() {
        "http" | "https" => Ok(url),
        _ => Err(AppError::InvalidRequest(
            "only http and https URLs are supported".to_string(),
        )),
    }
}

fn reject_blocked_hostname(host: &str) -> Result<(), AppError> {
    if host == "localhost"
        || host.ends_with(".localhost")
        || host == "localhost.localdomain"
        || host == "metadata.google.internal"
    {
        return Err(AppError::InvalidRequest(format!(
            "blocked hostname: {host}"
        )));
    }

    Ok(())
}

async fn resolve_socket_addrs(host: &str, port: u16) -> Result<Vec<SocketAddr>, AppError> {
    let addresses = lookup_host((host, port))
        .await
        .map_err(|error| AppError::InvalidRequest(format!("dns resolution failed: {error}")))?;

    Ok(addresses.collect())
}

fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => is_blocked_ipv4(ipv4),
        IpAddr::V6(ipv6) => is_blocked_ipv6(ipv6),
    }
}

fn is_blocked_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();

    ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || octets == [169, 254, 169, 254]
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
}

fn is_blocked_ipv6(ip: Ipv6Addr) -> bool {
    let octets = ip.octets();

    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || ip.is_unicast_link_local()
        || is_unique_local(ip)
        || is_documentation_v6(octets)
        || is_deprecated_site_local(octets)
        || ip.to_ipv4_mapped().is_some_and(is_blocked_ipv4)
}

fn is_unique_local(ip: Ipv6Addr) -> bool {
    let first = ip.octets()[0];
    first == 0xfc || first == 0xfd
}

fn is_documentation_v6(octets: [u8; 16]) -> bool {
    octets[0] == 0x20 && octets[1] == 0x01 && octets[2] == 0x0d && octets[3] == 0xb8
}

fn is_deprecated_site_local(octets: [u8; 16]) -> bool {
    octets[0] == 0xfe && (octets[1] & 0xc0) == 0xc0
}

#[cfg(test)]
mod tests {
    use super::{is_blocked_ip, parse_scan_url, reject_blocked_hostname};
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    #[test]
    fn accepts_http_and_https_urls() {
        assert!(parse_scan_url("https://example.com").is_ok());
        assert!(parse_scan_url("http://example.com").is_ok());
    }

    #[test]
    fn rejects_non_http_schemes() {
        let error = parse_scan_url("ftp://example.com").unwrap_err();
        assert!(error.to_string().contains("only http and https"));
    }

    #[test]
    fn rejects_localhost_style_hostnames() {
        assert!(reject_blocked_hostname("localhost").is_err());
        assert!(reject_blocked_hostname("api.localhost").is_err());
        assert!(reject_blocked_hostname("metadata.google.internal").is_err());
        assert!(reject_blocked_hostname("example.com").is_ok());
    }

    #[test]
    fn blocks_private_and_metadata_ipv4_ranges() {
        assert!(is_blocked_ip(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))));
        assert!(is_blocked_ip(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 7))));
        assert!(is_blocked_ip(IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254))));
        assert!(is_blocked_ip(IpAddr::V4(Ipv4Addr::new(198, 18, 0, 1))));
        assert!(!is_blocked_ip(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))));
    }

    #[test]
    fn blocks_local_only_ipv6_ranges() {
        assert!(is_blocked_ip(IpAddr::V6(Ipv6Addr::LOCALHOST)));
        assert!(is_blocked_ip(IpAddr::V6(Ipv6Addr::UNSPECIFIED)));
        assert!(is_blocked_ip(IpAddr::V6("fc00::1".parse().unwrap())));
        assert!(is_blocked_ip(IpAddr::V6("fe80::1".parse().unwrap())));
        assert!(is_blocked_ip(IpAddr::V6("2001:db8::1".parse().unwrap())));
        assert!(!is_blocked_ip(IpAddr::V6(
            "2606:4700:4700::1111".parse().unwrap()
        )));
    }
}
