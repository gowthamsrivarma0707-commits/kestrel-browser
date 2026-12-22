pub mod backends;
pub mod classifier;
pub mod config;
pub mod manager;
pub mod store;
pub mod types;

pub use classifier::classify_link;
pub use config::AppConfig;
pub use manager::DownloadManager;
pub use types::{AddLinkRequest, AddMode, DownloadStatus, DownloadTask, ManagerEvent, Protocol, TaskId};
