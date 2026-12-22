# Kestrel Browser & FluxDL

A fast, lightweight Rust privacy browser (**Kestrel**) paired with a multi-protocol download engine (**FluxDL**).

## Workspace Crates

- **`crates/fluxdl-browser`** — Multi-tab desktop browser (`tao` + `wry` / WebView2 on Windows)
  - Multi-tab management with session restore & reopen closed tab (`Ctrl+Shift+T`)
  - Private / Incognito tabs (`Ctrl+Shift+N`) with isolated storage & zero history logging
  - Brave-style Shields badge, live Bookmarks Bar, Reader Mode (`📖`), Find in Page (`Ctrl+F`), and address-bar autocomplete
  - WebView2 network-level ad/tracker blocking (`ICoreWebView2::add_WebResourceRequested`)
  - Persistent local profile, bookmarks, history, and settings (`browser_data.json`)
  - Account page (`fluxdl://login`) supporting Google OAuth 2.0 + PKCE (Desktop App Client ID) and local profiles
  - Auto-starts `fluxdl.exe` in the background and forwards `magnet:`, `.torrent`, FTP, HTTP downloads, and **`⚡` Fast Video** requests
- **`crates/fluxdl-shields`** — Privacy engine powered by Brave's `adblock-rust`
  - Auto-downloads & caches **EasyList**, **EasyPrivacy**, and **Peter Lowe's Ad/Tracker List** (144k+ rules, refreshed every 3 days)
  - HTTPS-first upgrade, URL tracker debouncing (`google.com/url`, `l.facebook.com`, etc.), expanded query stripping (`utm_*`, `fbclid`, `gclid`, `si`, etc.)
  - Deterministic per-origin Canvas/Audio/WebGL farbling + GPC + cosmetic filtering
- **`crates/fluxdl-core`** — Download engine (`reqwest`, `suppaftp`, `yt-dlp`, optional `librqbit` BitTorrent)
  - Segmented HTTP/HTTPS downloads (up to 32 connections, default 16, 1 MiB write buffering, `TCP_NODELAY`)
  - Accelerated `yt-dlp` video backend (`--concurrent-fragments 8`, `--http-chunk-size 10M`, optional `aria2c`, MP4 merge via `ffmpeg`)
  - Routes `.m3u8` / `.mpd` HLS/DASH streams through the video backend
- **`crates/fluxdl-daemon`** — Local daemon (`fluxdl` binary)
  - `axum` REST + WebSocket API (`127.0.0.1:7878`) with bearer-token auth and embedded Web UI
  - Chrome/Edge Native Messaging host (`fluxdl native-host`, `fluxdl install-chrome-host <extension-id>`)
- **`extension/`** — Chrome/Edge Manifest V3 bridge extension

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+T` | New tab |
| `Ctrl+Shift+N` | New private (incognito) tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+W` | Close active tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+L` | Focus address bar (with bookmark/history autocomplete) |
| `Ctrl+F` | Find in page |
| `Ctrl+R` / `F5` | Reload |
| `Ctrl+D` | Bookmark current page |
| `Ctrl+B` | Open Bookmarks |
| `Ctrl+H` | Open History |
| `Ctrl+J` | Open FluxDL Downloads |

## Build & Run

```powershell
# Run all tests
cargo test --workspace

# Build optimized release binaries
cargo build --release -p fluxdl-browser --features gui
cargo build --release -p fluxdl-daemon --features torrent

# Refresh adblock filter lists manually
.\target\release\fluxdl-browser.exe --update-filters
```

> On Windows, `build.rs` automatically embeds `assets/kestrel.ico` into `fluxdl-browser.exe` and copies `WebView2Loader.dll` beside the built binary.

## Optional Dependencies for Fast Video Downloads

```powershell
winget install --id yt-dlp.yt-dlp
winget install --id aria2.aria2
```
