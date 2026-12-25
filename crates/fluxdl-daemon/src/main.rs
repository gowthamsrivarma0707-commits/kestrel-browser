mod api;
mod native_host;
mod ui;

use anyhow::Result;
use clap::{Parser, Subcommand};
use fluxdl_core::{AddLinkRequest, AddMode, AppConfig, DownloadManager};
use fluxdl_shields::{Shields, ShieldsEngine};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;

#[derive(Parser)]
#[command(name = "fluxdl", version, about = "Fast, lightweight multi-protocol downloader & privacy shields daemon")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the local downloader daemon and embedded Web UI
    Start {
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        download_dir: Option<PathBuf>,
    },
    /// Queue a link on the running daemon
    Add {
        url: String,
        #[arg(long, default_value = "auto")]
        mode: String,
    },
    /// Show tasks from the running daemon
    Status,
    /// Run Chrome Native Messaging host over stdio
    NativeHost,
    /// Install Chrome Native Messaging host manifest for an unpacked extension ID
    InstallChromeHost {
        extension_id: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cli = Cli::parse();
    match cli.command.unwrap_or(Commands::Start {
        port: None,
        download_dir: None,
    }) {
        Commands::Start { port, download_dir } => {
            let mut cfg = AppConfig::load_or_create()?;
            if let Some(p) = port {
                cfg.port = p;
            }
            if let Some(d) = download_dir {
                cfg.download_dir = d;
            }
            let data_dir = AppConfig::data_dir()?;
            let cache_dir = AppConfig::cache_dir()?;
            let state_path = data_dir.join("state.json");
            let shields_cache = cache_dir.join("adblock.bin");

            let engine = ShieldsEngine::load_or_baseline(&shields_cache);
            if !shields_cache.exists() {
                let _ = engine.save_cache(&shields_cache);
            }
            let shields = Arc::new(RwLock::new(Shields::new(engine)));

            let token = cfg.auth_token.clone();
            let port = cfg.port;
            let manager = DownloadManager::new(cfg, state_path)?;

            let app = api::build_router(api::ApiState {
                manager,
                shields,
                auth_token: token,
            });

            let addr = SocketAddr::from(([127, 0, 0, 1], port));
            let listener = TcpListener::bind(addr).await?;
            println!("FluxDL daemon listening on http://{addr}");
            axum::serve(listener, app)
                .with_graceful_shutdown(shutdown_signal())
                .await?;
        }
        Commands::Add { url, mode } => {
            let cfg = AppConfig::load_or_create()?;
            let parsed_mode = match mode.as_str() {
                "video" => AddMode::Video,
                "http" => AddMode::Http,
                "torrent" => AddMode::Torrent,
                _ => AddMode::Auto,
            };
            let client = reqwest::Client::new();
            let resp = client
                .post(format!("http://127.0.0.1:{}/api/tasks", cfg.port))
                .bearer_auth(&cfg.auth_token)
                .json(&AddLinkRequest {
                    url,
                    mode: parsed_mode,
                    dest_dir: None,
                    connections: None,
                    video_quality: None,
                    max_speed_mbps: None,
                })
                .send()
                .await?;
            println!("{}", resp.text().await?);
        }
        Commands::Status => {
            let cfg = AppConfig::load_or_create()?;
            let client = reqwest::Client::new();
            let resp = client
                .get(format!("http://127.0.0.1:{}/api/tasks", cfg.port))
                .bearer_auth(&cfg.auth_token)
                .send()
                .await?;
            println!("{}", resp.text().await?);
        }
        Commands::NativeHost => {
            native_host::run_native_host().await?;
        }
        Commands::InstallChromeHost { extension_id } => {
            let path = native_host::install_chrome_host(&extension_id)?;
            println!("Installed Chrome Native Messaging manifest: {}", path.display());
        }
    }

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
