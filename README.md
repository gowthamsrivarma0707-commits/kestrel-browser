# Kestrel × Aegis Browser & FluxDL (v0.4.0)

A lightweight (~5 MB) Rust privacy browser for Windows combining **Brave-grade `adblock-rust` (144k+ rules)**, **Chrome-style Tab Groups & Bookmark Folders**, **Split View**, **Ember self-destructing tabs**, **fail-closed Tor / WireGuard routing**, and the **FluxDL** turbo multi-connection + video/BitTorrent download engine.

## Standout Features

### Productivity & Tab Management
- **Chrome-Style Tab Groups** — Right-click any tab → **Add tab to group** (8 colors, named groups, collapse/expand colored pills, rename, recolor, ungroup, close group).
- **Bookmark Folders** — Create, rename, delete, and move bookmarks across folders in `fluxdl://bookmarks`, folder chips on the bookmarks bar, and **folder-preserving Netscape HTML import/export**.
- **Full Tab Context Menu** — Unclipped floating menu with *Add to group*, *Pin/Unpin*, *Mute/Unmute*, *Duplicate*, *Split View*, *Sleep/Wake*, *Close others*, and *Close*.
- **Split View (`Alt+S`)** — View two tabs side-by-side in one window.
- **Quick Switcher (`Ctrl+Shift+A`)** — Search open tabs (with group tags), bookmarks (with folders), and history from one popup.
- **Tab Sleeping** — Toolbar **`Sleep`** button & auto-sleep via WebView2 `MemoryUsageLevel::Low`/`Normal`.
- **Per-Site Zoom (`Ctrl++` / `Ctrl+-` / `Ctrl+0`)**, **Tab Audio Indicator & Mute (`Alt+M`)**, **Always-on-Top Window Pin**, and **6 Live Themes** (`Obsidian`, `Midnight`, `Emerald`, `Crimson`, `Violet`, `Light`).
- **Search Keyword Bangs** — `!gh`, `!yt`, `!w`, `!rs`, `!docs`, `!ddg`, `!g`, `!b`, `!sp`, `!r`, `!so`, plus custom search templates.
- **Portable Mode** — Place an empty `portable.flag` file beside `fluxdl-browser.exe` to store profile data in `./data/`.

### Privacy, Security & Anonymity
- **`fluxdl-shields`** — Brave's `adblock-rust` engine with auto-cached **EasyList**, **EasyPrivacy**, and **Peter Lowe's List** (144k+ rules), HTTPS-first upgrade, URL tracker debouncing & query stripping, and Canvas/Audio/WebGL farbling.
- **`aegis-network` & `aegis-proxy`** — Live Tokio loopback HTTP/1.x + HTTPS `CONNECT` proxy + RFC 1928 `Socks5Connector` (`ATYP=0x03` remote DNS), `Direct` / `Tor` / `WireGuard` / `Tor+VPN`, **fail-closed HTTP `403` kill-switch**, `.onion` leak guard, proxy bypass list, and **Encrypted DNS (DoH)** presets.
- **Ember Private Tabs (`Ctrl+Shift+N`)** — Isolated storage, zero history logging, configurable self-destruct timer (`5m`/`15m`/`30m`/`60m`).
- **Forgetful Browsing & Burn All** — Optional clear history/cookies on exit (`DeleteAllCookies`), crash recovery notice, and one-click panic wipe button.
- **Privacy & Leak Self-Test (`fluxdl://check`)** — Live audit of Shields, routing mode, kill-switch, DoH, `Sec-GPC: 1`, proxy status, and WebRTC candidate probe.

### FluxDL Turbo Downloads (`fluxdl://downloads` / `Ctrl+J`)
- Segmented HTTP/HTTPS (default 16, up to 32 connections, 1 MiB buffering, `TCP_NODELAY`), FTP, and optional `librqbit` BitTorrent (`--features torrent`).
- Accelerated `yt-dlp` video backend (`-N 8`, `--http-chunk-size 10M`, auto `aria2c`, `ffmpeg` MP4 merge) with **Video Quality Picker** (`best`, `1080p`, `720p`, `480p`, `audio_mp3`).
- Local `axum` REST/WS API on `127.0.0.1:7878` (bearer token stays strictly in Rust) + Chrome/Edge MV3 bridge extension in `extension/`.

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+T` / `Ctrl+Shift+N` | New tab / New Ember private tab |
| `Ctrl+Shift+T` | Reopen last closed tab |
| `Ctrl+W` | Close active tab (skipped on pinned tabs) |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+A` | Quick Switcher (tabs, bookmarks & history) |
| `Alt+P` / `Alt+M` / `Alt+S` | Pin / Mute / Split View |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Per-site zoom in / out / reset |
| `Ctrl+L` / `Ctrl+F` / `Ctrl+R` | Address bar / Find in page / Reload |
| `Ctrl+D` / `Ctrl+B` / `Ctrl+H` / `Ctrl+J` | Bookmark / Bookmarks / History / Downloads |

## Build & Run

```powershell
# Run workspace tests
cargo test --workspace

# Build optimized release binaries
cargo build --release -p fluxdl-browser --features gui
cargo build --release -p fluxdl-daemon --features torrent

# Refresh adblock filter cache
.\target\release\fluxdl-browser.exe --update-filters
```

## Optional Video Tools (Windows)

```powershell
winget install --id yt-dlp.yt-dlp
winget install --id aria2.aria2
```

## Publishing to GitHub

This repository includes `LICENSE-MIT`, `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, and GitHub Actions workflows in `.github/workflows/`:
- `ci.yml` — runs `cargo test --workspace` and checks GUI builds on every push/PR.
- `release.yml` — tags matching `v*` automatically build, zip (`Kestrel-vX.Y.Z-windows-x64.zip`), generate SHA-256 checksums, and publish a GitHub Release.

```powershell
git remote add origin https://github.com/<your-username>/<repo-name>.git
git push -u origin main
git tag v0.4.0
git push origin v0.4.0
```

## License

Dual-licensed under **MIT OR Apache-2.0** (see [LICENSE-MIT](LICENSE-MIT)).
