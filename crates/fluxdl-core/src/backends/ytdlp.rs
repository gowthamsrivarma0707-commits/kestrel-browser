use anyhow::{anyhow, Context, Result};
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct YtDlpProgress {
    pub percent: f64,
    pub speed_bps: u64,
    pub eta_seconds: Option<u64>,
    pub name: Option<String>,
}

fn has_tool_on_path(name: &str) -> bool {
    let check_name = if cfg!(windows) && !name.ends_with(".exe") {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(&check_name).is_file()))
        .unwrap_or(false)
}

pub fn build_fast_ytdlp_args(url: &str, dest_dir: &std::path::Path, use_aria2c: bool) -> Vec<String> {
    build_fast_ytdlp_args_with_quality(url, dest_dir, use_aria2c, None)
}

pub fn build_fast_ytdlp_args_with_quality(
    url: &str,
    dest_dir: &std::path::Path,
    use_aria2c: bool,
    quality: Option<&str>,
) -> Vec<String> {
    build_fast_ytdlp_args_with_options(url, dest_dir, use_aria2c, quality, None)
}

pub fn build_fast_ytdlp_args_with_options(
    url: &str,
    dest_dir: &std::path::Path,
    use_aria2c: bool,
    quality: Option<&str>,
    max_speed_mbps: Option<u32>,
) -> Vec<String> {
    let mut args = vec![
        "--newline".to_string(),
        "--progress".to_string(),
        "--no-mtime".to_string(),
        "--concurrent-fragments".to_string(),
        "8".to_string(),
        "--http-chunk-size".to_string(),
        "10M".to_string(),
        "--buffer-size".to_string(),
        "16K".to_string(),
        "--retries".to_string(),
        "10".to_string(),
        "--fragment-retries".to_string(),
        "10".to_string(),
    ];

    match quality.map(str::trim).unwrap_or("best") {
        "audio_mp3" => {
            args.extend(["-x", "--audio-format", "mp3", "--audio-quality", "0"].into_iter().map(str::to_string));
        }
        "1080p" => {
            args.extend(["-f", "bv*[height<=1080]+ba/b[height<=1080]/b", "--merge-output-format", "mp4"].into_iter().map(str::to_string));
        }
        "720p" => {
            args.extend(["-f", "bv*[height<=720]+ba/b[height<=720]/b", "--merge-output-format", "mp4"].into_iter().map(str::to_string));
        }
        "480p" => {
            args.extend(["-f", "bv*[height<=480]+ba/b[height<=480]/b", "--merge-output-format", "mp4"].into_iter().map(str::to_string));
        }
        _ => {
            args.extend(["-f", "bv*+ba/b", "--merge-output-format", "mp4"].into_iter().map(str::to_string));
        }
    }

    if let Some(mbps) = max_speed_mbps.filter(|&m| m > 0) {
        args.push("--limit-rate".to_string());
        args.push(format!("{mbps}M"));
    }

    if use_aria2c {
        args.push("--downloader".to_string());
        args.push("aria2c".to_string());
        args.push("--downloader-args".to_string());
        let mut aria = "aria2c:-x16 -s16 -k1M --file-allocation=none --max-connection-per-server=16".to_string();
        if let Some(mbps) = max_speed_mbps.filter(|&m| m > 0) {
            aria.push_str(&format!(" --max-download-limit={mbps}M"));
        }
        args.push(aria);
    }

    args.push("-P".to_string());
    args.push(dest_dir.to_string_lossy().into_owned());
    args.push(url.to_string());
    args
}

