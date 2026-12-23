use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;
use thiserror::Error;

/// Active anonymity / transport routing mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingMode {
    /// Normal direct connection (`.onion` requests are strictly blocked).
    Direct,
    /// Route through Tor (SOCKS5 endpoint today; pluggable `arti-client` behind `tor-arti`).
    Tor,
    /// Route through a BYO WireGuard VPN upstream (SOCKS5/TUN today; pluggable `boringtun` behind `vpn-wireguard`).
    WireGuard,
    /// Double-hop: Tor layered over WireGuard.
    TorOverWireGuard,
}

impl Default for RoutingMode {
    fn default() -> Self {
        Self::Direct
    }
}

impl RoutingMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Direct => "DIRECT",
            Self::Tor => "TOR",
            Self::WireGuard => "VPN",
            Self::TorOverWireGuard => "TOR+VPN",
        }
    }

    pub fn uses_tor(self) -> bool {
        matches!(self, Self::Tor | Self::TorOverWireGuard)
    }

    pub fn uses_vpn(self) -> bool {
        matches!(self, Self::WireGuard | Self::TorOverWireGuard)
    }
}

/// Tor Browser-inspired security presets controlling script & fingerprinting posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TorSecurityLevel {
    Standard,
    Safer,
    Safest,
}

impl Default for TorSecurityLevel {
    fn default() -> Self {
        Self::Standard
    }
}

impl TorSecurityLevel {
    pub fn enforces_block_scripts(self) -> bool {
        matches!(self, Self::Safest)
    }

    pub fn enforces_strict_fingerprinting(self) -> bool {
        matches!(self, Self::Safer | Self::Safest)
    }
}

/// Encrypted DNS (DNS-over-HTTPS / DoH) providers supported natively by WebView2 / Chromium.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsProvider {
    System,
    Cloudflare,
    Quad9,
    AdGuard,
    Google,
    OpenDns,
    CleanBrowsing,
    Custom,
}

impl Default for DnsProvider {
    fn default() -> Self {
        Self::Cloudflare
    }
}

impl DnsProvider {
    pub fn template_url(self, custom: Option<&str>) -> Option<String> {
        match self {
            Self::System => None,
            Self::Cloudflare => Some("https://cloudflare-dns.com/dns-query".to_string()),
            Self::Quad9 => Some("https://dns.quad9.net/dns-query".to_string()),
            Self::AdGuard => Some("https://dns.adguard-dns.com/dns-query".to_string()),
            Self::Google => Some("https://dns.google/dns-query".to_string()),
            Self::OpenDns => Some("https://doh.opendns.com/dns-query".to_string()),
            Self::CleanBrowsing => {
                Some("https://doh.cleanbrowsing.org/doh/security-filter/".to_string())
            }
            Self::Custom => custom
                .map(str::trim)
                .filter(|s| {
                    s.starts_with("https://")
                        && !s.chars().any(|c| c.is_whitespace() || c == '"')
                })
                .map(str::to_string),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System Default",
            Self::Cloudflare => "Cloudflare (1.1.1.1)",
            Self::Quad9 => "Quad9 (Security)",
            Self::AdGuard => "AdGuard (Ad-blocking)",
            Self::Google => "Google DNS",
            Self::OpenDns => "OpenDNS",
            Self::CleanBrowsing => "CleanBrowsing",
            Self::Custom => "Custom DoH URL",
        }
    }
}

/// Runtime network policy persisted with browser settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkPolicy {
    #[serde(default)]
    pub mode: RoutingMode,
    /// When `true`, blocks outbound traffic instead of silently falling back to Direct
    /// whenever Tor or WireGuard is disconnected.
    #[serde(default = "default_true")]
    pub kill_switch: bool,
    #[serde(default)]
    pub tor_level: TorSecurityLevel,
    #[serde(default)]
    pub dns_provider: DnsProvider,
    #[serde(default)]
    pub custom_doh_url: Option<String>,
    /// Local Tor SOCKS5 address (typically `127.0.0.1:9050` for tor.exe or `127.0.0.1:9150` for Tor Browser).
    #[serde(default = "default_tor_socks")]
    pub tor_socks_addr: String,
    /// Optional local WireGuard SOCKS5 proxy address (e.g. Mullvad / gluetun / Dante).
    #[serde(default)]
    pub wg_socks_addr: Option<String>,
    /// Optional validated WireGuard endpoint summary (public info only; never stores PrivateKey).
    #[serde(default)]
    pub wg_endpoint_label: Option<String>,
    /// Comma-separated hostnames/patterns that bypass the proxy.
    #[serde(default = "default_bypass_hosts")]
    pub proxy_bypass_hosts: String,
}

