use crate::types::{percent_decode_lossy, sanitize_filename, SegmentProgress};
use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use reqwest::header::{ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use reqwest::Client;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

const MIN_SEGMENTED_SIZE: u64 = 1024 * 1024; // 1 MiB
const SEGMENT_WRITE_BUFFER: usize = 1024 * 1024; // 1 MiB flush batch to cut spawn_blocking overhead

#[derive(Debug, Clone)]
pub struct ProbeInfo {
    pub total_bytes: Option<u64>,
    pub supports_range: bool,
    pub filename: String,
}

#[derive(Debug, Clone)]
pub struct HttpProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub supports_range: bool,
    pub output_path: PathBuf,
    pub name: String,
    pub connections: u32,
    pub segments: Vec<SegmentProgress>,
}

pub async fn probe_url(client: &Client, url: &str) -> Result<ProbeInfo> {
    let fallback_name = infer_name_from_url(url);

    let head = client.head(url).send().await;
    if let Ok(resp) = head {
        if resp.status().is_success() {
            let total_bytes = resp
                .headers()
                .get(CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            let supports_range = resp
                .headers()
                .get(ACCEPT_RANGES)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.eq_ignore_ascii_case("bytes"))
                .unwrap_or(false);
            let filename = resp
                .headers()
                .get(CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok())
                .and_then(parse_content_disposition_filename)
                .unwrap_or(fallback_name);

            return Ok(ProbeInfo {
                total_bytes,
                supports_range,
                filename: sanitize_filename(&filename),
            });
        }
    }

    // Fallback probe with Range: bytes=0-0 for servers that disallow HEAD.
    let resp = client
        .get(url)
        .header(RANGE, "bytes=0-0")
        .send()
        .await
        .with_context(|| format!("HTTP probe failed for {url}"))?;

    if !resp.status().is_success() && resp.status().as_u16() != 206 {
        return Err(anyhow!("server returned HTTP {}", resp.status()));
    }

    let filename = resp
        .headers()
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_content_disposition_filename)
        .unwrap_or(fallback_name);

    let is_partial = resp.status().as_u16() == 206;
    let total_bytes = if is_partial {
        resp.headers()
            .get(CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_content_range_total)
    } else {
        resp.headers()
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
    };

    Ok(ProbeInfo {
        total_bytes,
        supports_range: is_partial,
        filename: sanitize_filename(&filename),
    })
}

