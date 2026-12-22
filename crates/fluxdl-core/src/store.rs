use crate::types::DownloadTask;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub struct StateStore {
    path: PathBuf,
}

impl StateStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Vec<DownloadTask>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(&self.path)
            .with_context(|| format!("failed reading state file {}", self.path.display()))?;
        let tasks: Vec<DownloadTask> = serde_json::from_str(&raw)
            .with_context(|| format!("corrupted JSON in {}", self.path.display()))?;
        Ok(tasks)
    }

    pub fn save_atomic(&self, tasks: &[DownloadTask]) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let payload = serde_json::to_vec_pretty(tasks)?;
        std::fs::write(&tmp, payload)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Protocol;

    #[test]
    fn round_trips_atomic_json_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = StateStore::new(dir.path().join("state.json"));
        assert!(store.load().unwrap().is_empty());

        let task = DownloadTask::new(
            "https://example.com/file.bin".into(),
            Protocol::Http,
            dir.path().to_path_buf(),
        );
        store.save_atomic(&[task.clone()]).unwrap();

        let loaded = store.load().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, task.id);
        assert_eq!(loaded[0].url, task.url);
    }
}
