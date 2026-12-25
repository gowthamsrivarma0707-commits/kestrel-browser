# Kestrel × Aegis Browser & FluxDL (v0.8.3)

A lightweight (~5 MB) Rust privacy browser for Windows combining **Brave-grade `adblock-rust` (144k+ rules)**, **Chrome-style Tab Groups & Bookmark Folders**, **Split View**, **Ember self-destructing tabs**, **fail-closed Tor / WireGuard routing**, and the **FluxDL** turbo multi-connection + video/BitTorrent download engine.

- **RFC 1929 SOCKS5 Stream Isolation** — Sends per-site `isolation_key` credentials to Tor daemons (`IsolateSOCKSAuth`) so different websites never share the same circuit (falls back seamlessly to no-auth `0x00` proxies).
- **Windows Code Signing Guide** — See [`.github/SIGNPATH.md`](.github/SIGNPATH.md) and [`scripts/sign-windows.ps1`](scripts/sign-windows.ps1) for Authenticode signing setup (releases are currently unsigned until a trusted CA / SignPath Foundation cert is attached).

## Architecture

```mermaid
flowchart LR
    UI["Toolbar & Overlay (tao / wry)"] --> Core["fluxdl-browser"]
    Core --> Shields["fluxdl-shields (adblock-rust)"]
    Core --> Proxy["aegis-proxy (Tokio HTTP/CONNECT)"]
    Proxy --> Net["aegis-network (Kill-Switch & Policy)"]
    Proxy -->|RFC 1928/1929 SOCKS5| Tor["Tor / WireGuard Proxy"]
    Core --> Daemon["fluxdl-daemon (HTTP / yt-dlp / Torrent)"]
```

## Standout Features

### Productivity & Tab Management
- **Chrome-Style Tab Groups** — Right-click any tab → **Add tab to group** (8 colors, named groups, collapse/expand colored pills, rename, recolor, ungroup, close group).
- **Bookmark Folders** — Create, rename, delete, and move bookmarks across folders in `fluxdl://bookmarks`, folder chips on the bookmarks bar, and **folder-preserving Netscape HTML import/export**.
- **Full Tab Context Menu** — Unclipped floating menu with *Add to group*, *Pin/Unpin*, *Mute/Unmute*, *Duplicate*, *Split View*, *Sleep/Wake*, *Close others*, and *Close*.
- **Split View (`Alt+S`)** — View two tabs side-by-side in one window.
- **Quick Switcher (`Ctrl+Shift+A`)** — Search open tabs (with group tags), bookmarks (with folders), and history from one popup.
- **Tab Sleeping** — Toolbar **`Sleep`** button & auto-sleep via WebView2 `MemoryUsageLevel::Low`/`Normal`.
- **Per-Site Zoom (`Ctrl++` / `Ctrl+-` / `Ctrl+0`)**, **Tab Audio Indicator & Mute (`Alt+M`)**, **Always-on-Top Window Pin**, and **12 Live Themes** (`Obsidian`, `Midnight`, `Emerald`, `Crimson`, `Violet`, `Nord`, `Sunset`, `Ocean`, `Rose`, `Forest`, `Solarized`, `Light`).
- **Search Keyword Bangs** — `!gh`, `!yt`, `!w`, `!rs`, `!docs`, `!ddg`, `!g`, `!b`, `!sp`, `!r`, `!so`, plus custom search templates.
- **Chrome / Edge Extensions (`fluxdl://extensions`)** — Native WebView2 MV3/MV2 extension support: load unpacked extension folders (`manifest.json`), auto-load from `<data_dir>/extensions/`, live Enable / Disable / Remove, and direct Chrome Web Store / Edge Add-ons links.
- **Customizable New Tab Wallpapers** — Floating `Customize` drawer with 6 offline gradient presets, local image upload (PNG/JPG/WebP/GIF up to 12 MB), custom `https://` URL, Dim/Blur sliders, and Show Stats/Shortcuts toggles.
- **Set as Default Browser Button** — Registers Kestrel under `HKCU` on Windows (no admin required) for `http`, `https`, `.htm`, and `.html`, supports CLI startup URLs, and jumps straight to Windows Default Apps.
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

## One-Line Install (Transparent & SHA-256 Verified)

Every install script is open-source in [`scripts/`](scripts/) so you can read and audit every line before running it.

