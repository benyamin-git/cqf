use tauri::{AppHandle, Emitter, Manager};

use crate::engine::reconcile::reconcile_paused;
use crate::engine::rpc::RpcClient;
use crate::engine::supervisor::{EngineStartError, EngineStatus, EngineSupervisor};
use crate::state::AppState;

pub async fn start_engine(app: AppHandle) -> EngineStatus {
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
