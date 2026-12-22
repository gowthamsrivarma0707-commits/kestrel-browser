use std::collections::HashSet;
use url::Url;

/// Upgrades `http://` navigations to `https://` unless the host is localhost/loopback or explicitly allowlisted.
pub fn upgrade_to_https(raw_url: &str, allowlist: &HashSet<String>) -> (String, bool) {
    let Ok(mut parsed) = Url::parse(raw_url) else {
        return (raw_url.to_string(), false);
    };
    if parsed.scheme() != "http" {
        return (raw_url.to_string(), false);
    }
    if let Some(host) = parsed.host_str() {
        let h = host.to_ascii_lowercase();
        if h == "localhost" || h == "127.0.0.1" || h == "::1" || allowlist.contains(&h) {
            return (raw_url.to_string(), false);
        }
    }
    if parsed.set_scheme("https").is_ok() {
        return (parsed.into(), true);
    }
    (raw_url.to_string(), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_public_http_skips_localhost_and_allowlisted() {
        let mut allow = HashSet::new();
        allow.insert("legacy.local".to_string());

        assert_eq!(
            upgrade_to_https("http://example.com/path", &allow),
            ("https://example.com/path".to_string(), true)
        );
        assert_eq!(
            upgrade_to_https("http://127.0.0.1:7878/", &allow),
            ("http://127.0.0.1:7878/".to_string(), false)
        );
        assert_eq!(
            upgrade_to_https("http://legacy.local/app", &allow),
            ("http://legacy.local/app".to_string(), false)
        );
    }
}
