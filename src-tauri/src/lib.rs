pub mod capture;
pub mod error;
pub mod state;

use tauri::Manager;

use crate::state::settings::{SettingsState, SettingsStore};
use crate::state::AppPaths;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let paths = AppPaths::from_app(app.handle())?;
            let download_dir = app
                .path()
                .download_dir()
                .unwrap_or_else(|_| crate::state::settings::fallback_download_dir());
            let store = SettingsStore::new(paths.settings.clone(), download_dir);
            app.manage(SettingsState::new(store));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running CQF");
}
