#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

#[cfg(any(feature = "gui", test))]
mod auth;
#[cfg(feature = "gui")]
mod pages;
mod shields_bridge;
mod storage;
#[cfg_attr(not(feature = "gui"), allow(dead_code))]
mod updater;

use anyhow::Result;
use fluxdl_core::AppConfig;
use fluxdl_shields::ShieldsEngine;
use shields_bridge::BrowserController;
use storage::BrowserStore;

pub const TOOLBAR_HTML: &str = include_str!("../ui/toolbar.html");
#[cfg(feature = "gui")]
pub const OVERLAY_HTML: &str = include_str!("../ui/overlay.html");
#[allow(dead_code)]
pub const NEWTAB_HTML: &str = include_str!("../ui/newtab.html");

/// Extracts the raw ZIP payload from a `.crx3`, `.crx2`, or plain `.zip` Chrome extension archive.
pub(crate) fn strip_crx_header_to_zip(bytes: &[u8]) -> Result<&[u8]> {
    if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        return Ok(bytes);
    }
    if bytes.len() < 12 || &bytes[0..4] != b"Cr24" {
        anyhow::bail!("Not a valid .crx or .zip extension archive");
    }
    let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let offset = match version {
        2 => {
            if bytes.len() < 16 {
                anyhow::bail!("Truncated CRX2 header");
            }
            let pk_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            let sig_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            16usize
                .checked_add(pk_len)
                .and_then(|v| v.checked_add(sig_len))
                .ok_or_else(|| anyhow::anyhow!("Invalid CRX2 header length"))?
        }
        3 => {
            let hdr_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            12usize
                .checked_add(hdr_len)
                .ok_or_else(|| anyhow::anyhow!("Invalid CRX3 header length"))?
        }
        other => anyhow::bail!("Unsupported CRX version {other}"),
    };
    let zip = bytes
        .get(offset..)
        .ok_or_else(|| anyhow::anyhow!("CRX header exceeds file size"))?;
    if !zip.starts_with(b"PK\x03\x04") && !zip.starts_with(b"PK\x05\x06") {
        anyhow::bail!("CRX archive does not contain a valid ZIP payload");
    }
    Ok(zip)
}

#[cfg(feature = "gui")]
fn sanitize_ext_slug(raw_name: &str) -> String {
    let stem = raw_name
        .trim_end_matches(".crx3")
        .trim_end_matches(".crx")
        .trim_end_matches(".zip");
    let cleaned: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == '.' || c == '_');
    if trimmed.is_empty() {
        "extension".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

#[cfg(feature = "gui")]
fn find_manifest_root(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    if dir.join("manifest.json").is_file() {
        return Some(dir.to_path_buf());
    }
    let mut subdirs = Vec::new();
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_dir() {
            subdirs.push(p);
        }
    }
    if subdirs.len() == 1 && subdirs[0].join("manifest.json").is_file() {
        return Some(subdirs.remove(0));
    }
    None
}

#[cfg(feature = "gui")]
fn extract_ext_archive(
    bytes: &[u8],
    raw_name: &str,
    ext_root: &std::path::Path,
) -> Result<std::path::PathBuf> {
    const MAX_EXT_BYTES: usize = 50 * 1024 * 1024;
    if bytes.len() > MAX_EXT_BYTES {
        anyhow::bail!("Extension archive exceeds 50 MB limit");
    }
    let zip_bytes = strip_crx_header_to_zip(bytes)?;
    std::fs::create_dir_all(ext_root)?;
    let slug = sanitize_ext_slug(raw_name);
    let tmp_zip = ext_root.join(format!(".tmp-{slug}.zip"));
    let tmp_dir = ext_root.join(format!(".tmp-{slug}"));
    let _ = std::fs::remove_file(&tmp_zip);
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::write(&tmp_zip, zip_bytes)?;
    std::fs::create_dir_all(&tmp_dir)?;

    let status = std::process::Command::new("tar")
        .arg("-xf")
        .arg(&tmp_zip)
        .arg("-C")
        .arg(&tmp_dir)
        .status();
    let _ = std::fs::remove_file(&tmp_zip);
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            anyhow::bail!("Failed to extract archive (tar exited {s})");
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            anyhow::bail!("Failed to invoke tar: {e}");
        }
    }
    let Some(manifest_root) = find_manifest_root(&tmp_dir) else {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        anyhow::bail!("Archive does not contain manifest.json");
    };
    let dst = ext_root.join(&slug);
    let _ = std::fs::remove_dir_all(&dst);
    if manifest_root == tmp_dir {
        if std::fs::rename(&tmp_dir, &dst).is_err() {
            gui::copy_dir_recursive(&tmp_dir, &dst)?;
            let _ = std::fs::remove_dir_all(&tmp_dir);
        }
    } else {
        let moved = std::fs::rename(&manifest_root, &dst).is_ok();
        if !moved {
            gui::copy_dir_recursive(&manifest_root, &dst)?;
        }
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
    Ok(dst)
}

fn portable_data_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if dir.join("portable.flag").is_file() {
        let p = dir.join("data");
        let _ = std::fs::create_dir_all(&p);
        Some(p)
    } else {
        None
    }
}

fn load_controller(store: &BrowserStore) -> BrowserController {
    let cache = AppConfig::cache_dir()
        .map(|d| d.join("adblock.bin"))
        .unwrap_or_else(|_| std::path::PathBuf::from("adblock.bin"));
    let mut ctrl = BrowserController::new(ShieldsEngine::load_or_baseline(&cache));
    ctrl.set_search_engine(store.data.settings.search_engine);
    ctrl.set_custom_search_template(store.data.settings.custom_search_template.clone());
    ctrl.set_global_enabled(store.data.settings.block_ads_globally);
    ctrl.set_privacy_flags(
        store.data.settings.https_upgrade,
        store.data.settings.strip_trackers,
        store.data.settings.fingerprint_farbling,
    );
    ctrl.set_disabled_hosts(store.data.disabled_shield_hosts.iter());
    ctrl
}

fn load_store() -> BrowserStore {
    let path = portable_data_dir()
        .or_else(|| AppConfig::data_dir().ok())
        .map(|d| d.join("browser_data.json"))
        .unwrap_or_else(|| std::path::PathBuf::from("browser_data.json"));
    BrowserStore::load_or_create(path)
}

fn fetch_and_save_filter_lists() -> Result<usize> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let lists: Vec<String> = rt.block_on(async {
        let client = reqwest::Client::builder()
            .user_agent("FluxDL-Shields/1.0")
            .timeout(std::time::Duration::from_secs(25))
            .build()?;
        let mut out = Vec::new();
        for (name, url) in fluxdl_shields::DEFAULT_FILTER_LISTS {
            match client.get(*url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(text) = resp.text().await {
                        if !text.is_empty() {
                            eprintln!("[Shields] Downloaded {name} ({} bytes)", text.len());
                            out.push(text);
                        }
                    }
                }
                Ok(resp) => eprintln!("[Shields] Failed {name}: HTTP {}", resp.status()),
                Err(e) => eprintln!("[Shields] Failed {name}: {e}"),
            }
        }
        Ok::<Vec<String>, anyhow::Error>(out)
    })?;
    if lists.is_empty() {
        anyhow::bail!("Could not download any filter lists");
    }
    let engine = fluxdl_shields::ShieldsEngine::from_merged_lists(&lists);
    let count = engine.rule_count();
    let cache = AppConfig::cache_dir()
        .map(|d| d.join("adblock.bin"))
        .unwrap_or_else(|_| std::path::PathBuf::from("adblock.bin"));
    engine.save_cache(&cache)?;
    Ok(count)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--apply-update") {
        if let Err(e) = updater::apply_update_cli(&args[2..]) {
            eprintln!("[Updater] {e:#}");
        }
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        Some("--check") => {
            let target = args
                .get(2)
                .map(String::as_str)
                .unwrap_or("http://example.com/?utm_source=test");
            let store = load_store();
            let mut ctrl = load_controller(&store);
            let action = ctrl.handle_navigation(target);
            let shields = ctrl.stats_for_url(target);
            let out = serde_json::json!({
                "action": action,
                "shields": shields,
            });
            println!("{}", serde_json::to_string_pretty(&out)?);
            return Ok(());
        }
        Some("--check-subresource") => {
            let page_url = args
                .get(2)
                .map(String::as_str)
                .unwrap_or("https://example.com/");
            let sub_url = args
                .get(3)
                .map(String::as_str)
                .unwrap_or("https://doubleclick.net/ad.js");
            let rtype = args.get(4).map(String::as_str).unwrap_or("script");
            let store = load_store();
            let mut ctrl = load_controller(&store);
            let blocked = ctrl.should_block_subresource(sub_url, page_url, rtype);
            let out = serde_json::json!({
                "page_url": page_url,
                "url": sub_url,
                "resource_type": rtype,
                "blocked": blocked,
                "shields": ctrl.stats_for_url(page_url),
            });
            println!("{}", serde_json::to_string_pretty(&out)?);
            return Ok(());
        }
        Some("--check-toggle") => {
            let target = args
                .get(2)
                .map(String::as_str)
                .unwrap_or("https://example.com/");
            let enabled = args.get(3).map(String::as_str) != Some("off");
            let store = load_store();
            let mut ctrl = load_controller(&store);
            let stats = ctrl.toggle_shields_for_url(target, enabled);
            println!("{}", serde_json::to_string_pretty(&stats)?);
            return Ok(());
        }
        Some("--update-filters") => {
            let count = fetch_and_save_filter_lists()?;
            println!("{}", serde_json::json!({ "ok": true, "rule_count": count }));
            return Ok(());
        }
        _ => {}
    }

    let startup_url = args.get(1).and_then(|a| {
        let s = a.trim();
        let lower = s.to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("magnet:")
            || lower.starts_with("file://")
            || lower.ends_with(".html")
            || lower.ends_with(".htm")
        {
            Some(s.to_string())
        } else {
            None
        }
    });

    run_browser(startup_url)
}

#[cfg(feature = "gui")]
mod gui {
    use super::*;
    use crate::shields_bridge::{
        is_internal_page, BrowserAction, INTERNAL_ABOUT, INTERNAL_BOOKMARKS, INTERNAL_CHECK,
        INTERNAL_DOWNLOADS, INTERNAL_EXTENSIONS, INTERNAL_HISTORY, INTERNAL_LOGIN,
        INTERNAL_NETWORK, INTERNAL_NEWTAB, INTERNAL_SETTINGS,
    };
    use crate::storage::{BrowserTheme, SavedTabEntry, SearchEngine, TabGroupInfo, UserProfile};
    use aegis_network::{
        validate_wireguard_conf, DnsProvider, NetworkController, NetworkPolicy, RoutingMode,
        TorSecurityLevel, TransportHealth,
    };
    use aegis_proxy::{start_proxy, ProxyConfig, ProxyHandle, TransportRouter};
    use chrono::Utc;
    use fluxdl_core::types::{AddLinkRequest, AddMode};
    use serde::Deserialize;
    use std::cell::RefCell;
    use std::net::{SocketAddr, TcpStream};
    use std::rc::Rc;
    use std::sync::{Arc, Mutex, OnceLock};
    use std::time::{Duration, Instant};
    use tao::{
        dpi::{LogicalPosition, LogicalSize},
        event::{Event, WindowEvent},
        event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
        window::{Window, WindowBuilder},
    };
    use wry::{
        NewWindowResponse, PageLoadEvent, ProxyConfig as WryProxyConfig, ProxyEndpoint, Rect,
        WebContext, WebView, WebViewBuilder,
    };

    struct AegisRuntime {
        _rt: tokio::runtime::Runtime,
        handle: ProxyHandle,
        net_ctrl: Arc<tokio::sync::RwLock<NetworkController>>,
        health: Mutex<TransportHealth>,
        wg_msg: Mutex<Option<(bool, String)>>,
        downloads: Mutex<(bool, Vec<serde_json::Value>)>,
        extensions: Mutex<Vec<serde_json::Value>>,
        update: Mutex<Option<updater::UpdateInfo>>,
    }

    static AEGIS: OnceLock<AegisRuntime> = OnceLock::new();

    fn default_true_flag() -> bool {
        true
    }

    fn default_conns() -> usize {
        16
    }

    fn start_aegis_runtime(initial_policy: NetworkPolicy, settings: &crate::storage::BrowserSettings) -> Option<u16> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .ok()?;

        let mut initial_policy = initial_policy;
        initial_policy.mode = RoutingMode::Direct;
        initial_policy.kill_switch = false;
        let mut nc = NetworkController::new(initial_policy);
        let initial_health = nc.refresh_health();
        let net_ctrl = Arc::new(tokio::sync::RwLock::new(nc));
        let router = TransportRouter::new(Arc::clone(&net_ctrl));

        let cache = AppConfig::cache_dir()
            .map(|d| d.join("adblock.bin"))
            .unwrap_or_else(|_| std::path::PathBuf::from("adblock.bin"));
        let shields = Arc::new(tokio::sync::RwLock::new(ShieldsEngine::load_or_baseline(&cache)));

