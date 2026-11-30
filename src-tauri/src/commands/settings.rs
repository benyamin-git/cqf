use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::state::settings::Settings;
use crate::state::AppState;

#[tauri::command]
pub fn settings_get(app: AppHandle) -> Settings {
    app.state::<AppState>().settings.get()
}

#[tauri::command]
pub fn settings_update(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    app.state::<AppState>()
        .settings
        .update(settings)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn pick_download_folder(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.display().to_string())
}
