# Changelog

All notable changes to **Kestrel × Aegis** are documented here.

## [0.8.4] - 2026-12-28
### Fixed
- **Full Native Keyboard Shortcuts (fixes `Ctrl+Shift+T`):** Added a native WebView2 `add_AcceleratorKeyPressed` hook on both the toolbar and every content tab so shortcuts work even inside iframes, video players, PDFs, or before JS loads — and fixed `ReopenClosedTab` to call `layout_tabs(...)` so reopened tabs are properly sized and visible.
- **Added Missing Browser Shortcuts:** `Ctrl+Shift+Tab` / `Ctrl+PageUp` (previous tab), `Ctrl+PageDown` (next tab), `Ctrl+1..8` / `Ctrl+9` (jump to tab / last tab), `Alt+Left` / `Alt+Right` (back/forward), `Alt+D` / `F6` (focus address bar), `Ctrl+Shift+B` (toggle bookmarks bar), `Ctrl+,` (Settings), and `F11` (fullscreen).

## [0.8.3] - 2026-12-25
### Fixed
- **Background Audio / YouTube Protection:** Both automatic (`TickEmber` idle & RAM threshold) and manual (`SleepBackgroundTabs`) tab sleeping now skip tabs actively playing audio (`!is_tab_playing_audio(t)`), plus manual sleep now respects pinned and split-view tabs.

## [0.8.2] - 2026-12-25
### Fixed
- **Wired `max_download_mbps` Speed Limiter:** The Max Download Speed setting in Kestrel now flows end-to-end into `fluxdl-core` — pacing segmented/single HTTP downloads via chunk throttling and passing `--limit-rate` (and `aria2c --max-download-limit`) to `yt-dlp`.

## [0.8.1] - 2026-12-25
### Changed
- **Simplified to Normal (Direct) Mode:** Removed the `DIRECT` / `TOR` / `VPN` / `TOR + VPN` routing pill from the toolbar and simplified the Settings Network tab to **Normal (Direct)** + **Encrypted DNS (DoH)** + **Proxy Bypass List** so everyday browsing stays clean and uncluttered.

## [0.8.0] - 2026-12-25
### Added
- **RFC 1929 SOCKS5 Stream Isolation (`aegis-proxy`):** `Socks5Connector` now negotiates username/password auth (`0x02`) when a first-party `isolation_key` is set, giving real Tor daemons automatic per-site circuit isolation (`IsolateSOCKSAuth`) while staying backward-compatible with no-auth (`0x00`) proxies.
- **SignPath Foundation Guide (`.github/SIGNPATH.md`):** Ready-to-submit checklist for free OSS Authenticode signing to resolve Windows Smart App Control warnings permanently.
- **Architecture Diagram (`README.md`):** Added a Mermaid overview showing WebView2, `adblock-rust`, `aegis-proxy`, and `fluxdl-daemon`.

## [0.7.0] - 2026-12-25
### Added
- **Drag-to-Reorder Tabs:** Drag any tab in the tab strip to reorder open tabs (with visual drop indicator and persistent order on restart).
- **`.crx3` / `.zip` Extension Installer:** Drag and drop `.crx`, `.crx3`, or `.zip` Chrome extension archives onto `fluxdl://extensions` (or paste their file path) — safely strips CRX2/CRX3 headers, validates magic bytes, stages via system `tar`, and loads natively into WebView2.
- **Auto-Sleep RAM Threshold:** Configurable memory ceiling in Settings (`Off` / `400` / `600` / `800` / `1200` / `1600 MB`) tied directly to the live RAM meter to automatically sleep idle background tabs when RAM exceeds the threshold.

## [0.6.5] - 2026-12-24
### Added
- **Live RAM Meter (Madify-style Fire Meter):** Real-time memory pill on the toolbar showing Kestrel's working set in MB (green/amber/red thresholds); click it to immediately sleep background tabs.
- **Clean `⋮` Overflow Menu:** Decluttered the toolbar by moving secondary actions (*New Ember Private Tab*, *Quick Switcher*, *Split View*, *Sleep Background Tabs*, *Always on Top*, *History*, *Bookmarks*, *Leak Check*, *Burn All*) into the floating `overlay.html` menu.
- **12 Live Themes:** Added `Nord`, `Sunset`, `Ocean`, `Rose`, `Forest`, and `Solarized` alongside the existing 6 themes (`Obsidian`, `Midnight`, `Emerald`, `Crimson`, `Violet`, `Light`).
- **Warning Cleanup:** Silenced the 3 unused `auto_sleep` variable warnings in `main.rs`.