        let handle = rt
            .block_on(start_proxy(
                ProxyConfig {
                    bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
                    inject_privacy_headers: settings.send_privacy_headers,
                    https_upgrade: settings.https_upgrade,
                    block_ads: settings.block_ads_globally,
                    ..Default::default()
                },
                router,
                shields,
            ))
            .ok()?;
        let port = handle.port();
        let _ = AEGIS.set(AegisRuntime {
            _rt: rt,
            handle,
            net_ctrl,
            health: Mutex::new(initial_health),
            wg_msg: Mutex::new(None),
            downloads: Mutex::new((false, Vec::new())),
            extensions: Mutex::new(Vec::new()),
            update: Mutex::new(None),
        });
        Some(port)
    }

    const TOOLBAR_HEIGHT: f64 = 114.0;
    const TOOLBAR_HEIGHT_NO_BM: f64 = 84.0;
    const KESTREL_ICON_RGBA: &[u8] = include_bytes!("../assets/kestrel_64.rgba");

    fn current_toolbar_height(store: &BrowserStore) -> f64 {
        if store.data.settings.show_bookmarks_bar {
            TOOLBAR_HEIGHT
        } else {
            TOOLBAR_HEIGHT_NO_BM
        }
    }

    const SHORTCUT_GUARD_JS: &str = r#"(function(){
      if (window.__fluxdlShortcuts) return;
      window.__fluxdlShortcuts = true;
      window.addEventListener("keydown", function(e){
        var act = null;
        if (e.key === "F5") {
          act = "reload";
        } else if (e.key === "F6") {
          act = "focus_omnibox";
        } else if (e.key === "F11") {
          act = "toggle_fullscreen";
        } else if (e.ctrlKey || e.metaKey) {
          var k = (e.key || "").toLowerCase();
          if (e.shiftKey && k === "t") act = "reopen_tab";
          else if (e.shiftKey && k === "n") act = "new_incognito_tab";
          else if (e.shiftKey && k === "a") act = "open_switcher";
          else if (e.shiftKey && k === "b") act = "toggle_bookmarks_bar";
          else if (e.shiftKey && k === "tab") act = "prev_tab";
          else if (k === "tab" || e.key === "PageDown") act = "next_tab";
          else if (e.key === "PageUp") act = "prev_tab";
          else if (k >= "1" && k <= "9") act = "jump_" + k;
          else if (k === "=" || k === "+") act = "zoom_in";
          else if (k === "-") act = "zoom_out";
          else if (k === "0") act = "zoom_reset";
          else if (k === "t") act = "newtab";
          else if (k === "w") act = "close_tab";
          else if (k === "l") act = "focus_omnibox";
          else if (k === "f") act = "find";
          else if (k === "r") act = "reload";
          else if (k === "d") act = "toggle_bookmark";
          else if (k === "h") act = "history";
          else if (k === "b") act = "bookmarks";
          else if (k === "j") act = "downloads";
          else if (k === ",") act = "settings";
        } else if (e.altKey) {
          var ak = (e.key || "").toLowerCase();
          if (ak === "p") act = "toggle_pin";
          else if (ak === "m") act = "toggle_mute";
          else if (ak === "s") act = "toggle_split";
          else if (ak === "d") act = "focus_omnibox";
          else if (e.key === "ArrowLeft") act = "back";
          else if (e.key === "ArrowRight") act = "forward";
        }
        if (act) {
          e.preventDefault();
          if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify({ type: "shortcut", action: act }));
          }
        }
      }, true);
    })();"#;

    const FIND_IN_PAGE_JS: &str = r#"(function(){
      var existing = document.getElementById('kestrel-find-bar');
      if (existing) {
        var inp = existing.querySelector('input');
        if (inp) { inp.focus(); inp.select(); }
        return;
      }
      var bar = document.createElement('div');
      bar.id = 'kestrel-find-bar';
      bar.style.cssText = 'position:fixed;top:12px;right:16px;z-index:2147483647;display:flex;align-items:center;gap:6px;padding:6px 10px;border-radius:12px;background:#1a1d24;border:1px solid rgba(255,255,255,0.16);box-shadow:0 12px 32px rgba(0,0,0,0.45);font-family:Segoe UI,sans-serif;color:#f3f4f6;';
      var input = document.createElement('input');
      input.type = 'text';
      input.placeholder = 'Find in page...';
      input.style.cssText = 'width:180px;background:#0e1015;border:1px solid rgba(255,255,255,0.12);border-radius:8px;padding:5px 8px;color:#f3f4f6;font-size:12.5px;outline:none;';
      var mkBtn = function(label, title) {
        var b = document.createElement('button');
        b.type = 'button';
        b.textContent = label;
        b.title = title;
        b.style.cssText = 'width:24px;height:24px;border-radius:6px;border:none;background:rgba(255,255,255,0.06);color:#f3f4f6;cursor:pointer;font-size:12px;';
        return b;
      };
      var prev = mkBtn('\u25B2', 'Previous (Shift+Enter)');
      var next = mkBtn('\u25BC', 'Next (Enter)');
      var close = mkBtn('\u00D7', 'Close (Esc)');
      var runFind = function(back) {
        var q = input.value;
        if (!q || !window.find) return;
        window.find(q, false, !!back, true, false, false, false);
      };
      input.addEventListener('keydown', function(e) {
        if (e.key === 'Enter') { e.preventDefault(); runFind(e.shiftKey); }
        else if (e.key === 'Escape') { e.preventDefault(); bar.remove(); }
      });
      prev.onclick = function() { runFind(true); };
      next.onclick = function() { runFind(false); };
      close.onclick = function() { bar.remove(); };
      bar.appendChild(input);
      bar.appendChild(prev);
      bar.appendChild(next);
      bar.appendChild(close);
      document.body.appendChild(bar);
      input.focus();
    })();"#;

    const READER_MODE_JS: &str = r#"(function(){
      const existing = document.getElementById('fluxdl-reader-overlay');
      if (existing) { existing.remove(); document.body.style.overflow = ''; return; }
      const src = document.querySelector('article, main, [role="main"]') || document.body;
      const clone = src.cloneNode(true);
      clone.querySelectorAll('script, style, nav, aside, footer, header, iframe, form, [role="banner"], [role="navigation"], [data-ad-slot]').forEach(el => el.remove());
      const wrap = document.createElement('div');
      wrap.id = 'fluxdl-reader-overlay';
      wrap.style.cssText = 'position:fixed;inset:0;z-index:2147483647;overflow-y:auto;background:#101015;color:#e4e4e7;font-family:Georgia,serif;font-size:19px;line-height:1.75;padding:48px 20px;';
      const inner = document.createElement('div');
      inner.style.cssText = 'max-width:740px;margin:0 auto;';
      const bar = document.createElement('div');
      bar.style.cssText = 'display:flex;justify-content:space-between;align-items:center;margin-bottom:24px;font-family:Segoe UI,sans-serif;font-size:13px;color:#a1a1aa;';
      const label = document.createElement('span');
      label.textContent = 'Kestrel Reader';
      const close = document.createElement('button');
      close.textContent = 'Exit Reader Mode';
      close.style.cssText = 'padding:6px 12px;border-radius:999px;border:1px solid rgba(255,255,255,.18);background:#18181f;color:#fafafa;cursor:pointer;';
      close.onclick = () => { wrap.remove(); document.body.style.overflow = ''; };
      bar.appendChild(label);
      bar.appendChild(close);
      const h1 = document.createElement('h1');
      h1.textContent = document.title || 'Article';
      h1.style.cssText = 'font-family:Segoe UI,sans-serif;font-size:32px;line-height:1.25;margin-bottom:20px;color:#fafafa;';
      inner.appendChild(bar);
      inner.appendChild(h1);
      inner.appendChild(clone);
      wrap.appendChild(inner);
      document.body.style.overflow = 'hidden';
      document.body.appendChild(wrap);
    })();"#;

    #[derive(Debug)]
    enum BrowserEvent {
        Navigate { tab_id: u64, raw: String },
        LoadUrl { tab_id: u64, url: String },
        NewTab(Option<String>),
        NewIncognitoTab(Option<String>),
        ReopenClosedTab,
        SwitchTab(u64),
        MoveTab { from_id: u64, to_id: u64 },
        CloseTab(u64),
        CloseActiveTab,
        NextTab,
        PrevTab,
        JumpToTab(usize),
        ToggleBookmarksBar,
        ToggleFullscreen,
        TogglePinActive,
        TogglePin(u64),
        ToggleMuteActive,
        ToggleMute(u64),
        DuplicateTab(u64),
        ToggleSleep(u64),
        CloseOtherTabs(u64),
        OpenTabMenu { id: u64, x: f64 },
        OpenGroupMenu { group_id: String, x: f64 },
        OpenMoreMenu,
        OverlayClose,
        GroupCreateAndAdd { tab_id: u64, name: String, color: String },
        TabAddToGroup { tab_id: u64, group_id: String },
        TabUngroup { tab_id: u64 },
        GroupRename { group_id: String, name: String },
        GroupRecolor { group_id: String, color: String },
        GroupToggleCollapse { group_id: String },
        GroupUngroupAll { group_id: String },
        GroupCloseAll { group_id: String },
        OpenSwitcher,
        ToggleSplit,
        ToggleSplitWith(u64),
        ToggleAlwaysOnTop,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        BurnAll,
        SleepBackgroundTabs,
        TickEmber,
        Back,
        Forward,
        Reload,
        FocusOmnibox,
        FindInPage,
        Suggest(String),
        OpenDownloads,
        DownloadVideo,
        OpenInternal(String),
        OpenBookmarkFolder(String),
        ToggleShields,
        ToggleBookmark,
        ToggleReaderMode,
        UpdateFilters,
        FiltersUpdated { rule_count: usize },
        SaveNewTabBg {
            preset: String,
            url: Option<String>,
            dim: u8,
            blur: u8,
            show_stats: bool,
            show_links: bool,
        },
        UploadNewTabBg { data_url: String },
        ClearNewTabBgUpload { preset: String },
        ExtInstallPath(String),
        ExtInstallArchive { filename: String, data_url: String },
        ExtToggle { id: String, enabled: bool },
        ExtRemove(String),
        ExtRefresh,
        ExtOpenFolder,
        ExtUpdated(Vec<serde_json::Value>),
        AddBookmark { url: String, title: String, folder: Option<String> },
        AddBookmarkFolder(String),
        RenameBookmarkFolder { old_name: String, new_name: String },
        DeleteBookmarkFolder(String),
        MoveBookmarkFolder { id: String, folder: Option<String> },
        RemoveBookmark(String),
        ExportBookmarks,
        ImportBookmarks(String),
        RemoveHistory(String),
        ClearHistory,
        ResetAllowlist,
        ResetTotals,
        ResetSettings,
        OpenDefaultBrowserSettings,
        CheckUpdates,
        UpdateCheck {
            available: Option<updater::UpdateInfo>,
        },
        ApplyUpdate,
        UpdateSettings {
            search_engine: SearchEngine,
            theme: BrowserTheme,
            ember_minutes: u32,
            auto_sleep_tabs: bool,
            auto_sleep_ram_mb: u64,
            block_ads_globally: bool,
            https_upgrade: bool,
            strip_trackers: bool,
            fingerprint_farbling: bool,
            send_privacy_headers: bool,
            restore_session: bool,
            show_bookmarks_bar: bool,
            clear_history_on_exit: bool,
            clear_cookies_on_exit: bool,
            intercept_downloads: bool,
            download_connections: usize,
            video_quality: String,
            max_download_mbps: u32,
            watch_clipboard: bool,
            custom_search_template: Option<String>,
            home_url: Option<String>,
            google_client_id: Option<String>,
            update_repo: Option<String>,
        },
        GoogleSignIn { client_id: String },
        GoogleSignInDone(UserProfile),
        LocalSignIn { name: String, email: String },
        SignOut,
        UpdateNetwork {
            mode: RoutingMode,
            kill_switch: bool,
            tor_level: TorSecurityLevel,
            dns_provider: Option<DnsProvider>,
            custom_doh_url: Option<String>,
            tor_socks_addr: String,
            wg_socks_addr: String,
            proxy_bypass_hosts: Option<String>,
        },
        ProbeNetwork,
        ValidateWireGuard(String),
        DlRefresh,
        DlUpdated { online: bool, tasks: Vec<serde_json::Value> },
        DlAdd { url: String, mode: String, video_quality: Option<String> },
        DlPause(String),
        DlResume(String),
        DlRemove(String),
        DlClearCompleted,
        DlOpenFolder(String),
        TitleChanged { tab_id: u64, title: String },
        PageFinished { tab_id: u64, url: String },
        DownloadCompleted { ok: bool, name: String },
        Toast { text: String, warn: bool },
        SyncToolbar,
    }

    #[derive(Debug, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum ToolbarMsg {
        Navigate { url: String },
        Back,
        Forward,
        Reload,
        Newtab,
        NewIncognitoTab,
        ReopenTab,
        SwitchTab { id: u64 },
        MoveTab { from_id: u64, to_id: u64 },
        CloseTab { id: u64 },
        CloseActiveTab,
        NextTab,
        PrevTab,
        JumpToTab { index: usize },
        ToggleBookmarksBar,
        ToggleFullscreen,
        TogglePin,
        TogglePinId { id: u64 },
        ToggleMute,
        ToggleMuteId { id: u64 },
        OpenTabMenu { id: u64, x: f64 },
        OpenGroupMenu { group_id: String, x: f64 },
        OpenMoreMenu,
        GroupToggleCollapse { group_id: String },
        OpenSwitcher,
        ToggleSplit,
        ToggleAlwaysOnTop,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        BurnAll,
        OpenBookmarkFolder { folder: String },
        SleepTabs,
        Find,
        Suggest { query: String },
        Downloads,
        DownloadVideo,
        OpenPage { page: String },
        ToggleShields,
        ToggleBookmark,
        ToggleReader,
    }

    #[derive(Debug, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum OverlayMsg {
        OverlayClose,
        GroupCreateAndAdd { tab_id: u64, name: String, color: String },
        TabAddToGroup { tab_id: u64, group_id: String },
        TabUngroup { tab_id: u64 },
        GroupRename { group_id: String, name: String },
        GroupRecolor { group_id: String, color: String },
        GroupToggleCollapse { group_id: String },
        GroupUngroupAll { group_id: String },
        GroupCloseAll { group_id: String },
        TogglePinId { id: u64 },
        ToggleMuteId { id: u64 },
        DuplicateTab { id: u64 },
        ToggleSplitWith { id: u64 },
        ToggleSleepId { id: u64 },
        CloseOtherTabs { id: u64 },
        CloseTab { id: u64 },
        SwitchTab { id: u64 },
        Navigate { url: String },
        NewIncognitoTab,
        OpenSwitcher,
        ToggleSplit,
        SleepTabs,
        ToggleAlwaysOnTop,
        BurnAll,
    }

    #[derive(Debug, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum PageMsg {
        Shortcut { action: String },
        PageNavigate { url: String },
        PageOpenDownloads,
        AddBookmark {
            url: String,
            title: String,
            #[serde(default)]
            folder: Option<String>,
        },
        AddBookmarkFolder { name: String },
        RenameBookmarkFolder { old_name: String, new_name: String },
        DeleteBookmarkFolder { name: String },
        MoveBookmarkFolder {
            id: String,
            #[serde(default)]
            folder: Option<String>,
        },
        RemoveBookmark { id: String },
        ExportBookmarks,
        ImportBookmarks { html: String },
        RemoveHistory { url: String },
        ClearHistory,
        ResetAllowlist,
        ResetTotals,
        ResetSettings,
        OpenDefaultBrowserSettings,
        CheckUpdates,
        ApplyUpdate,
        UpdateFilters,
        SaveNewTabBg {
            preset: String,
            #[serde(default)]
            url: Option<String>,
            dim: u8,
            blur: u8,
            show_stats: bool,
            show_links: bool,
        },
        UploadNewTabBg { data_url: String },
        ClearNewTabBgUpload { preset: String },
        ExtInstallPath { path: String },
        ExtInstallArchive { filename: String, data_url: String },
        ExtToggle { id: String, enabled: bool },
        ExtRemove { id: String },
        ExtRefresh,
        ExtOpenFolder,
        UpdateSettings {
            search_engine: SearchEngine,
            #[serde(default)]
            theme: BrowserTheme,
            #[serde(default = "default_ember_mins")]
            ember_minutes: u32,
            #[serde(default = "default_true_flag")]
            auto_sleep_tabs: bool,
            #[serde(default)]
            auto_sleep_ram_mb: u64,
            block_ads_globally: bool,
            #[serde(default = "default_true_flag")]
            https_upgrade: bool,
            #[serde(default = "default_true_flag")]
            strip_trackers: bool,
            #[serde(default = "default_true_flag")]
            fingerprint_farbling: bool,
            #[serde(default = "default_true_flag")]
            send_privacy_headers: bool,
            #[serde(default = "default_true_flag")]
            restore_session: bool,
            #[serde(default = "default_true_flag")]
            show_bookmarks_bar: bool,
            #[serde(default)]
            clear_history_on_exit: bool,
            #[serde(default)]
            clear_cookies_on_exit: bool,
            intercept_downloads: bool,
            #[serde(default = "default_conns")]
            download_connections: usize,
            #[serde(default)]
            video_quality: Option<String>,
            #[serde(default)]
            max_download_mbps: u32,
            #[serde(default)]
            watch_clipboard: bool,
            #[serde(default)]
            custom_search_template: Option<String>,
            #[serde(default)]
            home_url: Option<String>,
            #[serde(default)]
            google_client_id: Option<String>,
            #[serde(default)]
            update_repo: Option<String>,
        },
        GoogleSignIn { client_id: String },
        LocalSignIn { name: String, email: String },
        SignOut,
        UpdateNetwork {
            mode: RoutingMode,
            kill_switch: bool,
            tor_level: TorSecurityLevel,
            #[serde(default)]
            dns_provider: Option<DnsProvider>,
            #[serde(default)]
            custom_doh_url: Option<String>,
            tor_socks_addr: String,
            #[serde(default)]
            wg_socks_addr: String,
            #[serde(default)]
            proxy_bypass_hosts: Option<String>,
        },
        ProbeNetwork,
        ValidateWg { conf: String },
        DlRefresh,
        DlAdd {
            url: String,
            mode: String,
            #[serde(default)]
            video_quality: Option<String>,
        },
        DlPause { id: String },
        DlResume { id: String },
        DlRemove { id: String },
        DlClearCompleted,
        DlOpenFolder { path: String },
    }

    struct Tab {
        id: u64,
        webview: WebView,
        url: Rc<RefCell<String>>,
        expect_internal_data: Rc<RefCell<bool>>,
        title: String,
        last_redirect: Rc<RefCell<Option<String>>>,
        incognito: bool,
        pinned: bool,
        muted: bool,
        sleeping: bool,
        group_id: Option<String>,
        ember_expires_at: Option<Instant>,
        last_active: Instant,
    }

    fn default_ember_mins() -> u32 {
        15
    }

    fn url_host(raw: &str) -> Option<String> {
        url::Url::parse(raw)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
    }

    fn apply_tab_zoom(tab: &Tab, zoom: f64) {
        #[cfg(target_os = "windows")]
        {
            use wry::WebViewExtWindows;
            unsafe {
                let _ = tab.webview.controller().SetZoomFactor(zoom.clamp(0.5, 3.0));
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (tab, zoom);
        }
    }

    fn set_tab_muted(tab: &mut Tab, muted: bool) {
        tab.muted = muted;
        #[cfg(target_os = "windows")]
        {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
            use windows_core::Interface;
            use wry::WebViewExtWindows;
            if let Ok(wv8) = tab.webview.webview().cast::<ICoreWebView2_8>() {
                unsafe {
                    let _ = wv8.SetIsMuted(muted);
                }
            }
        }
    }

    fn is_tab_playing_audio(tab: &Tab) -> bool {
        #[cfg(target_os = "windows")]
        {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
            use windows_core::{Interface, BOOL};
            use wry::WebViewExtWindows;
            if let Ok(wv8) = tab.webview.webview().cast::<ICoreWebView2_8>() {
                let mut playing = BOOL(0);
                unsafe {
                    if wv8.IsDocumentPlayingAudio(&mut playing).is_ok() {
                        return playing.as_bool();
                    }
                }
            }
            false
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = tab;
            false
        }
    }

    fn cleanup_ember_profile(tabs: &[Tab], dir: &std::path::Path) {
        if !tabs.iter().any(|t| t.incognito) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    fn delete_all_cookies(tab: &Tab) {
        #[cfg(target_os = "windows")]
        {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_2;
            use windows_core::Interface;
            use wry::WebViewExtWindows;
            if let Ok(wv2) = tab.webview.webview().cast::<ICoreWebView2_2>() {
                unsafe {
                    if let Ok(cm) = wv2.CookieManager() {
                        let _ = cm.DeleteAllCookies();
                    }
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = tab;
        }
    }

    fn set_tab_sleep(tab: &mut Tab, sleep: bool) {
        if tab.sleeping == sleep {
            return;
        }
        tab.sleeping = sleep;
        #[cfg(target_os = "windows")]
        {
            use wry::{MemoryUsageLevel, WebViewExtWindows};
            let level = if sleep {
                MemoryUsageLevel::Low
            } else {
                MemoryUsageLevel::Normal
            };
            let _ = tab.webview.set_memory_usage_level(level);
        }
    }

    /// Raise the overlay WebView above tab WebViews in child-window z-order.
    /// The overlay is created before tabs, so without this its menu is clipped.
    fn raise_overlay(overlay: &WebView) {
        #[cfg(target_os = "windows")]
        {
            use wry::WebViewExtWindows;
            #[link(name = "user32")]
            unsafe extern "system" {
                fn SetWindowPos(
                    hwnd: isize,
                    insert_after: isize,
                    x: i32,
                    y: i32,
                    cx: i32,
                    cy: i32,
                    flags: u32,
                ) -> i32;
            }
            unsafe {
                let hwnd = overlay.hwnd().0 as isize;
                // HWND_TOP, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW
                SetWindowPos(hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040);
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = overlay;
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect {
            position: LogicalPosition::new(x, y).into(),
            size: LogicalSize::new(w.max(1.0), h.max(1.0)).into(),
        }
    }

    fn is_daemon_url(url: &str, port: u16) -> bool {
        let Ok(parsed) = url::Url::parse(url) else {
            return false;
        };
        parsed.scheme() == "http"
            && matches!(parsed.host_str(), Some("127.0.0.1") | Some("localhost"))
            && parsed.port_or_known_default() == Some(port)
    }

    fn is_inert_scheme(url: &str) -> bool {
        url.starts_with("about:") || url.starts_with("data:") || url.starts_with("blob:")
    }

    fn daemon_is_listening(port: u16) -> bool {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok()
    }

    fn extensions_dir() -> std::path::PathBuf {
        let dir = portable_data_dir()
            .or_else(|| AppConfig::data_dir().ok())
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("extensions");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    pub(super) fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> Result<()> {
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            if ty.is_symlink() {
                continue;
            }
            let target = dst.join(entry.file_name());
            if ty.is_dir() {
                copy_dir_recursive(&entry.path(), &target)?;
            } else if ty.is_file() {
                std::fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    fn wv2_refresh_extensions(tab: &Tab, proxy: EventLoopProxy<BrowserEvent>) {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Profile7, ICoreWebView2_13,
        };
        use webview2_com::{take_pwstr, ProfileGetBrowserExtensionsCompletedHandler};
        use windows_core::{Interface, BOOL, PWSTR};
        use wry::WebViewExtWindows;

        let Ok(wv13) = tab.webview.webview().cast::<ICoreWebView2_13>() else {
            return;
        };
        let Ok(profile) = (unsafe { wv13.Profile() }) else {
            return;
        };
        let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() else {
            return;
        };
        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
            move |hr, list_opt| {
                let mut items = Vec::new();
                if hr.is_ok() {
                    if let Some(list) = list_opt {
                        unsafe {
                            let mut count = 0u32;
                            if list.Count(&mut count).is_ok() {
                                for i in 0..count {
                                    if let Ok(ext) = list.GetValueAtIndex(i) {
                                        let mut id_p = PWSTR::null();
                                        let mut name_p = PWSTR::null();
                                        let mut en = BOOL(0);
                                        let id = if ext.Id(&mut id_p).is_ok() && !id_p.is_null() {
                                            take_pwstr(id_p)
                                        } else {
                                            String::new()
                                        };
                                        let name = if ext.Name(&mut name_p).is_ok() && !name_p.is_null() {
                                            take_pwstr(name_p)
                                        } else {
                                            id.clone()
                                        };
                                        let _ = ext.IsEnabled(&mut en);
                                        items.push(serde_json::json!({
                                            "id": id,
                                            "name": name,
                                            "enabled": en.as_bool(),
                                        }));
                                    }
                                }
                            }
                        }
                    }
                }
                let _ = proxy.send_event(BrowserEvent::ExtUpdated(items));
                Ok(())
            },
        ));
        unsafe {
            let _ = profile7.GetBrowserExtensions(&handler);
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn wv2_refresh_extensions(_tab: &Tab, proxy: EventLoopProxy<BrowserEvent>) {
        let _ = proxy.send_event(BrowserEvent::ExtUpdated(Vec::new()));
    }

    #[cfg(target_os = "windows")]
    fn wv2_add_extension(tab: &Tab, ext_path: &std::path::Path, proxy: EventLoopProxy<BrowserEvent>) {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Profile7, ICoreWebView2_13,
        };
        use webview2_com::ProfileAddBrowserExtensionCompletedHandler;
        use windows_core::{Interface, HSTRING};
        use wry::WebViewExtWindows;

        let Ok(wv13) = tab.webview.webview().cast::<ICoreWebView2_13>() else {
            return;
        };
        let Ok(profile) = (unsafe { wv13.Profile() }) else {
            return;
        };
        let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() else {
            return;
        };
        let path_hs = HSTRING::from(ext_path);
        let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(
            move |hr, _ext| {
                if hr.is_ok() {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: "Chrome extension installed!".to_string(),
                        warn: false,
                    });
                    let _ = proxy.send_event(BrowserEvent::ExtRefresh);
                } else {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: "Extension load failed (check manifest.json)".to_string(),
                        warn: true,
                    });
                }
                Ok(())
            },
        ));
        unsafe {
            let _ = profile7.AddBrowserExtension(&path_hs, &handler);
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn wv2_add_extension(_tab: &Tab, _ext_path: &std::path::Path, proxy: EventLoopProxy<BrowserEvent>) {
        let _ = proxy.send_event(BrowserEvent::Toast {
            text: "WebView2 extensions are Windows-only; copied to extensions/".to_string(),
            warn: false,
        });
    }

    #[cfg(target_os = "windows")]
    fn wv2_toggle_or_remove_extension(
        tab: &Tab,
        target_id: String,
        enable: Option<bool>,
        proxy: EventLoopProxy<BrowserEvent>,
    ) {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Profile7, ICoreWebView2_13,
        };
        use webview2_com::{
            take_pwstr, BrowserExtensionEnableCompletedHandler,
            BrowserExtensionRemoveCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
        };
        use windows_core::{Interface, PWSTR};
        use wry::WebViewExtWindows;

        let Ok(wv13) = tab.webview.webview().cast::<ICoreWebView2_13>() else {
            return;
        };
        let Ok(profile) = (unsafe { wv13.Profile() }) else {
            return;
        };
        let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() else {
            return;
        };
        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
            move |hr, list_opt| {
                if hr.is_ok() {
                    if let Some(list) = list_opt {
                        unsafe {
                            let mut count = 0u32;
                            if list.Count(&mut count).is_ok() {
                                for i in 0..count {
                                    if let Ok(ext) = list.GetValueAtIndex(i) {
                                        let mut id_p = PWSTR::null();
                                        let id = if ext.Id(&mut id_p).is_ok() && !id_p.is_null() {
                                            take_pwstr(id_p)
                                        } else {
                                            String::new()
                                        };
                                        if id == target_id {
                                            let px = proxy.clone();
                                            match enable {
                                                Some(en) => {
                                                    let h = BrowserExtensionEnableCompletedHandler::create(Box::new(move |_| {
                                                        let _ = px.send_event(BrowserEvent::ExtRefresh);
                                                        Ok(())
                                                    }));
                                                    let _ = ext.Enable(en, &h);
                                                }
                                                None => {
                                                    let h = BrowserExtensionRemoveCompletedHandler::create(Box::new(move |_| {
                                                        let _ = px.send_event(BrowserEvent::ExtRefresh);
                                                        Ok(())
                                                    }));
                                                    let _ = ext.Remove(&h);
                                                }
                                            }
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(())
            },
        ));
        unsafe {
            let _ = profile7.GetBrowserExtensions(&handler);
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn wv2_toggle_or_remove_extension(
        _tab: &Tab,
        _target_id: String,
        _enable: Option<bool>,
        _proxy: EventLoopProxy<BrowserEvent>,
    ) {
    }

    fn internal_html(page: &str) -> (&'static str, &'static str) {
        match page {
            INTERNAL_BOOKMARKS => (pages::BOOKMARKS_HTML, "Bookmarks"),
            INTERNAL_HISTORY => (pages::HISTORY_HTML, "History"),
            INTERNAL_SETTINGS => (pages::SETTINGS_HTML, "Settings"),
            INTERNAL_LOGIN => (pages::LOGIN_HTML, "Account"),
            INTERNAL_NETWORK => (pages::NETWORK_HTML, "Network & Anonymity"),
            INTERNAL_DOWNLOADS => (pages::DOWNLOADS_HTML, "Downloads"),
            INTERNAL_CHECK => (pages::CHECK_HTML, "Privacy & Leak Check"),
            INTERNAL_ABOUT => (pages::ABOUT_HTML, "About Kestrel"),
            INTERNAL_EXTENSIONS => (pages::EXTENSIONS_HTML, "Extensions"),
            _ => (pages::NEWTAB_HTML, "New Tab"),
        }
    }

    fn newtab_bg_paths() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
        let dir = portable_data_dir().or_else(|| AppConfig::data_dir().ok())?;
        Some((dir.join("custom_bg.bin"), dir.join("custom_bg.mime")))
    }

    fn save_newtab_bg_upload(data_url: &str) -> Result<()> {
        let (bin_path, mime_path) =
            newtab_bg_paths().ok_or_else(|| anyhow::anyhow!("no data directory"))?;
        let (header, b64) = data_url
            .split_once(";base64,")
            .ok_or_else(|| anyhow::anyhow!("invalid image data URL"))?;
        let mime = header
            .strip_prefix("data:")
            .ok_or_else(|| anyhow::anyhow!("missing data: prefix"))?
            .to_ascii_lowercase();
        if !matches!(
            mime.as_str(),
            "image/png" | "image/jpeg" | "image/webp" | "image/gif"
        ) {
            anyhow::bail!("unsupported image type: {mime}");
        }
        use base64::Engine;
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim())?;
        if bytes.len() > 12 * 1024 * 1024 {
            anyhow::bail!("image exceeds 12 MB limit");
        }
        if let Some(parent) = bin_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(bin_path, bytes)?;
        std::fs::write(mime_path, mime)?;
        Ok(())
    }

    fn load_newtab_bg_data_url() -> Option<String> {
        let (bin_path, mime_path) = newtab_bg_paths()?;
        let bytes = std::fs::read(bin_path).ok()?;
        let mime = std::fs::read_to_string(mime_path).ok()?;
        let mime = mime.trim();
        if !matches!(mime, "image/png" | "image/jpeg" | "image/webp" | "image/gif") {
            return None;
        }
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        Some(format!("data:{mime};base64,{b64}"))
    }

    fn clear_newtab_bg_upload_files() {
        if let Some((bin_path, mime_path)) = newtab_bg_paths() {
            let _ = std::fs::remove_file(bin_path);
            let _ = std::fs::remove_file(mime_path);
        }
    }

    fn render_internal_page(
        tab: &Tab,
        store: &BrowserStore,
        ctrl: &BrowserController,
        selected_bookmark_folder: Option<&str>,
    ) {
        let url = tab.url.borrow().clone();
        if !is_internal_page(&url) {
            return;
        }
        let is_newtab = url == INTERNAL_NEWTAB;
        let is_bookmarks = url == INTERNAL_BOOKMARKS;
        let is_history = url == INTERNAL_HISTORY;
        let is_settings = url == INTERNAL_SETTINGS;
        let is_network = url == INTERNAL_NETWORK;
        let is_downloads = url == INTERNAL_DOWNLOADS;
        let is_ext = url == INTERNAL_EXTENSIONS;
        let is_check = url == INTERNAL_CHECK;
        let is_login = url == INTERNAL_LOGIN;

        let mut payload = serde_json::Map::new();
        payload.insert("version".into(), serde_json::json!(env!("CARGO_PKG_VERSION")));
        if is_newtab || is_settings || is_check || is_login {
            payload.insert("settings".into(), serde_json::json!(store.data.settings));
        }
        if is_newtab || is_settings || is_check {
            payload.insert("globalEnabled".into(), serde_json::json!(ctrl.global_enabled()));
            payload.insert("ruleCount".into(), serde_json::json!(ctrl.rule_count()));
            payload.insert("totals".into(), serde_json::json!(store.data.totals));
        }
        if is_newtab || is_bookmarks {
            payload.insert("bookmarks".into(), serde_json::json!(store.data.bookmarks));
        }
        if is_bookmarks {
            payload.insert("bookmarkFolders".into(), serde_json::json!(store.data.bookmark_folders));
            payload.insert("selectedBookmarkFolder".into(), serde_json::json!(selected_bookmark_folder));
        }
        if is_history {
            payload.insert("history".into(), serde_json::json!(store.data.history));
        }
        if is_settings {
            let mut hosts: Vec<String> = store.data.disabled_shield_hosts.iter().cloned().collect();
            hosts.sort();
            payload.insert("disabledHosts".into(), serde_json::json!(hosts));
            payload.insert("historyCount".into(), serde_json::json!(store.data.history.len()));
        }
        if is_settings || is_login {
            payload.insert("profile".into(), serde_json::json!(store.data.profile));
        }
        if is_newtab && store.data.settings.newtab_bg_use_upload {
            payload.insert("newtabBgDataUrl".into(), serde_json::json!(load_newtab_bg_data_url()));
        } else if is_newtab {
            payload.insert("newtabBgDataUrl".into(), serde_json::Value::Null);
        }
        if is_ext {
            let ext_list = AEGIS
                .get()
                .and_then(|a| a.extensions.lock().ok().map(|e| e.clone()))
                .unwrap_or_default();
            payload.insert("extensions".into(), serde_json::json!(ext_list));
            payload.insert("extensionsDir".into(), serde_json::json!(extensions_dir().to_string_lossy().to_string()));
        }
        if is_settings || is_network || is_check || is_downloads {
            if let Some(aegis) = AEGIS.get() {
                if is_settings || is_network || is_check {
                    let tripped = aegis
                        .net_ctrl
                        .try_read()
                        .map(|n| n.is_kill_switch_tripped())
                        .unwrap_or(false);
                    let health = aegis.health.lock().map(|h| *h).unwrap_or_default();
                    let wg = aegis
                        .wg_msg
                        .lock()
                        .ok()
                        .and_then(|m| m.as_ref().map(|(ok, text)| serde_json::json!({ "ok": ok, "text": text })));
                    payload.insert("network".into(), serde_json::json!(store.data.network));
                    payload.insert("proxyAddr".into(), serde_json::json!(aegis.handle.local_addr().to_string()));
                    payload.insert("proxyStats".into(), serde_json::json!(aegis.handle.stats()));
                    payload.insert("netHealth".into(), serde_json::json!(health));
                    payload.insert("killSwitchTripped".into(), serde_json::json!(tripped));
                    payload.insert("wgMessage".into(), serde_json::json!(wg));
                }
                if is_downloads {
                    let (don, dtasks) = aegis
                        .downloads
                        .lock()
                        .map(|d| d.clone())
                        .unwrap_or((false, Vec::new()));
                    payload.insert("downloadsOnline".into(), serde_json::json!(don));
                    payload.insert("downloads".into(), serde_json::json!(dtasks));
                }
            }
        }
        if url == INTERNAL_ABOUT || is_settings || is_newtab {
            let upd = AEGIS.get().and_then(|a| a.update.lock().ok().and_then(|u| u.as_ref().map(|i| i.tag.clone())));
            payload.insert("updateAvailable".into(), serde_json::json!(upd));
        }
        let payload = serde_json::Value::Object(payload);
        if let Ok(json) = serde_json::to_string(&payload) {
            let js = format!("window.fluxdlPage && window.fluxdlPage.render({json});");
            let _ = tab.webview.evaluate_script(&js);
        }
    }

    #[cfg(target_os = "windows")]
    fn current_ram_mb() -> u64 {
        #[repr(C)]
        struct ProcessMemoryCounters {
            cb: u32,
            page_fault_count: u32,
            peak_working_set_size: usize,
            working_set_size: usize,
            quota_peak_paged_pool_usage: usize,
            quota_paged_pool_usage: usize,
            quota_peak_non_paged_pool_usage: usize,
            quota_non_paged_pool_usage: usize,
            pagefile_usage: usize,
            peak_pagefile_usage: usize,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> isize;
        }
        #[link(name = "psapi")]
        unsafe extern "system" {
            fn GetProcessMemoryInfo(
                process: isize,
                ppsmemcounters: *mut ProcessMemoryCounters,
                cb: u32,
            ) -> i32;
        }
        unsafe {
            let mut pmc = std::mem::zeroed::<ProcessMemoryCounters>();
            pmc.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
            if GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
                (pmc.working_set_size as u64) / (1024 * 1024)
            } else {
                0
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn current_ram_mb() -> u64 {
        let Ok(s) = std::fs::read_to_string("/proc/self/status") else {
            return 0;
        };
        for line in s.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(kb) = rest.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) {
                    return kb / 1024;
                }
            }
        }
        0
    }

    #[allow(clippy::too_many_arguments)]
    fn sync_toolbar(
        toolbar: &WebView,
        window: &Window,
        tabs: &[Tab],
        groups: &[TabGroupInfo],
        active_id: u64,
        split_active: bool,
        always_on_top: bool,
        include_bookmarks: bool,
        ctrl: &BrowserController,
        store: &BrowserStore,
        toast: Option<(&str, bool)>,
    ) {
        let active = tabs.iter().find(|t| t.id == active_id);
        let active_url = active
            .map(|t| t.url.borrow().clone())
            .unwrap_or_else(|| INTERNAL_NEWTAB.to_string());
        let active_title = active.map(|t| t.title.as_str()).unwrap_or("New Tab");

        window.set_title(&format!("{active_title} — Kestrel"));

        let stats = if is_internal_page(&active_url) {
            fluxdl_shields::HostShieldStats {
                shields_up: ctrl.global_enabled(),
                blocked_requests: store.data.totals.blocked_requests,
                upgraded_https: store.data.totals.upgraded_https,
                stripped_params: store.data.totals.stripped_params,
            }
        } else {
            ctrl.stats_for_url(&active_url)
        };

        let is_https = is_internal_page(&active_url)
            || active_url.starts_with("https://")
            || active_url.starts_with("http://127.0.0.1");
        let bookmarked = !is_internal_page(&active_url) && store.is_bookmarked(&active_url);

        let now = Instant::now();
        let tab_list: Vec<serde_json::Value> = tabs
            .iter()
            .map(|t| {
                let ember_mins = t
                    .ember_expires_at
                    .map(|exp| exp.saturating_duration_since(now).as_secs().div_ceil(60));
                serde_json::json!({
                    "id": t.id,
                    "title": t.title,
                    "url": *t.url.borrow(),
                    "incognito": t.incognito,
                    "pinned": t.pinned,
                    "muted": t.muted,
                    "playingAudio": if t.sleeping { false } else { is_tab_playing_audio(t) },
                    "groupId": t.group_id,
                    "sleeping": t.sleeping,
                    "emberMins": ember_mins,
                })
            })
            .collect();
        let sleeping_count = tabs.iter().filter(|t| t.sleeping).count();
        let active_zoom_pct = url_host(&active_url)
            .map(|h| (store.get_site_zoom(&h) * 100.0).round() as i64)
            .unwrap_or(100);

        let (net_label, kill_tripped) = if let Some(aegis) = AEGIS.get() {
            if let Ok(nc) = aegis.net_ctrl.try_read() {
                (nc.policy.mode.label().to_string(), nc.is_kill_switch_tripped())
            } else {
                (store.data.network.mode.label().to_string(), false)
            }
        } else {
            (store.data.network.mode.label().to_string(), false)
        };

        let mut payload = serde_json::json!({
            "tabs": tab_list,
            "groups": groups,
            "activeId": active_id,
            "url": active_url,
            "blocked": stats.blocked_requests,
            "shieldsUp": stats.shields_up,
            "isHttps": is_https,
            "bookmarked": bookmarked,
            "incognito": active.map(|t| t.incognito).unwrap_or(false),
            "profile": store.data.profile,
            "theme": store.data.settings.theme.key(),
            "sleepingCount": sleeping_count,
            "ramMb": current_ram_mb(),
            "zoomPct": active_zoom_pct,
            "alwaysOnTop": always_on_top,
            "splitActive": split_active,
            "showBookmarksBar": store.data.settings.show_bookmarks_bar,
            "netLabel": net_label,
            "killSwitchTripped": kill_tripped,
        });
        if include_bookmarks {
            payload["bookmarks"] = serde_json::json!(store.data.bookmarks);
            payload["bookmarkFolders"] = serde_json::json!(store.data.bookmark_folders);
        }
        if let Some((msg, warn)) = toast {
            payload["toast"] = serde_json::Value::String(msg.to_string());
            payload["toastWarn"] = serde_json::Value::Bool(warn);
        }
        if let Ok(json) = serde_json::to_string(&payload) {
            let script = format!("window.fluxdlToolbar && window.fluxdlToolbar.update({json});");
            let _ = toolbar.evaluate_script(&script);
        }
    }

    fn forward_to_daemon_with_mode(
        url: String,
        mode: AddMode,
        video_quality: Option<String>,
        max_speed_mbps: Option<u32>,
        label: String,
        proxy: EventLoopProxy<BrowserEvent>,
    ) {
        std::thread::spawn(move || {
            let cfg = match AppConfig::load_or_create() {
                Ok(c) => c,
                Err(e) => {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: format!("Config error: {e}"),
                        warn: true,
                    });
                    return;
                }
            };
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: format!("Runtime error: {e}"),
                        warn: true,
                    });
                    return;
                }
            };
            let endpoint = format!("http://127.0.0.1:{}/api/tasks", cfg.port);
            let req_body = AddLinkRequest {
                url,
                mode,
                dest_dir: None,
                connections: Some(cfg.max_http_connections.max(16)),
                video_quality,
                max_speed_mbps,
            };
            let res = rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(3))
                    .build()?;
                client
                    .post(&endpoint)
                    .bearer_auth(&cfg.auth_token)
                    .json(&req_body)
                    .send()
                    .await
            });
            match res {
                Ok(r) if r.status().is_success() => {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: format!("Queued {label} in FluxDL"),
                        warn: false,
                    });
                }
                Ok(r) => {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: format!("FluxDL rejected ({})", r.status()),
                        warn: true,
                    });
                }
                Err(_) => {
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: format!("FluxDL daemon offline (port {})", cfg.port),
                        warn: true,
                    });
                }
            }
        });
    }

    fn poll_daemon_downloads(proxy: EventLoopProxy<BrowserEvent>) {
        std::thread::spawn(move || {
            let Ok(cfg) = AppConfig::load_or_create() else {
                let _ = proxy.send_event(BrowserEvent::DlUpdated {
                    online: false,
                    tasks: Vec::new(),
                });
                return;
            };
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let url = format!("http://127.0.0.1:{}/api/tasks", cfg.port);
            let res = rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(2))
                    .build()?;
                client.get(&url).bearer_auth(&cfg.auth_token).send().await
            });
            match res {
                Ok(r) if r.status().is_success() => {
                    let tasks = rt
                        .block_on(r.json::<Vec<serde_json::Value>>())
                        .unwrap_or_default();
                    let _ = proxy.send_event(BrowserEvent::DlUpdated {
                        online: true,
                        tasks,
                    });
                }
                _ => {
                    let _ = proxy.send_event(BrowserEvent::DlUpdated {
                        online: false,
                        tasks: Vec::new(),
                    });
                }
            }
        });
    }

    fn daemon_task_action(method: reqwest::Method, path_suffix: String, proxy: EventLoopProxy<BrowserEvent>) {
        std::thread::spawn(move || {
            let Ok(cfg) = AppConfig::load_or_create() else {
                return;
            };
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let url = format!("http://127.0.0.1:{}{path_suffix}", cfg.port);
            let _ = rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(3))
                    .build()?;
                client
                    .request(method, &url)
                    .bearer_auth(&cfg.auth_token)
                    .send()
                    .await
            });
            poll_daemon_downloads(proxy);
        });
    }

    fn daemon_clear_completed(proxy: EventLoopProxy<BrowserEvent>) {
        std::thread::spawn(move || {
            let Ok(cfg) = AppConfig::load_or_create() else {
                return;
            };
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let base = format!("http://127.0.0.1:{}", cfg.port);
            let _ = rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(3))
                    .build()?;
                let resp = client
                    .get(format!("{base}/api/tasks"))
                    .bearer_auth(&cfg.auth_token)
                    .send()
                    .await?;
                let tasks: Vec<serde_json::Value> = resp.json().await.unwrap_or_default();
                for t in tasks {
                    let is_done = t
                        .get("status")
                        .and_then(|s| s.get("state"))
                        .and_then(|v| v.as_str())
                        == Some("completed");
                    if is_done {
                        if let Some(id) = t.get("id").and_then(|v| v.as_str()) {
                            let _ = client
                                .delete(format!("{base}/api/tasks/{id}"))
                                .bearer_auth(&cfg.auth_token)
                                .send()
                                .await;
                        }
                    }
                }
                Ok::<(), anyhow::Error>(())
            });
            poll_daemon_downloads(proxy);
        });
    }

    fn forward_to_daemon(url: String, label: String, proxy: EventLoopProxy<BrowserEvent>) {
        forward_to_daemon_with_mode(url, AddMode::Auto, None, None, label, proxy);
    }

    #[cfg(target_os = "windows")]
    fn attach_network_adblock(
        webview: &WebView,
        tab_url: Rc<RefCell<String>>,
        ctrl: Rc<RefCell<BrowserController>>,
        store: Rc<RefCell<BrowserStore>>,
        daemon_port: u16,
        proxy: EventLoopProxy<BrowserEvent>,
    ) {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
        };
        use webview2_com::{take_pwstr, WebResourceRequestedEventHandler};
        use windows_core::{w, PWSTR};
        use wry::WebViewExtWindows;

        let _ = webview.set_theme(wry::Theme::Dark);
        let core = webview.webview();
        let env = webview.environment();

        unsafe {
            let _ = core.AddWebResourceRequestedFilter(
                w!("*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
            let mut token = 0i64;
            let _ = core.add_WebResourceRequested(
                &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                    let _ = args.ResourceContext(&mut ctx);
                    if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
                        return Ok(());
                    }
                    let Ok(req) = args.Request() else {
                        return Ok(());
                    };
                    let mut uri_ptr = PWSTR::null();
                    if req.Uri(&mut uri_ptr).is_err() || uri_ptr.is_null() {
                        return Ok(());
                    }
                    let uri = take_pwstr(uri_ptr);
                    if is_inert_scheme(&uri) || is_daemon_url(&uri, daemon_port) {
                        return Ok(());
                    }
                    let page_url = tab_url.borrow().clone();
                    if is_internal_page(&page_url) || is_daemon_url(&page_url, daemon_port) {
                        return Ok(());
                    }
                    let rtype = if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT {
                        "script"
                    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE {
                        "image"
                    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET {
                        "stylesheet"
                    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT {
                        "font"
                    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA {
                        "media"
                    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
                        || ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH
                    {
                        "xmlhttprequest"
                    } else {
                        "other"
                    };

                    let blocked = ctrl
                        .borrow_mut()
                        .should_block_subresource(&uri, &page_url, rtype);
                    if blocked {
                        store.borrow_mut().add_blocked(1);
                        if let Ok(resp) =
                            env.CreateWebResourceResponse(None, 403, w!("Blocked"), w!(""))
                        {
                            let _ = args.SetResponse(&resp);
                        }
                        let _ = proxy.send_event(BrowserEvent::SyncToolbar);
                    }
                    Ok(())
                })),
                &mut token,
            );
        }
    }

    #[cfg(target_os = "windows")]
    fn attach_webview2_shortcuts(webview: &WebView, proxy: EventLoopProxy<BrowserEvent>) {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
        };
        use webview2_com::AcceleratorKeyPressedEventHandler;
        use wry::WebViewExtWindows;

        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetKeyState(n_virt_key: i32) -> i16;
        }
        let key_down = |vk: i32| unsafe { (GetKeyState(vk) as u16 & 0x8000) != 0 };

        let controller = webview.controller();
        let mut token = 0i64;
        unsafe {
            let _ = controller.add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut kind = Default::default();
                    let _ = args.KeyEventKind(&mut kind);
                    if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                    {
                        return Ok(());
                    }
                    let mut vk = 0u32;
                    let _ = args.VirtualKey(&mut vk);
                    let ctrl = key_down(0x11);
                    let shift = key_down(0x10);
                    let alt = key_down(0x12);

                    let ev = match (ctrl, shift, alt, vk) {
                        // Function keys
                        (false, false, false, 0x74) => Some(BrowserEvent::Reload), // F5
                        (false, false, false, 0x75) => Some(BrowserEvent::FocusOmnibox), // F6
                        (false, false, false, 0x7A) => Some(BrowserEvent::ToggleFullscreen), // F11
                        // Alt shortcuts
                        (false, false, true, 0x25) => Some(BrowserEvent::Back), // Alt+Left
                        (false, false, true, 0x27) => Some(BrowserEvent::Forward), // Alt+Right
                        (false, false, true, 0x44) => Some(BrowserEvent::FocusOmnibox), // Alt+D
                        (false, false, true, 0x4D) => Some(BrowserEvent::ToggleMuteActive), // Alt+M
                        (false, false, true, 0x50) => Some(BrowserEvent::TogglePinActive), // Alt+P
                        (false, false, true, 0x53) => Some(BrowserEvent::ToggleSplit), // Alt+S
                        // Ctrl+Shift shortcuts
                        (true, true, false, 0x54) => Some(BrowserEvent::ReopenClosedTab), // Ctrl+Shift+T
                        (true, true, false, 0x4E) => Some(BrowserEvent::NewIncognitoTab(None)), // Ctrl+Shift+N
                        (true, true, false, 0x41) => Some(BrowserEvent::OpenSwitcher), // Ctrl+Shift+A
                        (true, true, false, 0x42) => Some(BrowserEvent::ToggleBookmarksBar), // Ctrl+Shift+B
                        (true, true, false, 0x52) => Some(BrowserEvent::Reload), // Ctrl+Shift+R
                        (true, true, false, 0x09) => Some(BrowserEvent::PrevTab), // Ctrl+Shift+Tab
                        // Ctrl shortcuts
                        (true, false, false, 0x54) => Some(BrowserEvent::NewTab(None)), // Ctrl+T
                        (true, false, false, 0x57) => Some(BrowserEvent::CloseActiveTab), // Ctrl+W
                        (true, false, false, 0x4C) => Some(BrowserEvent::FocusOmnibox), // Ctrl+L
                        (true, false, false, 0x46) => Some(BrowserEvent::FindInPage), // Ctrl+F
                        (true, false, false, 0x52) => Some(BrowserEvent::Reload), // Ctrl+R
                        (true, false, false, 0x44) => Some(BrowserEvent::ToggleBookmark), // Ctrl+D
                        (true, false, false, 0x48) => {
                            Some(BrowserEvent::OpenInternal(INTERNAL_HISTORY.to_string()))
                        } // Ctrl+H
                        (true, false, false, 0x42) => {
                            Some(BrowserEvent::OpenInternal(INTERNAL_BOOKMARKS.to_string()))
                        } // Ctrl+B
                        (true, false, false, 0x4A) => Some(BrowserEvent::OpenDownloads), // Ctrl+J
                        (true, false, false, 0xBC) => {
                            Some(BrowserEvent::OpenInternal(INTERNAL_SETTINGS.to_string()))
                        } // Ctrl+,
                        (true, false, false, 0x09) | (true, false, false, 0x22) => {
                            Some(BrowserEvent::NextTab)
                        } // Ctrl+Tab / Ctrl+PgDn
                        (true, false, false, 0x21) => Some(BrowserEvent::PrevTab), // Ctrl+PgUp
                        (true, _, false, 0xBB) => Some(BrowserEvent::ZoomIn), // Ctrl+= / Ctrl++
                        (true, false, false, 0xBD) => Some(BrowserEvent::ZoomOut), // Ctrl+-
                        (true, false, false, 0x30) => Some(BrowserEvent::ZoomReset), // Ctrl+0
                        (true, false, false, k @ 0x31..=0x39) => {
                            Some(BrowserEvent::JumpToTab((k - 0x31) as usize))
                        } // Ctrl+1..9
                        _ => None,
                    };
                    if let Some(ev) = ev {
                        let _ = args.SetHandled(true);
                        let _ = proxy.send_event(ev);
                    }
                    Ok(())
                })),
                &mut token,
            );
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn attach_webview2_shortcuts(_webview: &WebView, _proxy: EventLoopProxy<BrowserEvent>) {}

    #[cfg(not(target_os = "windows"))]
    fn attach_network_adblock(
        _webview: &WebView,
        _tab_url: Rc<RefCell<String>>,
        _ctrl: Rc<RefCell<BrowserController>>,
        _store: Rc<RefCell<BrowserStore>>,
        _daemon_port: u16,
        _proxy: EventLoopProxy<BrowserEvent>,
    ) {
    }

    #[allow(clippy::too_many_arguments)]
    fn create_tab(
        id: u64,
        window: &Window,
        web_context: &mut WebContext,
        ember_context: &mut WebContext,
        ctrl: &Rc<RefCell<BrowserController>>,
        store: &Rc<RefCell<BrowserStore>>,
        daemon_port: u16,
        proxy: &EventLoopProxy<BrowserEvent>,
        initial_input: Option<String>,
        visible: bool,
        incognito: bool,
        pinned: bool,
    ) -> Result<Tab> {
        let scale = window.scale_factor();
        let logical = window.inner_size().to_logical::<f64>(scale);
        let tbh = current_toolbar_height(&store.borrow());
        let bounds = rect(
            0.0,
            tbh,
            logical.width,
            (logical.height - tbh).max(1.0),
        );

        let url_state = Rc::new(RefCell::new(INTERNAL_NEWTAB.to_string()));
        let expect_internal_data = Rc::new(RefCell::new(false));
        let last_redirect = Rc::new(RefCell::new(Option::<String>::None));

        let base_script = format!(
            "{SHORTCUT_GUARD_JS}\n{}",
            ctrl.borrow().injection_script_for("https://example.com/")
        );

        let url_ipc = Rc::clone(&url_state);
        let proxy_ipc = proxy.clone();
        let url_nav = Rc::clone(&url_state);
        let expect_nav = Rc::clone(&expect_internal_data);
        let redirect_nav = Rc::clone(&last_redirect);
        let ctrl_nav = Rc::clone(ctrl);
        let store_nav = Rc::clone(store);
        let proxy_nav = proxy.clone();
        let proxy_win = proxy.clone();
        let proxy_title = proxy.clone();
        let proxy_load = proxy.clone();
        let proxy_dl = proxy.clone();
        let proxy_dl_done = proxy.clone();
        let store_dl = Rc::clone(store);

        // Ember tabs use a dedicated per-process ephemeral WebContext / user data
        // folder. WebView2's InPrivate controller API fails with 0x8007139F on
        // some WebView2 runtimes, so privacy is enforced via isolated storage,
        // cookies wiped on close, and no history/session logging.
        let base_builder = if incognito {
            WebViewBuilder::new_with_web_context(ember_context)
        } else {
            WebViewBuilder::new_with_web_context(web_context)
        };
        let base_builder = if let Some(aegis) = AEGIS.get() {
            base_builder.with_proxy_config(WryProxyConfig::Http(ProxyEndpoint {
                host: "127.0.0.1".to_string(),
                port: aegis.handle.port().to_string(),
            }))
        } else {
            base_builder
        };
        #[cfg(target_os = "windows")]
        let base_builder = {
            use wry::WebViewBuilderExtWindows;
            let mut args =
                String::from("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection");
            if let Some(aegis) = AEGIS.get() {
                args.push_str(&format!(" --proxy-server=http://127.0.0.1:{}", aegis.handle.port()));
                if let Ok(nc) = aegis.net_ctrl.try_read() {
                    if let Some(tpl) = nc
                        .policy
                        .dns_provider
                        .template_url(nc.policy.custom_doh_url.as_deref())
                    {
                        args.push_str(&format!(
                            " --dns-over-https-mode=secure --dns-over-https-templates={tpl}"
                        ));
                    }
                    let bypass = nc.policy.proxy_bypass_hosts.trim();
                    if !bypass.is_empty() && !bypass.chars().any(|c| c.is_whitespace() || c == '"') {
                        args.push_str(&format!(" --proxy-bypass-list={bypass}"));
                    }
                }
            }
            let builder = base_builder.with_additional_browser_args(&args);
            // WebView2 InPrivate mode cannot load/manage extensions; disable them
            // on the Ember environment (which has its own user data folder).
            if incognito {
                builder.with_browser_extensions_enabled(false)
            } else {
                builder
                    .with_browser_extensions_enabled(true)
                    .with_extensions_path(extensions_dir())
            }
        };
        let builder = base_builder
            .with_bounds(bounds)
            .with_visible(visible)
            .with_devtools(true)
            .with_clipboard(true)
            .with_hotkeys_zoom(true)
            .with_back_forward_navigation_gestures(true)
            .with_initialization_script(&base_script)
            .with_ipc_handler(move |req| {
                let Ok(msg) = serde_json::from_str::<PageMsg>(req.body()) else {
                    return;
                };
                if let PageMsg::Shortcut { action } = msg {
                    let ev = match action.as_str() {
                        "newtab" => Some(BrowserEvent::NewTab(None)),
                        "new_incognito_tab" => Some(BrowserEvent::NewIncognitoTab(None)),
                        "open_switcher" => Some(BrowserEvent::OpenSwitcher),
                        "zoom_in" => Some(BrowserEvent::ZoomIn),
                        "zoom_out" => Some(BrowserEvent::ZoomOut),
                        "zoom_reset" => Some(BrowserEvent::ZoomReset),
                        "toggle_pin" => Some(BrowserEvent::TogglePinActive),
                        "toggle_mute" => Some(BrowserEvent::ToggleMuteActive),
                        "toggle_split" => Some(BrowserEvent::ToggleSplit),
                        "reopen_tab" => Some(BrowserEvent::ReopenClosedTab),
                        "close_tab" => Some(BrowserEvent::CloseActiveTab),
                        "focus_omnibox" => Some(BrowserEvent::FocusOmnibox),
                        "find" => Some(BrowserEvent::FindInPage),
                        "reload" => Some(BrowserEvent::Reload),
                        "toggle_bookmark" => Some(BrowserEvent::ToggleBookmark),
                        "history" => Some(BrowserEvent::OpenInternal(INTERNAL_HISTORY.to_string())),
                        "bookmarks" => {
                            Some(BrowserEvent::OpenInternal(INTERNAL_BOOKMARKS.to_string()))
                        }
                        "downloads" => Some(BrowserEvent::OpenDownloads),
                        "next_tab" => Some(BrowserEvent::NextTab),
                        "prev_tab" => Some(BrowserEvent::PrevTab),
                        "toggle_bookmarks_bar" => Some(BrowserEvent::ToggleBookmarksBar),
                        "toggle_fullscreen" => Some(BrowserEvent::ToggleFullscreen),
                        "back" => Some(BrowserEvent::Back),
                        "forward" => Some(BrowserEvent::Forward),
                        "settings" => Some(BrowserEvent::OpenInternal(INTERNAL_SETTINGS.to_string())),
                        other if other.starts_with("jump_") => other
                            .strip_prefix("jump_")
                            .and_then(|s| s.parse::<usize>().ok())
                            .filter(|&n| (1..=9).contains(&n))
                            .map(|n| BrowserEvent::JumpToTab(n - 1)),
                        _ => None,
                    };
                    if let Some(ev) = ev {
                        let _ = proxy_ipc.send_event(ev);
                    }
                    return;
                }

                // Restrict privileged internal-page IPC strictly to fluxdl:// pages.
                if !is_internal_page(&url_ipc.borrow()) {
                    return;
                }
                let ev = match msg {
                    PageMsg::PageNavigate { url } => BrowserEvent::Navigate { tab_id: id, raw: url },
                    PageMsg::PageOpenDownloads => BrowserEvent::OpenDownloads,
                    PageMsg::AddBookmark { url, title, folder } => {
                        BrowserEvent::AddBookmark { url, title, folder }
                    }
                    PageMsg::AddBookmarkFolder { name } => BrowserEvent::AddBookmarkFolder(name),
                    PageMsg::RenameBookmarkFolder { old_name, new_name } => {
                        BrowserEvent::RenameBookmarkFolder { old_name, new_name }
                    }
                    PageMsg::DeleteBookmarkFolder { name } => {
                        BrowserEvent::DeleteBookmarkFolder(name)
                    }
                    PageMsg::MoveBookmarkFolder { id, folder } => {
                        BrowserEvent::MoveBookmarkFolder { id, folder }
                    }
                    PageMsg::RemoveBookmark { id } => BrowserEvent::RemoveBookmark(id),
                    PageMsg::ExportBookmarks => BrowserEvent::ExportBookmarks,
                    PageMsg::ImportBookmarks { html } => BrowserEvent::ImportBookmarks(html),
                    PageMsg::RemoveHistory { url } => BrowserEvent::RemoveHistory(url),
                    PageMsg::ClearHistory => BrowserEvent::ClearHistory,
                    PageMsg::ResetAllowlist => BrowserEvent::ResetAllowlist,
                    PageMsg::ResetTotals => BrowserEvent::ResetTotals,
                    PageMsg::ResetSettings => BrowserEvent::ResetSettings,
                    PageMsg::OpenDefaultBrowserSettings => BrowserEvent::OpenDefaultBrowserSettings,
                    PageMsg::CheckUpdates => BrowserEvent::CheckUpdates,
                    PageMsg::ApplyUpdate => BrowserEvent::ApplyUpdate,
                    PageMsg::UpdateFilters => BrowserEvent::UpdateFilters,
                    PageMsg::SaveNewTabBg {
                        preset,
                        url,
                        dim,
                        blur,
                        show_stats,
                        show_links,
                    } => BrowserEvent::SaveNewTabBg {
                        preset,
                        url,
                        dim,
                        blur,
                        show_stats,
                        show_links,
                    },
                    PageMsg::UploadNewTabBg { data_url } => {
                        BrowserEvent::UploadNewTabBg { data_url }
                    }
                    PageMsg::ClearNewTabBgUpload { preset } => {
                        BrowserEvent::ClearNewTabBgUpload { preset }
                    }
                    PageMsg::ExtInstallPath { path } => BrowserEvent::ExtInstallPath(path),
                    PageMsg::ExtInstallArchive { filename, data_url } => {
                        BrowserEvent::ExtInstallArchive { filename, data_url }
                    }
                    PageMsg::ExtToggle { id, enabled } => BrowserEvent::ExtToggle { id, enabled },
                    PageMsg::ExtRemove { id } => BrowserEvent::ExtRemove(id),
                    PageMsg::ExtRefresh => BrowserEvent::ExtRefresh,
                    PageMsg::ExtOpenFolder => BrowserEvent::ExtOpenFolder,
                    PageMsg::UpdateSettings {
                        search_engine,
                        theme,
                        ember_minutes,
                        auto_sleep_tabs,
                        auto_sleep_ram_mb,
                        block_ads_globally,
                        https_upgrade,
                        strip_trackers,
                        fingerprint_farbling,
                        send_privacy_headers,
                        restore_session,
                        show_bookmarks_bar,
                        clear_history_on_exit,
                        clear_cookies_on_exit,
                        intercept_downloads,
                        download_connections,
                        video_quality,
                        max_download_mbps,
                        watch_clipboard,
                        custom_search_template,
                        home_url,
                        google_client_id,
                        update_repo,
                    } => BrowserEvent::UpdateSettings {
                        search_engine,
                        theme,
                        ember_minutes,
                        auto_sleep_tabs,
                        auto_sleep_ram_mb,
                        block_ads_globally,
                        https_upgrade,
                        strip_trackers,
                        fingerprint_farbling,
                        send_privacy_headers,
                        restore_session,
                        show_bookmarks_bar,
                        clear_history_on_exit,
                        clear_cookies_on_exit,
                        intercept_downloads,
                        download_connections,
                        video_quality: video_quality.unwrap_or_else(|| "best".to_string()),
                        max_download_mbps,
                        watch_clipboard,
                        custom_search_template,
                        home_url,
                        google_client_id,
                        update_repo,
                    },
                    PageMsg::GoogleSignIn { client_id } => {
                        BrowserEvent::GoogleSignIn { client_id }
                    }
                    PageMsg::LocalSignIn { name, email } => {
                        BrowserEvent::LocalSignIn { name, email }
                    }
                    PageMsg::SignOut => BrowserEvent::SignOut,
                    PageMsg::UpdateNetwork {
                        mode,
                        kill_switch,
                        tor_level,
                        dns_provider,
                        custom_doh_url,
                        tor_socks_addr,
                        wg_socks_addr,
                        proxy_bypass_hosts,
                    } => BrowserEvent::UpdateNetwork {
                        mode,
                        kill_switch,
                        tor_level,
                        dns_provider,
                        custom_doh_url,
                        tor_socks_addr,
                        wg_socks_addr,
                        proxy_bypass_hosts,
                    },
                    PageMsg::ProbeNetwork => BrowserEvent::ProbeNetwork,
                    PageMsg::ValidateWg { conf } => BrowserEvent::ValidateWireGuard(conf),
                    PageMsg::DlRefresh => BrowserEvent::DlRefresh,
                    PageMsg::DlAdd { url, mode, video_quality } => {
                        BrowserEvent::DlAdd { url, mode, video_quality }
                    }
                    PageMsg::DlPause { id } => BrowserEvent::DlPause(id),
                    PageMsg::DlResume { id } => BrowserEvent::DlResume(id),
                    PageMsg::DlRemove { id } => BrowserEvent::DlRemove(id),
                    PageMsg::DlClearCompleted => BrowserEvent::DlClearCompleted,
                    PageMsg::DlOpenFolder { path } => BrowserEvent::DlOpenFolder(path),
                    PageMsg::Shortcut { .. } => unreachable!(),
                };
                let _ = proxy_ipc.send_event(ev);
            })
            .with_navigation_handler(move |url| {
                if url.starts_with("data:text/html") && *expect_nav.borrow() {
                    // Keep the logical fluxdl:// URL when WebView2 loads our own HTML via load_html/with_html.
                    *expect_nav.borrow_mut() = false;
                    let _ = proxy_nav.send_event(BrowserEvent::SyncToolbar);
                    return true;
                }
                if is_inert_scheme(&url) {
                    if !(*expect_nav.borrow() && url == "about:blank") {
                        *expect_nav.borrow_mut() = false;
                        *url_nav.borrow_mut() = url;
                        let _ = proxy_nav.send_event(BrowserEvent::SyncToolbar);
                    }
                    return true;
                }
                if is_daemon_url(&url, daemon_port) {
                    *expect_nav.borrow_mut() = false;
                    *url_nav.borrow_mut() = url;
                    let _ = proxy_nav.send_event(BrowserEvent::SyncToolbar);
                    return true;
                }
                *expect_nav.borrow_mut() = false;
                match ctrl_nav.borrow_mut().handle_navigation(&url) {
                    BrowserAction::ShowInternal { page } => {
                        let _ = proxy_nav.send_event(BrowserEvent::LoadUrl {
                            tab_id: id,
                            url: page,
                        });
                        false
                    }
                    BrowserAction::BlockedByShields { reason, .. } => {
                        eprintln!("[Shields] Blocked {url}: {reason}");
                        store_nav.borrow_mut().add_blocked(1);
                        let _ = proxy_nav.send_event(BrowserEvent::Toast {
                            text: "Blocked by Shields".to_string(),
                            warn: true,
                        });
                        let _ = proxy_nav.send_event(BrowserEvent::SyncToolbar);
                        false
                    }
                    BrowserAction::SendToDownloader {
                        url: target,
                        protocol,
                    } => {
                        forward_to_daemon(target, format!("{protocol:?}"), proxy_nav.clone());
                        false
                    }
                    BrowserAction::Navigate {
                        url: target,
                        upgraded_https,
                        stripped_params,
                        ..
                    } => {
                        if upgraded_https {
                            store_nav.borrow_mut().add_upgraded(1);
                        }
                        if stripped_params > 0 {
                            store_nav.borrow_mut().add_stripped(stripped_params as u64);
                        }
                        let already = redirect_nav.borrow().as_deref() == Some(&target);
                        if target != url && !already {
                            *redirect_nav.borrow_mut() = Some(target.clone());
                            *url_nav.borrow_mut() = target.clone();
                            let _ = proxy_nav.send_event(BrowserEvent::LoadUrl {
                                tab_id: id,
                                url: target,
                            });
                            return false;
                        }
                        *redirect_nav.borrow_mut() = None;
                        *url_nav.borrow_mut() = url;
                        let _ = proxy_nav.send_event(BrowserEvent::SyncToolbar);
                        true
                    }
                }
            })
            .with_new_window_req_handler(move |url, _features| {
                let _ = proxy_win.send_event(BrowserEvent::NewTab(Some(url)));
                NewWindowResponse::Deny
            })
            .with_document_title_changed_handler(move |title| {
                let _ = proxy_title.send_event(BrowserEvent::TitleChanged { tab_id: id, title });
            })
            .with_on_page_load_handler(move |event, url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = proxy_load.send_event(BrowserEvent::PageFinished { tab_id: id, url });
                }
            })
            .with_download_started_handler(move |url, _path| {
                if store_dl.borrow().data.settings.intercept_downloads
                    && (url.starts_with("http://") || url.starts_with("https://"))
                    && daemon_is_listening(daemon_port)
                {
                    forward_to_daemon(url, "download".to_string(), proxy_dl.clone());
                    return false;
                }
                true
            })
            .with_download_completed_handler(move |url, path, ok| {
                let name = path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or(&url)
                    .to_string();
                let _ = proxy_dl_done.send_event(BrowserEvent::DownloadCompleted { ok, name });
            });

        let (builder, initial_title) = match initial_input.as_deref() {
            Some(page) if is_internal_page(page) => {
                *url_state.borrow_mut() = page.to_string();
                *expect_internal_data.borrow_mut() = true;
                let (html, title) = internal_html(page);
                (builder.with_html(html), title.to_string())
            }
            Some(raw) if !raw.trim().is_empty() => match ctrl.borrow_mut().handle_navigation(raw) {
                BrowserAction::ShowInternal { page } => {
                    *url_state.borrow_mut() = page.clone();
                    *expect_internal_data.borrow_mut() = true;
                    let (html, title) = internal_html(&page);
                    (builder.with_html(html), title.to_string())
                }
                BrowserAction::SendToDownloader { url, protocol } => {
                    *expect_internal_data.borrow_mut() = true;
                    forward_to_daemon(url, format!("{protocol:?}"), proxy.clone());
                    (builder.with_html(pages::NEWTAB_HTML), "New Tab".to_string())
                }
                BrowserAction::BlockedByShields { .. } => {
                    *expect_internal_data.borrow_mut() = true;
                    store.borrow_mut().add_blocked(1);
                    let _ = proxy.send_event(BrowserEvent::Toast {
                        text: "Blocked by Shields".to_string(),
                        warn: true,
                    });
                    (builder.with_html(pages::NEWTAB_HTML), "New Tab".to_string())
                }
                BrowserAction::Navigate {
                    url,
                    upgraded_https,
                    stripped_params,
                    ..
                } => {
                    if upgraded_https {
                        store.borrow_mut().add_upgraded(1);
                    }
                    if stripped_params > 0 {
                        store.borrow_mut().add_stripped(stripped_params as u64);
                    }
                    *url_state.borrow_mut() = url.clone();
                    *last_redirect.borrow_mut() = Some(url.clone());
                    (builder.with_url(&url), url)
                }
            },
            _ => {
                *expect_internal_data.borrow_mut() = true;
                (builder.with_html(pages::NEWTAB_HTML), "New Tab".to_string())
            }
        };

        let webview = builder.build_as_child(window)?;
        attach_network_adblock(
            &webview,
            Rc::clone(&url_state),
            Rc::clone(ctrl),
            Rc::clone(store),
            daemon_port,
            proxy.clone(),
        );
        attach_webview2_shortcuts(&webview, proxy.clone());

        let ember_expires_at = if incognito {
            let mins = store.borrow().data.settings.ember_minutes;
            if mins > 0 {
                Some(Instant::now() + Duration::from_secs(u64::from(mins) * 60))
            } else {
                None
            }
        } else {
            None
        };

        let tab = Tab {
            id,
            webview,
            url: url_state,
            expect_internal_data,
            title: initial_title,
            last_redirect,
            incognito,
            pinned,
            muted: false,
            sleeping: false,
            group_id: None,
            ember_expires_at,
            last_active: Instant::now(),
        };
        if is_internal_page(&tab.url.borrow()) {
            render_internal_page(&tab, &store.borrow(), &ctrl.borrow(), None);
        }
        Ok(tab)
    }

    fn navigate_tab(
        tab: &mut Tab,
        raw: &str,
        ctrl: &Rc<RefCell<BrowserController>>,
        store: &Rc<RefCell<BrowserStore>>,
        proxy: &EventLoopProxy<BrowserEvent>,
    ) -> Option<(String, bool)> {
        let action = ctrl.borrow_mut().handle_navigation(raw);
        match action {
            BrowserAction::ShowInternal { page } => {
                *tab.url.borrow_mut() = page.clone();
                *tab.expect_internal_data.borrow_mut() = true;
                *tab.last_redirect.borrow_mut() = None;
                let (html, title) = internal_html(&page);
                tab.title = title.to_string();
                let _ = tab.webview.load_html(html);
                render_internal_page(tab, &store.borrow(), &ctrl.borrow(), None);
                None
            }
            BrowserAction::BlockedByShields { url, reason } => {
                eprintln!("[Shields] Blocked {url}: {reason}");
                store.borrow_mut().add_blocked(1);
                Some(("Blocked by Shields".to_string(), true))
            }
            BrowserAction::SendToDownloader { url, protocol } => {
                forward_to_daemon(url, format!("{protocol:?}"), proxy.clone());
                None
            }
            BrowserAction::Navigate {
                url,
                upgraded_https,
                stripped_params,
                ..
            } => {
                if upgraded_https {
                    store.borrow_mut().add_upgraded(1);
                }
                if stripped_params > 0 {
                    store.borrow_mut().add_stripped(stripped_params as u64);
                }
                *tab.last_redirect.borrow_mut() = Some(url.clone());
                *tab.expect_internal_data.borrow_mut() = false;
                *tab.url.borrow_mut() = url.clone();
                let _ = tab.webview.load_url(&url);
                match (upgraded_https, stripped_params) {
                    (true, n) if n > 0 => {
                        Some((format!("HTTPS + stripped {n} tracker param(s)"), false))
                    }
                    (true, _) => Some(("Upgraded to HTTPS".to_string(), false)),
                    (false, n) if n > 0 => Some((format!("Stripped {n} tracker param(s)"), false)),
                    _ => None,
                }
            }
        }
    }

    fn maybe_start_daemon(port: u16) {
        if daemon_is_listening(port) {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let daemon_exe = exe.with_file_name(if cfg!(windows) { "fluxdl.exe" } else { "fluxdl" });
            if daemon_exe.is_file() {
                let mut cmd = std::process::Command::new(daemon_exe);
                cmd.args(["start", "--port", &port.to_string()])
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null());
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
                }
                let _ = cmd.spawn();
            }
        }
    }

    pub fn run(startup_url: Option<String>) -> Result<()> {
        let daemon_port = AppConfig::load_or_create().map(|c| c.port).unwrap_or(7878);
        maybe_start_daemon(daemon_port);
        let profile_dir = portable_data_dir()
            .or_else(|| AppConfig::data_dir().ok())
            .map(|d| d.join("webview-profile"))
            .unwrap_or_else(|| std::path::PathBuf::from("webview-profile"));
        let mut web_context = WebContext::new(Some(profile_dir));
        let ember_dir = std::env::temp_dir().join(format!("kestrel-ember-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&ember_dir);
        let mut ember_context = WebContext::new(Some(ember_dir.clone()));

        let store = Rc::new(RefCell::new(load_store()));
        let was_unclean_exit = !store.borrow().data.clean_exit;
        {
            let mut s = store.borrow_mut();
            s.data.clean_exit = false;
            let _ = s.save();
        }
        let _proxy_port = start_aegis_runtime(
            store.borrow().data.network.clone(),
            &store.borrow().data.settings,
        );
        let ctrl = Rc::new(RefCell::new(load_controller(&store.borrow())));

        let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();

        let initial_size = LogicalSize::new(1280.0, 820.0);
        let window_icon = tao::window::Icon::from_rgba(KESTREL_ICON_RGBA.to_vec(), 64, 64).ok();
        let window = WindowBuilder::new()
            .with_title("Kestrel")
            .with_window_icon(window_icon)
            .with_inner_size(initial_size)
            .build(&event_loop)?;

        let proxy_ipc = proxy.clone();
        let initial_tbh = current_toolbar_height(&store.borrow());
        let toolbar = WebViewBuilder::new()
            .with_bounds(rect(0.0, 0.0, initial_size.width, initial_tbh))
            .with_html(TOOLBAR_HTML)
            .with_ipc_handler(move |req| {
                if let Ok(msg) = serde_json::from_str::<ToolbarMsg>(req.body()) {
                    let ev = match msg {
                        ToolbarMsg::Navigate { url } => {
                            BrowserEvent::Navigate { tab_id: 0, raw: url }
                        }
                        ToolbarMsg::Back => BrowserEvent::Back,
                        ToolbarMsg::Forward => BrowserEvent::Forward,
                        ToolbarMsg::Reload => BrowserEvent::Reload,
                        ToolbarMsg::Newtab => BrowserEvent::NewTab(None),
                        ToolbarMsg::NewIncognitoTab => BrowserEvent::NewIncognitoTab(None),
                        ToolbarMsg::ReopenTab => BrowserEvent::ReopenClosedTab,
                        ToolbarMsg::SwitchTab { id } => BrowserEvent::SwitchTab(id),
                        ToolbarMsg::MoveTab { from_id, to_id } => {
                            BrowserEvent::MoveTab { from_id, to_id }
                        }
                        ToolbarMsg::CloseTab { id } => BrowserEvent::CloseTab(id),
                        ToolbarMsg::CloseActiveTab => BrowserEvent::CloseActiveTab,
                        ToolbarMsg::NextTab => BrowserEvent::NextTab,
                        ToolbarMsg::PrevTab => BrowserEvent::PrevTab,
                        ToolbarMsg::JumpToTab { index } => BrowserEvent::JumpToTab(index),
                        ToolbarMsg::ToggleBookmarksBar => BrowserEvent::ToggleBookmarksBar,
                        ToolbarMsg::ToggleFullscreen => BrowserEvent::ToggleFullscreen,
                        ToolbarMsg::TogglePin => BrowserEvent::TogglePinActive,
                        ToolbarMsg::TogglePinId { id } => BrowserEvent::TogglePin(id),
                        ToolbarMsg::ToggleMute => BrowserEvent::ToggleMuteActive,
                        ToolbarMsg::ToggleMuteId { id } => BrowserEvent::ToggleMute(id),
                        ToolbarMsg::OpenTabMenu { id, x } => BrowserEvent::OpenTabMenu { id, x },
                        ToolbarMsg::OpenGroupMenu { group_id, x } => {
                            BrowserEvent::OpenGroupMenu { group_id, x }
                        }
                        ToolbarMsg::OpenMoreMenu => BrowserEvent::OpenMoreMenu,
                        ToolbarMsg::GroupToggleCollapse { group_id } => {
                            BrowserEvent::GroupToggleCollapse { group_id }
                        }
                        ToolbarMsg::OpenSwitcher => BrowserEvent::OpenSwitcher,
                        ToolbarMsg::ToggleSplit => BrowserEvent::ToggleSplit,
                        ToolbarMsg::ToggleAlwaysOnTop => BrowserEvent::ToggleAlwaysOnTop,
                        ToolbarMsg::ZoomIn => BrowserEvent::ZoomIn,
                        ToolbarMsg::ZoomOut => BrowserEvent::ZoomOut,
                        ToolbarMsg::ZoomReset => BrowserEvent::ZoomReset,
                        ToolbarMsg::BurnAll => BrowserEvent::BurnAll,
                        ToolbarMsg::OpenBookmarkFolder { folder } => {
                            BrowserEvent::OpenBookmarkFolder(folder)
                        }
                        ToolbarMsg::SleepTabs => BrowserEvent::SleepBackgroundTabs,
                        ToolbarMsg::Find => BrowserEvent::FindInPage,
                        ToolbarMsg::Suggest { query } => BrowserEvent::Suggest(query),
                        ToolbarMsg::Downloads => BrowserEvent::OpenDownloads,
                        ToolbarMsg::DownloadVideo => BrowserEvent::DownloadVideo,
                        ToolbarMsg::OpenPage { page } => BrowserEvent::OpenInternal(page),
                        ToolbarMsg::ToggleShields => BrowserEvent::ToggleShields,
                        ToolbarMsg::ToggleBookmark => BrowserEvent::ToggleBookmark,
                        ToolbarMsg::ToggleReader => BrowserEvent::ToggleReaderMode,
                    };
                    let _ = proxy_ipc.send_event(ev);
                }
            })
            .build_as_child(&window)?;

        #[cfg(target_os = "windows")]
        {
            use wry::WebViewExtWindows;
            let _ = toolbar.set_theme(wry::Theme::Dark);
        }
        attach_webview2_shortcuts(&toolbar, proxy.clone());

        let proxy_ov = proxy.clone();
        let overlay = WebViewBuilder::new()
            .with_bounds(rect(0.0, 36.0, 268.0, 380.0))
            .with_visible(false)
            .with_html(OVERLAY_HTML)
            .with_ipc_handler(move |req| {
                if let Ok(msg) = serde_json::from_str::<OverlayMsg>(req.body()) {
                    let ev = match msg {
                        OverlayMsg::OverlayClose => BrowserEvent::OverlayClose,
                        OverlayMsg::GroupCreateAndAdd { tab_id, name, color } => {
                            BrowserEvent::GroupCreateAndAdd { tab_id, name, color }
                        }
                        OverlayMsg::TabAddToGroup { tab_id, group_id } => {
                            BrowserEvent::TabAddToGroup { tab_id, group_id }
                        }
                        OverlayMsg::TabUngroup { tab_id } => BrowserEvent::TabUngroup { tab_id },
                        OverlayMsg::GroupRename { group_id, name } => {
                            BrowserEvent::GroupRename { group_id, name }
                        }
                        OverlayMsg::GroupRecolor { group_id, color } => {
                            BrowserEvent::GroupRecolor { group_id, color }
                        }
                        OverlayMsg::GroupToggleCollapse { group_id } => {
                            BrowserEvent::GroupToggleCollapse { group_id }
                        }
                        OverlayMsg::GroupUngroupAll { group_id } => {
                            BrowserEvent::GroupUngroupAll { group_id }
                        }
                        OverlayMsg::GroupCloseAll { group_id } => {
                            BrowserEvent::GroupCloseAll { group_id }
                        }
                        OverlayMsg::TogglePinId { id } => BrowserEvent::TogglePin(id),
                        OverlayMsg::ToggleMuteId { id } => BrowserEvent::ToggleMute(id),
                        OverlayMsg::DuplicateTab { id } => BrowserEvent::DuplicateTab(id),
                        OverlayMsg::ToggleSplitWith { id } => BrowserEvent::ToggleSplitWith(id),
                        OverlayMsg::ToggleSleepId { id } => BrowserEvent::ToggleSleep(id),
                        OverlayMsg::CloseOtherTabs { id } => BrowserEvent::CloseOtherTabs(id),
                        OverlayMsg::CloseTab { id } => BrowserEvent::CloseTab(id),
                        OverlayMsg::SwitchTab { id } => BrowserEvent::SwitchTab(id),
                        OverlayMsg::Navigate { url } => BrowserEvent::Navigate { tab_id: 0, raw: url },
                        OverlayMsg::NewIncognitoTab => BrowserEvent::NewIncognitoTab(None),
                        OverlayMsg::OpenSwitcher => BrowserEvent::OpenSwitcher,
                        OverlayMsg::ToggleSplit => BrowserEvent::ToggleSplit,
                        OverlayMsg::SleepTabs => BrowserEvent::SleepBackgroundTabs,
                        OverlayMsg::ToggleAlwaysOnTop => BrowserEvent::ToggleAlwaysOnTop,
                        OverlayMsg::BurnAll => BrowserEvent::BurnAll,
                    };
                    let _ = proxy_ov.send_event(ev);
                }
            })
            .build_as_child(&window)?;
        #[cfg(target_os = "windows")]
        {
            use wry::WebViewExtWindows;
            let _ = overlay.set_theme(wry::Theme::Dark);
        }

        let save_session = |tabs: &[Tab], groups: &[TabGroupInfo], store: &Rc<RefCell<BrowserStore>>| {
            let entries: Vec<SavedTabEntry> = tabs
                .iter()
                .filter(|t| !t.incognito && !t.pinned)
                .filter_map(|t| {
                    let u = t.url.borrow().clone();
                    if u.starts_with("http://")
                        || u.starts_with("https://")
                        || (is_internal_page(&u) && u != INTERNAL_NEWTAB)
                    {
                        Some(SavedTabEntry {
                            url: u,
                            group_id: t.group_id.clone(),
                        })
                    } else {
                        None
                    }
                })
                .take(20)
                .collect();
            let urls: Vec<String> = entries.iter().map(|e| e.url.clone()).collect();
            let pinned: Vec<String> = tabs
                .iter()
                .filter(|t| !t.incognito && t.pinned)
                .map(|t| t.url.borrow().clone())
                .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
                .take(10)
                .collect();
            let mut s = store.borrow_mut();
            s.data.open_tabs = urls;
            s.data.open_tab_entries = entries;
            s.data.tab_groups = groups.to_vec();
            s.data.pinned_tabs = pinned;
            let _ = s.save();
        };

        let mut next_id: u64 = 1;
        let mut tabs: Vec<Tab> = Vec::new();
        let mut groups: Vec<TabGroupInfo> = store.borrow().data.tab_groups.clone();
        let mut closed_tabs: Vec<String> = Vec::new();
        let mut is_fullscreen = false;
        let mut split_tab_id: Option<u64> = None;
        let mut always_on_top = false;
        let mut selected_bm_folder: Option<String> = None;
        let mut last_toolbar_sync = Instant::now() - Duration::from_secs(1);
        let pinned_urls: Vec<String> = store
            .borrow()
            .data
            .pinned_tabs
            .iter()
            .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
            .take(10)
            .cloned()
            .collect();
        for u in pinned_urls {
            if let Ok(t) = create_tab(
                next_id,
                &window,
                &mut web_context, &mut ember_context,
                &ctrl,
                &store,
                daemon_port,
                &proxy,
                Some(u),
                false,
                false,
                true,
            ) {
                next_id += 1;
                tabs.push(t);
            }
        }
        let saved_entries: Vec<SavedTabEntry> = if store.borrow().data.settings.restore_session {
            let s = store.borrow();
            if !s.data.open_tab_entries.is_empty() {
                s.data
                    .open_tab_entries
                    .iter()
                    .filter(|e| e.url.starts_with("http://") || e.url.starts_with("https://"))
                    .take(10)
                    .cloned()
                    .collect()
            } else {
                s.data
                    .open_tabs
                    .iter()
                    .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
                    .take(10)
                    .map(|u| SavedTabEntry {
                        url: u.clone(),
                        group_id: None,
                    })
                    .collect()
            }
        } else {
            Vec::new()
        };

        if saved_entries.is_empty() && tabs.is_empty() {
            let first_tab = create_tab(
                next_id,
                &window,
                &mut web_context, &mut ember_context,
                &ctrl,
                &store,
                daemon_port,
                &proxy,
                None,
                true,
                false,
                false,
            )?;
            next_id += 1;
            tabs.push(first_tab);
        } else {
            let last_idx = saved_entries.len().saturating_sub(1);
            for (idx, entry) in saved_entries.into_iter().enumerate() {
                if let Ok(mut t) = create_tab(
                    next_id,
                    &window,
                    &mut web_context, &mut ember_context,
                    &ctrl,
                    &store,
                    daemon_port,
                    &proxy,
                    Some(entry.url),
                    idx == last_idx,
                    false,
                    false,
                ) {
                    if let Some(gid) = entry.group_id {
                        if groups.iter().any(|g| g.id == gid) {
                            t.group_id = Some(gid);
                        }
                    }
                    next_id += 1;
                    tabs.push(t);
                }
            }
            if tabs.is_empty() {
                let first_tab = create_tab(
                    next_id,
                    &window,
                    &mut web_context, &mut ember_context,
                    &ctrl,
                    &store,
                    daemon_port,
                    &proxy,
                    None,
                    true,
                    false,
                    false,
                )?;
                next_id += 1;
                tabs.push(first_tab);
            } else if let Some(last) = tabs.last() {
                let _ = last.webview.set_visible(true);
            }
        }
        if let Some(open_url) = startup_url {
            if let Ok(tab) = create_tab(
                next_id,
                &window,
                &mut web_context, &mut ember_context,
                &ctrl,
                &store,
                daemon_port,
                &proxy,
                Some(open_url),
                true,
                false,
                false,
            ) {
                for t in &tabs {
                    let _ = t.webview.set_visible(false);
                }
                next_id += 1;
                tabs.push(tab);
            }
        }
        let mut active_id = tabs.last().map(|t| t.id).unwrap_or(1);

        // Background ticker for Ember private tab auto-destruct countdowns.
        {
            let proxy_tick = proxy.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(15));
                if proxy_tick.send_event(BrowserEvent::TickEmber).is_err() {
                    break;
                }
            });
        }
        sync_toolbar(
            &toolbar,
            &window,
            &tabs,
            &groups,
            active_id,
            split_tab_id.is_some(),
            always_on_top,
            true,
            &ctrl.borrow(),
            &store.borrow(),
            if was_unclean_exit {
                Some(("Previous session restored after unexpected close", false))
            } else {
                None
            },
        );

        // Auto-upgrade from baseline or refresh EasyList/EasyPrivacy every 3 days.
        let filters_stale = AppConfig::cache_dir()
            .map(|d| d.join("adblock.bin"))
            .ok()
            .and_then(|p| std::fs::metadata(p).ok())
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.elapsed().ok())
            .map(|age| age > Duration::from_secs(3 * 24 * 3600))
            .unwrap_or(true);
        if ctrl.borrow().rule_count() < 1_000 || filters_stale {
            let _ = proxy.send_event(BrowserEvent::UpdateFilters);
        }

        fn layout_tabs(
            window: &Window,
            tabs: &mut [Tab],
            active_id: u64,
            split_tab_id: Option<u64>,
            tbh: f64,
            force_bounds: bool,
        ) {
            let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
            let ch = (logical.height - tbh).max(1.0);
            let split_valid = split_tab_id.filter(|sid| *sid != active_id && tabs.iter().any(|t| t.id == *sid));
            for t in tabs.iter_mut() {
                if t.id == active_id {
                    if force_bounds || split_valid.is_some() {
                        let b = if split_valid.is_some() {
                            rect(0.0, tbh, (logical.width / 2.0 - 1.0).max(1.0), ch)
                        } else {
                            rect(0.0, tbh, logical.width, ch)
                        };
                        let _ = t.webview.set_bounds(b);
                    }
                    let _ = t.webview.set_visible(true);
                    t.last_active = Instant::now();
                    set_tab_sleep(t, false);
                } else if Some(t.id) == split_valid {
                    let b = rect(
                        logical.width / 2.0 + 1.0,
                        tbh,
                        (logical.width / 2.0 - 1.0).max(1.0),
                        ch,
                    );
                    let _ = t.webview.set_bounds(b);
                    let _ = t.webview.set_visible(true);
                    t.last_active = Instant::now();
                    set_tab_sleep(t, false);
                } else {
                    if force_bounds {
                        let _ = t.webview.set_bounds(rect(0.0, tbh, logical.width, ch));
                    }
                    let _ = t.webview.set_visible(false);
                }
            }
        }

        fn activate_tab(
            window: &Window,
            tabs: &mut [Tab],
            active_id: &mut u64,
            target_id: u64,
            split_tab_id: Option<u64>,
            tbh: f64,
            _auto_sleep: bool,
        ) {
            if !tabs.iter().any(|t| t.id == target_id) {
                return;
            }
            if *active_id == target_id && split_tab_id.is_none() {
                if let Some(t) = tabs.iter().find(|t| t.id == target_id) {
                    let _ = t.webview.focus();
                }
                return;
            }
            let prev_id = *active_id;
            *active_id = target_id;
            if split_tab_id.is_some() {
                layout_tabs(window, tabs, *active_id, split_tab_id, tbh, true);
            } else {
                // Fast path: only flip visibility on the previous & target tabs (zero set_bounds COM churn,
                // zero immediate sleep/wake stutter).
                for t in tabs.iter_mut() {
                    if t.id == prev_id && t.id != target_id {
                        let _ = t.webview.set_visible(false);
                    } else if t.id == target_id {
                        let _ = t.webview.set_visible(true);
                        t.last_active = Instant::now();
                        set_tab_sleep(t, false);
                    }
                }
            }
            if let Some(t) = tabs.iter().find(|t| t.id == target_id) {
                let _ = t.webview.focus();
            }
        }

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(ev) => {
                    let mut toast: Option<(String, bool)> = None;
                    let mut refresh_bookmarks = false;
                    let is_sync_only = matches!(ev, BrowserEvent::SyncToolbar);
                    if is_sync_only && last_toolbar_sync.elapsed() < Duration::from_millis(250) {
                        return;
                    }
                    match ev {
                        BrowserEvent::Navigate { tab_id, raw } => {
                            let target_id = if tab_id == 0 { active_id } else { tab_id };
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == target_id) {
                                toast = navigate_tab(tab, &raw, &ctrl, &store, &proxy);
                            }
                        }
                        BrowserEvent::LoadUrl { tab_id, url } => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                if is_internal_page(&url) {
                                    *tab.url.borrow_mut() = url.clone();
                                    *tab.expect_internal_data.borrow_mut() = true;
                                    let (html, title) = internal_html(&url);
                                    tab.title = title.to_string();
                                    let _ = tab.webview.load_html(html);
                                    render_internal_page(tab, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                                } else {
                                    *tab.expect_internal_data.borrow_mut() = false;
                                    let _ = tab.webview.load_url(&url);
                                }
                            }
                        }
                        BrowserEvent::NewTab(initial) => {
                            if let Ok(tab) = create_tab(
                                next_id,
                                &window,
                                &mut web_context, &mut ember_context,
                                &ctrl,
                                &store,
                                daemon_port,
                                &proxy,
                                initial,
                                true,
                                false,
                                false,
                            ) {
                                let new_id = next_id;
                                next_id += 1;
                                let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                for t in &mut tabs {
                                    let _ = t.webview.set_visible(false);
                                }
                                let _ = auto_sleep;
                                tabs.push(tab);
                                active_id = new_id;
                                save_session(&tabs, &groups, &store);
                            }
                        }
                        BrowserEvent::NewIncognitoTab(initial) => {
                            match create_tab(
                                next_id,
                                &window,
                                &mut web_context, &mut ember_context,
                                &ctrl,
                                &store,
                                daemon_port,
                                &proxy,
                                initial,
                                true,
                                true,
                                false,
                            ) {
                                Ok(tab) => {
                                    let new_id = next_id;
                                    next_id += 1;
                                    let mins = store.borrow().data.settings.ember_minutes;
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    for t in &mut tabs {
                                        let _ = t.webview.set_visible(false);
                                        if auto_sleep {
                                            set_tab_sleep(t, true);
                                        }
                                    }
                                    tabs.push(tab);
                                    active_id = new_id;
                                    toast = Some((
                                        if mins > 0 {
                                            format!("Ember private tab opened (auto-closes in {mins}m)")
                                        } else {
                                            "Private tab opened (no history saved)".to_string()
                                        },
                                        false,
                                    ));
                                }
                                Err(e) => {
                                    eprintln!("[Ember] Failed to create private tab: {e:#}");
                                    toast = Some((format!("Could not open private tab: {e}"), true));
                                }
                            }
                        }
                        BrowserEvent::ReopenClosedTab => {
                            if let Some(last_url) = closed_tabs.pop() {
                                if let Ok(tab) = create_tab(
                                    next_id,
                                    &window,
                                    &mut web_context, &mut ember_context,
                                    &ctrl,
                                    &store,
                                    daemon_port,
                                    &proxy,
                                    Some(last_url),
                                    true,
                                    false,
                                    false,
                                ) {
                                    let new_id = next_id;
                                    next_id += 1;
                                    for t in &tabs {
                                        let _ = t.webview.set_visible(false);
                                    }
                                    tabs.push(tab);
                                    active_id = new_id;
                                    let tbh = current_toolbar_height(&store.borrow());
                                    layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                                    save_session(&tabs, &groups, &store);
                                }
                            } else {
                                toast = Some(("No closed tabs to reopen".to_string(), false));
                            }
                        }
                        BrowserEvent::SwitchTab(id) => {
                            let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                            let tbh = current_toolbar_height(&store.borrow());
                            let _ = overlay.set_visible(false);
                            activate_tab(&window, &mut tabs, &mut active_id, id, split_tab_id, tbh, auto_sleep);
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                render_internal_page(tab, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                        }
                        BrowserEvent::NextTab => {
                            if tabs.len() > 1 {
                                if let Some(pos) = tabs.iter().position(|t| t.id == active_id) {
                                    let next_pos = (pos + 1) % tabs.len();
                                    let next_tid = tabs[next_pos].id;
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    let tbh = current_toolbar_height(&store.borrow());
                                    activate_tab(&window, &mut tabs, &mut active_id, next_tid, split_tab_id, tbh, auto_sleep);
                                }
                            }
                        }
                        BrowserEvent::PrevTab => {
                            if tabs.len() > 1 {
                                if let Some(pos) = tabs.iter().position(|t| t.id == active_id) {
                                    let prev_pos = if pos == 0 { tabs.len() - 1 } else { pos - 1 };
                                    let prev_tid = tabs[prev_pos].id;
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    let tbh = current_toolbar_height(&store.borrow());
                                    activate_tab(&window, &mut tabs, &mut active_id, prev_tid, split_tab_id, tbh, auto_sleep);
                                }
                            }
                        }
                        BrowserEvent::JumpToTab(idx) => {
                            if !tabs.is_empty() {
                                let target_idx = if idx >= 8 { tabs.len() - 1 } else { idx };
                                if let Some(tid) = tabs.get(target_idx).map(|t| t.id) {
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    let tbh = current_toolbar_height(&store.borrow());
                                    activate_tab(&window, &mut tabs, &mut active_id, tid, split_tab_id, tbh, auto_sleep);
                                }
                            }
                        }
                        BrowserEvent::ToggleBookmarksBar => {
                            let next = {
                                let mut s = store.borrow_mut();
                                s.data.settings.show_bookmarks_bar = !s.data.settings.show_bookmarks_bar;
                                let val = s.data.settings.show_bookmarks_bar;
                                let _ = s.save();
                                val
                            };
                            let tbh = current_toolbar_height(&store.borrow());
                            let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                            let _ = toolbar.set_bounds(rect(0.0, 0.0, logical.width, tbh));
                            layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                            toast = Some((
                                if next { "Bookmarks bar shown" } else { "Bookmarks bar hidden" }.to_string(),
                                false,
                            ));
                        }
                        BrowserEvent::ToggleFullscreen => {
                            is_fullscreen = !is_fullscreen;
                            window.set_fullscreen(if is_fullscreen {
                                Some(tao::window::Fullscreen::Borderless(None))
                            } else {
                                None
                            });
                        }
                        BrowserEvent::ToggleMuteActive => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_id) {
                                let next = !tab.muted;
                                set_tab_muted(tab, next);
                                toast = Some((if next { "Tab muted" } else { "Tab unmuted" }.to_string(), false));
                            }
                        }
                        BrowserEvent::ToggleMute(id) => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                                let next = !tab.muted;
                                set_tab_muted(tab, next);
                                toast = Some((if next { "Tab muted" } else { "Tab unmuted" }.to_string(), false));
                            }
                        }
                        BrowserEvent::DuplicateTab(id) => {
                            if let Some(src_url) = tabs.iter().find(|t| t.id == id).map(|t| t.url.borrow().clone()) {
                                let src_grp = tabs.iter().find(|t| t.id == id).and_then(|t| t.group_id.clone());
                                if let Ok(mut tab) = create_tab(
                                    next_id,
                                    &window,
                                    &mut web_context, &mut ember_context,
                                    &ctrl,
                                    &store,
                                    daemon_port,
                                    &proxy,
                                    Some(src_url),
                                    true,
                                    false,
                                    false,
                                ) {
                                    tab.group_id = src_grp;
                                    let new_id = next_id;
                                    next_id += 1;
                                    tabs.push(tab);
                                    let tbh = current_toolbar_height(&store.borrow());
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    activate_tab(&window, &mut tabs, &mut active_id, new_id, split_tab_id, tbh, auto_sleep);
                                    save_session(&tabs, &groups, &store);
                                }
                            }
                        }
                        BrowserEvent::ToggleSleep(id) => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                                let next = !tab.sleeping;
                                set_tab_sleep(tab, next);
                                toast = Some((if next { "Tab sleeping" } else { "Tab awake" }.to_string(), false));
                            }
                        }
                        BrowserEvent::CloseOtherTabs(id) => {
                            tabs.retain(|t| t.id == id || t.pinned);
                            if !tabs.iter().any(|t| t.id == active_id) {
                                if let Some(first) = tabs.first().map(|t| t.id) {
                                    let tbh = current_toolbar_height(&store.borrow());
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    activate_tab(&window, &mut tabs, &mut active_id, first, None, tbh, auto_sleep);
                                }
                            }
                            split_tab_id = None;
                            save_session(&tabs, &groups, &store);
                            toast = Some(("Closed other unpinned tabs".to_string(), false));
                        }
                        BrowserEvent::OpenTabMenu { id, x } => {
                            if let Some(t) = tabs.iter().find(|t| t.id == id) {
                                let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                                let w = 272.0;
                                let h = 410.0;
                                let px = x.clamp(8.0, (logical.width - w - 8.0).max(8.0));
                                let _ = overlay.set_bounds(rect(px, 36.0, w, h));
                                let _ = overlay.set_visible(true);
                                raise_overlay(&overlay);
                                let _ = overlay.focus();
                                let data = serde_json::json!({
                                    "tab": {
                                        "id": t.id,
                                        "pinned": t.pinned,
                                        "muted": t.muted,
                                        "sleeping": t.sleeping,
                                        "groupId": t.group_id,
                                    },
                                    "groups": groups,
                                });
                                if let Ok(j) = serde_json::to_string(&data) {
                                    let _ = overlay.evaluate_script(&format!(
                                        "window.fluxdlOverlay && window.fluxdlOverlay.openTabMenu({j});"
                                    ));
                                }
                            }
                            return;
                        }
                        BrowserEvent::OpenGroupMenu { group_id, x } => {
                            if let Some(g) = groups.iter().find(|g| g.id == group_id) {
                                let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                                let w = 264.0;
                                let h = 250.0;
                                let px = x.clamp(8.0, (logical.width - w - 8.0).max(8.0));
                                let _ = overlay.set_bounds(rect(px, 36.0, w, h));
                                let _ = overlay.set_visible(true);
                                raise_overlay(&overlay);
                                let _ = overlay.focus();
                                if let Ok(j) = serde_json::to_string(&serde_json::json!({ "group": g })) {
                                    let _ = overlay.evaluate_script(&format!(
                                        "window.fluxdlOverlay && window.fluxdlOverlay.openGroupMenu({j});"
                                    ));
                                }
                            }
                            return;
                        }
                        BrowserEvent::OpenMoreMenu => {
                            let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                            let w = 256.0;
                            let h = 392.0;
                            let px = (logical.width - w - 10.0).max(8.0);
                            let _ = overlay.set_bounds(rect(px, 84.0, w, h));
                            let _ = overlay.set_visible(true);
                            raise_overlay(&overlay);
                            let _ = overlay.focus();
                            let _ = overlay.evaluate_script(
                                "window.fluxdlOverlay && window.fluxdlOverlay.openMoreMenu();",
                            );
                            return;
                        }
                        BrowserEvent::OverlayClose => {
                            let _ = overlay.set_visible(false);
                            return;
                        }
                        BrowserEvent::GroupCreateAndAdd { tab_id, name, color } => {
                            let gid = uuid::Uuid::new_v4().to_string();
                            groups.push(TabGroupInfo {
                                id: gid.clone(),
                                name: name.trim().to_string(),
                                color,
                                collapsed: false,
                            });
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                t.group_id = Some(gid);
                            }
                            let _ = overlay.set_visible(false);
                            toast = Some((format!("Added to group \"{name}\""), false));
                        }
                        BrowserEvent::TabAddToGroup { tab_id, group_id } => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                t.group_id = Some(group_id);
                            }
                            let _ = overlay.set_visible(false);
                            toast = Some(("Tab added to group".to_string(), false));
                        }
                        BrowserEvent::TabUngroup { tab_id } => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                t.group_id = None;
                            }
                            groups.retain(|g| tabs.iter().any(|t| t.group_id.as_deref() == Some(g.id.as_str())));
                            let _ = overlay.set_visible(false);
                        }
                        BrowserEvent::GroupRename { group_id, name } => {
                            if let Some(g) = groups.iter_mut().find(|g| g.id == group_id) {
                                g.name = name.trim().to_string();
                            }
                        }
                        BrowserEvent::GroupRecolor { group_id, color } => {
                            if let Some(g) = groups.iter_mut().find(|g| g.id == group_id) {
                                g.color = color;
                            }
                        }
                        BrowserEvent::GroupToggleCollapse { group_id } => {
                            if let Some(g) = groups.iter_mut().find(|g| g.id == group_id) {
                                g.collapsed = !g.collapsed;
                            }
                        }
                        BrowserEvent::GroupUngroupAll { group_id } => {
                            for t in &mut tabs {
                                if t.group_id.as_deref() == Some(group_id.as_str()) {
                                    t.group_id = None;
                                }
                            }
                            groups.retain(|g| g.id != group_id);
                        }
                        BrowserEvent::GroupCloseAll { group_id } => {
                            tabs.retain(|t| t.group_id.as_deref() != Some(group_id.as_str()) || t.pinned);
                            groups.retain(|g| g.id != group_id);
                            if tabs.is_empty() {
                                if let Ok(tab) = create_tab(
                                    next_id, &window, &mut web_context, &mut ember_context, &ctrl, &store,
                                    daemon_port, &proxy, None, true, false, false,
                                ) {
                                    active_id = next_id;
                                    next_id += 1;
                                    tabs.push(tab);
                                }
                            } else if !tabs.iter().any(|t| t.id == active_id) {
                                let fallback = tabs[0].id;
                                let tbh = current_toolbar_height(&store.borrow());
                                let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                activate_tab(&window, &mut tabs, &mut active_id, fallback, None, tbh, auto_sleep);
                            }
                            split_tab_id = None;
                            save_session(&tabs, &groups, &store);
                        }
                        BrowserEvent::OpenSwitcher => {
                            let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                            let w = 520.0_f64.min((logical.width - 40.0).max(280.0));
                            let h = 420.0_f64.min((logical.height - 140.0).max(240.0));
                            let px = ((logical.width - w) / 2.0).max(12.0);
                            let _ = overlay.set_bounds(rect(px, 120.0, w, h));
                            let _ = overlay.set_visible(true);
                            raise_overlay(&overlay);
                            let _ = overlay.focus();
                            let t_json: Vec<serde_json::Value> = tabs
                                .iter()
                                .map(|t| {
                                    let gname = t.group_id.as_ref().and_then(|gid| {
                                        groups.iter().find(|g| &g.id == gid).map(|g| g.name.as_str())
                                    });
                                    serde_json::json!({
                                        "id": t.id, "title": t.title,
                                        "url": *t.url.borrow(), "groupName": gname,
                                    })
                                })
                                .collect();
                            let s = store.borrow();
                            let data = serde_json::json!({
                                "tabs": t_json,
                                "bookmarks": s.data.bookmarks,
                                "history": s.data.history.iter().take(40).collect::<Vec<_>>(),
                            });
                            if let Ok(j) = serde_json::to_string(&data) {
                                let _ = overlay.evaluate_script(&format!(
                                    "window.fluxdlOverlay && window.fluxdlOverlay.openSwitcher({j});"
                                ));
                            }
                            return;
                        }
                        BrowserEvent::ToggleSplit => {
                            let tbh = current_toolbar_height(&store.borrow());
                            let _auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                            if split_tab_id.is_some() {
                                split_tab_id = None;
                                toast = Some(("Split View closed".to_string(), false));
                            } else if let Some(other) = tabs.iter().find(|t| t.id != active_id).map(|t| t.id) {
                                split_tab_id = Some(other);
                                toast = Some(("Split View active (Alt+S to close)".to_string(), false));
                            } else {
                                toast = Some(("Open a second tab for Split View".to_string(), false));
                            }
                            layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                        }
                        BrowserEvent::ToggleSplitWith(id) => {
                            let tbh = current_toolbar_height(&store.borrow());
                            let _auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                            if id != active_id && tabs.iter().any(|t| t.id == id) {
                                split_tab_id = Some(id);
                                layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                                toast = Some(("Split View active".to_string(), false));
                            }
                        }
                        BrowserEvent::ToggleAlwaysOnTop => {
                            always_on_top = !always_on_top;
                            window.set_always_on_top(always_on_top);
                            toast = Some((
                                if always_on_top { "Window pinned on top" } else { "Always on top off" }.to_string(),
                                false,
                            ));
                        }
                        BrowserEvent::ZoomIn | BrowserEvent::ZoomOut | BrowserEvent::ZoomReset => {
                            let delta = match ev {
                                BrowserEvent::ZoomIn => 0.1,
                                BrowserEvent::ZoomOut => -0.1,
                                _ => 0.0,
                            };
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let url = tab.url.borrow().clone();
                                if let Some(host) = url_host(&url) {
                                    let next = if delta == 0.0 {
                                        1.0
                                    } else {
                                        store.borrow().get_site_zoom(&host) + delta
                                    };
                                    let clamped = store.borrow_mut().set_site_zoom(&host, next);
                                    apply_tab_zoom(tab, clamped);
                                    toast = Some((format!("Zoom {}%", (clamped * 100.0).round() as i64), false));
                                }
                            }
                        }
                        BrowserEvent::BurnAll => {
                            let _ = overlay.set_visible(false);
                            for t in &tabs {
                                delete_all_cookies(t);
                            }
                            store.borrow_mut().clear_history();
                            tabs.retain(|t| t.pinned);
                            let _ = std::fs::remove_dir_all(&ember_dir);
                            groups.clear();
                            split_tab_id = None;
                            if let Ok(tab) = create_tab(
                                next_id, &window, &mut web_context, &mut ember_context, &ctrl, &store,
                                daemon_port, &proxy, None, true, false, false,
                            ) {
                                active_id = next_id;
                                next_id += 1;
                                tabs.push(tab);
                            }
                            let tbh = current_toolbar_height(&store.borrow());
                            layout_tabs(&window, &mut tabs, active_id, None, tbh, true);
                            save_session(&tabs, &groups, &store);
                            toast = Some(("Burned: history, cookies & non-pinned tabs wiped".to_string(), false));
                        }
                        BrowserEvent::TogglePinActive => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_id) {
                                tab.pinned = !tab.pinned;
                                toast = Some((
                                    if tab.pinned { "Tab pinned" } else { "Tab unpinned" }.to_string(),
                                    false,
                                ));
                                save_session(&tabs, &groups, &store);
                            }
                        }
                        BrowserEvent::TogglePin(id) => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                                tab.pinned = !tab.pinned;
                                save_session(&tabs, &groups, &store);
                            }
                        }
                        BrowserEvent::SleepBackgroundTabs => {
                            let mut count = 0usize;
                            for t in &mut tabs {
                                if t.id != active_id
                                    && Some(t.id) != split_tab_id
                                    && !t.pinned
                                    && !t.sleeping
                                    && !is_tab_playing_audio(t)
                                {
                                    set_tab_sleep(t, true);
                                    count += 1;
                                }
                            }
                            toast = Some((
                                if count > 0 {
                                    format!("Put {count} background tab(s) to sleep")
                                } else {
                                    "No background tabs to sleep".to_string()
                                },
                                false,
                            ));
                        }
                        BrowserEvent::MoveTab { from_id, to_id } => {
                            if from_id != to_id {
                                if let (Some(from_idx), Some(to_idx)) = (
                                    tabs.iter().position(|t| t.id == from_id),
                                    tabs.iter().position(|t| t.id == to_id),
                                ) {
                                    let moved = tabs.remove(from_idx);
                                    tabs.insert(to_idx, moved);
                                    save_session(&tabs, &groups, &store);
                                }
                            }
                        }
                        BrowserEvent::TickEmber => {
                            let now = Instant::now();
                            // Idle auto-sleep: sleep background tabs idle >= 10 minutes, or immediately
                            // when RAM usage reaches the configured auto_sleep_ram_mb threshold.
                            let (auto_sleep, ram_limit_mb) = {
                                let s = store.borrow();
                                (
                                    s.data.settings.auto_sleep_tabs,
                                    s.data.settings.auto_sleep_ram_mb,
                                )
                            };
                            if auto_sleep {
                                let idle_limit = Duration::from_secs(600);
                                let over_ram = ram_limit_mb > 0 && current_ram_mb() >= ram_limit_mb;
                                let mut ram_slept = 0usize;
                                for t in &mut tabs {
                                    if t.id != active_id
                                        && Some(t.id) != split_tab_id
                                        && !t.pinned
                                        && !t.sleeping
                                        && !is_tab_playing_audio(t)
                                        && (over_ram || now.duration_since(t.last_active) >= idle_limit)
                                    {
                                        set_tab_sleep(t, true);
                                        if over_ram {
                                            ram_slept += 1;
                                        }
                                    }
                                }
                                if ram_slept > 0 {
                                    toast = Some((
                                        format!("RAM limit ({ram_limit_mb} MB) hit — slept {ram_slept} tab(s)"),
                                        false,
                                    ));
                                }
                            }
                            let expired: Vec<u64> = tabs
                                .iter()
                                .filter(|t| {
                                    t.ember_expires_at.map(|exp| now >= exp).unwrap_or(false)
                                })
                                .map(|t| t.id)
                                .collect();
                            if !expired.is_empty() {
                                for eid in &expired {
                                    tabs.retain(|t| t.id != *eid);
                                }
                                cleanup_ember_profile(&tabs, &ember_dir);
                                if tabs.is_empty() {
                                    if let Ok(tab) = create_tab(
                                        next_id,
                                        &window,
                                        &mut web_context, &mut ember_context,
                                        &ctrl,
                                        &store,
                                        daemon_port,
                                        &proxy,
                                        None,
                                        true,
                                        false,
                                        false,
                                    ) {
                                        active_id = next_id;
                                        next_id += 1;
                                        tabs.push(tab);
                                    }
                                } else if expired.contains(&active_id) {
                                    let fallback = tabs[0].id;
                                    let tbh = current_toolbar_height(&store.borrow());
                                    let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                    activate_tab(&window, &mut tabs, &mut active_id, fallback, split_tab_id, tbh, auto_sleep);
                                }
                                toast = Some((
                                    format!("{} Ember tab(s) burned & cleared", expired.len()),
                                    false,
                                ));
                            }
                        }
                        BrowserEvent::CloseTab(id) => {
                            if let Some(pos) = tabs.iter().position(|t| t.id == id) {
                                if tabs[pos].pinned {
                                    toast = Some(("Unpin tab first (Alt+P or right-click)".to_string(), false));
                                } else {
                                    let removed = tabs.remove(pos);
                                    if removed.incognito {
                                        delete_all_cookies(&removed);
                                        cleanup_ember_profile(&tabs, &ember_dir);
                                    }
                                    if !removed.incognito {
                                        let u = removed.url.borrow().clone();
                                        if u.starts_with("http://") || u.starts_with("https://") {
                                            closed_tabs.push(u);
                                            if closed_tabs.len() > 25 {
                                                closed_tabs.remove(0);
                                            }
                                        }
                                    }
                                    if tabs.is_empty() {
                                        if let Ok(tab) = create_tab(
                                            next_id,
                                            &window,
                                            &mut web_context, &mut ember_context,
                                            &ctrl,
                                            &store,
                                            daemon_port,
                                            &proxy,
                                            None,
                                            true,
                                            false,
                                            false,
                                        ) {
                                            active_id = next_id;
                                            next_id += 1;
                                            tabs.push(tab);
                                        }
                                    } else if active_id == id {
                                        let fallback_idx = pos.min(tabs.len() - 1);
                                        let next_tid = tabs[fallback_idx].id;
                                        let tbh = current_toolbar_height(&store.borrow());
                                        let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                        activate_tab(&window, &mut tabs, &mut active_id, next_tid, split_tab_id, tbh, auto_sleep);
                                    }
                                    save_session(&tabs, &groups, &store);
                                }
                            }
                        }
                        BrowserEvent::CloseActiveTab => {
                            let _ = proxy.send_event(BrowserEvent::CloseTab(active_id));
                            return;
                        }
                        BrowserEvent::Back => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = tab.webview.evaluate_script("history.back();");
                            }
                        }
                        BrowserEvent::Forward => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = tab.webview.evaluate_script("history.forward();");
                            }
                        }
                        BrowserEvent::Reload => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let url = tab.url.borrow().clone();
                                if is_internal_page(&url) {
                                    render_internal_page(tab, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                                } else {
                                    let _ = tab.webview.evaluate_script("location.reload();");
                                }
                            }
                        }
                        BrowserEvent::FocusOmnibox => {
                            let _ = toolbar.evaluate_script(
                                "window.fluxdlToolbar && window.fluxdlToolbar.focusOmnibox();",
                            );
                        }
                        BrowserEvent::FindInPage => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = tab.webview.evaluate_script(FIND_IN_PAGE_JS);
                            }
                        }
                        BrowserEvent::Suggest(query) => {
                            let items: Vec<serde_json::Value> = store
                                .borrow()
                                .suggest(&query, 8)
                                .into_iter()
                                .map(|h| serde_json::json!({ "url": h.url, "title": h.title }))
                                .collect();
                            if let Ok(json) = serde_json::to_string(&items) {
                                let js = format!(
                                    "window.fluxdlToolbar && window.fluxdlToolbar.setSuggestions({json});"
                                );
                                let _ = toolbar.evaluate_script(&js);
                            }
                            return;
                        }
                        BrowserEvent::OpenDownloads => {
                            if let Some(existing) = tabs
                                .iter()
                                .find(|t| t.url.borrow().as_str() == INTERNAL_DOWNLOADS)
                            {
                                let eid = existing.id;
                                let tbh = current_toolbar_height(&store.borrow());
                                let auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                                activate_tab(&window, &mut tabs, &mut active_id, eid, split_tab_id, tbh, auto_sleep);
                            } else if let Ok(tab) = create_tab(
                                next_id,
                                &window,
                                &mut web_context, &mut ember_context,
                                &ctrl,
                                &store,
                                daemon_port,
                                &proxy,
                                Some(INTERNAL_DOWNLOADS.to_string()),
                                true,
                                false,
                                false,
                            ) {
                                let new_id = next_id;
                                next_id += 1;
                                for t in &tabs {
                                    let _ = t.webview.set_visible(false);
                                }
                                tabs.push(tab);
                                active_id = new_id;
                            }
                            maybe_start_daemon(daemon_port);
                            poll_daemon_downloads(proxy.clone());
                        }
                        BrowserEvent::DlRefresh => {
                            poll_daemon_downloads(proxy.clone());
                            return;
                        }
                        BrowserEvent::DlUpdated { online, tasks } => {
                            if let Some(aegis) = AEGIS.get() {
                                if let Ok(mut d) = aegis.downloads.lock() {
                                    *d = (online, tasks);
                                }
                            }
                            for t in &tabs {
                                if t.url.borrow().as_str() == INTERNAL_DOWNLOADS {
                                    render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                                }
                            }
                            return;
                        }
                        BrowserEvent::DlAdd { url, mode, video_quality } => {
                            let parsed_mode = match mode.as_str() {
                                "video" => AddMode::Video,
                                "http" => AddMode::Http,
                                "torrent" => AddMode::Torrent,
                                _ => AddMode::Auto,
                            };
                            let (q, max_mbps) = {
                                let s = store.borrow();
                                (
                                    video_quality.or_else(|| Some(s.data.settings.video_quality.clone())),
                                    Some(s.data.settings.max_download_mbps).filter(|&m| m > 0),
                                )
                            };
                            maybe_start_daemon(daemon_port);
                            forward_to_daemon_with_mode(
                                url,
                                parsed_mode,
                                q,
                                max_mbps,
                                "download".to_string(),
                                proxy.clone(),
                            );
                            poll_daemon_downloads(proxy.clone());
                        }
                        BrowserEvent::DlPause(id) => {
                            daemon_task_action(
                                reqwest::Method::POST,
                                format!("/api/tasks/{id}/pause"),
                                proxy.clone(),
                            );
                        }
                        BrowserEvent::DlResume(id) => {
                            daemon_task_action(
                                reqwest::Method::POST,
                                format!("/api/tasks/{id}/resume"),
                                proxy.clone(),
                            );
                        }
                        BrowserEvent::DlRemove(id) => {
                            daemon_task_action(
                                reqwest::Method::DELETE,
                                format!("/api/tasks/{id}"),
                                proxy.clone(),
                            );
                        }
                        BrowserEvent::DlClearCompleted => {
                            daemon_clear_completed(proxy.clone());
                        }
                        BrowserEvent::DlOpenFolder(path) => {
                            #[cfg(windows)]
                            {
                                if !path.trim().is_empty() && std::path::Path::new(&path).exists() {
                                    let _ = std::process::Command::new("explorer")
                                        .arg(format!("/select,{path}"))
                                        .spawn();
                                } else if let Ok(cfg) = AppConfig::load_or_create() {
                                    let _ = std::process::Command::new("explorer")
                                        .arg(&cfg.download_dir)
                                        .spawn();
                                }
                            }
                            #[cfg(not(windows))]
                            {
                                let _ = path;
                            }
                        }
                        BrowserEvent::DownloadVideo => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let url = tab.url.borrow().clone();
                                if url.starts_with("http://") || url.starts_with("https://") {
                                    let (q, max_mbps) = {
                                        let s = store.borrow();
                                        (
                                            s.data.settings.video_quality.clone(),
                                            Some(s.data.settings.max_download_mbps).filter(|&m| m > 0),
                                        )
                                    };
                                    forward_to_daemon_with_mode(
                                        url,
                                        AddMode::Video,
                                        Some(q.clone()),
                                        max_mbps,
                                        format!("fast video ({q})"),
                                        proxy.clone(),
                                    );
                                    toast = Some((
                                        format!("Sending video ({q}) to FluxDL..."),
                                        false,
                                    ));
                                } else {
                                    toast = Some((
                                        "Open a video page first".to_string(),
                                        true,
                                    ));
                                }
                            }
                        }
                        BrowserEvent::OpenInternal(page) => {
                            if page != INTERNAL_BOOKMARKS {
                                selected_bm_folder = None;
                            }
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_id) {
                                *tab.url.borrow_mut() = page.clone();
                                *tab.expect_internal_data.borrow_mut() = true;
                                let (html, title) = internal_html(&page);
                                tab.title = title.to_string();
                                let _ = tab.webview.load_html(html);
                                render_internal_page(tab, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                                if page == INTERNAL_EXTENSIONS {
                                    wv2_refresh_extensions(tab, proxy.clone());
                                }
                            }
                        }
                        BrowserEvent::OpenBookmarkFolder(folder) => {
                            selected_bm_folder = Some(folder);
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_id) {
                                *tab.url.borrow_mut() = INTERNAL_BOOKMARKS.to_string();
                                *tab.expect_internal_data.borrow_mut() = true;
                                let (html, title) = internal_html(INTERNAL_BOOKMARKS);
                                tab.title = title.to_string();
                                let _ = tab.webview.load_html(html);
                                render_internal_page(tab, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                        }
                        BrowserEvent::ToggleShields => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let url = tab.url.borrow().clone();
                                let currently_up = ctrl.borrow().stats_for_url(&url).shields_up;
                                let next = !currently_up;
                                if let Some(stats) =
                                    ctrl.borrow_mut().toggle_shields_for_url(&url, next)
                                {
                                    if let Ok(parsed) = url::Url::parse(&url) {
                                        if let Some(host) = parsed.host_str() {
                                            store
                                                .borrow_mut()
                                                .set_shield_host_enabled(host, stats.shields_up);
                                        }
                                    }
                                    toast = Some((
                                        if stats.shields_up {
                                            "Shields ON for this site".to_string()
                                        } else {
                                            "Shields OFF for this site".to_string()
                                        },
                                        !stats.shields_up,
                                    ));
                                    if url.starts_with("http://") || url.starts_with("https://") {
                                        let _ = tab.webview.evaluate_script("location.reload();");
                                    }
                                } else {
                                    toast =
                                        Some(("Open a website to toggle Shields".to_string(), false));
                                }
                            }
                        }
                        BrowserEvent::ToggleBookmark => {
                            refresh_bookmarks = true;
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let url = tab.url.borrow().clone();
                                if !is_internal_page(&url) {
                                    let added = store.borrow_mut().toggle_bookmark(&url, &tab.title);
                                    toast = Some((
                                        if added {
                                            "Bookmark saved".to_string()
                                        } else {
                                            "Bookmark removed".to_string()
                                        },
                                        false,
                                    ));
                                }
                            }
                        }
                        BrowserEvent::AddBookmark { url, title, folder } => {
                            refresh_bookmarks = true;
                            let resolved = BrowserController::resolve_omnibox_input_custom(
                                &url,
                                store.borrow().data.settings.search_engine,
                                store.borrow().data.settings.custom_search_template.as_deref(),
                            );
                            store.borrow_mut().add_bookmark_in_folder(resolved, title, folder);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                            toast = Some(("Bookmark added".to_string(), false));
                        }
                        BrowserEvent::AddBookmarkFolder(name) => {
                            refresh_bookmarks = true;
                            let ok = store.borrow_mut().add_bookmark_folder(&name);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), Some(&name));
                            }
                            toast = Some((
                                if ok { format!("Created folder \"{name}\"") } else { "Folder already exists".to_string() },
                                !ok,
                            ));
                        }
                        BrowserEvent::RenameBookmarkFolder { old_name, new_name } => {
                            refresh_bookmarks = true;
                            store.borrow_mut().rename_bookmark_folder(&old_name, &new_name);
                            selected_bm_folder = Some(new_name.clone());
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                            toast = Some((format!("Renamed folder to \"{new_name}\""), false));
                        }
                        BrowserEvent::DeleteBookmarkFolder(name) => {
                            refresh_bookmarks = true;
                            store.borrow_mut().delete_bookmark_folder(&name);
                            selected_bm_folder = None;
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("Folder deleted (bookmarks moved to Unfiled)".to_string(), false));
                        }
                        BrowserEvent::MoveBookmarkFolder { id, folder } => {
                            refresh_bookmarks = true;
                            store.borrow_mut().move_bookmark_to_folder(&id, folder);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                            toast = Some(("Bookmark moved".to_string(), false));
                        }
                        BrowserEvent::RemoveBookmark(id) => {
                            refresh_bookmarks = true;
                            store.borrow_mut().remove_bookmark(&id);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                        }
                        BrowserEvent::ExportBookmarks => {
                            let html = store.borrow().export_bookmarks_html();
                            let target_dir = AppConfig::load_or_create()
                                .map(|c| c.download_dir)
                                .unwrap_or_else(|_| std::path::PathBuf::from("."));
                            let out_path = target_dir.join("kestrel-bookmarks.html");
                            let _ = std::fs::create_dir_all(&target_dir);
                            match std::fs::write(&out_path, html) {
                                Ok(()) => {
                                    #[cfg(windows)]
                                    let _ = std::process::Command::new("explorer")
                                        .arg(format!("/select,{}", out_path.display()))
                                        .spawn();
                                    toast = Some((
                                        format!("Exported to {}", out_path.display()),
                                        false,
                                    ));
                                }
                                Err(e) => {
                                    toast = Some((format!("Export failed: {e}"), true));
                                }
                            }
                        }
                        BrowserEvent::ImportBookmarks(html) => {
                            refresh_bookmarks = true;
                            let added = store.borrow_mut().import_bookmarks_html(&html);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some((
                                format!("Imported {added} new bookmark(s)"),
                                false,
                            ));
                        }
                        BrowserEvent::RemoveHistory(url) => {
                            store.borrow_mut().remove_history(&url);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                        }
                        BrowserEvent::ClearHistory => {
                            store.borrow_mut().clear_history();
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("History cleared".to_string(), false));
                        }
                        BrowserEvent::ResetAllowlist => {
                            store.borrow_mut().reset_shield_allowlist();
                            let fresh = load_controller(&store.borrow());
                            *ctrl.borrow_mut() = fresh;
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("Shields allowlist reset".to_string(), false));
                        }
                        BrowserEvent::ResetTotals => {
                            store.borrow_mut().reset_privacy_totals();
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("Privacy counters reset".to_string(), false));
                        }
                        BrowserEvent::OpenDefaultBrowserSettings => {
                            #[cfg(windows)]
                            {
                                crate::register_kestrel_default_browser_hkcu();
                                let ok = std::process::Command::new("cmd")
                                    .args(["/c", "start", "", "ms-settings:defaultapps?registeredAppUser=Kestrel"])
                                    .spawn()
                                    .is_ok();
                                if !ok {
                                    let _ = std::process::Command::new("cmd")
                                        .args(["/c", "start", "", "ms-settings:defaultapps"])
                                        .spawn();
                                }
                                toast = Some((
                                    "Registered Kestrel — click Kestrel in Default Apps to confirm".to_string(),
                                    false,
                                ));
                            }
                            #[cfg(target_os = "linux")]
                            {
                                let _ = std::process::Command::new("xdg-settings")
                                    .args(["set", "default-web-browser", "kestrel.desktop"])
                                    .spawn();
                                toast = Some(("Requested default browser via xdg-settings".to_string(), false));
                            }
                            #[cfg(target_os = "macos")]
                            {
                                toast = Some(("Set Kestrel as default in System Settings → Desktop & Dock".to_string(), false));
                            }
                        }
                        BrowserEvent::CheckUpdates => {
                            let repo = store.borrow().data.settings.update_repo.clone().unwrap_or_default();
                            if repo.trim().is_empty() || !repo.contains('/') {
                                toast = Some(("Set GitHub owner/repo in Settings → About first".to_string(), true));
                            } else if !cfg!(windows) {
                                toast = Some(("In-app self-update is Windows-only; re-run the installer to update".to_string(), false));
                            } else {
                                let proxy_u = proxy.clone();
                                std::thread::spawn(move || {
                                    let ev = match updater::check(&repo) {
                                        Ok(available) => BrowserEvent::UpdateCheck { available },
                                        Err(e) => BrowserEvent::Toast {
                                            text: format!("Update check failed: {e}"),
                                            warn: true,
                                        },
                                    };
                                    let _ = proxy_u.send_event(ev);
                                });
                            }
                        }
                        BrowserEvent::UpdateCheck { available } => {
                            if let Some(a) = AEGIS.get()
                                && let Ok(mut guard) = a.update.lock()
                            {
                                *guard = available.clone();
                            }
                            toast = Some(match &available {
                                Some(info) => (format!("Update {} available — use Update now in About", info.tag), false),
                                None => (format!("Up to date (v{})", env!("CARGO_PKG_VERSION")), false),
                            });
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                            }
                        }
                        BrowserEvent::ApplyUpdate => {
                            let info = AEGIS.get().and_then(|a| a.update.lock().ok().and_then(|u| u.clone()));
                            if let Some(info) = info {
                                toast = Some((format!("Downloading {}…", info.tag), false));
                                let proxy_u = proxy.clone();
                                std::thread::spawn(move || {
                                    let send_err = |e: anyhow::Error| {
                                        let _ = proxy_u.send_event(BrowserEvent::Toast {
                                            text: format!("Update failed: {e}"),
                                            warn: true,
                                        });
                                    };
                                    let stage = match updater::download_and_stage(&info) {
                                        Ok(s) => s,
                                        Err(e) => { send_err(e); return; }
                                    };
                                    let exe = match std::env::current_exe() {
                                        Ok(e) => e,
                                        Err(e) => { send_err(e.into()); return; }
                                    };
                                    let install = exe.parent().unwrap_or(&exe).to_path_buf();
                                    let mut cmd = std::process::Command::new(&exe);
                                    cmd.args([
                                        "--apply-update",
                                        &stage.to_string_lossy(),
                                        &install.to_string_lossy(),
                                    ])
                                    .stdin(std::process::Stdio::null())
                                    .stdout(std::process::Stdio::null())
                                    .stderr(std::process::Stdio::null());
                                    #[cfg(windows)]
                                    {
                                        use std::os::windows::process::CommandExt;
                                        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
                                    }
                                    match cmd.spawn() {
                                        Ok(_) => {
                                            let _ = proxy_u.send_event(BrowserEvent::Toast {
                                                text: "Installing update and restarting…".to_string(),
                                                warn: false,
                                            });
                                            std::thread::sleep(Duration::from_millis(250));
                                            std::process::exit(0);
                                        }
                                        Err(e) => send_err(e.into()),
                                    }
                                });
                            } else {
                                toast = Some(("No update available — check for updates first".to_string(), true));
                            }
                        }
                        BrowserEvent::ResetSettings => {
                            store.borrow_mut().reset_settings_to_default();
                            let fresh = load_controller(&store.borrow());
                            *ctrl.borrow_mut() = fresh;
                            let tbh = current_toolbar_height(&store.borrow());
                            let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                            let _ = toolbar.set_bounds(rect(0.0, 0.0, logical.width, tbh));
                            layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("Settings reset to defaults".to_string(), false));
                        }
                        BrowserEvent::ToggleReaderMode => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                let url = tab.url.borrow().clone();
                                if url.starts_with("http://") || url.starts_with("https://") {
                                    let _ = tab.webview.evaluate_script(READER_MODE_JS);
                                } else {
                                    toast = Some(("Open an article to use Reader Mode".to_string(), false));
                                }
                            }
                        }
                        BrowserEvent::SaveNewTabBg {
                            preset,
                            url,
                            dim,
                            blur,
                            show_stats,
                            show_links,
                        } => {
                            let clean_url = url
                                .map(|u| u.trim().to_string())
                                .filter(|u| u.starts_with("https://") || u.starts_with("HTTPS://"));
                            {
                                let mut s = store.borrow_mut();
                                s.data.settings.newtab_bg_preset = preset;
                                if clean_url.is_some() {
                                    s.data.settings.newtab_bg_use_upload = false;
                                }
                                s.data.settings.newtab_bg_url = clean_url;
                                s.data.settings.newtab_bg_dim = dim.min(85);
                                s.data.settings.newtab_bg_blur = blur.min(16);
                                s.data.settings.newtab_show_stats = show_stats;
                                s.data.settings.newtab_show_links = show_links;
                                let _ = s.save();
                            }
                            for t in &tabs {
                                if t.url.borrow().as_str() == INTERNAL_NEWTAB {
                                    render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                                }
                            }
                        }
                        BrowserEvent::UploadNewTabBg { data_url } => {
                            match save_newtab_bg_upload(&data_url) {
                                Ok(()) => {
                                    let mut s = store.borrow_mut();
                                    s.data.settings.newtab_bg_use_upload = true;
                                    s.data.settings.newtab_bg_url = None;
                                    let _ = s.save();
                                    drop(s);
                                    for t in &tabs {
                                        if t.url.borrow().as_str() == INTERNAL_NEWTAB {
                                            render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                                        }
                                    }
                                    toast = Some(("Custom New Tab wallpaper saved".to_string(), false));
                                }
                                Err(e) => {
                                    toast = Some((format!("Wallpaper upload failed: {e}"), true));
                                }
                            }
                        }
                        BrowserEvent::ClearNewTabBgUpload { preset } => {
                            clear_newtab_bg_upload_files();
                            {
                                let mut s = store.borrow_mut();
                                s.data.settings.newtab_bg_preset = preset;
                                s.data.settings.newtab_bg_use_upload = false;
                                s.data.settings.newtab_bg_url = None;
                                s.data.settings.newtab_bg_dim = 45;
                                s.data.settings.newtab_bg_blur = 0;
                                let _ = s.save();
                            }
                            for t in &tabs {
                                if t.url.borrow().as_str() == INTERNAL_NEWTAB {
                                    render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                                }
                            }
                        }
                        BrowserEvent::ExtInstallPath(raw_path) => {
                            let src = std::path::PathBuf::from(raw_path.trim());
                            let lower_ext = src
                                .extension()
                                .and_then(|e| e.to_str())
                                .map(|e| e.to_ascii_lowercase())
                                .unwrap_or_default();
                            if src.is_file() && matches!(lower_ext.as_str(), "crx" | "crx3" | "zip") {
                                let fname = src
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("extension.zip")
                                    .to_string();
                                match std::fs::read(&src)
                                    .map_err(anyhow::Error::from)
                                    .and_then(|bytes| extract_ext_archive(&bytes, &fname, &extensions_dir()))
                                {
                                    Ok(dst) => {
                                        if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                            wv2_add_extension(tab, &dst, proxy.clone());
                                        }
                                        toast = Some(("Installing extension archive...".to_string(), false));
                                    }
                                    Err(e) => {
                                        toast = Some((format!("Extension install failed: {e}"), true));
                                    }
                                }
                            } else if !src.join("manifest.json").is_file() {
                                toast = Some(("Provide a folder with manifest.json or a .crx/.crx3/.zip file".to_string(), true));
                            } else {
                                let slug = src
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .filter(|s| {
                                        !s.is_empty()
                                            && *s != "."
                                            && *s != ".."
                                            && !s.contains('/')
                                            && !s.contains('\\')
                                    })
                                    .unwrap_or("extension")
                                    .to_string();
                                let ext_root = extensions_dir();
                                let dst = ext_root.join(&slug);
                                let target = if dst == src {
                                    src
                                } else {
                                    let tmp = ext_root.join(format!("{slug}.tmp"));
                                    let _ = std::fs::remove_dir_all(&tmp);
                                    if copy_dir_recursive(&src, &tmp).is_ok() {
                                        let _ = std::fs::remove_dir_all(&dst);
                                        if std::fs::rename(&tmp, &dst).is_ok() {
                                            dst
                                        } else {
                                            let _ = std::fs::remove_dir_all(&tmp);
                                            src
                                        }
                                    } else {
                                        let _ = std::fs::remove_dir_all(&tmp);
                                        src
                                    }
                                };
                                if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                    wv2_add_extension(tab, &target, proxy.clone());
                                }
                                toast = Some(("Installing Chrome extension...".to_string(), false));
                            }
                        }
                        BrowserEvent::ExtInstallArchive { filename, data_url } => {
                            use base64::Engine as _;
                            let b64 = data_url
                                .split_once(',')
                                .map(|(_, rest)| rest)
                                .unwrap_or(&data_url);
                            match base64::engine::general_purpose::STANDARD
                                .decode(b64)
                                .map_err(anyhow::Error::from)
                                .and_then(|bytes| extract_ext_archive(&bytes, &filename, &extensions_dir()))
                            {
                                Ok(dst) => {
                                    if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                        wv2_add_extension(tab, &dst, proxy.clone());
                                    }
                                    toast = Some(("Installing extension archive...".to_string(), false));
                                }
                                Err(e) => {
                                    toast = Some((format!("Extension install failed: {e}"), true));
                                }
                            }
                        }
                        BrowserEvent::ExtToggle { id, enabled } => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                wv2_toggle_or_remove_extension(tab, id, Some(enabled), proxy.clone());
                            }
                        }
                        BrowserEvent::ExtRemove(id) => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                wv2_toggle_or_remove_extension(tab, id, None, proxy.clone());
                            }
                            toast = Some(("Extension removed".to_string(), false));
                        }
                        BrowserEvent::ExtRefresh => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                                wv2_refresh_extensions(tab, proxy.clone());
                            }
                            return;
                        }
                        BrowserEvent::ExtOpenFolder => {
                            let dir = extensions_dir();
                            #[cfg(windows)]
                            let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                            #[cfg(target_os = "linux")]
                            let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
                            #[cfg(target_os = "macos")]
                            let _ = std::process::Command::new("open").arg(&dir).spawn();
                            return;
                        }
                        BrowserEvent::ExtUpdated(items) => {
                            if let Some(aegis) = AEGIS.get() {
                                if let Ok(mut guard) = aegis.extensions.lock() {
                                    *guard = items;
                                }
                            }
                            for t in &tabs {
                                if t.url.borrow().as_str() == INTERNAL_EXTENSIONS {
                                    render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                                }
                            }
                            return;
                        }
                        BrowserEvent::UpdateFilters => {
                            let proxy_upd = proxy.clone();
                            std::thread::spawn(move || match fetch_and_save_filter_lists() {
                                Ok(count) => {
                                    let _ = proxy_upd.send_event(BrowserEvent::FiltersUpdated {
                                        rule_count: count,
                                    });
                                }
                                Err(e) => {
                                    let _ = proxy_upd.send_event(BrowserEvent::Toast {
                                        text: format!("Filter update failed: {e}"),
                                        warn: true,
                                    });
                                }
                            });
                            toast = Some(("Updating EasyList + EasyPrivacy...".to_string(), false));
                        }
                        BrowserEvent::FiltersUpdated { rule_count } => {
                            let cache = AppConfig::cache_dir()
                                .map(|d| d.join("adblock.bin"))
                                .unwrap_or_else(|_| std::path::PathBuf::from("adblock.bin"));
                            let engine = ShieldsEngine::load_or_baseline(&cache);
                            {
                                let mut c = ctrl.borrow_mut();
                                c.replace_engine(engine);
                                c.set_disabled_hosts(store.borrow().data.disabled_shield_hosts.iter());
                            }
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some((format!("Loaded {rule_count} adblock rules!"), false));
                        }
                        BrowserEvent::UpdateSettings {
                            search_engine,
                            theme,
                            ember_minutes,
                            auto_sleep_tabs,
                            auto_sleep_ram_mb,
                            block_ads_globally,
                            https_upgrade,
                            strip_trackers,
                            fingerprint_farbling,
                            send_privacy_headers,
                            restore_session,
                            show_bookmarks_bar,
                            clear_history_on_exit,
                            clear_cookies_on_exit,
                            intercept_downloads,
                            download_connections,
                            video_quality,
                            max_download_mbps,
                            watch_clipboard,
                            custom_search_template,
                            home_url,
                            google_client_id,
                            update_repo,
                        } => {
                            let conns = download_connections.clamp(1, 32);
                            let clean_custom_search = custom_search_template
                                .map(|v| v.trim().to_string())
                                .filter(|v| !v.is_empty());
                            {
                                let mut s = store.borrow_mut();
                                s.data.settings.search_engine = search_engine;
                                s.data.settings.theme = theme;
                                s.data.settings.ember_minutes = ember_minutes;
                                s.data.settings.auto_sleep_tabs = auto_sleep_tabs;
                                s.data.settings.auto_sleep_ram_mb = auto_sleep_ram_mb;
                                s.data.settings.block_ads_globally = block_ads_globally;
                                s.data.settings.https_upgrade = https_upgrade;
                                s.data.settings.strip_trackers = strip_trackers;
                                s.data.settings.fingerprint_farbling = fingerprint_farbling;
                                s.data.settings.send_privacy_headers = send_privacy_headers;
                                s.data.settings.restore_session = restore_session;
                                s.data.settings.show_bookmarks_bar = show_bookmarks_bar;
                                s.data.settings.clear_history_on_exit = clear_history_on_exit;
                                s.data.settings.clear_cookies_on_exit = clear_cookies_on_exit;
                                s.data.settings.intercept_downloads = intercept_downloads;
                                s.data.settings.download_connections = conns;
                                s.data.settings.video_quality = video_quality;
                                s.data.settings.max_download_mbps = max_download_mbps;
                                s.data.settings.watch_clipboard = watch_clipboard;
                                s.data.settings.custom_search_template = clean_custom_search.clone();
                                if let Some(h) = home_url {
                                    let trimmed = h.trim().to_string();
                                    s.data.settings.home_url = if trimmed.is_empty() {
                                        None
                                    } else {
                                        Some(trimmed)
                                    };
                                }
                                if let Some(cid) = google_client_id {
                                    let trimmed = cid.trim().to_string();
                                    s.data.settings.google_client_id = if trimmed.is_empty() {
                                        None
                                    } else {
                                        Some(trimmed)
                                    };
                                }
                                if let Some(repo) = update_repo {
                                    let trimmed = repo.trim().to_string();
                                    s.data.settings.update_repo = if trimmed.is_empty() {
                                        None
                                    } else {
                                        Some(trimmed)
                                    };
                                }
                                let _ = s.save();
                            }
                            if let Ok(mut cfg) = AppConfig::load_or_create() {
                                cfg.max_http_connections = conns;
                                let _ = cfg.save();
                            }
                            {
                                let mut c = ctrl.borrow_mut();
                                c.set_search_engine(search_engine);
                                c.set_custom_search_template(clean_custom_search);
                                c.set_global_enabled(block_ads_globally);
                                c.set_privacy_flags(
                                    https_upgrade,
                                    strip_trackers,
                                    fingerprint_farbling,
                                );
                            }
                            let tbh = current_toolbar_height(&store.borrow());
                            let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                            let _ = toolbar.set_bounds(rect(0.0, 0.0, logical.width, tbh));
                            layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("Settings saved".to_string(), false));
                        }
                        BrowserEvent::GoogleSignIn { client_id } => {
                            let trimmed = client_id.trim().to_string();
                            {
                                let mut s = store.borrow_mut();
                                s.data.settings.google_client_id = if trimmed.is_empty() {
                                    None
                                } else {
                                    Some(trimmed.clone())
                                };
                                let _ = s.save();
                            }
                            let proxy_auth = proxy.clone();
                            std::thread::spawn(move || match crate::auth::sign_in_with_google(&trimmed) {
                                Ok(profile) => {
                                    let _ = proxy_auth
                                        .send_event(BrowserEvent::GoogleSignInDone(profile));
                                }
                                Err(e) => {
                                    let _ = proxy_auth.send_event(BrowserEvent::Toast {
                                        text: format!("Google sign-in: {e}"),
                                        warn: true,
                                    });
                                }
                            });
                            toast = Some((
                                "Finish Google sign-in in your default browser...".to_string(),
                                false,
                            ));
                        }
                        BrowserEvent::GoogleSignInDone(profile) => {
                            let name = profile.name.clone();
                            store.borrow_mut().set_profile(profile);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some((format!("Signed in as {name}"), false));
                        }
                        BrowserEvent::LocalSignIn { name, email } => {
                            let profile = UserProfile {
                                name: name.trim().to_string(),
                                email: email.trim().to_string(),
                                picture: None,
                                provider: "local".to_string(),
                                signed_in_at: Utc::now(),
                            };
                            let display = profile.name.clone();
                            store.borrow_mut().set_profile(profile);
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some((format!("Signed in as {display}"), false));
                        }
                        BrowserEvent::SignOut => {
                            store.borrow_mut().clear_profile();
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                            toast = Some(("Signed out".to_string(), false));
                        }
                        BrowserEvent::UpdateNetwork {
                            mode,
                            kill_switch,
                            tor_level,
                            dns_provider,
                            custom_doh_url,
                            tor_socks_addr,
                            wg_socks_addr,
                            proxy_bypass_hosts,
                        } => {
                            let wg_opt = {
                                let t = wg_socks_addr.trim();
                                if t.is_empty() { None } else { Some(t.to_string()) }
                            };
                            let mut next_policy = store.borrow().data.network.clone();
                            next_policy.mode = mode;
                            next_policy.kill_switch = kill_switch;
                            next_policy.tor_level = tor_level;
                            if let Some(dp) = dns_provider {
                                next_policy.dns_provider = dp;
                            }
                            if let Some(cu) = custom_doh_url {
                                let t = cu.trim().to_string();
                                next_policy.custom_doh_url = if t.is_empty() { None } else { Some(t) };
                            }
                            if let Some(bp) = proxy_bypass_hosts {
                                next_policy.proxy_bypass_hosts = bp.trim().to_string();
                            }
                            next_policy.tor_socks_addr = tor_socks_addr.trim().to_string();
                            next_policy.wg_socks_addr = wg_opt;
                            store.borrow_mut().save_network_policy(next_policy.clone());

                            if let Some(aegis) = AEGIS.get() {
                                let mut nc = aegis.net_ctrl.blocking_write();
                                nc.policy = next_policy;
                                let h = nc.refresh_health();
                                if let Ok(mut guard) = aegis.health.lock() {
                                    *guard = h;
                                }
                                let msg = if nc.is_kill_switch_tripped() {
                                    (format!("{} — kill-switch ACTIVE (blocking leaks)", nc.policy.mode.label()), true)
                                } else {
                                    (format!("Routing set to {}", nc.policy.mode.label()), false)
                                };
                                toast = Some(msg);
                            }
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                        }
                        BrowserEvent::ProbeNetwork => {
                            if let Some(aegis) = AEGIS.get() {
                                let h = aegis.net_ctrl.blocking_write().refresh_health();
                                if let Ok(mut guard) = aegis.health.lock() {
                                    *guard = h;
                                }
                                toast = Some((
                                    format!(
                                        "Tor: {} · VPN: {}",
                                        if h.tor_connected { "OK" } else { "offline" },
                                        if h.wireguard_connected { "OK" } else { "offline" }
                                    ),
                                    false,
                                ));
                            }
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                        }
                        BrowserEvent::ValidateWireGuard(conf) => {
                            match validate_wireguard_conf(&conf) {
                                Ok(summary) => {
                                    let text = format!(
                                        "Valid! Address {} · Endpoint {} · {} peer(s)",
                                        summary.address, summary.endpoint, summary.peer_count
                                    );
                                    let mut next = store.borrow().data.network.clone();
                                    next.wg_endpoint_label = Some(summary.endpoint);
                                    store.borrow_mut().save_network_policy(next);
                                    if let Some(aegis) = AEGIS.get() {
                                        if let Ok(mut m) = aegis.wg_msg.lock() {
                                            *m = Some((true, text.clone()));
                                        }
                                    }
                                    toast = Some(("WireGuard config valid".to_string(), false));
                                }
                                Err(e) => {
                                    if let Some(aegis) = AEGIS.get() {
                                        if let Ok(mut m) = aegis.wg_msg.lock() {
                                            *m = Some((false, e.to_string()));
                                        }
                                    }
                                    toast = Some(("Invalid WireGuard config".to_string(), true));
                                }
                            }
                            for t in &tabs {
                                render_internal_page(t, &store.borrow(), &ctrl.borrow(), None);
                            }
                        }
                        BrowserEvent::TitleChanged { tab_id, title } => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                if !title.trim().is_empty() {
                                    tab.title = title;
                                }
                            }
                        }
                        BrowserEvent::PageFinished { tab_id, url } => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
                                let tab_url = tab.url.borrow().clone();
                                if is_internal_page(&tab_url) {
                                    render_internal_page(tab, &store.borrow(), &ctrl.borrow(), selected_bm_folder.as_deref());
                                } else if url.starts_with("http://") || url.starts_with("https://")
                                {
                                    let _ = tab.webview.evaluate_script(SHORTCUT_GUARD_JS);
                                    let script = ctrl.borrow().injection_script_for(&url);
                                    if !script.is_empty() {
                                        let _ = tab.webview.evaluate_script(&script);
                                    }
                                    if let Some(host) = url_host(&url) {
                                        let z = store.borrow().get_site_zoom(&host);
                                        if (z - 1.0).abs() > 0.01 {
                                            apply_tab_zoom(tab, z);
                                        }
                                    }
                                    if !tab.incognito {
                                        store.borrow_mut().record_visit(&url, &tab.title);
                                        save_session(&tabs, &groups, &store);
                                    }
                                }
                            }
                        }
                        BrowserEvent::DownloadCompleted { ok, name } => {
                            toast = Some((
                                if ok {
                                    format!("Downloaded {name}")
                                } else {
                                    format!("Download failed: {name}")
                                },
                                !ok,
                            ));
                        }
                        BrowserEvent::Toast { text, warn } => {
                            toast = Some((text, warn));
                        }
                        BrowserEvent::SyncToolbar => {}
                    }

                    sync_toolbar(
                        &toolbar,
                        &window,
                        &tabs,
                        &groups,
                        active_id,
                        split_tab_id.is_some(),
                        always_on_top,
                        refresh_bookmarks,
                        &ctrl.borrow(),
                        &store.borrow(),
                        toast.as_ref().map(|(m, w)| (m.as_str(), *w)),
                    );
                    last_toolbar_sync = Instant::now();
                }
                Event::WindowEvent {
                    event: WindowEvent::Resized(size),
                    ..
                } => {
                    let scale = window.scale_factor();
                    let logical = size.to_logical::<f64>(scale);
                    let tbh = current_toolbar_height(&store.borrow());
                    let _ = overlay.set_visible(false);
                    let _ = toolbar.set_bounds(rect(0.0, 0.0, logical.width, tbh));
                    let _auto_sleep = store.borrow().data.settings.auto_sleep_tabs;
                    layout_tabs(&window, &mut tabs, active_id, split_tab_id, tbh, true);
                }
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    save_session(&tabs, &groups, &store);
                    if store.borrow().data.settings.clear_history_on_exit {
                        store.borrow_mut().clear_history();
                    }
                    if store.borrow().data.settings.clear_cookies_on_exit {
                        for t in &tabs {
                            delete_all_cookies(t);
                        }
                    }
                    {
                        let mut s = store.borrow_mut();
                        s.data.clean_exit = true;
                        let _ = s.save();
                    }
                    let _ = std::fs::remove_dir_all(&ember_dir);
                    if let Some(aegis) = AEGIS.get() {
                        aegis.handle.shutdown();
                    }
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            }
        });
    }
}