fn default_true() -> bool {
    true
}

fn default_tor_socks() -> String {
    "127.0.0.1:9050".to_string()
}

fn default_bypass_hosts() -> String {
    "localhost,127.0.0.1,*.local".to_string()
}

impl Default for NetworkPolicy {
    fn default() -> Self {
        Self {
            mode: RoutingMode::Direct,
            kill_switch: true,
            tor_level: TorSecurityLevel::Standard,
            dns_provider: DnsProvider::Cloudflare,
            custom_doh_url: None,
            tor_socks_addr: default_tor_socks(),
            wg_socks_addr: None,
            wg_endpoint_label: None,
            proxy_bypass_hosts: default_bypass_hosts(),
        }
    }
}

/// Live connection health of the configured anonymity backends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportHealth {
    pub tor_connected: bool,
    pub wireguard_connected: bool,
}

/// Routing decision returned by [`NetworkController::authorize`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteDecision {
    AllowDirect,
    AllowViaTor { isolation_key: String },
    AllowViaWireGuard,
    AllowViaTorOverWireGuard { isolation_key: String },
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum NetworkError {
    #[error("blocked .onion request outside Tor mode to prevent DNS leak")]
    OnionLeakBlocked,
    #[error("kill-switch blocked outbound traffic: {0} is not connected")]
    KillSwitchBlocked(&'static str),
    #[error("invalid WireGuard configuration: {0}")]
    InvalidWireGuardConfig(String),
}

/// Pure policy engine enforcing fail-closed kill-switch, `.onion` leak guard,
/// and first-party Tor circuit isolation keys.
#[derive(Debug, Clone)]
pub struct NetworkController {
    pub policy: NetworkPolicy,
    pub health: TransportHealth,
}

impl NetworkController {
    pub fn new(policy: NetworkPolicy) -> Self {
        Self {
            policy,
            health: TransportHealth::default(),
        }
    }

    /// Probes local SOCKS5 ports quickly to refresh live transport reachability.
    pub fn refresh_health(&mut self) -> TransportHealth {
        self.health.tor_connected = probe_tcp(&self.policy.tor_socks_addr);
        self.health.wireguard_connected = self
            .policy
            .wg_socks_addr
            .as_deref()
            .map(probe_tcp)
            .unwrap_or(false);
        self.health
    }

    pub fn is_kill_switch_tripped(&self) -> bool {
        if !self.policy.kill_switch {
            return false;
        }
        match self.policy.mode {
            RoutingMode::Direct => false,
            RoutingMode::Tor => !self.health.tor_connected,
            RoutingMode::WireGuard => !self.health.wireguard_connected,
            RoutingMode::TorOverWireGuard => {
                !self.health.tor_connected || !self.health.wireguard_connected
            }
        }
    }

    pub fn authorize(&self, host: &str, first_party_host: Option<&str>) -> Result<RouteDecision, NetworkError> {
        let host_l = host.trim_end_matches('.').to_ascii_lowercase();
        let is_onion = host_l == "onion" || host_l.ends_with(".onion");

        if is_onion && !self.policy.mode.uses_tor() {
            return Err(NetworkError::OnionLeakBlocked);
        }

        // Never route loopback through anonymity transports.
        if is_loopback_host(&host_l) {
            return Ok(RouteDecision::AllowDirect);
        }

        let iso_key = isolation_key(first_party_host.unwrap_or(&host_l));

        match self.policy.mode {
            RoutingMode::Direct => Ok(RouteDecision::AllowDirect),
            RoutingMode::Tor => {
                if self.health.tor_connected {
                    Ok(RouteDecision::AllowViaTor {
                        isolation_key: iso_key,
                    })
                } else if self.policy.kill_switch {
                    Err(NetworkError::KillSwitchBlocked("Tor"))
                } else {
                    Ok(RouteDecision::AllowDirect)
                }
            }
            RoutingMode::WireGuard => {
                if self.health.wireguard_connected {
                    Ok(RouteDecision::AllowViaWireGuard)
                } else if self.policy.kill_switch {
                    Err(NetworkError::KillSwitchBlocked("WireGuard"))
                } else {
                    Ok(RouteDecision::AllowDirect)
                }
            }
            RoutingMode::TorOverWireGuard => {
                if self.health.tor_connected && self.health.wireguard_connected {
                    Ok(RouteDecision::AllowViaTorOverWireGuard {
                        isolation_key: iso_key,
                    })
                } else if self.policy.kill_switch {
                    let missing = if !self.health.wireguard_connected {
                        "WireGuard"
                    } else {
                        "Tor"
                    };
                    Err(NetworkError::KillSwitchBlocked(missing))
                } else if self.health.tor_connected {
                    Ok(RouteDecision::AllowViaTor {
                        isolation_key: iso_key,
                    })
                } else if self.health.wireguard_connected {
                    Ok(RouteDecision::AllowViaWireGuard)
                } else {
                    Ok(RouteDecision::AllowDirect)
                }
            }
        }
    }
}

/// Deterministic first-party domain key used for Tor circuit isolation.
pub fn isolation_key(host: &str) -> String {
    let clean = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let parts: Vec<&str> = clean.split('.').collect();
    if parts.len() >= 2 && clean.parse::<IpAddr>().is_err() {
        format!("fp:{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        format!("fp:{clean}")
    }
}

pub fn is_loopback_host(host: &str) -> bool {
    let h = host.trim_matches(['[', ']']).to_ascii_lowercase();
    if h == "localhost" || h.ends_with(".localhost") {
        return true;
    }
    h.parse::<IpAddr>()
        .map(|ip| ip.is_loopback())
        .unwrap_or(false)
}

fn probe_tcp(addr: &str) -> bool {
    let Ok(sa) = addr.trim().parse::<SocketAddr>() else {
        return false;
    };
    TcpStream::connect_timeout(&sa, Duration::from_millis(180)).is_ok()
}

/// Summary extracted from a validated WireGuard `.conf` without exposing the private key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireGuardSummary {
    pub address: String,
    pub endpoint: String,
    pub allowed_ips: String,
    pub dns: Option<String>,
    pub peer_count: usize,
}

/// Validates a BYO WireGuard `.conf` file (`[Interface]` + `[Peer]`).
/// Never echoes or logs `PrivateKey` / `PresharedKey`.
pub fn validate_wireguard_conf(conf: &str) -> Result<WireGuardSummary, NetworkError> {
    let mut section = "";
    let mut has_private_key = false;
    let mut address: Option<String> = None;
    let mut dns: Option<String> = None;
    let mut peer_count = 0usize;
    let mut current_peer_keys: HashSet<&'static str> = HashSet::new();
    let mut endpoint: Option<String> = None;
    let mut allowed_ips: Option<String> = None;

    for raw in conf.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if section == "peer" {
                if !current_peer_keys.contains("publickey") {
                    return Err(NetworkError::InvalidWireGuardConfig(
                        "a [Peer] section is missing PublicKey".into(),
                    ));
                }
                current_peer_keys.clear();
            }
            section = match line[1..line.len() - 1].trim().to_ascii_lowercase().as_str() {
                "interface" => "interface",
                "peer" => {
                    peer_count += 1;
                    "peer"
                }
                other => {
                    return Err(NetworkError::InvalidWireGuardConfig(format!(
                        "unknown section [{other}]"
                    )));
                }
            };
            continue;
        }

        let Some((k, v)) = line.split_once('=') else {
            return Err(NetworkError::InvalidWireGuardConfig(
                "malformed key = value line".into(),
            ));
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if val.is_empty() {
            return Err(NetworkError::InvalidWireGuardConfig(format!(
                "empty value for {key}"
            )));
        }

        match (section, key.as_str()) {
            ("interface", "privatekey") => {
                if val.len() < 40 {
                    return Err(NetworkError::InvalidWireGuardConfig(
                        "PrivateKey looks too short (expected base64 32-byte key)".into(),
                    ));
                }
                has_private_key = true;
            }
            ("interface", "address") => address = Some(val.to_string()),
            ("interface", "dns") => dns = Some(val.to_string()),
            ("peer", "publickey") => {
                if val.len() < 40 {
                    return Err(NetworkError::InvalidWireGuardConfig(
                        "PublicKey looks too short (expected base64 32-byte key)".into(),
                    ));
                }
                current_peer_keys.insert("publickey");
            }
            ("peer", "endpoint") => endpoint = Some(val.to_string()),
            ("peer", "allowedips") => allowed_ips = Some(val.to_string()),
            _ => {}
        }
    }

    if section == "peer" && !current_peer_keys.contains("publickey") {
        return Err(NetworkError::InvalidWireGuardConfig(
            "a [Peer] section is missing PublicKey".into(),
        ));
    }
    if !has_private_key {
        return Err(NetworkError::InvalidWireGuardConfig(
            "missing [Interface] PrivateKey".into(),
        ));
    }
    let Some(address) = address else {
        return Err(NetworkError::InvalidWireGuardConfig(
            "missing [Interface] Address".into(),
        ));
    };
    if peer_count == 0 {
        return Err(NetworkError::InvalidWireGuardConfig(
            "missing [Peer] section".into(),
        ));
    }
    let Some(endpoint) = endpoint else {
        return Err(NetworkError::InvalidWireGuardConfig(
            "missing [Peer] Endpoint".into(),
        ));
    };
    let allowed_ips = allowed_ips.unwrap_or_else(|| "0.0.0.0/0, ::/0".to_string());

    Ok(WireGuardSummary {
        address,
        endpoint,
        allowed_ips,
        dns,
        peer_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_onion_outside_tor_mode() {
        let ctrl = NetworkController::new(NetworkPolicy::default());
        assert_eq!(
            ctrl.authorize("duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion", None),
            Err(NetworkError::OnionLeakBlocked)
        );
    }

    #[test]
    fn fail_closed_kill_switch_blocks_disconnected_tor_and_vpn() {
        let mut ctrl = NetworkController::new(NetworkPolicy {
            mode: RoutingMode::Tor,
            kill_switch: true,
            ..Default::default()
        });
        assert!(ctrl.is_kill_switch_tripped());
        assert_eq!(
            ctrl.authorize("example.com", None),
            Err(NetworkError::KillSwitchBlocked("Tor"))
        );
        // Loopback still allowed for local FluxDL daemon UI.
        assert_eq!(
            ctrl.authorize("127.0.0.1", None),
            Ok(RouteDecision::AllowDirect)
        );

        ctrl.health.tor_connected = true;
        assert!(!ctrl.is_kill_switch_tripped());
        assert_eq!(
            ctrl.authorize("cdn.example.com", Some("sub.mysite.org")),
            Ok(RouteDecision::AllowViaTor {
                isolation_key: "fp:mysite.org".to_string()
            })
        );
    }

    #[test]
    fn tor_safest_enforces_scripts_and_strict_fp() {
        assert!(TorSecurityLevel::Safest.enforces_block_scripts());
        assert!(TorSecurityLevel::Safest.enforces_strict_fingerprinting());
        assert!(!TorSecurityLevel::Safer.enforces_block_scripts());
        assert!(TorSecurityLevel::Safer.enforces_strict_fingerprinting());
        assert!(!TorSecurityLevel::Standard.enforces_strict_fingerprinting());
    }

    #[test]
    fn validates_wireguard_conf_without_exposing_private_key() {
        let good = r#"
# Mullvad / Proton style config
[Interface]
PrivateKey = AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=
Address = 10.64.0.2/32
DNS = 10.64.0.1

[Peer]
PublicKey = BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB=
Endpoint = 185.213.154.68:51820
AllowedIPs = 0.0.0.0/0, ::/0
"#;
        let summary = validate_wireguard_conf(good).unwrap();
        assert_eq!(summary.address, "10.64.0.2/32");
        assert_eq!(summary.endpoint, "185.213.154.68:51820");
        assert_eq!(summary.peer_count, 1);

        let serialized = serde_json::to_string(&summary).unwrap();
        assert!(!serialized.contains("AAAA"));

        assert!(validate_wireguard_conf("[Interface]\nAddress = 10.0.0.2/32").is_err());
    }

    #[test]
    fn resolves_doh_provider_templates() {
        assert_eq!(DnsProvider::System.template_url(None), None);
        assert_eq!(
            DnsProvider::Cloudflare.template_url(None).as_deref(),
            Some("https://cloudflare-dns.com/dns-query")
        );
        assert_eq!(
            DnsProvider::Quad9.template_url(None).as_deref(),
            Some("https://dns.quad9.net/dns-query")
        );
        assert_eq!(
            DnsProvider::Custom.template_url(Some("http://insecure.test")).as_deref(),
            None
        );
        assert_eq!(
            DnsProvider::Custom
                .template_url(Some("https://my-doh.example/dns-query"))
                .as_deref(),
            Some("https://my-doh.example/dns-query")
        );
    }
}
