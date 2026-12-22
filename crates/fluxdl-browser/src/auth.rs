#[cfg(feature = "gui")]
use crate::storage::UserProfile;
#[cfg(feature = "gui")]
use anyhow::{anyhow, Context};
use anyhow::Result;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
#[cfg(feature = "gui")]
use chrono::Utc;
#[cfg(feature = "gui")]
use serde::Deserialize;
use sha2::{Digest, Sha256};
#[cfg(feature = "gui")]
use std::io::{Read, Write};
#[cfg(feature = "gui")]
use std::net::TcpListener;
#[cfg(feature = "gui")]
use std::process::Command;
#[cfg(feature = "gui")]
use std::time::{Duration, Instant};
use url::Url;
use uuid::Uuid;

const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
#[cfg(feature = "gui")]
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
#[cfg(feature = "gui")]
const GOOGLE_USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";
#[cfg(feature = "gui")]
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(180);

#[cfg(feature = "gui")]
#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[cfg(feature = "gui")]
#[derive(Debug, Deserialize)]
struct GoogleUserInfo {
    email: Option<String>,
    name: Option<String>,
    picture: Option<String>,
}

pub fn generate_pkce() -> (String, String) {
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let digest = Sha256::digest(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(digest);
    (verifier, challenge)
}

pub fn build_auth_url(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
) -> Result<String> {
    let mut url = Url::parse(GOOGLE_AUTH_URL)?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id.trim())
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", "openid email profile")
        .append_pair("state", state)
        .append_pair("code_challenge", code_challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "select_account");
    Ok(url.into())
}

/// Runs RFC 8252 Desktop App Google OAuth 2.0 + PKCE using the system default browser
/// (Google blocks embedded WebViews via `disallowed_useragent`).
#[cfg(feature = "gui")]
pub fn sign_in_with_google(client_id: &str) -> Result<UserProfile> {
    let client_id = client_id.trim();
    if client_id.is_empty() {
        return Err(anyhow!(
            "Missing Google OAuth Client ID. Create a Desktop App OAuth client in Google Cloud Console and paste its Client ID first."
        ));
    }

    let listener =
        TcpListener::bind("127.0.0.1:0").context("failed to bind local OAuth callback port")?;
    listener
        .set_nonblocking(true)
        .context("failed to configure callback listener")?;
    let port = listener.local_addr()?.port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let state = Uuid::new_v4().simple().to_string();
    let (verifier, challenge) = generate_pkce();

    let auth_url = build_auth_url(client_id, &redirect_uri, &state, &challenge)?;
    open_system_browser(&auth_url)?;

    let code = wait_for_callback(&listener, &state, CALLBACK_TIMEOUT)?;

    let client_secret = std::env::var("FLUXDL_GOOGLE_CLIENT_SECRET").ok();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    let userinfo: GoogleUserInfo = rt.block_on(async {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()?;

        let mut form = vec![
            ("code", code.as_str()),
            ("client_id", client_id),
            ("redirect_uri", redirect_uri.as_str()),
            ("code_verifier", verifier.as_str()),
            ("grant_type", "authorization_code"),
        ];
        if let Some(ref secret) = client_secret {
            if !secret.trim().is_empty() {
                form.push(("client_secret", secret.trim()));
            }
        }

        let token_resp = http
            .post(GOOGLE_TOKEN_URL)
            .form(&form)
            .send()
            .await
            .context("failed contacting Google token endpoint")?;
        if !token_resp.status().is_success() {
            let status = token_resp.status();
            let body = token_resp.text().await.unwrap_or_default();
            return Err(anyhow!("Google token exchange failed ({status}): {body}"));
        }
        let tokens: TokenResponse = token_resp.json().await?;

        let ui_resp = http
            .get(GOOGLE_USERINFO_URL)
            .bearer_auth(&tokens.access_token)
            .send()
            .await
            .context("failed fetching Google user profile")?;
        if !ui_resp.status().is_success() {
            return Err(anyhow!(
                "Google userinfo failed ({})",
                ui_resp.status()
            ));
        }
        Ok(ui_resp.json::<GoogleUserInfo>().await?)
    })?;

    let email = userinfo.email.unwrap_or_default();
    let name = userinfo
        .name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| {
            if email.is_empty() {
                "Google User".to_string()
            } else {
                email.clone()
            }
        });

    Ok(UserProfile {
        name,
        email,
        picture: userinfo.picture,
        provider: "google".to_string(),
        signed_in_at: Utc::now(),
    })
}

