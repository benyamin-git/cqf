use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

use super::atomic::write_atomic;

pub const HISTORY_CAP: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HistoryStatus {
    Complete,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub dir: String,
    pub total_bytes: u64,
    pub finished_at: u64,
    pub status: HistoryStatus,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct History {
    pub items: Vec<HistoryItem>,
}

impl History {
    pub fn push(&mut self, item: HistoryItem) {
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|existing| existing.id == item.id)
        {
            *existing = item;
            return;
        }

        self.items.push(item);
        if self.items.len() > HISTORY_CAP {
            let excess = self.items.len() - HISTORY_CAP;
            self.items.drain(0..excess);
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn contains(&self, id: &str) -> bool {
        self.items.iter().any(|item| item.id == id)
    }

    pub fn find(&self, id: &str) -> Option<&HistoryItem> {
        self.items.iter().find(|item| item.id == id)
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

    fn item(index: usize) -> HistoryItem {
        HistoryItem {
            id: format!("gid-{index}"),
            url: format!("https://example.com/{index}"),
            filename: format!("file-{index}.bin"),
            dir: "/tmp".into(),
            total_bytes: index as u64,
            finished_at: index as u64,
            status: HistoryStatus::Complete,
            error: None,
        }
    }

    #[test]
    fn keeps_exactly_the_newest_hundred() {
        let mut history = History::default();
        for index in 0..101 {
            history.push(item(index));
        }

        assert_eq!(history.items.len(), HISTORY_CAP);
        assert!(!history.contains("gid-0"));
        assert!(history.contains("gid-100"));
    }

    #[test]
    fn updates_an_existing_gid_instead_of_duplicating_it() {
        let mut history = History::default();
        history.push(item(1));

        let mut replacement = item(1);
        replacement.status = HistoryStatus::Error;
        replacement.error = Some("disk full".into());
        history.push(replacement);

        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].status, HistoryStatus::Error);
        assert_eq!(history.items[0].error.as_deref(), Some("disk full"));
    }

    #[test]
    fn clears_and_round_trips() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("history.json");
        let mut history = History::default();
        history.push(item(1));

        history.save(&path).unwrap();
        assert_eq!(History::load(&path), history);

        history.clear();
        assert!(history.items.is_empty());
    }

    #[test]
    fn corrupt_file_recovers_to_empty() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("history.json");
        std::fs::write(&path, "{\"items\":").unwrap();

        assert!(History::load(&path).items.is_empty());
    }
}
