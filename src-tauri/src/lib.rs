pub mod capture;
pub mod engine;
pub mod error;
pub mod state;

use tauri::Manager;

use crate::state::settings::{fallback_download_dir, SettingsStore};
use crate::state::{AppPaths, AppState};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let paths = AppPaths::from_app(app.handle())?;
            let download_dir = app
                .path()
                .download_dir()
                .unwrap_or_else(|_| fallback_download_dir());
            let store = SettingsStore::new(paths.settings.clone(), download_dir);
            app.manage(AppState::new(paths, store));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running CQF");
}