#[cfg(feature = "gui")]
fn wait_for_callback(
    listener: &TcpListener,
    expected_state: &str,
    timeout: Duration,
) -> Result<String> {
    let deadline = Instant::now() + timeout;
    loop {
        if Instant::now() >= deadline {
            return Err(anyhow!("Timed out waiting for Google sign-in callback."));
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req_line = String::from_utf8_lossy(&buf[..n])
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string();
                let target = req_line.split_whitespace().nth(1).unwrap_or("/");
                if target == "/favicon.ico" {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                    continue;
                }
                let parsed = Url::parse(&format!("http://127.0.0.1{target}"))?;
                let mut code = None;
                let mut state = None;
                let mut error = None;
                for (k, v) in parsed.query_pairs() {
                    match k.as_ref() {
                        "code" => code = Some(v.into_owned()),
                        "state" => state = Some(v.into_owned()),
                        "error" => error = Some(v.into_owned()),
                        _ => {}
                    }
                }
                if let Some(err) = error {
                    send_html(
                        &mut stream,
                        "400 Bad Request",
                        "Sign-in cancelled",
                        "You can close this tab and return to FluxDL Browser.",
                    );
                    return Err(anyhow!("Google sign-in returned error: {err}"));
                }
                if state.as_deref() != Some(expected_state) {
                    send_html(
                        &mut stream,
                        "400 Bad Request",
                        "Invalid state",
                        "Security check failed. Please retry from FluxDL Browser.",
                    );
                    return Err(anyhow!("OAuth state mismatch"));
                }
                if let Some(c) = code {
                    send_html(
                        &mut stream,
                        "200 OK",
                        "Signed in to FluxDL Browser",
                        "You can close this tab and return to FluxDL Browser.",
                    );
                    return Ok(c);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(e) => return Err(e.into()),
        }
    }
}

#[cfg(feature = "gui")]
fn send_html(stream: &mut std::net::TcpStream, status: &str, heading: &str, body: &str) {
    let html = format!(
        "<!doctype html><html><head><meta charset='utf-8'><title>{heading}</title>\
         <style>body{{background:#09090d;color:#fafafa;font-family:Segoe UI,sans-serif;\
         display:grid;place-items:center;min-height:100vh;margin:0;text-align:center}}\
         .card{{background:#181820;border:1px solid rgba(255,255,255,.12);padding:28px 36px;border-radius:16px}}\
         p{{color:#a1a1aa;margin-top:8px}}</style></head>\
         <body><div class='card'><h2>{heading}</h2><p>{body}</p></div></body></html>"
    );
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
        html.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[cfg(feature = "gui")]
fn open_system_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .context("failed to open system browser for Google sign-in")?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .context("failed to open system browser")?;
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .context("failed to open system browser")?;
        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_pkce_and_auth_url() {
        let (verifier, challenge) = generate_pkce();
        assert!(verifier.len() >= 43);
        assert!(!challenge.contains('='));
        assert!(!challenge.contains('+'));
        assert!(!challenge.contains('/'));

        let u = build_auth_url(
            "123.apps.googleusercontent.com",
            "http://127.0.0.1:4567/callback",
            "state123",
            &challenge,
        )
        .unwrap();
        assert!(u.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
        assert!(u.contains("code_challenge_method=S256"));
        assert!(u.contains("state=state123"));
    }
}
