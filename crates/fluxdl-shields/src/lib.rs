pub mod cosmetic;
pub mod engine;
pub mod fingerprint;
pub mod https_upgrade;
pub mod url_cleaner;

pub use cosmetic::build_cosmetic_injection_js;
pub use engine::{ShieldsEngine, BASELINE_RULES, DEFAULT_FILTER_LISTS};
pub use fingerprint::FINGERPRINT_GUARD_JS;
pub use https_upgrade::upgrade_to_https;
pub use url_cleaner::{clean_tracking_params, debounce_redirect_url};

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationDecision {
    pub url: String,
    pub blocked: bool,
    pub reason: Option<String>,
    pub upgraded_https: bool,
    pub stripped_params: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostShieldStats {
    pub shields_up: bool,
    pub blocked_requests: u64,
    pub upgraded_https: u64,
    pub stripped_params: u64,
}

pub struct Shields {
    engine: ShieldsEngine,
    disabled_hosts: HashSet<String>,
    http_allowlist: HashSet<String>,
    stats: HashMap<String, HostShieldStats>,
}

impl Shields {
    pub fn new(engine: ShieldsEngine) -> Self {
        Self {
            engine,
            disabled_hosts: HashSet::new(),
            http_allowlist: HashSet::new(),
            stats: HashMap::new(),
        }
    }

    pub fn rule_count(&self) -> usize {
        self.engine.rule_count()
    }

    pub fn is_enabled_for(&self, host: &str) -> bool {
        !self.disabled_hosts.contains(&host.to_ascii_lowercase())
    }

    pub fn set_enabled_for(&mut self, host: &str, enabled: bool) {
        let h = host.to_ascii_lowercase();
        if enabled {
            self.disabled_hosts.remove(&h);
        } else {
            self.disabled_hosts.insert(h.clone());
        }
        self.stats.entry(h).or_default().shields_up = enabled;
    }

    pub fn allow_http_for(&mut self, host: &str) {
        self.http_allowlist.insert(host.to_ascii_lowercase());
    }

    pub fn stats_for(&self, host: &str) -> HostShieldStats {
        let h = host.to_ascii_lowercase();
        let mut s = self.stats.get(&h).cloned().unwrap_or_default();
        s.shields_up = !self.disabled_hosts.contains(&h);
        s
    }

    pub fn evaluate_navigation(&mut self, raw_url: &str) -> NavigationDecision {
        let host = host_of(raw_url);
        if let Some(ref h) = host {
            if !self.is_enabled_for(h) {
                return NavigationDecision {
                    url: raw_url.to_string(),
                    blocked: false,
                    reason: None,
                    upgraded_https: false,
                    stripped_params: 0,
                };
            }
        }

        let (cleaned, stripped) = clean_tracking_params(raw_url);
        let (final_url, upgraded) = upgrade_to_https(&cleaned, &self.http_allowlist);

        if let Some(ref h) = host {
            let entry = self.stats.entry(h.clone()).or_default();
            entry.shields_up = true;
            entry.stripped_params += stripped as u64;
            if upgraded {
                entry.upgraded_https += 1;
            }
        }

        if self.engine.should_block(&final_url, &final_url, "document") {
            if let Some(ref h) = host {
                self.stats.entry(h.clone()).or_default().blocked_requests += 1;
            }
            return NavigationDecision {
                url: final_url,
                blocked: true,
                reason: Some("Blocked by FluxDL Shields (ad/tracker/malware rule)".to_string()),
                upgraded_https: upgraded,
                stripped_params: stripped,
            };
        }

        NavigationDecision {
            url: final_url,
            blocked: false,
            reason: None,
            upgraded_https: upgraded,
            stripped_params: stripped,
        }
    }

    pub fn check_subresource(&mut self, url: &str, page_url: &str, resource_type: &str) -> bool {
        let host = host_of(page_url);
        if let Some(ref h) = host {
            if !self.is_enabled_for(h) {
                return false;
            }
        }
        let blocked = self.engine.should_block(url, page_url, resource_type);
        if blocked {
            if let Some(ref h) = host {
                self.stats.entry(h.clone()).or_default().blocked_requests += 1;
            }
        }
        blocked
    }

    pub fn injection_script_for(&self, page_url: &str) -> String {
        if let Some(h) = host_of(page_url) {
            if !self.is_enabled_for(&h) {
                return String::new();
            }
        }
        let selectors = self.engine.cosmetic_selectors(page_url);
        let cosmetic = build_cosmetic_injection_js(&selectors);
        format!("{FINGERPRINT_GUARD_JS}\n{cosmetic}")
    }
}

fn host_of(raw_url: &str) -> Option<String> {
    Url::parse(raw_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}
