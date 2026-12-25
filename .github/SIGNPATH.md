# Windows Code Signing via SignPath Foundation (Free for Open Source)

Windows **Smart App Control** warns or blocks unsigned executables downloaded from the internet. Kestrel's release binaries are currently **unsigned** until a Microsoft-trusted code-signing certificate is attached.

[SignPath Foundation](https://signpath.org/) provides **free Authenticode code signing** for eligible open-source projects.

## Setup Checklist

1. **Apply at [signpath.org](https://signpath.org/)** using the public repo URL:
   `https://github.com/gowthamsrivarma0707-commits/kestrel-browser`
2. **Prepare project metadata** SignPath asks for:
   - Binary targets: `fluxdl-browser.exe`, `fluxdl.exe`
   - Build system: GitHub Actions (`.github/workflows/release.yml`)
   - License: `MIT OR Apache-2.0`
   - Security contact: `SECURITY.md`
3. **Wire secrets into GitHub Actions** (`Settings → Secrets and variables → Actions`):
   - `WINDOWS_PFX_BASE64` — Base64-encoded PFX (if using an OV/EV certificate directly with `scripts/sign-windows.ps1`)
   - `WINDOWS_PFX_PASSWORD` — Certificate password
   - *(Or use the official `signpath/github-action-submit-signing-request` step directly in `release.yml` once SignPath approves the project.)*
4. **Verify local or CI signatures** with [`scripts/sign-windows.ps1`](../scripts/sign-windows.ps1):
   ```powershell
   .\scripts\sign-windows.ps1 -PfxPath .\cert.pfx -PfxPassword "secret"
   ```
   (Use `-SelfSigned` only for local dev testing; it does **not** satisfy Smart App Control.)

> **Honesty note:** Until a trusted CA certificate is configured and builds establish reputation, new Windows 11 installs with Smart App Control in *Evaluation* or *On* mode may display an "Unknown publisher" warning on first run.
