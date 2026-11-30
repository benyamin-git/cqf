use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

use super::atomic::write_atomic;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct QueueState {
    pub paused_urls: HashSet<String>,
    pub active_batch: Option<String>,
    pub batch_started_at: Option<u64>,
}

impl QueueState {
    pub fn pause(&mut self, url: &str) -> bool {
        self.paused_urls.insert(url.to_string())
    }

    pub fn resume(&mut self, url: &str) -> bool {
        self.paused_urls.remove(url)
    }

    pub fn is_paused(&self, url: &str) -> bool {
        self.paused_urls.contains(url)
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> AppResult<()> {
        let bytes = serde_json::to_vec_pretty(self)?;
        write_atomic(path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn inserts_and_removes_paused_urls() {
        let mut queue = QueueState::default();
        assert!(queue.pause("https://example.com/a"));
        assert!(!queue.pause("https://example.com/a"));
        assert!(queue.is_paused("https://example.com/a"));
        assert!(queue.resume("https://example.com/a"));
        assert!(!queue.is_paused("https://example.com/a"));
    }

    #[test]
    fn round_trips_batch_and_pauses() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("queue.json");
        let mut queue = QueueState::default();
        queue.pause("https://example.com/a");
        queue.active_batch = Some("batch-1".into());

        queue.save(&path).unwrap();

        assert_eq!(QueueState::load(&path), queue);
    }

    #[test]
    fn corrupt_file_recovers_to_default() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("queue.json");
        std::fs::write(&path, "[not an object").unwrap();

        assert_eq!(QueueState::load(&path), QueueState::default());
    }
}
