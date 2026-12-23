# Changelog

All notable changes to **Kestrel × Aegis** are documented here.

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
