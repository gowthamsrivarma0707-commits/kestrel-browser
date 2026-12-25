use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

pub type TaskId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    Magnet,
    TorrentFile,
    TorrentUrl,
    Http,
    Ftp,
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddMode {
    Auto,
    Http,
    Video,
    Torrent,
}

impl Default for AddMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum DownloadStatus {
    Queued,
    Resolving,
    Downloading,
    Seeding,
    Paused,
    Completed,
    Failed { error: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub index: usize,
    pub path: String,
    pub size: u64,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentProgress {
    pub start: u64,
    pub end: u64,
    pub downloaded: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadTask {
    pub id: TaskId,
    pub url: String,
    pub name: String,
    pub protocol: Protocol,
    pub status: DownloadStatus,
    pub dest_dir: PathBuf,
    pub output_path: Option<PathBuf>,
    pub total_bytes: Option<u64>,
    pub downloaded_bytes: u64,
    pub download_speed_bps: u64,
    pub upload_speed_bps: u64,
    pub peers_or_connections: u32,
    pub eta_seconds: Option<u64>,
    pub supports_range: bool,
    pub files: Vec<FileEntry>,
    pub segments: Vec<SegmentProgress>,
    #[serde(default)]
    pub video_quality: Option<String>,
    #[serde(default)]
    pub max_speed_mbps: Option<u32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DownloadTask {
    pub fn new(url: String, protocol: Protocol, dest_dir: PathBuf) -> Self {
        let now = Utc::now();
        let name = infer_display_name(&url);
        Self {
            id: Uuid::new_v4(),
            url,
            name,
            protocol,
            status: DownloadStatus::Queued,
            dest_dir,
            output_path: None,
            total_bytes: None,
            downloaded_bytes: 0,
            download_speed_bps: 0,
            upload_speed_bps: 0,
            peers_or_connections: 0,
            eta_seconds: None,
            supports_range: false,
            files: Vec::new(),
            segments: Vec::new(),
            video_quality: None,
            max_speed_mbps: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn progress_ratio(&self) -> f64 {
        match self.total_bytes {
            Some(total) if total > 0 => (self.downloaded_bytes as f64 / total as f64).clamp(0.0, 1.0),
            _ => {
                if matches!(self.status, DownloadStatus::Completed) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddLinkRequest {
    pub url: String,
    #[serde(default)]
    pub mode: AddMode,
    pub dest_dir: Option<PathBuf>,
    pub connections: Option<usize>,
    #[serde(default)]
    pub video_quality: Option<String>,
    #[serde(default)]
    pub max_speed_mbps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum ManagerEvent {
    TaskUpdated { task: DownloadTask },
    TaskRemoved { id: TaskId },
    Snapshot { tasks: Vec<DownloadTask> },
}

fn infer_display_name(raw: &str) -> String {
    if raw.to_ascii_lowercase().starts_with("magnet:") {
        if let Ok(parsed) = url::Url::parse(raw) {
            if let Some((_, dn)) = parsed.query_pairs().find(|(k, _)| k == "dn") {
                if !dn.trim().is_empty() {
                    return dn.into_owned();
                }
            }
        }
        return "magnet-download".to_string();
    }

    if let Ok(parsed) = url::Url::parse(raw) {
        if let Some(last) = parsed.path_segments().and_then(|s| s.last()) {
            if !last.is_empty() {
                return percent_decode_lossy(last);
            }
        }
        if let Some(host) = parsed.host_str() {
            return host.to_string();
        }
    }

    std::path::Path::new(raw)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("download")
        .to_string()
}

pub fn percent_decode_lossy(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "download".to_string()
    } else {
        trimmed.to_string()
    }
}
