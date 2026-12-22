use adblock::request::Request;
use adblock::Engine;
use anyhow::Result;
use std::path::Path;

/// Compact built-in baseline rules for immediate offline ad, tracker, and malware protection.
/// Users can extend or refresh with full EasyList/EasyPrivacy lists at runtime.
pub const BASELINE_RULES: &str = r#"
! Common ad networks
||doubleclick.net^
||googlesyndication.com^
||googleadservices.com^
||adservice.google.com^
||ads.youtube.com^
||pagead2.googlesyndication.com^
||adnxs.com^
||adsrvr.org^
||advertising.com^
||taboola.com^
||outbrain.com^
||criteo.com^
||criteo.net^
||pubmatic.com^
||rubiconproject.com^
||openx.net^
||casalemedia.com^
||popads.net^
||popcash.net^
||propellerads.com^
||exoclick.com^
||amazon-adsystem.com^

! Analytics & trackers
||google-analytics.com^
||googletagmanager.com^
||analytics.google.com^
||connect.facebook.net^
||pixel.facebook.com^
||hotjar.com^
||mixpanel.com^
||segment.io^
||segment.com^
||amplitude.com^
||clarity.ms^
||scorecardresearch.com^
||quantserve.com^
||newrelic.com^
||fullstory.com^

! Malware / crypto-mining placeholders
||coinhive.com^
||coin-hive.com^
||cryptoloot.pro^
||jsecoin.com^

! Generic cosmetic ad containers
##.ad-banner
##.ad-container
##.ad-slot
##.advertisement
##.sponsored-content
##[data-ad-slot]
##[id^="google_ads_"]
##iframe[src*="doubleclick.net"]
##iframe[src*="googlesyndication.com"]
"#;

/// Public filter lists used by Brave Shields / uBlock Origin compatible engines.
pub const DEFAULT_FILTER_LISTS: &[(&str, &str)] = &[
    ("EasyList", "https://easylist.to/easylist/easylist.txt"),
    ("EasyPrivacy", "https://easylist.to/easylist/easyprivacy.txt"),
    (
        "Peter Lowe's Ad/Tracker List",
        "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=1&mimetype=plaintext",
    ),
];

pub struct ShieldsEngine {
    engine: Engine,
    rule_count: usize,
}

impl ShieldsEngine {
    pub fn with_baseline() -> Self {
        Self::from_rules_str(BASELINE_RULES)
    }

    pub fn from_rules_str(rules_text: &str) -> Self {
        let rule_count = rules_text
            .lines()
            .filter(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with('!') && !t.starts_with('[')
            })
            .count();
        let engine = Engine::new_with_list_text(rules_text);
        Self { engine, rule_count }
    }

    pub fn from_merged_lists(lists: &[String]) -> Self {
        let mut combined = String::with_capacity(BASELINE_RULES.len() + lists.iter().map(|s| s.len() + 2).sum::<usize>());
        combined.push_str(BASELINE_RULES);
        combined.push('\n');
        for list in lists {
            combined.push_str(list);
            combined.push('\n');
        }
        Self::from_rules_str(&combined)
    }

    pub fn rule_count(&self) -> usize {
        self.rule_count
    }

    pub fn load_or_baseline(cache_path: &Path) -> Self {
        let meta_path = cache_path.with_extension("meta.json");
        if cache_path.exists() {
            if let Ok(bytes) = std::fs::read(cache_path) {
                let mut engine = Engine::default();
                if engine.deserialize(&bytes).is_ok() {
                    let rule_count = std::fs::read_to_string(&meta_path)
                        .ok()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                        .and_then(|v| v.get("rule_count")?.as_u64())
                        .map(|n| n as usize)
                        .unwrap_or(0);
                    return Self { engine, rule_count };
                }
            }
        }
        Self::with_baseline()
    }

    pub fn save_cache(&self, cache_path: &Path) -> Result<()> {
        if let Some(parent) = cache_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = self.engine.serialize();
        std::fs::write(cache_path, data)?;
        let meta = serde_json::json!({ "rule_count": self.rule_count });
        let _ = std::fs::write(cache_path.with_extension("meta.json"), meta.to_string());
        Ok(())
    }

    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str) -> bool {
        let Ok(req) = Request::new(url, source_url, request_type, "") else {
            return false;
        };
        let result = self.engine.check_network_request(&req);
        result.filter.is_some() && result.exception.is_none()
    }

    pub fn cosmetic_selectors(&self, page_url: &str) -> Vec<String> {
        let res = self.engine.url_cosmetic_resources(page_url);
        res.hide_selectors.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_ads_and_trackers_allows_regular_sites() {
        let engine = ShieldsEngine::with_baseline();
        assert!(engine.should_block(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://example.com/",
            "script"
        ));
        assert!(engine.should_block(
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script"
        ));
        assert!(engine.should_block(
            "https://coinhive.com/lib/coinhive.min.js",
            "https://example.com/",
            "script"
        ));
        assert!(!engine.should_block(
            "https://example.com/assets/app.js",
            "https://example.com/",
            "script"
        ));
    }

    #[test]
    fn returns_generic_cosmetic_selectors() {
        let engine = ShieldsEngine::with_baseline();
        let selectors = engine.cosmetic_selectors("https://example.com/");
        assert!(!selectors.is_empty());
    }
}
