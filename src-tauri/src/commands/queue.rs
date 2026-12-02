use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use crate::capture::normalize_http_url;
use crate::engine::options::{build_add_options, build_global_options};
use crate::engine::reconcile::status_url;
use crate::engine::rpc::RpcClient;
use crate::engine::types::{DownloadStatus, FileInfo};
use crate::engine::EngineError;
use crate::state::capture::CaptureItem;
use crate::state::history::{History, HistoryItem, HistoryStatus};
use crate::state::settings::{BatchDefaults, Settings};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchPayload {
    pub connections_per_download: u8,
    pub concurrent_downloads: u8,
    pub speed_limit_bytes_per_sec: u64,
    pub download_dir: String,
    pub save_as_defaults: bool,
}

impl BatchPayload {
    pub fn defaults(&self) -> BatchDefaults {
        BatchDefaults {
            connections_per_download: self.connections_per_download,
            concurrent_downloads: self.concurrent_downloads,
            speed_limit_bytes_per_sec: self.speed_limit_bytes_per_sec,
        }
    }

    pub fn apply_defaults(&self, settings: &mut Settings) -> bool {
        if !self.save_as_defaults {
            return false;
        }
        settings.defaults = self.defaults();
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadState {
    Active,
    Waiting,
    Paused,
    Complete,
    Error,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadView {
    pub gid: String,
    pub url: String,
    pub filename: String,
    pub dir: String,
    pub total_bytes: u64,
    pub completed_bytes: u64,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
    pub status: DownloadState,
    pub error: Option<String>,
    pub can_open: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueTotals {
    pub active: usize,
    pub waiting: usize,
    pub down_speed_bps: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSnapshot {
    pub active: Vec<DownloadView>,
    pub waiting: Vec<DownloadView>,
    pub completed: Vec<HistoryItem>,
    pub totals: QueueTotals,
}

pub fn validate_payload(payload: &BatchPayload) -> Result<(), String> {
    if !(1..=16).contains(&payload.connections_per_download) {
        return Err("connections per download must be between 1 and 16".into());
    }
    if !(1..=10).contains(&payload.concurrent_downloads) {
        return Err("concurrent downloads must be between 1 and 10".into());
    }
    let speed = payload.speed_limit_bytes_per_sec;
    if speed != 0 && !(16 * 1024..=1024 * 1024 * 1024).contains(&speed) {
        return Err("speed limit must be 0 or between 16 KiB/s and 1 GiB/s".into());
    }
    if payload.download_dir.trim().is_empty() {
        return Err("choose a download folder".into());
    }
    Ok(())
}

pub fn map_status(status: &DownloadStatus, paused_urls: &HashSet<String>) -> DownloadView {
    let url = status_url(status);
    let file = status
        .files
        .iter()
        .find(|file| file.selected)
        .or_else(|| status.files.first());
    let path = file.map(|file| file.path.clone()).unwrap_or_default();
    let path_buf = Path::new(&path);
    let filename = path_buf
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .or_else(|| {
            url.rsplit('/')
                .next()
                .filter(|name| !name.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "download".into());
    let dir = path_buf
        .parent()
        .map(|parent| parent.display().to_string())
        .unwrap_or_default();
    let total_bytes = if status.total_length > 0 {
        status.total_length
    } else {
        status.files.iter().map(|file| file.length).sum()
    };
    let completed_bytes = if status.completed_length > 0 {
        status.completed_length
    } else {
        status.files.iter().map(|file| file.completed_length).sum()
    };
    let paused = paused_urls.contains(&url);
    let state = match status.status.as_str() {
        "active" => DownloadState::Active,
        "waiting" if paused => DownloadState::Paused,
        "waiting" => DownloadState::Waiting,
        "paused" => DownloadState::Paused,
        "complete" => DownloadState::Complete,
        "error" => DownloadState::Error,
        _ => DownloadState::Removed,
    };
    let eta_secs = match state {
        DownloadState::Complete => Some(0),
        DownloadState::Active if status.download_speed > 0 && total_bytes > completed_bytes => {
            Some((total_bytes - completed_bytes).div_ceil(status.download_speed))
        }
        _ => None,
    };

    DownloadView {
        gid: status.gid.clone(),
        url,
        filename,
        dir,
        total_bytes,
        completed_bytes,
        speed_bps: status.download_speed,
        eta_secs,
        status: state,
        error: (!status.error_message.is_empty()).then(|| status.error_message.clone()),
        can_open: state == DownloadState::Complete && path_buf.is_file(),
    }
}

pub fn build_snapshot(
    active: Vec<DownloadStatus>,
    waiting: Vec<DownloadStatus>,
    history: &History,
    paused_urls: &HashSet<String>,
) -> QueueSnapshot {
    let active_views: Vec<_> = active
        .iter()
        .map(|status| map_status(status, paused_urls))
        .collect();
    let waiting_views: Vec<_> = waiting
        .iter()
        .map(|status| map_status(status, paused_urls))
        .collect();
    let down_speed_bps = active_views.iter().map(|view| view.speed_bps).sum();

    QueueSnapshot {
        totals: QueueTotals {
            active: active_views.len(),
            waiting: waiting_views.len(),
            down_speed_bps,
        },
        active: active_views,
        waiting: waiting_views,
        completed: history.items.iter().rev().cloned().collect(),
    }
}

pub fn record_stopped(history: &mut History, stopped: &[DownloadStatus]) -> bool {
    let mut changed = false;

    for status in stopped {
        if history.contains(&status.gid) {
            continue;
        }
        let view = map_status(status, &HashSet::new());
        let item = match view.status {
            DownloadState::Complete => HistoryItem {
                id: status.gid.clone(),
                url: view.url,
                filename: view.filename,
                dir: view.dir,
                total_bytes: view.total_bytes,
                finished_at: now_ms(),
                status: HistoryStatus::Complete,
                error: None,
            },
            DownloadState::Error => HistoryItem {
                id: status.gid.clone(),
                url: view.url,
                filename: view.filename,
                dir: view.dir,
                total_bytes: view.total_bytes,
                finished_at: now_ms(),
                status: HistoryStatus::Error,
                error: view.error.or_else(|| Some("download failed".into())),
            },
            _ => continue,
        };
        history.push(item);
        changed = true;
    }

    changed
}

pub fn retry_target(item: &HistoryItem, fallback_dir: &Path) -> (String, PathBuf) {
    let dir = if item.dir.trim().is_empty() {
        fallback_dir.to_path_buf()
    } else {
        PathBuf::from(&item.dir)
    };
    (item.url.clone(), dir)
}

fn remove_partial_files(files: &[FileInfo]) {
    for file in files {
        if file.path.is_empty() || (file.length > 0 && file.completed_length >= file.length) {
            continue;
        }

        let path = Path::new(&file.path);
        let mut control = path.as_os_str().to_os_string();
        control.push(".aria2");

        for target in [path.to_path_buf(), PathBuf::from(control)] {
            if let Err(error) = std::fs::remove_file(&target) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    tracing::warn!(path = %target.display(), %error, "could not remove partial file");
                }
            }
        }
    }
}

pub async fn start_batch(
    app: &AppHandle,
    items: &[CaptureItem],
    payload: &BatchPayload,
) -> Result<usize, String> {
    validate_payload(payload)?;
    if items.is_empty() {
        return Err("the capture list is empty".into());
    }

    let download_dir = PathBuf::from(payload.download_dir.trim());
    if !download_dir.is_dir() {
        return Err("the download folder does not exist".into());
    }

    let client = engine_client(app).ok_or_else(|| "aria2 is not ready yet".to_string())?;
    client
        .change_global_option(build_global_options(&payload.defaults()))
        .await
        .map_err(|error| error.to_string())?;

    let options = build_add_options(&download_dir, payload.connections_per_download);
    let batch_started_at = now_ms();
    let mut added = 0;

    for item in items {
        let url = normalize_http_url(&item.url).map_err(|error| error.to_string())?;
        if url.len() > 8192 {
            return Err("a link is too long".into());
        }
        client
            .add_uri(&url, options.clone())
            .await
            .map_err(|error| error.to_string())?;
        added += 1;
    }

    {
        let state = app.state::<AppState>();
        let mut queue = state
            .queue
            .lock()
            .map_err(|_| "queue state is unavailable".to_string())?;
        queue.active_batch = Some(Uuid::new_v4().to_string());
        queue.batch_started_at = Some(batch_started_at);
        queue
            .save(&state.paths.queue)
            .map_err(|error| error.to_string())?;
    }

    emit_snapshot(app).await;
    Ok(added)
}

#[tauri::command]
pub async fn queue_snapshot(app: AppHandle) -> QueueSnapshot {
    compute_snapshot(&app).await
}

#[tauri::command]
pub async fn queue_pause(app: AppHandle, gid: String) -> Result<(), String> {
    let client = engine_client(&app).ok_or_else(|| "aria2 is not ready yet".to_string())?;
    let status = find_status(&client, &gid).await?;
    let url = status_url(&status);

    if !url.is_empty() {
        let state = app.state::<AppState>();
        let mut queue = state
            .queue
            .lock()
            .map_err(|_| "queue state is unavailable".to_string())?;
        queue.pause(&url);
        queue
            .save(&state.paths.queue)
            .map_err(|error| error.to_string())?;
    }

    client
        .pause(&gid)
        .await
        .map_err(|error| error.to_string())?;
    emit_snapshot(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_resume(app: AppHandle, gid: String) -> Result<(), String> {
    let client = engine_client(&app).ok_or_else(|| "aria2 is not ready yet".to_string())?;
    let status = find_status(&client, &gid).await?;
    let url = status_url(&status);

    if !url.is_empty() {
        let state = app.state::<AppState>();
        let mut queue = state
            .queue
            .lock()
            .map_err(|_| "queue state is unavailable".to_string())?;
        queue.resume(&url);
        queue
            .save(&state.paths.queue)
            .map_err(|error| error.to_string())?;
    }

    client
        .unpause(&gid)
        .await
        .map_err(|error| error.to_string())?;
    emit_snapshot(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_cancel(app: AppHandle, gid: String) -> Result<(), String> {
    let client = engine_client(&app).ok_or_else(|| "aria2 is not ready yet".to_string())?;
    let status = find_status(&client, &gid).await?;
    let url = status_url(&status);

    if !url.is_empty() {
        let state = app.state::<AppState>();
        let mut queue = state
            .queue
            .lock()
            .map_err(|_| "queue state is unavailable".to_string())?;
        queue.resume(&url);
        queue
            .save(&state.paths.queue)
            .map_err(|error| error.to_string())?;
    }

    client
        .remove(&gid)
        .await
        .map_err(|error| error.to_string())?;
    let _ = client.remove_result(&gid).await;
    if app
        .state::<AppState>()
        .settings
        .get()
        .delete_partial_on_cancel
    {
        remove_partial_files(&status.files);
    }
    emit_snapshot(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_pause_all(app: AppHandle) -> Result<(), String> {
    let client = engine_client(&app).ok_or_else(|| "aria2 is not ready yet".to_string())?;
    let statuses = all_statuses(&client).await?;
    let urls: HashSet<String> = statuses
        .iter()
        .map(status_url)
        .filter(|url| !url.is_empty())
        .collect();

    {
        let state = app.state::<AppState>();
        let mut queue = state
            .queue
            .lock()
            .map_err(|_| "queue state is unavailable".to_string())?;
        queue.paused_urls.extend(urls);
        queue
            .save(&state.paths.queue)
            .map_err(|error| error.to_string())?;
    }

    client
        .pause_all()
        .await
        .map_err(|error| error.to_string())?;
    emit_snapshot(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_resume_all(app: AppHandle) -> Result<(), String> {
    let client = engine_client(&app).ok_or_else(|| "aria2 is not ready yet".to_string())?;

    {
        let state = app.state::<AppState>();
        let mut queue = state
            .queue
            .lock()
            .map_err(|_| "queue state is unavailable".to_string())?;
        queue.paused_urls.clear();
        queue
            .save(&state.paths.queue)
            .map_err(|error| error.to_string())?;
    }

    client
        .unpause_all()
        .await
        .map_err(|error| error.to_string())?;
    emit_snapshot(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_retry(app: AppHandle, id: String) -> Result<(), String> {
    let (item, settings) = {
        let state = app.state::<AppState>();
        let history = state
            .history
            .lock()
            .map_err(|_| "history is unavailable".to_string())?;
        let item = history
            .find(&id)
            .cloned()
            .ok_or_else(|| "that completed item is no longer in history".to_string())?;
        (item, state.settings.get())
    };

    let (url, dir) = retry_target(&item, &settings.download_dir);
    if !dir.is_dir() {
        return Err("the download folder does not exist".into());
    }

    let client = engine_client(&app).ok_or_else(|| "aria2 is not ready yet".to_string())?;
    let options = build_add_options(&dir, settings.defaults.connections_per_download);
    client
        .add_uri(&url, options)
        .await
        .map_err(|error| error.to_string())?;

    emit_snapshot(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_clear_completed(app: AppHandle) -> Result<(), String> {
    if let Some(client) = engine_client(&app) {
        client
            .purge_results()
            .await
            .map_err(|error| error.to_string())?;
    }

    {
        let state = app.state::<AppState>();
        let mut history = state
            .history
            .lock()
            .map_err(|_| "history is unavailable".to_string())?;
        history.clear();
        history
            .save(&state.paths.history)
            .map_err(|error| error.to_string())?;
    }

    emit_snapshot(&app).await;
    Ok(())
}

pub fn spawn_queue_poller(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));
        loop {
            ticker.tick().await;
            let (snapshot, engine_ready) = compute_snapshot_checked(&app).await;
            let mut notification = None;

            if let Ok(mut queue) = app.state::<AppState>().queue.lock() {
                if engine_ready
                    && queue.active_batch.is_some()
                    && snapshot.active.is_empty()
                    && snapshot.waiting.is_empty()
                {
                    let started = queue.batch_started_at.unwrap_or(0);
                    let succeeded = snapshot
                        .completed
                        .iter()
                        .filter(|item| {
                            item.status == HistoryStatus::Complete && item.finished_at >= started
                        })
                        .count();
                    let failed = snapshot
                        .completed
                        .iter()
                        .filter(|item| {
                            item.status == HistoryStatus::Error && item.finished_at >= started
                        })
                        .count();
                    queue.active_batch = None;
                    queue.batch_started_at = None;
                    let paths = app.state::<AppState>().paths.clone();
                    let _ = queue.save(&paths.queue);
                    notification = crate::tray::batch_notification(succeeded, failed);
                }
            }

            if let Some(body) = notification {
                crate::tray::notify_batch(&app, &body);
                tracing::info!(%body, "batch finished");
            }

            let _ = app.emit("queue://changed", snapshot);
        }
    });
}

async fn compute_snapshot(app: &AppHandle) -> QueueSnapshot {
    compute_snapshot_checked(app).await.0
}

async fn compute_snapshot_checked(app: &AppHandle) -> (QueueSnapshot, bool) {
    let Some(client) = engine_client(app) else {
        return (history_snapshot(app), false);
    };

    let Ok((active, waiting, stopped)) = fetch_all(&client).await else {
        return (history_snapshot(app), false);
    };

    let (history, paused_urls) = {
        let state = app.state::<AppState>();
        let mut history = match state.history.lock() {
            Ok(history) => history,
            Err(_) => return (history_snapshot(app), false),
        };
        if record_stopped(&mut history, &stopped) {
            let _ = history.save(&state.paths.history);
        }
        let paused = state
            .queue
            .lock()
            .map(|queue| queue.paused_urls.clone())
            .unwrap_or_default();
        (history.clone(), paused)
    };

    (
        build_snapshot(active, waiting, &history, &paused_urls),
        true,
    )
}

fn history_snapshot(app: &AppHandle) -> QueueSnapshot {
    let state = app.state::<AppState>();
    let history = state
        .history
        .lock()
        .map(|history| history.clone())
        .unwrap_or_default();
    build_snapshot(Vec::new(), Vec::new(), &history, &HashSet::new())
}

async fn fetch_all(
    client: &RpcClient,
) -> Result<
    (
        Vec<DownloadStatus>,
        Vec<DownloadStatus>,
        Vec<DownloadStatus>,
    ),
    EngineError,
> {
    let active = client.tell_active().await?;
    let waiting = client.tell_waiting(0, 1000).await?;
    let stopped = client.tell_stopped(0, 1000).await?;
    Ok((active, waiting, stopped))
}

fn engine_client(app: &AppHandle) -> Option<RpcClient> {
    let state = app.state::<AppState>();
    let engine = state.engine.lock().ok()?;
    engine.as_ref().map(|engine| engine.client())
}

async fn find_status(client: &RpcClient, gid: &str) -> Result<DownloadStatus, String> {
    let mut statuses = client
        .tell_active()
        .await
        .map_err(|error| error.to_string())?;
    statuses.extend(
        client
            .tell_waiting(0, 1000)
            .await
            .map_err(|error| error.to_string())?,
    );
    statuses
        .into_iter()
        .find(|status| status.gid == gid)
        .ok_or_else(|| "that download is no longer in the queue".to_string())
}

async fn all_statuses(client: &RpcClient) -> Result<Vec<DownloadStatus>, String> {
    let mut statuses = client
        .tell_active()
        .await
        .map_err(|error| error.to_string())?;
    statuses.extend(
        client
            .tell_waiting(0, 1000)
            .await
            .map_err(|error| error.to_string())?,
    );
    Ok(statuses)
}

async fn emit_snapshot(app: &AppHandle) {
    let snapshot = compute_snapshot(app).await;
    let _ = app.emit("queue://changed", snapshot);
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

    use serde_json::json;

    use super::*;

    fn payload(connections: u8, concurrent: u8, speed: u64) -> BatchPayload {
        BatchPayload {
            connections_per_download: connections,
            concurrent_downloads: concurrent,
            speed_limit_bytes_per_sec: speed,
            download_dir: "/tmp".into(),
            save_as_defaults: false,
        }
    }

    fn status(gid: &str, state: &str, url: &str) -> DownloadStatus {
        serde_json::from_value(json!({
            "gid": gid,
            "status": state,
            "totalLength": "100",
            "completedLength": "25",
            "downloadSpeed": "10",
            "connections": "4",
            "errorMessage": "",
            "files": [{
                "path": "/tmp/cqf-test.bin",
                "length": "100",
                "completedLength": "25",
                "selected": "true",
                "uris": [{"uri": url, "status": "used"}]
            }],
            "uris": [{"uri": url, "status": "used"}]
        }))
        .unwrap()
    }

    #[test]
    fn save_as_defaults_updates_only_when_checked() {
        let mut settings = Settings::default_for("/tmp".into());
        let unchecked = BatchPayload {
            connections_per_download: 8,
            concurrent_downloads: 2,
            speed_limit_bytes_per_sec: 5 * 1024 * 1024,
            download_dir: "/tmp".into(),
            save_as_defaults: false,
        };
        assert!(!unchecked.apply_defaults(&mut settings));
        assert_eq!(settings.defaults, BatchDefaults::default());

        let checked = BatchPayload {
            save_as_defaults: true,
            ..unchecked
        };
        assert!(checked.apply_defaults(&mut settings));
        assert_eq!(settings.defaults.connections_per_download, 8);
        assert_eq!(settings.defaults.concurrent_downloads, 2);
        assert_eq!(settings.defaults.speed_limit_bytes_per_sec, 5 * 1024 * 1024);
    }

    #[test]
    fn rejects_out_of_range_payloads() {
        assert!(validate_payload(&payload(0, 3, 0)).is_err());
        assert!(validate_payload(&payload(17, 3, 0)).is_err());
        assert!(validate_payload(&payload(4, 0, 0)).is_err());
        assert!(validate_payload(&payload(4, 11, 0)).is_err());
        assert!(validate_payload(&payload(4, 3, 1)).is_err());
        assert!(validate_payload(&payload(4, 3, 0)).is_ok());
    }

    #[test]
    fn maps_statuses_and_paused_urls() {
        let paused = HashSet::from(["https://example.com/a".to_string()]);
        let view = map_status(&status("g", "waiting", "https://example.com/a"), &paused);

        assert_eq!(view.gid, "g");
        assert_eq!(view.status, DownloadState::Paused);
        assert_eq!(view.filename, "cqf-test.bin");
        assert_eq!(view.dir, "/tmp");
        assert_eq!(view.eta_secs, None);
        assert!(!view.can_open);

        let active = map_status(&status("g", "active", "https://example.com/a"), &paused);
        assert_eq!(active.status, DownloadState::Active);
        assert_eq!(active.eta_secs, Some(8));
    }

    #[test]
    fn maps_all_aria2_states() {
        for (raw, expected) in [
            ("waiting", DownloadState::Waiting),
            ("paused", DownloadState::Paused),
            ("complete", DownloadState::Complete),
            ("error", DownloadState::Error),
            ("removed", DownloadState::Removed),
        ] {
            let view = map_status(&status("g", raw, "https://example.com/a"), &HashSet::new());
            assert_eq!(view.status, expected);
        }
    }

    #[test]
    fn builds_totals_and_newest_first_history() {
        let mut history = History::default();
        history.push(HistoryItem {
            id: "old".into(),
            url: "https://example.com/old".into(),
            filename: "old.bin".into(),
            dir: "/tmp".into(),
            total_bytes: 1,
            finished_at: 1,
            status: HistoryStatus::Complete,
            error: None,
        });
        history.push(HistoryItem {
            id: "new".into(),
            url: "https://example.com/new".into(),
            filename: "new.bin".into(),
            dir: "/tmp".into(),
            total_bytes: 2,
            finished_at: 2,
            status: HistoryStatus::Complete,
            error: None,
        });

        let snapshot = build_snapshot(
            vec![status("a", "active", "https://example.com/a")],
            vec![status("b", "waiting", "https://example.com/b")],
            &history,
            &HashSet::new(),
        );

        assert_eq!(snapshot.totals.active, 1);
        assert_eq!(snapshot.totals.waiting, 1);
        assert_eq!(snapshot.totals.down_speed_bps, 10);
        assert_eq!(snapshot.completed[0].id, "new");
    }

    #[test]
    fn records_stopped_downloads_once() {
        let mut history = History::default();
        let stopped = vec![
            status("a", "complete", "https://example.com/a"),
            status("a", "complete", "https://example.com/a"),
            status("b", "removed", "https://example.com/b"),
        ];

        assert!(record_stopped(&mut history, &stopped));
        assert!(!record_stopped(&mut history, &stopped));
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].id, "a");
    }

    #[test]
    fn retry_reuses_the_saved_directory() {
        let item = HistoryItem {
            id: "g".into(),
            url: "https://example.com/a".into(),
            filename: "a.bin".into(),
            dir: "/saved/folder".into(),
            total_bytes: 1,
            finished_at: 1,
            status: HistoryStatus::Complete,
            error: None,
        };

        let (url, dir) = retry_target(&item, Path::new("/fallback"));
        assert_eq!(url, "https://example.com/a");
        assert_eq!(dir, Path::new("/saved/folder"));

        let empty = HistoryItem {
            dir: String::new(),
            ..item
        };
        assert_eq!(
            retry_target(&empty, Path::new("/fallback")).1,
            Path::new("/fallback")
        );
    }

    #[test]
    fn removes_unfinished_files_and_their_control_files() {
        let dir = tempfile::tempdir().unwrap();
        let partial = dir.path().join("partial.bin");
        let control = dir.path().join("partial.bin.aria2");
        let complete = dir.path().join("complete.bin");
        fs::write(&partial, b"half").unwrap();
        fs::write(&control, b"control").unwrap();
        fs::write(&complete, b"done").unwrap();

        remove_partial_files(&[
            FileInfo {
                path: partial.display().to_string(),
                length: 10,
                completed_length: 5,
                selected: true,
                uris: Vec::new(),
            },
            FileInfo {
                path: complete.display().to_string(),
                length: 4,
                completed_length: 4,
                selected: true,
                uris: Vec::new(),
            },
        ]);

        assert!(!partial.exists());
        assert!(!control.exists());
        assert!(complete.exists());
    }
}

#[tauri::command]
pub fn open_download_path(app: AppHandle, path: String, reveal: bool) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err("that file or folder no longer exists".into());
    }

    if reveal {
        app.opener()
            .reveal_item_in_dir(&path)
            .map_err(|error| error.to_string())
    } else {
        app.opener()
            .open_path(path.display().to_string(), None::<&str>)
            .map_err(|error| error.to_string())
    }
}
