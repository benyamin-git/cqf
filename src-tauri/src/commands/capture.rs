use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::capture::extract_http_urls;
use crate::capture::normalize_http_url;
use crate::capture::watcher::CaptureWatcher;
use crate::commands::queue::{start_batch, BatchPayload};
use crate::state::capture::{CaptureSession, CaptureSource};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureState {
    pub armed: bool,
    pub items: Vec<crate::state::capture::CaptureItem>,
    pub invalid_ids: Vec<String>,
}

fn current_state(app: &AppHandle) -> CaptureState {
    let state = app.state::<AppState>();
    let session = state.capture.snapshot();
    CaptureState {
        armed: state.capture.is_armed(),
        invalid_ids: session.invalid_ids(),
        items: session.items,
    }
}

fn emit_state(app: &AppHandle, session: &CaptureSession) {
    let state = app.state::<AppState>();
    let payload = CaptureState {
        armed: state.capture.is_armed(),
        items: session.items.clone(),
        invalid_ids: session.invalid_ids(),
    };
    let _ = app.emit("capture://changed", payload);
}

fn save_and_emit(app: &AppHandle, session: &CaptureSession) -> Result<(), String> {
    session
        .save(&app.state::<AppState>().capture.path)
        .map_err(|error| error.to_string())?;
    emit_state(app, session);
    Ok(())
}

#[tauri::command]
pub fn capture_arm(app: AppHandle) -> Result<CaptureState, String> {
    {
        let state = app.state::<AppState>();
        let mut watcher = state
            .watcher
            .lock()
            .map_err(|_| "capture watcher is unavailable".to_string())?;
        if watcher.is_none() {
            *watcher = Some(CaptureWatcher::start(app.clone()));
        }
        state.capture.set_armed(true);
    }

    let state = current_state(&app);
    let _ = app.emit("capture://changed", state.clone());
    Ok(state)
}

#[tauri::command]
pub fn capture_disarm(app: AppHandle) -> Result<CaptureState, String> {
    let watcher = {
        let state = app.state::<AppState>();
        state.capture.set_armed(false);
        let mut watcher = state
            .watcher
            .lock()
            .map_err(|_| "capture watcher is unavailable".to_string())?;
        watcher.take()
    };

    if let Some(watcher) = watcher {
        watcher.stop();
    }

    let state = current_state(&app);
    let _ = app.emit("capture://changed", state.clone());
    Ok(state)
}

#[tauri::command]
pub fn capture_state(app: AppHandle) -> CaptureState {
    current_state(&app)
}

#[tauri::command]
pub fn capture_add_text(app: AppHandle, text: String) -> Result<CaptureState, String> {
    let urls = extract_http_urls(&text);
    let (session, added) = {
        let state = app.state::<AppState>();
        let mut session = state
            .capture
            .session
            .lock()
            .map_err(|_| "capture list is unavailable".to_string())?;
        let added = session.add_urls(&urls, CaptureSource::Manual);
        (session.clone(), added)
    };

    if added > 0 {
        save_and_emit(&app, &session)?;
    }

    Ok(current_state(&app))
}

#[tauri::command]
pub fn capture_update_url(
    app: AppHandle,
    id: String,
    url: String,
) -> Result<CaptureState, String> {
    let session = {
        let state = app.state::<AppState>();
        let mut session = state
            .capture
            .session
            .lock()
            .map_err(|_| "capture list is unavailable".to_string())?;
        session.update_url(&id, &url)?;
        session.clone()
    };

    save_and_emit(&app, &session)?;
    Ok(current_state(&app))
}

#[tauri::command]
pub fn capture_remove(app: AppHandle, id: String) -> Result<CaptureState, String> {
    let session = {
        let state = app.state::<AppState>();
        let mut session = state
            .capture
            .session
            .lock()
            .map_err(|_| "capture list is unavailable".to_string())?;
        session.remove(&id);
        session.clone()
    };

    save_and_emit(&app, &session)?;
    Ok(current_state(&app))
}

#[tauri::command]
pub fn capture_clear(app: AppHandle) -> Result<CaptureState, String> {
    let session = {
        let state = app.state::<AppState>();
        let mut session = state
            .capture
            .session
            .lock()
            .map_err(|_| "capture list is unavailable".to_string())?;
        session.clear();
        session.clone()
    };

    save_and_emit(&app, &session)?;
    Ok(current_state(&app))
}

#[tauri::command]
pub fn open_external_url(app: AppHandle, url: String) -> Result<(), String> {
    let normalized = normalize_http_url(&url).map_err(|error| error.to_string())?;
    app.opener()
        .open_url(normalized, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn capture_accept(app: AppHandle, payload: BatchPayload) -> Result<(), String> {
    let items = app.state::<AppState>().capture.snapshot().items;
    start_batch(&app, &items, &payload).await?;

    {
        let state = app.state::<AppState>();
        let mut settings = state.settings.get();
        if payload.apply_defaults(&mut settings) {
            state
                .settings
                .update(settings)
                .map_err(|error| error.to_string())?;
        }
    }

    let session = {
        let state = app.state::<AppState>();
        let mut session = state
            .capture
            .session
            .lock()
            .map_err(|_| "capture list is unavailable".to_string())?;
        session.clear();
        session.clone()
    };

    save_and_emit(&app, &session)?;
    Ok(())
}
