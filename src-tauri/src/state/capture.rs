use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::capture::normalize_http_url;
use crate::error::AppResult;

use super::atomic::write_atomic;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureSource {
    Clipboard,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureItem {
    pub id: String,
    pub url: String,
    pub source: CaptureSource,
    pub added_at: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CaptureSession {
    pub items: Vec<CaptureItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureState {
    pub armed: bool,
    pub items: Vec<CaptureItem>,
    pub invalid_ids: Vec<String>,
}

impl CaptureState {
    pub fn new(armed: bool, session: &CaptureSession) -> Self {
        Self {
            armed,
            items: session.items.clone(),
            invalid_ids: session.invalid_ids(),
        }
    }
}

pub struct CaptureRuntime {
    pub session: Mutex<CaptureSession>,
    pub path: PathBuf,
    pub armed: AtomicBool,
}

impl CaptureRuntime {
    pub fn new(session: CaptureSession, path: PathBuf) -> Self {
        Self {
            session: Mutex::new(session),
            path,
            armed: AtomicBool::new(false),
        }
    }

    pub fn snapshot(&self) -> CaptureSession {
        self.session
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn set_armed(&self, armed: bool) {
        self.armed.store(armed, Ordering::Relaxed);
    }

    pub fn is_armed(&self) -> bool {
        self.armed.load(Ordering::Relaxed)
    }

    pub fn save(&self) -> AppResult<()> {
        self.snapshot().save(&self.path)
    }
}

impl CaptureSession {
    pub fn add_urls(&mut self, urls: &[String], source: CaptureSource) -> usize {
        let mut existing: HashSet<String> = self
            .items
            .iter()
            .filter_map(|item| normalize_http_url(&item.url).ok())
            .collect();
        let mut added = 0;

        for raw in urls {
            if let Ok(url) = normalize_http_url(raw) {
                if existing.insert(url.clone()) {
                    self.items.push(CaptureItem {
                        id: Uuid::new_v4().to_string(),
                        url,
                        source,
                        added_at: now_ms(),
                    });
                    added += 1;
                }
            }
        }

        added
    }

    pub fn update_url(&mut self, id: &str, url: &str) -> Result<(), String> {
        let normalized = normalize_http_url(url).map_err(|error| error.to_string())?;

        let duplicate = self.items.iter().any(|item| {
            item.id != id
                && normalize_http_url(&item.url)
                    .map(|existing| existing == normalized)
                    .unwrap_or(false)
        });

        if duplicate {
            return Err("this link is already in the capture list".into());
        }

        let item = self
            .items
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or_else(|| "capture item was not found".to_string())?;

        item.url = normalized;
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.id != id);
        self.items.len() != before
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn invalid_ids(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut invalid = Vec::new();

        for item in &self.items {
            match normalize_http_url(&item.url) {
                Ok(url) => {
                    if !seen.insert(url) {
                        invalid.push(item.id.clone());
                    }
                }
                Err(_) => invalid.push(item.id.clone()),
            }
        }

        invalid
    }

    pub fn urls(&self) -> Vec<String> {
        self.items.iter().map(|item| item.url.clone()).collect()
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

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    fn session() -> CaptureSession {
        CaptureSession::default()
    }

    #[test]
    fn adds_urls_and_skips_duplicates() {
        let mut session = session();
        let added = session.add_urls(
            &[
                "https://EXAMPLE.com/a#frag".into(),
                "https://example.com/a".into(),
                "https://example.com/b".into(),
                "not-a-url".into(),
            ],
            CaptureSource::Clipboard,
        );

        assert_eq!(added, 2);
        assert_eq!(session.items.len(), 2);
        assert_eq!(session.items[0].url, "https://example.com/a");
        assert_eq!(session.items[1].url, "https://example.com/b");
        assert_eq!(session.items[0].source, CaptureSource::Clipboard);
    }

    #[test]
    fn updates_to_invalid_or_duplicate_urls_is_rejected() {
        let mut session = session();
        session.add_urls(
            &[
                "https://example.com/a".into(),
                "https://example.com/b".into(),
            ],
            CaptureSource::Manual,
        );
        let id = session.items[0].id.clone();

        assert!(session.update_url(&id, "ftp://example.com/a").is_err());
        assert!(session.update_url(&id, "https://example.com/b").is_err());
        assert!(session.update_url(&id, "https://example.com/c").is_ok());
        assert_eq!(session.items[0].url, "https://example.com/c");
        assert!(session
            .update_url("missing", "https://example.com/d")
            .is_err());
    }

    #[test]
    fn removes_and_clears_items() {
        let mut session = session();
        session.add_urls(
            &[
                "https://example.com/a".into(),
                "https://example.com/b".into(),
            ],
            CaptureSource::Clipboard,
        );
        let id = session.items[0].id.clone();

        assert!(session.remove(&id));
        assert_eq!(session.items.len(), 1);
        assert!(!session.remove(&id));
        session.clear();
        assert!(session.items.is_empty());
    }

    #[test]
    fn state_payload_matches_the_frontend_contract() {
        let mut session = session();
        session.add_urls(&["https://example.com/a".into()], CaptureSource::Clipboard);
        session.items.push(CaptureItem {
            id: "bad".into(),
            url: "ftp://invalid".into(),
            source: CaptureSource::Clipboard,
            added_at: 1,
        });

        let value = serde_json::to_value(CaptureState::new(true, &session)).unwrap();

        assert_eq!(value["armed"], true);
        assert_eq!(value["items"].as_array().unwrap().len(), 2);
        assert_eq!(value["invalidIds"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn flags_invalid_and_duplicate_rows() {
        let session = CaptureSession {
            items: vec![
                CaptureItem {
                    id: "one".into(),
                    url: "https://example.com/a".into(),
                    source: CaptureSource::Clipboard,
                    added_at: 1,
                },
                CaptureItem {
                    id: "two".into(),
                    url: "ftp://example.com/a".into(),
                    source: CaptureSource::Clipboard,
                    added_at: 2,
                },
                CaptureItem {
                    id: "three".into(),
                    url: "https://EXAMPLE.com/a".into(),
                    source: CaptureSource::Clipboard,
                    added_at: 3,
                },
            ],
        };

        assert_eq!(session.invalid_ids(), vec!["two", "three"]);
    }

    #[test]
    fn corrupt_file_recovers_to_empty() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("capture.json");
        fs::write(&path, "{nope").unwrap();

        assert!(CaptureSession::load(&path).items.is_empty());
    }

    #[test]
    fn round_trips_and_saves_atomically() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("capture.json");
        let mut session = session();
        session.add_urls(&["https://example.com/a".into()], CaptureSource::Manual);

        session.save(&path).unwrap();
        let loaded = CaptureSession::load(&path);

        assert_eq!(loaded, session);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn timestamps_are_nonzero() {
        assert!(now_ms() > 0);
    }
}