pub async fn download_video<F>(
    url: String,
    dest_dir: PathBuf,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<Option<PathBuf>>
where
    F: Fn(YtDlpProgress) + Send + Sync + 'static,
{
    download_video_with_quality(url, dest_dir, None, cancel, on_progress).await
}

pub async fn download_video_with_quality<F>(
    url: String,
    dest_dir: PathBuf,
    quality: Option<String>,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<Option<PathBuf>>
where
    F: Fn(YtDlpProgress) + Send + Sync + 'static,
{
    download_video_with_options(url, dest_dir, quality, None, cancel, on_progress).await
}

pub async fn download_video_with_options<F>(
    url: String,
    dest_dir: PathBuf,
    quality: Option<String>,
    max_speed_mbps: Option<u32>,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<Option<PathBuf>>
where
    F: Fn(YtDlpProgress) + Send + Sync + 'static,
{
    tokio::fs::create_dir_all(&dest_dir).await?;

    let use_aria2c = has_tool_on_path("aria2c");
    let args = build_fast_ytdlp_args_with_options(
        &url,
        &dest_dir,
        use_aria2c,
        quality.as_deref(),
        max_speed_mbps,
    );

    let mut child = Command::new("yt-dlp")
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                anyhow!("yt-dlp is not installed on PATH. Install yt-dlp to download video/streaming URLs.")
            } else {
                anyhow!("failed to launch yt-dlp: {e}")
            }
        })?;

    let stdout = child
        .stdout
        .take()
        .context("failed capturing yt-dlp stdout")?;
    let mut lines = BufReader::new(stdout).lines();
    let mut detected_path: Option<PathBuf> = None;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = child.kill().await;
                return Ok(detected_path);
            }
            line = lines.next_line() => {
                match line? {
                    Some(text) => {
                        if let Some(dest) = text.strip_prefix("[download] Destination: ") {
                            let p = PathBuf::from(dest.trim());
                            let name = p.file_name().and_then(|n| n.to_str()).map(str::to_string);
                            detected_path = Some(p);
                            on_progress(YtDlpProgress {
                                percent: 0.0,
                                speed_bps: 0,
                                eta_seconds: None,
                                name,
                            });
                        } else if let Some(merged) = text
                            .strip_prefix("[Merger] Merging formats into \"")
                            .and_then(|s| s.strip_suffix('"'))
                        {
                            let p = PathBuf::from(merged.trim());
                            let name = p.file_name().and_then(|n| n.to_str()).map(str::to_string);
                            detected_path = Some(p);
                            on_progress(YtDlpProgress {
                                percent: 99.0,
                                speed_bps: 0,
                                eta_seconds: None,
                                name,
                            });
                        } else if let Some(progress) = parse_progress_line(&text) {
                            on_progress(progress);
                        }
                    }
                    None => break,
                }
            }
        }
    }

    let status = child.wait().await?;
    if !status.success() {
        return Err(anyhow!("yt-dlp exited with status {status}"));
    }
    Ok(detected_path)
}

pub fn parse_progress_line(line: &str) -> Option<YtDlpProgress> {
    let rest = line.strip_prefix("[download]")?.trim();
    let pct_idx = rest.find('%')?;
    let percent: f64 = rest[..pct_idx].trim().parse().ok()?;
    let speed_bps = rest
        .split(" at ")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .and_then(parse_speed_bps)
        .unwrap_or(0);
    let eta_seconds = rest
        .split("ETA")
        .nth(1)
        .and_then(|s| parse_eta(s.trim()));

    Some(YtDlpProgress {
        percent: percent.clamp(0.0, 100.0),
        speed_bps,
        eta_seconds,
        name: None,
    })
}

fn parse_speed_bps(raw: &str) -> Option<u64> {
    let s = raw.trim().strip_suffix("/s")?;
    let split = s.find(|c: char| !c.is_ascii_digit() && c != '.')?;
    let value: f64 = s[..split].parse().ok()?;
    let unit = s[split..].trim().to_ascii_lowercase();
    let mult: f64 = match unit.as_str() {
        "b" => 1.0,
        "kib" => 1024.0,
        "kb" => 1000.0,
        "mib" => 1024.0 * 1024.0,
        "mb" => 1_000_000.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        "gb" => 1_000_000_000.0,
        _ => return None,
    };
    Some((value * mult).max(0.0) as u64)
}

fn parse_eta(raw: &str) -> Option<u64> {
    let parts: Vec<u64> = raw
        .split(':')
        .map(|p| p.trim().parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?;
    match parts.as_slice() {
        [m, s] => Some(m * 60 + s),
        [h, m, s] => Some(h * 3600 + m * 60 + s),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ytdlp_progress_output() {
        let p = parse_progress_line("[download]  42.5% of ~120.00MiB at 4.10MiB/s ETA 00:18").unwrap();
        assert!((p.percent - 42.5).abs() < 0.01);
        assert_eq!(p.eta_seconds, Some(18));
        assert!(p.speed_bps > 4_000_000 && p.speed_bps < 4_500_000);
    }

    #[test]
    fn builds_fast_args_with_optional_aria2c() {
        let args = build_fast_ytdlp_args("https://youtu.be/abc", std::path::Path::new("./dl"), true);
        assert!(args.contains(&"--concurrent-fragments".to_string()));
        assert!(args.contains(&"8".to_string()));
        assert!(args.contains(&"--http-chunk-size".to_string()));
        assert!(args.contains(&"aria2c".to_string()));
        let audio = build_fast_ytdlp_args_with_quality("https://youtu.be/abc", std::path::Path::new("./dl"), false, Some("audio_mp3"));
        assert!(audio.contains(&"mp3".to_string()));
        let hd = build_fast_ytdlp_args_with_quality("https://youtu.be/abc", std::path::Path::new("./dl"), false, Some("720p"));
        assert!(hd.iter().any(|a| a.contains("height<=720")));
        let limited = build_fast_ytdlp_args_with_options("https://youtu.be/abc", std::path::Path::new("./dl"), true, Some("1080p"), Some(5));
        assert!(limited.windows(2).any(|w| w[0] == "--limit-rate" && w[1] == "5M"));
        assert!(limited.iter().any(|a| a.contains("--max-download-limit=5M")));
    }
}
