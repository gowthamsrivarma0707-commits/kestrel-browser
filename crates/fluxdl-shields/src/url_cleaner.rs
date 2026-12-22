use url::Url;

/// Expanded cross-site tracking query parameters modeled on Brave's query-filter list.
const TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "yclid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "igsh",
    "si",
    "twclid",
    "ttclid",
    "_hsenc",
    "_hsmi",
    "mkt_tok",
    "spm",
    "vero_id",
    "vero_conv",
    "gwpx",
    "oly_enc_id",
    "oly_anon_id",
    "s_kwcid",
    "s_cid",
    "sc_cid",
    "wickedid",
    "srsltid",
    "epik",
    "_openstat",
    "rb_clickid",
    "ml_subscriber",
    "ml_subscriber_hash",
    "ref_src",
    "ref_url",
    "yclid",
    "__hsfp",
    "__hssc",
    "__hstc",
    "__s",
];

/// Brave-style URL debouncing: unwraps known link-tracker redirect wrappers directly to
/// the destination URL so intermediate tracker hops never see your click.
pub fn debounce_redirect_url(raw_url: &str) -> (String, bool) {
    let Ok(parsed) = Url::parse(raw_url) else {
        return (raw_url.to_string(), false);
    };
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return (raw_url.to_string(), false);
    };
    let path = parsed.path();

    let target_key: Option<&str> = match (host.as_str(), path) {
        ("l.facebook.com" | "lm.facebook.com" | "l.instagram.com", "/l.php" | "/") => Some("u"),
        ("www.google.com" | "google.com", "/url") => Some("q"),
        ("out.reddit.com", _) => Some("url"),
        ("www.youtube.com" | "youtube.com", "/redirect") => Some("q"),
        _ => None,
    };

    let Some(key) = target_key else {
        return (raw_url.to_string(), false);
    };

    for (k, v) in parsed.query_pairs() {
        if k == key || (host.ends_with("google.com") && k == "url") {
            let candidate = v.trim();
            if (candidate.starts_with("http://") || candidate.starts_with("https://"))
                && Url::parse(candidate).is_ok()
            {
                return (candidate.to_string(), true);
            }
        }
    }
    (raw_url.to_string(), false)
}

/// Debounces redirect trackers and strips known tracking query parameters (`utm_*`, `fbclid`,
/// `gclid`, `si`, etc.) while keeping functional parameters intact.
pub fn clean_tracking_params(raw_url: &str) -> (String, usize) {
    let (debounced, was_debounced) = debounce_redirect_url(raw_url);
    let mut removed = usize::from(was_debounced);

    let Ok(mut parsed) = Url::parse(&debounced) else {
        return (debounced, removed);
    };

    let original_pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if original_pairs.is_empty() {
        return (debounced, removed);
    }

    let mut kept = Vec::with_capacity(original_pairs.len());
    for (k, v) in original_pairs {
        let lower = k.to_ascii_lowercase();
        if lower.starts_with("utm_") || TRACKING_PARAMS.iter().any(|p| *p == lower) {
            removed += 1;
        } else {
            kept.push((k, v));
        }
    }

    if removed == usize::from(was_debounced) {
        return (debounced, removed);
    }

    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut ser = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in kept {
            ser.append_pair(&k, &v);
        }
        parsed.set_query(Some(&ser.finish()));
    }

    (parsed.into(), removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_tracking_params_keeps_functional_ones() {
        let (clean, removed) = clean_tracking_params(
            "https://example.com/search?q=rust&utm_source=news&fbclid=xyz123&si=abc&page=2",
        );
        assert_eq!(removed, 3);
        assert_eq!(clean, "https://example.com/search?q=rust&page=2");
    }

    #[test]
    fn leaves_clean_urls_untouched() {
        let input = "https://example.com/docs?v=1";
        let (clean, removed) = clean_tracking_params(input);
        assert_eq!(removed, 0);
        assert_eq!(clean, input);
    }

    #[test]
    fn debounces_redirect_tracker_wrappers() {
        let (clean, removed) = clean_tracking_params(
            "https://www.google.com/url?q=https%3A%2F%2Frust-lang.org%2F%3Futm_source%3Dx&sa=U",
        );
        assert_eq!(clean, "https://rust-lang.org/");
        assert!(removed >= 2);
    }
}