## [0.6.4] - 2026-12-24
### Security
- **Restricted daemon CORS & config rotation (`fluxdl-daemon`):** Removed wildcard `Access-Control-Allow-Origin: *`, restricted CORS to exact `http://127.0.0.1` / `http://localhost` origins, enforced loopback `Host` validation + `Cache-Control: no-store` on `GET /`, and prevented `PATCH /api/config` from rotating `auth_token` or `port`.
- **Hardened self-updater (`updater.rs`):** Strictly validated release tags (`^v?\d+\.\d+\.\d+$`) and GitHub download URLs (`https://github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`), and passed paths to PowerShell via environment variables instead of string interpolation.
- **Hardened extension copy (`main.rs`):** Skipped symlinks, validated extension folder slug names, and staged copies in a temp sibling before replacing existing extension folders.
- **Exact URL parsing for `is_daemon_url()`:** Replaced prefix matching with parsed scheme, loopback host, and exact port checks.
- **Escaped New Tab custom wallpaper URLs** inside CSS `url("...")` (`\`, `"`, `(`, `)`, whitespace).

## [0.6.3] - 2026-12-24
### Fixed
- **Tab-Switch Lag Fixed:**
  - Stopped immediately sleeping background tabs on every tab switch (which caused WebView2 memory compress/decompress stutter). Auto-sleep now triggers after **10 minutes of idle time** (or immediately via the **Sleep** button).
  - Eliminated redundant `set_bounds()` calls on hidden tabs during normal tab switches (now only called on resize, toolbar height change, or Split View toggle).
  - Throttled adblock `SyncToolbar` refreshes to max **4/sec (250 ms)** so heavy ad-filled pages never flood the UI thread with COM + JSON serialization.
  - Skipped COM `IsDocumentPlayingAudio()` calls on sleeping tabs and trimmed `render_internal_page()` payloads so each internal page only receives the data it actually needs (stopped dumping 2,000 history entries into `newtab`, `settings`, `downloads`, etc.).
  - Omitted unchanged bookmarks array on routine `SyncToolbar` updates so the bookmarks bar doesn't thrash the DOM on every tab click.
- **Tab Menu Z-Order Fix:** Shipped `raise_overlay(&overlay)` so right-click Tab Menu, Group Menu, and Quick Switcher always stay above tab WebViews, and auto-hide the overlay on tab switch / resize.
- **Light Theme Contrast Fix:** Fixed hardcoded dark-mode button/hover colors in `toolbar.html`.
- **Persistent Tab Groups:** Saved tab group metadata (name, color, collapsed state) and tab group assignments across restarts in `browser_data.json`.
- **Dynamic Version Display:** Synced Settings & About version labels directly from `Cargo.toml` (`env!("CARGO_PKG_VERSION")`).

## [0.6.2] - 2026-12-23
### Added
- **In-App Self-Updater:** `fluxdl://about` → *Check for updates* now shows an **Update now** button when a newer GitHub Release exists. It downloads the Windows release zip, verifies its SHA-256 against the release checksum, swaps the installed binaries in a detached helper process, and relaunches Kestrel automatically — no PowerShell prompts.

### Fixed
- **Ember Private Tabs (`Ctrl+Shift+N`):** WebView2's InPrivate controller API failed with `0x8007139F` on some WebView2 runtimes. Private tabs now use a dedicated per-process ephemeral profile with isolated storage, cookies wiped on close, and no history/session logging.

## [0.6.1] - 2026-12-23
### Fixed
- **Windows Smart App Control / unknown publisher:** Both Windows executables now embed VERSIONINFO (company, product, description, version) and support SHA-256 Authenticode signing with RFC3161 timestamping via `scripts/sign-windows.ps1` and the release workflow. Installer clears `Zone.Identifier` and reports Smart App Control status with actionable steps.
- **Incognito / Ember private tabs:** Disabled WebView2 extension loading on InPrivate controllers (which caused tab creation to fail silently) and surfaced creation errors in a toast.

### Changed
- About update checker now reports the real running version and defaults to the official repository, so updates surface correctly.

## [0.6.0] - 2026-12-23
### Added
- **Chrome / Edge Extensions (`fluxdl://extensions`):** Real Chromium MV3/MV2 extension support powered by WebView2 (`with_browser_extensions_enabled`, `ICoreWebView2Profile7::{AddBrowserExtension, GetBrowserExtensions}`, `ICoreWebView2BrowserExtension::{Enable, Remove}`), toolbar puzzle-piece button, Load Unpacked folder installer (validates `manifest.json` & copies into `<data_dir>/extensions/` for auto-load on startup), live Enable/Disable/Remove controls, Open Extensions Folder, and Chrome Web Store / Edge Add-ons browser links.

## [0.5.0] - 2026-12-23
### Added
- **Customizable New Tab Background Wallpapers:** Floating `Customize` drawer on `fluxdl://newtab` with 6 offline presets (`Kestrel`, `Aurora`, `Sunset`, `Cosmos`, `Forest`, `Minimal`), local image upload (PNG/JPG/WebP/GIF up to 12 MB), custom `https://` URL, Dim (`0–85%`) & Blur (`0–16px`) sliders, and Show Stats / Show Shortcuts toggles.
- **Set as Default Browser Button:** One-click button on both New Tab and Settings → General that registers Kestrel under `HKCU` (no admin required) for `http`, `https`, `.htm`, and `.html`, supports CLI startup URLs when clicked from other apps, and opens Windows Default Apps directly to Kestrel.
- **Release Pipeline Fix:** Cross-platform workflow publishes Windows + Linux (and macOS when available) cleanly even if the GitHub macOS runner queue cancels.

## [0.4.0] - 2026-12-23
### Added
- **Chrome-style Tab Groups:** Right-click any tab → *Add tab to group* (create named groups with 8 colors, collapse/expand colored group pills, rename, recolor, ungroup, close group).
- **Full Tab Context Menu Overlay:** Unclipped floating menu with *Add to group*, *Pin/Unpin*, *Mute/Unmute*, *Duplicate*, *Split View*, *Sleep/Wake*, *Close others*, and *Close tab*.
- **Bookmark Folders:** Create, rename, delete, move bookmarks across folders in `fluxdl://bookmarks`, folder chips on the bookmarks bar, and folder-preserving Netscape HTML import/export.
- **Split View (`Alt+S`):** View two tabs side-by-side in the same window.
- **Quick Switcher (`Ctrl+Shift+A`):** Search open tabs, bookmarks (with folders), and history from one popup.
- **Per-Site Zoom (`Ctrl++` / `Ctrl+-` / `Ctrl+0`):** Persisted per domain via WebView2 `SetZoomFactor`.
- **Tab Audio Indicator & Mute (`Alt+M`):** Real WebView2 audio state indicator and mute toggle.
- **Always-on-Top Window Pin** & **One-Click Burn All Panic Button**.
- **Search Keyword Bangs** (`!gh`, `!yt`, `!w`, `!rs`, `!docs`, `!ddg`, `!g`, `!b`, `!sp`, `!r`, `!so`) and custom search URL templates.
- **Privacy & Leak Self-Test (`fluxdl://check`)** with live WebRTC candidate probe, plus **About & Licenses (`fluxdl://about`)**.
- **Forgetful Browsing:** Clear cookies on exit (`DeleteAllCookies`), crash recovery notice (`clean_exit`), proxy bypass list, DoH selector mirrored in `fluxdl://network`.
- **Power-User Downloads:** Video Quality Picker (`best`, `1080p`, `720p`, `480p`, `audio_mp3`) wired end-to-end into `yt-dlp`, max speed cap preference, clipboard check toggle.
- **Portable Mode:** Drop an empty `portable.flag` beside `fluxdl-browser.exe` to store data in `./data/`.
- **GitHub Readiness:** `LICENSE-MIT`, `CONTRIBUTING.md`, `SECURITY.md`, GitHub Actions CI & Windows Release workflows, Windows default-apps shortcut, and optional GitHub Releases update checker.

## [0.3.0] - 2026-12-23
- Tab Sleeping (`MemoryUsageLevel::Low`/`Normal`), Ember self-destructing private tabs, Encrypted DNS (DoH) presets, 6 live themes, Pinned Tabs (`Alt+P`), and Netscape HTML bookmark import/export.

## [0.2.0] - 2026-12-23
- Merged Aegis anonymity core (`aegis-network` + `aegis-proxy` + RFC 1928 `Socks5Connector`), `fluxdl://network`, full 7-category `fluxdl://settings`, and live `fluxdl://downloads` queue.

## [0.1.0] - 2026-12-22
- Initial Kestrel browser release (`tao` + `wry` / WebView2), `adblock-rust` (144k+ cached rules), multi-tab browsing, Reader Mode, Find in Page, Google OAuth + PKCE login, and FluxDL turbo HTTP/video/BitTorrent engine.
