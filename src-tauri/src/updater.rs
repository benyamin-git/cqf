use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAvailable {
    pub version: String,
    pub notes: Option<String>,
}

pub fn update_check_enabled(enabled: bool, pubkey: &str) -> bool {
    enabled && !pubkey.trim().is_empty()
}

fn updater_pubkey(app: &AppHandle) -> String {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|config| config.get("pubkey"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub async fn check_on_launch(app: &AppHandle) {
    let settings = app.state::<AppState>().settings.get();
    let pubkey = updater_pubkey(app);
    if !update_check_enabled(settings.updates_enabled, &pubkey) {
        tracing::info!("updater disabled (no pubkey or automatic checks off)");
        return;
    }

    let updater = match app.updater() {
        Ok(updater) => updater,
        Err(error) => {
            tracing::warn!(%error, "updater is unavailable");
            return;
        }
    };

    match updater.check().await {
        Ok(Some(update)) => {
            tracing::info!(version = %update.version, "update available");
            let available = UpdateAvailable {
                version: update.version,
                notes: update.body,
            };
            if let Ok(mut pending) = app.state::<AppState>().update_available.lock() {
                *pending = Some(available.clone());
            }
            let _ = app.emit("update://available", available);
        }
        Ok(None) => tracing::info!("updater is up to date"),
        Err(error) => tracing::warn!(%error, "update check failed"),
    }
}

#[tauri::command]
pub fn pending_update(app: AppHandle) -> Option<UpdateAvailable> {
    app.state::<AppState>()
        .update_available
        .lock()
        .ok()
        .and_then(|update| update.clone())
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    if updater_pubkey(&app).is_empty() {
        return Err("updates are not configured for this build".into());
    }

    let updater = app.updater().map_err(|error| error.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "CQF is already up to date".to_string())?;

    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| {
            tracing::warn!(%error, "update install failed");
            error.to_string()
        })?;

    app.restart();
}

#[cfg(test)]
mod tests {
    use super::update_check_enabled;

    #[test]
    fn updates_need_both_the_preference_and_a_pubkey() {
        assert!(!update_check_enabled(true, ""));
        assert!(!update_check_enabled(true, "   "));
        assert!(!update_check_enabled(false, "test-pubkey"));
        assert!(update_check_enabled(true, "test-pubkey"));
    }
}
