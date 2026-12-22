use crate::types::sanitize_filename;
use anyhow::{anyhow, Context, Result};
use std::path::PathBuf;
use suppaftp::{types::FileType, tokio::AsyncFtpStream as TokioFtpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;
use url::Url;

#[derive(Debug, Clone)]
pub struct FtpProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub output_path: PathBuf,
    pub name: String,
}

pub async fn download_ftp<F>(
    raw_url: String,
    dest_dir: PathBuf,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<FtpProgress>
where
    F: Fn(FtpProgress) + Send + Sync + 'static,
{
    let parsed = Url::parse(&raw_url).context("invalid FTP URL")?;
    let host = parsed.host_str().ok_or_else(|| anyhow!("FTP URL missing host"))?;
    let is_ftps = parsed.scheme().eq_ignore_ascii_case("ftps");
    let port = parsed.port().unwrap_or(21);
    let user = if parsed.username().is_empty() {
        "anonymous".to_string()
    } else {
        parsed.username().to_string()
    };
    let pass = parsed.password().unwrap_or("fluxdl@local").to_string();

    let remote_path = parsed.path();
    let filename = parsed
        .path_segments()
        .and_then(|s| s.last())
        .filter(|s| !s.is_empty())
        .map(sanitize_filename)
        .unwrap_or_else(|| "ftp-download".to_string());

    tokio::fs::create_dir_all(&dest_dir).await?;
    let output_path = dest_dir.join(&filename);
    let resume_offset = tokio::fs::metadata(&output_path)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    if is_ftps {
        return Err(anyhow!(
            "FTPS explicit TLS stream upgrade is pending platform cert config; connect via HTTP or plain FTP for now ({host}:{port})"
        ));
    }

    let addr = format!("{host}:{port}");
    let mut ftp = TokioFtpStream::connect(&addr)
        .await
        .with_context(|| format!("failed connecting to FTP server {addr}"))?;
    ftp.login(&user, &pass)
        .await
        .context("FTP authentication failed")?;
    ftp.transfer_type(FileType::Binary).await?;

    let total_bytes = ftp.size(remote_path).await.ok().map(|s| s as u64);
    if resume_offset > 0 {
        let _ = ftp.resume_transfer(resume_offset as usize).await;
    }

    let mut data_stream = ftp.retr_as_stream(remote_path).await?;
    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .append(resume_offset > 0)
        .write(true)
        .truncate(resume_offset == 0)
        .open(&output_path)
        .await?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = resume_offset;
    let mut last_emit = std::time::Instant::now();

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                file.flush().await?;
                break;
            }
            read_res = data_stream.read(&mut buf) => {
                match read_res {
                    Ok(0) => {
                        file.flush().await?;
                        break;
                    }
                    Ok(n) => {
                        file.write_all(&buf[..n]).await?;
                        downloaded += n as u64;
                        if last_emit.elapsed() >= std::time::Duration::from_millis(250) {
                            on_progress(FtpProgress {
                                downloaded_bytes: downloaded,
                                total_bytes,
                                output_path: output_path.clone(),
                                name: filename.clone(),
                            });
                            last_emit = std::time::Instant::now();
                        }
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }

    drop(data_stream);
    let _ = ftp.quit().await;

    let result = FtpProgress {
        downloaded_bytes: downloaded,
        total_bytes,
        output_path,
        name: filename,
    };
    on_progress(result.clone());
    Ok(result)
}
