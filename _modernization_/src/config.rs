//! Where the server listens: `--urls`, then ASPNETCORE_URLS, then the old launch profiles' addresses.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

pub const DEFAULT_URLS: &str = "http://localhost:5127;https://localhost:7290";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listen {
    pub url: String,
    pub https: bool,
    pub addrs: Vec<SocketAddr>,
}

pub fn urls_setting(args: &[String], env: Option<String>) -> String {
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if let Some(v) = arg.strip_prefix("--urls=") {
            return v.to_string();
        }
        if arg == "--urls" {
            if let Some(v) = it.next() {
                return v.clone();
            }
        }
    }
    env.filter(|v| !v.trim().is_empty()).unwrap_or_else(|| DEFAULT_URLS.to_string())
}

pub fn parse_urls(setting: &str) -> Result<Vec<Listen>, String> {
    setting.split(';').map(str::trim).filter(|u| !u.is_empty()).map(parse_url).collect()
}

fn parse_url(url: &str) -> Result<Listen, String> {
    let (scheme, rest) = url.split_once("://").ok_or_else(|| format!("not a URL: {url}"))?;
    let https = match scheme.to_ascii_lowercase().as_str() {
        "http" => false,
        "https" => true,
        _ => return Err(format!("unsupported scheme in {url}")),
    };
    let authority = rest.split('/').next().unwrap_or("");
    let (host, port) = if authority.ends_with(']') || !authority.contains(':') {
        (authority, if https { 443 } else { 80 })
    } else {
        let (h, p) = authority.rsplit_once(':').expect("has a colon");
        (h, p.parse::<u16>().map_err(|_| format!("bad port in {url}"))?)
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let addrs = match host.to_ascii_lowercase().as_str() {
        "localhost" => vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port)), SocketAddr::from((Ipv6Addr::LOCALHOST, port))],
        "*" | "+" | "0.0.0.0" => vec![SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))],
        other => vec![SocketAddr::new(other.parse::<IpAddr>().map_err(|_| format!("cannot listen on host {host}"))?, port)],
    };
    Ok(Listen { url: url.to_string(), https, addrs })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_old_ports() {
        let listens = parse_urls(&urls_setting(&[], None)).unwrap();
        assert_eq!(listens.len(), 2);
        assert!(!listens[0].https && listens[0].addrs[0].port() == 5127);
        assert!(listens[1].https && listens[1].addrs[0].port() == 7290);
    }

    #[test]
    fn command_line_beats_environment() {
        let args = vec!["--urls".to_string(), "http://127.0.0.1:6000".to_string()];
        assert_eq!(urls_setting(&args, Some("http://localhost:1".into())), "http://127.0.0.1:6000");
        assert_eq!(urls_setting(&[], Some("http://localhost:1".into())), "http://localhost:1");
    }

    #[test]
    fn localhost_is_both_loopbacks() {
        let l = parse_urls("http://localhost:5127").unwrap();
        assert_eq!(l[0].addrs, vec![SocketAddr::from((Ipv4Addr::LOCALHOST, 5127)), SocketAddr::from((Ipv6Addr::LOCALHOST, 5127))]);
    }

    #[test]
    fn bad_url_is_an_error() {
        assert!(parse_urls("ftp://localhost:1").is_err());
        assert!(parse_urls("http://localhost:notaport").is_err());
    }
}
