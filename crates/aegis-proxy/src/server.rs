use crate::error::ProxyError;
use crate::http::{
    parse_authority, read_http_head, resolve_http_target, rewrite_outbound_headers,
    serialize_request, write_connect_ok, write_error, write_redirect,
};
use crate::transport::TransportRouter;
use aegis_network::NetworkError;
use fluxdl_shields::{clean_tracking_params, upgrade_to_https, ShieldsEngine};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{copy_bidirectional, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{watch, RwLock, Semaphore};
use tracing::{debug, info, warn};

#[derive(Debug, Clone)]
pub struct ProxyConfig {
    pub bind_addr: SocketAddr,
    pub max_connections: usize,
    pub header_timeout: Duration,
    pub connect_timeout: Duration,
    pub inject_privacy_headers: bool,
    pub https_upgrade: bool,
    pub block_ads: bool,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            max_connections: 256,
            header_timeout: Duration::from_secs(15),
            connect_timeout: Duration::from_secs(15),
            inject_privacy_headers: true,
            https_upgrade: true,
            block_ads: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProxyStatsSnapshot {
    pub active_connections: u64,
    pub total_requests: u64,
    pub allowed_requests: u64,
    pub blocked_requests: u64,
    pub redirected_requests: u64,
    pub connect_tunnels: u64,
    pub kill_switch_blocks: u64,
    pub onion_blocks: u64,
    pub error_count: u64,
}

#[derive(Default)]
struct ProxyStats {
    active_connections: AtomicU64,
    total_requests: AtomicU64,
    allowed_requests: AtomicU64,
    blocked_requests: AtomicU64,
    redirected_requests: AtomicU64,
    connect_tunnels: AtomicU64,
    kill_switch_blocks: AtomicU64,
    onion_blocks: AtomicU64,
    error_count: AtomicU64,
}

impl ProxyStats {
    fn snapshot(&self) -> ProxyStatsSnapshot {
        ProxyStatsSnapshot {
            active_connections: self.active_connections.load(Ordering::Relaxed),
            total_requests: self.total_requests.load(Ordering::Relaxed),
            allowed_requests: self.allowed_requests.load(Ordering::Relaxed),
            blocked_requests: self.blocked_requests.load(Ordering::Relaxed),
            redirected_requests: self.redirected_requests.load(Ordering::Relaxed),
            connect_tunnels: self.connect_tunnels.load(Ordering::Relaxed),
            kill_switch_blocks: self.kill_switch_blocks.load(Ordering::Relaxed),
            onion_blocks: self.onion_blocks.load(Ordering::Relaxed),
            error_count: self.error_count.load(Ordering::Relaxed),
        }
    }
}

#[derive(Clone)]
pub struct ProxyHandle {
    addr: SocketAddr,
    router: TransportRouter,
    stats: Arc<ProxyStats>,
    shutdown_tx: watch::Sender<bool>,
}

impl ProxyHandle {
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    pub fn router(&self) -> &TransportRouter {
        &self.router
    }

    pub fn stats(&self) -> ProxyStatsSnapshot {
        self.stats.snapshot()
    }

    pub fn shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
    }
}

struct ServerCtx {
    cfg: ProxyConfig,
    router: TransportRouter,
    shields: Arc<RwLock<ShieldsEngine>>,
    stats: Arc<ProxyStats>,
}

pub async fn start_proxy(
    cfg: ProxyConfig,
    router: TransportRouter,
    shields: Arc<RwLock<ShieldsEngine>>,
) -> Result<ProxyHandle, ProxyError> {
    if !cfg.bind_addr.ip().is_loopback() {
        warn!(addr = %cfg.bind_addr, "binding aegis-proxy to a non-loopback address");
    }

    let listener = TcpListener::bind(cfg.bind_addr).await?;
    let local_addr = listener.local_addr()?;
    info!(addr = %local_addr, "aegis-proxy listening");

    let stats = Arc::new(ProxyStats::default());
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let sem = Arc::new(Semaphore::new(cfg.max_connections.max(1)));

    let ctx = Arc::new(ServerCtx {
        cfg,
        router: router.clone(),
        shields,
        stats: Arc::clone(&stats),
    });

    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        info!("aegis-proxy shutting down");
                        break;
                    }
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((stream, _peer)) => {
                            let Ok(permit) = sem.clone().try_acquire_owned() else {
                                ctx.stats.error_count.fetch_add(1, Ordering::Relaxed);
                                continue;
                            };
                            let ctx = Arc::clone(&ctx);
                            tokio::spawn(async move {
                                let _permit = permit;
                                ctx.stats.active_connections.fetch_add(1, Ordering::Relaxed);
                                if let Err(err) = handle_client(stream, ctx.clone()).await {
                                    debug!(error = %err, "proxy client finished with error");
                                }
                                ctx.stats.active_connections.fetch_sub(1, Ordering::Relaxed);
                            });
                        }
                        Err(e) => {
                            warn!(error = %e, "proxy accept failed");
                        }
                    }
                }
            }
        }
    });

    Ok(ProxyHandle {
        addr: local_addr,
        router,
        stats,
        shutdown_tx,
    })
}

