pub mod atomic;
pub mod capture;
pub mod history;
pub mod queue;
pub mod settings;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tauri::Manager;

use crate::capture::watcher::WatcherHandle;
use crate::engine::supervisor::{EngineStatus, EngineSupervisor};
use crate::error::AppResult;

use self::capture::{CaptureRuntime, CaptureSession};
use self::history::History;
use self::queue::QueueState;
use self::settings::{SettingsState, SettingsStore};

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

pub struct AppState {
    pub paths: AppPaths,
    pub settings: SettingsState,
    pub capture: Arc<CaptureRuntime>,
    pub queue: Mutex<QueueState>,
    pub history: Mutex<History>,
    pub watcher: Mutex<Option<WatcherHandle>>,
    pub engine: Mutex<Option<EngineSupervisor>>,
    pub engine_start: Arc<tokio::sync::Mutex<()>>,
    pub engine_status: Mutex<EngineStatus>,
    pub update_available: Mutex<Option<crate::updater::UpdateAvailable>>,
}

impl AppState {
    pub fn new(paths: AppPaths, settings_store: SettingsStore) -> Self {
        let capture_session = CaptureSession::load(&paths.capture);
        let queue = QueueState::load(&paths.queue);
        let history = History::load(&paths.history);

        Self {
            settings: SettingsState::new(settings_store),
            capture: Arc::new(CaptureRuntime::new(capture_session, paths.capture.clone())),
            queue: Mutex::new(queue),
            history: Mutex::new(history),
            paths,
            watcher: Mutex::new(None),
            engine: Mutex::new(None),
            engine_start: Arc::new(tokio::sync::Mutex::new(())),
            engine_status: Mutex::new(EngineStatus::starting()),
            update_available: Mutex::new(None),
        }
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
        assert_eq!(
            paths.aria2_session,
            PathBuf::from("/data/cqf/aria2.session")
        );
        assert_eq!(paths.log, PathBuf::from("/data/cqf/aria2.log"));
    }
}
