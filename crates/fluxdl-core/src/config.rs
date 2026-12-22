use anyhow::{Context, Result};
use directories::{ProjectDirs, UserDirs};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub port: u16,
    pub download_dir: PathBuf,
    pub max_http_connections: usize,
    pub max_concurrent_downloads: usize,
    pub auth_token: String,
    pub sparse_files: bool,
    pub block_ads_default: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        let download_dir = UserDirs::new()
            .and_then(|u| u.download_dir().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("./downloads"));

        Self {
            port: 7878,
            download_dir,
            max_http_connections: 16,
            max_concurrent_downloads: 4,
            auth_token: generate_token(),
            sparse_files: true,
            block_ads_default: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Result<PathBuf> {
        let proj = ProjectDirs::from("com", "fluxdl", "fluxdl")
            .context("could not resolve XDG/platform config directory")?;
        Ok(proj.config_dir().join("config.toml"))
    }

    pub fn data_dir() -> Result<PathBuf> {
        let proj = ProjectDirs::from("com", "fluxdl", "fluxdl")
            .context("could not resolve XDG/platform data directory")?;
        Ok(proj.data_dir().to_path_buf())
    }

    pub fn cache_dir() -> Result<PathBuf> {
        let proj = ProjectDirs::from("com", "fluxdl", "fluxdl")
            .context("could not resolve XDG/platform cache directory")?;
        Ok(proj.cache_dir().to_path_buf())
    }

    pub fn load_or_create() -> Result<Self> {
        let path = Self::config_path()?;
        if path.exists() {
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("failed reading {}", path.display()))?;
            let cfg: Self = toml::from_str(&content)
                .with_context(|| format!("invalid TOML in {}", path.display()))?;
            return Ok(cfg);
        }

        let cfg = Self::default();
        cfg.save()?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let body = toml::to_string_pretty(self)?;
        std::fs::write(&path, body)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}

pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}
