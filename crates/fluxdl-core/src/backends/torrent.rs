use crate::types::FileEntry;
use anyhow::{anyhow, Result};
use std::path::PathBuf;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct TorrentProgress {
    pub name: String,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub download_speed_bps: u64,
    pub upload_speed_bps: u64,
    pub peers: u32,
    pub files: Vec<FileEntry>,
}

#[cfg(feature = "torrent")]
pub async fn download_torrent<F>(
    source: String,
    dest_dir: PathBuf,
    only_files: Option<Vec<usize>>,
    cancel: CancellationToken,
    on_progress: F,
) -> Result<TorrentProgress>
where
    F: Fn(TorrentProgress) + Send + Sync + 'static,
{
    use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, Session};
    use std::sync::Arc;

    tokio::fs::create_dir_all(&dest_dir).await?;
    let session = Session::new(dest_dir.clone()).await?;
    let opts = AddTorrentOptions {
        only_files,
        ..Default::default()
    };

    let add = if source.to_ascii_lowercase().starts_with("magnet:")
        || source.to_ascii_lowercase().starts_with("http")
    {
        AddTorrent::from_url(source.clone())
    } else {
        let bytes = tokio::fs::read(&source).await?;
        AddTorrent::from_bytes(bytes)
    };

    let handle = match session.add_torrent(add, Some(opts)).await? {
        AddTorrentResponse::Added(_, h) | AddTorrentResponse::AlreadyManaged(_, h) => h,
        AddTorrentResponse::ListOnly(_) => {
            return Err(anyhow!("torrent opened in list-only mode"));
        }
    };

    let cb = Arc::new(on_progress);
    let mut interval = tokio::time::interval(std::time::Duration::from_millis(500));

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = session.pause(&handle).await;
                break;
            }
            _ = interval.tick() => {
                let stats = handle.stats();
                let name = handle.name().unwrap_or_else(|| "torrent".to_string());
                let (down_bps, up_bps, peers) = match stats.live {
                    Some(ref live) => (
                        (live.download_speed.mbps * 1_048_576.0) as u64,
                        (live.upload_speed.mbps * 1_048_576.0) as u64,
                        live.snapshot.peer_stats.live as u32,
                    ),
                    None => (0, 0, 0),
                };

                let prog = TorrentProgress {
                    name,
                    total_bytes: stats.total_bytes,
                    downloaded_bytes: stats.progress_bytes,
                    download_speed_bps: down_bps,
                    upload_speed_bps: up_bps,
                    peers,
                    files: Vec::new(),
                };
                cb(prog.clone());
                if stats.finished {
                    return Ok(prog);
                }
            }
        }
    }

    let stats = handle.stats();
    Ok(TorrentProgress {
        name: handle.name().unwrap_or_else(|| "torrent".to_string()),
        total_bytes: stats.total_bytes,
        downloaded_bytes: stats.progress_bytes,
        download_speed_bps: 0,
        upload_speed_bps: 0,
        peers: 0,
        files: Vec::new(),
    })
}

#[cfg(not(feature = "torrent"))]
pub async fn download_torrent<F>(
    _source: String,
    _dest_dir: PathBuf,
    _only_files: Option<Vec<usize>>,
    _cancel: CancellationToken,
    _on_progress: F,
) -> Result<TorrentProgress>
where
    F: Fn(TorrentProgress) + Send + Sync + 'static,
{
    Err(anyhow!(
        "BitTorrent engine is compiled without the 'torrent' feature. Rebuild with '--features torrent' to enable librqbit."
    ))
}
