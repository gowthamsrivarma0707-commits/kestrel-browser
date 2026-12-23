//! In-app self-updater for Windows releases published on GitHub.
//!
//! Flow: `check()` queries the latest GitHub Release and compares versions;
//! `download_and_stage()` downloads the Windows zip and verifies its SHA-256
//! against the release's `.sha256` asset; `apply_update_cli()` runs in a
//! detached `--apply-update` child process after the browser exits, replaces
//! the installed binaries, clears Mark-of-the-Web, and relaunches Kestrel.

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub tag: String,
    pub zip_url: String,
    pub sha256: String,
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?)
}

fn http_client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(format!("Kestrel-Updater/{CURRENT_VERSION}"))
        .timeout(Duration::from_secs(30))
        .build()?)
}

fn version_tuple(v: &str) -> (u64, u64, u64) {
    let mut parts = v.trim_start_matches('v').split('.');
    let n = |p: Option<&str>| p.and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    (n(parts.next()), n(parts.next()), n(parts.next()))
}

fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// Returns `Some(UpdateInfo)` only when a newer Windows release exists.
pub fn check(repo: &str) -> Result<Option<UpdateInfo>> {
    if !cfg!(windows) {
        return Ok(None);
    }
    let repo = repo.trim();
    if !repo.contains('/') || repo.contains(char::is_whitespace) || repo.contains("..") {
        bail!("invalid GitHub owner/repo");
    }
    let rt = runtime()?;
    let client = http_client()?;
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let release: serde_json::Value = rt.block_on(async {
        client
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .json::<serde_json::Value>()
            .await
    })?;
    let tag = release
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if version_tuple(&tag) <= version_tuple(CURRENT_VERSION) {
        return Ok(None);
    }
    let assets = release
        .get("assets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let Some(zip) = assets.iter().find(|a| {
        a.get("name")
            .and_then(|n| n.as_str())
            .map(|n| n.ends_with("windows-x64.zip"))
            .unwrap_or(false)
    }) else {
        bail!("latest release has no Windows x64 package");
    };
    let zip_name = zip.get("name").and_then(|n| n.as_str()).unwrap_or("");
    let zip_url = zip
        .get("browser_download_url")
        .and_then(|n| n.as_str())
        .context("zip asset has no download URL")?
        .to_string();
    let sha_url = assets
        .iter()
        .find(|a| a.get("name").and_then(|n| n.as_str()) == Some(&format!("{zip_name}.sha256")))
        .and_then(|a| a.get("browser_download_url"))
        .and_then(|n| n.as_str())
        .context("latest release is missing the .sha256 checksum asset")?;
    let checksum_text = rt.block_on(async {
        client
            .get(sha_url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await
    })?;
    let sha256 = checksum_text
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("invalid SHA-256 checksum in release");
    }
    Ok(Some(UpdateInfo {
        tag,
        zip_url,
        sha256,
    }))
}

/// Downloads and verifies the release archive, then extracts it to a temp staging dir.
pub fn download_and_stage(info: &UpdateInfo) -> Result<PathBuf> {
    let base = std::env::temp_dir().join(format!(
        "kestrel-update-{}",
        info.tag.trim_start_matches('v')
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base)?;
    let zip_path = base.join("update.zip");
    let rt = runtime()?;
    let client = http_client()?;
    let bytes = rt.block_on(async {
        client
            .get(&info.zip_url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await
    })?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if digest != info.sha256 {
        bail!("update checksum mismatch (expected {}, got {digest})", info.sha256);
    }
    std::fs::write(&zip_path, &bytes)?;
    let stage = base.join("stage");
    std::fs::create_dir_all(&stage)?;

    let mut tar = Command::new("tar");
    hide_window(&mut tar);
    let ok = tar
        .args(["-xf"])
        .arg(&zip_path)
        .arg("-C")
        .arg(&stage)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        // Windows without bsdtar: fall back to PowerShell's Expand-Archive.
        let script = format!(
            "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            zip_path.display(),
            stage.display()
        );
        let mut ps = Command::new("powershell");
        hide_window(&mut ps);
        let ps_ok = ps
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ps_ok {
            bail!("could not extract update archive");
        }
    }
    if !stage.join("fluxdl-browser.exe").is_file() || !stage.join("fluxdl.exe").is_file() {
        bail!("update package is missing required executables");
    }
    let _ = std::fs::remove_file(&zip_path);
    Ok(stage)
}

fn copy_update_files(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // Never touch portable user data or the portable mode flag.
        if name == "data" || name == "portable.flag" || name.ends_with(".sha256") {
            continue;
        }
        let target = dst.join(entry.file_name());
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_update_files(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn clear_zone_identifier(dir: &Path) {
    let script = format!(
        "Get-ChildItem -LiteralPath '{}' -Recurse -File | ForEach-Object {{ try {{ Unblock-File -LiteralPath $_.FullName }} catch {{}} }}",
        dir.display()
    );
    let mut ps = Command::new("powershell");
    hide_window(&mut ps);
    let _ = ps
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .status();
}

/// Detached child entry point: `fluxdl-browser.exe --apply-update <stage> <install_dir>`.
pub fn apply_update_cli(args: &[String]) -> Result<()> {
    let stage = PathBuf::from(args.first().context("missing staging path")?);
    let install = PathBuf::from(args.get(1).context("missing install path")?);
    if !stage.is_dir() {
        bail!("staging directory not found");
    }
    // The parent browser exits right after spawning us; retry while its EXE is still locked.
    let mut applied = false;
    for _ in 0..40 {
        if copy_update_files(&stage, &install).is_ok() {
            applied = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if !applied {
        bail!("could not replace installed files (target still in use)");
    }
    clear_zone_identifier(&install);
    let mut relaunch = Command::new(install.join("fluxdl-browser.exe"));
    hide_window(&mut relaunch);
    relaunch.spawn().context("could not relaunch Kestrel")?;
    if let Some(base) = stage.parent() {
        let _ = std::fs::remove_dir_all(base);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison_prevents_downgrades() {
        assert!(version_tuple("v0.6.2") > version_tuple("0.6.1"));
        assert!(version_tuple("v0.7.0") > version_tuple("0.6.9"));
        assert!(version_tuple("0.6.1") == version_tuple("v0.6.1"));
        assert!(version_tuple("v0.6.0") < version_tuple("0.6.1"));
    }
}

