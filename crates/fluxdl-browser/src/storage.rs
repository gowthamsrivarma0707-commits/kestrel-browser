use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use uuid::Uuid;

const MAX_HISTORY_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    Brave,
    DuckDuckGo,
    Google,
    Startpage,
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::Brave
    }
}

impl SearchEngine {
    pub fn template(self) -> &'static str {
        match self {
            Self::Brave => "https://search.brave.com/search?q={query}",
            Self::DuckDuckGo => "https://duckduckgo.com/?q={query}",
            Self::Google => "https://www.google.com/search?q={query}",
            Self::Startpage => "https://www.startpage.com/sp/search?query={query}",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub folder: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabGroupInfo {
    pub id: String,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedTabEntry {
    pub url: String,
    #[serde(default)]
    pub group_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visited_at: DateTime<Utc>,
    pub visit_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub picture: Option<String>,
    /// "google" or "local"
    pub provider: String,
    pub signed_in_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowserTheme {
    Obsidian,
    Midnight,
    Emerald,
    Crimson,
    Violet,
    Nord,
    Sunset,
    Ocean,
    Rose,
    Forest,
    Solarized,
    Light,
}

impl Default for BrowserTheme {
    fn default() -> Self {
        Self::Obsidian
    }
}

impl BrowserTheme {
    pub fn key(self) -> &'static str {
        match self {
            Self::Obsidian => "obsidian",
            Self::Midnight => "midnight",
            Self::Emerald => "emerald",
            Self::Crimson => "crimson",
            Self::Violet => "violet",
            Self::Nord => "nord",
            Self::Sunset => "sunset",
            Self::Ocean => "ocean",
            Self::Rose => "rose",
            Self::Forest => "forest",
            Self::Solarized => "solarized",
            Self::Light => "light",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSettings {
    #[serde(default)]
    pub search_engine: SearchEngine,
    #[serde(default)]
    pub theme: BrowserTheme,
    #[serde(default = "default_ember")]
    pub ember_minutes: u32,
    #[serde(default = "default_true")]
    pub auto_sleep_tabs: bool,
    #[serde(default)]
    pub auto_sleep_ram_mb: u64,
    #[serde(default = "default_true")]
    pub intercept_downloads: bool,
    #[serde(default = "default_true")]
    pub block_ads_globally: bool,
    #[serde(default = "default_true")]
    pub https_upgrade: bool,
    #[serde(default = "default_true")]
    pub strip_trackers: bool,
    #[serde(default = "default_true")]
    pub fingerprint_farbling: bool,
    #[serde(default = "default_true")]
    pub send_privacy_headers: bool,
    #[serde(default = "default_true")]
    pub restore_session: bool,
    #[serde(default = "default_true")]
    pub show_bookmarks_bar: bool,
    #[serde(default)]
    pub clear_history_on_exit: bool,
    #[serde(default)]
    pub clear_cookies_on_exit: bool,
    #[serde(default = "default_connections")]
    pub download_connections: usize,
    #[serde(default = "default_video_quality")]
    pub video_quality: String,
    #[serde(default)]
    pub max_download_mbps: u32,
    #[serde(default)]
    pub watch_clipboard: bool,
    #[serde(default)]
    pub custom_search_template: Option<String>,
    #[serde(default)]
    pub home_url: Option<String>,
    #[serde(default)]
    pub google_client_id: Option<String>,
    #[serde(default)]
    pub update_repo: Option<String>,
    #[serde(default = "default_bg_preset")]
    pub newtab_bg_preset: String,
    #[serde(default)]
    pub newtab_bg_url: Option<String>,
    #[serde(default)]
    pub newtab_bg_use_upload: bool,
    #[serde(default = "default_bg_dim")]
    pub newtab_bg_dim: u8,
    #[serde(default)]
    pub newtab_bg_blur: u8,
    #[serde(default = "default_true")]
    pub newtab_show_stats: bool,
    #[serde(default = "default_true")]
    pub newtab_show_links: bool,
}

fn default_bg_preset() -> String {
    "default".to_string()
}

fn default_bg_dim() -> u8 {
    45
}

fn default_true() -> bool {
    true
}

fn default_connections() -> usize {
    16
}

fn default_ember() -> u32 {
    15
}

fn default_video_quality() -> String {
    "best".to_string()
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: SearchEngine::Brave,
            theme: BrowserTheme::Obsidian,
            ember_minutes: 15,
            auto_sleep_tabs: true,
            auto_sleep_ram_mb: 0,
            intercept_downloads: true,
            block_ads_globally: true,
            https_upgrade: true,
            strip_trackers: true,
            fingerprint_farbling: true,
            send_privacy_headers: true,
            restore_session: true,
            show_bookmarks_bar: true,
            clear_history_on_exit: false,
            clear_cookies_on_exit: false,
            download_connections: 16,
            video_quality: default_video_quality(),
            max_download_mbps: 0,
            watch_clipboard: false,
            custom_search_template: None,
            home_url: None,
            google_client_id: None,
            update_repo: Some("gowthamsrivarma0707-commits/kestrel-browser".to_string()),
            newtab_bg_preset: default_bg_preset(),
            newtab_bg_url: None,
            newtab_bg_use_upload: false,
            newtab_bg_dim: default_bg_dim(),
            newtab_bg_blur: 0,
            newtab_show_stats: true,
            newtab_show_links: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrivacyTotals {
    pub blocked_requests: u64,
    pub upgraded_https: u64,
    pub stripped_params: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserData {
    #[serde(default = "default_bookmarks")]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub bookmark_folders: Vec<String>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub settings: BrowserSettings,
    #[serde(default)]
    pub disabled_shield_hosts: HashSet<String>,
    #[serde(default)]
    pub site_zoom: HashMap<String, f64>,
    #[serde(default)]
    pub totals: PrivacyTotals,
    #[serde(default)]
    pub profile: Option<UserProfile>,
    #[serde(default)]
    pub open_tabs: Vec<String>,
    #[serde(default)]
    pub open_tab_entries: Vec<SavedTabEntry>,
    #[serde(default)]
    pub tab_groups: Vec<TabGroupInfo>,
    #[serde(default)]
    pub pinned_tabs: Vec<String>,
    #[serde(default = "default_true")]
    pub clean_exit: bool,
    #[serde(default)]
    pub network: aegis_network::NetworkPolicy,
}

impl Default for BrowserData {
    fn default() -> Self {
        Self {
            bookmarks: default_bookmarks(),
            bookmark_folders: Vec::new(),
            history: Vec::new(),
            settings: BrowserSettings::default(),
            disabled_shield_hosts: HashSet::new(),
            site_zoom: HashMap::new(),
            totals: PrivacyTotals::default(),
            profile: None,
            open_tabs: Vec::new(),
            open_tab_entries: Vec::new(),
            tab_groups: Vec::new(),
            pinned_tabs: Vec::new(),
            clean_exit: true,
            network: aegis_network::NetworkPolicy::default(),
        }
    }
}

fn default_bookmarks() -> Vec<Bookmark> {
    let now = Utc::now();
    vec![
        Bookmark {
            id: Uuid::new_v4().to_string(),
            title: "Brave Search".to_string(),
            url: "https://search.brave.com".to_string(),
            folder: None,
            created_at: now,
        },
        Bookmark {
            id: Uuid::new_v4().to_string(),
            title: "GitHub".to_string(),
            url: "https://github.com".to_string(),
            folder: None,
            created_at: now,
        },
        Bookmark {
            id: Uuid::new_v4().to_string(),
            title: "Wikipedia".to_string(),
            url: "https://www.wikipedia.org".to_string(),
            folder: None,
            created_at: now,
        },
        Bookmark {
            id: Uuid::new_v4().to_string(),
            title: "Hacker News".to_string(),
            url: "https://news.ycombinator.com".to_string(),
            folder: None,
            created_at: now,
        },
    ]
}

pub struct BrowserStore {
    path: PathBuf,
    pub data: BrowserData,
}

impl BrowserStore {
    pub fn load_or_create(path: PathBuf) -> Self {
        let data = if path.exists() {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<BrowserData>(&raw).ok())
                .unwrap_or_default()
        } else {
            BrowserData::default()
        };
        Self { path, data }
    }

    pub fn save(&self) -> Result<()> {
        save_atomic_json(&self.path, &self.data)
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        let target = url.trim_end_matches('/');
        self.data
            .bookmarks
            .iter()
            .any(|b| b.url.trim_end_matches('/') == target)
    }

    pub fn toggle_bookmark(&mut self, url: &str, title: &str) -> bool {
        let target = url.trim_end_matches('/');
        if let Some(pos) = self
            .data
            .bookmarks
            .iter()
            .position(|b| b.url.trim_end_matches('/') == target)
        {
            self.data.bookmarks.remove(pos);
            let _ = self.save();
            return false;
        }
        let clean_title = if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        };
        self.data.bookmarks.push(Bookmark {
            id: Uuid::new_v4().to_string(),
            title: clean_title,
            url: url.to_string(),
            folder: None,
            created_at: Utc::now(),
        });
        let _ = self.save();
        true
    }

    #[cfg(any(feature = "gui", test))]
    pub fn add_bookmark_in_folder(
        &mut self,
        url: String,
        title: String,
        folder: Option<String>,
    ) -> Bookmark {
        let clean_url = url.trim().to_string();
        let clean_title = if title.trim().is_empty() {
            clean_url.clone()
        } else {
            title.trim().to_string()
        };
        let clean_folder = folder
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty());
        if let Some(ref fname) = clean_folder {
            if !self
                .data
                .bookmark_folders
                .iter()
                .any(|x| x.eq_ignore_ascii_case(fname))
            {
                self.data.bookmark_folders.push(fname.clone());
            }
        }
        if let Some(existing) = self
            .data
            .bookmarks
            .iter_mut()
            .find(|b| b.url.trim_end_matches('/') == clean_url.trim_end_matches('/'))
        {
            existing.title = clean_title;
            existing.folder = clean_folder;
            let cloned = existing.clone();
            let _ = self.save();
            return cloned;
        }
        let bm = Bookmark {
            id: Uuid::new_v4().to_string(),
            title: clean_title,
            url: clean_url,
            folder: clean_folder,
            created_at: Utc::now(),
        };
        self.data.bookmarks.push(bm.clone());
        let _ = self.save();
        bm
    }

    #[cfg(any(feature = "gui", test))]
    pub fn add_bookmark_folder(&mut self, name: &str) -> bool {
        let clean = name.trim();
        if clean.is_empty()
            || self
                .data
                .bookmark_folders
                .iter()
                .any(|f| f.eq_ignore_ascii_case(clean))
        {
            return false;
        }
        self.data.bookmark_folders.push(clean.to_string());
        let _ = self.save();
        true
    }

    #[cfg(any(feature = "gui", test))]
    pub fn rename_bookmark_folder(&mut self, old_name: &str, new_name: &str) -> bool {
        let old = old_name.trim();
        let new = new_name.trim();
        if old.is_empty() || new.is_empty() {
            return false;
        }
        let Some(pos) = self
            .data
            .bookmark_folders
            .iter()
            .position(|f| f == old)
        else {
            return false;
        };
        if self
            .data
            .bookmark_folders
            .iter()
            .any(|f| f.eq_ignore_ascii_case(new) && f != old)
        {
            return false;
        }
        self.data.bookmark_folders[pos] = new.to_string();
        for b in &mut self.data.bookmarks {
            if b.folder.as_deref() == Some(old) {
                b.folder = Some(new.to_string());
            }
        }
        let _ = self.save();
        true
    }

    #[cfg(any(feature = "gui", test))]
    pub fn delete_bookmark_folder(&mut self, name: &str) -> bool {
        let before = self.data.bookmark_folders.len();
        self.data.bookmark_folders.retain(|f| f != name);
        let removed = self.data.bookmark_folders.len() != before;
        for b in &mut self.data.bookmarks {
            if b.folder.as_deref() == Some(name) {
                b.folder = None;
            }
        }
        if removed {
            let _ = self.save();
        }
        removed
    }

    #[cfg(feature = "gui")]
    pub fn move_bookmark_to_folder(&mut self, id: &str, folder: Option<String>) -> bool {
        let clean = folder
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty());
        if let Some(ref fname) = clean {
            if !self
                .data
                .bookmark_folders
                .iter()
                .any(|x| x.eq_ignore_ascii_case(fname))
            {
                self.data.bookmark_folders.push(fname.clone());
            }
        }
        if let Some(b) = self.data.bookmarks.iter_mut().find(|b| b.id == id) {
            b.folder = clean;
            let _ = self.save();
            return true;
        }
        false
    }

    #[cfg(any(feature = "gui", test))]
    pub fn get_site_zoom(&self, host: &str) -> f64 {
        self.data
            .site_zoom
            .get(&host.to_ascii_lowercase())
            .copied()
            .unwrap_or(1.0)
            .clamp(0.5, 3.0)
    }

    #[cfg(any(feature = "gui", test))]
    pub fn set_site_zoom(&mut self, host: &str, zoom: f64) -> f64 {
        let key = host.to_ascii_lowercase();
        let clamped = (zoom.clamp(0.5, 3.0) * 20.0).round() / 20.0;
        if (clamped - 1.0).abs() < 0.01 {
            self.data.site_zoom.remove(&key);
        } else {
            self.data.site_zoom.insert(key, clamped);
        }
        let _ = self.save();
        clamped
    }

    #[cfg(feature = "gui")]
    pub fn remove_bookmark(&mut self, id: &str) -> bool {
        let before = self.data.bookmarks.len();
        self.data.bookmarks.retain(|b| b.id != id);
        let removed = self.data.bookmarks.len() != before;
        if removed {
            let _ = self.save();
        }
        removed
    }

    pub fn record_visit(&mut self, url: &str, title: &str) {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return;
        }
        if url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:") {
            return;
        }
        let now = Utc::now();
        let clean_title = if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        };
        if let Some(pos) = self.data.history.iter().position(|h| h.url == url) {
            let mut entry = self.data.history.remove(pos);
            entry.visited_at = now;
            entry.visit_count += 1;
            if !title.trim().is_empty() {
                entry.title = clean_title;
            }
            self.data.history.insert(0, entry);
        } else {
            self.data.history.insert(
                0,
                HistoryEntry {
                    url: url.to_string(),
                    title: clean_title,
                    visited_at: now,
                    visit_count: 1,
                },
            );
            if self.data.history.len() > MAX_HISTORY_ENTRIES {
                self.data.history.truncate(MAX_HISTORY_ENTRIES);
            }
        }
        let _ = self.save();
    }

    #[cfg(feature = "gui")]
    pub fn remove_history(&mut self, url: &str) -> bool {
        let before = self.data.history.len();
        self.data.history.retain(|h| h.url != url);
        let removed = self.data.history.len() != before;
        if removed {
            let _ = self.save();
        }
        removed
    }

    #[cfg(feature = "gui")]
    pub fn clear_history(&mut self) {
        self.data.history.clear();
        let _ = self.save();
    }

    pub fn set_shield_host_enabled(&mut self, host: &str, enabled: bool) {
        let h = host.to_ascii_lowercase();
        if enabled {
            self.data.disabled_shield_hosts.remove(&h);
        } else {
            self.data.disabled_shield_hosts.insert(h);
        }
        let _ = self.save();
    }

    #[cfg(feature = "gui")]
    pub fn reset_shield_allowlist(&mut self) {
        self.data.disabled_shield_hosts.clear();
        let _ = self.save();
    }

    pub fn add_blocked(&mut self, count: u64) {
        self.data.totals.blocked_requests += count;
    }

    #[cfg(feature = "gui")]
    pub fn reset_privacy_totals(&mut self) {
        self.data.totals = PrivacyTotals::default();
        let _ = self.save();
    }

    #[cfg(feature = "gui")]
    pub fn reset_settings_to_default(&mut self) {
        self.data.settings = BrowserSettings::default();
        let _ = self.save();
    }

    #[cfg(feature = "gui")]
    pub fn add_upgraded(&mut self, count: u64) {
        self.data.totals.upgraded_https += count;
    }

    #[cfg(feature = "gui")]
    pub fn add_stripped(&mut self, count: u64) {
        self.data.totals.stripped_params += count;
    }

    #[cfg(any(feature = "gui", test))]
    pub fn set_profile(&mut self, profile: UserProfile) {
        self.data.profile = Some(profile);
        let _ = self.save();
    }

    #[cfg(any(feature = "gui", test))]
    pub fn clear_profile(&mut self) {
        self.data.profile = None;
        let _ = self.save();
    }

    #[cfg(test)]
    pub fn set_open_tabs(&mut self, tabs: Vec<String>) {
        self.data.open_tabs = tabs;
        let _ = self.save();
    }

    /// Exports bookmarks (including folders) in standard Netscape HTML format.
    #[cfg(any(feature = "gui", test))]
    pub fn export_bookmarks_html(&self) -> String {
        let mut out = String::from(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
             <!-- Exported by Kestrel Browser -->\n\
             <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
             <TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
        );
        // Export folders first
        let mut folders: Vec<String> = self.data.bookmark_folders.clone();
        for b in &self.data.bookmarks {
            if let Some(ref f) = b.folder {
                if !f.is_empty() && !folders.contains(f) {
                    folders.push(f.clone());
                }
            }
        }
        for folder in &folders {
            let esc_f = escape_html(folder);
            out.push_str(&format!("    <DT><H3>{esc_f}</H3>\n    <DL><p>\n"));
            for b in self
                .data
                .bookmarks
                .iter()
                .filter(|b| b.folder.as_deref() == Some(folder.as_str()))
            {
                let esc_url = escape_html(&b.url);
                let esc_title = escape_html(&b.title);
                let ts = b.created_at.timestamp();
                out.push_str(&format!(
                    "        <DT><A HREF=\"{esc_url}\" ADD_DATE=\"{ts}\">{esc_title}</A>\n"
                ));
            }
            out.push_str("    </DL><p>\n");
        }
        // Root (unfiled) bookmarks
        for b in self.data.bookmarks.iter().filter(|b| b.folder.is_none()) {
            let esc_url = escape_html(&b.url);
            let esc_title = escape_html(&b.title);
            let ts = b.created_at.timestamp();
            out.push_str(&format!(
                "    <DT><A HREF=\"{esc_url}\" ADD_DATE=\"{ts}\">{esc_title}</A>\n"
            ));
        }
        out.push_str("</DL><p>\n");
        out
    }

    /// Imports bookmarks & folders from standard Netscape HTML (`<H3>` + `<A HREF="...">`).
    #[cfg(any(feature = "gui", test))]
    pub fn import_bookmarks_html(&mut self, html: &str) -> usize {
        let mut added = 0usize;
        let mut folder_stack: Vec<String> = Vec::new();
        let mut pending_folder: Option<String> = None;

        for raw_line in html.lines() {
            let line = raw_line.trim();
            let lower = line.to_ascii_lowercase();
            if let Some(h3_rel) = lower.find("<h3") {
                if let Some(gt_rel) = line[h3_rel..].find('>') {
                    let t_start = h3_rel + gt_rel + 1;
                    if let Some(end_rel) = lower[t_start..].find("</h3>") {
                        let name = unescape_html(line[t_start..t_start + end_rel].trim());
                        if !name.is_empty() {
                            pending_folder = Some(name);
                        }
                    }
                }
            }
            if lower.contains("<dl") {
                if let Some(f) = pending_folder.take() {
                    if !self
                        .data
                        .bookmark_folders
                        .iter()
                        .any(|x| x.eq_ignore_ascii_case(&f))
                    {
                        self.data.bookmark_folders.push(f.clone());
                    }
                    folder_stack.push(f);
                }
            }
            if let Some(href_rel) = lower.find("href=\"") {
                let href_start = href_rel + 6;
                if let Some(href_end_rel) = line[href_start..].find('"') {
                    let url = line[href_start..href_start + href_end_rel].trim().to_string();
                    let after_href = href_start + href_end_rel + 1;
                    let title = if let Some(gt_rel) = line[after_href..].find('>') {
                        let t_start = after_href + gt_rel + 1;
                        if let Some(close_rel) = lower[t_start..].find("</a>") {
                            unescape_html(line[t_start..t_start + close_rel].trim())
                        } else {
                            url.clone()
                        }
                    } else {
                        url.clone()
                    };
                    if (url.starts_with("http://") || url.starts_with("https://"))
                        && !self.is_bookmarked(&url)
                    {
                        self.data.bookmarks.push(Bookmark {
                            id: Uuid::new_v4().to_string(),
                            title: if title.is_empty() { url.clone() } else { title },
                            url,
                            folder: folder_stack.last().cloned(),
                            created_at: Utc::now(),
                        });
                        added += 1;
                    }
                }
            }
            if lower.contains("</dl>") && !folder_stack.is_empty() {
                folder_stack.pop();
            }
        }
        if added > 0 {
            let _ = self.save();
        }
        added
    }

    #[cfg(feature = "gui")]
    pub fn save_network_policy(&mut self, policy: aegis_network::NetworkPolicy) {
        self.data.network = policy;
        let _ = self.save();
    }

    #[cfg(any(feature = "gui", test))]
    pub fn suggest(&self, query: &str, limit: usize) -> Vec<HistoryEntry> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for b in &self.data.bookmarks {
            if b.url.to_ascii_lowercase().contains(&q) || b.title.to_ascii_lowercase().contains(&q)
            {
                out.push(HistoryEntry {
                    url: b.url.clone(),
                    title: b.title.clone(),
                    visited_at: b.created_at,
                    visit_count: 9999,
                });
                if out.len() >= limit {
                    return out;
                }
            }
        }
        for h in &self.data.history {
            if (h.url.to_ascii_lowercase().contains(&q)
                || h.title.to_ascii_lowercase().contains(&q))
                && !out.iter().any(|x| x.url == h.url)
            {
                out.push(h.clone());
                if out.len() >= limit {
                    return out;
                }
            }
        }
        out
    }
}