#[cfg(all(feature = "gui", windows))]
fn register_kestrel_default_browser_hkcu() {
        use std::os::windows::process::CommandExt;
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let exe_s = exe.to_string_lossy();
        let cmd_val = format!("\"{exe_s}\" \"%1\"");
        let icon_val = format!("{exe_s},0");
        let entries: &[(&str, Option<&str>, &str)] = &[
            (r"HKCU\Software\Classes\KestrelHTML", None, "Kestrel HTML Document"),
            (r"HKCU\Software\Classes\KestrelHTML\DefaultIcon", None, &icon_val),
            (r"HKCU\Software\Classes\KestrelHTML\shell\open\command", None, &cmd_val),
            (r"HKCU\Software\Classes\KestrelHTML\Application", Some("ApplicationName"), "Kestrel"),
            (r"HKCU\Software\Classes\KestrelHTML\Application", Some("ApplicationDescription"), "Kestrel x Aegis Privacy Browser"),
            (r"HKCU\Software\Classes\KestrelHTML\Application", Some("ApplicationIcon"), &icon_val),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel", None, "Kestrel"),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\DefaultIcon", None, &icon_val),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\shell\open\command", None, &exe_s),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities", Some("ApplicationName"), "Kestrel"),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities", Some("ApplicationDescription"), "Kestrel x Aegis Privacy Browser"),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities", Some("ApplicationIcon"), &icon_val),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities\URLAssociations", Some("http"), "KestrelHTML"),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities\URLAssociations", Some("https"), "KestrelHTML"),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities\FileAssociations", Some(".htm"), "KestrelHTML"),
            (r"HKCU\Software\Clients\StartMenuInternet\Kestrel\Capabilities\FileAssociations", Some(".html"), "KestrelHTML"),
            (r"HKCU\Software\RegisteredApplications", Some("Kestrel"), r"Software\Clients\StartMenuInternet\Kestrel\Capabilities"),
        ];
        for (key, value_name, data) in entries {
            let mut c = std::process::Command::new("reg");
            c.args(["add", key]);
            match value_name {
                Some(vn) => { c.args(["/v", vn]); }
                None => { c.arg("/ve"); }
            }
            c.args(["/t", "REG_SZ", "/d", data, "/f"])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .creation_flags(0x0800_0000);
            let _ = c.status();
        }
    }

