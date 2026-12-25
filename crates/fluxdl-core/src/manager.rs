use crate::backends::{ftp, http, torrent, ytdlp};
use crate::classifier::classify_link;
use crate::config::AppConfig;
use crate::store::StateStore;
use crate::types::{AddLinkRequest, DownloadStatus, DownloadTask, ManagerEvent, Protocol, TaskId};
use anyhow::{anyhow, Result};
use chrono::Utc;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio_util::sync::CancellationToken;

#[derive(Clone)]
pub struct DownloadManager {
    inner: Arc<ManagerInner>,
}

struct ManagerInner {
    config: RwLock<AppConfig>,
    store: StateStore,
    client: Client,
    tasks: RwLock<HashMap<TaskId, DownloadTask>>,
    cancels: RwLock<HashMap<TaskId, CancellationToken>>,
    events: broadcast::Sender<ManagerEvent>,
}

impl DownloadManager {
    pub fn new(config: AppConfig, state_path: std::path::PathBuf) -> Result<Self> {
        let store = StateStore::new(state_path);
        let initial_tasks = store.load().unwrap_or_default();
        let mut map = HashMap::new();
        for mut task in initial_tasks {
            if matches!(
                task.status,
                DownloadStatus::Downloading | DownloadStatus::Resolving | DownloadStatus::Queued
            ) {
                task.status = DownloadStatus::Paused;
                task.download_speed_bps = 0;
            }
            map.insert(task.id, task);
        }

        let client = Client::builder()
            .user_agent("FluxDL/0.1")
            .pool_max_idle_per_host(32)
            .tcp_nodelay(true)
            .build()
            .unwrap_or_else(|_| Client::new());

        let (events, _) = broadcast::channel(256);

        Ok(Self {
            inner: Arc::new(ManagerInner {
                config: RwLock::new(config),
                store,
                client,
                tasks: RwLock::new(map),
                cancels: RwLock::new(HashMap::new()),
                events,
            }),
        })
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ManagerEvent> {
        self.inner.events.subscribe()
    }

    pub async fn config(&self) -> AppConfig {
        self.inner.config.read().await.clone()
    }

    pub async fn update_config(&self, next: AppConfig) -> Result<AppConfig> {
        next.save()?;
        let mut guard = self.inner.config.write().await;
        *guard = next.clone();
        Ok(next)
    }

    pub async fn list(&self) -> Vec<DownloadTask> {
        let mut list: Vec<DownloadTask> = self.inner.tasks.read().await.values().cloned().collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }

    pub async fn get(&self, id: TaskId) -> Option<DownloadTask> {
        self.inner.tasks.read().await.get(&id).cloned()
    }

    pub async fn add_link(&self, req: AddLinkRequest) -> Result<DownloadTask> {
        let protocol = classify_link(&req.url, req.mode)?;
        let cfg = self.inner.config.read().await.clone();
        let dest_dir = req.dest_dir.unwrap_or(cfg.download_dir);
        let conns = req.connections.unwrap_or(cfg.max_http_connections);

        let mut task = DownloadTask::new(req.url.trim().to_string(), protocol, dest_dir);
        task.video_quality = req.video_quality;
        task.max_speed_mbps = req.max_speed_mbps.filter(|&m| m > 0);
        let id = task.id;
        {
            self.inner.tasks.write().await.insert(id, task.clone());
        }
        self.persist().await;
        let _ = self.inner.events.send(ManagerEvent::TaskUpdated { task: task.clone() });

        self.spawn_task(id, conns).await;
        Ok(task)
    }

    pub async fn pause(&self, id: TaskId) -> Result<DownloadTask> {
        if let Some(tok) = self.inner.cancels.write().await.remove(&id) {
            tok.cancel();
        }
        let mut tasks = self.inner.tasks.write().await;
        let task = tasks.get_mut(&id).ok_or_else(|| anyhow!("task not found"))?;
        if !matches!(task.status, DownloadStatus::Completed) {
            task.status = DownloadStatus::Paused;
            task.download_speed_bps = 0;
            task.updated_at = Utc::now();
        }
        let cloned = task.clone();
        drop(tasks);
        self.persist().await;
        let _ = self.inner.events.send(ManagerEvent::TaskUpdated { task: cloned.clone() });
        Ok(cloned)
    }

    pub async fn resume(&self, id: TaskId) -> Result<DownloadTask> {
        let conns = self.inner.config.read().await.max_http_connections;
        let cloned = {
            let mut tasks = self.inner.tasks.write().await;
            let task = tasks.get_mut(&id).ok_or_else(|| anyhow!("task not found"))?;
            if matches!(task.status, DownloadStatus::Completed) {
                return Ok(task.clone());
            }
            task.status = DownloadStatus::Queued;
            task.updated_at = Utc::now();
            task.clone()
        };
        self.persist().await;
        let _ = self.inner.events.send(ManagerEvent::TaskUpdated { task: cloned.clone() });
        self.spawn_task(id, conns).await;
        Ok(cloned)
    }

    pub async fn remove(&self, id: TaskId, delete_files: bool) -> Result<()> {
        if let Some(tok) = self.inner.cancels.write().await.remove(&id) {
            tok.cancel();
        }
        let removed = self.inner.tasks.write().await.remove(&id);
        if let Some(task) = removed {
            if delete_files {
                if let Some(path) = task.output_path {
                    let _ = tokio::fs::remove_file(&path).await;
                }
            }
            self.persist().await;
            let _ = self.inner.events.send(ManagerEvent::TaskRemoved { id });
        }
        Ok(())
    }

    async fn spawn_task(&self, id: TaskId, connections: usize) {
        let Some(task) = self.get(id).await else {
            return;
        };
        let cancel = CancellationToken::new();
        self.inner.cancels.write().await.insert(id, cancel.clone());
        let mgr = self.clone();

        tokio::spawn(async move {
            mgr.update_task(id, |t| {
                t.status = DownloadStatus::Downloading;
                t.updated_at = Utc::now();
            })
            .await;

            let result: Result<()> = match task.protocol {
                Protocol::Http => {
                    let m = mgr.clone();
                    let last = Arc::new(RwLock::new((0u64, std::time::Instant::now())));
                    let res = http::download_http_with_limit(
                        mgr.inner.client.clone(),
                        task.url.clone(),
                        task.dest_dir.clone(),
                        connections,
                        task.max_speed_mbps,
                        task.segments.clone(),
                        cancel.clone(),
                        move |p| {
                            let m = m.clone();
                            let last = Arc::clone(&last);
                            tokio::spawn(async move {
                                let speed = {
                                    let mut guard = last.write().await;
                                    let dt = guard.1.elapsed().as_secs_f64();
                                    let spd = if dt > 0.05 && p.downloaded_bytes >= guard.0 {
                                        ((p.downloaded_bytes - guard.0) as f64 / dt) as u64
                                    } else {
                                        0
                                    };
                                    *guard = (p.downloaded_bytes, std::time::Instant::now());
                                    spd
                                };
                                m.update_task(id, |t| {
                                    t.downloaded_bytes = p.downloaded_bytes;
                                    t.total_bytes = p.total_bytes;
                                    t.supports_range = p.supports_range;
                                    t.output_path = Some(p.output_path);
                                    t.name = p.name;
                                    t.peers_or_connections = p.connections;
                                    t.download_speed_bps = speed;
                                    t.segments = p.segments;
                                    t.eta_seconds = calc_eta(p.total_bytes, p.downloaded_bytes, speed);
                                    t.updated_at = Utc::now();
                                })
                                .await;
                            });
                        },
                    )
                    .await;
                    res.map(|_| ())
                }
                Protocol::Ftp => {
                    let m = mgr.clone();
                    let res = ftp::download_ftp(
                        task.url.clone(),
                        task.dest_dir.clone(),
                        cancel.clone(),
                        move |p| {
                            let m = m.clone();
                            tokio::spawn(async move {
                                m.update_task(id, |t| {
                                    t.downloaded_bytes = p.downloaded_bytes;
                                    t.total_bytes = p.total_bytes;
                                    t.output_path = Some(p.output_path);
                                    t.name = p.name;
                                    t.peers_or_connections = 1;
                                    t.updated_at = Utc::now();
                                })
                                .await;
                            });
                        },
                    )
                    .await;
                    res.map(|_| ())
                }
                Protocol::Video => {
                    let m = mgr.clone();
                    let res = ytdlp::download_video_with_options(
                        task.url.clone(),
                        task.dest_dir.clone(),
                        task.video_quality.clone(),
                        task.max_speed_mbps,
                        cancel.clone(),
                        move |p| {
                            let m = m.clone();
                            tokio::spawn(async move {
                                m.update_task(id, |t| {
                                    if let Some(n) = p.name {
                                        t.name = n;
                                    }
                                    t.total_bytes = Some(100);
                                    t.downloaded_bytes = p.percent.round() as u64;
                                    if p.speed_bps > 0 {
                                        t.download_speed_bps = p.speed_bps;
                                    }
                                    t.peers_or_connections = 8;
                                    t.eta_seconds = p.eta_seconds;
                                    t.updated_at = Utc::now();
                                })
                                .await;
                            });
                        },
                    )
                    .await;
                    match res {
                        Ok(path) => {
                            if let Some(p) = path {
                                mgr.update_task(id, |t| t.output_path = Some(p)).await;
                            }
                            Ok(())
                        }
                        Err(e) => Err(e),
                    }
                }
                Protocol::Magnet | Protocol::TorrentFile | Protocol::TorrentUrl => {
                    let selected: Option<Vec<usize>> = if task.files.is_empty() {
                        None
                    } else {
                        Some(
                            task.files
                                .iter()
                                .filter(|f| f.selected)
                                .map(|f| f.index)
                                .collect(),
                        )
                    };
                    let m = mgr.clone();
                    let res = torrent::download_torrent(
                        task.url.clone(),
                        task.dest_dir.clone(),
                        selected,
                        cancel.clone(),
                        move |p| {
                            let m = m.clone();
                            tokio::spawn(async move {
                                m.update_task(id, |t| {
                                    t.name = p.name;
                                    t.total_bytes = Some(p.total_bytes);
                                    t.downloaded_bytes = p.downloaded_bytes;
                                    t.download_speed_bps = p.download_speed_bps;
                                    t.upload_speed_bps = p.upload_speed_bps;
                                    t.peers_or_connections = p.peers;
                                    if !p.files.is_empty() {
                                        t.files = p.files;
                                    }
                                    t.updated_at = Utc::now();
                                })
                                .await;
                            });
                        },
                    )
                    .await;
                    res.map(|_| ())
                }
            };

            mgr.inner.cancels.write().await.remove(&id);

            if cancel.is_cancelled() {
                mgr.update_task(id, |t| {
                    if !matches!(t.status, DownloadStatus::Completed) {
                        t.status = DownloadStatus::Paused;
                        t.download_speed_bps = 0;
                    }
                    t.updated_at = Utc::now();
                })
                .await;
            } else {
                match result {
                    Ok(()) => {
                        mgr.update_task(id, |t| {
                            t.status = DownloadStatus::Completed;
                            t.download_speed_bps = 0;
                            t.eta_seconds = Some(0);
                            if let Some(total) = t.total_bytes {
                                t.downloaded_bytes = total;
                            }
                            t.updated_at = Utc::now();
                        })
                        .await;
                    }
                    Err(err) => {
                        mgr.update_task(id, |t| {
                            t.status = DownloadStatus::Failed {
                                error: err.to_string(),
                            };
                            t.download_speed_bps = 0;
                            t.updated_at = Utc::now();
                        })
                        .await;
                    }
                }
            }
            mgr.persist().await;
        });
    }

    async fn update_task<F>(&self, id: TaskId, f: F)
    where
        F: FnOnce(&mut DownloadTask),
    {
        let updated = {
            let mut guard = self.inner.tasks.write().await;
            if let Some(task) = guard.get_mut(&id) {
                f(task);
                Some(task.clone())
            } else {
                None
            }
        };
        if let Some(task) = updated {
            let _ = self.inner.events.send(ManagerEvent::TaskUpdated { task });
        }
    }

    async fn persist(&self) {
        let snap: Vec<DownloadTask> = self.inner.tasks.read().await.values().cloned().collect();
        let _ = self.inner.store.save_atomic(&snap);
    }
}

fn calc_eta(total: Option<u64>, done: u64, speed_bps: u64) -> Option<u64> {
    let total = total?;
    if speed_bps == 0 || done >= total {
        return None;
    }
    Some((total - done) / speed_bps)
}