### Windows — PowerShell
```powershell
irm https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.ps1 | iex
```
Portable mode (stores data in `./data` beside `fluxdl-browser.exe`):
```powershell
$s = irm https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.ps1; & ([scriptblock]::Create($s)) -Portable
```
Build locally from source with Cargo:
```powershell
$s = irm https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.ps1; & ([scriptblock]::Create($s)) -FromSource
```

### Windows — CMD (Command Prompt)
```cmd
powershell -NoProfile -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.ps1 | iex"
```
Or download and inspect [`scripts/install.cmd`](scripts/install.cmd) first:
```cmd
curl -fsSL https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.cmd -o install.cmd && type install.cmd && install.cmd
```

### Linux & macOS — Bash / Terminal
```bash
curl -fsSL https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.sh | bash
```
Build locally from source:
```bash
curl -fsSL https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.sh | KESTREL_FROM_SOURCE=1 bash
```
> **Linux note:** Prebuilt releases & source builds use GTK3 + WebKitGTK 4.1 (`sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev pkg-config` on Ubuntu/Debian).

---

## Build & Run Manually

```powershell
# Run workspace tests
cargo test --workspace

# Build optimized release binaries
cargo build --release -p fluxdl-browser --features gui
cargo build --release -p fluxdl-daemon --features torrent

# Refresh adblock filter cache
.\target\release\fluxdl-browser.exe --update-filters
```

## Updating Inside Kestrel

Open `fluxdl://about` → **Check for updates**. When a newer GitHub Release is available, click **Update now**: Kestrel downloads the Windows package, verifies its SHA-256 checksum against the release `.sha256` asset, replaces the installed binaries, and restarts automatically — no terminal or installer prompts needed.

## Windows Smart App Control & Code Signing

Windows 11 **Smart App Control** in **Enforced** mode hard-blocks unsigned executables ("We could not verify its publisher to confirm it was safe to run") with no *Run anyway* button. Locally built `fluxdl-browser.exe` / `fluxdl.exe` are unsigned, so this is expected — not a malware verdict.

- **Run a local build today:** Settings → *Privacy & security* → *App & browser control* → *Smart App Control settings* → **Off**, then relaunch. Note: disabling SAC is normally one-way unless it was in Evaluation mode.
- **Sign release binaries:** Both Windows executables embed VERSIONINFO (company/product/version) and support Authenticode SHA-256 signing with RFC3161 timestamping:
  ```powershell
  .\scripts\sign-windows.ps1 -PfxPath .\cert.pfx -PfxPassword "..."
  ```
  For CI, set repository secrets `WINDOWS_PFX_BASE64` (base64 of the PFX) and `WINDOWS_PFX_PASSWORD`; `.github/workflows/release.yml` signs automatically when present.
- **Local dev self-signing:** `.\scripts\sign-windows.ps1 -SelfSigned` creates a temporary self-signed certificate for testing — **this does not satisfy Smart App Control**, which requires a Microsoft-trusted OV/EV code-signing certificate and established publisher reputation.

## Optional Video Tools (Windows)

```powershell
winget install --id yt-dlp.yt-dlp
winget install --id aria2.aria2
```

## Repository Transparency & GitHub Actions

All source code, UI files, install scripts, build rules, and release workflows live openly in this repository:
- [`scripts/install.ps1`](scripts/install.ps1) — Windows PowerShell installer (SHA-256 verified)
- [`scripts/install.cmd`](scripts/install.cmd) — Windows CMD wrapper
- [`scripts/install.sh`](scripts/install.sh) — Linux & macOS Bash installer (SHA-256 verified)
- [`.github/workflows/ci.yml`](.github/workflows/ci.yml) — Automated tests & GUI check on push/PR
- [`.github/workflows/release.yml`](.github/workflows/release.yml) — Cross-platform release builds (**Windows x64**, **Linux x64**, **macOS arm64**) with `.sha256` checksums on every `v*` tag
- [`SECURITY.md`](SECURITY.md) · [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`CHANGELOG.md`](CHANGELOG.md) · [`LICENSE-MIT`](LICENSE-MIT)

Push a release tag to trigger automated builds:

```powershell
git remote add origin https://github.com/gowthamsrivarma0707-commits/kestrel-browser.git
git push -u origin main
git push origin v0.4.0
```

## License

Dual-licensed under **MIT OR Apache-2.0** (see [LICENSE-MIT](LICENSE-MIT)).
