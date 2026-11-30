pub mod capture;
pub mod commands;
pub mod engine;
pub mod error;
pub mod state;
pub mod tray;
pub mod updater;

use tauri::Manager;

use crate::state::settings::{fallback_download_dir, SettingsStore};
use crate::state::{AppPaths, AppState};

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            crate::tray::show_main(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::capture::capture_arm,
            commands::capture::capture_disarm,
            commands::capture::capture_state,
            commands::capture::capture_add_text,
            commands::capture::capture_update_url,
            commands::capture::capture_remove,
            commands::capture::capture_clear,
            commands::capture::open_external_url,
            commands::capture::capture_accept,
            commands::settings::settings_get,
            commands::settings::settings_update,
            commands::settings::pick_download_folder,
            commands::engine::engine_status,
            commands::engine::engine_restart,
            commands::engine::engine_pick_path,
            commands::engine::engine_set_path,
            commands::queue::queue_snapshot,
            commands::queue::queue_pause,
            commands::queue::queue_resume,
            commands::queue::queue_cancel,
            commands::queue::queue_pause_all,
            commands::queue::queue_resume_all,
            commands::queue::queue_retry,
            commands::queue::queue_clear_completed,
            commands::queue::open_download_path,
            crate::updater::pending_update,
            crate::updater::install_update,
        ])
        .setup(|app| {
            let paths = AppPaths::from_app(app.handle())?;
            let download_dir = app
                .path()
                .download_dir()
                .unwrap_or_else(|_| fallback_download_dir());
            let store = SettingsStore::new(paths.settings.clone(), download_dir);
            app.manage(AppState::new(paths, store));

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                crate::commands::engine::start_engine(handle).await;
            });
            crate::commands::queue::spawn_queue_poller(app.handle().clone());
            crate::tray::setup(app)?;
            let updater = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                crate::updater::check_on_launch(&updater).await;
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building CQF");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::ExitRequested { .. } = event {
            let state = app_handle.state::<AppState>();
            let session = state.capture.snapshot();
            let _ = session.save(&state.paths.capture);
            if let Ok(mut watcher) = state.watcher.lock() {
                if let Some(handle) = watcher.take() {
                    handle.stop();
                }
            }
            let engine = state
                .engine
                .lock()
                .ok()
                .and_then(|mut engine| engine.take());
            if let Some(mut engine) = engine {
                engine.shutdown_blocking();
            }
        }
    });
}