fn save_atomic_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_vec_pretty(value)?;
    std::fs::write(&tmp, body)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(any(feature = "gui", test))]
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(any(feature = "gui", test))]
fn unescape_html(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_bookmarks_history_and_suggestions() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_test_{}", Uuid::new_v4()));
        let path = dir.join("browser_data.json");

        {
            let mut store = BrowserStore::load_or_create(path.clone());
            assert!(!store.is_bookmarked("https://rust-lang.org"));
            assert!(store.toggle_bookmark("https://rust-lang.org", "Rust"));
            assert!(store.is_bookmarked("https://rust-lang.org"));

            store.record_visit("https://docs.rs/tokio", "Tokio docs");
            store.record_visit("https://docs.rs/tokio", "Tokio API");
            assert_eq!(store.data.history.len(), 1);
            assert_eq!(store.data.history[0].visit_count, 2);
            assert_eq!(store.data.history[0].title, "Tokio API");

            let hits = store.suggest("rust", 5);
            assert_eq!(hits[0].url, "https://rust-lang.org");

            store.set_shield_host_enabled("example.com", false);
            store.add_blocked(4);
            store.save().unwrap();
        }

        let reloaded = BrowserStore::load_or_create(path);
        assert!(reloaded.is_bookmarked("https://rust-lang.org"));
        assert_eq!(reloaded.data.history.len(), 1);
        assert!(reloaded.data.disabled_shield_hosts.contains("example.com"));
        assert_eq!(reloaded.data.totals.blocked_requests, 4);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn persists_user_profile_sign_in_and_out() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_profile_{}", Uuid::new_v4()));
        let path = dir.join("browser_data.json");
        let mut store = BrowserStore::load_or_create(path.clone());
        assert!(store.data.profile.is_none());

        store.set_profile(UserProfile {
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
            picture: None,
            provider: "local".to_string(),
            signed_in_at: Utc::now(),
        });
        let reloaded = BrowserStore::load_or_create(path.clone());
        assert_eq!(
            reloaded.data.profile.as_ref().map(|p| p.email.as_str()),
            Some("test@example.com")
        );

        store.clear_profile();
        let reloaded2 = BrowserStore::load_or_create(path);
        assert!(reloaded2.data.profile.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn persists_open_tabs_session() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_tabs_{}", Uuid::new_v4()));
        let path = dir.join("browser_data.json");
        let mut store = BrowserStore::load_or_create(path.clone());
        store.set_open_tabs(vec![
            "https://github.com".to_string(),
            "https://rust-lang.org".to_string(),
        ]);
        let reloaded = BrowserStore::load_or_create(path);
        assert_eq!(reloaded.data.open_tabs.len(), 2);
        assert_eq!(reloaded.data.open_tabs[1], "https://rust-lang.org");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exports_and_imports_bookmarks_html() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_bm_{}", Uuid::new_v4()));
        let s1 = BrowserStore::load_or_create(dir.join("a.json"));
        let html = s1.export_bookmarks_html();
        assert!(html.contains("NETSCAPE-Bookmark-file-1"));
        assert!(html.contains("https://github.com"));

        let mut s2 = BrowserStore::load_or_create(dir.join("b.json"));
        s2.data.bookmarks.clear();
        let added = s2.import_bookmarks_html(
            r#"<DT><A HREF="https://example.org/a">Example &amp; Docs</A>
               <DT><A HREF="javascript:alert(1)">Bad</A>"#,
        );
        assert_eq!(added, 1);
        assert_eq!(s2.data.bookmarks[0].title, "Example & Docs");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn manages_bookmark_folders_and_html_roundtrip() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_fld_{}", Uuid::new_v4()));
        let mut s1 = BrowserStore::load_or_create(dir.join("a.json"));
        assert!(s1.add_bookmark_folder("Work"));
        assert!(!s1.add_bookmark_folder("work"));
        let bm = s1.add_bookmark_in_folder(
            "https://doc.rust-lang.org".to_string(),
            "Rust Book".to_string(),
            Some("Work".to_string()),
        );
        assert!(s1.rename_bookmark_folder("Work", "Dev"));
        assert_eq!(
            s1.data.bookmarks.iter().find(|b| b.id == bm.id).unwrap().folder.as_deref(),
            Some("Dev")
        );
        let html = s1.export_bookmarks_html();
        assert!(html.contains("<H3>Dev</H3>"));

        let mut s2 = BrowserStore::load_or_create(dir.join("b.json"));
        s2.data.bookmarks.clear();
        let added = s2.import_bookmarks_html(&html);
        assert!(added >= 1);
        assert!(s2.data.bookmark_folders.contains(&"Dev".to_string()));
        assert_eq!(
            s2.data
                .bookmarks
                .iter()
                .find(|b| b.url == "https://doc.rust-lang.org")
                .unwrap()
                .folder
                .as_deref(),
            Some("Dev")
        );
        assert!(s2.delete_bookmark_folder("Dev"));
        assert_eq!(
            s2.data
                .bookmarks
                .iter()
                .find(|b| b.url == "https://doc.rust-lang.org")
                .unwrap()
                .folder,
            None
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn persists_site_zoom() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_zoom_{}", Uuid::new_v4()));
        let mut s = BrowserStore::load_or_create(dir.join("a.json"));
        assert_eq!(s.get_site_zoom("example.com"), 1.0);
        assert!((s.set_site_zoom("Example.COM", 1.25) - 1.25).abs() < 0.01);
        assert!((s.get_site_zoom("example.com") - 1.25).abs() < 0.01);
        s.set_site_zoom("example.com", 1.0);
        assert!(s.data.site_zoom.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn persists_tab_groups_and_assignments() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_grp_{}", Uuid::new_v4()));
        let path = dir.join("browser_data.json");
        let mut s = BrowserStore::load_or_create(path.clone());
        s.data.tab_groups.push(TabGroupInfo {
            id: "g1".to_string(),
            name: "Work".to_string(),
            color: "blue".to_string(),
            collapsed: false,
        });
        s.data.open_tab_entries.push(SavedTabEntry {
            url: "https://github.com".to_string(),
            group_id: Some("g1".to_string()),
        });
        s.save().unwrap();

        let reloaded = BrowserStore::load_or_create(path);
        assert_eq!(reloaded.data.tab_groups.len(), 1);
        assert_eq!(reloaded.data.tab_groups[0].name, "Work");
        assert_eq!(
            reloaded.data.open_tab_entries[0].group_id.as_deref(),
            Some("g1")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ignores_internal_and_localhost_in_history() {
        let dir = std::env::temp_dir().join(format!("fluxdl_store_test_{}", Uuid::new_v4()));
        let mut store = BrowserStore::load_or_create(dir.join("browser_data.json"));
        store.record_visit("fluxdl://newtab", "New Tab");
        store.record_visit("http://127.0.0.1:7878/", "FluxDL");
        assert!(store.data.history.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