pub async fn download_http<F>(
    client: Client,
    url: String,
    dest_dir: PathBuf,
    connections: usize,
    existing_segments: Vec<SegmentProgress>,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<HttpProgress>
where
    F: Fn(HttpProgress) + Send + Sync + 'static,
{
    download_http_with_limit(
        client,
        url,
        dest_dir,
        connections,
        None,
        existing_segments,
        cancel,
        on_progress,
    )
    .await
}

async fn throttle_bytes(bytes_len: u64, limit_bps: u64, started: std::time::Instant, sent: u64) {
    if limit_bps == 0 || bytes_len == 0 {
        return;
    }
    let expected = std::time::Duration::from_secs_f64(sent as f64 / limit_bps as f64);
    let elapsed = started.elapsed();
    if expected > elapsed {
        tokio::time::sleep(expected - elapsed).await;
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn download_http_with_limit<F>(
    client: Client,
    url: String,
    dest_dir: PathBuf,
    connections: usize,
    max_speed_mbps: Option<u32>,
    existing_segments: Vec<SegmentProgress>,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<HttpProgress>
where
    F: Fn(HttpProgress) + Send + Sync + 'static,
{
    tokio::fs::create_dir_all(&dest_dir).await?;
    let probe = probe_url(&client, &url).await?;
    let output_path = dest_dir.join(&probe.filename);
    let max_conns = connections.clamp(1, 32);
    let total_limit_bps = max_speed_mbps
        .filter(|&m| m > 0)
        .map(|m| (m as u64) * 1024 * 1024)
        .unwrap_or(0);

    if probe.supports_range && probe.total_bytes.unwrap_or(0) >= MIN_SEGMENTED_SIZE && max_conns > 1 {
        let total = probe.total_bytes.unwrap();
        let segments = if !existing_segments.is_empty()
            && existing_segments.last().map(|s| s.end + 1) == Some(total)
            && output_path.exists()
        {
            existing_segments
        } else {
            plan_segments(total, max_conns)
        };
        let per_conn_bps = if total_limit_bps > 0 {
            (total_limit_bps / (segments.len().max(1) as u64)).max(1)
        } else {
            0
        };

        download_segmented(
            client,
            url,
            output_path,
            probe.filename,
            total,
            segments,
            per_conn_bps,
            cancel,
            on_progress,
        )
        .await
    } else {
        download_single(
            client,
            url,
            output_path,
            probe.filename,
            probe.total_bytes,
            total_limit_bps,
            cancel,
            on_progress,
        )
        .await
    }
}

pub fn plan_segments(total: u64, connections: usize) -> Vec<SegmentProgress> {
    let n = connections.max(1) as u64;
    let chunk = (total / n).max(1);
    let mut segments = Vec::new();
    let mut start = 0u64;
    while start < total {
        let end = if segments.len() + 1 == connections {
            total - 1
        } else {
            (start + chunk - 1).min(total - 1)
        };
        segments.push(SegmentProgress {
            start,
            end,
            downloaded: 0,
        });
        start = end + 1;
    }
    segments
}

#[allow(clippy::too_many_arguments)]
async fn download_segmented<F>(
    client: Client,
    url: String,
    output_path: PathBuf,
    name: String,
    total_bytes: u64,
    segments: Vec<SegmentProgress>,
    limit_bps: u64,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<HttpProgress>
where
    F: Fn(HttpProgress) + Send + Sync + 'static,
{
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&output_path)
        .with_context(|| format!("failed opening {}", output_path.display()))?;
    // Sparse pre-sizing: sets logical size without zero-filling on sparse filesystems.
    file.set_len(total_bytes)?;
    let file = Arc::new(file);

    let initial_done: u64 = segments.iter().map(|s| s.downloaded).sum();
    let total_downloaded = Arc::new(AtomicU64::new(initial_done));
    let seg_state = Arc::new(Mutex::new(segments.clone()));
    let cb = Arc::new(on_progress);
    let conn_count = segments.len() as u32;

    let mut handles = Vec::with_capacity(segments.len());
    for (idx, seg) in segments.into_iter().enumerate() {
        let start = seg.start + seg.downloaded;
        if start > seg.end {
            continue;
        }

        let client = client.clone();
        let url = url.clone();
        let file = Arc::clone(&file);
        let total_downloaded = Arc::clone(&total_downloaded);
        let seg_state = Arc::clone(&seg_state);
        let cb = Arc::clone(&cb);
        let cancel = cancel.clone();
        let output_path = output_path.clone();
        let name = name.clone();

        handles.push(tokio::spawn(async move {
            let range_hdr = format!("bytes={}-{}", start, seg.end);
            let resp = client
                .get(&url)
                .header(RANGE, range_hdr)
                .send()
                .await
                .with_context(|| format!("segment {idx} request failed"))?;
            if resp.status().as_u16() != 206 {
                return Err(anyhow!("segment {idx} expected 206, got {}", resp.status()));
            }

            let mut stream = resp.bytes_stream();
            let mut offset = start;
            let mut seg_done = seg.downloaded;
            let mut pending: Vec<u8> = Vec::with_capacity(SEGMENT_WRITE_BUFFER);
            let mut last_emit = std::time::Instant::now();
            let started = std::time::Instant::now();
            let mut paced_bytes = 0u64;

            async fn flush_pending(
                file: &Arc<File>,
                pending: &mut Vec<u8>,
                offset: &mut u64,
                seg_done: &mut u64,
                total_downloaded: &Arc<AtomicU64>,
            ) -> Result<u64> {
                if pending.is_empty() {
                    return Ok(total_downloaded.load(Ordering::Relaxed));
                }
                let batch = std::mem::take(pending);
                let len = batch.len() as u64;
                let f = Arc::clone(file);
                let write_off = *offset;
                tokio::task::spawn_blocking(move || write_all_at(&f, &batch, write_off))
                    .await
                    .context("write task panicked")??;
                *offset += len;
                *seg_done += len;
                Ok(total_downloaded.fetch_add(len, Ordering::Relaxed) + len)
            }

            loop {
                tokio::select! {
                    _ = cancel.cancelled() => {
                        let done = flush_pending(&file, &mut pending, &mut offset, &mut seg_done, &total_downloaded).await?;
                        {
                            let mut guard = seg_state.lock().await;
                            guard[idx].downloaded = seg_done;
                        }
                        let _ = done;
                        return Ok(());
                    }
                    chunk = stream.next() => {
                        match chunk {
                            Some(Ok(bytes)) => {
                                paced_bytes += bytes.len() as u64;
                                throttle_bytes(bytes.len() as u64, limit_bps, started, paced_bytes).await;
                                pending.extend_from_slice(&bytes);
                                let should_flush = pending.len() >= SEGMENT_WRITE_BUFFER
                                    || last_emit.elapsed() >= std::time::Duration::from_millis(250);
                                if should_flush {
                                    let done = flush_pending(&file, &mut pending, &mut offset, &mut seg_done, &total_downloaded).await?;
                                    let snap = {
                                        let mut guard = seg_state.lock().await;
                                        guard[idx].downloaded = seg_done;
                                        guard.clone()
                                    };
                                    if last_emit.elapsed() >= std::time::Duration::from_millis(250) {
                                        cb(HttpProgress {
                                            downloaded_bytes: done,
                                            total_bytes: Some(total_bytes),
                                            supports_range: true,
                                            output_path: output_path.clone(),
                                            name: name.clone(),
                                            connections: conn_count,
                                            segments: snap,
                                        });
                                        last_emit = std::time::Instant::now();
                                    }
                                }
                            }
                            Some(Err(err)) => {
                                let _ = flush_pending(&file, &mut pending, &mut offset, &mut seg_done, &total_downloaded).await;
                                let mut guard = seg_state.lock().await;
                                guard[idx].downloaded = seg_done;
                                return Err(err.into());
                            }
                            None => {
                                let _ = flush_pending(&file, &mut pending, &mut offset, &mut seg_done, &total_downloaded).await?;
                                let mut guard = seg_state.lock().await;
                                guard[idx].downloaded = seg_done;
                                break;
                            }
                        }
                    }
                }
            }
            Ok::<(), anyhow::Error>(())
        }));
    }

    for h in handles {
        h.await.context("worker panicked")??;
    }

    let final_segments = seg_state.lock().await.clone();
    let final_done = total_downloaded.load(Ordering::Relaxed);
    let result = HttpProgress {
        downloaded_bytes: final_done,
        total_bytes: Some(total_bytes),
        supports_range: true,
        output_path,
        name,
        connections: conn_count,
        segments: final_segments,
    };
    cb(result.clone());
    Ok(result)
}

async fn download_single<F>(
    client: Client,
    url: String,
    output_path: PathBuf,
    name: String,
    total_bytes: Option<u64>,
    limit_bps: u64,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<HttpProgress>
where
    F: Fn(HttpProgress) + Send + Sync + 'static,
{
    let resp = client.get(&url).send().await?;
    if !resp.status().is_success() {
        return Err(anyhow!("server returned HTTP {}", resp.status()));
    }
    let resolved_total = total_bytes.or_else(|| {
        resp.headers()
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
    });

    let mut file = tokio::fs::File::create(&output_path).await?;
    let mut stream = resp.bytes_stream();
    let mut downloaded = 0u64;
    let mut last_emit = std::time::Instant::now();
    let started = std::time::Instant::now();

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                file.flush().await?;
                break;
            }
            chunk = stream.next() => {
                match chunk {
                    Some(Ok(bytes)) => {
                        file.write_all(&bytes).await?;
                        downloaded += bytes.len() as u64;
                        throttle_bytes(bytes.len() as u64, limit_bps, started, downloaded).await;
                        if last_emit.elapsed() >= std::time::Duration::from_millis(250) {
                            on_progress(HttpProgress {
                                downloaded_bytes: downloaded,
                                total_bytes: resolved_total,
                                supports_range: false,
                                output_path: output_path.clone(),
                                name: name.clone(),
                                connections: 1,
                                segments: Vec::new(),
                            });
                            last_emit = std::time::Instant::now();
                        }
                    }
                    Some(Err(err)) => return Err(err.into()),
                    None => {
                        file.flush().await?;
                        break;
                    }
                }
            }
        }
    }

    let result = HttpProgress {
        downloaded_bytes: downloaded,
        total_bytes: resolved_total,
        supports_range: false,
        output_path,
        name,
        connections: 1,
        segments: Vec::new(),
    };
    on_progress(result.clone());
    Ok(result)
}

#[cfg(unix)]
fn write_all_at(file: &File, data: &[u8], offset: u64) -> Result<()> {
    use std::os::unix::fs::FileExt;
    file.write_all_at(data, offset)?;
    Ok(())
}

#[cfg(windows)]
fn write_all_at(file: &File, data: &[u8], offset: u64) -> Result<()> {
    use std::os::windows::fs::FileExt;
    let mut written = 0usize;
    while written < data.len() {
        let n = file.seek_write(&data[written..], offset + written as u64)?;
        written += n;
    }
    Ok(())
}

fn infer_name_from_url(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| {
            u.path_segments()
                .and_then(|s| s.last())
                .filter(|s| !s.is_empty())
                .map(percent_decode_lossy)
        })
        .unwrap_or_else(|| "download".to_string())
}

fn parse_content_range_total(header: &str) -> Option<u64> {
    header.split('/').nth(1)?.trim().parse::<u64>().ok()
}

fn parse_content_disposition_filename(header: &str) -> Option<String> {
    for part in header.split(';') {
        let trimmed = part.trim();
        if let Some(rest) = trimmed.strip_prefix("filename*=") {
            if let Some(encoded) = rest.split("''").nth(1) {
                return Some(percent_decode_lossy(encoded.trim_matches('"')));
            }
        }
        if let Some(rest) = trimmed.strip_prefix("filename=") {
            return Some(rest.trim_matches('"').to_string());
        }
    }
    None
}

pub fn default_filename(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("download")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        extract::State,
        http::{header, HeaderMap, StatusCode},
        response::Response,
        routing::get,
        Router,
    };
    use sha2::{Digest, Sha256};
    use tokio::net::TcpListener;

    #[derive(Clone)]
    struct TestPayload(Arc<Vec<u8>>);

    async fn serve_range(
        State(data): State<TestPayload>,
        headers: HeaderMap,
    ) -> Response {
        let bytes = &data.0;
        let total = bytes.len();
        if let Some(range) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
            let spec = range.strip_prefix("bytes=").unwrap_or("");
            let mut parts = spec.split('-');
            let start: usize = parts.next().unwrap_or("0").parse().unwrap_or(0);
            let end: usize = parts
                .next()
                .and_then(|s| if s.is_empty() { None } else { s.parse().ok() })
                .unwrap_or(total - 1)
                .min(total - 1);
            let slice = bytes[start..=end].to_vec();
            return Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{total}"))
                .header(header::CONTENT_LENGTH, slice.len())
                .header(header::ACCEPT_RANGES, "bytes")
                .body(Body::from(slice))
                .unwrap();
        }
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_LENGTH, total)
            .header(header::ACCEPT_RANGES, "bytes")
            .body(Body::from(bytes.as_ref().clone()))
            .unwrap()
    }

    #[tokio::test]
    async fn downloads_segmented_http_matching_sha256() {
        let raw: Vec<u8> = (0..(1536 * 1024)).map(|i| (i % 251) as u8).collect();
        let expected_hash = Sha256::digest(&raw);
        let app = Router::new()
            .route("/blob.bin", get(serve_range).head(serve_range))
            .with_state(TestPayload(Arc::new(raw)));

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let dir = tempfile::tempdir().unwrap();
        let client = Client::new();
        let res = download_http(
            client,
            format!("http://{addr}/blob.bin"),
            dir.path().to_path_buf(),
            4,
            Vec::new(),
            CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();

        assert!(res.supports_range);
        assert_eq!(res.segments.len(), 4);
        let downloaded = tokio::fs::read(&res.output_path).await.unwrap();
        assert_eq!(Sha256::digest(&downloaded), expected_hash);
    }
}
