pub mod atomic;
pub mod capture;
pub mod history;
pub mod queue;
pub mod settings;

use std::path::PathBuf;

use tauri::Manager;

use crate::error::AppResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub settings: PathBuf,
    pub capture: PathBuf,
    pub queue: PathBuf,
    pub history: PathBuf,
    pub aria2_session: PathBuf,
    pub log: PathBuf,
}

impl AppPaths {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            settings: data_dir.join("settings.json"),
            capture: data_dir.join("capture.json"),
            queue: data_dir.join("queue.json"),
            history: data_dir.join("history.json"),
            aria2_session: data_dir.join("aria2.session"),
            log: data_dir.join("aria2.log"),
            data_dir,
        }
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)
    }

    pub fn from_app(app: &tauri::AppHandle) -> AppResult<Self> {
        let data_dir = app.path().app_data_dir()?;
        let paths = Self::new(data_dir);
        paths.ensure()?;
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_live_under_data_dir() {
        let paths = AppPaths::new(PathBuf::from("/data/cqf"));

        assert_eq!(paths.settings, PathBuf::from("/data/cqf/settings.json"));
        assert_eq!(paths.capture, PathBuf::from("/data/cqf/capture.json"));
        assert_eq!(paths.queue, PathBuf::from("/data/cqf/queue.json"));
        assert_eq!(paths.history, PathBuf::from("/data/cqf/history.json"));
        assert_eq!(paths.aria2_session, PathBuf::from("/data/cqf/aria2.session"));
        assert_eq!(paths.log, PathBuf::from("/data/cqf/aria2.log"));
    }
}
