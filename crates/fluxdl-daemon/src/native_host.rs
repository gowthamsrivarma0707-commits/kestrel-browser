use anyhow::{Context, Result};
use fluxdl_core::AppConfig;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NativeRequest {
    Ping,
    Add {
        url: String,
        #[serde(default)]
        mode: Option<String>,
    },
}

#[derive(Debug, Serialize)]
pub struct NativeResponse {
    pub ok: bool,
    pub port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn read_frame<R: Read>(reader: &mut R) -> Result<Option<Vec<u8>>> {
    let mut len_buf = [0u8; 4];
    match reader.read_exact(&mut len_buf) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > 1024 * 1024 {
        anyhow::bail!("native messaging payload too large: {len}");
    }
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload)?;
    Ok(Some(payload))
}

pub fn write_frame<W: Write>(writer: &mut W, payload: &[u8]) -> Result<()> {
    let len = (payload.len() as u32).to_le_bytes();
    writer.write_all(&len)?;
    writer.write_all(payload)?;
    writer.flush()?;
    Ok(())
}

pub async fn run_native_host() -> Result<()> {
    let cfg = AppConfig::load_or_create()?;
    let mut stdin = std::io::stdin().lock();
    let mut stdout = std::io::stdout().lock();

    while let Some(raw) = read_frame(&mut stdin)? {
        let req: NativeRequest = match serde_json::from_slice(&raw) {
            Ok(r) => r,
            Err(e) => {
                let resp = NativeResponse {
                    ok: false,
                    port: cfg.port,
                    token: None,
                    task: None,
                    error: Some(format!("invalid request: {e}")),
                };
                write_frame(&mut stdout, &serde_json::to_vec(&resp)?)?;
                continue;
            }
        };

        if let Err(e) = ensure_daemon_running(&cfg).await {
            let resp = NativeResponse {
                ok: false,
                port: cfg.port,
                token: None,
                task: None,
                error: Some(e.to_string()),
            };
            write_frame(&mut stdout, &serde_json::to_vec(&resp)?)?;
            continue;
        }

        let resp = match req {
            NativeRequest::Ping => NativeResponse {
                ok: true,
                port: cfg.port,
                token: Some(cfg.auth_token.clone()),
                task: None,
                error: None,
            },
            NativeRequest::Add { url, mode } => {
                let client = reqwest::Client::new();
                let body = serde_json::json!({
                    "url": url,
                    "mode": mode.unwrap_or_else(|| "auto".to_string()),
                });
                let res = client
                    .post(format!("http://127.0.0.1:{}/api/tasks", cfg.port))
                    .bearer_auth(&cfg.auth_token)
                    .json(&body)
                    .send()
                    .await;
                match res {
                    Ok(r) if r.status().is_success() => NativeResponse {
                        ok: true,
                        port: cfg.port,
                        token: Some(cfg.auth_token.clone()),
                        task: r.json().await.ok(),
                        error: None,
                    },
                    Ok(r) => NativeResponse {
                        ok: false,
                        port: cfg.port,
                        token: Some(cfg.auth_token.clone()),
                        task: None,
                        error: Some(format!("daemon returned HTTP {}", r.status())),
                    },
                    Err(e) => NativeResponse {
                        ok: false,
                        port: cfg.port,
                        token: None,
                        task: None,
                        error: Some(e.to_string()),
                    },
                }
            }
        };

        write_frame(&mut stdout, &serde_json::to_vec(&resp)?)?;
    }

    Ok(())
}

async fn ensure_daemon_running(cfg: &AppConfig) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(600))
        .build()?;
    let health_url = format!("http://127.0.0.1:{}/api/health", cfg.port);
    if client.get(&health_url).send().await.is_ok() {
        return Ok(());
    }

    let exe = std::env::current_exe().context("cannot locate fluxdl binary")?;
    Command::new(exe)
        .args(["start", "--port", &cfg.port.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to auto-launch fluxdl daemon")?;

    for _ in 0..20 {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        if client.get(&health_url).send().await.is_ok() {
            return Ok(());
        }
    }
    anyhow::bail!("fluxdl daemon did not become ready on port {}", cfg.port)
}

pub fn install_chrome_host(extension_id: &str) -> Result<std::path::PathBuf> {
    let exe = std::env::current_exe().context("cannot locate fluxdl binary")?;
    #[cfg(windows)]
    let wrapper_path = exe.with_file_name("fluxdl-native-host.cmd");
    #[cfg(not(windows))]
    let wrapper_path = exe.with_file_name("fluxdl-native-host.sh");

    #[cfg(windows)]
    {
        let script = format!("@echo off\r\n\"{}\" native-host\r\n", exe.display());
        std::fs::write(&wrapper_path, script)?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = format!("#!/usr/bin/env sh\nexec \"{}\" native-host\n", exe.display());
        std::fs::write(&wrapper_path, script)?;
        std::fs::set_permissions(&wrapper_path, std::fs::Permissions::from_mode(0o755))?;
    }

    let host_dir = chrome_native_host_dir()?;
    std::fs::create_dir_all(&host_dir)?;
    let manifest_path = host_dir.join("com.fluxdl.host.json");

    let manifest = serde_json::json!({
        "name": "com.fluxdl.host",
        "description": "FluxDL Native Messaging Host",
        "path": wrapper_path,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{extension_id}/")]
    });
    std::fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest)?)?;

    #[cfg(windows)]
    {
        let manifest_str = manifest_path.to_string_lossy().to_string();
        for key in [
            r"HKCU\Software\Google\Chrome\NativeMessagingHosts\com.fluxdl.host",
            r"HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.fluxdl.host",
        ] {
            let _ = Command::new("reg")
                .args(["add", key, "/ve", "/t", "REG_SZ", "/d", &manifest_str, "/f"])
                .output();
        }
    }

    Ok(manifest_path)
}

fn chrome_native_host_dir() -> Result<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").context("HOME not set")?;
        return Ok(std::path::PathBuf::from(home)
            .join("Library/Application Support/Google/Chrome/NativeMessagingHosts"));
    }
    #[cfg(target_os = "linux")]
    {
        let home = std::env::var("HOME").context("HOME not set")?;
        return Ok(std::path::PathBuf::from(home)
            .join(".config/google-chrome/NativeMessagingHosts"));
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var("LOCALAPPDATA").context("LOCALAPPDATA not set")?;
        return Ok(std::path::PathBuf::from(appdata).join("FluxDL/NativeMessagingHosts"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trips_length_prefixed_frame() {
        let msg = br#"{"type":"ping"}"#;
        let mut buf = Vec::new();
        write_frame(&mut buf, msg).unwrap();
        let mut cur = Cursor::new(buf);
        let decoded = read_frame(&mut cur).unwrap().unwrap();
        assert_eq!(decoded, msg);
        assert!(read_frame(&mut cur).unwrap().is_none());
    }
}