#[cfg(feature = "gui")]
fn run_browser(startup_url: Option<String>) -> Result<()> {
    gui::run(startup_url)
}

#[cfg(not(feature = "gui"))]
fn run_browser(_startup_url: Option<String>) -> Result<()> {
    println!(
        "FluxDL Privacy Browser built in headless mode.\n\
         - Test Shields routing: fluxdl-browser --check \"http://example.com/?utm_source=demo\"\n\
         - Test subresource rule: fluxdl-browser --check-subresource \"https://example.com\" \"https://doubleclick.net/ad.js\"\n\
         - Build desktop window: cargo build --release -p fluxdl-browser --features gui\n\
           (Uses WebView2 on Windows, WebKit on macOS, WebKitGTK on Linux)"
    );
    Ok(())
}

#[cfg(test)]
mod crx_tests {
    use super::strip_crx_header_to_zip;

    #[test]
    fn strips_crx3_crx2_and_passes_zip() {
        let zip = b"PK\x03\x04dummy-zip";
        assert_eq!(strip_crx_header_to_zip(zip).unwrap(), zip);

        let mut crx3 = Vec::new();
        crx3.extend_from_slice(b"Cr24");
        crx3.extend_from_slice(&3u32.to_le_bytes());
        crx3.extend_from_slice(&4u32.to_le_bytes());
        crx3.extend_from_slice(b"HDR!");
        crx3.extend_from_slice(zip);
        assert_eq!(strip_crx_header_to_zip(&crx3).unwrap(), zip);

        let mut crx2 = Vec::new();
        crx2.extend_from_slice(b"Cr24");
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&3u32.to_le_bytes());
        crx2.extend_from_slice(b"PK");
        crx2.extend_from_slice(b"SIG");
        crx2.extend_from_slice(zip);
        assert_eq!(strip_crx_header_to_zip(&crx2).unwrap(), zip);

        assert!(strip_crx_header_to_zip(b"NOT_AN_ARCHIVE").is_err());
        assert!(strip_crx_header_to_zip(b"Cr24\x03\x00\x00\x00\xff\x00\x00\x00").is_err());
    }
}
