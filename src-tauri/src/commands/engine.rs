use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::engine::reconcile::reconcile_paused;
use crate::engine::rpc::RpcClient;
use crate::engine::supervisor::{
    parse_aria2_version, EngineStartError, EngineStatus, EngineSupervisor,
};
use crate::state::AppState;

pub async fn start_engine(app: AppHandle) -> EngineStatus {
    let start_gate = app.state::<AppState>().engine_start.clone();
    let _start_guard = start_gate.lock().await;
    stop_engine(&app).await;
    set_status(&app, EngineStatus::starting());

    let (settings, paths) = {
        let state = app.state::<AppState>();
        (state.settings.get(), state.paths.clone())
    };

    let status = match EngineSupervisor::start(&app, &settings, &paths).await {
        Ok(supervisor) => {
            let status = supervisor.status();
            let client = supervisor.client();
            if let Ok(mut engine) = app.state::<AppState>().engine.lock() {
                *engine = Some(supervisor);
            }
            reconcile_paused_urls(&app, &client).await;
            status
        }
        Err(EngineStartError::Missing) => EngineStatus::missing(),
        Err(EngineStartError::Failed(message)) => EngineStatus::error(message),
    };

    set_status(&app, status.clone());
    status
}

pub async fn stop_engine(app: &AppHandle) {
    let supervisor = app
        .state::<AppState>()
        .engine
        .lock()
        .ok()
        .and_then(|mut engine| engine.take());

    if let Some(mut supervisor) = supervisor {
        supervisor.shutdown().await;
    }
}

async fn reconcile_paused_urls(app: &AppHandle, client: &RpcClient) {
    let paused = app
        .state::<AppState>()
        .queue
        .lock()
        .map(|queue| queue.paused_urls.clone())
        .unwrap_or_default();
    if paused.is_empty() {
        return;
    }

    let mut statuses = match client.tell_active().await {
        Ok(statuses) => statuses,
        Err(_) => return,
    };
    if let Ok(waiting) = client.tell_waiting(0, 1000).await {
        statuses.extend(waiting);
    }

    for gid in reconcile_paused(&paused, &statuses) {
        let _ = client.pause(&gid).await;
    }
}

fn set_status(app: &AppHandle, status: EngineStatus) {
    if let Ok(mut current) = app.state::<AppState>().engine_status.lock() {
        *current = status.clone();
    }
    let _ = app.emit("engine://status", status);
}

#[tauri::command]
pub fn engine_status(app: AppHandle) -> EngineStatus {
    app.state::<AppState>()
        .engine_status
        .lock()
        .map(|status| status.clone())
        .unwrap_or_else(|_| EngineStatus::error("engine status is unavailable"))
}

#[tauri::command]
pub async fn engine_restart(app: AppHandle) -> EngineStatus {
    start_engine(app).await
}

#[tauri::command]
pub async fn engine_pick_path(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.display().to_string())
}

#[tauri::command]
pub async fn engine_set_path(app: AppHandle, path: String) -> Result<EngineStatus, String> {
    let path = validate_aria2_path(Path::new(&path))?;
    let output = Command::new(&path)
        .arg("--version")
        .output()
        .map_err(|error| format!("could not run that file: {error}"))?;
    if !output.status.success() {
        return Err("that file did not run successfully".into());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    if parse_aria2_version(&text).is_none() {
        return Err("that file is not aria2 1.3x".into());
    }

    {
        let state = app.state::<AppState>();
        let mut settings = state.settings.get();
        settings.aria2_path = Some(path);
        state
            .settings
            .update(settings)
            .map_err(|error| error.to_string())?;
    }

    Ok(start_engine(app).await)
}

fn validate_aria2_path(path: &Path) -> Result<PathBuf, String> {
    if !path.is_file() {
        return Err("choose an aria2c executable file, not a folder".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let executable = std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
        if !executable {
            return Err("that file is not executable".into());
        }
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod path_tests {
    use super::validate_aria2_path;

    #[test]
    fn rejects_directories_and_missing_files() {
        assert!(validate_aria2_path(std::path::Path::new("/tmp")).is_err());
        assert!(validate_aria2_path(std::path::Path::new("/tmp/cqf-no-such-aria2")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_files_that_are_not_executable() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("aria2c");
        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(validate_aria2_path(&path).is_err());

        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(validate_aria2_path(&path).is_ok());
    }
}
