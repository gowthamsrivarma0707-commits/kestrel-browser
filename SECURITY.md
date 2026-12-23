# Security Policy

## Reporting a Vulnerability

Please report security or privacy vulnerabilities privately through GitHub Security Advisories (once hosted) or by contacting the repository maintainers directly—**do not open a public issue** for active vulnerabilities, bypasses, or leak issues.

## Security Design & Honest Limitations

- **Rendering Engine:** Kestrel uses the OS webview (`wry` / Windows WebView2, backed by Evergreen Chromium updates). Always keep WebView2 / Windows up to date.
- **Privacy Layer:**
  - Ad/tracker blocking uses Brave's `adblock-rust` engine with EasyList, EasyPrivacy, and Peter Lowe's List at both WebView2 request interception and proxy levels.
  - Loopback proxy enforces `Sec-GPC: 1`, `DNT: 1`, `.onion` leak blocking outside Tor modes, and a fail-closed HTTP `403` kill-switch when Tor/WireGuard is disconnected.
  - Encrypted DNS (DoH) is passed to WebView2 via Chromium startup flags and takes full effect after restart.
- **Secrets Handling:**
  - WireGuard `.conf` validation extracts only public endpoint metadata; `PrivateKey` and `PresharedKey` are **never** stored or logged.
  - FluxDL daemon bearer tokens remain strictly inside Rust backend processes and are never exposed to web page JS.
  - Google OAuth uses Authorization Code + PKCE in the system browser (no client secret stored).
- **Anonymity Caveat:** No independent browser guarantees total anonymity against global observers. For high-risk threat models, use the official Tor Browser.