async fn handle_client(mut client: TcpStream, ctx: Arc<ServerCtx>) -> Result<(), ProxyError> {
    let _ = client.set_nodelay(true);
    let parsed = match tokio::time::timeout(ctx.cfg.header_timeout, read_http_head(&mut client)).await
    {
        Ok(Ok(Some(v))) => v,
        Ok(Ok(None)) => return Ok(()),
        Ok(Err(e)) => {
            ctx.stats.error_count.fetch_add(1, Ordering::Relaxed);
            let _ = write_error(&mut client, &e).await;
            return Err(e);
        }
        Err(_) => {
            ctx.stats.error_count.fetch_add(1, Ordering::Relaxed);
            let e = ProxyError::GatewayTimeout;
            let _ = write_error(&mut client, &e).await;
            return Err(e);
        }
    };

    let (req, leftover) = parsed;
    ctx.stats.total_requests.fetch_add(1, Ordering::Relaxed);

    if req.method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = match parse_authority(&req.target, 443) {
            Ok(hp) => hp,
            Err(e) => {
                ctx.stats.error_count.fetch_add(1, Ordering::Relaxed);
                let _ = write_error(&mut client, &e).await;
                return Err(e);
            }
        };

        // Block known ad/tracker domains even on encrypted CONNECT requests.
        if ctx.cfg.block_ads {
            let synth = format!("https://{host}:{port}/");
            let blocked = ctx
                .shields
                .read()
                .await
                .should_block(&synth, &synth, "document");
            if blocked {
                ctx.stats.blocked_requests.fetch_add(1, Ordering::Relaxed);
                let e = ProxyError::Forbidden(format!("blocked by Shields: {host}"));
                let _ = write_error(&mut client, &e).await;
                return Err(e);
            }
        }

        let (mut upstream, _dec) = match ctx
            .router
            .connect_authorized(&host, port, Some(&host), ctx.cfg.connect_timeout)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                record_auth_error(&ctx.stats, &e);
                let _ = write_error(&mut client, &e).await;
                return Err(e);
            }
        };

        ctx.stats.allowed_requests.fetch_add(1, Ordering::Relaxed);
        ctx.stats.connect_tunnels.fetch_add(1, Ordering::Relaxed);
        write_connect_ok(&mut client).await?;
        if !leftover.is_empty() {
            upstream.write_all(&leftover).await?;
        }
        let _ = copy_bidirectional(&mut client, &mut upstream).await;
        return Ok(());
    }

    // Plain HTTP request proxying
    let (host, port, origin_path, full_url) = match resolve_http_target(&req) {
        Ok(v) => v,
        Err(e) => {
            ctx.stats.error_count.fetch_add(1, Ordering::Relaxed);
            let _ = write_error(&mut client, &e).await;
            return Err(e);
        }
    };

    // Enforce network policy (.onion guard & fail-closed kill-switch) before any redirect/block logic.
    if let Err(net_err) = ctx.router.network().read().await.authorize(&host, Some(&host)) {
        let e = ProxyError::from(net_err);
        record_auth_error(&ctx.stats, &e);
        let _ = write_error(&mut client, &e).await;
        return Err(e);
    }

    if ctx.cfg.block_ads {
        let blocked = ctx
            .shields
            .read()
            .await
            .should_block(&full_url, &full_url, "document");
        if blocked {
            ctx.stats.blocked_requests.fetch_add(1, Ordering::Relaxed);
            let e = ProxyError::Forbidden(format!("blocked by Shields: {host}"));
            let _ = write_error(&mut client, &e).await;
            return Err(e);
        }
    }

    // Strip tracking params and optionally upgrade public HTTP -> HTTPS (exempting .onion & localhost).
    let (cleaned, stripped) = clean_tracking_params(&full_url);
    let empty_allowlist = HashSet::new();
    let (upgraded_url, did_upgrade) = if ctx.cfg.https_upgrade {
        upgrade_to_https(&cleaned, &empty_allowlist)
    } else {
        (cleaned, false)
    };
    if did_upgrade || stripped > 0 {
        ctx.stats.redirected_requests.fetch_add(1, Ordering::Relaxed);
        write_redirect(&mut client, &upgraded_url).await?;
        return Ok(());
    }

    let (mut upstream, _dec) = match ctx
        .router
        .connect_authorized(&host, port, Some(&host), ctx.cfg.connect_timeout)
        .await
    {
        Ok(v) => v,
        Err(e) => {
            record_auth_error(&ctx.stats, &e);
            let _ = write_error(&mut client, &e).await;
            return Err(e);
        }
    };

    ctx.stats.allowed_requests.fetch_add(1, Ordering::Relaxed);
    let out_headers = rewrite_outbound_headers(&req.headers, ctx.cfg.inject_privacy_headers);
    let serialized = serialize_request(&req.method, &origin_path, &out_headers);
    upstream.write_all(&serialized).await?;
    if !leftover.is_empty() {
        upstream.write_all(&leftover).await?;
    }
    upstream.flush().await?;
    let _ = copy_bidirectional(&mut client, &mut upstream).await;
    Ok(())
}

fn record_auth_error(stats: &ProxyStats, err: &ProxyError) {
    let msg = err.to_string();
    if msg.contains(&NetworkError::OnionLeakBlocked.to_string()) {
        stats.onion_blocks.fetch_add(1, Ordering::Relaxed);
        stats.blocked_requests.fetch_add(1, Ordering::Relaxed);
    } else if msg.contains("kill-switch") {
        stats.kill_switch_blocks.fetch_add(1, Ordering::Relaxed);
        stats.blocked_requests.fetch_add(1, Ordering::Relaxed);
    } else {
        stats.error_count.fetch_add(1, Ordering::Relaxed);
    }
}
