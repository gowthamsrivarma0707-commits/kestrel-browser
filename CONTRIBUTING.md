# Contributing to Kestrel × Aegis

Thank you for your interest in contributing!

## Local Setup

1. Install **Rust** (`rustup`, Edition 2024 toolchain).
2. On Windows, ensure the **WebView2 Runtime** is installed (pre-installed on Windows 11).
3. Optional tools for accelerated video downloads:
   ```powershell
   winget install --id yt-dlp.yt-dlp
   winget install --id aria2.aria2
   ```

## Common Commands

```powershell
# Run workspace tests
cargo test --workspace

# Build optimized desktop browser (Windows)
cargo build --release -p fluxdl-browser --features gui

# Build download daemon with BitTorrent support
cargo build --release -p fluxdl-daemon --features torrent

# Refresh adblock filter cache
.\target\release\fluxdl-browser.exe --update-filters
```

## Workspace Layout

- `crates/aegis-network` — Routing modes, kill-switch, `.onion` guard, DoH presets, WireGuard `.conf` validator
- `crates/aegis-proxy` — Tokio loopback HTTP/CONNECT proxy + RFC 1928 SOCKS5 connector
- `crates/fluxdl-shields` — Brave `adblock-rust` engine, HTTPS upgrade, URL debouncing, farbling
- `crates/fluxdl-core` — Segmented HTTP, FTP, `yt-dlp` video backend, optional `librqbit` BitTorrent
- `crates/fluxdl-daemon` — Local `axum` REST/WS daemon (`fluxdl.exe`) + Native Messaging host
- `crates/fluxdl-browser` — Desktop browser UI (`tao` + `wry` / WebView2)

## Pull Request Guidelines

- Run `cargo test --workspace` before opening a PR.
- Add `#[serde(default)]` to new persisted config fields so existing user profiles keep loading cleanly.
- Never commit secrets, OAuth client secrets, bearer tokens, WireGuard private keys, or personal `browser_data.json` files.
- Keep commits focused and use Conventional Commits (`feat:`, `fix:`, `docs:`, `chore:`).
