# Kestrel × Aegis Browser & FluxDL (v0.3.0)

A fast, lightweight Rust privacy browser (**Kestrel**) combining **Brave-style Shields**, **Aegis anonymity/VPN routing** (Direct / Tor / BYO WireGuard / Tor+VPN with fail-closed kill-switch & `.onion` leak guard), and the **FluxDL** multi-protocol turbo download engine.

## Workspace Crates

- **`crates/aegis-network`** — Dual anonymity & routing state machine
  - Modes: `Direct`, `Tor`, `WireGuard`, `TorOverWireGuard`
  - **Fail-closed kill-switch** (blocks non-local traffic with HTTP `403` when Tor/VPN is disconnected)
  - **`.onion` leak guard** (blocks `.onion` outside Tor modes so DNS never leaks)
  - **First-party Tor circuit isolation** & **Tor Standard / Safer / Safest** presets
  - **BYO WireGuard `.conf` validator** (never stores or logs `PrivateKey` / `PresharedKey`)
  - **Encrypted DNS (DoH)** provider presets (`System`, `Cloudflare`, `Quad9`, `AdGuard`, `Google`, `OpenDNS`, `CleanBrowsing`, `Custom`)
  - Reserved Cargo feature flags: `tor-arti` (`arti-client`) & `vpn-wireguard` (`boringtun`)
- **`crates/aegis-proxy`** — Live Tokio loopback HTTP/1.x + HTTPS `CONNECT` proxy server
  - Bounded concurrency, header/connect timeouts, graceful shutdown, lock-free `ProxyStats`
  - Real **RFC 1928 `Socks5Connector`** with remote DNS (`ATYP=0x03`) so `.onion` & hostname lookups never leak locally
  - Injects `Sec-GPC: 1` & `DNT: 1`, scrubs hop-by-hop headers, blocks ads/trackers via `adblock-rust`, upgrades HTTP → HTTPS (`308`) with tracking-param stripping
- **`crates/fluxdl-browser`** — Multi-tab desktop browser (`tao` + `wry` / WebView2 on Windows)
  - Multi-tab management with session restore & reopen closed tab (`Ctrl+Shift+T`)
  - **Tab Sleeping** (`Sleep` button + `MemoryUsageLevel::Low`/`Normal` + auto-sleep setting) to free RAM on background tabs
  - **Ember Private Tabs** (`Ctrl+Shift+N`) with isolated storage, zero history logging, and configurable self-destruct timer (`5m`/`15m`/`30m`/`60m`)
  - **Pinned Tabs** (`Alt+P` or right-click tab), protected from `Ctrl+W` and restored across restarts
  - **6 Live Themes** (`Obsidian`, `Midnight`, `Emerald`, `Crimson`, `Violet`, `Light`) + **Encrypted DNS (DoH)** in `fluxdl://settings`
  - **Netscape HTML Bookmark Export/Import** in `fluxdl://bookmarks` (Chrome/Brave/Edge/Firefox compatible)
  - Brave-style Shields badge, **`DIRECT` / `TOR` / `VPN` / `TOR+VPN`** routing pill, **`fluxdl://network`** control center, **`fluxdl://downloads`** live queue, live Bookmarks Bar, Reader Mode (`📖`), Find in Page (`Ctrl+F`), and address-bar autocomplete
  - Every tab routes through the live `aegis-proxy` loopback server (`with_proxy_config`) + WebView2 network-level ad/tracker blocking (`ICoreWebView2::add_WebResourceRequested`)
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
| `Ctrl+W` | Close active tab (skipped on pinned tabs) |
| `Alt+P` | Pin / unpin active tab |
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
