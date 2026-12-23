use crate::storage::SearchEngine;
use fluxdl_core::classifier::classify_link;
use fluxdl_core::types::{AddMode, Protocol};
use fluxdl_shields::{HostShieldStats, NavigationDecision, Shields, ShieldsEngine};
use serde::{Deserialize, Serialize};
use url::Url;

pub const INTERNAL_NEWTAB: &str = "fluxdl://newtab";
pub const INTERNAL_BOOKMARKS: &str = "fluxdl://bookmarks";
pub const INTERNAL_HISTORY: &str = "fluxdl://history";
pub const INTERNAL_SETTINGS: &str = "fluxdl://settings";
pub const INTERNAL_LOGIN: &str = "fluxdl://login";
pub const INTERNAL_NETWORK: &str = "fluxdl://network";
pub const INTERNAL_DOWNLOADS: &str = "fluxdl://downloads";

pub fn is_internal_page(url: &str) -> bool {
    matches!(
        url,
        INTERNAL_NEWTAB
            | INTERNAL_BOOKMARKS
            | INTERNAL_HISTORY
            | INTERNAL_SETTINGS
            | INTERNAL_LOGIN
            | INTERNAL_NETWORK
            | INTERNAL_DOWNLOADS
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum BrowserAction {
    Navigate {
        url: String,
        upgraded_https: bool,
        stripped_params: usize,
        injection_js: String,
    },
    BlockedByShields {
        url: String,
        reason: String,
    },
    SendToDownloader {
        url: String,
        protocol: Protocol,
    },
    ShowInternal {
        page: String,
    },
}

pub struct BrowserController {
    shields: Shields,
    search_engine: SearchEngine,
    global_enabled: bool,
    https_upgrade: bool,
    strip_trackers: bool,
    fingerprint_farbling: bool,
}

impl BrowserController {
    pub fn new(engine: ShieldsEngine) -> Self {
        Self {
            shields: Shields::new(engine),
            search_engine: SearchEngine::Brave,
            global_enabled: true,
            https_upgrade: true,
            strip_trackers: true,
            fingerprint_farbling: true,
        }
    }

    pub fn set_search_engine(&mut self, engine: SearchEngine) {
        self.search_engine = engine;
    }

    pub fn set_global_enabled(&mut self, enabled: bool) {
        self.global_enabled = enabled;
    }

    pub fn set_privacy_flags(
        &mut self,
        https_upgrade: bool,
        strip_trackers: bool,
        fingerprint_farbling: bool,
    ) {
        self.https_upgrade = https_upgrade;
        self.strip_trackers = strip_trackers;
        self.fingerprint_farbling = fingerprint_farbling;
    }

    #[cfg(feature = "gui")]
    pub fn global_enabled(&self) -> bool {
        self.global_enabled
    }

    #[cfg(feature = "gui")]
    pub fn rule_count(&self) -> usize {
        self.shields.rule_count()
    }

    #[cfg(feature = "gui")]
    pub fn replace_engine(&mut self, engine: ShieldsEngine) {
        let mut next = Shields::new(engine);
        let _ = &mut next;
        self.shields = next;
    }

    pub fn resolve_omnibox_input_with(raw: &str, engine: SearchEngine) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == INTERNAL_NEWTAB {
            return INTERNAL_NEWTAB.to_string();
        }
        if is_internal_page(trimmed) {
            return trimmed.to_string();
        }
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("magnet:")
            || trimmed.starts_with("ftp://")
            || trimmed.starts_with("ftps://")
            || trimmed.starts_with("file://")
        {
            return trimmed.to_string();
        }
        if trimmed.contains('.') && !trimmed.contains(' ') {
            return format!("https://{trimmed}");
        }
        let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
        engine.template().replace("{query}", &encoded)
    }

    #[allow(dead_code)]
    pub fn resolve_omnibox_input(raw: &str) -> String {
        Self::resolve_omnibox_input_with(raw, SearchEngine::Brave)
    }

    pub fn handle_navigation(&mut self, raw_input: &str) -> BrowserAction {
        let resolved = Self::resolve_omnibox_input_with(raw_input, self.search_engine);
        if is_internal_page(&resolved) {
            return BrowserAction::ShowInternal { page: resolved };
        }

        // Intercept downloadable links natively into FluxDL without needing any extension.
        if let Ok(proto) = classify_link(&resolved, AddMode::Auto) {
            if matches!(
                proto,
                Protocol::Magnet | Protocol::TorrentFile | Protocol::TorrentUrl | Protocol::Ftp
            ) {
                return BrowserAction::SendToDownloader {
                    url: resolved,
                    protocol: proto,
                };
            }
        }

        if !self.global_enabled {
            return BrowserAction::Navigate {
                url: resolved,
                upgraded_https: false,
                stripped_params: 0,
                injection_js: String::new(),
            };
        }

        let decision: NavigationDecision = self.shields.evaluate_navigation(&resolved);
        let final_url = if !self.https_upgrade && decision.upgraded_https {
            resolved.clone()
        } else if !self.strip_trackers && decision.stripped_params > 0 {
            resolved.clone()
        } else {
            decision.url
        };
        if decision.blocked {
            return BrowserAction::BlockedByShields {
                url: final_url,
                reason: decision
                    .reason
                    .unwrap_or_else(|| "Blocked by FluxDL Shields".to_string()),
            };
        }

        let injection_js = if self.fingerprint_farbling {
            self.shields.injection_script_for(&final_url)
        } else {
            String::new()
        };
        BrowserAction::Navigate {
            url: final_url,
            upgraded_https: self.https_upgrade && decision.upgraded_https,
            stripped_params: if self.strip_trackers { decision.stripped_params } else { 0 },
            injection_js,
        }
    }

    pub fn toggle_shields_for_url(&mut self, raw_url: &str, enabled: bool) -> Option<HostShieldStats> {
        let host = Url::parse(raw_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))?;
        self.shields.set_enabled_for(&host, enabled);
        Some(self.shields.stats_for(&host))
    }

    pub fn set_disabled_hosts<'a>(&mut self, hosts: impl Iterator<Item = &'a String>) {
        for h in hosts {
            self.shields.set_enabled_for(h, false);
        }
    }

    pub fn stats_for_url(&self, raw_url: &str) -> HostShieldStats {
        let host = Url::parse(raw_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
            .unwrap_or_default();
        let mut s = self.shields.stats_for(&host);
        if !self.global_enabled {
            s.shields_up = false;
        }
        s
    }

    pub fn should_block_subresource(&mut self, url: &str, page_url: &str, resource_type: &str) -> bool {
        if !self.global_enabled {
            return false;
        }
        self.shields.check_subresource(url, page_url, resource_type)
    }

    #[cfg(feature = "gui")]
    pub fn injection_script_for(&self, raw_url: &str) -> String {
        if !self.global_enabled || !self.fingerprint_farbling {
            return String::new();
        }
        self.shields.injection_script_for(raw_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_urls_and_search_queries() {
        assert_eq!(
            BrowserController::resolve_omnibox_input("brave.com"),
            "https://brave.com"
        );
        assert!(BrowserController::resolve_omnibox_input("rust adblock")
            .starts_with("https://search.brave.com/search?q="));
    }

    #[test]
    fn intercepts_magnet_and_blocks_ad_domain() {
        let mut ctrl = BrowserController::new(ShieldsEngine::with_baseline());
        match ctrl.handle_navigation("magnet:?xt=urn:btih:abc123&dn=ISO") {
            BrowserAction::SendToDownloader { protocol, .. } => {
                assert_eq!(protocol, Protocol::Magnet);
            }
            other => panic!("expected SendToDownloader, got {other:?}"),
        }

        match ctrl.handle_navigation("http://doubleclick.net/track?utm_source=x") {
            BrowserAction::BlockedByShields { .. } => {}
            other => panic!("expected BlockedByShields, got {other:?}"),
        }
    }

    #[test]
    fn toggles_shields_and_blocks_subresource() {
        let mut ctrl = BrowserController::new(ShieldsEngine::with_baseline());
        assert!(ctrl.should_block_subresource(
            "https://doubleclick.net/ad.js",
            "https://example.com/",
            "script"
        ));
        let stats = ctrl.stats_for_url("https://example.com/");
        assert!(stats.shields_up);
        assert!(stats.blocked_requests >= 1);

        let disabled = ctrl
            .toggle_shields_for_url("https://example.com/", false)
            .expect("host parsed");
        assert!(!disabled.shields_up);
        assert!(!ctrl.should_block_subresource(
            "https://doubleclick.net/ad.js",
            "https://example.com/",
            "script"
        ));
    }
}
